use super::{Provider, base_url, full_address};
use crate::score::text;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

pub const PROVIDER: Provider = Provider {
    name: "photon",
    label: "Photon",
    credential_env: "",
    auth_parameter: "",
    query_error_statuses: &[400, 403],
    not_found_status: None,
    interval_ms: 1000,
    storage_terms: None,
    request,
    normalize,
    validate_status: None,
    reverse: None,
};

fn request(query: &str) -> Value {
    json!({"endpoint": format!("{}/api", base_url("PHOTON_URL", Some("https://photon.komoot.io"))), "q": query, "lang": "en", "limit": 1})
}

fn normalize(response: &Value) -> Result<Value> {
    let features = response["features"]
        .as_array()
        .context("missing Photon features array")?;
    let Some(feature) = features.first() else {
        return Ok(json!({}));
    };
    let native = &feature["properties"];
    let name = text(native, "name");
    let mut address = json!({"countryCode": text(native, "countrycode").to_lowercase()});
    if matches!(text(native, "osm_value"), "postcode" | "postal_code") {
        address["postcode"] = json!(if text(native, "postcode").is_empty() {
            name
        } else {
            text(native, "postcode")
        });
    } else {
        match text(native, "type") {
            "country" => (),
            "state" | "county" => address[text(native, "type")] = json!(name),
            "city" | "district" | "locality" => address["city"] = json!(name),
            kind @ ("house" | "street") => {
                if kind == "house" {
                    address["houseNumber"] = native["housenumber"].clone();
                }
                address["road"] = json!(if kind == "street" {
                    name
                } else {
                    text(native, "street")
                });
                address["city"] = native["city"].clone();
                address["postcode"] = native["postcode"].clone();
            }
            _ => bail!("unsupported Photon result type"),
        }
    }
    let label = ["name", "street", "city", "state", "country"]
        .iter()
        .map(|key| text(native, key))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let point = &feature["geometry"]["coordinates"];
    full_address(&label, &point[1], &point[0], address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_native_levels_and_rejects_unsupported_results() {
        let mut input = json!({"features": [{"properties": {
            "type": "house", "osm_key": "building", "osm_value": "yes", "name": "Example", "housenumber": "12",
            "street": "Example Road", "city": "Parent City", "postcode": "12345", "countrycode": "US"
        }, "geometry": {"type": "Point", "coordinates": [-122.0, 37.0]}}]});
        for (kind, level) in [
            ("house", "house"),
            ("street", "street"),
            ("city", "locality"),
            ("district", "locality"),
            ("locality", "locality"),
            ("county", "region"),
            ("state", "region"),
            ("country", "country"),
        ] {
            input["features"][0]["properties"]["type"] = kind.into();
            let result = normalize(&input).unwrap();
            assert_eq!(crate::score::level_of(&result), level, "{kind}");
            assert_eq!(crate::score::coordinates(&result), Some([37., -122.]));
        }
        input["features"][0]["properties"]["type"] = "other".into();
        input["features"][0]["properties"]["osm_value"] = "postcode".into();
        let result = normalize(&input).unwrap();
        assert_eq!(crate::score::level_of(&result), "postcode");
        assert_eq!(result["addressDetails"]["postcode"], "12345");
        input["features"][0]["properties"]["osm_value"] = "restaurant".into();
        assert!(normalize(&input).is_err());
        input["features"][0]["properties"]["type"] = "house".into();
        input["features"][0]["properties"]["countrycode"] = Value::Null;
        assert!(normalize(&input).is_err());
        assert_eq!(normalize(&json!({"features": []})).unwrap(), json!({}));
        assert!(normalize(&json!({"message": "rate limited"})).is_err());
    }
}
