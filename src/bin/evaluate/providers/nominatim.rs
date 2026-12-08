use super::{Provider, base_url};
use anyhow::Result;
use serde_json::{Value, json};

/// Nominatim answers in GeocodeJSON exactly as geocode.maps.co does, so both share one normalizer.
pub const PROVIDER: Provider = Provider {
    name: "nominatim",
    label: "Nominatim Search",
    credential_env: "",
    auth_parameter: "",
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
    json!({"endpoint": format!("{}/search", base_url("NOMINATIM_URL", None)), "q": query, "format": "geocodejson", "addressdetails": 1, "accept-language": "en", "limit": 1, "extratags": 0, "namedetails": 0})
}

fn normalize(response: &Value) -> Result<Value> {
    super::mapsco::normalize(response)
}
