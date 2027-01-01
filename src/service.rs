use crate::{
    matching::search_override, metrics::METRICS, proto::opengeocoding::*, regions::Regions,
    resolver::Resolver,
};
use anyhow::Result;
use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use std::sync::atomic::{AtomicU64, Ordering};
use tracing::Instrument;

static SEARCH_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

const SUGGEST_DEFAULT: usize = 5;
const SUGGEST_MAX: usize = 15;
const SUGGEST_SCALE_DEFAULT: u32 = 100;
const SUGGEST_SCALE_MAX: u32 = 20_000;
fn valid_coordinates(lat: f32, lon: f32) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
}

fn language(tag: Option<&str>) -> Result<Option<String>, ConnectError> {
    tag.map(|tag| {
        if tag.len() > 255 || tag.contains('_') || tag.parse::<icu_locale_core::Locale>().is_err() {
            return Err(ConnectError::invalid_argument(
                "Enter a language tag such as pl or pt-BR.",
            ));
        }
        Ok(tag.to_ascii_lowercase())
    })
    .transpose()
}

const REVERSE_RADIUS_DEFAULT: u32 = 500;
const REVERSE_RADIUS_MAX: u32 = 2000;
const REVERSE_DEFAULT: usize = 1;
const REVERSE_MAX: usize = 10;

pub struct Service {
    pub resolver: Resolver,
    pub regions: Regions,
}

impl Service {
    async fn run<T>(
        &self,
        ctx: &RequestContext,
        method: &str,
        operation: impl Future<Output = Result<T>>,
    ) -> ServiceResult<T> {
        let service = "opengeocoding.OpenGeocoding";
        let organization = ctx
            .headers()
            .get("x-organization-id")
            .and_then(|value| value.to_str().ok())
            .filter(|s| !s.is_empty())
            .unwrap_or("anonymous");
        METRICS.started.with_label_values(&[service, method]).inc();
        METRICS
            .requests
            .with_label_values(&[service, method, organization])
            .inc();
        let _timer = METRICS
            .duration
            .with_label_values(&[service, method])
            .start_timer();
        match operation.await {
            Ok(value) => {
                METRICS
                    .handled
                    .with_label_values(&[service, method, "OK"])
                    .inc();
                Response::ok(value)
            }
            Err(error) => {
                let error = match error.downcast::<ConnectError>() {
                    Ok(error) => error,
                    Err(error) => {
                        tracing::error!(method, %error, "OpenGeocoding request failed");
                        sentry::capture_error::<dyn std::error::Error>(error.as_ref());
                        ConnectError::unknown("The geolocation request could not be completed.")
                    }
                };
                METRICS
                    .handled
                    .with_label_values(&[service, method, &error.code.as_str().to_uppercase()])
                    .inc();
                Err(error)
            }
        }
    }
}

impl OpenGeocoding for Service {
    async fn search_address<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, SearchAddressTask>,
    ) -> ServiceResult<impl connectrpc::Encodable<FullAddress> + Send + use<'a>> {
        let span = tracing::debug_span!(
            target: "opengeocoding::address_log",
            "SearchAddress",
            request_id = SEARCH_REQUEST_ID.fetch_add(1, Ordering::Relaxed),
            address = ?request.address_string.chars().take(256).collect::<String>(),
            input_bytes = request.address_string.len(),
        );
        async {
            let started = std::time::Instant::now();
            tracing::debug!(target: "opengeocoding::address_log", "SearchAddress started");
            let result = self.run(&ctx, "SearchAddress", async {
                if request.address_string.contains('\0') {
                    return Err(ConnectError::invalid_argument(
                        "The address contains an invalid character.",
                    )
                    .into());
                }
                if let Some(overridden) = search_override(request.address_string) {
                    tracing::debug!(target: "opengeocoding::address_log", response = ?overridden, "SearchAddress override result");
                    return Ok(overridden);
                }
                let mut address = self.resolver.resolve(request.address_string).await?;
                if let Some(details) = address.address_details.as_option_mut() {
                    details
                        .regions
                        .extend(self.regions.reformat(&details.region_codes));
                }
                tracing::debug!(target: "opengeocoding::address_log", response = ?address, "SearchAddress result");
                Ok(address)
            }).await;
            tracing::debug!(
                target: "opengeocoding::address_log",
                elapsed_ms = started.elapsed().as_secs_f64() * 1000.0,
                code = result.as_ref().err().map_or("OK", |error| error.code.as_str()),
                "SearchAddress completed"
            );
            result
        }
        .instrument(span)
        .await
    }

    async fn resolve_region<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, GeoCoordinates>,
    ) -> ServiceResult<impl connectrpc::Encodable<RegionsResponse> + Send + use<'a>> {
        self.run(&ctx, "ResolveRegion", async {
            if !valid_coordinates(request.lat, request.lon) {
                return Err(ConnectError::invalid_argument(
                    "Enter valid latitude and longitude coordinates.",
                )
                .into());
            }
            let Some(address) = self
                .resolver
                .reverse_region(request.lat, request.lon)
                .await?
            else {
                return Ok(RegionsResponse::default());
            };
            let Some(details) = address.address_details.as_option() else {
                return Ok(RegionsResponse::default());
            };
            Ok(RegionsResponse {
                regions: self.regions.reformat(&details.region_codes),
                ..Default::default()
            })
        })
        .await
    }

    async fn suggest_address<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, SuggestAddressRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<SuggestAddressResponse> + Send + use<'a>> {
        self.run(&ctx, "SuggestAddress", async {
            if request.text.contains('\0') {
                return Err(ConnectError::invalid_argument(
                    "The text contains an invalid character.",
                )
                .into());
            }
            let country = request.country_code;
            if !(country.is_empty()
                || country.len() == 2 && country.bytes().all(|b| b.is_ascii_alphabetic()))
            {
                return Err(ConnectError::invalid_argument(
                    "The country code must be two letters or empty.",
                )
                .into());
            }
            let limit = match request.limit {
                0 => SUGGEST_DEFAULT,
                n => (n as usize).min(SUGGEST_MAX),
            };
            let focus = match request.focus.as_option() {
                None => None,
                Some(f) if valid_coordinates(f.lat, f.lon) => Some(crate::index::Focus {
                    lat: f.lat as f64,
                    lon: f.lon as f64,
                    scale_km: match f.scale_km {
                        0 => SUGGEST_SCALE_DEFAULT,
                        n => n.min(SUGGEST_SCALE_MAX),
                    } as f64,
                }),
                Some(_) => {
                    return Err(ConnectError::invalid_argument(
                        "Enter valid latitude and longitude coordinates for the focus.",
                    )
                    .into());
                }
            };
            let found = self
                .resolver
                .suggest(
                    request.text,
                    limit,
                    country,
                    focus,
                    request.include_landmarks,
                    language(request.language)?,
                )
                .await?;
            Ok(SuggestAddressResponse {
                suggestions: found.into_iter().map(Suggestion::from).collect(),
                ..Default::default()
            })
        })
        .await
    }

    async fn retrieve_suggestion<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, RetrieveSuggestionRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<Suggestion> + Send + use<'a>> {
        self.run(&ctx, "RetrieveSuggestion", async {
            if request.id.is_empty() || request.id.len() > 256 || request.id.contains('\0') {
                return Err(ConnectError::invalid_argument("Enter a valid suggestion ID.").into());
            }
            self.resolver
                .retrieve_suggestion(request.id, language(request.language)?)
                .await?
                .map(Suggestion::from)
                .ok_or_else(|| {
                    ConnectError::not_found("The suggestion is no longer available.").into()
                })
        })
        .await
    }

    async fn reverse_geocode<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, ReverseGeocodeRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<ReverseGeocodeResponse> + Send + use<'a>> {
        self.run(&ctx, "ReverseGeocode", async {
            if !valid_coordinates(request.lat, request.lon) {
                return Err(ConnectError::invalid_argument(
                    "Enter valid latitude and longitude coordinates.",
                )
                .into());
            }
            let radius = match request.radius_m {
                0 => REVERSE_RADIUS_DEFAULT,
                n => n.min(REVERSE_RADIUS_MAX),
            };
            let size = match request.size {
                0 => REVERSE_DEFAULT,
                n => (n as usize).min(REVERSE_MAX),
            };
            let mut results = self
                .resolver
                .reverse_search(request.lat, request.lon, radius as f64, size)
                .await?;
            for result in &mut results {
                if let Some(details) = result
                    .address
                    .as_option_mut()
                    .and_then(|a| a.address_details.as_option_mut())
                {
                    details
                        .regions
                        .extend(self.regions.reformat(&details.region_codes));
                }
            }
            Ok(ReverseGeocodeResponse {
                results,
                ..Default::default()
            })
        })
        .await
    }

    async fn list_regions<'a>(
        &'a self,
        ctx: RequestContext,
        _: ServiceRequest<'_, EmptyRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<RegionsResponse> + Send + use<'a>> {
        self.run(&ctx, "ListRegions", async {
            Ok(RegionsResponse {
                regions: self.regions.list().to_vec(),
                ..Default::default()
            })
        })
        .await
    }
}

impl From<crate::index::Suggestion> for Suggestion {
    fn from(s: crate::index::Suggestion) -> Self {
        Self {
            id: s.retrieval_id,
            display_name: s.display_name,
            geo_coordinates: GeoCoordinates {
                lat: s.y as f32,
                lon: s.x as f32,
                bounding_box: s
                    .bbox
                    .map(|[min_lon, min_lat, max_lon, max_lat]| BoundingBox {
                        min_lat,
                        max_lat,
                        min_lon,
                        max_lon,
                        ..Default::default()
                    })
                    .into(),
                ..Default::default()
            }
            .into(),
            r#type: s.kind.into(),
            country_code: s.country_code,
            category: s.category.into(),
            unverified_suffix: s.unverified_suffix,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{language, valid_coordinates};

    #[test]
    fn suggestion_language_tags() {
        assert_eq!(language(None).unwrap(), None);
        for tag in ["pl", "pt-BR", "zh-Hant-TW", "es-419", "ZZ"] {
            assert_eq!(language(Some(tag)).unwrap(), Some(tag.to_ascii_lowercase()));
        }
        for tag in [
            "",
            "p",
            "pl-",
            "-fr",
            " pt",
            "en_US",
            "pt--BR",
            "12",
            "中文",
            "en-x",
            "not-a-language-tag-!",
        ] {
            assert!(language(Some(tag)).is_err(), "{tag}");
        }
    }

    #[test]
    fn coordinates_must_be_on_the_globe() {
        for (lat, lon) in [(0., 0.), (90., 180.), (-90., -180.), (55.676098, 12.568337)] {
            assert!(valid_coordinates(lat, lon), "{lat} {lon}");
        }
        for (lat, lon) in [
            (90.01, 0.),
            (-90.01, 0.),
            (0., 180.01),
            (0., -180.01),
            (f32::NAN, 0.),
            (0., f32::NAN),
            (f32::INFINITY, 0.),
            (0., f32::NEG_INFINITY),
            (f32::MAX, f32::MAX),
        ] {
            assert!(!valid_coordinates(lat, lon), "{lat} {lon}");
        }
    }
}
