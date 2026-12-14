use crate::index::{Hit, Index, Place};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, path::Path};

pub const FILE: &str = "ae-buildings.json";

#[derive(Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub way: i64,
    pub name: String,
    pub place: u32,
    pub point: [f32; 2],
}

pub fn extract(path: &Path) -> bool {
    path.file_name()
        .and_then(|f| f.to_str())
        .and_then(|f| f.strip_suffix(".osm.pbf"))
        .is_some_and(|f| {
            matches!(
                f.trim_end_matches("-latest"),
                "gcc-states" | "united_arab_emirates" | "ae"
            )
        })
}

fn key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn distinctive(name: &str) -> bool {
    if name.len() > 160 || name.contains([',', '،']) || name.chars().any(char::is_control) {
        return false;
    }
    let name = key(name);
    let mut kind = false;
    let mut other = false;
    for word in name.split_whitespace() {
        match word {
            "tower" | "towers" | "house" | "plaza" | "building" | "برج" | "أبراج" | "مبنى" => {
                kind = true
            }
            "parking" | "roof" | "school" | "water" => return false,
            "the" | "al" | "office" | "residential" | "commercial" | "business" => (),
            _ => other |= word.chars().filter(|c| c.is_alphabetic()).count() >= 3,
        }
    }
    kind && other
}

pub fn names<'a>(tags: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<String> {
    let mut building = false;
    let mut names = Vec::new();
    for (k, v) in tags {
        match k {
            "building" => {
                building = matches!(
                    v,
                    "yes" | "apartments" | "residential" | "commercial" | "office" | "retail"
                )
            }
            "shop" | "tourism" | "amenity" | "office" | "leisure" | "brand" | "historic"
            | "aeroway" => return vec![],
            "name" | "name:en" | "name:ar" => names.push(v.trim()),
            _ => (),
        }
    }
    if !building {
        return vec![];
    }
    let mut aliases = Vec::new();
    for name in names {
        if distinctive(name) && !aliases.iter().any(|n: &String| key(n) == key(name)) {
            aliases.push(name.to_owned());
        }
    }
    aliases
}

pub(in crate::index) fn load(
    path: &Path,
    places: &[Place],
) -> Result<HashMap<String, Option<Building>>> {
    let mut map = HashMap::new();
    if !path.try_exists()? {
        return Ok(map);
    }
    let rows: Vec<Building> = serde_json::from_slice(&std::fs::read(path)?)?;
    for b in rows {
        let [x, y] = b.point;
        ensure!(
            b.way > 0
                && (51.0..57.0).contains(&x)
                && (22.0..27.0).contains(&y)
                && places.get(b.place as usize).is_some_and(|p| &*p.cc == "ae")
                && distinctive(&b.name),
            "invalid UAE building"
        );
        map.entry(key(&b.name))
            .and_modify(|v| *v = None)
            .or_insert(Some(b));
    }
    Ok(map)
}

fn unit(part: &str) -> bool {
    let Some((label, number)) = part.split_once(' ') else {
        return false;
    };
    matches!(
        label,
        "unit" | "office" | "suite" | "level" | "floor" | "مكتب" | "الطابق"
    ) && !number.is_empty()
        && number.chars().all(char::is_numeric)
}

pub(crate) fn address(index: &Index, query: &str) -> Option<(Value, bool)> {
    if index.ae_buildings.is_empty() || query.len() > 512 {
        return None;
    }
    let (text, country) = query.rsplit_once([',', '،'])?;
    if !text.contains([',', '،']) {
        return None;
    }
    let mut parts = text.split([',', '،']).map(key).peekable();
    let mut exact = true;
    while parts.peek().is_some_and(|s| unit(s)) {
        exact = false;
        parts.next();
    }
    let b = index.ae_buildings.get(&parts.next()?)?.as_ref()?;
    if parts.peek().is_none()
        || !matches!(
            key(country).as_str(),
            "ae" | "uae"
                | "u.a.e."
                | "united arab emirates"
                | "الإمارات العربية المتحدة"
                | "الإمارات"
        )
    {
        return None;
    }
    let chain = index.chain(b.place);
    let [x, y] = b.point;
    let region = index.area_at(y.into(), x.into()).0?;
    if !chain.contains(&region) {
        return None;
    }
    if !parts.all(|part| {
        !part.is_empty()
            && chain.iter().any(|&id| {
                let p = &index.places[id as usize];
                matches!(&*p.subtype, "locality" | "region")
                    && (p.all_names().any(|s| key(s) == part)
                        || p.name(true)
                            .strip_suffix(" Emirate")
                            .is_some_and(|s| key(s) == part))
            })
    }) {
        return None;
    }
    let mut value = index.render(&Hit::Place(b.place), true);
    value["lon"] = json!(b.point[0]);
    value["lat"] = json!(b.point[1]);
    value["boundingbox"] = Value::Null;
    value["display_name"] = json!(format!("{}, {}", b.name, value["display_name"].as_str()?));
    value["address"]["house_name"] = json!(b.name);
    Some((value, exact))
}
