//! An address read part by part, for the lookups the parser's reading of the whole defeats: it
//! joins the street and the estate or road after it into one road ("28 Vernon St, South Circular
//! Road, Dublin 8"), or files the street's locality where no street is scoped to it.
use super::*;
use crate::matching::{country_named, postcode_shape, region_words, roads_agree, significant};

/// How far a post town can lie from an address that names it.
const POST_TOWN_KM: f64 = 30.0;
/// How far past its border a stated region still holds an address: a point on the boundary.
const BORDER_KM: f64 = 5.0;
/// The population from which a city has so many streets that one of the name written is a guess
/// unless another part says where in the city.
const METROPOLIS: u32 = 2_000_000;
/// How near a stated region comes to a town that was in it before a split.
const SPLIT_KM: f64 = 75.0;
/// Two houses this near are one house of two sources, not two candidates.
const SAME_HOUSE_KM: f64 = 0.3;
/// The parts of one street, indexed apart, lie this near.
const SAME_STREET_KM: f64 = 3.0;
/// ... or this near in a town, which has one "Westport Road" however long.
const TOWN_STREET_KM: f64 = 6.0;

/// What the comma-separated parts of an address in a stated country say.
pub(crate) struct Stated<'a> {
    cc: String,
    /// The part that starts with a house number, as (number, road).
    street: Option<(String, &'a str)>,
    /// The region the last part names: its place and ISO 3166-2 code.
    region: Option<(u32, Box<str>)>,
    /// The places each part names, in that region when one is stated, in the order written.
    places: Vec<Vec<u32>>,
    /// The parts that name none of these: an estate, a building, a second road.
    others: Vec<&'a str>,
    postcode: String,
}

impl Stated<'_> {
    pub(crate) fn numbered(&self) -> bool {
        self.street.is_some()
    }

    /// A lone name nothing places ("Seven Mills" is an estate; "Krivec" may be a village the data
    /// lacks, and the address another's).
    pub(crate) fn unknown_place(&self) -> bool {
        self.others.iter().any(|part| !part.contains(' '))
    }

    pub(crate) fn postcode(&self) -> &str {
        &self.postcode
    }
}

/// A street a [`Stated`] address may be on.
struct Candidate {
    doc: DocAddress,
    x: f64,
    y: f64,
    house: Option<(String, u8)>,
    in_region: bool,
}

fn km((ax, ay): (f64, f64), (bx, by): (f64, f64)) -> f64 {
    ((ax - bx) * ay.to_radians().cos()).hypot(ay - by) * 111.2
}

/// "28 Vernon St", "15A Mount Carmel Park", "1-3 Roxborough Court"; not "2nd Avenue".
fn numbered(part: &str) -> Option<(&str, &str)> {
    let (number, mut road) = part.split_once(char::is_whitespace)?;
    let digits = number.bytes().take_while(u8::is_ascii_digit).count();
    let addition = &number[digits..];
    let house = (1..=4).contains(&digits)
        && (addition.len() <= 1 && addition.bytes().all(|b| b.is_ascii_alphabetic())
            || addition
                .strip_prefix(['-', '/'])
                .is_some_and(|n| n.len() <= 4 && n.bytes().all(|b| b.is_ascii_digit())));
    road = road.trim();
    (house && road.chars().filter(|c| c.is_alphabetic()).count() >= 3).then_some((number, road))
}

/// "Dublin 12" without the number of its postal district.
fn without_district(part: &str) -> Option<&str> {
    let (town, number) = part.rsplit_once(char::is_whitespace)?;
    let digits = number.bytes().take_while(u8::is_ascii_digit).count();
    ((1..=2).contains(&digits)
        && number.len() <= digits + 1
        && number[digits..].bytes().all(|b| b.is_ascii_alphabetic())
        && !town.contains(|c: char| c.is_ascii_digit()))
    .then_some(town.trim())
}

/// The postcode a part starts or ends with ("ON M5T 0A8", "10115 Berlin") and the rest of it. In
/// a country whose postcodes have no known shape, four to six digits are one.
fn split_postcode<'a>(part: &'a str, cc: &str) -> Option<(&'a str, &'a str)> {
    let is = |text: &str| {
        postcode(text, cc)
            || postcode_shape(cc, text).is_none()
                && (4..=6).contains(&text.len())
                && text.bytes().all(|b| b.is_ascii_digit())
    };
    if is(part) {
        return Some((part, ""));
    }
    let spaces: Vec<usize> = part.match_indices(' ').map(|(at, _)| at).collect();
    spaces.iter().find_map(|&at| {
        let (head, tail) = (&part[..at], part[at..].trim());
        if is(tail) {
            Some((tail, head.trim()))
        } else {
            is(head).then_some((head, tail))
        }
    })
}

/// Whether `text` is a postcode of country `cc`, in full.
fn postcode(text: &str, cc: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
        && pc_norm(text).len() >= 4
        && postcode_shape(cc, text) == Some(true)
}

impl Index {
    /// `query` with "Co. Cork" written "County Cork" where that names a region or place of the
    /// country stated, or of the one country with such a region.
    pub fn with_counties(&self, query: &str) -> Option<String> {
        let parts: Vec<&str> = query.split(',').collect();
        let mut cc = country_named(parts.last()?);
        let mut changed = false;
        let parts: Vec<String> = parts
            .iter()
            .map(|part| {
                let text = part.trim();
                let name = text
                    .split_once(['.', ' '])
                    .filter(|(co, _)| co.eq_ignore_ascii_case("co"))
                    .map(|(_, name)| name.trim_start_matches(['.', ' ']))
                    .filter(|name| name.chars().filter(|c| c.is_alphabetic()).count() >= 3);
                let Some(name) = name else {
                    return part.to_string();
                };
                let county = format!("County {name}");
                if cc.is_empty() {
                    cc = self.country_of_region(&county);
                }
                if cc.is_empty()
                    || self.region_exact(&county, &cc).is_none() && !self.place_named(&county, &cc)
                {
                    return part.to_string();
                }
                changed = true;
                format!("{}{county}", if part.starts_with(' ') { " " } else { "" })
            })
            .collect();
        changed.then(|| parts.join(","))
    }

    /// The one country with a region named `text`, or "".
    fn country_of_region(&self, text: &str) -> String {
        let key = name_key(text);
        let mut countries = self
            .regions
            .iter()
            .filter(|(_, place)| self.places[**place as usize].named(key))
            .filter_map(|(code, _)| code.split('-').next());
        let first = countries.next().unwrap_or("");
        if countries.all(|cc| cc == first) {
            first.to_lowercase()
        } else {
            String::new()
        }
    }

    /// The top-level region of `cc` with one of whose names in full ("York" is not New York), or
    /// code ("ON"), `text` is: its place and ISO 3166-2 code.
    fn region_exact(&self, text: &str, cc: &str) -> Option<(u32, Box<str>)> {
        let written = format!("{}-{text}", cc.to_uppercase());
        let code = if text.bytes().all(|b| b.is_ascii_uppercase())
            && self.regions.contains_key(&written)
        {
            written.into()
        } else {
            let code = self.region_named(text, cc)?;
            let place = &self.places[*self.regions.get(&*code)? as usize];
            let words = region_words(text);
            place
                .all_names()
                .any(|name| region_words(name) == words)
                .then_some(code)?
        };
        let &place = self.regions.get(&*code)?;
        self.top_region(place).then_some((place, code))
    }

    fn top_region(&self, place: u32) -> bool {
        self.places[place as usize].subtype.as_ref() == "region"
    }

    /// Whether an answer with the ISO 3166-2 `codes` lies outside the region stated. Only two
    /// top-level regions are compared: a county and a region above it may both be right.
    pub(crate) fn outside_region<'c>(
        &self,
        stated: &Stated,
        mut codes: impl Iterator<Item = &'c str>,
        places: &[&str],
    ) -> bool {
        // "Sucre, Colombia" is the town, in another department than Sucre
        let own_name = |region: u32| {
            places
                .iter()
                .any(|name| !name.is_empty() && self.places[region as usize].named(name_key(name)))
        };
        stated.region.as_ref().is_some_and(|(region, _)| {
            let mut other = false;
            let inside = codes.any(|code| {
                self.regions
                    .get(&code.to_uppercase())
                    .is_some_and(|&place| {
                        other |= self.top_region(place);
                        self.chain(place).contains(region)
                    })
            });
            other && !inside && !own_name(*region)
        })
    }

    /// `query` without a part that is only a unit postcode of the stated country the data lacks,
    /// and that postcode. An area's is dropped nowhere: the data lacking it says the place is
    /// not in it.
    pub fn without_unknown_postcode(&self, query: &str) -> Option<(String, String)> {
        let parts: Vec<&str> = query.split(',').map(str::trim).collect();
        let cc = country_named(parts.last()?);
        let at = (1..parts.len().saturating_sub(1))
            .find(|&i| postcode(parts[i], &cc) && crate::matching::unit_postcode(parts[i]))?;
        if self.postcode_exists(parts[at], Some(&cc)) {
            return None;
        }
        let mut kept = parts.clone();
        let code = kept.remove(at);
        Some((kept.join(", "), code.to_owned()))
    }

    /// `query` read part by part, in the country it ends with or else in `country`.
    pub(crate) fn stated<'a>(&self, query: &'a str, country: &str) -> Option<Stated<'a>> {
        if !crate::matching::spaced(query) {
            return None;
        }
        let mut parts: Vec<&str> = query
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        let last = parts.last()?;
        let named = country_named(last);
        // "CA" is Canada and California
        let spelt_out = |p: &str| p.chars().filter(|c| c.is_alphabetic()).count() >= 4;
        let cc = if spelt_out(last) && !named.is_empty() {
            parts.pop();
            named
        } else {
            let cc = country.to_lowercase();
            if !cc.is_empty() && named == cc {
                parts.pop();
            }
            cc
        };
        if cc.is_empty() || part_of_sovereign(&cc) || parts.len() < 2 {
            return None;
        }
        let street = parts
            .iter()
            .enumerate()
            .find_map(|(i, p)| Some((i, numbered(p)?)));
        let first = street.map_or(0, |(i, _)| i + 1);
        let mut postcode = "";
        for part in &mut parts[first..] {
            if let Some((code, rest)) = split_postcode(part, &cc) {
                postcode = code;
                *part = rest;
            }
        }
        parts.retain(|p| !p.is_empty());
        // "Salcajá, Guatemala, Guatemala" says the country twice, not the department
        while parts
            .last()
            .is_some_and(|p| spelt_out(p) && country_named(p) == cc)
        {
            parts.pop();
        }
        // a second number leaves the house's in doubt ("12 Maple Road, 2, Delhi")
        if parts.iter().any(|p| p.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let last = parts.len().checked_sub(1).filter(|&i| i >= first.max(1));
        let region = last
            .and_then(|i| self.region_exact(without_district(parts[i]).unwrap_or(parts[i]), &cc));
        let in_region = |i: usize| region.is_some() && last == Some(i);
        let (mut places, mut others) = (vec![], vec![]);
        for (i, &part) in parts.iter().enumerate() {
            if street.is_some_and(|(at, _)| at == i) {
                continue;
            }
            let town = without_district(part);
            // the county of a town's name is the town only when nothing else is
            if in_region(i) && town.is_none() && !places.is_empty() {
                continue;
            }
            let (named, unread) = if i < first {
                (vec![], None)
            } else {
                self.places_stated(town.unwrap_or(part), &cc, region.as_ref())
            };
            if named.is_empty() {
                if in_region(i) {
                    continue;
                }
                // what an address ends with holds the rest: not to be passed over unread
                if last == Some(i) {
                    if !self.place_named(part, &cc) {
                        return None;
                    }
                    continue;
                }
                others.push(part);
            } else {
                places.extend(named);
                // the "County" of "County Carlow" is read with the region
                others.extend(unread.filter(|_| !in_region(i)));
            }
        }
        Some(Stated {
            street: street.map(|(_, (n, road))| (schema::number_key(n), road)),
            region,
            places,
            others,
            postcode: postcode.to_owned(),
            cc,
        })
    }

    /// The settlements and neighbourhoods `text` names in country `cc` (in `region`), or
    /// those its first and last words do ("Drumcondra Dublin"), most local first; and first words
    /// that name none before a town's ("Outrath Road Kilkenny").
    fn places_stated<'t>(
        &self,
        text: &'t str,
        cc: &str,
        region: Option<&(u32, Box<str>)>,
    ) -> (Vec<Vec<u32>>, Option<&'t str>) {
        let exact = |text: &str| -> Vec<u32> {
            let key = name_key(text);
            let local = |p: &Place| {
                p.named(key)
                    && matches!(
                        &*p.subtype,
                        "locality" | "localadmin" | "macrohood" | "neighborhood" | "microhood"
                    )
            };
            self.top_of(
                Kind::Searched,
                Some(cc),
                self.musts(self.f.names, text),
                100,
            )
            .into_iter()
            .map(|a| self.fast(a, "id") as u32)
            .filter(|&id| local(&self.places[id as usize]))
            .collect()
        };
        // a town on the border serves both sides ("Athlone, Co. Roscommon")
        let exact = |text: &str| -> Vec<u32> {
            let named = exact(text);
            let Some((region, code)) = region else {
                return named;
            };
            let inside: Vec<u32> = named
                .iter()
                .copied()
                .filter(|&id| self.chain(id).contains(region))
                .collect();
            if !inside.is_empty() {
                return inside;
            }
            named
                .into_iter()
                .filter(|&id| self.places[id as usize].subtype.as_ref() == "locality")
                .filter(|&id| {
                    let (x, y) = self.at(id);
                    self.near_region(y, x, code, BORDER_KM)
                })
                .collect()
        };
        let whole = exact(text);
        if !whole.is_empty() {
            return (vec![whole], None);
        }
        let words: Vec<&str> = text.split_whitespace().collect();
        if let Some((kind, name)) = words.split_last()
            && matches!(&*kind.to_lowercase(), "village" | "town" | "city")
        {
            let named = exact(&name.join(" "));
            if !named.is_empty() {
                return (vec![named], None);
            }
        }
        text.match_indices(' ')
            .find_map(|(at, _)| {
                let (head, tail) = (text[..at].trim(), text[at..].trim());
                let mut towns = exact(tail);
                towns.retain(|&id| matches!(self.places[id as usize].key(), "city" | "town"));
                if towns.is_empty() {
                    return None;
                }
                let local = exact(head);
                Some(if local.is_empty() {
                    (vec![towns], Some(head))
                } else {
                    (vec![local, towns], None)
                })
            })
            .unwrap_or_default()
    }

    fn at(&self, place: u32) -> (f64, f64) {
        let p = &self.places[place as usize];
        (p.x as f64, p.y as f64)
    }

    fn metropolis(&self, id: u32) -> bool {
        self.places[id as usize].population >= METROPOLIS
    }

    /// How far from its point a place reaches.
    fn reach(&self, id: u32) -> f64 {
        match self.places[id as usize].key() {
            "city" => 15.0,
            "town" => 6.0,
            _ => 3.0,
        }
    }

    /// The parts of `stated` that name settlements near the last one, the town, or
    /// neighbourhoods in or beside it. Another part names a far namesake by chance ("Glenview"
    /// for an estate).
    fn local<'s>(&self, stated: &'s Stated) -> Vec<&'s [u32]> {
        let Some(towns) = stated.places.last() else {
            return vec![];
        };
        stated
            .places
            .iter()
            .filter(|ids| {
                ids.iter().any(|&a| {
                    let locality =
                        |id: u32| self.places[id as usize].subtype.as_ref() == "locality";
                    let settlement = locality(a);
                    let chain = self.chain(a);
                    // a metropolis has a neighbour's quarter of the name too
                    let elsewhere = !settlement && chain.iter().any(|&p| locality(p));
                    towns.iter().any(|&t| {
                        if elsewhere && self.metropolis(t) && !chain.contains(&t) {
                            return false;
                        }
                        let far = if settlement {
                            POST_TOWN_KM
                        } else {
                            self.reach(t) + 3.0
                        };
                        km(self.at(a), self.at(t)) < far
                    })
                })
            })
            .map(|ids| &ids[..])
            .collect()
    }

    /// The streets named `road` that hold house `number`, if given, and lie in the first of the
    /// places `local` and within reach of the others; nearest that place first.
    fn streets_stated(
        &self,
        stated: &Stated,
        local: &[&[u32]],
        road: &str,
        number: Option<&str>,
    ) -> Vec<Candidate> {
        // ponytail: the 1000 most important streets of the name; a commoner one is looked for
        // again among the streets filed under the places stated
        const MAX: usize = 1000;
        let clauses = self.musts(self.f.names, road);
        if clauses.is_empty() || local.is_empty() && stated.region.is_none() {
            return vec![];
        }
        let cc = Some(stated.cc.as_str());
        let mut docs = self.top_of(Kind::Street, cc, clauses, MAX);
        if docs.len() == MAX {
            for &id in local.iter().copied().flatten() {
                let mut clauses = self.musts(self.f.names, road);
                clauses.push(must(term(self.f.ids, &id.to_string())));
                docs.extend(self.top_of(Kind::Street, cc, clauses, MAX));
            }
        }
        // "Usher's" is indexed as two words
        for (at, pair) in road.as_bytes().windows(2).enumerate() {
            if matches!(pair, b"s " | b"S ") {
                let split = format!("{} {}", &road[..at], &road[at..]);
                let clauses = self.musts(self.f.names, &split);
                docs.extend(self.top_of(Kind::Street, cc, clauses, MAX));
            }
        }
        docs.sort_unstable();
        docs.dedup();
        let postcode = pc_norm(&stated.postcode);
        let mut found: Vec<(f64, Candidate)> = docs
            .into_iter()
            .filter_map(|a| {
                use tantivy::schema::Value as _;
                // what the columns tell comes first: reading a street is what costs
                let sid = self.fast(a, "id") as u32;
                let (x, y, house) = match number {
                    Some(n) => {
                        let (form, v) = self.house_record(sid, n)?;
                        let (x, y, own) = schema::unpack(v);
                        (x, y, Some((form, own)))
                    }
                    None => (self.fast_f64(a, "x"), self.fast_f64(a, "y"), None),
                };
                let place = self.fast(a, "place") as u32;
                let chain = if place == NONE {
                    vec![]
                } else {
                    self.chain(place)
                };
                let away = |ids: &[u32]| {
                    ids.iter()
                        .map(|&id| km(self.at(id), (x, y)))
                        .fold(f64::MAX, f64::min)
                };
                let within = |ids: &[u32]| {
                    ids.iter()
                        .any(|&id| chain.contains(&id) || km(self.at(id), (x, y)) < self.reach(id))
                };
                let nearest = match local {
                    [] => 0.0,
                    [first, rest @ ..] => {
                        let reached = |ids: &&[u32]| within(ids) || away(ids) < POST_TOWN_KM;
                        if !within(first) || !rest.iter().all(reached) {
                            return None;
                        }
                        away(first)
                    }
                };
                let region = stated.region.as_ref();
                let in_region = region.is_none_or(|(region, _)| chain.contains(region));
                if !in_region && local.is_empty() {
                    return None;
                }
                let doc = self.document(a).ok()?;
                if !doc
                    .get_all(self.f.name)
                    .filter_map(|v| v.as_str())
                    .any(|name| roads_agree(road, name))
                {
                    return None;
                }
                let own = house
                    .as_ref()
                    .filter(|(_, own)| *own > 0)
                    .and_then(|(_, own)| {
                        doc.get_all(self.f.pcode).nth(*own as usize - 1)?.as_str()
                    });
                // the house's own postcode is the one stated or its area; without one, the street
                // holds it
                let agrees = match own.map(pc_norm) {
                    _ if postcode.is_empty() => true,
                    Some(own) if !own.is_empty() => {
                        own == postcode
                            || own.len() != postcode.len()
                                && crate::matching::postcodes_compatible(&postcode, &own)
                    }
                    _ => doc
                        .get_all(self.f.pcode)
                        .filter_map(|v| v.as_str())
                        .any(|pc| pc_norm(pc) == postcode),
                };
                let bordering =
                    || region.is_some_and(|(_, code)| self.near_region(y, x, code, BORDER_KM));
                (agrees && (in_region || bordering())).then_some((
                    nearest,
                    Candidate {
                        doc: a,
                        x,
                        y,
                        house,
                        in_region,
                    },
                ))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.doc.cmp(&b.1.doc)));
        found.into_iter().map(|(_, c)| c).collect()
    }

    /// The street or house a [`Stated`] address is on, and whether it is a good match: the house,
    /// in the region stated, with every other part a place or road near it. None when streets of
    /// the name apart from each other fit equally well.
    pub(crate) fn street_stated(&self, stated: &Stated) -> Option<(Hit, bool)> {
        let one = |found: Vec<Candidate>, apart: f64| -> Option<Candidate> {
            let first = found.first()?;
            found
                .iter()
                .all(|c| km((first.x, first.y), (c.x, c.y)) < apart)
                .then(|| found.into_iter().next())
                .flatten()
        };
        let beside = |c: &Candidate, part: &str| {
            self.top_of(
                Kind::Street,
                Some(&stated.cc),
                self.musts(self.f.names, part),
                200,
            )
            .into_iter()
            .any(|a| {
                km((c.x, c.y), (self.fast_f64(a, "x"), self.fast_f64(a, "y"))) < 1.0
                    && self
                        .document(a)
                        .is_ok_and(|doc| roads_agree(part, &best_name(&doc, self.f.name, part)))
            })
        };
        // "The Avenue" and "Main Street" are in every estate and town: a part nothing places may
        // be what tells them apart
        let distinctive = |road: &str| {
            let road = fold(road);
            !road.starts_with("the ") && road.split(' ').any(significant)
        };
        let near = self.local(stated);
        let local = near.len();
        let placed = stated.others.is_empty() && local == stated.places.len();
        let metropolis = |ids: &[u32]| ids.iter().any(|&id| self.metropolis(id));
        let in_town = near.first().is_some_and(|ids| {
            ids.iter()
                .all(|&id| self.places[id as usize].key() == "town")
        });
        let span = if in_town {
            TOWN_STREET_KM
        } else {
            SAME_STREET_KM
        };
        if stated.places.iter().any(|ids| metropolis(ids))
            && (!placed || stated.places.first().is_some_and(|ids| metropolis(ids)))
        {
            return None;
        }
        if let Some((number, road)) = &stated.street {
            let housed = self.streets_stated(stated, &near, road, Some(number));
            // the number is on the town's other street of the name
            let elsewhere = || {
                near.split_first().is_some_and(|(_, town)| {
                    !town.is_empty()
                        && !self
                            .streets_stated(stated, town, road, Some(number))
                            .is_empty()
                })
            };
            let other_street = housed.is_empty() && elsewhere();
            if let Some(c) = one(housed, SAME_HOUSE_KM) {
                let vouched = local == stated.places.len()
                    && local > 0
                    && stated.others.iter().all(|part| beside(&c, part));
                if vouched || distinctive(road) {
                    let good = vouched && c.in_region;
                    let (form, own) = c.house?;
                    return Some((self.house_hit(c.doc, form, c.x, c.y, own)?, good));
                }
            }
            // the house may be on the street's part under another postcode
            if stated.postcode.is_empty()
                && (placed || distinctive(road))
                && !other_street
                && let Some(c) = one(self.streets_stated(stated, &near, road, None), span)
            {
                return Some((self.street_hit(&c, road)?, false));
            }
        }
        // the road a building or an estate is on
        if local == 0 {
            return None;
        }
        stated
            .others
            .iter()
            .filter(|part| {
                distinctive(part)
                    // a lone name is as often a place the data lacks
                    && part.contains(' ')
                    && !part.contains(|c: char| c.is_ascii_digit())
            })
            .find_map(|part| {
                let c = one(self.streets_stated(stated, &near, part, None), span)?;
                Some((self.street_hit(&c, part)?, false))
            })
    }

    fn street_hit(&self, c: &Candidate, road: &str) -> Option<Hit> {
        let doc = self.document(c.doc).ok()?;
        Some(Hit::Street {
            doc: c.doc,
            sid: self.fast(c.doc, "id") as u32,
            place: self.fast(c.doc, "place") as u32,
            name: best_name(&doc, self.f.name, road),
            x: c.x,
            y: c.y,
            number: None,
            postcode: None,
            city: None,
            postal_town: None,
            cc: String::new(),
        })
    }

    /// Whether a street at (`x`, `y`), outside the region stated, is another one's: not on that
    /// region's border and, for a house found (`housed`), with a town of the name stated in the
    /// region.
    pub(crate) fn misplaced(&self, stated: &Stated, (x, y): (f64, f64), housed: bool) -> bool {
        (!housed || !self.local(stated).is_empty())
            && stated
                .region
                .as_ref()
                .is_some_and(|(_, code)| !self.near_region(y, x, code, BORDER_KM))
    }

    /// The place a [`Stated`] address names that answers better than `name` at (`x`, `y`): the most
    /// local one when `name` is a town written after it, or is outside the region stated
    /// (`elsewhere`), else that region unless the point is on its border.
    pub(crate) fn place_stated(
        &self,
        stated: &Stated,
        name: &str,
        (x, y): (f64, f64),
        elsewhere: bool,
    ) -> Option<Hit> {
        let local = self.local(stated);
        let Some((first, towns)) = local.split_first() else {
            let (region, code) = stated.region.as_ref().filter(|_| elsewhere)?;
            // a town in the region it was split from (Arica in Tarapacá) is still the one meant
            let (namesakes, _) = self.places_stated(name, &stated.cc, None);
            let alone = matches!(&namesakes[..], [ids] if ids.len() == 1);
            let near = if alone { SPLIT_KM } else { BORDER_KM };
            return (!self.near_region(y, x, code, near)).then_some(Hit::Place(*region));
        };
        let in_town = towns.iter().flat_map(|ids| ids.iter()).any(|&t| {
            self.places[t as usize].named(name_key(name)) && km(self.at(t), (x, y)) < 0.5
        });
        if !elsewhere && !in_town {
            return None;
        }
        let away = |id: u32| {
            if elsewhere {
                local.last().map_or(f64::MAX, |ids| {
                    ids.iter()
                        .map(|&t| km(self.at(id), self.at(t)))
                        .fold(f64::MAX, f64::min)
                })
            } else {
                km(self.at(id), (x, y))
            }
        };
        // of several places of the name, only one beside the town is the one meant
        let far = if elsewhere || first.len() == 1 {
            POST_TOWN_KM
        } else {
            POST_TOWN_KM / 3.0
        };
        first
            .iter()
            .copied()
            .min_by(|&a, &b| away(a).total_cmp(&away(b)))
            .filter(|&id| away(id) < far)
            .map(Hit::Place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_numbered_street_is_told_from_a_numbered_district() {
        assert_eq!(numbered("28 VERNON ST"), Some(("28", "VERNON ST")));
        assert_eq!(
            numbered("15A Mount Carmel Park"),
            Some(("15A", "Mount Carmel Park"))
        );
        assert_eq!(
            numbered("1-3 Roxborough Court"),
            Some(("1-3", "Roxborough Court"))
        );
        for part in ["2nd Avenue", "Dublin 8", "APT 32", "10115 Berlin", "12"] {
            assert_eq!(numbered(part), None, "{part}");
        }
        assert_eq!(without_district("DUBLIN 12"), Some("DUBLIN"));
        assert_eq!(without_district("Dublin 6W"), Some("Dublin"));
        for part in ["Dublin", "Berlin 10115", "Route 9 12"] {
            assert_eq!(without_district(part), None, "{part}");
        }
        assert!(postcode("D12 WF4E", "ie") && postcode("D12WF4E", "ie"));
        assert!(!postcode("D12", "ie") && !postcode("Dublin 12", "ie"));
    }
}
