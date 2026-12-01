use super::{Provider, base_url, full_address};
use crate::score::text;
use anyhow::{Context, Result, bail, ensure};
use opengeocoding::matching::{ParsedAddress, expected_country};
use serde_json::{Value, json};

/// Pelias behind a base URL: a self-hosted instance, or a hosted one such as Geocode Earth or Stadia Maps
/// that takes its key as `api_key`.
pub const PROVIDER: Provider = Provider {
    name: "pelias",
    label: "Pelias Search",
    credential_env: "PELIAS_API_KEY",
    auth_parameter: "api_key",
    query_error_statuses: &[400],
    not_found_status: None,
    interval_ms: 200,
    storage_terms: None,
    request,
    normalize,
    validate_status: None,
    reverse: None,
};

fn request(query: &str) -> Value {
    json!({"endpoint": format!("{}/v1/search", base_url("PELIAS_URL", None)), "text": query, "lang": "en", "size": 1})
}

fn normalize(response: &Value) -> Result<Value> {
    ensure!(
        response["geocoding"]["errors"].is_null(),
        "Pelias API error; stopped without retrying"
    );
    let features = response["features"]
        .as_array()
        .context("missing Pelias features array")?;
    let Some(feature) = features.first() else {
        return Ok(json!({}));
    };
    let native = &feature["properties"];
    let country = if native["country_code"]
        .as_str()
        .is_some_and(|c| c.len() == 2)
    {
        text(native, "country_code").to_lowercase()
    } else {
        expected_country(&ParsedAddress::from_iter([(
            "country".into(),
            text(native, "country_a").into(),
        )]))
    };
    let mut address = json!({"countryCode": country});
    let name = text(native, "name");
    match text(native, "layer") {
        "country" => (),
        "region" | "macroregion" => address["state"] = json!(name),
        "county" | "macrocounty" => address["county"] = json!(name),
        "postalcode" => address["postcode"] = json!(name),
        "locality" | "localadmin" | "borough" | "neighbourhood" => address["city"] = json!(name),
        "street" | "address" | "venue" => {
            if text(native, "layer") != "street" {
                address["houseNumber"] = native["housenumber"].clone();
            }
            address["road"] = if text(native, "layer") == "street" {
                json!(name)
            } else {
                native["street"].clone()
            };
            address["city"] = json!(
                ["locality", "localadmin"]
                    .iter()
                    .map(|key| text(native, key))
                    .find(|city| !city.is_empty())
                    .unwrap_or_default()
            );
            address["postcode"] = native["postalcode"].clone();
        }
        _ => bail!("unsupported Pelias result type"),
    }
    let point = &feature["geometry"]["coordinates"];
    full_address(text(native, "label"), &point[1], &point[0], address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_native_layers_and_reads_alpha3_countries() {
        let mut input = json!({"features": [{"properties": {
            "layer": "address", "name": "12 Example Road", "label": "12 Example Road, Parent City", "housenumber": "12",
            "street": "Example Road", "locality": "Parent City", "postalcode": "12345", "country_a": "USA"
        }, "geometry": {"type": "Point", "coordinates": [-122.0, 37.0]}}]});
        for (layer, level) in [
            ("address", "house"),
            ("venue", "house"),
            ("street", "street"),
            ("locality", "locality"),
            ("neighbourhood", "locality"),
            ("county", "region"),
            ("region", "region"),
            ("country", "country"),
        ] {
            input["features"][0]["properties"]["layer"] = layer.into();
            let result = normalize(&input).unwrap();
            assert_eq!(crate::score::level_of(&result), level, "{layer}");
            assert_eq!(result["addressDetails"]["countryCode"], "us");
        }
        input["features"][0]["properties"]["layer"] = "postalcode".into();
        input["features"][0]["properties"]["name"] = "12345".into();
        input["features"][0]["properties"]["label"] = "12345, Parent City".into();
        assert_eq!(
            crate::score::level_of(&normalize(&input).unwrap()),
            "postcode"
        );
        input["features"][0]["properties"]["layer"] = "coarse".into();
        assert!(normalize(&input).is_err());
        input["features"][0]["properties"]["layer"] = "address".into();
        input["features"][0]["properties"]["country_a"] = Value::Null;
        assert!(normalize(&input).is_err());
        assert_eq!(normalize(&json!({"features": []})).unwrap(), json!({}));
        assert!(normalize(&json!({"geocoding": {"errors": ["bad key"]}})).is_err());
    }
}
