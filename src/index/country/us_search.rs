use crate::{
    index::{Hit, Index},
    matching::country_named,
};

pub(crate) fn county_state(index: &Index, query: &str) -> Option<Hit> {
    let (county, tail) = query.split_once(',')?;
    let county = county.trim();
    let (name, kind) = county.rsplit_once(char::is_whitespace)?;
    if name.is_empty()
        || !kind.eq_ignore_ascii_case("county")
        || county.chars().any(char::is_numeric)
    {
        return None;
    }
    let state = match tail.split_once(',') {
        Some((state, country)) if country_named(country) == "us" => state,
        None if !country_named(tail).is_empty() => tail,
        _ => return None,
    };
    index.us_state(state).map(Hit::Place)
}
