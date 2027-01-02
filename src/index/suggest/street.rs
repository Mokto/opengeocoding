use super::*;
use crate::index::country::{aw_cw, be, br, co, ru, us};

/// A house number written as a part of its own, "12", "12A" or "nº 12", as the number:
/// short enough not to be a postcode.
pub(super) fn comma_number(part: &str) -> Option<&str> {
    let number = super::house_number(part);
    let digits = number.bytes().take_while(u8::is_ascii_digit).count();
    (matches!(digits, 1..=4)
        && number.len() <= digits + 1
        && number.bytes().skip(digits).all(|b| b.is_ascii_alphabetic()))
    .then_some(number)
}

/// The gold suite's deepest chain of rewrites is 3; one of each of the eight kinds is the most a
/// chain that never revisits its input should need.
pub(super) const MAX_RETRIES: usize = 8;

/// A rewrite that led back to its input or past `MAX_RETRIES`: cut, and reported, since without
/// the cut it recursed until the stack overflowed and took the process down.
#[track_caller]
pub(super) fn loop_stopped(retried: &str, depth: usize) {
    let at = std::panic::Location::caller();
    tracing::error!(retried, %at, depth, "retry loop stopped");
    sentry::capture_message(
        &format!(
            "{retried} retry loop stopped at {}:{}",
            at.file(),
            at.line()
        ),
        sentry::Level::Error,
    );
}

thread_local! {
    /// Set while `suggest_houses` runs: the search takes a house the parse lost only when the
    /// houses found agree, so it is given one per street name and place, without far copies.
    static ONE_HOUSE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// One house among a capped street list does not establish a unique registry-spelling repair.
    static TRUNCATED_STREETS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[derive(Default)]
struct StreetRetries {
    city: Vec<u32>,
    parts: Vec<Vec<String>>,
    comma_number: bool,
    bairro: bool,
}

/// A postcode the data holds without its separator, as it is written: "G1R2H1" is "G1R 2H1".
pub(super) fn spaced_postcode(pc: String, cc: Option<&str>) -> String {
    let b = pc.as_bytes();
    let shaped = |letters: &[usize]| {
        b.iter().enumerate().all(|(i, c)| {
            c.is_ascii_alphabetic() == letters.contains(&i) && c.is_ascii_alphanumeric()
        })
    };
    match cc.map(str::to_ascii_lowercase).as_deref() {
        Some("ca") if b.len() == 6 && shaped(&[0, 2, 4]) => format!("{} {}", &pc[..3], &pc[3..]),
        Some("nl") if b.len() == 6 && shaped(&[4, 5]) => format!("{} {}", &pc[..4], &pc[4..]),
        Some("pt") if b.len() == 7 && b.iter().all(u8::is_ascii_digit) => {
            format!("{}-{}", &pc[..4], &pc[4..])
        }
        Some("br") if b.len() == 8 && b.iter().all(u8::is_ascii_digit) => {
            format!("{}-{}", &pc[..5], &pc[5..])
        }
        _ => pc,
    }
}

impl Index {
    pub(super) fn suggest_number_comma(
        &self,
        typed: &Typed,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
    ) -> Vec<Suggestion> {
        let [number, road, rest @ ..] = typed.parts.as_slice() else {
            return vec![];
        };
        if number.len() > MAX_NUMBER
            || !number.starts_with(|c: char| c.is_ascii_digit())
            || !number
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'/' || c == b'-')
        {
            return vec![];
        }
        let mut parts = vec![format!("{number} {road}")];
        parts.extend_from_slice(rest);
        self.suggest_streets(
            &Typed {
                parts,
                open: typed.open,
            },
            cc,
            focus,
            want,
        )
        .into_iter()
        .filter(|s| s.kind == "address")
        .collect()
    }

    /// Streets, and houses when a number is typed, with the road in the first part and the
    /// town after a comma ("12 main st, spring"). With no comma the town may still end the text.
    /// The houses `suggest` would list for a whole address, without its places, landmarks
    /// and fallbacks: the search's lookup for a house its parse missed.
    pub fn suggest_houses(&self, text: &str, cc: Option<&str>, limit: usize) -> Vec<Suggestion> {
        let text = text.trim_start();
        if text.chars().count() > MAX_TEXT || text.trim().is_empty() || limit == 0 {
            return vec![];
        }
        struct OneHouse;
        impl Drop for OneHouse {
            fn drop(&mut self) {
                ONE_HOUSE.set(false);
            }
        }
        ONE_HOUSE.set(true);
        let _one = OneHouse;
        let mut out = match self.chinese_suggest(text, cc) {
            Some(found) => found,
            None => {
                // the whole address is written: its last word is finished
                let typed = Typed {
                    open: false,
                    ..Typed::new(text)
                };
                if typed.parts.is_empty() {
                    return vec![];
                }
                let mut found = self.suggest_streets(&typed, cc, None, limit);
                if !found.iter().any(|s| s.kind == "address") {
                    found = self.suggest_number_comma(&typed, cc, None, limit);
                }
                if !found.iter().any(|s| s.kind == "address")
                    && cc.is_none_or(|c| c.eq_ignore_ascii_case("th"))
                    && typed.parts.last().and_then(|p| self.country(p)).as_deref() == Some("th")
                    && let Some(trimmed) = th::road_and_postcode(text)
                {
                    found = self.suggest_houses(&trimmed, cc, limit);
                }
                found
            }
        };
        out.retain(|s| {
            s.kind == "address"
                && cc.is_none_or(|c| {
                    s.country_code.is_empty() || s.country_code.eq_ignore_ascii_case(c)
                })
        });
        out.truncate(limit);
        out
    }

    pub(super) fn city_first(
        &self,
        typed: &Typed,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
    ) -> Vec<Suggestion> {
        // Bound the number of place lookups even on a long line of single-letter words.
        let splits: Vec<_> = match typed.parts.as_slice() {
            [town, road] => vec![(town.as_str(), road.as_str())],
            [text] => text
                .match_indices(' ')
                .take(5)
                .map(|(i, _)| (&text[..i], &text[i + 1..]))
                .collect(),
            _ => return vec![],
        };
        for (town, road) in splits.into_iter().rev() {
            let city = self.cities(town, false, cc, focus);
            if !city.is_empty() {
                // Reversing the comma parts would close the road prefix, open the town
                // and allow the ordinary retries to drop the town constraint.
                return self.streets_of(city, road, typed.open, cc, focus, want);
            }
        }
        vec![]
    }

    /// "Rue de Rivoli 12 Paris": a number ends the road and the town follows with no comma.
    pub(super) fn number_then_town(
        &self,
        typed: &Typed,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
    ) -> Vec<Suggestion> {
        let [text] = typed.parts.as_slice() else {
            return vec![];
        };
        let words: Vec<&str> = text.split(' ').collect();
        // after the number, or after its suffix too ("12 bis Paris"), the longest town first
        let splits: std::collections::BTreeSet<usize> = (1..words.len())
            .filter(|&i| has_digit(words[i]))
            .flat_map(|i| [i + 1, i + 2])
            .filter(|&at| at < words.len() && !has_digit(words[at]))
            .take(6)
            .collect();
        let mut streets = vec![];
        for at in splits {
            let town = words[at..].join(" ");
            let mut city = self.cities(&town, false, cc, focus);
            let named = !city.is_empty();
            if !named && typed.open {
                city = self.cities(&town, true, cc, focus);
            }
            if city.is_empty() {
                continue;
            }
            let found = self.streets_of(city, &words[..at].join(" "), false, cc, focus, want);
            let (houses, roads): (Vec<_>, Vec<_>) =
                found.into_iter().partition(|s| s.kind == "address");
            if !houses.is_empty() {
                return houses;
            }
            if named && streets.is_empty() {
                streets = roads;
            }
        }
        streets
    }

    /// The settlements named `town`, or with `open` those a name of which starts so.
    fn cities(&self, town: &str, open: bool, cc: Option<&str>, focus: Option<&Focus>) -> Vec<u32> {
        let key = name_key(town);
        self.suggest_places(&[town.to_string()], open, cc, focus, Names::Strict, 8)
            .into_iter()
            .filter(|&(id, fit)| {
                let p = &self.places[id as usize];
                (if open { fit <= 2 } else { p.named(key) })
                    && (p.subtype.as_ref() == "locality" || p.city_like || p.settlement_twin)
            })
            .map(|(id, _)| id)
            .collect()
    }

    fn streets_of(
        &self,
        city: Vec<u32>,
        road: &str,
        open: bool,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
    ) -> Vec<Suggestion> {
        self.streets_from(
            &Typed {
                parts: vec![road.to_string()],
                open,
            },
            cc,
            focus,
            want,
            &mut StreetRetries {
                city,
                ..Default::default()
            },
        )
    }

    pub(in crate::index) fn suggest_streets(
        &self,
        typed: &Typed,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
    ) -> Vec<Suggestion> {
        self.streets_from(
            typed,
            cc,
            focus,
            want,
            &mut StreetRetries {
                parts: vec![typed.parts.clone()],
                ..Default::default()
            },
        )
    }

    /// `suggest_streets` retried with rewritten parts: none once the rewrite gives back parts
    /// already tried on the way here (the same lookups again would loop until the stack
    /// overflows), or past `MAX_RETRIES` rewrites.
    #[track_caller]
    fn retry_streets(
        &self,
        parts: Vec<String>,
        open: bool,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
        chain: &mut StreetRetries,
    ) -> Vec<Suggestion> {
        if chain.parts.contains(&parts) || chain.parts.len() > MAX_RETRIES {
            loop_stopped("suggest_streets", chain.parts.len());
            return vec![];
        }
        chain.parts.push(parts.clone());
        let found = self.streets_from(&Typed { parts, open }, cc, focus, want, chain);
        chain.parts.pop();
        found
    }

    fn streets_from(
        &self,
        typed: &Typed,
        cc: Option<&str>,
        focus: Option<&Focus>,
        want: usize,
        chain: &mut StreetRetries,
    ) -> Vec<Suggestion> {
        let one_part = typed.parts.len() == 1;
        let country = (!one_part)
            .then(|| {
                typed
                    .parts
                    .last()
                    .filter(|p| p.chars().count() > 3)
                    .and_then(|p| {
                        let cc = self.country(p)?;
                        // a region named so ("Georgia"), not one with the country's name as
                        // a later word ("South Australia", "Capital Region of Denmark")
                        (!self.name_candidates(&fold(p), false, false).iter().any(
                            |&(id, fit, _)| {
                                fit != INSIDE
                                    && (self.places[id as usize].subtype.as_ref() == "region"
                                        || self.own_codes.contains_key(&id)
                                        || self.subdivision_codes.contains_key(&id))
                            },
                        ))
                        .then_some(cc)
                    })
            })
            .flatten();
        if cc
            .zip(country.as_deref())
            .is_some_and(|(a, b)| !a.eq_ignore_ascii_case(b))
        {
            return vec![];
        }
        let stated = cc.is_some();
        // Palestine's streets carry its territories' codes, so the places' qualifiers check it
        let cc = cc.or(country.as_deref().filter(|c| *c != "ps"));
        let qualifiers = typed.parts[1..].join(", ");
        // A 4-digit code is read only with a country ("9169" is also a house number). When a
        // region shares the country's name ("Luxembourg" is a Belgian province, as "Georgia" is
        // a state), the country is not set above, so try the name once more for the postcode.
        let extracted = qualifiers
            .chars()
            .any(|c| c.is_ascii_digit())
            .then(|| {
                self.find_postcode(&qualifiers, cc)
                    .or_else(|| self.find_postcode(&us::zip5(&qualifiers), cc))
                    .or_else(|| {
                        if country.is_some() {
                            return None;
                        }
                        let named = self.country(typed.parts.last()?)?;
                        self.find_postcode(&qualifiers, Some(&named))
                    })
            })
            .flatten();
        // a stated France also means the places of its overseas departments, which have codes of
        // their own (their streets are France's)
        static SOVEREIGNS: LazyLock<std::collections::HashSet<&str>> = LazyLock::new(|| {
            let letters = || b'a'..=b'z';
            letters()
                .flat_map(|a| letters().map(move |b| String::from_utf8(vec![a, b]).unwrap()))
                .filter_map(|t| super::sovereign(&t))
                .collect()
        });
        let place_cc = cc.filter(|c| stated || !SOVEREIGNS.contains(c.to_lowercase().as_str()));
        let postcode = extracted.as_ref().map(|(pc, _)| pc.as_str());
        let parts = extracted
            .as_ref()
            .map(|(_, rest)| Typed::new(rest).parts)
            .unwrap_or_else(|| typed.parts[1..].to_vec());
        let parts = match postcode.filter(|pc| br::cep(pc)) {
            Some(_) => parts.into_iter().map(br::municipality).collect(),
            None if postcode.is_none() && cc == Some("ee") => {
                parts.into_iter().map(ee::without_postcode).collect()
            }
            None => parts,
        };
        // "Rua José Relvas nº 13": the mark says only that a number follows, as "č.p." does for a
        // Czech descriptive number; an evidential one is keyed with its mark ("č.ev. 169")
        let mut marked: Vec<String> = vec![];
        for w in typed.parts[0].split(' ') {
            match w.to_lowercase().as_str() {
                "nº" | "n.º" | "n°" | "n.°" | "č.p." | "čp." => {}
                _ if has_digit(w)
                    && marked
                        .last()
                        .is_some_and(|m| matches!(m.to_lowercase().as_str(), "č.ev." | "čev.")) =>
                {
                    *marked.last_mut().unwrap() = format!("č.ev. {w}");
                }
                _ => marked.push(w.to_string()),
            }
        }
        be::without_box(&mut marked);
        let raw: Vec<&str> = marked.iter().map(String::as_str).collect();
        // the number: the first or last word, when a road remains; both when both could be
        // ("11 Listopada 26" is house 26 on a road named for a date)
        let number_at = (raw.len() > 1)
            .then(|| {
                [0, raw.len() - 1].into_iter().filter(|&i| {
                    has_digit(raw[i])
                        && cz_sk::number_len(&schema::number_key(raw[i])) <= MAX_NUMBER
                })
            })
            .into_iter()
            .flatten();
        let mut tries: Vec<(Option<String>, bool, Vec<&str>)> = vec![];
        // before the number alone: "หมู่ 1" also names streets, which the rest would find
        let village = 0..{
            let n = raw.len();
            if cc.is_none_or(|c| c.eq_ignore_ascii_case("th")) {
                for len in 1..=4.min(n.saturating_sub(1)) {
                    for start in [0, n - len] {
                        let number = raw[start..start + len].join(" ");
                        if th::house_number(&number) {
                            let mut road = raw.clone();
                            road.drain(start..start + len);
                            tries.push((Some(number), start > 0, road));
                        }
                    }
                }
            }
            tries.len()
        };
        for i in number_at {
            tries.push((
                Some(raw[i].to_owned()),
                i == raw.len() - 1,
                raw.iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, w)| *w)
                    .collect(),
            ));
        }
        // "route 66": a digit word that is part of the road
        tries.push((None, false, raw.clone()));
        // "Muurlantie 340 A": OpenStreetMap keys some houses with the space, and Canada's
        // sources a fraction ("484 1/2 Sherbrook St")
        let fraction = |n: &str| {
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            n.split_once(' ').is_some_and(|(whole, part)| {
                digits(whole)
                    && part
                        .split_once('/')
                        .is_some_and(|(a, b)| digits(a) && digits(b))
            })
        };
        if raw.len() > 2 {
            for start in [0, raw.len() - 2] {
                let number = raw[start..start + 2].join(" ");
                if number.len() <= MAX_NUMBER
                    && (compact_house_suffix(&number).is_some()
                        || fraction(&number)
                        || ru::house_with_mark(&number.to_lowercase()))
                {
                    let mut road = raw.clone();
                    road.drain(start..start + 2);
                    tries.push((Some(number), start > 0, road));
                }
            }
        }
        if let Some(start) = aw_cw::shop_at(&raw) {
            let mut road = raw.clone();
            let number = road.drain(start..start + 3).collect::<Vec<_>>().join(" ");
            tries.push((Some(number), start > 0, road));
        }
        // "Plot 5574 Magoye Road", "VLTA Block 3 Lot 21": a number OpenStreetMap keys with its
        // label ("Plot", "Lot", "PT", "No", "Km"). Only the house of that whole key counts, so
        // a road named with a label and a number ("Lot 5 Road") never loses it to a street.
        let labelled = tries.len()..{
            let n = raw.len();
            for len in 2..=4.min(n.saturating_sub(1)) {
                for start in [0, n - len] {
                    let run = &raw[start..start + len];
                    let number = run.join(" ");
                    if !has_digit(run[0]) && has_digit(run[len - 1]) && number.len() <= 20 {
                        let mut road = raw.clone();
                        road.drain(start..start + len);
                        tries.push((Some(number), start > 0, road));
                    }
                }
            }
            tries.len()
        };
        // "AC 43 S # 86B-18": Bogotá's register keys the plate "86B 18". OpenStreetMap keys many
        // as written ("11-23"), so the plate comes last, after every try failed to find a house.
        let plate = cc
            .is_some_and(|c| c.eq_ignore_ascii_case("co"))
            .then(|| co::split_plate(&typed.parts[0]))
            .flatten();
        let plated = plate.is_some();
        tries.extend(plate.map(|(road, plate)| (Some(plate), true, road)));
        let mut out = vec![];
        let mut street_fallback = vec![];
        let mut streets = vec![];
        let last = tries.len() - 1;
        let scoped = std::cell::OnceCell::new();
        let municipal = std::cell::OnceCell::new();
        for (i, (number, at_end, road)) in tries.into_iter().enumerate() {
            if plated && !streets.is_empty() && i < last {
                continue;
            }
            let number_word = number.as_deref();
            let number_open = typed.open && one_part && at_end;
            let road_open = typed.open && one_part && !number_open;
            let road_words = words_open(&road.join(" "), road_open);
            if road_words.is_empty() {
                continue;
            }
            if postcode.is_some()
                && number_word.is_some()
                && (parts.len() <= 1 || ((2..=3).contains(&parts.len()) && country.is_some()))
            {
                // "9 pittevej, aidt, 8881 thorsø, denmark": a place between the road and the
                // postcode's town is another name of the house's place, or its postal town
                let candidates: &[usize] = if parts.len() == 3 { &[1, 0] } else { &[0] };
                for &at in candidates {
                    let city = parts
                        .get(at)
                        .filter(|p| country.is_none() || self.country(p) != country)
                        .map(|p| (p.as_str(), typed.open && parts.len() == 1));
                    let found = self.streets_typed(
                        &road_words,
                        false,
                        None,
                        number_word,
                        false,
                        cc,
                        postcode,
                        city,
                        want,
                    );
                    if found.iter().any(|s| s.kind == "address") {
                        return found;
                    }
                }
            }
            let found = if !chain.city.is_empty() {
                self.streets_typed(
                    &road_words,
                    road_open,
                    Some(&chain.city),
                    number_word,
                    number_open,
                    cc,
                    None,
                    None,
                    want,
                )
            } else if one_part {
                // "main st springfield": the end of the text may name the town, and then the
                // streets there are better than any other "main st"
                let mut found = vec![];
                let mut split = road_words.len();
                while split > 1 && road_words.len() - split < 3 && found.len() < want {
                    split -= 1;
                    let town = [road_words[split..].join(" ")];
                    // "55 Norfolk Street": the street's type is not a town ("Street" is one)
                    if canon::VARIANTS.iter().any(|(full, short)| {
                        (town[0] == *full || town[0] == *short)
                            && !matches!(*full, "saint" | "sankt" | "sint" | "sainte")
                    }) {
                        continue;
                    }
                    let ids = self.scope(&town, road_open, cc, focus, false);
                    if ids.is_empty() {
                        continue;
                    }
                    found.extend(self.streets_typed(
                        &road_words[..split],
                        false,
                        Some(&ids),
                        number_word,
                        false,
                        cc,
                        postcode,
                        None,
                        want - found.len(),
                    ));
                }
                let whole = self.streets_typed(
                    &road_words,
                    road_open,
                    None,
                    number_word,
                    number_open,
                    cc,
                    postcode,
                    None,
                    want,
                );
                // "Campo Grande, 83": with no house in either reading, the street named as typed
                // comes before the "Campo" streets of a town whose name ends in "Grande"
                let typed_name = road_words.join(" ");
                let named_so = whole.iter().any(|s| {
                    fold(s.display_name.split(',').next().unwrap_or_default()) == typed_name
                });
                let house = |v: &[Suggestion]| v.iter().any(|s| s.kind == "address");
                if named_so && !house(&found) && !house(&whole) {
                    found.splice(0..0, whole);
                } else {
                    found.extend(whole);
                }
                // a house on a street of that name anywhere before a street in the town the
                // end of the text may name ("Rua do Bispo 21": Bispo is also a town)
                if number_word.is_some() {
                    found.sort_by_key(|s| s.kind != "address");
                }
                found
            } else {
                let ids = scoped.get_or_init(|| {
                    let ids = self.scope(&parts, typed.open, place_cc, focus, true);
                    if ids.is_empty() && country.is_some() {
                        return self.scope(&parts[..parts.len() - 1], false, place_cc, focus, true);
                    }
                    ids
                });
                let mut found = if ids.is_empty() {
                    vec![]
                } else {
                    self.streets_typed(
                        &road_words,
                        false,
                        Some(ids),
                        number_word,
                        false,
                        cc,
                        postcode,
                        None,
                        want,
                    )
                };
                // a suburb the houses' addresses name but their places do not ("2 Clara St,
                // Randwick" is filed under Sydney), with nothing else after it but the country,
                // or the town around it ("22 Brackenburn Drive, Ohauiti, Tauranga, New Zealand").
                // A region code written after it ("Kingsford QLD") holds the houses to that region.
                // "941 University Court, Evansville, IN 47712": the town's region by its code
                // (or "Essex, Irvington Township, NJ 07111", after its county)
                let region_after = match parts.as_slice() {
                    [_, code] | [_, _, code] if country.is_none() => self.regions_coded(code, cc),
                    _ => vec![],
                };
                let town = match parts.as_slice() {
                    [town] => Some(town.clone()),
                    [town, _] if country.is_some() || !region_after.is_empty() => {
                        Some(town.clone())
                    }
                    [_, town, _] if !region_after.is_empty() && !has_digit(town) => {
                        Some(town.clone())
                    }
                    // both named by the houses, not a floor or door ("rådhuspladsen 1, 4.,
                    // københavn, denmark")
                    [suburb, town, _]
                        if country.is_some() && ![suburb, town].iter().any(|p| has_digit(p)) =>
                    {
                        Some(format!("{suburb} {town}"))
                    }
                    _ => None,
                };
                // a street alone, when its places are not under the town ("Roseburn Street,
                // Edinburgh" is Murrayfield's, in the City of Edinburgh)
                let street_only = !raw.iter().any(|w| has_digit(w));
                if (number_word.is_some() && !found.iter().any(|s| s.kind == "address")
                    || street_only && found.is_empty())
                    && let Some(town) = town
                        .as_ref()
                        .filter(|p| country.is_none() || self.country(p) != country)
                {
                    // "Rho (MI)": a province's code holds the houses to it, as a region's does;
                    // a sigla in parentheses that is no code ("Saint-Pierre (AO)") says no more
                    // than the town
                    let bracketed = town
                        .strip_suffix(')')
                        .and_then(|t| t.rsplit_once(" ("))
                        .filter(|(_, code)| code.len() == 2);
                    let coded = if region_after.is_empty() {
                        bracketed
                            .or(town.rsplit_once(' '))
                            .and_then(|(name, code)| {
                                let code = format!("{}-{code}", cc?).to_uppercase();
                                let region = self.regions.get(&code).copied().or_else(|| {
                                    self.subdivision_codes
                                        .iter()
                                        .find(|(_, c)| ***c == *code)
                                        .map(|(&p, _)| p)
                                })?;
                                Some((name, vec![region]))
                            })
                    } else {
                        Some((town.as_str(), region_after))
                    };
                    let (town, region) = match (&coded, bracketed) {
                        (Some((name, region)), _) => (*name, Some(&region[..])),
                        (None, Some((name, _))) => (name, None),
                        (None, None) => (town.as_str(), None),
                    };
                    // with a postcode, the town alone was looked for already. A town that is a
                    // part of the settlement the houses are filed under ("Bahnstraße 20, Wagram
                    // am Wagram, 3483" is Grafenwörth's) has them in its postcode there.
                    let by_town = if postcode.is_none() || region.is_some() {
                        let in_town = |town| {
                            self.streets_typed(
                                &road_words,
                                false,
                                region,
                                number_word,
                                false,
                                cc,
                                postcode,
                                Some((town, typed.open && parts.len() == 1)),
                                want,
                            )
                        };
                        let found = in_town(town);
                        match us::municipality(town).filter(|_| region.is_some()) {
                            Some(name) if !found.iter().any(|s| s.kind == "address") => {
                                in_town(name)
                            }
                            _ => found,
                        }
                    } else {
                        let settlements: Vec<u32> = ids
                            .iter()
                            .flat_map(|&id| {
                                self.chain(id).into_iter().skip(1).take_while(|&p| {
                                    matches!(
                                        self.places[p as usize].subtype.as_ref(),
                                        "locality"
                                            | "localadmin"
                                            | "borough"
                                            | "macrohood"
                                            | "neighborhood"
                                            | "microhood"
                                    )
                                })
                            })
                            .collect();
                        if settlements.is_empty() {
                            vec![]
                        } else {
                            self.streets_typed(
                                &road_words,
                                false,
                                Some(&settlements),
                                number_word,
                                false,
                                cc,
                                postcode,
                                None,
                                want,
                            )
                        }
                    };
                    if by_town.iter().any(|s| s.kind == "address")
                        || street_only && !by_town.is_empty()
                    {
                        found = by_town;
                    }
                }
                // "Calle Real 7, Pinedo, Valdegovía, Álava, Spain": a settlement the houses'
                // places do not name, before the municipality they are filed under. The
                // municipality must be a town, not only a region, and the settlement no place or
                // one within 50 km of it, with the house within 3 km; not a Danish floor, which
                // the floor fallback keeps
                if number_word.is_some()
                    && !found.iter().any(|s| s.kind == "address")
                    && parts.len() >= 3
                    && !has_digit(&parts[0])
                    && !dk::danish_floor(&parts[0])
                {
                    let (ids, towns, named) = municipal.get_or_init(|| {
                        let rest = &parts[1..];
                        let mut ids = self.scope(rest, typed.open, place_cc, focus, true);
                        if ids.is_empty() && country.is_some() {
                            ids = self.scope(&rest[..rest.len() - 1], false, place_cc, focus, true);
                        }
                        let towns: Vec<&Place> = ids
                            .iter()
                            .map(|&id| &self.places[id as usize])
                            .filter(|p| matches!(p.subtype.as_ref(), "locality" | "localadmin"))
                            .collect();
                        let named: Vec<&Place> = self
                            .places(&parts[0], place_cc, None, &|_| true)
                            .into_iter()
                            .filter_map(|h| match h {
                                Hit::Place(id) => Some(&self.places[id as usize]),
                                _ => None,
                            })
                            .collect();
                        (ids, towns, named)
                    });
                    let km = |p: &Place, x: f64, y: f64| {
                        ((p.x as f64 - x) * y.to_radians().cos()).hypot(p.y as f64 - y) * 111.0
                    };
                    let near = named.is_empty()
                        || named
                            .iter()
                            .any(|p| towns.iter().any(|t| km(p, t.x as f64, t.y as f64) < 50.0));
                    if !towns.is_empty() && near {
                        let mut by_municipality = self.streets_typed(
                            &road_words,
                            false,
                            Some(ids),
                            number_word,
                            false,
                            cc,
                            postcode,
                            None,
                            want,
                        );
                        // the settlement named picks among the municipality's same-named streets
                        if !named.is_empty() {
                            by_municipality.retain(|s| {
                                s.kind != "address" || named.iter().any(|p| km(p, s.x, s.y) < 3.0)
                            });
                        }
                        if by_municipality.iter().any(|s| s.kind == "address") {
                            found = by_municipality;
                        }
                    }
                }
                found
            };
            if (village.contains(&i) || labelled.contains(&i))
                && !found.iter().any(|s| s.kind == "address")
            {
                continue;
            }
            // a number read where it finds no house ("9.78 129" as house 9.78 on a "… 129"
            // street) gives way to a later reading that finds one
            if (plated || number_word.is_some()) && !found.iter().any(|s| s.kind == "address") {
                if streets.is_empty() {
                    streets = found;
                }
                continue;
            }
            if !found.is_empty() {
                out = found;
                break;
            }
        }
        if out.is_empty() {
            out = streets;
        }
        if !chain.city.is_empty() {
            return out;
        }
        // "Fulham Road, London, SW6 1HS": no house, and no street in the places named, so the
        // streets the postcode serves
        if out.is_empty() && postcode.is_some() && !raw.iter().any(|w| has_digit(w)) {
            let road = words(&raw.join(" "));
            out = self.streets_typed(&road, false, None, None, false, cc, postcode, None, want);
        }
        // "4 Church Street, Amberley, 7410, New Zealand": the town places a house the street's
        // postcode list does not name (New Zealand's register, or a Luxembourg house whose
        // neighbours on the street carry other codes). With no town, the postcode's own place.
        if !out.iter().any(|s| s.kind == "address")
            && raw.iter().any(|w| has_digit(w))
            && let Some((pc, rest)) = &extracted
        {
            let mut postcodes = vec![pc.clone()];
            let mut rest = rest.clone();
            while let Some((pc, without)) = self.find_postcode(&rest, cc) {
                postcodes.push(pc);
                rest = without;
            }
            let rest = Typed::new(&rest).parts;
            let town = if rest
                .iter()
                .any(|p| country.is_none() || self.country(p) != country)
            {
                Some(None)
            } else {
                self.postcodes(pc, cc)
                    .into_iter()
                    .find_map(|hit| match hit {
                        Hit::Postcode { place, .. } if place != NONE => {
                            Some(Some(self.places[place as usize].primary.to_string()))
                        }
                        _ => None,
                    })
            };
            if let Some(town) = town {
                let parts = [typed.parts[0].clone()]
                    .into_iter()
                    .chain(town)
                    .chain(rest)
                    .collect();
                // A postcode's place can contain that postcode and reconstruct an earlier input.
                if !chain.parts.contains(&parts) {
                    let found: Vec<_> = self
                        .retry_streets(parts, typed.open, cc, focus, want, chain)
                        .into_iter()
                        .filter(|s| {
                            s.kind == "address"
                                && postcodes
                                    .iter()
                                    .all(|pc| self.house_accepts_postcode(s, pc))
                        })
                        .collect();
                    if !found.is_empty() {
                        return found;
                    }
                }
            }
        }
        if !out.iter().any(|s| s.kind == "address") && raw.len() > 2 {
            for start in [0, raw.len() - 2] {
                if let Some(number) = compact_house_suffix(&raw[start..start + 2].join(" ")) {
                    let mut parts = typed.parts.clone();
                    parts[0] = raw[..start]
                        .iter()
                        .copied()
                        .chain([number.as_str()])
                        .chain(raw[start + 2..].iter().copied())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
                    if found.iter().any(|s| s.kind == "address") {
                        return found;
                    }
                }
            }
        }
        // "ul. M. Kopernika 11": the index names it Mikołaja Kopernika, mostly without "ul."; "Vinkli
        // tn 8" is on Vinkli tänav
        let respelt = || {
            pl::bare_road(&typed.parts[0], cc).or_else(|| {
                cc.filter(|c| c.eq_ignore_ascii_case("ee"))
                    .and_then(|_| ee::full_road(&typed.parts[0]))
            })
        };
        if !out.iter().any(|s| s.kind == "address")
            && let Some(bare) = respelt()
        {
            let mut parts = typed.parts.clone();
            parts[0] = bare;
            let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
            if out.is_empty() || found.iter().any(|s| s.kind == "address") {
                return found;
            }
        }
        // "شارع الكنيسه 5, مركز منفلوط, اسيوط": an Egyptian address's town parts as the index
        // names them
        if !out.iter().any(|s| s.kind == "address")
            && cc.is_none_or(|c| c.eq_ignore_ascii_case("eg"))
            && let Some(towns) = self.egyptian_towns(&typed.parts[1..], cc.is_some())
        {
            let parts = typed.parts[..1].iter().cloned().chain(towns).collect();
            let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
            if out.is_empty() || found.iter().any(|s| s.kind == "address") {
                return found;
            }
        }
        // "Rua dos Farias 12 2955-243 Pinhal Novo": a known postcode after the number starts
        // the town's part
        if !out.iter().any(|s| s.kind == "address")
            && let [whole] = typed.parts.as_slice()
        {
            let words: Vec<&str> = whole.split(' ').collect();
            let at = (2..words.len()).find(|&i| {
                has_digit(words[i - 1])
                    && has_digit(words[i])
                    && (words[i].len() >= 5 || words[i].contains(|c: char| !c.is_ascii_digit()))
                    && self.postcode_exists(words[i], cc)
            });
            let parts = at
                .map(|at| vec![words[..at].join(" "), words[at..].join(" ")])
                .filter(|parts| !chain.parts.contains(parts));
            if let Some(parts) = parts {
                let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
                if found.iter().any(|s| s.kind == "address") {
                    return found;
                }
            }
        }
        // "Rua Pereira Charula, 12, 5340-278 Macedo de Cavaleiros": the number as its own part,
        // also after a road named by a number ("AVENIDA 2204, 1370, Vilhena - RO")
        if !out.iter().any(|s| s.kind == "address")
            && !chain.comma_number
            && let [road, number, rest @ ..] = typed.parts.as_slice()
            && !road.split(' ').next().is_some_and(has_digit)
            && let Some(number) = comma_number(number)
                .map(std::borrow::Cow::Borrowed)
                .or_else(|| {
                    cc.filter(|c| c.eq_ignore_ascii_case("br"))?;
                    // a rural CNEFE number counts metres along its road ("RIO ACARA, 21906")
                    br::joined_suffix(number)
                        .map(std::borrow::Cow::Owned)
                        .or_else(|| {
                            let n = number.trim();
                            br::cnefe_base(n).then_some(std::borrow::Cow::Borrowed(n))
                        })
                })
        {
            let mut parts = vec![format!("{road} {number}")];
            parts.extend_from_slice(rest);
            chain.comma_number = true;
            let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
            chain.comma_number = false;
            if found.iter().any(|s| s.kind == "address") {
                return found;
            }
            // the street, when no house of that number exists in the data: where "Rua X, 27" is
            // the house form (elsewhere the part after the comma may be a floor). Only for the
            // two parts: a longer address has its town and country fallbacks to try first.
            if out.is_empty()
                && typed.parts.len() == 2
                && cc.is_some_and(|c| c.eq_ignore_ascii_case("pt") || c.eq_ignore_ascii_case("br"))
            {
                street_fallback = found;
            }
        }
        // "Avenida Calle 43 S # 86B-18": Bogotá's register names it "AC 43 S"
        if !out.iter().any(|s| s.kind == "address")
            && cc.is_some_and(|c| c.eq_ignore_ascii_case("co"))
            && let Some(road) = co::bogota_road(&typed.parts[0])
            && road.len() < typed.parts[0].len()
            && co::split_plate(&road).is_some()
        {
            let mut parts = typed.parts.clone();
            parts[0] = road;
            let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
            if found.iter().any(|s| s.kind == "address") {
                return found;
            }
        }
        // "12 Rua dos Farias": Portugal's register names it "R FARIAS". Only Portugal's form,
        // which expands no further: other countries' turn back ("straat" <-> "street").
        if !out.iter().any(|s| s.kind == "address")
            && typed.parts[0].split(' ').any(has_digit)
            && cc.map_or_else(
                || postcode.is_some_and(pt::portuguese_postcode),
                |c| c.eq_ignore_ascii_case("pt"),
            )
        {
            for road in crate::matching::road_expansions(&raw.join(" "), "pt") {
                let mut parts = typed.parts.clone();
                parts[0] = road;
                let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
                if found.iter().any(|s| s.kind == "address") {
                    return found;
                }
            }
        }
        if out.is_empty()
            && !ONE_HOUSE.get()
            && !one_part
            && cc.is_some_and(|c| c.eq_ignore_ascii_case("es"))
            && let Some(road) = es::registry_address(&typed.parts[0])
        {
            let mut parts = typed.parts.clone();
            parts[0] = road;
            let previous = TRUNCATED_STREETS.replace(false);
            let found: Vec<_> = self
                .retry_streets(parts, typed.open, cc, focus, want.max(2), chain)
                .into_iter()
                .filter(|s| s.kind == "address" && s.country_code == "es")
                .collect();
            let truncated = TRUNCATED_STREETS.get();
            TRUNCATED_STREETS.set(previous || truncated);
            if !truncated && found.len() == 1 {
                return found;
            }
        }
        // "Rua Santa Maria 02, Bairro Santa Maria, Godofredo Viana": bairros the places do not
        // hold between the street and its municipality or CEP, which still hold the house. Each
        // count of them dropped in turn, once per chain: dropped one per rewrite, a long address
        // ran past `MAX_RETRIES`.
        if !out.iter().any(|s| s.kind == "address")
            && !chain.bairro
            && cc.is_some_and(|c| c.eq_ignore_ascii_case("br"))
            && let [road, rest @ ..] = typed.parts.as_slice()
            && rest.first().is_some_and(|bairro| !has_digit(bairro))
            && let Some(last) = rest.iter().rposition(|p| {
                br::cep(p.trim())
                    || self
                        .scope(&[br::municipality(p.clone())], false, cc, None, false)
                        .iter()
                        .any(|&id| {
                            matches!(
                                &*self.places[id as usize].subtype,
                                "locality" | "localadmin" | "county"
                            )
                        })
            })
        {
            chain.bairro = true;
            for skip in (1..=last).take_while(|&skip| !has_digit(&rest[skip - 1])) {
                let parts = [road.clone()]
                    .into_iter()
                    .chain(rest[skip..].to_vec())
                    .collect();
                let found = self.retry_streets(parts, typed.open, cc, focus, want, chain);
                if found.iter().any(|s| s.kind == "address") {
                    chain.bairro = false;
                    return found;
                }
            }
            chain.bairro = false;
        }
        if out.is_empty() {
            out = street_fallback;
        }
        out.truncate(want);
        out
    }

    /// A whole address the lookups above take too literally: written from the country down
    /// ("Norway, 1960 LØKEN, Klapputveien 186"), without commas ("Lyngvegen 20 5382 SKOGSVÅG
    /// Norway"), with a four-digit postcode and no country ("Grenzweg 5a, 5033 Buchs AG"), or with
    /// the town or the street a letter off ("Wieherweg 12, 4460 Gelterkinden"). Houses of the
    /// typed number only, in the postcode and the town typed.
    pub(super) fn suggest_repaired(
        &self,
        typed: &Typed,
        cc: Option<&str>,
        want: usize,
    ) -> Vec<Suggestion> {
        // a house number and a postcode
        let coded = typed
            .parts
            .iter()
            .flat_map(|p| p.split(' '))
            .filter(|w| has_digit(w));
        if coded.count() < 2 {
            return vec![];
        }
        let mut parts = typed.parts.clone();
        if parts.len() >= 2 && self.country(&parts[0]).is_some() {
            parts.reverse();
        }
        if let [whole] = parts.as_slice() {
            parts = self.uncommaed(whole);
        }
        let country = parts
            .last()
            .filter(|_| parts.len() > 1)
            .and_then(|p| self.country(p));
        if country.is_some() {
            parts.pop();
        }
        if cc
            .zip(country.as_deref())
            .is_some_and(|(a, b)| !a.eq_ignore_ascii_case(b))
        {
            return vec![];
        }
        let cc = cc.or(country.as_deref());
        let [road, rest @ ..] = parts.as_slice() else {
            return vec![];
        };
        let raw: Vec<&str> = road.split(' ').collect();
        let n = raw.len();
        // "6 bis Boulevard des Écossais", "Fasanenstrasse 88c"
        let (number, road) = match raw.as_slice() {
            [first, second, road @ ..] if !road.is_empty() => {
                match compact_house_suffix(&format!("{first} {second}")) {
                    Some(number) => (number, road),
                    None if has_digit(raw[n - 1]) => (raw[n - 1].to_owned(), &raw[..n - 1]),
                    None if has_digit(first) => (first.to_string(), &raw[1..]),
                    None => match compact_house_suffix(&raw[n - 2..].join(" ")) {
                        Some(number) => (number, &raw[..n - 2]),
                        None => return vec![],
                    },
                }
            }
            [road @ .., last] if !road.is_empty() && has_digit(last) => (last.to_string(), road),
            [first, road @ ..] if !road.is_empty() && has_digit(first) => (first.to_string(), road),
            _ => return vec![],
        };
        let number = number.as_str();
        // a postcode, before its town or alone, and one town: a part more is a place the
        // houses may contradict
        let (mut postcode, mut town) = (None, None);
        for p in rest {
            let (head, tail) = p.split_once(' ').unwrap_or((p, ""));
            if postcode.is_none() && has_digit(head) && head.len() <= 8 && !has_digit(tail) {
                postcode = Some(head);
                if !tail.is_empty() && town.replace(tail).is_some() {
                    return vec![];
                }
            } else if town.is_none() && !has_digit(p) {
                town = Some(p.as_str());
            } else {
                return vec![];
            }
        }
        // every lookup below is held to the postcode
        if cz_sk::number_len(number) > MAX_NUMBER
            || postcode.is_none_or(|pc| self.docs_with(self.f.pcode, &pc_norm(pc)) == 0)
        {
            return vec![];
        }
        let houses = |road: &[String], scope: Option<&[u32]>, city: Option<&str>| {
            let city = city.map(|c| (c, false));
            self.streets_typed(
                road,
                false,
                scope,
                Some(number),
                false,
                cc,
                postcode,
                city,
                want,
            )
            .into_iter()
            .filter(|s| s.kind == "address")
            .collect::<Vec<_>>()
        };
        // the town as the houses' postal town, or a place of that name or a letter off it
        // ("Fjordvk"); never the postcode or the town alone when both are typed
        let towns = std::cell::OnceCell::new();
        let towns = || {
            towns.get_or_init(|| town.map(|t| self.scope(&[t.to_owned()], false, cc, None, true)))
        };
        let agreeing = |road: &[String]| {
            let found = houses(road, None, town);
            match towns() {
                Some(ids) if found.is_empty() && !ids.is_empty() => houses(road, Some(ids), None),
                _ => found,
            }
        };
        let road = words(&road.join(" "));
        let found = agreeing(&road);
        if !found.is_empty() {
            return found;
        }
        // "Grüt 4, 8752 Nfäels": a postal town one word of which is a letter off, held to the
        // postcode; a town with more words the postcode's streets lack is another town
        if let (Some(pc), Some(town)) = (postcode, town) {
            let typed = words(town);
            let in_postcode = |w: &str| {
                self.any_of(
                    Kind::Street,
                    cc,
                    vec![
                        must(term(self.f.city, w)),
                        must(term(self.f.pcode, &pc_norm(pc))),
                    ],
                )
            };
            let mut unknown = (0..typed.len()).filter(|&i| !in_postcode(&typed[i]));
            if let (Some(i), None) = (unknown.next(), unknown.next())
                && fuzzable(&typed[i])
            {
                let near = self.city_terms_near(&typed[i]);
                for near in near.iter().filter(|n| **n != typed[i] && in_postcode(n)) {
                    let mut city = typed.clone();
                    city[i].clone_from(near);
                    let found = houses(&road, None, Some(&city.join(" ")));
                    if !found.is_empty() {
                        return found;
                    }
                }
            }
        }
        let named = towns().as_deref().unwrap_or_default();
        self.respelt(&road.join(" "), town, named, postcode, cc)
            .map(|respelt| agreeing(&words(&respelt)))
            .unwrap_or_default()
    }

    /// Postal-town words within one edit of `word`, with its first letter.
    fn city_terms_near(&self, word: &str) -> Vec<String> {
        let mut out = std::collections::BTreeSet::new();
        if word.len() > MAX_WORD {
            return vec![];
        }
        for segment in self.searcher.segment_readers() {
            let Ok(index) = segment.inverted_index(self.f.city) else {
                continue;
            };
            let Ok(mut terms) = index.terms().search(OneEdit(word.as_bytes())).into_stream() else {
                continue;
            };
            while terms.advance() {
                out.extend(std::str::from_utf8(terms.key()).ok().map(String::from));
            }
        }
        out.into_iter().collect()
    }

    /// "Lyngvegen 20 5382 SKOGSVÅG Norway": an address typed without commas, split before the
    /// postcode that follows its house number and before the country that ends it.
    fn uncommaed(&self, whole: &str) -> Vec<String> {
        let words: Vec<&str> = whole.split(' ').collect();
        let code = |w: &str| {
            w.len() >= 4
                && w.starts_with(|c: char| c.is_ascii_digit())
                && w.bytes().all(|b| b.is_ascii_digit() || b == b'-')
        };
        let Some(at) = (2..words.len().saturating_sub(1)).find(|&i| {
            code(words[i])
                && words[..i].iter().any(|w| has_digit(w))
                && words[..i].iter().any(|w| !has_digit(w))
        }) else {
            return vec![whole.to_owned()];
        };
        let mut parts = vec![words[..at].join(" ")];
        let tail = &words[at..];
        match (1..=2.min(tail.len() - 2))
            .find(|&n| self.country(&tail[tail.len() - n..].join(" ")).is_some())
        {
            Some(n) => {
                parts.push(tail[..tail.len() - n].join(" "));
                parts.push(tail[tail.len() - n..].join(" "));
            }
            None => parts.push(tail.join(" ")),
        }
        parts
    }

    /// Ids of the places the parts name, to scope streets to: those places and all inside them.
    pub(in crate::index) fn scope(
        &self,
        parts: &[String],
        open: bool,
        cc: Option<&str>,
        focus: Option<&Focus>,
        codes: bool,
    ) -> Vec<u32> {
        // two letters of a name are too many places to scope streets to. Only after a comma is a
        // town misspelt or named by a later word ("main st, lodnon"): the end of "rue de rivoli"
        // or "united states" is not a town
        let short = open && parts.len() == 1 && parts[0].chars().count() < 3;
        // "…, ON, Canada": a region's code before its country is that region, not the places
        // with the word inside a name (Niagara-on-the-Lake)
        if codes
            && cc.is_some()
            && let [code, rest @ ..] = parts
            && !rest.is_empty()
            && rest
                .iter()
                .all(|p| !self.countries_named(&fold(p), false).is_empty())
        {
            let regions = self.regions_coded(&fold(code), cc);
            if !regions.is_empty() {
                return regions;
            }
        }
        let places = |names| -> Vec<u32> {
            self.suggest_places(parts, open, cc, focus, names, 8)
                .into_iter()
                .map(|(id, _)| id)
                .collect()
        };
        let mut ids = match (short, codes) {
            (true, _) => vec![],
            (false, false) => places(Names::Strict),
            (false, true) => {
                let ids = places(Names::Inside);
                if ids.is_empty() {
                    places(Names::Typo)
                } else {
                    ids
                }
            }
        };
        // an Egyptian town also means its markaz or qism counties, which hold its houses
        if cc.is_none_or(|c| c.eq_ignore_ascii_case("eg")) {
            let counties = self
                .suggest
                .egyptian_counties
                .get_or_init(|| eg::counties(&self.places));
            for at in 0..ids.len() {
                let pl = &self.places[ids[at] as usize];
                if pl.cc.eq_ignore_ascii_case("eg") && &*pl.subtype == "locality" {
                    for c in eg::town_counties(&self.places, counties, &self.chain(ids[at])) {
                        if !ids.contains(&c) {
                            ids.push(c);
                        }
                    }
                }
            }
        }
        // "main st, il" and "10 downing st, uk": a region's code, a country's name or code. Only
        // after a comma: in "main st" the "st" is a word being typed.
        if let ([one], true) = (parts, codes) {
            let q = fold(one);
            ids.extend(self.regions_coded(&q, cc));
            ids.extend(
                self.countries_named(&q, open)
                    .into_iter()
                    .filter(|c| cc.is_none_or(|cc| c.eq_ignore_ascii_case(cc)))
                    .filter_map(|c| self.country_places.get(c).copied()),
            );
        }
        ids.dedup();
        ids
    }

    /// The town parts of an Egyptian address as the index may hold them, if they differ: without
    /// the unit words when a place is named so ("مركز منفلوط" is منفلوط), once when the town
    /// repeats its governorate ("المنيا, المنيا"), and, with the country `stated`, without a
    /// suburb that names no place ("غرب النوباريه, البحيرة, 22773") while a postcode or two
    /// places remain.
    fn egyptian_towns(&self, parts: &[String], stated: bool) -> Option<Vec<String>> {
        let postcode = |p: &str| p.chars().all(|c| c.is_ascii_digit());
        let named = |p: &str| {
            let key = name_key(p);
            postcode(p)
                || self.country(p).is_some()
                || self
                    .suggest_places(&[p.to_owned()], false, Some("eg"), None, Names::Strict, 8)
                    .iter()
                    .any(|&(id, _)| self.places[id as usize].named(key))
        };
        let mut towns: Vec<(String, bool)> = parts
            .iter()
            .map(|p| match eg::bare_town(p) {
                Some(bare) if named(&bare) => (bare, true),
                _ => (p.clone(), named(p)),
            })
            .collect();
        towns.dedup_by(|b, a| fold(&a.0) == fold(&b.0));
        let places = towns
            .iter()
            .filter(|(p, known)| *known && !postcode(p) && self.country(p).is_none())
            .count();
        if stated && (places >= 2 || towns.iter().any(|(p, _)| postcode(p))) {
            towns.retain(|(_, known)| *known);
        }
        let towns: Vec<String> = towns.into_iter().map(|(p, _)| p).collect();
        (towns != parts).then_some(towns)
    }

    /// The regions whose ISO 3166-2 code ends with `code` ("IN" is US-IN), in `cc` if given.
    fn regions_coded(&self, code: &str, cc: Option<&str>) -> Vec<u32> {
        if !(2..=3).contains(&code.len()) {
            return vec![];
        }
        let suffix = format!("-{}", code.to_uppercase());
        self.regions
            .iter()
            .filter_map(|(code, &place)| {
                let pl = &self.places[place as usize];
                (code.ends_with(&suffix) && cc.is_none_or(|c| pl.cc.eq_ignore_ascii_case(c)))
                    .then_some(place)
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::index) fn streets_typed(
        &self,
        road: &[String],
        road_open: bool,
        scope: Option<&[u32]>,
        number: Option<&str>,
        number_open: bool,
        cc: Option<&str>,
        postcode: Option<&str>,
        city: Option<(&str, bool)>,
        want: usize,
    ) -> Vec<Suggestion> {
        let args = (
            road,
            road_open,
            scope,
            number,
            number_open,
            cc,
            postcode,
            city,
        );
        let found = self.streets_pooled(args, want, want.max(5) * 4);
        // A house of a common street name may be on a street the importance order puts far down:
        // with no town, look at more of them before giving up on the number.
        if number.is_some()
            && scope.is_none()
            && city.is_none()
            && !found.iter().any(|s| s.kind == "address")
        {
            let more = self.streets_pooled(args, want, WIDE_POOL);
            if more.iter().any(|s| s.kind == "address") {
                return more;
            }
        }
        found
    }

    #[allow(clippy::type_complexity)]
    fn streets_pooled(
        &self,
        (road, road_open, scope, number, number_open, cc, postcode, city): (
            &[String],
            bool,
            Option<&[u32]>,
            Option<&str>,
            bool,
            Option<&str>,
            Option<&str>,
            Option<(&str, bool)>,
        ),
        want: usize,
        pool: usize,
    ) -> Vec<Suggestion> {
        if road_open && road.len() == 1 && road[0].chars().count() < 3 {
            return vec![];
        }
        let Some((mut base, rarest)) = self.typed_words(self.f.names, road, road_open, cc) else {
            return vec![];
        };
        let mut in_town = None;
        if let Some((city, open)) = city {
            let Some((clauses, rarest)) =
                self.typed_words(self.f.city, &words_open(city, open), open, cc)
            else {
                return vec![];
            };
            base.extend(clauses);
            in_town = Some(rarest);
        }
        let in_scope = scope
            .map(|ids| {
                ids.iter()
                    .map(|id| self.docs_with(self.f.ids, &id.to_string()))
                    .sum::<u64>()
            })
            .into_iter()
            .chain(postcode.map(|pc| self.docs_with(self.f.pcode, &pc_norm(pc))))
            .chain(in_town)
            .min();
        let limit = if scope.is_some() {
            MAX_WORK_IN_TOWN
        } else if number.is_some() {
            MAX_WORK_NUMBERED
        } else {
            MAX_WORK
        };
        if rarest.min(in_scope.unwrap_or(u64::MAX)) > limit {
            return vec![];
        }
        let number = number.map(schema::number_key).filter(|n| !n.is_empty());
        let road_text = road.join(" ");
        let mut streets = vec![];
        // each name's best ranked part: its houses come before those of the name's other parts
        let mut first = HashMap::new();
        let mut segments = std::collections::HashSet::new();
        // the best place of the scope alone first: "5th avenue, new york" is Manhattan's
        // before any other in the state
        let phases: Vec<Option<&[u32]>> = match scope {
            Some(ids) if ids.len() > 1 => vec![Some(&ids[..1]), Some(ids)],
            other => vec![other],
        };
        for ids in phases {
            if first.len() >= want {
                break;
            }
            let mut cl: Vec<_> = base.iter().map(|(o, q)| (*o, q.box_clone())).collect();
            if let Some(pc) = postcode {
                cl.push(must(term(self.f.pcode, &pc_norm(pc))));
            }
            if let Some(ids) = ids {
                cl.push(must(Box::new(BooleanQuery::new(
                    ids.iter()
                        .map(|id| (Occur::Should, term(self.f.ids, &id.to_string())))
                        .collect(),
                ))));
            }
            let limit = pool;
            let matches = self.top_of(Kind::Street, cc, cl, limit);
            if matches.len() == limit {
                TRUNCATED_STREETS.set(true);
            }
            for a in matches {
                let doc: tantivy::TantivyDocument = self.searcher.doc(a).unwrap();
                let name = best_name(&doc, self.f.name, &road_text);
                let (sid, place) = (self.fast(a, "id") as u32, self.fast(a, "place") as u32);
                first.entry((fold(&name), place)).or_insert(sid);
                if segments.insert(sid) {
                    streets.push((a, sid, place, name));
                }
            }
        }
        let scope_rank = |place: u32| {
            scope.and_then(|ids| {
                self.chain(place)
                    .iter()
                    .filter_map(|c| ids.iter().position(|i| i == c))
                    .min()
            })
        };
        // those named as typed before those that only contain it ("Main Street" over "High
        // Springs Main Street")
        // and the street so named before one that goes on ("Gran Vía" before "Gran Vía del Sur")
        streets.sort_by_cached_key(|s| {
            let name = fold(&s.3);
            (
                scope_rank(s.2),
                !name.starts_with(&road_text),
                name != road_text,
                first.get(&(name, s.2)) != Some(&s.1),
                // of the streets so named, the one in the bigger town first
                Reverse(match s.2 {
                    NONE => 0,
                    place => self
                        .chain(place)
                        .iter()
                        .map(|&c| weight(&self.places[c as usize]))
                        .max()
                        .unwrap_or(0),
                }),
            )
        });
        let mut houses: Vec<(bool, Suggestion)> = vec![];
        let mut plain = vec![];
        // Each cell holds different houses, so every cell holding the number answers (a long
        // rural road numbers a house 1530 in several cells), with its far copy; deduplicate names
        // only for streets without it.
        let copies = !ONE_HOUSE.get();
        let mut answered = std::collections::HashSet::new();
        for (a, sid, place, name) in streets {
            let key = (fold(&name), place);
            if (number.is_none() || !copies) && answered.contains(&key) {
                continue;
            }
            let mut found = false;
            if let Some(n) = &number {
                let shard = sid as usize % self.numbers.len();
                let mut key = sid.to_be_bytes().to_vec();
                key.extend_from_slice(n.as_bytes());
                let far = (self.far[shard].as_ref())
                    .filter(|_| copies)
                    .and_then(|m| m.get(&key));
                let shard = &self.numbers[shard];
                let mut numbers: Vec<(String, u64)> = (shard.get(&key).into_iter().chain(far))
                    .map(|v| (n.clone(), v))
                    .collect();
                if numbers.is_empty()
                    && let Some((alt, v)) = self.house_record(sid, n)
                {
                    numbers.push((alt, v));
                }
                if numbers.is_empty()
                    && let Some(combined) = self.combined_number(&[a], n)
                {
                    let mut key = sid.to_be_bytes().to_vec();
                    key.extend_from_slice(combined.as_bytes());
                    numbers.extend(shard.get(&key).map(|v| (combined, v)));
                }
                if numbers.is_empty()
                    && cc.is_some_and(|c| c.eq_ignore_ascii_case("dk"))
                    && let Some(ends) = range_ends(n)
                {
                    for end in ends {
                        let mut key = sid.to_be_bytes().to_vec();
                        key.extend_from_slice(end.as_bytes());
                        numbers.extend(shard.get(&key).map(|v| (end.to_string(), v)));
                    }
                }
                if number_open {
                    let mut after = key.clone();
                    *after.last_mut().unwrap() += 1;
                    let mut stream = shard.range().ge(&key).lt(&after).into_stream();
                    while numbers.len() < 4
                        && let Some((k, v)) = stream.next()
                    {
                        if k != key.as_slice()
                            && let Ok(more) = std::str::from_utf8(&k[4..])
                        {
                            numbers.push((more.to_string(), v));
                        }
                    }
                }
                for (n, v) in numbers {
                    let (x, y, own) = schema::unpack(v);
                    if let Some(pc) = postcode.filter(|_| own > 0) {
                        use tantivy::schema::Value as _;
                        let doc: tantivy::TantivyDocument = self.searcher.doc(a).unwrap();
                        if doc
                            .get_all(self.f.pcode)
                            .nth(own as usize - 1)
                            .and_then(|v| v.as_str())
                            .map(pc_norm)
                            != Some(pc_norm(pc))
                        {
                            continue;
                        }
                    }
                    // the number as typed before one it only starts ("23" before "230")
                    let only_starts =
                        number_open && number.as_deref().is_some_and(|typed| typed != n);
                    houses.push((
                        only_starts,
                        self.street_suggestion(a, sid, place, &name, Some(&n), (x, y)),
                    ));
                    found = true;
                }
            }
            if found {
                answered.insert(key);
            } else {
                plain.push((sid, place, name, a));
            }
        }
        houses.sort_by_key(|(only_starts, _)| *only_starts);
        let mut out: Vec<Suggestion> = houses.into_iter().map(|(_, h)| h).collect();
        for (sid, place, name, a) in plain {
            if answered.insert((fold(&name), place)) {
                let xy = (self.fast_f64(a, "x"), self.fast_f64(a, "y"));
                out.push(self.street_suggestion(a, sid, place, &name, None, xy));
            }
        }
        out.truncate(want);
        out
    }

    /// [`ee::named_house`]'s farm, typed with its village: the house the data numbers with the
    /// name on a street named as the village.
    pub(super) fn ee_named_house(&self, text: &str) -> Option<Suggestion> {
        let (name, village) = ee::named_house(text)?;
        self.streets(village, Some(name), Some(village), None, Some("ee"), false)
            .into_iter()
            .find_map(|hit| match hit {
                Hit::Street {
                    doc,
                    sid,
                    place,
                    name: street,
                    number: Some(number),
                    x,
                    y,
                    ..
                } if fold(&street) == fold(village) => {
                    Some(self.street_suggestion(doc, sid, place, &street, Some(&number), (x, y)))
                }
                _ => None,
            })
    }

    /// A Latvian address typed out part by part ([`lv::aligned`]), whose parish and spelt or
    /// abbreviated types the completion does not know: the house of that street, or the named
    /// house on its village or parish, in the town stated.
    pub(super) fn lv_house(&self, text: &str) -> Option<Suggestion> {
        let parsed = lv::aligned(text)?;
        let get = |key: &str| {
            parsed
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.as_str())
        };
        let (road, number) = (get("road")?, get("house_number")?);
        // many villages share a name ("Bajāri" in Ropažu and Salaspils novads)
        let municipality = get("state").map(name_key);
        let within = |place: u32, x: f64, y: f64| {
            let chain = self.chain(place);
            let chain = self.house_chain(&chain, x, y).unwrap_or(chain);
            municipality.is_none_or(|m| chain.iter().any(|&p| self.places[p as usize].named(m)))
        };
        let (city, postcode) = (get("city"), get("postcode"));
        let lv = Some("lv");
        let mut hits = self.streets(road, Some(number), city, postcode, lv, false);
        if let Some(state) = get("state") {
            hits.extend(self.streets_in(
                road,
                Some(number),
                Some(state),
                city,
                postcode,
                lv,
                false,
            ));
        }
        hits.into_iter().find_map(|hit| match hit {
            Hit::Street {
                doc,
                sid,
                place,
                name,
                number: Some(number),
                x,
                y,
                ..
            } if name.split('\x1f').any(|n| fold(n) == fold(road))
                && place != NONE
                && within(place, x, y) =>
            {
                Some(self.street_suggestion(doc, sid, place, &name, Some(&number), (x, y)))
            }
            _ => None,
        })
    }

    /// The postcode the house carries, and the town its postal address names, written after the
    /// street as mail has them ("10, Ny Vestergade, København K, 1471, ...").
    fn add_postal(
        &self,
        a: tantivy::DocAddress,
        sid: u32,
        number: &str,
        display: &mut Vec<String>,
        cc: &str,
    ) {
        use tantivy::schema::Value as _;
        let shard = &self.numbers[sid as usize % self.numbers.len()];
        let mut key = sid.to_be_bytes().to_vec();
        key.extend_from_slice(number.as_bytes());
        let Some(value) = shard.get(&key).or_else(|| {
            key.truncate(4);
            key.extend_from_slice(schema::number_key(number).as_bytes());
            shard.get(&key)
        }) else {
            return;
        };
        let own = schema::unpack(value).2;
        let Ok(doc) = self.document(a) else {
            return;
        };
        let postcode = (own > 0)
            .then(|| doc.get_all(self.f.pcode).nth(own as usize - 1)?.as_str())
            .flatten()
            .map(pc_norm)
            .filter(|p| !p.is_empty());
        let town = postal_town(&doc, self.f.postal_town, number, postcode.as_deref()).map(|t| {
            if t.chars().any(char::is_lowercase) {
                t
            } else {
                t.split(' ')
                    .map(|w| {
                        let mut c = w.chars();
                        c.next()
                            .map(|f| {
                                f.to_uppercase()
                                    .chain(c.flat_map(char::to_lowercase))
                                    .collect()
                            })
                            .unwrap_or_default()
                    })
                    .collect::<Vec<String>>()
                    .join(" ")
            }
        });
        *display = display
            .iter()
            .flat_map(|d| d.split(", ").map(str::to_owned))
            .collect();
        let mut at = 2.min(display.len());
        if let Some(town) = town {
            match display[at..].iter().position(|l| fold(l) == fold(&town)) {
                Some(i) => at += i + 1,
                None => {
                    display.insert(at, town);
                    at += 1;
                }
            }
        }
        if let Some(pc) = postcode {
            let cc = (!cc.is_empty()).then_some(cc);
            let shown = self.postcode_display(&pc, cc);
            display.insert(at, spaced_postcode(shown, cc));
        }
    }

    pub(super) fn suggestion_place(
        &self,
        a: DocAddress,
        place: u32,
        x: f64,
        y: f64,
    ) -> (u32, bool) {
        // A road between towns is in no place, but in its country and a region's polygon.
        if place != NONE {
            return (place, false);
        }
        let Some(country) = self.doc_country(a) else {
            return (self.area_place(x, y, ""), true);
        };
        let region = self
            .area_at(y, x)
            .0
            .filter(|&p| self.places[p as usize].cc == self.places[country as usize].cc);
        (region.unwrap_or(country), false)
    }

    pub(in crate::index) fn street_suggestion(
        &self,
        a: tantivy::DocAddress,
        sid: u32,
        place: u32,
        name: &str,
        number: Option<&str>,
        (x, y): (f64, f64),
    ) -> Suggestion {
        let mut display: Vec<String> = number.map(String::from).into_iter().collect();
        display.push(name.to_string());
        let mut country_code = String::new();
        let (place, spatial) = self.suggestion_place(a, place, x, y);
        if place != NONE {
            if let Some(chain) = number
                .filter(|_| !spatial)
                .and_then(|_| self.house_chain(&self.chain(place), x, y))
            {
                self.address(&chain, false, &mut Map::new(), &mut display);
            } else if number.is_some() {
                display.push(self.local_label(place).to_string());
            } else {
                display.push(self.label(place).to_string());
            }
            country_code = ps::country(&self.places[place as usize].cc).to_string();
        }
        if let Some(n) = number {
            self.add_postal(a, sid, n, &mut display, &country_code);
        }
        Suggestion {
            id: match number {
                Some(n) => format!("h{sid}:{n}"),
                None => format!("s{sid}"),
            },
            retrieval_id: format!(
                "{}/{}{}:{}{}",
                self.suggestion_scope,
                if number.is_some() { "h" } else { "s" },
                a.segment_ord,
                a.doc_id,
                number
                    .map(|n| format!(":{}", schema::number_key(n)))
                    .unwrap_or_default(),
            ),
            display_name: display.join(", "),
            unverified_suffix: String::new(),
            kind: if number.is_some() {
                "address"
            } else {
                "street"
            },
            category: "",
            country_code,
            x,
            y,
            bbox: None,
        }
    }
}

/// "48-50" on a Danish street where the register numbers 48 and 50 apart: the two houses at its
/// ends. Elsewhere a hyphen is a plate or lot number ("46-50", "40-1"), not two houses.
fn range_ends(number: &str) -> Option<[&str; 2]> {
    let (a, b) = number.split_once('-')?;
    let (a, b) = (a.trim(), b.trim());
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    (digits(a) && digits(b) && a.parse::<u32>().ok()? < b.parse::<u32>().ok()?).then_some([a, b])
}

#[cfg(test)]
mod range_tests {
    use super::range_ends;

    #[test]
    fn a_range_is_its_two_ends() {
        assert_eq!(range_ends("48-50"), Some(["48", "50"]));
        assert_eq!(range_ends("48 - 50"), Some(["48", "50"]));
        assert_eq!(range_ends("40-1"), None);
        assert_eq!(range_ends("7-a"), None);
        assert_eq!(range_ends("48"), None);
    }
}
