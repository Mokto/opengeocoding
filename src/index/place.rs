use super::*;
use tantivy::directory::OwnedBytes;

pub(super) struct PlaceMetadata {
    pub(super) subtype: Box<str>,
    pub(super) class: Box<str>,
    pub(super) cc: Box<str>,
    pub(super) region: Box<str>,
}

impl PlaceMetadata {
    pub(super) fn new(subtype: &str, class: &str, cc: &str, region: &str) -> Self {
        Self {
            subtype: subtype.into(),
            class: class.into(),
            cc: cc.to_lowercase().into(),
            region: region.into(),
        }
    }
}

pub(super) struct PlaceName {
    bytes: Arc<OwnedBytes>,
    start: usize,
    primary_len: u32,
    columns_len: u32,
}

impl PlaceName {
    pub(super) fn owned(primary: &str, translations: &str) -> Self {
        let bytes = format!("{primary}\t{translations}").into_bytes();
        Self {
            start: 0,
            primary_len: primary.len().try_into().unwrap(),
            columns_len: bytes.len().try_into().unwrap(),
            bytes: Arc::new(OwnedBytes::new(bytes)),
        }
    }

    fn translations(&self) -> &[u8] {
        self.bytes[self.start..self.start + self.columns_len as usize]
            .get(self.primary_len as usize + 1..)
            .unwrap_or_default()
    }
}

impl std::ops::Deref for PlaceName {
    type Target = str;

    fn deref(&self) -> &str {
        std::str::from_utf8(&self.bytes[self.start..self.start + self.primary_len as usize])
            .unwrap()
    }
}

impl AsRef<str> for PlaceName {
    fn as_ref(&self) -> &str {
        self
    }
}

fn name_pairs(names: &str) -> impl Iterator<Item = (&str, &str)> {
    names.split(SEP).filter_map(|p| p.split_once('='))
}

pub(super) enum NameKeys {
    One(u64),
    Many(Box<[u64]>),
}

impl NameKeys {
    pub(super) fn new(primary: &str, names: &str) -> Self {
        let first = name_key(primary);
        let mut keys: Vec<_> = name_pairs(names)
            .map(|(_, name)| name_key(name))
            .filter(|&key| key != first)
            .collect();
        if keys.is_empty() {
            return Self::One(first);
        }
        keys.push(first);
        keys.sort_unstable();
        keys.dedup();
        Self::Many(keys.into())
    }

    pub(super) fn as_slice(&self) -> &[u64] {
        match self {
            Self::One(key) => std::slice::from_ref(key),
            Self::Many(keys) => keys,
        }
    }
}

pub(super) struct Place {
    pub(super) metadata: Arc<PlaceMetadata>,
    pub(super) population: u32,
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) bbox: [f32; 4],
    pub(super) parent: u32,
    pub(super) primary: PlaceName,
    /// Where the English name starts in the translations (NONE: none): a country's names run to
    /// thousands of bytes, and every rendered address names its country.
    pub(super) en: u32,
    /// Sorted `name_key` hashes of all names, so exact-name checks don't re-fold them.
    pub(super) keys: NameKeys,
    /// A county that is a city in all but name: Overture has Birmingham only as a county with
    /// a same-named neighbourhood inside, and no locality.
    pub(super) city_like: bool,
    /// A locality of no settlement class holding cities or towns: a metropolitan area, a comarca
    /// or a municipal community (Chennai Metropolitan Area, Barcelonès). Above a settlement it is
    /// not that settlement's town; on its own it may stand for one the data lacks (Tarragonès is
    /// Tarragona in English, Plano Piloto Brasília).
    pub(super) agglomeration: bool,
    pub(super) settlement_twin: bool,
}

impl std::ops::Deref for Place {
    type Target = PlaceMetadata;

    fn deref(&self) -> &Self::Target {
        &self.metadata
    }
}

impl Place {
    pub(super) fn named(&self, key: u64) -> bool {
        self.keys.as_slice().binary_search(&key).is_ok()
    }

    pub(super) fn name(&self, en: bool) -> &str {
        if en && self.en != NONE {
            let name = self.primary.translations()[self.en as usize..]
                .split(|&b| b == SEP as u8)
                .next()
                .unwrap();
            std::str::from_utf8(name).unwrap()
        } else {
            &self.primary
        }
    }

    pub(super) fn english(names: &str) -> u32 {
        let mut at = 0;
        for pair in names.split(SEP) {
            if pair.split_once('=').is_some_and(|(l, _)| l == "en") {
                return (at + "en=".len()) as u32;
            }
            at += pair.len() + SEP.len_utf8();
        }
        NONE
    }

    pub(super) fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        name_pairs(std::str::from_utf8(self.primary.translations()).unwrap())
    }

    pub(super) fn all_names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&*self.primary).chain(self.pairs().map(|(_, n)| n))
    }

    /// Nominatim's address key for this place.
    pub(super) fn key(&self) -> &'static str {
        match &*self.subtype {
            "country" | "dependency" => "country",
            "region" | "macroregion" => "state",
            "county" if self.city_like => "city",
            "county" => "county",
            "localadmin"
                if country::id::hierarchy_only(self) || country::id::administrative_point(self) =>
            {
                "district"
            }
            "localadmin" => "municipality",
            "locality" => match &*self.class {
                "megacity" | "city" => "city",
                "town" => "town",
                "village" | "hamlet" => "village",
                _ if self.population >= 100_000 => "city",
                _ if self.population >= 10_000 => "town",
                _ => "village",
            },
            "macrohood" | "neighborhood" => "suburb",
            _ => "neighbourhood",
        }
    }

    pub(super) fn admin_level(&self) -> u32 {
        match &*self.subtype {
            "country" | "dependency" => 2,
            "region" => 4,
            "macroregion" => 5,
            "county" => 6,
            "localadmin" => 8,
            "locality" => 8,
            _ => 10,
        }
    }
}

/// Place number and ISO 3166-2 code of the places that stand for a subdivision.
type OwnCodes = Vec<(u32, String)>;

/// ISO 3166-2 code by Wikidata item, from one list of `data/reference.json`: `iso3166_2`, the
/// subdivisions that Overture's `region` column lacks (Ugandan districts, overseas territories)
/// and that consumers expect, or `iso3166_2_lvl6`, those below a region (French départements).
pub(super) fn iso_by_item<'a>(reference: &'a Value, list: &str) -> HashMap<&'a str, &'a str> {
    reference[list]
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(code, items)| {
            let items = items.as_array().into_iter().flatten();
            items
                .filter_map(Value::as_str)
                .map(move |item| (item, code.as_str()))
        })
        .collect()
}

/// ISO 3166-2 code by country and primary name, from `iso3166_2_lvl6_names` in
/// `data/reference.json`: subdivisions below a region whose Overture counties carry no Wikidata
/// item (British counties, unitary authorities and boroughs).
pub(super) fn iso_by_name(reference: &Value) -> HashMap<(&str, &str), &str> {
    reference["iso3166_2_lvl6_names"]
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(code, names)| {
            let cc = code.split('-').next().unwrap_or("");
            let names = names.as_array().into_iter().flatten();
            names
                .filter_map(Value::as_str)
                .map(move |name| ((cc, name), code.as_str()))
        })
        .collect()
}

/// Reads `places.tsv` on all cores (about 5 million lines for the world), hashing each place's
/// names as it goes, and the places whose Wikidata item (the last column) has an ISO 3166-2
/// code in `iso`, or the counties `named` codes by country and primary name, by place number.
pub(super) fn load_places(
    bytes: OwnedBytes,
    iso: &HashMap<&str, &str>,
    named: &HashMap<(&str, &str), &str>,
) -> Result<(Vec<Place>, OwnCodes, history::History)> {
    use rayon::prelude::*;
    let bytes = Arc::new(bytes);
    let text = std::str::from_utf8(&bytes).context("invalid UTF-8 in places.tsv")?;
    let lines: Vec<&str> = text.lines().collect();
    anyhow::ensure!(
        lines.iter().all(|line| u32::try_from(line.len()).is_ok()),
        "oversized row in places.tsv"
    );
    let settlements: std::collections::HashSet<(&str, &str, &str)> = lines
        .par_iter()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            if !matches!(fields.next()?, "locality" | "localadmin") {
                return None;
            }
            let country = fields.nth(1)?;
            let region = fields.next()?;
            let item = fields.nth(11)?;
            (!region.is_empty() && !item.is_empty()).then_some((country, region, item))
        })
        .collect();
    let own = lines
        .par_iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let c: Vec<&str> = l.split('\t').collect();
            let code = iso.get(c.get(15)?).or_else(|| {
                if c[0] != "county" {
                    return None;
                }
                named.get(&(*c.get(2)?, *c.get(13)?))
            })?;
            Some((i as u32, code.to_string()))
        })
        .collect();
    let mut places = Vec::with_capacity(lines.len() + ie::IRISH_PROVINCES.len());
    lines
        .par_iter()
        // Rayon creates a fresh pool per job, not per thread. Tiny jobs defeat sharing.
        .with_min_len(250_000)
        .map_init(HashMap::new, |pool, l| {
            let c: Vec<&str> = l.split('\t').collect();
            let f = |i: usize| c.get(i).copied().unwrap_or("");
            let num = |i: usize| f(i).parse::<f32>().unwrap_or(f32::NAN);
            let metadata = pool.entry((f(0), f(1), f(2), f(3))).or_insert_with_key(
                |&(subtype, class, cc, region)| {
                    Arc::new(PlaceMetadata::new(subtype, class, cc, region))
                },
            );
            let start = c
                .get(13)
                .map_or(0, |p| p.as_ptr().addr() - text.as_ptr().addr());
            let columns_len = f(13).len() + c.get(14).map_or(0, |pairs| 1 + pairs.len());
            Place {
                metadata: metadata.clone(),
                population: f(5).parse().unwrap_or(0),
                x: num(6),
                y: num(7),
                bbox: [num(8), num(9), num(10), num(11)],
                parent: f(12).parse().unwrap_or(NONE),
                primary: PlaceName {
                    bytes: bytes.clone(),
                    start,
                    primary_len: f(13).len() as u32,
                    columns_len: columns_len as u32,
                },
                en: Place::english(f(14)),
                keys: NameKeys::new(f(13), f(14)),
                city_like: false,
                agglomeration: false,
                settlement_twin: matches!(f(0), "county" | "region" | "macroregion")
                    && settlements.contains(&(f(2), f(3), f(15))),
            }
        })
        .collect_into_vec(&mut places);
    let history = history::History::load(&places, &lines)?;
    Ok((places, own, history))
}

/// Nominatim-style keys (`name:fr`, `alt_name`, `short_name:ja`); repeated keys join with ';'.
/// A CJK name with an administrative suffix also gives its stem as a short name (東京都 -> 東京).
pub(super) fn namedetails(pl: &Place, names: &mut Map<String, Value>) {
    use serde_json::map::Entry;
    let mut add = |k: String, n: &str| match names.entry(k) {
        Entry::Occupied(mut e) => {
            if let Value::String(v) = e.get_mut()
                && !v.split(';').any(|x| x == n)
            {
                v.push(';');
                v.push_str(n);
            }
        }
        Entry::Vacant(e) => {
            e.insert(n.into());
        }
    };
    for (l, n) in pl.pairs() {
        add(
            if l.contains("_name") {
                l.to_string()
            } else {
                format!("name:{l}")
            },
            n,
        );
    }
    for n in pl.all_names() {
        if let Some(stem) = cjk_stem(n) {
            add("short_name".into(), stem);
        }
    }
}

impl Index {
    pub(crate) fn country(&self, text: &str) -> Option<String> {
        // The analyzer drops tokens of 40+ bytes; losing an address must not leave a bare country.
        if text.len() >= 40
            && text
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word.len() >= 40)
        {
            return None;
        }
        let folded = fold(text);
        if folded.is_empty() {
            return None;
        }
        if let Some(c) = self.countries.get(&folded) {
            return Some(c.clone());
        }
        // "india india": a repeated field the parser joined
        let words: Vec<&str> = folded.split(' ').collect();
        let half = words.len() / 2;
        (half > 0 && words.len().is_multiple_of(2) && words[..half] == words[half..])
            .then(|| self.countries.get(&words[..half].join(" ")).cloned())
            .flatten()
    }

    /// The countries a stated region may be in: those with an ISO 3166-2 code that ends in a
    /// written code ("PA", "BCS"), or the one whose region has that name.
    pub(crate) fn region_countries(&self, region: &str) -> Vec<String> {
        let code: String = region
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .collect::<String>()
            .to_uppercase();
        let mut found = vec![];
        if (2..=3).contains(&code.len())
            && code.len() == region.chars().filter(|c| *c != '.').count()
        {
            let suffix = format!("-{code}");
            found.extend(
                self.regions
                    .keys()
                    .filter_map(|k| k.strip_suffix(&suffix)?.to_lowercase().into()),
            );
        }
        let named = crate::matching::implied_country(
            &[("state".to_string(), region.to_string())]
                .into_iter()
                .collect(),
        );
        if !named.is_empty() {
            found.push(named);
        }
        found.sort();
        found.dedup();
        found
    }

    pub(super) fn chain(&self, mut p: u32) -> Vec<u32> {
        let mut out = vec![];
        while p != NONE && out.len() < 16 {
            out.push(p);
            p = self.places[p as usize].parent;
        }
        out
    }

    /// Places named `text`: exact name matches first, then those under a place named `within`,
    /// then by importance.
    pub(super) fn places(
        &self,
        text: &str,
        cc: Option<&str>,
        within: Option<&str>,
        ok: &dyn Fn(&Place) -> bool,
    ) -> Vec<Hit> {
        self.places_exact(text, cc, within, ok).0
    }

    /// `places`, and whether the first one is named exactly `text`; failing that, the same for
    /// `text` without an administrative word ("Vas County" is named "Vas").
    pub(super) fn places_exact(
        &self,
        text: &str,
        cc: Option<&str>,
        within: Option<&str>,
        ok: &dyn Fn(&Place) -> bool,
    ) -> (Vec<Hit>, bool) {
        let found = self.places_named(text, cc, within, ok, false);
        if found.0.is_empty()
            && let Some(bare) = without_admin_word(text)
        {
            // "Kreisfreie Stadt München" names a city; "Vas County" an area
            let city_word = ["city", "stadt", "kreisfreie", "township", "borough", "town"]
                .iter()
                .any(|w| text.split_whitespace().any(|t| t.to_lowercase() == *w));
            return self.places_named(&bare, cc, within, ok, !city_word);
        }
        found
    }

    pub(super) fn places_named(
        &self,
        text: &str,
        cc: Option<&str>,
        within: Option<&str>,
        ok: &dyn Fn(&Place) -> bool,
        area_named: bool,
    ) -> (Vec<Hit>, bool) {
        let cl = self.musts(self.f.names, text);
        if cl.is_empty() {
            return (vec![], false);
        }
        let within_text = within;
        let want = name_key(text);
        let long = long_words(text);
        // "Cauca Department" is named "Cauca"
        // a region written as its code ("Elmwood Park, NJ"): the "-NJ" of US-NJ
        let within_code = within
            .map(str::trim)
            .filter(|w| (2..=3).contains(&w.len()) && w.chars().all(|c| c.is_ascii_alphabetic()))
            .map(|w| format!("-{}", w.to_uppercase()));
        let within: Vec<u64> = within
            .filter(|w| !fold(w).is_empty())
            .into_iter()
            .flat_map(|w| std::iter::once(w.to_string()).chain(without_admin_word(w)))
            .map(|w| name_key(&w))
            .collect();
        let mut ranked = self.top_of(Kind::Searched, cc, cl, 100);
        // The stated region places a small town among many of its name ("Temple, PA"): when
        // none of the top 100 is inside it, look in the countries that have such a region too.
        let is_inside = |a: &DocAddress| {
            let id = self.fast(*a, "id") as u32;
            let pl = &self.places[id as usize];
            within.iter().any(|&w| {
                self.chain(id)
                    .iter()
                    .skip(1)
                    .any(|&x| self.places[x as usize].named(w))
            }) || within_code
                .as_ref()
                .is_some_and(|c| pl.region.ends_with(c.as_str()))
        };
        if cc.is_none()
            && let Some(region) = within_text
            && !ranked.iter().any(is_inside)
        {
            for country in self.region_countries(region) {
                for a in self.top_of(
                    Kind::Searched,
                    Some(&country),
                    self.musts(self.f.names, text),
                    100,
                ) {
                    if !ranked.contains(&a) {
                        ranked.push(a);
                    }
                }
            }
        }
        // The provinces made at startup are in no search index; like `<cc>, <code>`, they need
        // their country stated.
        let provinces = self.provinces.values().copied().filter(|&p| {
            let pl = &self.places[p as usize];
            cc.is_some_and(|cc| pl.cc.eq_ignore_ascii_case(cc)) && pl.named(want)
        });
        let ids: Vec<(usize, u32)> = provinces
            .map(|p| (0, p))
            .chain(
                ranked
                    .into_iter()
                    .enumerate()
                    .map(|(rank, a)| (rank, self.fast(a, "id") as u32)),
            )
            .filter(|(_, id)| ok(&self.places[*id as usize]))
            .filter(|(_, id)| {
                long.is_empty() || names_hold(self.places[*id as usize].all_names(), &long)
            })
            .collect();
        let named = |p: &Place| {
            p.named(want) || (p.cc.eq_ignore_ascii_case("id") && country::id::named(p, text))
        };
        // The most important exact match among administrative areas, and the population of the
        // largest exact-named settlement: only that settlement may outrank the area.
        let area = ids
            .iter()
            .map(|&(_, id)| &self.places[id as usize])
            .position(|p| {
                matches!(
                    &*p.subtype,
                    "region" | "macroregion" | "county" | "macrocounty"
                ) && named(p)
            })
            .map(|k| ids[k].1)
            .filter(|_| !area_named);
        let largest = ids
            .iter()
            .map(|&(_, id)| &self.places[id as usize])
            .filter(|p| p.subtype.as_ref() == "locality" && named(p))
            .map(|p| p.population)
            .max()
            .unwrap_or(0);
        let spelling = exact_key(text);
        let mut found: Vec<_> = ids
            .into_iter()
            .map(|(rank, id)| {
                let pl = &self.places[id as usize];
                let exact = named(pl);
                let chain = self.chain(id);
                let inside = within.iter().any(|&w| {
                    chain
                        .iter()
                        .skip(1)
                        .any(|&a| self.places[a as usize].named(w))
                }) || within_code
                    .as_ref()
                    .is_some_and(|c| pl.region.ends_with(c.as_str()));
                // A major city outranks a same-named region, as with Nominatim (Tokyo, New York),
                // and so does a town inside a same-named area (Brasília in the Federal District
                // also called Brasília, Yalova in Yalova Province).
                let town = pl.subtype.as_ref() == "locality"
                    && (matches!(&*pl.class, "city" | "town") || pl.population >= 10_000);
                let in_us_region = inside && pl.cc.eq_ignore_ascii_case("us");
                let own_town_name = exact
                    && town
                    && (in_us_region || pl.population >= largest)
                    && [&*pl.primary, pl.name(true)]
                        .iter()
                        .any(|n| exact_key(n) == spelling);
                let big = pl.subtype.as_ref() == "locality" && pl.population >= 500_000
                    || own_town_name
                        && pl.population >= largest
                        && area.is_some_and(|a| chain.contains(&a))
                    || area_named && !matches!(&*pl.subtype, "locality" | "localadmin");
                (
                    !exact,
                    !inside,
                    !(in_us_region && own_town_name),
                    !big,
                    rank,
                    id,
                )
            })
            .collect();
        found.sort();
        // Places outside the stated region ("big bend, co") only when none is inside it.
        if found.first().is_some_and(|f| !f.1) {
            found.retain(|f| !f.1);
        }
        let exact = found.first().is_some_and(|f| !f.0);
        (
            found
                .into_iter()
                .take(10)
                .map(|(.., id)| Hit::Place(id))
                .collect(),
            exact,
        )
    }

    /// The locality of country `cc` named `name`, or named so with or without a word that only
    /// says what it is ("Taboiaki" is "Taboiaki Village", "Village of Maia" is "Maia"): the
    /// most important of the places searches find, else one the builder added from GeoNames
    /// below `cities500`'s bar, which only this finds; else the place a name of GeoNames' that
    /// nothing else of the country has belongs to (`schema::ALTERNATES`). Without `gap`, only
    /// the places searches find. None when localities of the name lie 10 km or more apart.
    pub fn locality_named(&self, name: &str, cc: &str, gap: bool) -> Option<Hit> {
        const SUFFIXES: [&str; 2] = [" village", " hamlet"];
        const PREFIXES: [&str; 1] = ["village of "];
        let folded = fold(name);
        if folded.is_empty() {
            return None;
        }
        let bare = SUFFIXES
            .iter()
            .find_map(|s| folded.strip_suffix(s))
            .or_else(|| PREFIXES.iter().find_map(|p| folded.strip_prefix(p)))
            .filter(|b| !b.is_empty());
        let mut forms = vec![folded.clone()];
        forms.extend(bare.map(str::to_owned));
        if bare.is_none() {
            forms.extend(SUFFIXES.iter().map(|s| format!("{folded}{s}")));
        }
        let text = bare.unwrap_or(&folded);
        let ids: Vec<Vec<u32>> = [Kind::Searched, Kind::Small][..if gap { 2 } else { 1 }]
            .iter()
            .copied()
            .map(|kind| {
                let field = if matches!(kind, Kind::Small) {
                    self.f.small_names
                } else {
                    self.f.names
                };
                self.top_of(kind, Some(cc), self.musts(field, text), 20)
                    .into_iter()
                    .map(|a| self.fast(a, "id") as u32)
                    .filter(|&id| self.places[id as usize].subtype.as_ref() == "locality")
                    .collect()
            })
            .collect();
        let km = |a: &Place, b: &Place| {
            let dx = (a.x - b.x) * a.y.to_radians().cos();
            dx.hypot(a.y - b.y) * 111.2
        };
        let form = forms.iter().map(|f| name_key(f)).find_map(|key| {
            let named: Vec<&Place> = ids
                .iter()
                .flatten()
                .map(|&id| &self.places[id as usize])
                .filter(|p| p.named(key))
                .collect();
            Some((
                ids.iter()
                    .flatten()
                    .find(|&&id| self.places[id as usize].named(key))?,
                named,
            ))
        });
        let Some((&id, named)) = form else {
            // a name only GeoNames gives the place, and only it ("Gahnpa" is Ganta)
            let alternates = self.alternates.as_ref().filter(|_| gap)?;
            let cc = cc.to_ascii_uppercase();
            return forms.iter().find_map(|f| {
                let id = alternates.get([cc.as_bytes(), f.as_bytes()].concat())? as u32;
                (self.places.get(id as usize)?.subtype.as_ref() == "locality")
                    .then_some(Hit::Place(id))
            });
        };
        // namesakes apart: which one the query means is a guess
        if named.iter().any(|p| km(p, named[0]) >= 10.0) {
            return None;
        }
        Some(Hit::Place(id))
    }

    pub(crate) fn locality_supported(&self, hit: &Hit, query_name: &str) -> bool {
        use tantivy::schema::Value as _;
        let Hit::Place(id) = hit else {
            return false;
        };
        let place = &self.places[*id as usize];
        let name = fold(&place.primary);
        let typed = fold(query_name);
        let kind = place.class.as_ref();
        if matches!(kind, "village" | "hamlet")
            && (typed.strip_suffix(&format!(" {kind}")) == Some(name.as_str())
                || (kind == "village" && typed.strip_prefix("village of ") == Some(name.as_str())))
            && self.alternates.as_ref().is_some_and(|names| {
                names.get(
                    [
                        place.cc.to_ascii_uppercase().as_bytes(),
                        b"\0",
                        typed.as_bytes(),
                    ]
                    .concat(),
                ) == Some(*id as u64)
            })
        {
            return true;
        }
        let clauses = self.musts(self.f.city, &name);
        if clauses.is_empty() {
            return false;
        }
        // ponytail: inspect the 100 busiest matching streets; a spatial collector can recover
        // corroboration hidden by more than 100 distant namesakes without an unbounded scan.
        self.top_of(Kind::Street, Some(&place.cc), clauses, 100)
            .into_iter()
            .any(|address| {
                let dx = (self.fast_f64(address, "x") - place.x as f64)
                    * (place.y as f64).to_radians().cos();
                let dy = self.fast_f64(address, "y") - place.y as f64;
                dx.hypot(dy) * 111.195 < 5.0
                    && self.document(address).is_ok_and(|doc| {
                        doc.get_all(self.f.postal_town).any(|value| {
                            value
                                .as_str()
                                .and_then(|v| {
                                    serde_json::from_str::<(&str, &str, &str, &str)>(v).ok()
                                })
                                .is_some_and(|(_, _, city, _)| fold(city) == name)
                        })
                    })
            })
    }

    /// `text`, or its most specific part, if it names a place: words dropped from the front
    /// ("fra seynod" -> "seynod"), or for CJK the administrative parts ("南京市江宁区" ->
    /// "江宁区", "南京市").
    pub(super) fn resolve_place(&self, text: &str, cc: Option<&str>) -> Option<String> {
        let local = |p: &Place| !matches!(&*p.subtype, "country" | "dependency");
        let mut tries: Vec<String> = vec![text.to_string()];
        let words: Vec<&str> = text.split_whitespace().collect();
        tries.extend((1..words.len()).map(|i| words[i..].join(" ")));
        let mut part = String::new();
        let mut parts = vec![];
        for c in text.chars() {
            part.push(c);
            if "市区县省都道府県町村".contains(c) {
                parts.push(std::mem::take(&mut part));
            }
        }
        if parts.len() > 1 {
            tries.extend(parts.into_iter().rev());
        }
        let (found, outer) = tries.into_iter().find_map(|t| {
            let places = self.places(&t, cc, None, &local);
            (!places.is_empty()).then_some((t, places))
        })?;
        // "cabanes castelló/castellón": a town written before the province it is in is the town.
        let head = text.strip_suffix(found.as_str()).map(str::trim);
        if let Some(head) = head.filter(|h| !h.is_empty())
            && let (towns, true) = self.places_exact(head, cc, None, &local)
            && let Some(Hit::Place(town)) = towns.first()
            && outer
                .iter()
                .any(|h| matches!(h, Hit::Place(p) if p != town && self.chain(*town).contains(p)))
        {
            return Some(head.to_string());
        }
        Some(found)
    }

    /// Whether a place named exactly `name` (in country `cc`, if given) has its centre within
    /// `km` of the point.
    /// "Maplewood Township" may be named "Maplewood".
    pub fn place_near(&self, name: &str, cc: Option<&str>, lat: f32, lon: f32, km: f32) -> bool {
        std::iter::once(name.to_string())
            .chain(without_admin_word(name))
            .any(|name| {
                let want = name_key(&name);
                let local =
                    |p: &Place| !matches!(&*p.subtype, "country" | "dependency") && p.named(want);
                self.places(&name, cc, None, &local)
                    .iter()
                    .any(|h| match h {
                        Hit::Place(id) => {
                            let p = &self.places[*id as usize];
                            let dx = (p.x - lon) * lat.to_radians().cos();
                            dx.hypot(p.y - lat) * 111.2 < km
                        }
                        _ => false,
                    })
            })
    }

    /// The place of country `cc` (for Palestine, the West Bank's).
    pub fn country_place(&self, cc: &str) -> Option<Hit> {
        self.country_places
            .get(country::ps::country_place(cc))
            .map(|&p| Hit::Place(p))
    }

    /// The most important city, town or village whose own or English name is `name`, in the
    /// region with ISO 3166-2 code `code`.
    pub fn settlement_in(&self, name: &str, code: &str) -> Option<Hit> {
        self.named_in(name, code, &|p| {
            p.subtype.as_ref() == "locality"
                && !p.agglomeration
                && matches!(p.key(), "city" | "town" | "village")
        })
    }

    /// The county or district (North 24 Parganas) whose own or English name is `name`, in the
    /// region with ISO 3166-2 code `code`.
    pub fn district_in(&self, name: &str, code: &str) -> Option<Hit> {
        self.named_in(name, code, &|p| p.subtype.as_ref() == "county")
    }

    fn named_in(&self, name: &str, code: &str, ok: &dyn Fn(&Place) -> bool) -> Option<Hit> {
        let code = code.to_uppercase();
        let region = self.regions.get(&code)?;
        let cc = &*self.places[*region as usize].cc;
        let key = name_key(name);
        let named = |p: &Place| {
            ok(p)
                && [&*p.primary, p.name(true)]
                    .iter()
                    .any(|n| name_key(n) == key)
        };
        let (found, _) = self.places_named(name, Some(cc), None, &named, false);
        found.into_iter().find(|hit| {
            matches!(hit, Hit::Place(p) if self
                .region_code(&self.chain(*p))
                .is_some_and(|c| c.eq_ignore_ascii_case(&code)))
        })
    }

    /// Whether a place of country `cc` is named `text` exactly.
    pub fn place_named(&self, text: &str, cc: &str) -> bool {
        let key = name_key(text);
        !self
            .places_named(text, Some(cc), None, &|p| p.named(key), false)
            .0
            .is_empty()
    }

    /// Whether the region with ISO 3166-2 code `code` comes within `km` of a point: a region
    /// written with a town of the region next to it, which the town was once in (Arica in
    /// Tarapacá, before Arica y Parinacota was split from it).
    pub fn near_region(&self, lat: f64, lon: f64, code: &str, km: f64) -> bool {
        let coded = |lat: f64, lon: f64| {
            self.area_at(lat, lon).0.is_some_and(|p| {
                self.region_code(&self.chain(p))
                    .is_some_and(|c| c.eq_ignore_ascii_case(code))
            })
        };
        // ponytail: 16 bearings on 4 rings, so a region reaching in narrower than about a
        // sixteenth of the circle is missed; a distance to the polygon would not miss it.
        (1..=4).any(|ring| {
            let r = km * ring as f64 / 4.0 / 111.2;
            (0..16).any(|i| {
                let a = i as f64 * std::f64::consts::TAU / 16.0;
                let dlon = r * a.cos() / lat.to_radians().cos().max(0.01);
                coded(lat + r * a.sin(), lon + dlon)
            })
        })
    }

    /// The English name of a country's place.
    pub fn country_name(&self, cc: &str) -> Option<&str> {
        let place = self.country_places.get(cc)?;
        Some(self.places[*place as usize].name(true))
    }

    /// Every ISO 3166-2 code that names a region place or a subdivision below one, with that
    /// place.
    pub fn region_places(&self) -> impl Iterator<Item = (&str, u32)> {
        self.regions
            .iter()
            .chain(&self.subdivisions)
            .chain(&self.provinces)
            .map(|(code, &place)| (code.as_str(), place))
    }

    /// The one region of `cc` (with an ISO 3166-2 code) whose name `text` spells loosely; see
    /// [`crate::matching::region_words`]. Its words as one of the region's names, else all
    /// in one of its names ("Jammu and Kashmir" in Azad Jammu and Kashmir). None when no region
    /// or several regions fit ("Taipei" is also New Taipei's old name).
    pub fn region_spelt(&self, text: &str, cc: &str) -> Option<u32> {
        use crate::matching::region_words;
        let wanted = region_words(text);
        if wanted.is_empty() || wanted.concat().chars().count() < 3 {
            return None;
        }
        let cc = cc.to_lowercase();
        let cached = self.region_words.lock().unwrap().get(&cc).cloned();
        let names = match cached {
            Some(names) => names,
            None => {
                let mut names = vec![];
                for (code, place) in self.regions.iter().chain(&self.subdivisions) {
                    let pl = &self.places[*place as usize];
                    let in_country = code
                        .split('-')
                        .next()
                        .is_some_and(|c| c.eq_ignore_ascii_case(&cc))
                        || pl.cc.eq_ignore_ascii_case(&cc);
                    if in_country {
                        names.extend(pl.all_names().map(|n| (*place, region_words(n))));
                    }
                }
                let names: RegionWords = names.into();
                self.region_words.lock().unwrap().insert(cc, names.clone());
                names
            }
        };
        let one = |fits: &[u32]| {
            let first = *fits.first()?;
            fits.iter().all(|&p| p == first).then_some(first)
        };
        let exact: Vec<u32> = names
            .iter()
            .filter(|(_, words)| *words == wanted)
            .map(|(p, _)| *p)
            .collect();
        if !exact.is_empty() {
            return one(&exact);
        }
        let within: Vec<u32> = names
            .iter()
            .filter(|(_, words)| wanted.iter().all(|w| words.contains(w)))
            .map(|(p, _)| *p)
            .collect();
        one(&within)
    }

    /// The ISO 3166-2 code of the one top-level region of `cc` that `text` names
    /// ("coahuila de zaragoza" is MX-COA); see [`Self::region_spelt`].
    pub fn region_named(&self, text: &str, cc: &str) -> Option<Box<str>> {
        let key = format!("{}\0{text}", cc.to_lowercase());
        if let Some(code) = self.region_named.lock().unwrap().get(&key) {
            return code.clone();
        }
        let code: Option<Box<str>> = self.region_spelt(text, cc).and_then(|place| {
            self.regions
                .iter()
                .find(|(_, p)| **p == place)
                .map(|(code, _)| code.as_str().into())
        });
        let mut cache = self.region_named.lock().unwrap();
        // ponytail: emptied when full, not an LRU; stated states are a small vocabulary
        if cache.len() >= 100_000 {
            cache.clear();
        }
        cache.insert(key, code.clone());
        code
    }

    /// The code of the region a subdivision's place lies in.
    pub fn parent_region_code(&self, place: u32) -> Option<&str> {
        self.region_code(self.chain(place).get(1..)?)
    }

    /// `query` with a part that is a region's ISO 3166-2 code ("B.C.S" for Baja California Sur)
    /// replaced by the region's name; see [`crate::matching::with_region_names`].
    pub fn with_region_names(&self, query: &str) -> Option<String> {
        crate::matching::with_region_names(query, |code| {
            if self.country(code).is_some() {
                return None;
            }
            let suffix = format!("-{code}");
            let mut named = self.regions.iter().filter(|(k, _)| k.ends_with(&suffix));
            match (named.next(), named.next()) {
                (Some((_, &id)), None) => Some(self.places[id as usize].primary.to_string()),
                _ => None,
            }
        })
    }

    #[cold]
    pub(crate) fn country_first_label(&self, query: &str) -> Option<String> {
        if !query.contains('-')
            || query.chars().take(257).count() > 256
            || !query
                .chars()
                .all(|c| c.is_alphabetic() || c.is_whitespace() || c == '-')
        {
            return None;
        }
        let (country, rest, cc) = query.match_indices('-').rev().find_map(|(at, _)| {
            let (country, rest) = (&query[..at], query[at + 1..].trim());
            let cc = crate::matching::country_named(country);
            (!cc.is_empty() && country.chars().filter(|c| c.is_alphabetic()).count() >= 4)
                .then_some((country.trim(), rest, cc))
        })?;
        if rest.is_empty()
            || rest.split('-').any(|part| part.trim().is_empty())
            || rest
                .split('-')
                .filter(|part| part.chars().filter(|c| c.is_alphabetic()).count() >= 4)
                .map(crate::matching::country_named)
                .any(|other| !other.is_empty() && other != cc)
        {
            return None;
        }
        for (at, _) in rest.match_indices('-').rev() {
            let (region, town) = (&rest[..at], rest[at + 1..].trim());
            if let Some(id) = self.region_spelt(region, &cc)
                && self.places[id as usize].named(name_key(region))
            {
                return Some(format!("{town}, {region}, {country}"));
            }
        }
        Some(format!("{rest}, {country}"))
    }

    /// A country/subdivision/name slug. Some(empty) keeps a conflicting code or name from
    /// falling through to a less constrained interpretation.
    pub fn place_slug(&self, query: &str) -> Option<Vec<Hit>> {
        let mut parts = query.trim().splitn(3, '-');
        let (cc, division, town) = (parts.next()?, parts.next()?, parts.next()?);
        if cc.len() != 2
            || !cc.bytes().all(|c| c.is_ascii_alphabetic())
            || !(1..=3).contains(&division.len())
            || !division.bytes().all(|c| c.is_ascii_alphanumeric())
            || town.is_empty()
            || town.split('-').any(|word| word.is_empty())
            || !town.chars().all(|c| c.is_alphabetic() || c == '-')
        {
            return None;
        }
        let cc = self.country(cc)?;
        let code = format!("{}-{}", cc.to_uppercase(), division.to_uppercase());
        let Some(region) = self.region_query(&format!("{cc}, {code}")) else {
            return Some(vec![]);
        };
        let town = town.replace('-', " ");
        let key = name_key(&town);
        Some(
            self.places_named(
                &town,
                Some(&cc),
                Some(self.places[region as usize].name(true)),
                &|p| matches!(p.subtype.as_ref(), "locality" | "localadmin") && p.named(key),
                false,
            )
            .0
            .into_iter()
            .filter(|hit| matches!(hit, Hit::Place(id) if self.chain(*id).contains(&region)))
            .collect(),
        )
    }

    /// Reviewed membership observations, only after current lookups have abstained.
    pub fn historical_place(&self, query: &str) -> Option<Hit> {
        if query.chars().count() > 256 {
            return None;
        }
        let parts: Vec<_> = query.split(',').map(str::trim).collect();
        let [town, ancestor, country] = parts.as_slice() else {
            return None;
        };
        let cc = self.country(country)?;
        if self.country(ancestor).is_some() || self.country(town).is_some_and(|other| other != cc) {
            return None;
        }
        self.history
            .find(&self.places, town, ancestor, &cc)
            .map(Hit::Place)
    }

    /// `<cc>, <ISO 3166-2 code>`, as a query for a region by its code.
    pub(super) fn region_query(&self, q: &str) -> Option<u32> {
        let (cc, code) = q.split_once(", ")?;
        let code = code.trim().to_uppercase();
        (cc.trim().len() == 2 && code.starts_with(&format!("{}-", cc.trim().to_uppercase())))
            .then(|| {
                let found = self.regions.get(&code).or(self.subdivisions.get(&code));
                found.or(self.provinces.get(&code)).copied()
            })
            .flatten()
    }

    /// The ISO 3166-2 code of a place chain: the lowest place with a code of its own or coded
    /// region, so a district beats its region (UG-108 over UG-C) and a region its coded
    /// territory (WF-UV over FR-WF).
    pub(super) fn region_code(&self, chain: &[u32]) -> Option<&str> {
        // A child's inherited region column can disagree with its explicit region parent.
        chain
            .iter()
            .find_map(|p| {
                let pl = &self.places[*p as usize];
                self.own_codes.get(p).map(|c| &**c).or_else(|| {
                    (pl.subtype.as_ref() == "region" && !pl.region.is_empty())
                        .then_some(&*pl.region)
                })
            })
            .or_else(|| {
                chain
                    .iter()
                    .map(|&p| &*self.places[p as usize].region)
                    .find(|r| !r.is_empty())
            })
    }
}
