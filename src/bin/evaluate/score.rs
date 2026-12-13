use crate::model::{Answer, Located, SuggestCheck, Suggested};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const LEVELS: [&str; 8] = [
    "none", "country", "region", "locality", "postcode", "street", "building", "house",
];
/// Ordered from best to worst; a case's class is the least severe over its documented alternatives.
pub const CLASSES: [&str; 13] = [
    "pass",
    "interpolated",
    "confidence_mismatch",
    "too_coarse",
    "abstain",
    "too_fine",
    "wrong_component",
    "wrong_region",
    "near_miss",
    "unexpected_result",
    "far_miss",
    "wrong_country",
    "error",
];
pub const CRITICAL: [&str; 3] = ["wrong_country", "far_miss", "unexpected_result"];
const LOCALITY_KEYS: [&str; 15] = [
    "city",
    "town",
    "village",
    "municipality",
    "hamlet",
    "suburb",
    "cityDistrict",
    "district",
    "borough",
    "neighbourhood",
    "quarter",
    "croft",
    "isolatedDwelling",
    "subdivision",
    "cityBlock",
];
const REGION_KEYS: [&str; 5] = ["state", "stateDistrict", "county", "province", "region"];

pub fn rank(level: &str) -> usize {
    LEVELS.iter().position(|l| *l == level).unwrap_or(0)
}

pub fn severity(class: &str) -> usize {
    CLASSES
        .iter()
        .position(|c| *c == class)
        .unwrap_or(CLASSES.len())
}

pub fn critical(class: &str) -> bool {
    CRITICAL.contains(&class)
}

/// A coarser answer is placed by its own centroid, so judge it against that feature's typical size.
fn coarse_km(level: &str) -> Option<f64> {
    match level {
        "street" => Some(2.),
        "postcode" => Some(5.),
        "locality" => Some(25.),
        _ => None,
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Expect {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub any_of: Option<Vec<Expect>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub level: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    #[serde(default)]
    pub country: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_km: Option<f64>,
    #[serde(default)]
    pub region: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_level: Option<u64>,
    #[serde(default)]
    pub components: IndexMap<String, String>,
    /// Names the source gives the place a house is in (its town, municipality); a
    /// ReverseGeocode answer must name one of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<String>,
    #[serde(default)]
    pub good_match: Option<bool>,
}

impl Expect {
    pub fn alternatives(&self) -> &[Expect] {
        self.any_of.as_deref().unwrap_or(std::slice::from_ref(self))
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Summary {
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub level: String,
    #[serde(default)]
    pub point: Option<[f64; 2]>,
    #[serde(default)]
    pub good_match: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub display_name: String,
    #[serde(default)]
    pub region_codes: Vec<String>,
    // Optional so records from runs that predate these fields are not reported as drift.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regions: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub house_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postcode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locality: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    pub class: &'static str,
    pub level: &'static str,
    pub flags: Vec<String>,
    pub distance_km: Option<f64>,
}

pub fn haversine(a: [f64; 2], b: [f64; 2]) -> f64 {
    let [lat1, lon1, lat2, lon2] = [a[0], a[1], b[0], b[1]].map(f64::to_radians);
    let h = ((lat2 - lat1) / 2.).sin().powi(2)
        + lat1.cos() * lat2.cos() * ((lon2 - lon1) / 2.).sin().powi(2);
    2. * 6371.0088 * h.sqrt().asin()
}

/// Suggestions asked for, SuggestAddress's default.
pub const SUGGEST_LIMIT: usize = 5;
/// Ordered from best to worst, like `CLASSES`.
pub const SUGGEST_CLASSES: [&str; 5] = ["pass", "ranked_low", "missing", "unexpected", "error"];

/// 1-based rank of the first suggestion at an expected place: its country, a type of its level
/// and within its radius. A house answers a street when the case accepts a house, as it does in
/// SearchAddress.
pub fn suggest_rank(expect: &Expect, found: &[Suggested]) -> Option<usize> {
    let at = |alt: &Expect, s: &Suggested| {
        let kind = match alt.level.as_str() {
            "none" => false,
            "house" => s.kind == "address",
            "building" => {
                s.kind == "building"
                    || s.kind == "address" && alt.max_level.as_deref().unwrap_or("house") == "house"
            }
            "street" => {
                s.kind == "street"
                    || s.kind == "building"
                        && rank(alt.max_level.as_deref().unwrap_or("house")) >= rank("building")
                    || (s.kind == "address"
                        && alt.max_level.as_deref().unwrap_or("house") == "house")
            }
            "postcode" | "country" | "landmark" => s.kind == alt.level,
            _ => !["address", "building", "street", "postcode", "landmark"]
                .contains(&s.kind.as_str()),
        };
        kind && alt.country.contains(&s.country.to_lowercase())
            && alt
                .components
                .get("category")
                .is_none_or(|c| c == &s.category)
            && alt
                .components
                .get("name")
                .is_none_or(|name| names_landmark(&s.name, name))
            && alt
                .point
                .is_none_or(|p| haversine(p, s.point) <= alt.radius_km.unwrap_or(0.))
    };
    found
        .iter()
        .position(|s| expect.alternatives().iter().any(|alt| at(alt, s)))
        .map(|i| i + 1)
}

pub fn suggest_class(check: &SuggestCheck) -> &'static str {
    if check.landmarks_off {
        return if check.error.is_some() {
            "error"
        } else if check.found.iter().any(|s| s.kind == "landmark") {
            "unexpected"
        } else {
            "pass"
        };
    }
    match check.rank {
        Some(r) if r <= check.want => "pass",
        Some(_) => "ranked_low",
        None if check.error.is_some() => "error",
        None => "missing",
    }
}

pub fn suggest_severity(class: &str) -> usize {
    SUGGEST_CLASSES
        .iter()
        .position(|c| *c == class)
        .unwrap_or(SUGGEST_CLASSES.len())
}

/// Ordered from best to worst. An empty answer is better than a wrong one; a street or town where
/// a house was expected is better than either.
pub const LOCATE_CLASSES: [&str; 9] = [
    "pass",
    "no_house",
    "empty",
    "wrong_postcode",
    "wrong_house",
    "wrong_place",
    "wrong_region",
    "wrong_country",
    "error",
];

pub fn locate_severity(class: &str) -> usize {
    LOCATE_CLASSES
        .iter()
        .position(|c| *c == class)
        .unwrap_or(LOCATE_CLASSES.len())
}

/// The case's expected place, including alternatives that differ only in address components.
pub fn expected_place(expect: &Expect) -> Option<&Expect> {
    let first = expect.alternatives().first()?;
    (expect.error.is_none()
        && rank(&first.level) > 0
        && first.point.is_some()
        && !first.country.is_empty()
        && expect.alternatives().iter().all(|e| {
            e.any_of.is_none()
                && e.error.is_none()
                && e.point == first.point
                && e.country == first.country
                && e.region == first.region
                && e.level == first.level
        }))
    .then_some(first)
}

/// ReverseGeocode is checked for places of a locality or finer, whose point has a locality or
/// house of its own; a region or country's point may be far from any.
pub fn reverse_applies(expect: &Expect) -> bool {
    expected_place(expect).is_some_and(|e| rank(&e.level) >= rank("locality"))
}

/// The widest tolerance of a point on the house itself. A wider one marks a parcel, an
/// interpolated or a building's point, nearer which a neighbour may lie, so ReverseGeocode there
/// is asked only for a house within it.
const HOUSE_KM: f64 = 0.15;

/// How far from a house case's point the second ReverseGeocode check asks, in metres.
pub const OFFSET_M: f64 = 25.;

/// ReverseGeocode is also asked `OFFSET_M` from a house, in a direction fixed by `key`.
pub fn offset_point(expect: &Expect, key: &str) -> Option<[f64; 2]> {
    let e = expected_place(expect).filter(|e| e.level == "house")?;
    let [lat, lon] = e.point?;
    let hash = opengeocoding::eval::sha256_hex(key.as_bytes());
    let bearing = (u64::from_str_radix(&hash[..8], 16).ok()? % 360) as f64;
    let (sin, cos) = bearing.to_radians().sin_cos();
    let metres_per_degree = 6371008.8f64.to_radians();
    Some([
        round(lat + OFFSET_M * cos / metres_per_degree, 7),
        round(
            lon + OFFSET_M * sin / (metres_per_degree * lat.to_radians().cos()),
            7,
        ),
    ])
}

/// ResolveRegion is checked for places in a known region.
pub fn region_applies(expect: &Expect) -> bool {
    expected_place(expect).is_some_and(|e| !e.region.is_empty() && rank(&e.level) >= rank("region"))
}

fn locate_class(expect: &Expect, check_region: bool, found: &Located) -> &'static str {
    if found.error.is_some() {
        "error"
    } else if found.country.is_empty() && found.answer.as_ref().is_none_or(|a| a.layer.is_empty()) {
        "empty"
    } else if !expect.country.contains(&found.country) {
        "wrong_country"
    } else if check_region && !expect.region.iter().any(|r| found.regions.contains(r)) {
        "wrong_region"
    } else {
        "pass"
    }
}

/// The first answer's country, and its region where the place has regions to check. It must
/// also name the place among its own: for a locality, its English Wikidata label (`name`, the
/// case's `suggest.text`), else one of the source's `places`, so a street or house of the town,
/// not of the next village. At a house's point the answer must be that house: one of its numbers,
/// within its radius, and its postcode where both have one. `offset` (the answer `OFFSET_M` away)
/// and a point that is not the house's own (`HOUSE_KM`) ask only for a house within that radius. Saved answers without places or house (older runs)
/// are not checked for them.
pub fn reverse_class(
    expect: &Expect,
    name: Option<&str>,
    found: &Located,
    offset: bool,
) -> &'static str {
    let alternatives = expect.alternatives();
    let first = alternatives.first().unwrap_or(expect);
    let class = locate_class(first, !first.region.is_empty(), found);
    if class != "pass" {
        return class;
    }
    let wanted: Vec<&str> = match name {
        Some(name) if first.level == "locality" => vec![name],
        _ => first.places.iter().map(String::as_str).collect(),
    };
    if let Some(places) = &found.places
        && !wanted.is_empty()
        && !wanted
            .iter()
            .any(|w| places.iter().any(|p| names_place(p, w)))
    {
        return "wrong_place";
    }
    let (Some(answer), Some(point), "house") = (&found.answer, first.point, first.level.as_str())
    else {
        return "pass";
    };
    if answer.house_number.is_empty() {
        "no_house"
    } else if haversine(point, answer.point) > first.radius_km.unwrap_or(0.) {
        "wrong_house"
    } else if offset || first.radius_km.unwrap_or(0.) > HOUSE_KM {
        "pass"
    } else if !alternatives.iter().any(|alt| {
        alt.components
            .get("house_number")
            .is_none_or(|n| agrees("house_number", n, &answer.house_number))
    }) {
        "wrong_house"
    } else if first
        .components
        .get("postcode")
        .is_some_and(|pc| !answer.postcode.is_empty() && !agrees("postcode", pc, &answer.postcode))
    {
        "wrong_postcode"
    } else {
        "pass"
    }
}

fn names_landmark(display: &str, wanted: &str) -> bool {
    let answer = display.split(',').next().unwrap_or("");
    if names_place(answer, wanted) {
        return true;
    }
    let answer = answer.to_lowercase();
    let wanted = wanted.to_lowercase();
    wanted
        .strip_suffix(" tér")
        .zip(answer.strip_suffix(" square"))
        .is_some_and(|(wanted, answer)| names_place(answer, wanted))
}

/// An answer's place name is the wanted one, compared transliterated and folded without spaces
/// ("풍계리" is "Punggye-ri"), or one of the languages of a name joined with " - " or "/"
/// ("Ixelles - Elsene"), or the Latin words of a name written in two scripts ("Balho بالهو"), or
/// the name without a qualifier in brackets ("Sola (Sol)").
fn names_place(answer: &str, wanted: &str) -> bool {
    let key = |name: &str| {
        opengeocoding::index::schema::fold(&deunicode::deunicode(name)).replace(' ', "")
    };
    let latin =
        |c: char| !c.is_alphabetic() || c < '\u{250}' || ('\u{1e00}'..'\u{1f00}').contains(&c);
    let latin_words: Vec<&str> = answer.split(' ').filter(|w| w.chars().all(latin)).collect();
    let wanted = key(wanted);
    !wanted.is_empty()
        && [answer, &latin_words.join(" ")]
            .into_iter()
            .chain(answer.split(" (").next())
            .chain(answer.split(" - "))
            .chain(answer.split('/'))
            .any(|name| key(name) == wanted)
}

/// Compares like with like: an answer scored without its places or house (by an evaluator that
/// predates those checks) against one scored with them counts what only the newer checks fail
/// as a pass on both sides. Only a locality (`level`) was checked for its name before houses were.
pub fn comparable<'a>(a: &'a Located, b: &'a Located, level: &str) -> (&'a str, &'a str) {
    let unnamed = a.places.is_none() || b.places.is_none();
    let unhoused = a.answer.is_none() || b.answer.is_none();
    let strip = |l: &'a Located| match l.class.as_str() {
        "wrong_place" if unnamed || (unhoused && level != "locality") => "pass",
        "no_house" | "wrong_house" | "wrong_postcode" if unhoused => "pass",
        c => c,
    };
    (strip(a), strip(b))
}

pub fn region_class(expect: &Expect, found: &Located) -> &'static str {
    locate_class(expect, true, found)
}

/// The first result of a ReverseGeocode response.
pub fn reversed(response: &Value) -> Located {
    let result = &response["results"][0];
    let address = &result["address"];
    let d = details(address);
    Located {
        answer: Some(Answer {
            layer: text(result, "layer").into(),
            house_number: text(d, "houseNumber").into(),
            road: text(d, "road").into(),
            postcode: text(d, "postcode").into(),
            point: coordinates(address)
                .unwrap_or_default()
                .map(|v| round(v, 6)),
        }),
        country: text(d, "countryCode").to_lowercase(),
        regions: region_codes(address).into_iter().collect(),
        places: Some(
            LOCALITY_KEYS
                .iter()
                .chain(&REGION_KEYS)
                .map(|key| text(d, key))
                .filter(|v| !v.is_empty())
                .map(String::from)
                .collect(),
        ),
        ..Default::default()
    }
}

/// The regions of a ResolveRegion response, which all lie in one country.
pub fn resolved(response: &Value) -> Located {
    let regions = response["regions"].as_array().cloned().unwrap_or_default();
    Located {
        country: regions
            .first()
            .map_or("", |r| text(r, "countryCode"))
            .to_lowercase(),
        regions: regions
            .iter()
            .map(|r| {
                format!(
                    "{}-{}",
                    text(r, "countryCode").to_uppercase(),
                    text(r, "adminCode")
                )
            })
            .collect(),
        ..Default::default()
    }
}

/// The suggestions of a SuggestAddress response, in order.
pub fn suggested(response: &Value) -> Vec<Suggested> {
    response["suggestions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| Suggested {
            kind: text(s, "type").into(),
            category: text(s, "category").into(),
            name: text(s, "displayName").into(),
            country: text(s, "countryCode").to_lowercase(),
            point: ["lat", "lon"].map(|k| round(s["geoCoordinates"][k].as_f64().unwrap_or(0.), 6)),
            ..Default::default()
        })
        .collect()
}

pub fn suggested_address(response: &Value) -> Vec<Suggested> {
    let mut found = suggested(response);
    for (s, raw) in found
        .iter_mut()
        .zip(response["suggestions"].as_array().into_iter().flatten())
    {
        s.id = text(raw, "id").into();
        s.unverified_suffix = text(raw, "unverifiedSuffix").into();
        s.point = coordinates(raw).unwrap_or_default();
    }
    found
}

/// Rounds the exact binary value through decimal formatting; `(x * 10^n).round()` can
/// round the other way after the inexact multiplication (51.1563185 -> 51.156319).
pub fn round(value: f64, digits: usize) -> f64 {
    format!("{value:.digits$}").parse().unwrap_or(value)
}

fn compact(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !(ch.is_whitespace() || *ch == '-' || ('\u{1c}'..='\u{1f}').contains(ch)))
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

pub fn details(response: &Value) -> &Value {
    &response["addressDetails"]
}

/// proto3 JSON omits zero floats; a present message with neither field is still a point at 0,0.
pub fn coordinates(response: &Value) -> Option<[f64; 2]> {
    let geo = response.get("geoCoordinates")?;
    Some([
        geo["lat"].as_f64().unwrap_or(0.),
        geo["lon"].as_f64().unwrap_or(0.),
    ])
}

pub fn region_codes(response: &Value) -> BTreeSet<String> {
    details(response)["regionCodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|code| text(code, "code").to_uppercase())
        .collect()
}

pub fn level_of(response: &Value) -> &'static str {
    let d = details(response);
    if text(d, "countryCode").is_empty() && coordinates(response).is_none() {
        return "none";
    }
    if !text(d, "houseNumber").is_empty() {
        return "house";
    }
    if !text(d, "houseName").is_empty() {
        return "building";
    }
    if !text(d, "road").is_empty() {
        return "street";
    }
    let postcode = text(d, "postcode");
    if !postcode.is_empty()
        && compact(text(response, "displayName")).starts_with(&compact(postcode))
    {
        return "postcode";
    }
    if LOCALITY_KEYS.iter().any(|key| !text(d, key).is_empty()) {
        return "locality";
    }
    // a territory answered as its own country is also listed as its region ("Puerto Rico")
    if REGION_KEYS
        .iter()
        .any(|key| !text(d, key).is_empty() && text(d, key) != text(d, "country"))
    {
        return "region";
    }
    "country"
}

/// Shapes a raw index JSON hit like a FullAddress so both are scored identically.
pub fn from_index(hit: &Value) -> Value {
    let mut address = serde_json::Map::new();
    let mut codes = vec![];
    for (key, value) in hit["address"].as_object().into_iter().flatten() {
        if key.contains("ISO3166-2") {
            codes.push(json!({ "code": value }));
        } else {
            let mut camel = String::new();
            let mut upper = false;
            for ch in key.chars() {
                if ch == '_' {
                    upper = true;
                } else if upper {
                    camel.extend(ch.to_uppercase());
                    upper = false;
                } else {
                    camel.push(ch);
                }
            }
            address.insert(camel, value.clone());
        }
    }
    address.insert("regionCodes".into(), Value::Array(codes));
    let mut response = json!({
        "displayName": text(hit, "display_name"),
        "addressDetails": address,
    });
    let number = |key: &str| text(hit, key).parse::<f64>().ok();
    if let (Some(lat), Some(lon)) = (number("lat"), number("lon")) {
        response["geoCoordinates"] = json!({ "lat": lat, "lon": lon });
    }
    response
}

fn score_one(expect: &Expect, response: &Value, confidence: bool) -> Score {
    let level = level_of(response);
    let mut result = Score {
        level,
        ..Default::default()
    };
    let done = |mut result: Score, class| {
        result.class = class;
        result
    };
    if expect.level == "none" {
        return done(
            result,
            if level == "none" {
                "pass"
            } else {
                "unexpected_result"
            },
        );
    }
    if level == "none" {
        return done(result, "abstain");
    }
    let d = details(response);
    let point = coordinates(response);
    if let (Some(expected), Some(point)) = (expect.point, point) {
        result.distance_km = Some(round(haversine(expected, point), 3));
    }
    if !expect
        .country
        .iter()
        .any(|c| *c == text(d, "countryCode").to_lowercase())
    {
        return done(result, "wrong_country");
    }
    let codes = region_codes(response);
    let expected: BTreeSet<_> = expect.region.iter().cloned().collect();
    // The country, or a region the place is in, holds the place: a coarse answer, not a miss
    // ("Hambok, Eritrea" answered with Eritrea, which the data has and the town not).
    let holds = match level {
        "country" => true,
        "region" => !codes.is_disjoint(&expected),
        _ => false,
    };
    if holds && rank(level) < rank(&expect.level) {
        return done(result, "too_coarse");
    }
    if expect.area.as_deref() == Some("region") && !codes.is_empty() && !expected.is_empty() {
        if codes.is_disjoint(&expected) {
            return done(result, "wrong_region");
        }
    } else if let Some(mut radius) = expect.radius_km.filter(|_| expect.level != "country") {
        if rank(level) < rank(&expect.level) {
            radius = radius.max(coarse_km(level).unwrap_or(radius));
        }
        let Some(distance) = result.distance_km else {
            return done(result, "abstain");
        };
        if distance > radius {
            let class = if distance > 100f64.max(2. * radius) {
                "far_miss"
            } else {
                "near_miss"
            };
            return done(result, class);
        }
    }
    if rank(level) < rank(&expect.level) {
        return done(result, "too_coarse");
    }
    if rank(level) > rank(expect.max_level.as_deref().unwrap_or("house")) {
        return done(result, "too_fine");
    }
    for (key, value) in &expect.components {
        let field = match key.as_str() {
            "house_number" => "houseNumber",
            "postcode" => "postcode",
            _ => continue,
        };
        let actual = text(d, field);
        if !actual.is_empty() && !agrees(key, value, actual) {
            result.flags.push(format!("{key}={actual:?}"));
            return done(result, "wrong_component");
        }
    }
    if !expected.is_empty() && rank(level) >= rank("region") {
        if codes.is_empty() {
            result.flags.push("region_codes_missing".into());
        } else if codes.is_disjoint(&expected) {
            return done(result, "wrong_region");
        }
    }
    if let Some(good) = expect.good_match.filter(|_| confidence)
        && response["goodMatch"].as_bool().unwrap_or(false) != good
    {
        // a house placed along its street's address range is right where it is placed, and never
        // confident
        let placed = good && response["interpolated"].as_bool().unwrap_or(false);
        return done(
            result,
            if placed {
                "interpolated"
            } else {
                "confidence_mismatch"
            },
        );
    }
    done(result, "pass")
}

/// An answer's house number or postcode is the expected one.
fn agrees(key: &str, expected: &str, actual: &str) -> bool {
    if key == "house_number" {
        // a house number as the index keys it: full-width digits as ASCII, without the 號/号
        // that only says "number" ("１１８號" is 118), and a Czech number with the type RÚIAN
        // gives it ("č.ev. 346" is evidential number 346)
        let key = opengeocoding::index::schema::number_key;
        let actual = key(actual);
        let untyped = ["č.p. ", "č.ev. "]
            .iter()
            .find_map(|t| actual.strip_prefix(t))
            .unwrap_or(&actual);
        return compact(untyped) == compact(&key(expected));
    }
    // a postcode is its letters and digits, as the index keeps it ("+218" is 218)
    let alphanumeric = |v: &str| -> String {
        v.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    if key == "postcode" && alphanumeric(actual) == alphanumeric(expected) {
        return true;
    }
    // a ZIP+4 is its ZIP, more precisely
    compact(actual) == compact(expected)
        || (key == "postcode"
            && actual.split_once('-').is_some_and(|(zip, four)| {
                compact(zip) == compact(expected)
                    && four.len() == 4
                    && four.bytes().all(|b| b.is_ascii_digit())
            }))
}

/// `confidence = false` ignores goodMatch, for raw backend hits that have none.
pub fn score(expect: Option<&Expect>, response: &Value, confidence: bool) -> Score {
    let Some(expect) = expect else {
        return Score {
            class: "unscored",
            level: level_of(response),
            ..Default::default()
        };
    };
    let mut best = expect
        .alternatives()
        .iter()
        .map(|alt| score_one(alt, response, confidence))
        .min_by_key(|score| severity(score.class))
        .unwrap_or_default();
    if critical(best.class) && response["goodMatch"].as_bool().unwrap_or(false) {
        best.flags.push("confident".into());
    }
    best
}

pub fn region_flags(response: &Value) -> Vec<String> {
    let d = details(response);
    let by_code: IndexMap<_, _> = d["regionCodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| (text(c, "code").to_uppercase(), c["adminLevel"].clone()))
        .collect();
    let regions = d["regions"].as_array().cloned().unwrap_or_default();
    let mut flags = vec![];
    if !by_code.is_empty() && regions.is_empty() {
        flags.push("enrichment_missing".into());
    }
    let code_of = |r: &Value| {
        format!(
            "{}-{}",
            text(r, "countryCode").to_uppercase(),
            text(r, "adminCode")
        )
    };
    let present: BTreeSet<_> = regions.iter().map(code_of).collect();
    for region in &regions {
        let code = code_of(region);
        if let Some(level) = by_code.get(&code)
            && *level != region["adminLevel"]
        {
            flags.push(format!(
                "region_level_mismatch:{code}:{level}!={}",
                region["adminLevel"]
            ));
        }
        let parent = text(region, "parentAdminCode").to_uppercase();
        if !parent.is_empty() && !present.contains(&parent) {
            flags.push(format!("parent_not_returned:{code}->{parent}"));
        }
    }
    flags
}

pub fn summary_of(response: &Value) -> Summary {
    let d = details(response);
    let field = |key| Some(text(d, key).to_owned());
    let mut regions: Vec<_> = d["regions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            format!(
                "{}-{}:{}",
                text(r, "countryCode").to_uppercase(),
                text(r, "adminCode"),
                r["adminLevel"].as_u64().unwrap_or(0)
            )
        })
        .collect();
    regions.sort();
    Summary {
        country: text(d, "countryCode").into(),
        level: level_of(response).into(),
        point: coordinates(response).map(|[lat, lon]| [round(lat, 5), round(lon, 5)]),
        good_match: response["goodMatch"].as_bool().unwrap_or(false),
        display_name: text(response, "displayName").into(),
        region_codes: region_codes(response).into_iter().collect(),
        regions: Some(regions),
        house_number: field("houseNumber"),
        road: field("road"),
        postcode: field("postcode"),
        locality: Some(
            LOCALITY_KEYS
                .iter()
                .map(|key| text(d, key))
                .find(|v| !v.is_empty())
                .unwrap_or("")
                .into(),
        ),
    }
}

pub const DRIFT_KINDS: [&str; 11] = [
    "gained",
    "lost",
    "country",
    "finer",
    "coarser",
    "moved",
    "nudged",
    "good_match",
    "components",
    "regions",
    "error",
];

/// Snapshots store coordinates at 3 decimals (about 100 m).
pub fn snapshot_point(point: [f64; 2]) -> [String; 2] {
    point.map(|v| format!("{v:.3}"))
}

/// Kinds of change between two records; display names alone are ignored.
pub fn drift(
    (a_error, a): (Option<&str>, Option<&Summary>),
    (b_error, b): (Option<&str>, Option<&Summary>),
) -> Vec<&'static str> {
    if a_error != b_error {
        return vec!["error"];
    }
    let empty = Summary::default();
    let (a, b) = (a.unwrap_or(&empty), b.unwrap_or(&empty));
    match (a.point, b.point) {
        (None, Some(_)) => return vec!["gained"],
        (Some(_), None) => return vec!["lost"],
        (None, None) => return vec![],
        _ => {}
    }
    let (pa, pb) = (a.point.unwrap_or_default(), b.point.unwrap_or_default());
    let mut kinds = vec![];
    if a.country != b.country {
        kinds.push("country");
    }
    if rank(&a.level) != rank(&b.level) {
        kinds.push(if rank(&b.level) > rank(&a.level) {
            "finer"
        } else {
            "coarser"
        });
    }
    if haversine(pa, pb) > 1. {
        kinds.push("moved");
    } else if snapshot_point(pa) != snapshot_point(pb) {
        kinds.push("nudged");
    }
    if a.good_match != b.good_match {
        kinds.push("good_match");
    }
    let differs = |x: &Option<String>, y: &Option<String>| x.is_some() && y.is_some() && x != y;
    if differs(&a.house_number, &b.house_number)
        || differs(&a.road, &b.road)
        || differs(&a.postcode, &b.postcode)
        || differs(&a.locality, &b.locality)
    {
        kinds.push("components");
    }
    if a.region_codes != b.region_codes
        || (a.regions.is_some() && b.regions.is_some() && a.regions != b.regions)
    {
        kinds.push("regions");
    }
    kinds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(cc: &str, lat: f64, lon: f64, good: bool, fields: Value) -> Value {
        let mut d = json!({ "countryCode": cc });
        d.as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        let name = d
            .as_object_mut()
            .unwrap()
            .remove("displayName")
            .unwrap_or(json!("x"));
        json!({ "displayName": name, "geoCoordinates": { "lat": lat, "lon": lon },
                "addressDetails": d, "goodMatch": good })
    }

    fn expect(value: Value) -> Expect {
        serde_json::from_value(value).unwrap()
    }

    fn class(e: &Expect, r: &Value) -> &'static str {
        score(Some(e), r, true).class
    }

    #[test]
    fn building_references_are_finer_than_streets_not_postal_house_numbers() {
        let building = full(
            "gl",
            63.1,
            -45.1,
            true,
            json!({"city":"Fjordhaven", "houseName":"B-345"}),
        );
        assert_eq!(level_of(&building), "building");
        let mut expected = expect(
            json!({"country":["gl"], "level":"street", "max_level":"house", "point":[63.1,-45.1], "radius_km":0.05, "good_match":true}),
        );
        assert_eq!(class(&expected, &building), "pass");
        let suggestions = suggested(
            &json!({"suggestions":[{"type":"building", "displayName":"B-345, Fjordhaven, Greenland", "countryCode":"gl", "geoCoordinates":{"lat":63.1,"lon":-45.1}}]}),
        );
        assert_eq!(suggest_rank(&expected, &suggestions), Some(1));
        expected.level = "house".into();
        assert_eq!(class(&expected, &building), "too_coarse");
        assert_eq!(suggest_rank(&expected, &suggestions), None);
        expected.level = "locality".into();
        assert_eq!(suggest_rank(&expected, &suggestions), None);
        expected.level = "street".into();
        expected.max_level = Some("street".into());
        assert_eq!(suggest_rank(&expected, &suggestions), None);
    }

    #[test]
    fn a_slash_number_is_not_either_endpoint() {
        for endpoint in ["21", "23"] {
            assert!(!agrees("house_number", "21/23", endpoint));
            assert!(!agrees("house_number", endpoint, "21/23"));
        }
    }

    #[test]
    fn scoring_classes() {
        let kyoto = expect(
            json!({"country": ["jp"], "level": "locality", "max_level": "house",
            "point": [35.0116, 135.7681], "radius_km": 15, "region": ["JP-26"], "good_match": true}),
        );
        let tokyo = full(
            "jp",
            35.677,
            139.764,
            true,
            json!({"city": "Tokyo", "regionCodes": [{"code": "JP-13"}]}),
        );
        let scored = score(Some(&kyoto), &tokyo, true);
        assert_eq!(scored.class, "far_miss");
        assert!(scored.flags.contains(&"confident".into()));
        let kyoto_ok = json!({"city": "Kyoto", "regionCodes": [{"code": "JP-26"}]});
        assert_eq!(
            class(&kyoto, &full("jp", 35.0, 135.76, true, kyoto_ok)),
            "pass"
        );
        assert_eq!(
            class(
                &kyoto,
                &full("jp", 35.0, 135.76, false, json!({"city": "Kyoto"}))
            ),
            "confidence_mismatch"
        );
        let mut placed = full("jp", 35.0, 135.76, false, json!({"city": "Kyoto"}));
        placed["interpolated"] = json!(true);
        assert_eq!(class(&kyoto, &placed), "interpolated");
        assert_eq!(
            score(
                Some(&kyoto),
                &full("jp", 35.0, 135.76, false, json!({"city": "Kyoto"})),
                false
            )
            .class,
            "pass"
        );
        let wrong_prefecture = json!({"city": "Kyoto", "regionCodes": [{"code": "JP-27"}]});
        assert_eq!(
            class(&kyoto, &full("jp", 35.0, 135.76, true, wrong_prefecture)),
            "wrong_region"
        );
        assert!(
            score(
                Some(&kyoto),
                &full("jp", 35.0, 135.76, true, json!({"city": "Kyoto"})),
                true
            )
            .flags
            .contains(&"region_codes_missing".into())
        );
        assert_eq!(
            class(
                &kyoto,
                &full("jp", 35.2, 135.8, true, json!({"city": "Kyoto"}))
            ),
            "near_miss"
        );
        assert_eq!(class(&kyoto, &json!({})), "abstain");
        let territory = json!({"country": "Guam", "state": "Guam"});
        assert_eq!(
            level_of(&full("gu", 13.4, 144.8, false, territory)),
            "country"
        );
        // the country, or the prefecture the city is in, holds it; another prefecture doesn't
        assert_eq!(
            class(&kyoto, &full("jp", 36.2, 138.25, false, json!({}))),
            "too_coarse"
        );
        let prefecture = |code: &str| json!({"state": "Kyoto", "regionCodes": [{"code": code}]});
        assert_eq!(
            class(
                &kyoto,
                &full("jp", 35.25, 135.44, false, prefecture("JP-26"))
            ),
            "too_coarse"
        );
        assert_eq!(
            class(
                &kyoto,
                &full("jp", 34.69, 135.5, false, prefecture("JP-27"))
            ),
            "near_miss"
        );
        let mut brussels = kyoto.clone();
        brussels.country = vec!["be".into()];
        assert_eq!(
            class(
                &brussels,
                &full("ca", 49.487, -98.919, true, json!({"city": "Bruxelles"}))
            ),
            "wrong_country"
        );

        let house = expect(
            json!({"country": ["us"], "level": "house", "max_level": "house",
            "point": [40.7479, -73.9851], "radius_km": 0.3,
            "components": {"house_number": "350", "postcode": "10118"}, "good_match": true}),
        );
        let fallback = full(
            "us",
            40.748,
            -73.986,
            false,
            json!({"postcode": "10118", "displayName": "10118, Manhattan", "suburb": "Manhattan"}),
        );
        assert_eq!(level_of(&fallback), "postcode");
        assert_eq!(class(&house, &fallback), "too_coarse");
        assert_eq!(
            class(
                &house,
                &full("us", 40.75, -73.99, false, json!({"road": "5th Avenue"}))
            ),
            "too_coarse"
        );
        assert_eq!(
            class(
                &house,
                &full("us", 40.80, -73.99, false, json!({"road": "5th Avenue"}))
            ),
            "near_miss"
        );
        let wrong_house = json!({"houseNumber": "352", "road": "5th Avenue", "postcode": "10118"});
        assert_eq!(
            class(&house, &full("us", 40.7479, -73.9851, true, wrong_house)),
            "wrong_component"
        );
        let right_house = json!({"houseNumber": "350", "road": "5th Avenue", "postcode": "10118"});
        assert_eq!(
            class(&house, &full("us", 40.7479, -73.9851, true, right_house)),
            "pass"
        );
        let mut written = house.clone();
        written
            .components
            .insert("house_number".into(), "３５０號".into());
        assert_eq!(
            class(
                &written,
                &full("us", 40.7479, -73.9851, true, json!({"houseNumber": "350"}))
            ),
            "pass"
        );
        assert_eq!(
            class(
                &written,
                &full("us", 40.7479, -73.9851, true, json!({"houseNumber": "352"}))
            ),
            "wrong_component"
        );
        for (number, want) in [("č.ev. 350", "pass"), ("č.ev. 352", "wrong_component")] {
            assert_eq!(
                class(
                    &house,
                    &full(
                        "us",
                        40.7479,
                        -73.9851,
                        true,
                        json!({"houseNumber": number})
                    )
                ),
                want
            );
        }
        let zip4 = json!({"houseNumber": "350", "road": "5th Avenue", "postcode": "10118-0110"});
        assert_eq!(
            class(&house, &full("us", 40.7479, -73.9851, true, zip4)),
            "pass"
        );
        let other = json!({"houseNumber": "350", "road": "5th Avenue", "postcode": "10119-0110"});
        assert_eq!(
            class(&house, &full("us", 40.7479, -73.9851, true, other)),
            "wrong_component"
        );

        let mut capped = kyoto.clone();
        capped.max_level = Some("postcode".into());
        let house_in_kyoto = json!({"houseNumber": "1", "road": "x", "city": "Kyoto"});
        assert_eq!(
            class(&capped, &full("jp", 35.0, 135.76, true, house_in_kyoto)),
            "too_fine"
        );
        let none = expect(json!({"level": "none"}));
        assert_eq!(class(&none, &json!({})), "pass");
        assert_eq!(class(&none, &tokyo), "unexpected_result");
        let mut alternative = kyoto.clone();
        alternative.point = Some([35.677, 139.764]);
        alternative.region = vec!["JP-13".into()];
        let either = Expect {
            any_of: Some(vec![kyoto.clone(), alternative]),
            ..Default::default()
        };
        assert_eq!(class(&either, &tokyo), "pass");

        let region = expect(
            json!({"country": ["de"], "level": "region", "max_level": "region", "area": "region",
            "point": [49.0, 11.4], "radius_km": 400, "region": ["DE-BY"], "good_match": true}),
        );
        let bavaria = json!({"state": "Bavaria", "regionCodes": [{"code": "DE-BY"}]});
        assert_eq!(
            class(&region, &full("de", 48.9, 11.4, true, bavaria)),
            "pass"
        );
        let hesse = json!({"state": "Hesse", "regionCodes": [{"code": "DE-HE"}]});
        assert_eq!(
            class(&region, &full("de", 48.9, 11.4, true, hesse)),
            "wrong_region"
        );
        let city_state = expect(
            json!({"country": ["hu"], "level": "region", "max_level": "house",
            "point": [47.4979, 19.0402], "radius_km": 15, "region": ["HU-BU"], "good_match": true}),
        );
        for budapest in [
            json!({"state": "Budapest", "regionCodes": [{"code": "HU-BU"}]}),
            json!({"region": "Budapest", "regionCodes": [{"code": "HU-BU"}]}),
        ] {
            assert_eq!(
                class(&city_state, &full("hu", 47.4979, 19.0402, true, budapest)),
                "pass"
            );
        }
        let pest = json!({"state": "Pest", "regionCodes": [{"code": "HU-PE"}]});
        assert_eq!(
            class(&city_state, &full("hu", 47.2, 19.4, true, pest)),
            "near_miss"
        );
        assert_eq!(score(None, &tokyo, true).class, "unscored");
    }

    #[test]
    fn raw_hits_and_region_flags() {
        let raw = from_index(
            &json!({"display_name": "Tokyo", "lat": "35.6", "lon": "139.7",
            "address": {"city": "Tokyo", "country_code": "jp", "house_number": "1", "ISO3166-2-lvl4": "JP-13"}}),
        );
        assert_eq!(text(details(&raw), "houseNumber"), "1");
        assert_eq!(region_codes(&raw), BTreeSet::from(["JP-13".to_string()]));
        let regions = json!({"addressDetails": {"regionCodes": [{"code": "DK-84", "adminLevel": 4}],
            "regions": [{"countryCode": "dk", "adminCode": "84", "adminLevel": 6, "parentAdminCode": "DK-1"}]}});
        assert_eq!(
            region_flags(&regions),
            [
                "region_level_mismatch:DK-84:4!=6",
                "parent_not_returned:DK-84->DK-1"
            ]
        );
    }

    #[test]
    fn drift_kinds() {
        let at = |lat| Summary {
            country: "fr".into(),
            level: "locality".into(),
            point: Some([1., lat]),
            ..Default::default()
        };
        assert_eq!(
            drift((None, Some(&at(1.))), (None, Some(&at(1.02)))),
            ["moved"]
        );
        assert_eq!(
            drift((None, Some(&at(1.))), (None, Some(&at(1.002)))),
            ["nudged"]
        );
        assert_eq!(
            drift((None, Some(&at(1.))), (None, Some(&at(1.0001)))),
            Vec::<&str>::new()
        );
        assert_eq!(drift((None, None), (None, Some(&at(1.)))), ["gained"]);
        assert_eq!(round(51.156_318_5, 6), 51.156_318);
        assert_eq!(
            drift((None, Some(&at(1.))), (Some("timeout"), None)),
            ["error"]
        );
        let mut finer = at(1.);
        finer.level = "house".into();
        finer.locality = Some("Paris".into());
        assert_eq!(
            drift((None, Some(&at(1.))), (None, Some(&finer))),
            ["finer"]
        );
    }

    #[test]
    fn reverse_and_region_answers_are_scored_by_country_and_region() {
        let place = |level: &str, region: &[&str]| Expect {
            level: level.into(),
            country: vec!["dk".into()],
            point: Some([55.67, 12.56]),
            region: region.iter().map(|r| r.to_string()).collect(),
            ..Default::default()
        };
        let reverse = json!({ "results": [{ "address": { "addressDetails": {
            "countryCode": "DK", "regionCodes": [{ "code": "dk-84" }] } } }] });
        let found = reversed(&reverse);
        assert_eq!(
            (found.country.as_str(), &found.regions[..]),
            ("dk", &["DK-84".to_string()][..])
        );
        assert_eq!(
            reverse_class(&place("locality", &["DK-84"]), None, &found, false),
            "pass"
        );
        assert_eq!(
            reverse_class(&place("locality", &["DK-81"]), None, &found, false),
            "wrong_region"
        );
        assert_eq!(
            reverse_class(&place("locality", &[]), None, &found, false),
            "pass"
        );
        let mut abroad = place("locality", &["DK-84"]);
        abroad.country = vec!["se".into()];
        assert_eq!(reverse_class(&abroad, None, &found, false), "wrong_country");
        assert_eq!(
            reverse_class(&abroad, None, &reversed(&json!({})), false),
            "empty"
        );
        // a house without its country is an answer, not none
        let countryless = reversed(&json!({ "results": [{ "layer": "address", "address": {
            "addressDetails": { "road": "Aspernstraße", "houseNumber": "119" } } }] }));
        assert_eq!(
            reverse_class(&abroad, None, &countryless, false),
            "wrong_country"
        );
        let failed = Located {
            error: Some("timeout".into()),
            ..Default::default()
        };
        assert_eq!(reverse_class(&abroad, None, &failed, false), "error");
        // the answer must name the town, in any case and accents, at any of its levels
        let street = reversed(&json!({ "results": [{ "address": { "addressDetails": {
            "countryCode": "al", "road": "Rruga Korça", "village": "Drenovë",
            "county": "Bashkia Korçë" } } }] }));
        let mut korce = place("locality", &[]);
        korce.country = vec!["al".into()];
        assert_eq!(
            reverse_class(&korce, Some("Korçë"), &street, false),
            "wrong_place"
        );
        assert_eq!(
            reverse_class(&korce, Some("drenove"), &street, false),
            "pass"
        );
        assert_eq!(
            reverse_class(&korce, Some("Bashkia Korce"), &street, false),
            "pass"
        );
        // a wrong region outranks it, and only a locality is checked for its name
        korce.region = vec!["AL-06".into()];
        assert_eq!(
            reverse_class(&korce, Some("Korçë"), &street, false),
            "wrong_region"
        );
        korce.region.clear();
        korce.level = "house".into();
        assert_eq!(
            reverse_class(&korce, Some("Korçë"), &street, false),
            "no_house"
        );
        // a saved answer without places, from an older run, is not checked for it
        let old = Located {
            country: "al".into(),
            ..Default::default()
        };
        korce.level = "locality".into();
        assert_eq!(reverse_class(&korce, Some("Korçë"), &old, false), "pass");
        let new = Located {
            class: "wrong_place".into(),
            places: Some(vec![]),
            ..Default::default()
        };
        let old = Located {
            class: "pass".into(),
            ..Default::default()
        };
        assert_eq!(comparable(&old, &new, "locality"), ("pass", "pass"));
        assert_eq!(
            comparable(&new, &new, "locality"),
            ("wrong_place", "wrong_place")
        );
        // an empty answer is a smaller failure than a wrong one
        assert!(locate_severity("empty") < locate_severity("wrong_place"));
        assert!(locate_severity("wrong_place") < locate_severity("wrong_region"));
        assert!(locate_severity("wrong_region") < locate_severity("wrong_country"));

        let resolve = json!({ "regions": [{ "countryCode": "dk", "adminCode": "84" }] });
        assert_eq!(
            region_class(&place("region", &["DK-84"]), &resolved(&resolve)),
            "pass"
        );
        assert_eq!(
            region_class(&place("region", &["DK-81"]), &resolved(&resolve)),
            "wrong_region"
        );
        assert_eq!(
            region_class(&place("region", &["DK-84"]), &resolved(&json!({}))),
            "empty"
        );

        assert!(reverse_applies(&place("locality", &[])));
        assert!(!reverse_applies(&place("region", &["DK-84"])));
        assert!(region_applies(&place("region", &["DK-84"])));
        assert!(!region_applies(&place("country", &[])));
        assert!(!region_applies(&place("locality", &[])));
        let any = Expect {
            any_of: Some(vec![place("locality", &[])]),
            ..Default::default()
        };
        assert!(reverse_applies(&any));
    }

    #[test]
    fn reverse_at_a_house_must_find_that_house_in_its_town() {
        let mut house = Expect {
            level: "house".into(),
            country: vec!["fr".into()],
            point: Some([48.85, 2.35]),
            radius_km: Some(0.15),
            places: vec!["Pont-de-Veyle".into(), "Bourg".into()],
            ..Default::default()
        };
        house
            .components
            .insert("house_number".into(), "7 bis".into());
        house.components.insert("postcode".into(), "01290".into());
        let answer = |number: &str, postcode: &str, lat: f64, town: &str| {
            reversed(&json!({ "results": [{ "layer": "address", "address": {
                "geoCoordinates": { "lat": lat, "lon": 2.35 },
                "addressDetails": { "countryCode": "fr", "houseNumber": number,
                    "postcode": postcode, "village": town } } }] }))
        };
        let class = |found: &Located, offset| reverse_class(&house, None, found, offset);
        assert!(names_place("Punggye-ri", "풍계리"));
        assert!(names_place("M'Tsangamboua", "Mtsangamboua"));
        assert!(names_place("Ixelles - Elsene", "Elsene"));
        assert!(names_place("Campezo / Kanpezu", "Kanpezu"));
        assert!(names_place("Balho بالهو", "Balho"));
        assert!(names_place("سيما Sima", "Sima"));
        assert!(names_place("Sola (Sol)", "Sola"));
        assert!(!names_place("Quartier Hadad حارة حداد", "Salal"));
        assert!(!names_place("Gangseo-gu", "서구"));
        assert!(!names_place("Saint-Paul", "Le Port"));
        let right = answer("7bis", "01290", 48.8501, "Pont-de-Veyle");
        assert_eq!(class(&right, false), "pass");
        assert_eq!(class(&answer("7bis", "", 48.8501, "bourg"), false), "pass");
        assert_eq!(
            class(&answer("7bis", "01290", 48.8501, "Mâcon"), false),
            "wrong_place"
        );
        assert_eq!(
            class(&answer("", "", 48.8501, "Pont-de-Veyle"), false),
            "no_house"
        );
        assert_eq!(
            class(&answer("9", "01290", 48.8501, "Pont-de-Veyle"), false),
            "wrong_house"
        );
        assert_eq!(
            class(&answer("7bis", "01290", 48.86, "Pont-de-Veyle"), false),
            "wrong_house"
        );
        assert_eq!(
            class(&answer("7bis", "01300", 48.8501, "Pont-de-Veyle"), false),
            "wrong_postcode"
        );
        // punctuation a source wrote into the postcode is not part of it
        let mut plus = house.clone();
        plus.components.insert("postcode".into(), "+01290".into());
        assert_eq!(reverse_class(&plus, None, &right, false), "pass");
        // from the offset point any house within the radius will do, but it must be a house
        assert_eq!(
            class(&answer("9", "01300", 48.8501, "Pont-de-Veyle"), true),
            "pass"
        );
        assert_eq!(
            class(&answer("9", "01290", 48.86, "Pont-de-Veyle"), true),
            "wrong_house"
        );
        assert_eq!(
            class(&answer("", "", 48.8501, "Pont-de-Veyle"), true),
            "no_house"
        );
        // a parcel's point may be nearer a neighbour
        let parcel = Expect {
            radius_km: Some(0.3),
            ..house.clone()
        };
        let parcel = |lat| reverse_class(&parcel, None, &answer("9", "01300", lat, "Bourg"), false);
        assert_eq!((parcel(48.8501), parcel(48.86)), ("pass", "wrong_house"));
        assert!(locate_severity("no_house") < locate_severity("empty"));
        assert!(locate_severity("empty") < locate_severity("wrong_house"));
        assert!(locate_severity("wrong_house") < locate_severity("wrong_place"));
        // an older run's answer has neither house nor, for a house, a place to compare
        let mut new = answer("9", "01290", 48.8501, "Pont-de-Veyle");
        new.class = "wrong_house".into();
        let old = Located {
            class: "pass".into(),
            country: "fr".into(),
            places: Some(vec!["Bourg".into()]),
            ..Default::default()
        };
        assert_eq!(class(&old, false), "pass");
        assert_eq!(comparable(&old, &new, "house"), ("pass", "pass"));
        new.class = "wrong_place".into();
        assert_eq!(comparable(&old, &new, "house"), ("pass", "pass"));
        assert_eq!(comparable(&old, &new, "locality"), ("pass", "wrong_place"));
        assert_eq!(
            comparable(&new, &new, "house"),
            ("wrong_place", "wrong_place")
        );
        // the offset point is 25 m away, in a direction fixed by the location
        let at = offset_point(&house, "ban:1").unwrap();
        assert!((haversine([48.85, 2.35], at) * 1000. - OFFSET_M).abs() < 0.05);
        assert_eq!(offset_point(&house, "ban:1"), Some(at));
        assert_ne!(offset_point(&house, "ban:2"), Some(at));
        house.level = "street".into();
        assert_eq!(offset_point(&house, "ban:1"), None);
    }

    #[test]
    fn coordinate_checks_include_number_aliases_but_not_ambiguous_places() {
        let mut road = Expect {
            level: "house".into(),
            country: vec!["dk".into()],
            region: vec!["DK-84".into()],
            point: Some([55., 12.]),
            ..Default::default()
        };
        road.components.insert("house_number".into(), "12-3".into());
        let mut lot = road.clone();
        lot.components.insert("house_number".into(), "45-6".into());
        let mut expect = Expect {
            any_of: Some(vec![road, lot]),
            ..Default::default()
        };
        assert!(reverse_applies(&expect));
        assert!(region_applies(&expect));
        let alternatives = expect.any_of.as_mut().unwrap();
        alternatives[1].point = Some([0., 0.]);
        assert!(!reverse_applies(&expect));
        assert!(!region_applies(&expect));
        let first = expect.any_of.as_ref().unwrap()[0].clone();
        for field in ["country", "region", "level", "error", "any_of"] {
            let mut other = first.clone();
            match field {
                "country" => other.country = vec!["kr".into()],
                "region" => other.region = vec!["DK-81".into()],
                "level" => other.level = "locality".into(),
                "error" => other.error = Some("invalid_argument".into()),
                _ => other.any_of = Some(vec![first.clone()]),
            }
            expect.any_of = Some(vec![first.clone(), other]);
            assert!(expected_place(&expect).is_none(), "{field}");
        }
        expect.any_of = Some(vec![]);
        assert!(expected_place(&expect).is_none());
    }

    #[test]
    fn landmark_names_reject_a_nearby_station() {
        let mut expect = Expect {
            country: vec!["hu".into()],
            level: "landmark".into(),
            point: Some([47.5, 19.05]),
            radius_km: Some(0.3),
            components: IndexMap::from([
                ("category".into(), "station".into()),
                ("name".into(), "Bajcsy-Zsilinszky út".into()),
            ]),
            ..Default::default()
        };
        let mut found = vec![Suggested {
            kind: "landmark".into(),
            category: "station".into(),
            name: "Deák Ferenc tér, Budapest, Hungary".into(),
            country: "hu".into(),
            point: [47.498, 19.05],
            ..Default::default()
        }];
        assert_eq!(suggest_rank(&expect, &found), None);
        found.push(Suggested {
            name: "BAJCSY ZSILINSZKY UT, Budapest, Hungary".into(),
            ..found[0].clone()
        });
        assert_eq!(suggest_rank(&expect, &found), Some(2));
        found[1].name = "Bajcsy-Zsilinszky út extension, Budapest, Hungary".into();
        assert_eq!(suggest_rank(&expect, &found), None);
        expect.components.shift_remove("name");
        assert_eq!(suggest_rank(&expect, &found), Some(1));
    }

    #[test]
    fn translated_square_requires_the_complete_proper_name() {
        assert!(names_landmark(
            "Fővám Square, Budapest, Hungary",
            "Fővám tér"
        ));
        assert!(names_landmark(
            "Rákóczi square, Budapest, Hungary",
            "Rákóczi tér"
        ));
        assert!(names_landmark(
            "Blaha Lujza square, Budapest, Hungary",
            "Blaha Lujza tér"
        ));
        assert!(!names_landmark(
            "Fővám square, Budapest, Hungary",
            "Rákóczi tér"
        ));
        assert!(!names_landmark(
            "Blaha Lujza square, Budapest, Hungary",
            "Fővám tér"
        ));
        assert!(!names_landmark(
            "Rákóczi street, Budapest, Hungary",
            "Rákóczi tér"
        ));
        assert!(!names_landmark(
            "Rákóczi square extension, Budapest, Hungary",
            "Rákóczi tér"
        ));
        assert!(!names_landmark("square, Budapest, Hungary", "tér"));
    }

    #[test]
    fn suggestions_rank_by_country_kind_and_radius() {
        let response = json!({ "suggestions": [
            { "type": "landmark", "category": "station", "displayName": "Paris Gare du Nord", "countryCode": "fr",
              "geoCoordinates": { "lat": 48.88, "lon": 2.355 } },
            { "type": "city", "displayName": "Paris, Texas", "countryCode": "us",
              "geoCoordinates": { "lat": 33.66, "lon": -95.55 } },
            { "type": "street", "displayName": "Rue de Paris", "countryCode": "fr",
              "geoCoordinates": { "lat": 48.86, "lon": 2.35 } },
            { "type": "city", "displayName": "Paris", "countryCode": "FR",
              "geoCoordinates": { "lat": 48.857, "lon": 2.352 } },
        ]});
        let found = suggested(&response);
        let mut paris = Expect {
            level: "locality".into(),
            country: vec!["fr".into()],
            point: Some([48.8566, 2.3522]),
            radius_km: Some(10.),
            ..Default::default()
        };
        // a landmark in the town is not the town
        assert_eq!(suggest_rank(&paris, &found), Some(4));
        paris.level = "street".into();
        assert_eq!(suggest_rank(&paris, &found), Some(3));
        paris.level = "landmark".into();
        assert_eq!(suggest_rank(&paris, &found), Some(1));
        paris.components.insert("category".into(), "museum".into());
        assert_eq!(suggest_rank(&paris, &found), None);
        paris.components.clear();
        paris.level = "house".into();
        assert_eq!(suggest_rank(&paris, &found), None);
        let house = json!({ "suggestions": [
            { "type": "address", "displayName": "1 Rue de Rivoli, Paris", "countryCode": "fr",
              "geoCoordinates": { "lat": 48.8566, "lon": 2.3522 } },
        ]});
        paris.level = "street".into();
        assert_eq!(suggest_rank(&paris, &suggested(&house)), Some(1));
        paris.max_level = Some("street".into());
        assert_eq!(suggest_rank(&paris, &suggested(&house)), None);
        let check = |want, rank| SuggestCheck {
            want,
            rank,
            ..Default::default()
        };
        assert_eq!(suggest_class(&check(2, Some(2))), "pass");
        assert_eq!(suggest_class(&check(1, Some(2))), "ranked_low");
        assert_eq!(suggest_class(&check(1, None)), "missing");
    }
}
