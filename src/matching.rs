use crate::index::country::{co, ee, eh, es, id, mx, pt};
use crate::{
    index::{
        canon::{canon, is_canonical},
        schema::fold,
    },
    proto::opengeocoding::{AddressDetails, FullAddress},
};
use indexmap::IndexMap;
use regex::Regex;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

pub type ParsedAddress = IndexMap<String, String>;

#[derive(Deserialize)]
struct Reference {
    countries: HashMap<String, String>,
    country_names: HashMap<String, String>,
    #[serde(default)]
    overrides: HashMap<String, FullAddress>,
    region_countries: HashMap<String, String>,
    alpha_ranges: Vec<[u32; 2]>,
    printable_ranges: Vec<[u32; 2]>,
}

static REFERENCE: LazyLock<Reference> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/reference.json")))
        .expect("generated reference data")
});

/// A country code's CLDR English name ("es" → "Spain").
pub fn country_name(code: &str) -> Option<&'static str> {
    REFERENCE.country_names.get(code).map(String::as_str)
}

pub fn search_override(query: &str) -> Option<FullAddress> {
    REFERENCE.overrides.get(query).cloned()
}

pub fn printable(ch: char) -> bool {
    let code = ch as u32;
    let index = REFERENCE
        .printable_ranges
        .partition_point(|range| range[1] < code);
    REFERENCE
        .printable_ranges
        .get(index)
        .is_some_and(|range| range[0] <= code)
}

pub fn whitespace(ch: char) -> bool {
    ch.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&ch)
}

fn clean(value: &str, numbers: bool) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|&ch| {
            let code = ch as u32;
            let index = REFERENCE
                .alpha_ranges
                .partition_point(|range| range[1] < code);
            "-/ ".contains(ch)
                || whitespace(ch)
                || (numbers && ch.is_ascii_digit())
                || REFERENCE
                    .alpha_ranges
                    .get(index)
                    .is_some_and(|range| range[0] <= code)
        })
        .collect::<String>()
        .split(whitespace)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn transliterate(value: &str) -> String {
    deunicode::deunicode(value)
}

pub fn normalize_place(value: &str) -> String {
    clean(&transliterate(value).replace('-', " "), true)
}

pub fn normalize_postcode(value: &str) -> String {
    value
        .chars()
        // "20'000": some mapped postcodes group their digits
        .filter(|&ch| ch != '-' && ch != '\'' && !whitespace(ch))
        .collect::<String>()
        .to_lowercase()
}

/// Words that qualify a place name rather than identify it ("Valga city", "Town of Cambridge",
/// "Special Capital Region of Jakarta").
const QUALIFIERS: &[&str] = &[
    "and",
    "borough",
    "capital",
    "city",
    "district",
    "greater",
    "metropolitan",
    "municipality",
    "of",
    "region",
    "special",
    "taluka",
    "tehsil",
    "town",
    "township",
    "village",
];
/// Estonian town and municipality types, which follow the name and which the index keeps on some
/// names only ("Kärdla linn" beside "Kuressaare"): "Sillamäe" is "Sillamäe linn". Not "küla",
/// which ends other languages' names too (Serbian "Crvena Kula").
const TYPE_SUFFIXES: &[&str] = &["alev", "alevik", "linn", "linnaosa", "vald"];
/// CJK administrative suffixes: 大阪市 is Osaka, 京都府 is Kyoto Prefecture.
const CJK_SUFFIXES: &[char] = &['市', '府', '県', '县', '縣', '省', '郡', '町', '村'];

fn place_keys(value: &str) -> (String, String) {
    let trimmed = value.trim_end_matches(CJK_SUFFIXES);
    // Transliteration conflates distinct Han characters (大阪 Osaka and 大坂 both become "Da Ban").
    let cjk = |ch: char| matches!(ch, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}');
    if value.chars().any(cjk) {
        let key: String = trimmed
            .chars()
            .filter(|ch| !whitespace(*ch))
            .flat_map(char::to_lowercase)
            .collect();
        // a name written in two scripts ("屯門 Tuen Mun") is its Han name
        let core = key.chars().filter(|&ch| cjk(ch)).collect();
        return (key, core);
    }
    let normalized = normalize_place(if trimmed.is_empty() { value } else { trimmed });
    let words: Vec<_> = normalized.split(' ').collect();
    let start = words
        .iter()
        .position(|w| !QUALIFIERS.contains(w))
        .unwrap_or(words.len());
    let end = words
        .iter()
        .rposition(|w| !QUALIFIERS.contains(w) && !TYPE_SUFFIXES.contains(w))
        .map_or(start, |i| i + 1);
    // Spacing differs between transliterations (Hà Nội/Hanoi, 上海/Shanghai); Danish and Norwegian
    // "aa" is the older spelling of "å" (Aarhus/Århus).
    // "Mt. Gretna" is "Mount Gretna": the index's street-type canonicalization, applied to both.
    let compact = |words: &[&str]| {
        words
            .iter()
            .map(|w| canon(w).unwrap_or(w))
            .collect::<String>()
            .replace("aa", "a")
    };
    (compact(&words), compact(&words[start..end.max(start)]))
}

/// Whether two names denote the same place, ignoring qualifiers, spacing and script.
pub fn names_agree(expected: &str, actual: &str) -> bool {
    agrees_with(expected)(actual)
}

/// `names_agree` with `expected` folded once, for comparing it with many names.
pub fn agrees_with(expected: &str) -> impl Fn(&str) -> bool {
    let (expected, expected_core) = place_keys(expected);
    move |actual| {
        let (actual, actual_core) = place_keys(actual);
        !expected.is_empty()
            && (expected == actual || (!expected_core.is_empty() && expected_core == actual_core))
    }
}

pub fn expected_country(address: &ParsedAddress) -> String {
    country_named(part(address, "country"))
}

/// Common English names of countries that neither GeoNames nor CLDR list.
pub const COUNTRY_ALIASES: &[(&str, &str)] = &[
    ("britain", "gb"),
    ("burma", "mm"),
    ("great britain", "gb"),
    ("holland", "nl"),
    ("holy see", "va"),
    ("korea", "kr"),
    ("mainland china", "cn"),
    ("uae", "ae"),
];

/// The country the reference data (GeoNames, CLDR) or [`COUNTRY_ALIASES`] give `text` as a
/// name, or "".
pub fn country_named(text: &str) -> String {
    let stated = clean(text, false);
    // "Kingdom of Bahrain", "Republic of Korea": the form of state is not the name
    const FORMS: &[&str] = &[
        "kingdom of ",
        "republic of ",
        "state of ",
        "sultanate of ",
        "emirate of ",
        "commonwealth of ",
        "the ",
    ];
    // "Democratic Republic of Congo": the names have the article
    let with_article = stated.replacen(" of ", " of the ", 1);
    std::iter::once(stated.as_str())
        .chain(FORMS.iter().filter_map(|f| stated.strip_prefix(f)))
        .chain(std::iter::once(with_article.as_str()))
        .find_map(|name| {
            REFERENCE
                .countries
                .get(name)
                .map(String::as_str)
                .or_else(|| {
                    COUNTRY_ALIASES
                        .iter()
                        .find(|(alias, _)| *alias == name)
                        .map(|(_, cc)| *cc)
                })
        })
        .map(str::to_owned)
        .unwrap_or_default()
}

pub fn implied_country(address: &ParsedAddress) -> String {
    ["state", "state_district", "country_region"]
        .iter()
        .find_map(|key| {
            REFERENCE
                .region_countries
                .get(&clean(&transliterate(part(address, key)), false))
                .cloned()
        })
        .unwrap_or_default()
}

pub fn part<'a>(address: &'a ParsedAddress, key: &str) -> &'a str {
    address.get(key).map(String::as_str).unwrap_or("")
}

/// Repairs what libpostal gets wrong in a way that costs the whole lookup: a country-plate
/// prefix on a postcode ("SE-262 73", "L-1855"), a postcode glued to the town ("St Julians
/// STJ1000"), a locality abbreviation in front of the town ("г. Воронеж"), and a road that is
/// only a street type ("Dr." in "Dr. Nikiski", which would otherwise match any drive there).
pub fn tidy(address: &mut ParsedAddress) {
    static PLATE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Za-z]{1,2}\s?-\s?(\d)").unwrap());
    static GLUED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[a-z]{1,3}\d{2,}[a-z]*$").unwrap());
    static PLATE_ONLY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Za-z]{1,2}\s?-\s?\d{3,5}$").unwrap());
    // Only plates the data does not keep: Latvian postcodes are stored as "LV-1002".
    const PLATE_DROPPED: &[&str] = &[
        "se", "dk", "no", "fi", "de", "d-", "d ", "at", "a-", "a ", "ch", "lu", "l-", "l ", "be",
        "b-", "b ", "nl", "fr", "f-", "f ", "es", "it", "i-", "pl", "cz", "sk", "hu", "ro", "bg",
        "hr", "si", "pt", "gr", "ie",
    ];
    const LOCALITY: &[&str] = &["г.", "г", "гор.", "пос.", "пгт", "смт", "м."];
    const STREET_TYPES: &[&str] = &[
        "dr",
        "st",
        "rd",
        "ave",
        "blvd",
        "ln",
        "ct",
        "pl",
        "hwy",
        "ул",
        "улица",
        "вул",
        "вулиця",
        "пер",
        "просп",
        "пр-т",
        "наб",
        "ш",
    ];
    // "Dublin 4": a postal district numbered after its town, which libpostal files as a district
    // or a postcode of its own and leaves the street with no town.
    static DISTRICT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\p{L}[\p{L} .'-]{2,}?[\p{L}])\s+\d{1,2}[a-z]?$").unwrap());
    if part(address, "city").is_empty() {
        for key in ["city_district", "postcode"] {
            if let Some(town) = address
                .get(key)
                .and_then(|v| DISTRICT.captures(v))
                .map(|c| c[1].to_owned())
            {
                address.shift_remove(key);
                address.insert("city".into(), town);
                break;
            }
        }
    }
    // "L-1855" taken for the town
    if part(address, "postcode").is_empty()
        && let Some(city) = address
            .get("city")
            .filter(|c| PLATE_ONLY.is_match(c))
            .cloned()
    {
        address.shift_remove("city");
        address.insert("postcode".into(), city);
    }
    if let Some(code) = address.get_mut("postcode")
        && PLATE_DROPPED
            .iter()
            .any(|p| code.to_lowercase().starts_with(p))
    {
        *code = PLATE.replace(code, "$1").into_owned();
    }
    if let Some(city) = address.get("city").cloned() {
        let mut words: Vec<&str> = city.split(whitespace).filter(|w| !w.is_empty()).collect();
        if words.len() > 1 && LOCALITY.contains(&words[0]) {
            words.remove(0);
        }
        if words.len() > 1
            && part(address, "postcode").is_empty()
            && words.last().is_some_and(|w| GLUED.is_match(w))
        {
            let glued = words.pop().unwrap_or_default().to_owned();
            address.insert("postcode".into(), glued);
        }
        address.insert("city".into(), words.join(" "));
    }
    let only_type = |road: &str| {
        let words: Vec<String> = road
            .split(whitespace)
            .map(|w| w.trim_matches('.').to_lowercase())
            .filter(|w| !w.is_empty())
            .collect();
        !words.is_empty() && words.iter().all(|w| STREET_TYPES.contains(&w.as_str()))
    };
    if only_type(part(address, "road")) {
        address.shift_remove("road");
    }
}

pub fn recover_postcode(query: &str, address: &mut ParsedAddress) {
    let country = expected_country(address);
    let postcode = part(address, "postcode");
    if postcode.is_empty() || postcode_shape(&country, postcode) != Some(false) {
        return;
    }
    let mut codes = query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| postcode_shape(&country, p) == Some(true));
    if let Some(code) = codes.next()
        && codes.next().is_none()
    {
        address.insert("postcode".into(), code.into());
    }
}

pub fn create_query(address: &ParsedAddress, order: &[&str]) -> String {
    if order.is_empty() {
        return address.values().cloned().collect::<Vec<_>>().join(", ");
    }
    order
        .iter()
        .map(|key| part(address, key))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

static POSTCODE_SCHEMES: LazyLock<Vec<(Regex, Regex)>> = LazyLock::new(|| {
    [
        (
            r"^([a-z]{1,2}\d[a-z\d]?)(\d[a-z]{2})$",
            r"^[a-z]{1,2}\d[a-z\d]?$",
        ),
        (r"^(\d{4})[a-z]{2}$", r"^\d{4}$"),
        (
            r"^([abceghj-nprstvxy]\d[abceghj-nprstv-z])\d[abceghj-nprstv-z]\d$",
            r"^[abceghj-nprstvxy]\d[abceghj-nprstv-z]$",
        ),
        (r"^(\d{5})\d{4}$", r"^\d{5}$"),
        (
            r"^([ac-fhknprtv-y]\d{2})[0-9ac-fhknprtv-y]{4}$",
            r"^[ac-fhknprtv-y]\d{2}$",
        ),
    ]
    .iter()
    .map(|(full, short)| (Regex::new(full).unwrap(), Regex::new(short).unwrap()))
    .collect()
});

pub fn postcodes_compatible(expected: &str, actual: &str) -> bool {
    let left = normalize_postcode(expected);
    let right = normalize_postcode(actual);
    if left.is_empty() || right.is_empty() {
        return false;
    }
    if left == right {
        return true;
    }
    POSTCODE_SCHEMES.iter().any(|(full, short)| {
        let area = |value: &str| {
            if let Some(hit) = full.captures(value) {
                hit.get(1).map(|m| m.as_str().to_owned())
            } else if short.is_match(value) {
                Some(value.to_owned())
            } else {
                None
            }
        };
        let left_area = area(&left);
        left_area.is_some() && left_area == area(&right)
    })
}

pub fn country_matches(expected: &str, details: Option<&AddressDetails>) -> bool {
    expected.is_empty()
        || details.is_some_and(|d| {
            let actual = d.country_code.to_lowercase();
            // A sovereign holds its territories, but a stated territory holds only its own
            // places: "Chazeau, Guadeloupe" is not the Chazeau in the Loire.
            actual == expected
                || (filed_country(expected) == filed_country(&actual)
                    && (filed_country(expected) == expected || in_territory(expected, d)))
                || (expected == "eh" && eh::moroccan(d))
        })
}

pub fn numeric_place_supported(query: &str, found: &FullAddress) -> bool {
    let name = found.display_name.split(',').next().unwrap_or("").trim();
    if name.is_empty() || !name.chars().all(char::is_numeric) {
        return true;
    }
    let Some(d) = found.address_details.as_option() else {
        return false;
    };
    let places = [
        &d.city,
        &d.town,
        &d.village,
        &d.hamlet,
        &d.municipality,
        &d.suburb,
        &d.city_district,
        &d.neighbourhood,
        &d.quarter,
        &d.county,
        &d.state_district,
        &d.state,
        &d.province,
        &d.region,
    ];
    if !d.road.is_empty()
        || !d.house_number.is_empty()
        || !places.iter().any(|p| names_agree(name, p))
    {
        return true;
    }
    let countries: Vec<_> = query
        .split([',', ';'])
        .flat_map(|p| {
            let words: Vec<_> = p.split_whitespace().collect();
            (0..words.len()).map(move |at| country_named(&words[at..].join(" ")))
        })
        .filter(|c| !c.is_empty())
        .collect();
    if countries.iter().any(|cc| !country_matches(cc, Some(d))) {
        return false;
    }
    let written = format!(" {} ", normalize_place(query));
    !countries.is_empty()
        || places
            .into_iter()
            .map(String::as_str)
            .chain(std::iter::once(d.country.as_str()))
            .chain(
                d.regions
                    .iter()
                    .flat_map(|r| [r.local_name.as_str(), r.en_name.as_str()]),
            )
            .any(|parent| {
                let parent = normalize_place(parent);
                parent.chars().any(char::is_alphabetic) && written.contains(&format!(" {parent} "))
            })
}

/// Whether an answer filed under a territory's sovereign ("fr" for Réunion's places) lies in
/// that territory: by its ISO 3166-2 code, or for the Caribbean Netherlands, whose places carry
/// none, by its island.
fn in_territory(territory: &str, d: &AddressDetails) -> bool {
    let numbered: &[&str] = match territory {
        "re" => &["FR-974"],
        "gp" => &["FR-971"],
        "mq" => &["FR-972"],
        "gf" => &["FR-973"],
        "yt" => &["FR-976"],
        "sj" => &["NO-21", "NO-22"],
        "bq" => &["NL-BQ1", "NL-BQ2", "NL-BQ3"],
        _ => &[],
    };
    let own = format!("{}-{territory}", filed_country(territory));
    d.region_codes.iter().any(|r| {
        r.code.eq_ignore_ascii_case(&own) || numbered.iter().any(|c| r.code.eq_ignore_ascii_case(c))
    }) || (territory == "bq"
        && [&d.state, &d.region, &d.county].iter().any(|name| {
            ["Bonaire", "Sint Eustatius", "Saba"]
                .iter()
                .any(|island| names_agree(island, name))
        }))
}

/// The code a lookup or check knows an answer's country by: a territory's sovereign's ("us" for
/// Puerto Rico). Answers name Puerto Rico "pr", but the data files many of its streets, houses
/// and postcodes under the United States, as every answer did before, and postcode shapes and
/// street words are the sovereign's.
pub fn filed_country(cc: &str) -> &str {
    crate::index::sovereign(&cc.to_lowercase()).unwrap_or(cc)
}

pub fn postcode_agrees(expected: &str, details: Option<&AddressDetails>) -> bool {
    !expected.is_empty()
        && details
            .is_some_and(|d| !d.postcode.is_empty() && postcodes_compatible(expected, &d.postcode))
}

pub fn postcode_matches(expected: &str, details: Option<&AddressDetails>) -> bool {
    expected.is_empty()
        || details
            .is_none_or(|d| d.postcode.is_empty() || postcodes_compatible(expected, &d.postcode))
}

/// The query's first part names the candidate and a later part names its region: "Kriel,
/// Mpumalanga, South Africa" for the place Kriel in the province Mpumalanga, which libpostal
/// reads as a suburb Kriel in a town Mpumalanga. A name and its region agreeing is evidence
/// enough for the place whichever fields the parser chose.
pub fn named_in_region(query: &str, details: Option<&AddressDetails>) -> bool {
    let Some(d) = details else {
        return false;
    };
    let parts: Vec<&str> = query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| !p.is_empty())
        .collect();
    let Some((first, rest)) = parts.split_first() else {
        return false;
    };
    let agrees = agrees_with(first);
    let named = [&d.city, &d.town, &d.village, &d.municipality, &d.suburb]
        .iter()
        .any(|n| !n.is_empty() && agrees(n));
    // With a region stated, only the place in that region is named; with a lone country
    // ("Skopje, North Macedonia") the country is the evidence.
    // a territory's answer names it as its country, but only its sovereign's code counts
    let in_country = |part: &str| {
        (filed_country(&d.country_code).eq_ignore_ascii_case(&d.country_code)
            && names_agree(part, &d.country))
            || (!d.country_code.is_empty()
                && expected_country(&parsed_country(part))
                    == filed_country(&d.country_code).to_lowercase())
    };
    let in_region = |part: &str| {
        [
            &d.state,
            &d.province,
            &d.region,
            &d.county,
            &d.state_district,
        ]
        .iter()
        .any(|r| !r.is_empty() && (names_agree(part, r) || admin_name_agrees(part, r)))
    };
    named
        && rest
            .iter()
            .any(|part| in_region(part) || (rest.len() == 1 && in_country(part)))
}

/// "San Juan" is "San Juan Province": the region's name without its administrative word.
pub fn admin_name_agrees(stated: &str, region: &str) -> bool {
    const WORDS: &[&str] = &[
        "province",
        "department",
        "county",
        "state",
        "prefecture",
        "governorate",
        "canton",
        "oblast",
        "voivodeship",
        "territory",
    ];
    let name = normalize_place(region);
    let words: Vec<&str> = name.split(' ').collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() && WORDS.contains(last) => {
            normalize_place(stated) == rest.join(" ")
        }
        _ => false,
    }
}

/// The stated town is the candidate's own city, town, village or municipality, not a suburb it
/// is filed under.
pub fn town_named(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let expected = part(address, "city");
    let agrees = agrees_with(expected);
    !expected.is_empty()
        && details.is_some_and(|d| {
            [&d.city, &d.town, &d.village, &d.municipality]
                .iter()
                .filter(|s| !s.is_empty())
                .any(|s| agrees(s))
        })
}

pub fn city_agrees(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let expected = part(address, "city");
    if expected.is_empty() {
        return false;
    }
    let Some(d) = details else {
        return false;
    };
    let agrees = agrees_with(expected);
    // A suburb the index files under its town ("Blairgowrie" in Johannesburg) is its own name
    // when no road or house narrows it; with one, the suburb only says where the road is. A
    // fragment of a few letters ("C" of "Fraser Valley C") names no suburb.
    let own_area = d.road.is_empty()
        && d.house_number.is_empty()
        && normalize_place(expected).chars().count() >= 3;
    [&d.city, &d.town, &d.village, &d.municipality]
        .into_iter()
        .chain(
            own_area
                .then_some([&d.suburb, &d.city_district, &d.neighbourhood])
                .into_iter()
                .flatten(),
        )
        .filter(|s| !s.is_empty())
        .any(|s| agrees(s) || (d.country_code == "id" && id::locality_name(expected, s)))
}

/// The stated postcode is the candidate's and the stated town names a place above the
/// candidate's own locality. The index files a house under its borough or locality: "10719
/// Berlin" is in Charlottenburg-Wilmersdorf of the state Berlin, and "1165 København K" in the
/// suburb København. Without the postcode this would accept any house in a same-named region.
pub fn postcode_place_agrees(
    address: &ParsedAddress,
    postcode: &str,
    details: Option<&AddressDetails>,
) -> bool {
    let expected = part(address, "city");
    let Some(d) = details else {
        return false;
    };
    if expected.is_empty()
        || postcode.is_empty()
        || d.postcode.is_empty()
        || normalize_postcode(postcode) != normalize_postcode(&d.postcode)
    {
        return false;
    }
    // Danish postal districts ("København K", "Frederiksberg C") end in one letter.
    let words: Vec<_> = expected.split(whitespace).collect();
    let undistricted = match words.split_last() {
        Some((last, rest)) if !rest.is_empty() && last.chars().count() == 1 => rest.join(" "),
        _ => expected.to_owned(),
    };
    [
        &d.state,
        &d.county,
        &d.state_district,
        &d.suburb,
        &d.city_district,
        &d.borough,
        &d.district,
    ]
    .iter()
    .filter(|s| !s.is_empty())
    .any(|s| names_agree(expected, s) || names_agree(&undistricted, s))
}

/// Every suburb or district the query states is one of the candidate's places.
pub fn suburb_agrees(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    ["suburb", "city_district"]
        .iter()
        .map(|key| part(address, key))
        .filter(|stated| !stated.is_empty())
        .all(|stated| {
            let agrees = agrees_with(stated);
            details.is_some_and(|d| {
                [
                    &d.city,
                    &d.town,
                    &d.village,
                    &d.municipality,
                    &d.suburb,
                    &d.city_district,
                    &d.neighbourhood,
                    &d.borough,
                    &d.district,
                    &d.quarter,
                ]
                .iter()
                .any(|name| !name.is_empty() && agrees(name))
            })
        })
}

pub fn region_agrees(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let Some(d) = details else {
        return false;
    };
    ["state", "state_district", "country_region"]
        .iter()
        .map(|key| part(address, key))
        .filter(|s| !s.is_empty())
        .any(|s| {
            let expected = normalize_place(s);
            [
                &d.state,
                &d.province,
                &d.region,
                &d.county,
                &d.state_district,
            ]
            .iter()
            .filter(|s| !s.is_empty())
            .any(|name| normalize_place(name) == expected)
        })
}

pub fn road_agrees(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let (road, house) = (part(address, "road"), part(address, "house_number"));
    let Some(d) = details else {
        return false;
    };
    !road.is_empty()
        && !house.is_empty()
        && !d.road.is_empty()
        && !d.house_number.is_empty()
        && (roads_agree(road, &d.road)
            || ((road_expansions(road, filed_country(&d.country_code))
                .iter()
                .any(|expanded| road_key(expanded) == road_key(&d.road))
                || (filed_country(&d.country_code).eq_ignore_ascii_case("mx")
                    && mx::same_street(road, &d.road)))
                && country_matches(&expected_country(address), Some(d))))
        && {
            let key = |n: &str| {
                let n = if d.country_code.eq_ignore_ascii_case("co") {
                    let n = n.trim_start_matches(['#', ' ']);
                    co::colombian_plate(n).unwrap_or_else(|| n.to_owned())
                } else {
                    n.to_owned()
                };
                crate::index::schema::number_key(&n.split(whitespace).collect::<String>())
            };
            crate::index::same_number(&key(house), &key(&d.house_number))
        }
}

pub(crate) fn road_expansions(road: &str, cc: &str) -> Vec<String> {
    if cc.eq_ignore_ascii_case("us") {
        return crate::index::country::us::full_road(road)
            .into_iter()
            .collect();
    }
    if cc.eq_ignore_ascii_case("pt") {
        return pt::ctt_road(road);
    }
    if cc.eq_ignore_ascii_case("ee") {
        return ee::full_road(road).into_iter().collect();
    }
    if cc.eq_ignore_ascii_case("co") {
        return co::bogota_road(road).into_iter().collect();
    }
    if cc.eq_ignore_ascii_case("mx") {
        return mx::bare_road(road).into_iter().collect();
    }
    if cc.eq_ignore_ascii_case("es") {
        return es::registry_road(road).into_iter().collect();
    }
    if cc.eq_ignore_ascii_case("za") {
        let road = normalize_place(road);
        return [(" straat", " street"), (" street", " straat")]
            .iter()
            .filter_map(|(from, to)| road.strip_suffix(from).map(|stem| format!("{stem}{to}")))
            .collect();
    }
    let german = ["ch", "de", "at"]
        .iter()
        .any(|c| cc.eq_ignore_ascii_case(c));
    if german {
        let road = normalize_place(road);
        let (prefix, word) = road.rsplit_once(' ').unwrap_or(("", &road));
        if !word.ends_with("strasse") {
            let mut found = vec![];
            // Correct the long suffix before the analyzer shortens an intact compound to …str.
            for width in 6..=8 {
                let Some(at) = word.len().checked_sub(width).filter(|&at| at > 2) else {
                    continue;
                };
                let Some((stem, suffix)) = word.split_at_checked(at) else {
                    continue;
                };
                if suffix.starts_with('s')
                    && stem.chars().all(char::is_alphabetic)
                    && crate::index::misspelt_word(suffix, "strasse")
                {
                    found.push(format!("{prefix} {stem}strasse").trim_start().to_owned());
                }
            }
            if !found.is_empty() {
                return found;
            }
        }
    }
    let (short, full): (&str, &[&str]) = match cc {
        "fr" | "FR" => ("r", &["rue"]),
        "no" | "NO" => ("vn", &["veien", "vegen"]),
        "nl" | "NL" => ("ln", &["laan"]),
        _ if german => ("str", &["strasse"]),
        _ => return vec![],
    };
    if short == "r" {
        return normalize_place(road)
            .strip_prefix("r ")
            .map(|rest| vec![format!("rue {rest}")])
            .unwrap_or_default();
    }
    // Full names like Solhavn and Koeln are not compound abbreviations.
    let marker = format!("{short}.");
    let road = road.to_lowercase();
    let Some((stem, rest)) = road.split_once(&marker) else {
        return vec![];
    };
    if !stem.ends_with(char::is_alphabetic) || rest.contains(&marker) {
        return vec![];
    }
    let stem = normalize_place(stem);
    let rest = normalize_place(rest);
    if !stem.rsplit(' ').next().is_some_and(|word| {
        word.chars().count() >= (if german { 2 } else { 3 })
            && word.chars().all(char::is_alphabetic)
    }) {
        return vec![];
    }
    full.iter()
        .map(|suffix| format!("{stem}{suffix} {rest}").trim_end().to_owned())
        .collect()
}

/// One road, or one with a single word misspelt as the index corrects it: "West 54th Srteet" is
/// the candidate's "West 54th Street" when the index found it by that correction.
pub(crate) fn roads_agree(typed: &str, found: &str) -> bool {
    if (!typed.is_ascii() || !found.is_ascii())
        && (typed.contains(['路', '街', '道', '段', '巷', '弄'])
            || found.contains(['路', '街', '道', '段', '巷', '弄']))
    {
        let typed = fold(typed);
        return !typed.is_empty() && typed == fold(found);
    }
    if ee::initials_agree(typed, found, road_key) {
        return true;
    }
    if crate::index::country::lt::initials_agree(typed, found) {
        return true;
    }
    let (typed, found) = (road_key(typed), road_key(found));
    if typed == found {
        return true;
    }
    let (a, b): (Vec<&str>, Vec<&str>) = (typed.split(' ').collect(), found.split(' ').collect());
    let differing: Vec<_> = a.iter().zip(&b).filter(|(x, y)| x != y).collect();
    a.len() == b.len() && matches!(&differing[..], [(x, y)] if crate::index::misspelt_word(x, y))
}

/// A road name with its type and direction words canonicalized ("S 5th Street" and "South 5th
/// Street" are one road).
fn road_key(road: &str) -> String {
    let road = normalize_place(road);
    let mut words: Vec<&str> = road.split(' ').map(|w| canon(w).unwrap_or(w)).collect();
    // Polish "ulica" ("ul."): some sources name a street with it, most without
    if words.len() > 1 && words[0] == "ul" {
        words.remove(0);
    }
    words.join(" ")
}

/// Articles and prepositions a street's name is written with or without ("Calle de Serrano" is
/// the register's "CALLE SERRANO", "Carrer d'en Grassot" its "CL GRASSOT").
const NAME_PARTICLES: &[&str] = &[
    "a", "al", "d", "da", "das", "de", "dei", "del", "della", "dels", "den", "der", "des", "di",
    "do", "dos", "du", "el", "els", "en", "het", "i", "l", "la", "las", "le", "les", "lo", "los",
    "n", "na", "of", "ses", "the", "van", "von", "y",
];

/// Whether `text` has no word of a script written without spaces between words (Thai, Burmese,
/// Khmer, Korean, Chinese, Japanese), whose words these rules cannot tell apart.
pub(crate) fn spaced(text: &str) -> bool {
    !text.chars().any(|c| {
        matches!(c as u32, 0x0e00..=0x0eff | 0x1000..=0x109f | 0x1100..=0x11ff | 0x1780..=0x17ff
            | 0x3040..=0x30ff | 0x3130..=0x318f | 0x3400..=0x4dbf | 0x4e00..=0x9fff
            | 0xac00..=0xd7af | 0xf900..=0xfaff)
    })
}

/// A street name's words as the index reads them, an elided article apart ("d'Aragó").
fn name_words(name: &str) -> Vec<String> {
    fold(&name.replace(['\'', '\u{2019}'], " "))
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// A word that tells a street apart: a number, or a word of three letters or more that is not a
/// type, a direction, a title or an article, which writers add and drop. A register's two-letter
/// codes ("AC" in Bogotá, "CR" for a county road) are types too.
pub(crate) fn significant(word: &str) -> bool {
    word.bytes().any(|b| b.is_ascii_digit())
        || (word.chars().count() > 2
            && !NAME_PARTICLES.contains(&word)
            && !is_canonical(word)
            && canon(word).is_none())
}

/// How many significant words of `found`, a street's name, `typed` lacks: "Gran Vía" lacks
/// "Sureste" of "AV GRAN VIA DEL SURESTE", not "Calle" of "CALLE GRAN VIA". A word typed one
/// letter off, abbreviated ("Jr" for "Junior") or run together with others ("Hauptstr",
/// "BlueCedar") is there.
pub(crate) fn extra_name_words(typed: &str, found: &str) -> usize {
    // "A. Lauteri", "R. de Rivoli", "J F Kennedy": an initial, not the "s" of "s/n" or the "A"
    // of "A Coruña"
    let initials: Vec<char> = typed
        .split(|c: char| !c.is_alphanumeric() && c != '.')
        .filter_map(|w| {
            let mut letters = w.chars();
            let (first, rest) = (letters.next()?, letters.as_str());
            let letter = first.to_lowercase().to_string();
            let initial = first.is_alphabetic()
                && (rest == "."
                    || (rest.is_empty()
                        && !is_canonical(&letter)
                        && !NAME_PARTICLES.contains(&letter.as_str())));
            initial
                .then(|| fold(&first.to_string()).chars().next())
                .flatten()
        })
        .collect();
    let typed = name_words(typed);
    // "jr" for "junior": the letters in order, from the first
    let shortens = |short: &str, long: &str| {
        let mut rest = long.chars();
        short.len() < long.len()
            && short.chars().next() == long.chars().next()
            && short.chars().all(|c| rest.any(|l| l == c))
    };
    let words = name_words(found);
    (0..words.len())
        .filter(|&i| {
            let w = words[i].as_str();
            significant(w)
                && !initials.iter().any(|&c| w.starts_with(c))
                && !typed.iter().any(|t| {
                    // a word written as one of the name's is not also a typo or an abbreviation
                    // of another: "rue" is "Rue Bani Ritoune"'s "Rue", not its "Ritoune"
                    let fuzzy = !words.contains(t);
                    t == w
                        || (fuzzy && crate::index::misspelt_word(t, w))
                        || (fuzzy
                            && t.len() > 1
                            && t.chars().all(char::is_alphabetic)
                            && shortens(t, w))
                        // a run of the name's words, this one among them
                        || (0..=i).any(|from| {
                            (i..words.len()).any(|to| {
                                to > from && words[from..=to].concat() == *t
                                    || to == from && t.starts_with(w)
                            })
                        })
                })
        })
        .count()
}

/// Whether `query`, whose parse names the street `road`, names the street `found` an answer gives,
/// not some of its words only: "Gran Vía 28, Madrid" is not "AV GRAN VIA DEL SURESTE 28". Judged
/// only when one of the street's names (several can be joined in one, "Calle Ercilla / Ercilla
/// kalea", "ESTRADA VICINAL 4 (ou ESTRADA VICINAL 8)") holds every significant word of `road`, a
/// name among them: a street found by another
/// of its names, a register's code or an expansion ("IL-84" for "State Route 84") is not this
/// case.
pub fn road_named_by(query: &str, road: &str, found: &str) -> bool {
    if !spaced(found) || !spaced(query) {
        return true;
    }
    let typed: Vec<String> = name_words(road)
        .into_iter()
        .filter(|w| significant(w))
        .collect();
    let holding: Vec<&str> = found
        .split(['/', '(', ';'])
        .flat_map(|n| n.split(" - "))
        .filter(|name| {
            let words = name_words(name);
            typed.iter().all(|t| words.contains(t))
        })
        .collect();
    // a number alone ("IL-84", "Calle 5") is held by every route and alias of that number
    !typed.iter().any(|w| w.chars().any(char::is_alphabetic))
        || holding.is_empty()
        || holding
            .iter()
            .any(|name| extra_name_words(query, name) == 0)
}

/// "s/n" ("sin número", "sem número"): the address has no house number.
pub fn no_house_number(number: &str) -> bool {
    matches!(
        number.trim().to_lowercase().as_str(),
        "s/n" | "s / n" | "s-n" | "s.n."
    )
}

/// The stated house, road and postcode all equal the candidate's. A town the input names
/// wrongly or not at all (a trailing "IDX", a merged municipality's old village) can't outweigh
/// that.
pub fn house_road_postcode(
    address: &ParsedAddress,
    postcode: &str,
    details: Option<&AddressDetails>,
) -> bool {
    road_agrees(address, details)
        && details.is_some_and(|d| {
            !postcode.is_empty()
                && !d.postcode.is_empty()
                && normalize_postcode(postcode) == normalize_postcode(&d.postcode)
        })
}

pub fn same_postcode_country(
    country: &str,
    postcode: &str,
    details: Option<&AddressDetails>,
) -> bool {
    !country.is_empty()
        && !postcode.is_empty()
        && details.is_some_and(|d| {
            !d.postcode.is_empty()
                && country_matches(country, Some(d))
                && normalize_postcode(postcode) == normalize_postcode(&d.postcode)
        })
}

/// British, Canadian, Dutch, Irish and Portuguese postcodes in full, which name a few buildings
/// rather than an area.
static UNIT_POSTCODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-Z]{1,2}\d[A-Z\d]?\d[A-Z]{2}|[A-Z]\d[A-Z]\d[A-Z]\d|\d{4}[A-Z]{2}|[A-Z]\d{2}[0-9A-Z]{4}|\d{7})$")
        .unwrap()
});

/// A [`UNIT_POSTCODE`] with letters, of which open data lacks most; one of digits alone may be
/// another country's area.
pub fn unit_postcode(postcode: &str) -> bool {
    let code = normalize_postcode(postcode).to_uppercase();
    code.contains(|c: char| c.is_ascii_uppercase()) && UNIT_POSTCODE.is_match(&code)
}

pub fn choose_candidate(
    address: &ParsedAddress,
    country: &str,
    postcode: &str,
    candidates: &[FullAddress],
) -> Option<(usize, &'static str)> {
    // A region that only repeats the town ("Delhi" is a town and a state, "Tokyo" a city and a
    // prefecture) says nothing of the country: it would let a same-named place abroad outweigh
    // the country stated ("Tokyo, United States" is not Japan's).
    let city = part(address, "city");
    let repeated: Vec<&str> = ["state", "state_district", "country_region"]
        .into_iter()
        .filter(|key| {
            !city.is_empty()
                && !part(address, key).is_empty()
                && names_agree(city, part(address, key))
        })
        .collect();
    let mut alone;
    let address = if repeated.is_empty() {
        address
    } else {
        alone = address.clone();
        for key in repeated {
            alone.shift_remove(key);
        }
        &alone
    };
    let implied = implied_country(address);
    let contradicts = !implied.is_empty() && implied != country;
    let country_ok = |item: &FullAddress| {
        country_matches(country, item.address_details.as_option())
            && (!contradicts || region_agrees(address, item.address_details.as_option()))
    };
    let prefer = |hits: Vec<usize>, tier| {
        hits.iter()
            .copied()
            .find(|&i| country_ok(&candidates[i]))
            .map(|i| (i, "country"))
            .or_else(|| {
                if !contradicts {
                    // another country's place of that name, in the region stated (or none)
                    hits.iter()
                        .copied()
                        .find(|&i| {
                            state_consistent(address, candidates[i].address_details.as_option())
                        })
                        .map(|i| (i, tier))
                } else {
                    hits.iter()
                        .copied()
                        .find(|&i| {
                            candidates[i].address_details.as_option().is_some_and(|d| {
                                filed_country(&d.country_code).to_lowercase() == implied
                                    && region_agrees(address, Some(d))
                            })
                        })
                        .map(|i| (i, tier))
                }
            })
    };
    let postcode_city = candidates
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            postcode_agrees(postcode, item.address_details.as_option())
                && city_agrees(address, item.address_details.as_option())
        })
        .map(|(i, _)| i)
        .collect();
    if let Some(hit) = prefer(postcode_city, "postcode_city") {
        return Some(hit);
    }
    // "1 Plaza La Fuente, Muro de Aguas, 26587": an area postcode several villages share is
    // centred on one of them; for an address not found, the stated village or town (not a city,
    // which holds several postcodes), with no postcode of its own to contradict it and near that
    // centre, agrees with both. A unit postcode ("SW8 1JQ") is finer than any village.
    let area_postcode = !part(address, "house_number").is_empty()
        && !UNIT_POSTCODE.is_match(&normalize_postcode(postcode).to_uppercase());
    let centres: Vec<(f32, f32)> = candidates
        .iter()
        .filter(|_| area_postcode)
        .filter(|item| postcode_agrees(postcode, item.address_details.as_option()))
        .filter_map(|item| item.geo_coordinates.as_option().map(|g| (g.lat, g.lon)))
        .collect();
    let city_near_postcode = candidates
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            let details = item.address_details.as_option();
            details.is_some_and(|d| d.postcode.is_empty() && d.city.is_empty())
                && city_agrees(address, details)
                && item.geo_coordinates.as_option().is_some_and(|g| {
                    centres.iter().any(|&(lat, lon)| {
                        ((g.lon - lon) * lat.to_radians().cos()).hypot(g.lat - lat) * 111.2 < 10.0
                    })
                })
        })
        .map(|(i, _)| i)
        .collect();
    if let Some(hit) = prefer(city_near_postcode, "postcode_city") {
        return Some(hit);
    }
    if postcode.is_empty() {
        let road_city = candidates
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                road_agrees(address, item.address_details.as_option())
                    && city_agrees(address, item.address_details.as_option())
            })
            .map(|(i, _)| i)
            .collect();
        if let Some(hit) = prefer(road_city, "road_city") {
            return Some(hit);
        }
        if contradicts
            && let Some((i, _)) = candidates.iter().enumerate().find(|(_, item)| {
                item.address_details.as_option().is_some_and(|d| {
                    filed_country(&d.country_code).to_lowercase() == implied
                        && region_agrees(address, Some(d))
                        && (part(address, "city").is_empty() || city_agrees(address, Some(d)))
                })
            })
        {
            return Some((
                i,
                if part(address, "city").is_empty() {
                    "region"
                } else {
                    "city_region"
                },
            ));
        }
    }
    // "Multan, 66000, Punjab": a postcode in another region does not outweigh the stated
    // town there, when that town is a candidate. The postcode still wins when it is in the
    // stated region, or when nothing in that region was found.
    let region_stated = ["state", "state_district", "country_region"]
        .iter()
        .any(|key| !part(address, key).is_empty());
    if region_stated && !postcode.is_empty() {
        let in_region: Vec<usize> = candidates
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                let details = item.address_details.as_option();
                city_agrees(address, details) && state_consistent(address, details)
            })
            .map(|(i, _)| i)
            .collect();
        let elsewhere = candidates.iter().any(|item| {
            let details = item.address_details.as_option();
            postcode_agrees(postcode, details) && !state_consistent(address, details)
        });
        if elsewhere && let Some(hit) = prefer(in_region, "city_region") {
            return Some(hit);
        }
    }
    if let Some((i, _)) = candidates.iter().enumerate().find(|(_, item)| {
        country_ok(item)
            && (postcode.is_empty() || postcode_agrees(postcode, item.address_details.as_option()))
    }) {
        return Some((i, "country"));
    }
    if postcode.is_empty()
        && !contradicts
        && let Some((i, _)) = candidates.iter().enumerate().find(|(_, item)| {
            region_agrees(address, item.address_details.as_option())
                && city_agrees(address, item.address_details.as_option())
        })
    {
        return Some((i, "city_region"));
    }
    // A mistyped postcode ("312 Lowell Street, Lexington, MA 02423" for 02421): the house, road
    // and town still agree. Only after every candidate holding the postcode has been refused,
    // and only in the stated country or the stated region's: elsewhere, it is a namesake
    // street's ("41 Cedar Avenue, Hamilton HM 12, Bermuda" is not the one in Ontario).
    if !postcode.is_empty() {
        let road_city = candidates
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                (contradicts || country_ok(item))
                    && house_road_city(address, item.address_details.as_option())
            })
            .map(|(i, _)| i)
            .collect();
        return prefer(road_city, "road_city");
    }
    None
}

/// House number, road and town all agree with the parsed address. Beside an exact house and
/// road, a town that is the candidate's with more words ("Bad Soden-Salmünster" for the village
/// Bad Soden it merged) counts too.
pub fn house_road_city(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    road_agrees(address, details)
        && (city_agrees(address, details) || city_related(address, details))
}

/// One of the town names is the other's first words.
fn city_related(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let expected = normalize_place(part(address, "city"));
    let Some(d) = details else {
        return false;
    };
    let within = |long: &str, short: &str| {
        short.len() >= 5
            && long
                .strip_prefix(short)
                .is_some_and(|rest| rest.starts_with(' '))
    };
    !expected.is_empty()
        && [&d.city, &d.town, &d.village, &d.municipality]
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| normalize_place(s))
            .any(|actual| within(&expected, &actual) || within(&actual, &expected))
}

/// "82A AV MERCIER, ..." as "82 A AV MERCIER, ..." and the number "82A": the parser reads a
/// suffixed number glued to it as part of the road, and spaced as the house.
pub fn spaced_house_suffix(query: &str) -> Option<(String, String)> {
    static GLUED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*([0-9]+)([A-Za-z])\s").unwrap());
    let c = GLUED.captures(query)?;
    let rest = &query[c.get(2)?.end()..];
    Some((
        format!("{} {}{rest}", &c[1], &c[2]),
        format!("{}{}", &c[1], &c[2]),
    ))
}

/// A postcode a spreadsheet stripped the leading zero from ("Boston  2110") or wrote spaced
/// ("Nice 06 000") as the query with its five digits and those digits. The token that opens the
/// query is a house number, never one.
pub fn restored_postcode(query: &str) -> Option<(String, String)> {
    static CODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|[\s,])([0-9]{4}|[0-9]{2} [0-9]{3})(?:[\s,]|$)").unwrap()
    });
    if query.chars().count() > 256 {
        return None;
    }
    let code = CODE.captures_iter(query).filter_map(|c| c.get(1)).last()?;
    if query[..code.start()].trim().is_empty() {
        return None;
    }
    let digits = match code.as_str().replace(' ', "") {
        d if d.len() == 4 => format!("0{d}"),
        d => d,
    };
    Some((
        format!("{}{digits}{}", &query[..code.start()], &query[code.end()..]),
        digits,
    ))
}

/// Whether a word is an English street type ("Blvd.", "Street,").
fn street_type(word: &str) -> bool {
    const TYPES: &[&str] = &[
        "street",
        "st",
        "avenue",
        "ave",
        "boulevard",
        "blvd",
        "road",
        "rd",
        "drive",
        "dr",
        "lane",
        "ln",
        "court",
        "ct",
        "place",
        "pl",
        "way",
        "parkway",
        "pkwy",
        "highway",
        "hwy",
        "circle",
        "cir",
        "terrace",
        "ter",
        "trail",
        "trl",
        "square",
        "sq",
    ];
    let w: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
    TYPES.contains(&w.to_lowercase().as_str())
}

/// The query variants, each with the words naming its street, then the house number and ZIP.
pub type StreetTypeRetries = (Vec<(String, Vec<String>)>, String, String);

/// A US query whose street type may be wrong ("1276 North Clybourn Street" for the Avenue): the
/// query without each of its first two street-type words and the words that name the street
/// before it (directions aside), with its house number and five-digit ZIP. The number and ZIP
/// confirm the street found, and its name must still hold those words.
pub fn without_street_type(query: &str) -> Option<StreetTypeRetries> {
    static ZIP: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|[\s,])([0-9]{5})(?:-?[0-9]{4})?(?:[\s,]|$)").unwrap());
    const DIRECTIONS: &[&str] = &[
        "n",
        "s",
        "e",
        "w",
        "ne",
        "nw",
        "se",
        "sw",
        "north",
        "south",
        "east",
        "west",
        "northeast",
        "northwest",
        "southeast",
        "southwest",
    ];
    if query.chars().count() > 256 {
        return None;
    }
    let zip = ZIP.captures_iter(query).last()?.get(1)?.as_str().to_owned();
    let words: Vec<&str> = query.split_whitespace().collect();
    let number = *words.first()?;
    if !number.bytes().all(|b| b.is_ascii_digit()) || number.len() > 6 {
        return None;
    }
    let fold = |w: &str| {
        w.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    };
    let variants: Vec<(String, Vec<String>)> = (2..words.len() - 1)
        .filter(|&i| street_type(words[i]))
        .take(2)
        .filter_map(|i| {
            let name: Vec<String> = words[1..i]
                .iter()
                .map(|w| fold(w))
                .filter(|w| !w.is_empty() && !DIRECTIONS.contains(&w.as_str()))
                .collect();
            if name.is_empty() {
                return None;
            }
            let mut kept: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
            let comma = kept[i].ends_with(',');
            kept.remove(i);
            if comma {
                kept[i - 1].push(',');
            }
            Some((kept.join(" "), name))
        })
        .collect();
    (!variants.is_empty()).then(|| (variants, number.to_owned(), zip))
}

/// A US query with a bare unit letter between its street type and its town ("9123 KIEFER BLVD A
/// SACRAMENTO CA 95826"), which the parser reads into the town: the query without it, with its
/// house number and five-digit ZIP, which together confirm the house found.
pub fn without_stray_unit(query: &str) -> Option<(String, String, String)> {
    static ZIP: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:^|[\s,])([0-9]{5})(?:-?[0-9]{4})?(?:[\s,]|$)").unwrap());
    if query.chars().count() > 256 {
        return None;
    }
    let zip = ZIP.captures_iter(query).last()?.get(1)?.as_str().to_owned();
    let words: Vec<&str> = query.split_whitespace().collect();
    let number = *words.first()?;
    if !number.bytes().all(|b| b.is_ascii_digit()) || number.len() > 6 {
        return None;
    }
    let letter = |w: &str| {
        let w = w.strip_suffix(',').unwrap_or(w);
        w.len() == 1 && w.bytes().all(|b| b.is_ascii_alphabetic())
    };
    let at = (3..words.len().saturating_sub(1))
        .find(|&i| letter(words[i]) && street_type(words[i - 1]))?;
    let comma = words[at].ends_with(',');
    let kept: Vec<String> = (words.iter().enumerate())
        .filter(|(i, _)| *i != at)
        .map(|(i, w)| match (comma && i + 1 == at, w.ends_with(',')) {
            (true, false) => format!("{w},"),
            _ => (*w).to_owned(),
        })
        .collect();
    Some((kept.join(" "), number.to_owned(), zip))
}

/// "308 - 310 Fernhill Road, …" or "Fernhill Road 308 - 310, …" as "308-310", and that number:
/// the parser reads a spaced range as one number "308 310", which no house has.
pub fn joined_house_range(query: &str) -> Option<(String, String)> {
    static SPACED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|\s)([0-9]{1,5})(?:\s+[-–]\s*|\s*[-–]\s+)([0-9]{1,5})(?:,|\s|$)").unwrap()
    });
    let street = query.split(',').next()?;
    let c = SPACED.captures(street)?;
    let number = format!("{}-{}", &c[1], &c[2]);
    let (from, to) = (c.get(1)?.start(), c.get(2)?.end());
    Some((
        format!("{}{number}{}", &query[..from], &query[to..]),
        number,
    ))
}

/// `query` without a part that only says which flat on which floor ("TOP APT"), which the
/// parser reads as more than that.
pub fn without_flat_part(query: &str) -> Option<String> {
    let flat = |w: &String| matches!(w.as_str(), "apt" | "apartment" | "flat");
    let level = |w: &String| {
        matches!(
            w.as_str(),
            "top"
                | "ground"
                | "first"
                | "second"
                | "third"
                | "upper"
                | "lower"
                | "basement"
                | "floor"
        )
    };
    let parts: Vec<&str> = query.split(',').collect();
    let kept: Vec<&str> = parts
        .iter()
        .enumerate()
        .filter(|(i, part)| {
            let words: Vec<String> = part
                .split_whitespace()
                .map(|w| w.trim_matches('.').to_lowercase())
                .collect();
            *i == 0
                || !(words.iter().any(flat)
                    && words.iter().any(level)
                    && words.iter().all(|w| flat(w) || level(w)))
        })
        .map(|(_, part)| *part)
        .collect();
    (kept.len() < parts.len()).then(|| kept.join(","))
}

/// `query` without the whitespace-separated words equal to `word` (case and dots aside).
pub fn without_word(query: &str, word: &str) -> String {
    let key = word.trim_matches('.').to_lowercase();
    query
        .split(whitespace)
        .filter(|t| t.trim_matches(['.', ',']).to_lowercase() != key)
        .collect::<Vec<_>>()
        .join(" ")
}

/// `query` with each parenthesised remark ("Waldbronn (Reichenbach)", "Runkel-Dehrn (Germany)")
/// turned into a comma-separated part, or dropped when `keep` is false; None without one. The
/// parser files the remark inside the neighbouring field and then nothing matches.
pub fn without_parentheses(query: &str, keep: bool) -> Option<String> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\(([^()]*)\)").unwrap());
    RE.is_match(query).then(|| {
        RE.replace_all(query, |c: &regex::Captures| {
            if keep {
                format!(", {}", c[1].trim())
            } else {
                String::new()
            }
        })
        .into_owned()
    })
}

/// `query` with a leading region code moved behind the place it was fused with
/// ("NJ, WILLIAMSTOWN, United States", which libpostal reads as one state). A country
/// code ("CA, Toronto, Canada") and a postcode ("PA, 19560") are left alone. None when
/// the query does not start with such a code.
pub fn place_before_region_code(query: &str) -> Option<String> {
    let parts: Vec<&str> = query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| !p.is_empty())
        .collect();
    let (code, place) = (parts.first().copied()?, parts.get(1).copied()?);
    if code.len() != 2
        || !code.chars().all(|c| c.is_ascii_alphabetic())
        || place.chars().any(|c| c.is_ascii_digit())
        || place.chars().count() <= 2
        || !expected_country(&parsed_country(code)).is_empty()
    {
        return None;
    }
    let mut out = vec![place, code];
    out.extend_from_slice(&parts[2..]);
    Some(out.join(", "))
}

/// `query` with a comma put before a country named at its end without one ("Dublin 2 Ireland"),
/// which libpostal reads as a house and a town; None when no country ends it that way.
pub fn comma_before_country(query: &str) -> Option<String> {
    const ADJECTIVES: &[&str] = &["new", "south", "north", "west", "east", "republic", "of"];
    let (head, tail) = query.rsplit_once(',').unwrap_or(("", query));
    let words: Vec<&str> = tail.split(whitespace).filter(|w| !w.is_empty()).collect();
    (1..words.len().min(4)).rev().find_map(|n| {
        let (rest, country) = words.split_at(words.len() - n);
        let country = country.join(" ");
        let named = !country.chars().any(char::is_numeric)
            && !expected_country(&parsed_country(&country)).is_empty()
            && !ADJECTIVES.contains(&rest[rest.len() - 1].to_lowercase().as_str());
        let head = if head.is_empty() {
            String::new()
        } else {
            format!("{head},")
        };
        named.then(|| {
            format!("{head} {}, {country}", rest.join(" "))
                .trim()
                .to_owned()
        })
    })
}

fn comma_parts(query: &str) -> Vec<&str> {
    query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| !p.is_empty())
        .collect()
}

/// A country named in `part` by four letters or more ("EE. UU."), not by a code ("CA").
fn names_country(part: &str) -> bool {
    part.chars().filter(|c| c.is_alphabetic()).count() >= 4 && !country_named(part).is_empty()
}

/// "…, EE. UU.": a last part that names a country in a form libpostal cuts up ("EE." a country,
/// "UU." a state), as the country's English name.
pub fn english_country(query: &str) -> Option<String> {
    let (head, last) = query.rsplit_once(',')?;
    if !names_country(last) {
        return None;
    }
    let name = country_name(&country_named(last))?;
    (normalize_place(name) != normalize_place(last)).then(|| format!("{head}, {name}"))
}

/// "Taubaté/SP", "Beyoğlu/İstanbul": two places joined by a slash, as two parts.
pub fn slash_as_comma(query: &str) -> Option<String> {
    static SLASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\p{L})\s*/\s*(\p{L})").unwrap());
    SLASH
        .is_match(query)
        .then(|| SLASH.replace_all(query, "$1, $2").into_owned())
}

/// `query` with the town of each part after the street (its words after a postcode) renamed by
/// `rename`: "22303 Hamburg-Barmbek" as "22303 Hamburg". A lone part, or one before a country,
/// is a town too. None when nothing is renamed.
pub fn with_towns(query: &str, rename: impl Fn(&str) -> Option<String>) -> Option<String> {
    let parts = comma_parts(query);
    let lone = parts.len() == 1 || (parts.len() == 2 && names_country(parts[1]));
    let mut changed = false;
    let renamed: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            let words: Vec<&str> = part.split(whitespace).filter(|w| !w.is_empty()).collect();
            let lead = words
                .iter()
                .take_while(|w| w.chars().any(|c| c.is_ascii_digit()))
                .count();
            let town = words[lead..].join(" ");
            match (i > 0 || lone)
                .then(|| rename(&town))
                .flatten()
                .filter(|t| !t.is_empty() && *t != town)
            {
                Some(new) => {
                    changed = true;
                    let mut out = words[..lead].to_vec();
                    out.push(&new);
                    out.join(" ")
                }
                None => part.to_string(),
            }
        })
        .collect();
    changed.then(|| renamed.join(", "))
}

/// "Charleroi Boulevard Joseph Tirou 139, 6000 Charleroi": a place written before the street and
/// number that a later part names again, without it.
pub fn without_leading_place(query: &str) -> Option<String> {
    let (first, rest) = query.split_once(',')?;
    let words: Vec<&str> = first.split(whitespace).filter(|w| !w.is_empty()).collect();
    let lead = *words.first()?;
    let later: Vec<String> = rest
        .split([',', ' ', '/'])
        .filter(|w| !w.is_empty())
        .map(normalize_place)
        .collect();
    (words.len() >= 3
        && words[1..]
            .iter()
            .any(|w| w.chars().any(|c| c.is_ascii_digit()))
        && lead.chars().all(char::is_alphabetic)
        && lead.chars().count() >= 3
        && later.contains(&normalize_place(lead)))
    .then(|| format!("{},{rest}", words[1..].join(" ")))
}

/// Words a listing writes after an address, before the contact details or hours that follow.
/// Several are also a village's name somewhere ("Phone" in Laos, "Tel" in Azerbaijan).
// ponytail: a fixed list; a label missing from it stays, unless it is a part of its own that
// names no place.
const TRAILING_LABELS: &[&str] = &[
    "available",
    "call",
    "contact",
    "direct",
    "email",
    "fax",
    "hours",
    "hubungi",
    "kami",
    "mon",
    "open",
    "phone",
    "sold",
    "tel",
    "visítanos",
];

fn label(word: &str) -> bool {
    let word = word
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    TRAILING_LABELS.contains(&word.as_str())
}

/// "…, Fukuoka, 802-0978 TEL": the last part without up to two words after its place or postcode
/// that are a label, a symbol or a phone number's opening "(512". Not a country's words: "New
/// Zealand" is no "New".
pub fn without_trailing_words(query: &str) -> Option<String> {
    let (head, last) = query.rsplit_once(',')?;
    if !country_named(last).is_empty() {
        return None;
    }
    let mut words: Vec<&str> = last.split(whitespace).filter(|w| !w.is_empty()).collect();
    let before = words.len();
    while words.len() > 1 && before - words.len() < 2 {
        let word = words[words.len() - 1];
        let junk = !word.chars().any(char::is_alphanumeric) || word.starts_with('(') || label(word);
        if !junk {
            break;
        }
        words.pop();
    }
    (words.len() < before).then(|| format!("{head}, {}", words.join(" ")))
}

/// "…, CA 94040, 650", "…, NS B1R 1B5, Phone": a last part that is a label, or no place, country
/// or postcode (`is_place` says which names a place), dropped. The query keeps at least two parts.
pub fn without_trailing_part(query: &str, is_place: impl Fn(&str) -> bool) -> Option<String> {
    let parts = comma_parts(query);
    let (&last, rest) = parts.split_last()?;
    let digits = last.chars().filter(char::is_ascii_digit).count();
    let junk = if digits > 0 {
        digits <= 3 && !last.chars().any(char::is_alphabetic)
    } else {
        country_named(last).is_empty()
            && (last.split(whitespace).all(|w| w.is_empty() || label(w)) || !is_place(last))
    };
    (rest.len() >= 2 && junk).then(|| rest.join(", "))
}

/// "150007, Ивановская область, г. Иваново, …": the query without a part that is only a number
/// of four digits or more, a postcode the data may place elsewhere than the stated town. A part
/// without digits that names a place (`is_place`) has to remain: without a town, the postcode is
/// all that places the street.
pub fn without_number_parts(query: &str, is_place: impl Fn(&str) -> bool) -> Option<String> {
    let parts = comma_parts(query);
    if !parts
        .iter()
        .any(|p| !p.chars().any(char::is_numeric) && !names_country(p) && is_place(p))
    {
        return None;
    }
    let kept: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|p| {
            !(p.chars().filter(char::is_ascii_digit).count() >= 4
                && p.chars()
                    .all(|c| c.is_ascii_digit() || c == '-' || whitespace(c)))
        })
        .collect();
    (kept.len() < parts.len() && kept.len() >= 2).then(|| kept.join(", "))
}

/// "St.Petersburg, ul. Rubinshteyna 29/28": a town (`is_place`) written before the street, moved
/// after it and before a country that ends the query.
pub fn town_last(query: &str, is_place: impl Fn(&str) -> bool) -> Option<String> {
    let parts = comma_parts(query);
    let (&first, rest) = parts.split_first()?;
    if rest.is_empty()
        || first.chars().any(char::is_numeric)
        || !rest.iter().any(|p| p.chars().any(char::is_numeric))
        || !is_place(first)
    {
        return None;
    }
    let mut out = rest.to_vec();
    let at = if rest.len() > 1 && names_country(rest[rest.len() - 1]) {
        out.len() - 1
    } else {
        out.len()
    };
    out.insert(at, first);
    Some(out.join(", "))
}

pub fn without_country(query: &str, address: &ParsedAddress) -> String {
    let country = normalize_place(part(address, "country"));
    if country.is_empty() {
        return String::new();
    }
    let stripped = query
        .split(',')
        .map(|s| s.trim_matches(whitespace))
        .filter(|s| !s.is_empty() && normalize_place(s) != country)
        .collect::<Vec<_>>()
        .join(", ");
    if stripped == query {
        String::new()
    } else {
        stripped
    }
}

/// `query` without the comma parts that only repeat another: the same text ("Kyiv, Kyiv,
/// Ukraine"), the same text without its postcode ("Madrid, Madrid 28007"), or a country by its
/// code beside its name ("Delhi, IN, India"). The parser reads such a repeat as one fused word
/// or as a region that contradicts the country (IN is Indiana), and nothing then matches. None
/// when no part repeats.
pub fn without_redundant_parts(query: &str) -> Option<String> {
    let parts: Vec<&str> = query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| !p.is_empty())
        .collect();
    let last = parts.len().checked_sub(1)?;
    // as written, not transliterated: "Варна, Varna" is left to the parser as before
    let written = |text: &str| {
        text.to_lowercase()
            .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let keys: Vec<String> = parts.iter().map(|p| written(p)).collect();
    let countries: Vec<String> = parts
        .iter()
        .map(|p| expected_country(&parsed_country(p)))
        .collect();
    let unnumbered: Vec<String> = parts
        .iter()
        .map(|p| {
            let words: Vec<_> = p
                .split(whitespace)
                .filter(|w| !w.chars().any(char::is_numeric))
                .collect();
            written(&words.join(" "))
        })
        .collect();
    let redundant = |i: usize| {
        keys[i].chars().any(char::is_alphabetic)
            && (0..parts.len()).filter(|&j| j != i).any(|j| {
                let ends_country = |k: usize| k == last && !countries[k].is_empty();
                if keys[i] == keys[j] {
                    // the later copy goes, unless it is the country that ends the address
                    if i < j {
                        ends_country(j)
                    } else {
                        !ends_country(i)
                    }
                } else if !countries[i].is_empty() && countries[i] == countries[j] {
                    keys[i].len() <= 3 && keys[i].len() < keys[j].len()
                } else {
                    unnumbered[j] == keys[i] && keys[j] != keys[i]
                }
            })
    };
    let kept: Vec<&str> = (0..parts.len())
        .filter(|&i| !redundant(i))
        .map(|i| parts[i])
        .collect();
    (kept.len() < parts.len()).then(|| kept.join(", "))
}

/// Whether `written` is `name` word for word, each word whole or missing at most two letters
/// at its end.
pub fn cut_short(written: &str, name: &str) -> bool {
    let (written, name) = (fold(written), fold(name));
    let (written, name): (Vec<&str>, Vec<&str>) =
        (written.split(' ').collect(), name.split(' ').collect());
    written.len() > 1
        && written.len() == name.len()
        && written.iter().zip(&name).all(|(w, n)| {
            n.starts_with(w) && n.chars().count() - w.chars().count() <= 2 && w.chars().count() >= 3
        })
}

/// `query` without a part that is the stated country's international calling code ("422
/// Kisiwani, Bunda, 255, Tanzania", "2 رمال الصحراء, +218, Libya"), or any code written with a
/// plus ("+993, Turkmenistan"), which no postcode is: mappers put it where the postcode goes, and
/// as a postcode it matches nothing or a place elsewhere. With that code's digits; None when no
/// part is.
// ponytail: bare codes only for the countries the panel shows them in (Africa, and Asian and
// American ones whose postcodes have another number of digits or don't exist); others need
// their codes added, checked against postcodes of the same shape.
pub fn without_calling_code(query: &str) -> Option<(String, String)> {
    const CODES: &[(&str, &str)] = &[
        ("ao", "244"),
        ("bf", "226"),
        ("bi", "257"),
        ("bj", "229"),
        ("bt", "975"),
        ("bw", "267"),
        ("cd", "243"),
        ("cf", "236"),
        ("cg", "242"),
        ("ci", "225"),
        ("cm", "237"),
        ("cv", "238"),
        ("dj", "253"),
        ("dz", "213"),
        ("ec", "593"),
        ("eg", "20"),
        ("eh", "212"),
        ("er", "291"),
        ("et", "251"),
        ("fj", "679"),
        ("ga", "241"),
        ("gh", "233"),
        ("gm", "220"),
        ("gn", "224"),
        ("gq", "240"),
        ("gw", "245"),
        ("ht", "509"),
        ("iq", "964"),
        ("ke", "254"),
        ("kh", "855"),
        ("km", "269"),
        ("lr", "231"),
        ("ls", "266"),
        ("ly", "218"),
        ("ma", "212"),
        ("mg", "261"),
        ("ml", "223"),
        ("mm", "959"),
        ("mr", "222"),
        ("mu", "230"),
        ("mw", "265"),
        ("mz", "258"),
        ("na", "264"),
        ("ne", "227"),
        ("ng", "234"),
        ("np", "977"),
        ("qa", "974"),
        ("re", "262"),
        ("rw", "250"),
        ("sc", "248"),
        ("sd", "249"),
        ("sh", "290"),
        ("sl", "232"),
        ("sn", "221"),
        ("so", "252"),
        ("ss", "211"),
        ("st", "239"),
        ("sy", "963"),
        ("sz", "268"),
        ("td", "235"),
        ("tg", "228"),
        ("tm", "993"),
        ("tn", "216"),
        ("tz", "255"),
        ("ug", "256"),
        ("ye", "967"),
        ("yt", "262"),
        ("za", "27"),
        ("zm", "260"),
        ("zw", "263"),
    ];
    let parts: Vec<&str> = query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| !p.is_empty())
        .collect();
    let (last, middle) = parts.split_last()?;
    let cc = expected_country(&parsed_country(last));
    let code = CODES.iter().find(|(c, _)| *c == cc).map(|(_, code)| *code);
    let calling = |part: &str| {
        let written = part.trim_start_matches(['(', '+']).trim_end_matches(')');
        let bare = written == part;
        let digits = written.strip_prefix("00").unwrap_or(written);
        let calling = match code {
            // a bare code of two digits may be a house, and Guinea, Lesotho and Madagascar have
            // three-digit postcodes
            Some(code) if digits == code => {
                !bare || (code.len() == 3 && !matches!(cc.as_str(), "gn" | "ls" | "mg"))
            }
            _ => {
                part.starts_with('+')
                    && (1..=4).contains(&digits.len())
                    && digits.bytes().all(|b| b.is_ascii_digit())
            }
        };
        calling.then(|| digits.to_owned())
    };
    let mut code = None;
    let kept: Vec<&str> = parts
        .iter()
        .enumerate()
        .filter(|&(i, p)| {
            let dropped = (i != 0 && i != middle.len()).then(|| calling(p)).flatten();
            let kept = dropped.is_none();
            code = code.take().or(dropped);
            kept
        })
        .map(|(_, p)| *p)
        .collect();
    Some((kept.join(", "), code?))
}

/// `query` with a part that is a region's ISO 3166-2 code, written as "B.C.S" or "BCS" after the
/// first part, replaced by the name `region` gives for the code (uppercase, without the
/// country): libpostal takes such a code for a house or a town, and a code that only one
/// region has is as good as its name. None when no part is one. Two-letter codes are left to the
/// parser ("VA" is a state or a country), and so is a lowercase word without dots ("Vic").
pub fn with_region_names(query: &str, region: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut changed = false;
    let parts: Vec<String> = query
        .split(',')
        .enumerate()
        .map(|(i, part)| {
            let part = part.trim();
            let letters: String = part.chars().filter(|c| c.is_ascii_alphabetic()).collect();
            let shape = part.chars().all(|c| c.is_ascii_alphabetic() || c == '.')
                && letters.len() == 3
                && (part.contains('.') || letters.chars().all(|c| c.is_ascii_uppercase()));
            match shape.then(|| region(&letters.to_uppercase())).flatten() {
                Some(name) if i > 0 => {
                    changed = true;
                    name
                }
                _ => part.to_string(),
            }
        })
        .collect();
    changed.then(|| parts.join(", "))
}

/// The query is one country named more than once ("Luxembourg, Luxembourg", "Chile, Chile"):
/// the town of that name where the country has one, else the country.
pub fn is_repeated_country(query: &str) -> bool {
    let parts: Vec<&str> = query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .filter(|p| !p.is_empty())
        .collect();
    parts.len() > 1
        && parts
            .iter()
            .all(|p| normalize_place(p) == normalize_place(parts[0]))
        && !expected_country(&parsed_country(parts[0])).is_empty()
}

/// The candidate's road is only a stated state's or town's name with a street type before or
/// after it ("Calle Baja California Sur" for "Baja California Sur"): the query named a place
/// there, not a road.
pub fn road_named_for_place(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let Some(d) = details.filter(|d| !d.road.is_empty()) else {
        return false;
    };
    let name: Vec<String> = normalize_place(&d.road)
        .split(' ')
        .filter(|w| !(canon(w).is_some() || is_canonical(w)))
        .map(str::to_owned)
        .collect();
    let name = name.join(" ");
    name.len() >= 4
        && ["city", "state", "state_district", "country_region"]
            .iter()
            .any(|key| normalize_place(part(address, key)) == name)
}

/// A word or two of the query that is a postcode in the shape of `found_cc` and not of
/// `stated_cc` ("5757 BD" is a Dutch postcode, not a Belgian one). Read from the text because the
/// parser files postcodes it doesn't know under a house number or a road.
pub fn postcode_shaped_for(query: &str, stated_cc: &str, found_cc: &str) -> bool {
    query.split(',').any(|part| {
        let words: Vec<&str> = part.split(whitespace).filter(|w| !w.is_empty()).collect();
        let pairs = words.windows(2).map(|w| w.join(" "));
        words
            .iter()
            .map(|w| w.to_string())
            .chain(pairs)
            .any(|text| {
                postcode_shape(found_cc, &text) == Some(true)
                    && postcode_shape(stated_cc, &text) == Some(false)
            })
    })
}

/// The last or first part of a multi-part query when it names a country that the parser
/// labelled something else ("Manama. P.O. Box 54482, Kingdom of Bahrain" gives house "kingdom of
/// bahrain", "India, Viman Nagar, Pune" house "india"). A part the parser took for a region or
/// town is left alone: "Georgia" after a town is a US state.
pub fn unlabelled_country(query: &str, address: &ParsedAddress) -> Option<String> {
    let parts: Vec<_> = query
        .split(',')
        .map(|s| s.trim_matches(whitespace))
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 2 {
        return None;
    }
    let places = [
        "city",
        "city_district",
        "suburb",
        "state",
        "state_district",
        "country_region",
    ];
    // A two-letter part is a state ("VA", "IN", "CA") more often than a country code, and no
    // country is written with digits.
    [parts[parts.len() - 1], parts[0]]
        .into_iter()
        .find(|&p| {
            p.chars().count() > 2
                && !p.chars().any(|c| c.is_numeric())
                && !places
                    .iter()
                    .any(|label| normalize_place(part(address, label)) == normalize_place(p))
                && !expected_country(&parsed_country(p)).is_empty()
        })
        .map(str::to_owned)
}

/// A part of two capitals that the parser glued into a house or road ("Buchhaldenstrasse 1, CH,
/// Frau" gives road "ch frau"): a country's or a region's code, not a word of a name.
pub fn glued_code(query: &str, address: &ParsedAddress) -> Option<String> {
    query
        .split(',')
        .map(|p| p.trim_matches(whitespace))
        .find(|p| {
            p.len() == 2
                && p.chars().all(|c| c.is_ascii_uppercase())
                && ["house", "road"].iter().any(|key| {
                    part(address, key)
                        .split(whitespace)
                        .any(|w| w.eq_ignore_ascii_case(p))
                })
        })
        .map(str::to_owned)
}

pub(crate) fn parsed_country(text: &str) -> ParsedAddress {
    ParsedAddress::from_iter([("country".to_owned(), text.to_owned())])
}

/// How many of the query's content words the candidate's texts account for, and how many there
/// are: a word is accounted for when it, or it joined to a neighbour ("M3J 3G8" is "M3J3G8"),
/// is one of the texts' words. Single letters and street-type words say nothing about a place.
pub fn coverage<'a>(query: &str, texts: impl IntoIterator<Item = &'a str>) -> (usize, usize) {
    // a candidate's English and local renderings repeat its names, and folding them dominates
    let mut distinct = std::collections::HashSet::new();
    let known: std::collections::HashSet<String> = texts
        .into_iter()
        .filter(|t| distinct.insert(*t))
        .flat_map(|t| fold(t).split(' ').map(str::to_owned).collect::<Vec<_>>())
        .collect();
    let words: Vec<String> = fold(query)
        .split(' ')
        .map(str::to_owned)
        .filter(|w| !w.is_empty())
        .collect();
    let content = |w: &String| {
        w.chars().any(|c| c.is_ascii_digit()) || (w.chars().count() >= 3 && !is_street_word(w))
    };
    let mut explained = 0;
    let mut total = 0;
    let mut seen = std::collections::HashSet::new();
    for (i, word) in words.iter().enumerate().filter(|(_, w)| content(w)) {
        if !seen.insert(word) {
            continue;
        }
        total += 1;
        let joined_next = words.get(i + 1).map(|n| format!("{word}{n}"));
        let joined_prev = i.checked_sub(1).map(|p| format!("{}{word}", words[p]));
        if known.contains(word)
            || joined_next.is_some_and(|j| known.contains(&j))
            || joined_prev.is_some_and(|j| known.contains(&j))
        {
            explained += 1;
        }
    }
    (explained, total)
}

/// Words that type a street or an administrative area in some language, and so say nothing of
/// which one: "Kota Bandung" would otherwise account for the "Kota" of "Kota Jkt Utara".
fn is_street_word(word: &str) -> bool {
    const TYPES: &[&str] = &[
        "kota",
        "kab",
        "kabupaten",
        "kec",
        "kecamatan",
        "kel",
        "kelurahan",
        "desa",
        "jalan",
        "provinsi",
        "city",
        "town",
        "village",
        "district",
        "county",
        "province",
        "region",
        "state",
        "municipality",
    ];
    crate::index::canon::is_canonical(word) || TYPES.contains(&word)
}

/// A postcode written as the country writes it: "1012LG" is "1012 LG", "h9r5z5" "H9R 5Z5". An
/// unrecognised shape is returned as it came.
pub fn format_postcode(country_code: &str, postcode: &str) -> String {
    static SHAPES: LazyLock<Vec<(&str, Regex, &str)>> = LazyLock::new(|| {
        [
            ("gb", r"^([A-Z]{1,2}\d[A-Z\d]?)(\d[A-Z]{2})$", "$1 $2"),
            ("nl", r"^(\d{4})([A-Z]{2})$", "$1 $2"),
            ("ca", r"^([A-Z]\d[A-Z])(\d[A-Z]\d)$", "$1 $2"),
            ("ie", r"^([A-Z]\d{2}|D6W)([0-9A-Z]{4})$", "$1 $2"),
            ("pl", r"^(\d{2})(\d{3})$", "$1-$2"),
            ("pt", r"^(\d{4})(\d{3})$", "$1-$2"),
            ("br", r"^(\d{5})(\d{3})$", "$1-$2"),
            ("jp", r"^(\d{3})(\d{4})$", "$1-$2"),
            ("us", r"^(\d{5})(\d{4})$", "$1-$2"),
            ("se", r"^(\d{3})(\d{2})$", "$1 $2"),
            ("cz", r"^(\d{3})(\d{2})$", "$1 $2"),
            ("sk", r"^(\d{3})(\d{2})$", "$1 $2"),
            ("gr", r"^(\d{3})(\d{2})$", "$1 $2"),
            ("xk", r"^(\d{5})$", "$1"),
        ]
        .into_iter()
        .map(|(cc, re, to)| (cc, Regex::new(re).unwrap(), to))
        .collect()
    });
    let country_code = country_code.to_lowercase();
    let compact: String = postcode
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    // a different alphabet or punctuation ("LV-1050") is not ours to rewrite
    if compact.is_empty()
        || postcode
            .chars()
            .any(|c| !c.is_ascii_alphanumeric() && !" -'".contains(c))
    {
        return postcode.to_owned();
    }
    SHAPES
        .iter()
        .find(|(cc, re, _)| *cc == country_code && re.is_match(&compact))
        .map(|(_, re, to)| re.replace(&compact, *to).into_owned())
        // an outcode or routing key ("rh14") still has the case the country writes
        .or_else(|| {
            (["gb", "ca", "nl", "ie"].contains(&country_code.as_str())
                && postcode_shape(&country_code, &compact) == Some(true))
            .then(|| postcode.trim().to_uppercase())
        })
        .unwrap_or_else(|| postcode.to_owned())
}

/// Whether `postcode` could be one of the country's: a US ZIP is no Canadian postcode. A country
/// whose shape isn't listed fits anything.
pub fn postcode_fits(country_code: &str, postcode: &str) -> bool {
    postcode_shape(country_code, postcode).is_none_or(|fits| fits)
}

/// Whether `postcode` fits the country's shape, or None when the shape isn't known.
pub fn postcode_shape(country_code: &str, postcode: &str) -> Option<bool> {
    static SHAPES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
        [
            ("gb", r"^[A-Z]{1,2}\d[A-Z\d]?(\d[A-Z]{2})?$"),
            ("nl", r"^\d{4}([A-Z]{2})?$"),
            ("ca", r"^[A-Z]\d[A-Z](\d[A-Z]\d)?$"),
            ("ie", r"^([A-Z]\d{2}|D6W)([0-9A-Z]{4})?$"),
            ("pt", r"^\d{4}(\d{3})?$"),
            ("br", r"^\d{5}(\d{3})?$"),
            ("jp", r"^\d{3}(\d{4})?$"),
            ("us", r"^\d{5}(\d{4})?$"),
            ("at", r"^\d{4}$"),
            ("hu", r"^\d{4}$"),
            ("be", r"^\d{4}$"),
            ("ch", r"^\d{4}$"),
            ("dk", r"^\d{4}$"),
            ("no", r"^\d{4}$"),
            ("de", r"^\d{5}$"),
            ("es", r"^\d{5}$"),
            ("fi", r"^\d{5}$"),
            ("fr", r"^\d{5}$"),
            ("it", r"^\d{5}$"),
            ("pl", r"^\d{5}$"),
            ("se", r"^\d{5}$"),
        ]
        .into_iter()
        .map(|(cc, re)| (cc, Regex::new(re).unwrap()))
        .collect()
    });
    let country_code = country_code.to_lowercase();
    let compact = postcode
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    SHAPES
        .iter()
        .find(|(cc, _)| *cc == country_code)
        .map(|(_, re)| re.is_match(&compact))
}

/// The stated region is the candidate's, by name or by ISO 3166-2 code ("PA" for Pennsylvania),
/// or none is stated.
pub fn state_consistent(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let stated: Vec<_> = ["state", "state_district", "country_region"]
        .iter()
        .map(|key| part(address, key))
        .filter(|s| !s.is_empty())
        .collect();
    if stated.is_empty() {
        return true;
    }
    region_agrees(address, details)
        || details.is_some_and(|d| {
            d.region_codes
                .iter()
                .filter(|c| c.admin_level < 6)
                .any(|c| {
                    c.code
                        .rsplit('-')
                        .next()
                        .is_some_and(|suffix| stated.iter().any(|s| s.eq_ignore_ascii_case(suffix)))
                })
        })
}

/// The stated state is a two-letter code ("MA") that the candidate's own ISO 3166-2 codes
/// contradict: "Dorchester, MA" is not Dorchester in Dorset or in Wisconsin. A state named in
/// full, or a candidate with no codes, says nothing.
pub fn state_code_conflict(address: &ParsedAddress, details: Option<&AddressDetails>) -> bool {
    let stated = part(address, "state");
    stated.len() == 2
        && stated.chars().all(|c| c.is_ascii_alphabetic())
        && details.is_some_and(|d| {
            // a subdivision below a region (ES-MA, Málaga) is no state code
            let mut codes = d
                .region_codes
                .iter()
                .filter(|c| c.admin_level < 6)
                .peekable();
            codes.peek().is_some()
                && !codes.any(|c| {
                    c.code
                        .rsplit('-')
                        .next()
                        .is_some_and(|suffix| suffix.eq_ignore_ascii_case(stated))
                })
                && !region_agrees(address, Some(d))
        })
}

/// A town the data holds no postcodes for ("Mt. Gretna, PA 17064") answers a postcode it can't
/// confirm when nothing contradicts it: the data doesn't know the postcode at all (`holds_postcode`
/// takes the country code), it has the shape of the town's country, and the stated region is
/// the town's.
pub fn unpostcoded_candidate(
    address: &ParsedAddress,
    country: &str,
    postcode: &str,
    candidates: &[FullAddress],
    holds_postcode: impl Fn(&str) -> bool,
) -> Option<usize> {
    candidates.iter().position(|item| {
        let details = item.address_details.as_option();
        !postcode.is_empty()
            && !details.is_some_and(|d| holds_postcode(filed_country(&d.country_code)))
            && country_matches(country, details)
            && details.is_some_and(|d| {
                d.postcode.is_empty()
                    && postcode_shape(filed_country(&d.country_code), postcode) == Some(true)
            })
            && city_agrees(address, details)
            && state_consistent(address, details)
    })
}

/// Whether the parser's `po_box` text is one: libpostal also files "CC Baarle-Nassau" there.
pub fn is_po_box(text: &str) -> bool {
    const MARKERS: &[&str] = &[
        "box",
        "po",
        "pobox",
        "postbus",
        "postfach",
        "apartado",
        "apdo",
        "casilla",
        "casella",
        "bp",
        "cp",
        "caixa",
        "boite",
        "boîte",
        "postboks",
        "postlåda",
    ];
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| MARKERS.contains(&w))
}

/// The words of a region's name that a transliteration or translation keeps, for telling which
/// region an unmatched name means: folded, without the words that classify a region ("Kanton",
/// "Governorate", "Mun.") and the Arabic article ("Al Iskandariyah", "ash-Sharqiyah"), with
/// compass words in English ("Jutland du Nord" is North Jutland) and the Arabic "-iyah" ending
/// as most spellings end it ("Sharqiyah", "Gharbiyya", "Sharqia"). Sorted, so word order does
/// not matter.
pub fn region_words(name: &str) -> Vec<String> {
    const CLASSIFIERS: &[&str] = &[
        "city",
        "region",
        "regiao",
        "regione",
        "regio",
        "regija",
        "regiunea",
        "regiuun",
        "regionen",
        "province",
        "provincia",
        "provincie",
        "provinsi",
        "provinz",
        "governorate",
        "gouvernorat",
        "gouvernement",
        "governatorato",
        "gobernacion",
        "kegubernuran",
        "muhafazat",
        "muhafazah",
        "muhafaza",
        "mudiriyat",
        "baladiyat",
        "wilayah",
        "wilayat",
        "vilayeti",
        "state",
        "estado",
        "county",
        "district",
        "distrito",
        "distretto",
        "districtul",
        "department",
        "departement",
        "departamento",
        "canton",
        "kanton",
        "oblast",
        "prefecture",
        "municipality",
        "municipio",
        "municipiul",
        "mun",
        "autonomous",
        "autonome",
        "republic",
        "autonoma",
        "territory",
        "of",
        "the",
        "de",
        "del",
        "della",
        "di",
        "do",
        "da",
        "du",
        "des",
        "la",
        "le",
        "and",
        "y",
        "et",
        "und",
        "wa",
    ];
    const ARTICLES: &[&str] = &[
        "al", "el", "ad", "ash", "as", "at", "ar", "an", "az", "adh", "ath", "ach", "asch", "ech",
        "ed", "es", "en", "ez",
    ];
    const COMPASS: &[(&str, &[&str])] = &[
        (
            "north",
            &[
                "nord",
                "noord",
                "norte",
                "nordre",
                "norra",
                "northern",
                "septentrional",
                "septentrionale",
                "settentrionale",
            ],
        ),
        (
            "south",
            &[
                "sud",
                "syd",
                "zuid",
                "sur",
                "sul",
                "southern",
                "meridional",
                "meridionale",
            ],
        ),
        (
            "east",
            &[
                "est",
                "ost",
                "oost",
                "este",
                "eastern",
                "oriental",
                "orientale",
            ],
        ),
        (
            "west",
            &[
                "ouest",
                "oeste",
                "vest",
                "western",
                "occidental",
                "occidentale",
            ],
        ),
        (
            "central",
            &[
                "centre", "center", "centro", "centrale", "centrala", "centraal", "middle", "midt",
                "mittel", "media", "midden",
            ],
        ),
    ];
    let normalized = normalize_place(&name.replace(['.', '\'', '’', '‘', '`'], " "));
    let words: Vec<&str> = normalized
        .split(' ')
        .filter(|w| !w.is_empty() && !CLASSIFIERS.contains(w))
        .collect();
    let named: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| !ARTICLES.contains(w))
        .collect();
    let mut out: Vec<String> = if named.is_empty() { words } else { named }
        .into_iter()
        .map(|w| {
            let w = COMPASS
                .iter()
                .find(|(_, other)| other.contains(&w))
                .map_or(w, |(english, _)| english);
            let w = ["iyyah", "iyah", "iyya", "iya"]
                .iter()
                .find_map(|end| w.strip_suffix(end).filter(|stem| stem.len() >= 3))
                .map_or_else(|| w.to_owned(), |stem| format!("{stem}ia"));
            match w.strip_suffix("ah") {
                Some(stem) if stem.len() >= 3 => format!("{stem}a"),
                _ => w,
            }
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// How far from the answer a street in a neighbouring ZIP code may be put.
const NEAR_ZIP_M: f64 = 25_000.0;

/// For a ZIP code that does not hold a street (a unique or PO ZIP, or a block filed under its
/// neighbour: 75904 for Platt Rd in Lufkin, filed under 75901): the point `locate` gives in the
/// other ZIP codes of its three-digit area that lies nearest `near`, within `NEAR_ZIP_M`.
pub fn nearest_in_zip_area(
    zip: &str,
    near: (f64, f64),
    locate: impl Fn(&str) -> Option<(f64, f64)>,
) -> Option<(f64, f64)> {
    let area = zip.get(..3)?;
    let scale = near.0.to_radians().cos();
    let metres =
        |p: &(f64, f64)| ((p.0 - near.0) * 111_320.0).hypot((p.1 - near.1) * 111_320.0 * scale);
    (0..100)
        .map(|n| format!("{area}{n:02}"))
        .filter(|z| z != zip)
        .filter_map(|z| locate(&z))
        .map(|p| (metres(&p), p))
        .filter(|(m, _)| *m <= NEAR_ZIP_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

/// A Spanish query as people write it, in the forms the parser reads: "Avd. Albufera, 279",
/// "Felipe II nº8 Bajo", "La Rambla, 51-59", "Calle Mayor 5, 2º A", "C/ Miguel Fleta, s/n".
/// Returns the rewritten query, its house number (none for "s/n") and its five-digit postcode
/// (none when the query has none), which together confirm the street found; "s/n" needs the
/// postcode. Only a query that names Spain.
pub fn spanish_forms(query: &str) -> Option<(String, Option<String>, Option<String>)> {
    static MARK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(?:^|[\s,])(?:es|españa|espana|spain)(?:[\s,.)]|$)").unwrap()
    });
    static NUMERO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^n[º°o]\.?(\d[\w-]*)(,?)$").unwrap());
    static RANGE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d{1,4})\s*[-–]\s*\d{1,4}(,?)$").unwrap());
    static ZIP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|[\s,])((?:0[1-9]|[1-4]\d|5[0-2])\d{3})(?:[\s,]|$)").unwrap()
    });
    if query.chars().count() > 256 || !MARK.is_match(query) {
        return None;
    }
    static ORDINAL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^\d{1,2}[º°ª]\.?[a-z]?,?$").unwrap());
    let zip = ZIP
        .captures_iter(query)
        .last()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned());
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut out: Vec<String> = vec![];
    let mut at = 0;
    let mut floor = false;
    while at < words.len() {
        let word = words[at];
        let bare = word.trim_end_matches(',');
        let comma = word.ends_with(',');
        let lower = bare.to_lowercase();
        let next = |i: usize| {
            words
                .get(at + i)
                .map(|w| w.trim_end_matches(',').to_lowercase())
        };
        let after_floor = std::mem::take(&mut floor);
        let has_number = out
            .iter()
            .any(|w| w.bytes().next().is_some_and(|b| b.is_ascii_digit()));
        // "2º A", "1º izq.": the door letter that follows a floor mark
        if after_floor
            && (bare.chars().count() == 1
                || matches!(
                    lower.as_str(),
                    "izq" | "izq." | "izda" | "izda." | "dcha" | "dcha." | "der" | "der."
                ))
        {
            if comma
                && let Some(last) = out.last_mut()
                && !last.ends_with(',')
            {
                last.push(',');
            }
            at += 1;
            continue;
        }
        if at == 0 {
            let full = match lower.as_str() {
                "avd" | "avd." | "avda" | "avda." => Some("Avenida"),
                "ctra" | "ctra." => Some("Carretera"),
                "pza" | "pza." | "pz" | "pz." => Some("Plaza"),
                "c/" => Some("Calle"),
                _ => None,
            };
            if let Some(full) = full {
                out.push(full.into());
                at += 1;
                continue;
            }
        }
        // "s/n", "s / n" and "S/N": no number
        if zip.is_some()
            && (lower == "s/n"
                || (lower == "s"
                    && next(1).as_deref() == Some("/")
                    && next(2).as_deref() == Some("n")))
        {
            let spanned = if lower == "s/n" { 1 } else { 3 };
            if words[at + spanned - 1].ends_with(',')
                && let Some(last) = out.last_mut()
                && !last.ends_with(',')
            {
                last.push(',');
            }
            at += spanned;
            continue;
        }
        if let Some(c) = NUMERO.captures(word) {
            out.push(format!("{}{}", &c[1], &c[2]));
        } else if let Some(c) = RANGE.captures(word) {
            out.push(format!("{}{}", &c[1], &c[2]));
        } else if matches!(lower.as_str(), "nº" | "n°" | "nº." | "n°.") {
            // the mark alone: the number is the next word
        } else if has_number
            && at > 0
            && (ORDINAL.is_match(word)
                || matches!(
                    lower.as_str(),
                    "bajo" | "bj" | "entlo" | "entrpl" | "ático" | "atico"
                ))
        {
            floor = !comma;
            if comma
                && let Some(last) = out.last_mut()
                && !last.ends_with(',')
            {
                last.push(',');
            }
        } else {
            out.push(word.to_owned());
        }
        at += 1;
    }
    let rewritten = out.join(" ");
    if rewritten == query {
        return None;
    }
    let number = out
        .iter()
        .map(|w| w.trim_end_matches(','))
        .find(|w| {
            w.len() <= 4
                && !w.is_empty()
                && w.bytes().all(|b| b.is_ascii_digit())
                && zip.as_deref() != Some(*w)
        })
        .map(str::to_owned);
    Some((rewritten, number, zip))
}

/// The street and number a query opens with, and its postcode, when the rest of the query is
/// clutter: "Calle Cerezos, Col. San Juan Ixtacala, Atizapán 52928 México", "Molín del Sutu, 44
/// Langreo 33206". Returns the shortened query ("street number postcode"), the words of the
/// street and its number, the street alone, the number and the postcode. None unless the first
/// part holds one number and a street and the rest holds a postcode.
pub fn street_and_postcode(query: &str) -> Option<(String, String, String, String, String)> {
    static POSTCODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?:^|[\s,])(\d{4,5}(?:-\d{3,4})?|[A-Z]\d[A-Z] ?\d[A-Z]\d|[A-Z]{1,2}\d[A-Z\d]? ?\d[A-Z]{2})(?:[\s,]|$)",
        )
        .unwrap()
    });
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{1,5}[A-Za-z]?$").unwrap());
    if query.chars().count() > 256 {
        return None;
    }
    let flat = query.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut parts = flat.split(',').map(str::trim);
    let first = parts.next().filter(|p| !p.is_empty())?;
    let rest = parts.collect::<Vec<_>>();
    let postcode = rest
        .iter()
        .rev()
        .find_map(|p| POSTCODE.captures(p))?
        .get(1)?
        .as_str()
        .to_owned();
    let is_number = |w: &&str| NUMBER.is_match(w) && *w != postcode;
    let mut written = first.to_owned();
    // "Calle Cerezos, 12 Atizapán": the number opens the next part
    if !first.split_whitespace().any(|w| is_number(&w))
        && let Some(n) = rest.first().and_then(|p| p.split_whitespace().next())
        && is_number(&n)
    {
        written = format!("{first} {n}");
    }
    let words: Vec<&str> = written.split_whitespace().collect();
    let numbers: Vec<&&str> = words.iter().filter(|w| is_number(w)).collect();
    let [number] = numbers.as_slice() else {
        return None;
    };
    let road = words
        .iter()
        .filter(|w| w != number)
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    if road.chars().filter(|c| c.is_alphabetic()).count() < 5 {
        return None;
    }
    let bare = format!("{written} {postcode}");
    if bare == flat {
        return None;
    }
    Some((bare, written.clone(), (**number).to_owned(), road, postcode))
}
