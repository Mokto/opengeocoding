use crate::index::*;
use regex::Regex;
use std::sync::LazyLock;

/// ISO 3166-2:IE's four provinces, above the counties that are Overture's Irish regions: code,
/// English and Irish name, and counties.
pub(in crate::index) const IRISH_PROVINCES: [(&str, &str, &str, &[&str]); 4] = [
    (
        "IE-C",
        "Connacht",
        "Connachta",
        &["G", "LM", "MO", "RN", "SO"],
    ),
    (
        "IE-L",
        "Leinster",
        "Laighin",
        &[
            "CW", "D", "KE", "KK", "LS", "LD", "LH", "MH", "OY", "WH", "WX", "WW",
        ],
    ),
    (
        "IE-M",
        "Munster",
        "An Mhumhain",
        &["CE", "CO", "KY", "LK", "TA", "WD"],
    ),
    ("IE-U", "Ulster", "Ulaidh", &["CN", "DL", "MN"]),
];

pub(crate) fn irish_province(county: &str) -> Option<&'static str> {
    let county = county.strip_prefix("IE-")?;
    let province = IRISH_PROVINCES.iter().find(|p| p.3.contains(&county))?;
    Some(province.0)
}

/// A place for each Irish province whose counties the index has, by code: Overture has no
/// provinces. It sits at the mean of its counties' points and is in no other place's chain, so
/// it changes no search; it gives the province a region row and answers `ie, <code>`.
pub(in crate::index) fn irish_provinces(
    places: &[Place],
    regions: &HashMap<String, u32>,
) -> Vec<(String, Place)> {
    IRISH_PROVINCES
        .iter()
        .filter_map(|&(code, en, ga, counties)| {
            let members: Vec<&Place> = counties
                .iter()
                .filter_map(|c| regions.get(&format!("IE-{c}")))
                .map(|&p| &places[p as usize])
                .collect();
            let first = members.first()?;
            let n = members.len() as f32;
            let bbox = members
                .iter()
                .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
                    [
                        b[0].min(p.bbox[0]),
                        b[1].min(p.bbox[1]),
                        b[2].max(p.bbox[2]),
                        b[3].max(p.bbox[3]),
                    ]
                });
            let names = format!("en={en}{SEP}ga={ga}");
            Some((
                code.to_string(),
                Place {
                    metadata: Arc::new(PlaceMetadata::new("macroregion", "", &first.cc, "")),
                    population: members.iter().map(|p| p.population).sum(),
                    x: members.iter().map(|p| p.x).sum::<f32>() / n,
                    y: members.iter().map(|p| p.y).sum::<f32>() / n,
                    bbox,
                    parent: first.parent,
                    primary: PlaceName::owned(en, &names),
                    en: Place::english(&names),
                    keys: NameKeys::new(en, &names),
                    city_like: false,
                    agglomeration: false,
                    settlement_twin: false,
                },
            ))
        })
        .collect()
}

pub fn eircode(query: &str) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(?:[ac-fhknprtv-y]\d{2}|d6w)[\s\x1c-\x1f]?[0-9ac-fhknprtv-y]{4}").unwrap()
    });
    let alphanum = |ch: char| ch.is_ascii_alphanumeric() || "İıſK".contains(ch);
    RE.find_iter(query)
        .find(|hit| {
            !query[..hit.start()]
                .chars()
                .next_back()
                .is_some_and(alphanum)
                && !query[hit.end()..].chars().next().is_some_and(alphanum)
        })
        .map(|hit| hit.as_str().to_owned())
        .unwrap_or_default()
}

/// Clears a postal district ("Dublin 8"), which some sources file as a street's postcode. An
/// answer off any street may be the district itself.
pub fn drop_district_postcode(country_code: &str, road: &str, postcode: &mut String) {
    if country_code == "ie" && !road.is_empty() && !crate::matching::postcode_fits("ie", postcode) {
        postcode.clear();
    }
}

/// "20/21 Arbutus Place" as "20 Arbutus Place", and that number: two neighbouring houses written
/// as one, of which the first answers when the pair has none.
pub fn first_of_pair(query: &str) -> Option<(String, &str)> {
    let (pair, rest) = query.trim_start().split_once(' ')?;
    let (first, second) = pair.split_once(['/', '-'])?;
    let apart = second
        .parse::<u32>()
        .ok()?
        .checked_sub(first.parse().ok()?)?;
    (1..=2)
        .contains(&apart)
        .then(|| (format!("{first} {rest}"), first))
}

/// `query` with the country only an Eircode states: "14 Cashel Avenue, Dublin 12, D12 WF4E".
pub fn with_country(query: &str) -> Option<String> {
    let last = query.rsplit(',').next()?;
    (crate::matching::country_named(last).is_empty()
        && query
            .split(',')
            .skip(1)
            .map(str::trim)
            .any(|part| !part.is_empty() && eircode(part) == part))
    .then(|| format!("{query}, Ireland"))
}

/// `query` with an Eircode written as a part of its own ("…, Killarney, V93 RX97, Ireland")
/// without its space: libpostal splits the spaced one, its routing key running into the road.
pub fn compact_eircode(query: &str) -> Option<String> {
    let parts: Vec<&str> = query.split(',').collect();
    let (last, middle) = parts.split_last()?;
    if crate::matching::country_named(last) != "ie" {
        return None;
    }
    let mut changed = false;
    let parts: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let code = part.trim();
            if i > 0 && i < middle.len() && code.contains(' ') && eircode(code) == code {
                changed = true;
                format!(" {}", code.replace(' ', ""))
            } else {
                part.to_string()
            }
        })
        .collect();
    changed.then(|| parts.join(","))
}
