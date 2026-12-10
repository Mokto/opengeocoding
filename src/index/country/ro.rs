//! Romanian addresses label their parts: "Bd. Iuliu Maniu nr. 7, bl. 1, sc. A, et. 3, ap. 12,
//! sector 6, București", "sat Totea de Hurezani, com. Hurezani, jud. Gorj". libpostal reads the
//! labels into the names ("cluj-napoca jud.", house number "nr. 7 bl. 1", a house "comuna
//! hurezani"), and the search then finds no town or no house. The same address without its
//! labels ("Bulevardul Iuliu Maniu 7, sector 6, București") is read correctly.

use crate::{
    index::{Hit, Index, Kind, name_key},
    proto::opengeocoding::FullAddress,
};

#[derive(Clone, Copy, PartialEq)]
enum Label {
    County,
    Commune,
    Village,
    Town,
    Sector,
    Number,
    Unit,
    Street(&'static str),
}

fn folded(word: &str) -> String {
    deunicode::deunicode(word).to_lowercase()
}

/// The label a word is, by its folded form.
fn label(word: &str) -> Option<Label> {
    Some(match folded(word).as_str() {
        "jud" | "judet" | "judetul" => Label::County,
        "com" | "comuna" => Label::Commune,
        "sat" | "satul" => Label::Village,
        "oras" | "orasul" | "mun" | "municipiul" | "municipiu" | "loc" | "localitatea" => {
            Label::Town
        }
        "sector" | "sectorul" | "sect" => Label::Sector,
        "nr" | "numar" | "numarul" => Label::Number,
        "bl" | "bloc" | "blocul" | "sc" | "scara" | "et" | "etaj" | "etajul" | "ap" | "apt"
        | "apartament" | "apartamentul" | "cam" | "camera" | "parter" | "corp" | "mansarda" => {
            Label::Unit
        }
        // street types written out as the map names them; "Str." folds to Strada's index form
        "bd" | "b-dul" | "bdul" | "bld" | "blvd" | "bulevardul" => Label::Street("Bulevardul"),
        "sos" | "soseaua" => Label::Street("Șoseaua"),
        "cal" | "calea" => Label::Street("Calea"),
        "al" | "aleea" => Label::Street("Aleea"),
        "spl" | "splaiul" => Label::Street("Splaiul"),
        "int" | "intr" | "intrarea" => Label::Street("Intrarea"),
        "p-ta" | "pta" | "piata" => Label::Street("Piața"),
        "prel" | "prelungirea" => Label::Street("Prelungirea"),
        "str" | "strada" => Label::Street("Strada"),
        _ => return None,
    })
}

/// The first word of `part` and the rest after it: words end at a space, a full stop or a
/// colon ("nr.28", "SC:B", "jud.Cluj").
fn first_word(part: &str) -> (&str, &str) {
    let end = part
        .find(|c: char| c.is_whitespace() || c == '.' || c == ':')
        .unwrap_or(part.len());
    let rest = part[end..].trim_start_matches(|c: char| c.is_whitespace() || c == '.' || c == ':');
    (&part[..end], rest)
}

fn bucharest(name: &str) -> bool {
    matches!(
        folded(name).trim(),
        "bucuresti" | "bucharest" | "municipiul bucuresti" | "mun bucuresti" | "mun. bucuresti"
    )
}

/// Bucharest's six numbered sectors; Chișinău's are named.
fn sector(rest: &str) -> Option<u8> {
    let n: u8 = rest.trim().parse().ok()?;
    (1..=6).contains(&n).then_some(n)
}

fn numeric(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
}

/// A word and what is glued to it after a full stop or colon: "nr.28", "SC:B", "Str.Teilor".
fn glued(token: &str) -> (&str, &str) {
    match token.find(['.', ':']) {
        Some(at) => (&token[..at], token[at + 1..].trim_start_matches(['.', ':'])),
        None => (token, ""),
    }
}

/// Street types only Romanian addresses use; "Bd.", "Str." and the like are other languages'
/// too, and say nothing without a Romanian number or unit label beside them.
fn romanian_type(word: &str) -> bool {
    matches!(
        folded(word).as_str(),
        "b-dul"
            | "bdul"
            | "bulevardul"
            | "sos"
            | "soseaua"
            | "calea"
            | "aleea"
            | "splaiul"
            | "intrarea"
            | "piata"
            | "p-ta"
            | "prelungirea"
            | "strada"
    )
}

struct Street {
    written: String,
    /// The type was written short or the number labelled, or units followed.
    labelled: bool,
    romanian_type: bool,
    short_type: bool,
    number_or_unit: bool,
}

/// A street part: its type written out, its name and its number, the units after it dropped.
fn street(part: &str) -> Option<Street> {
    let mut tokens: Vec<&str> = part.split_whitespace().collect();
    let mut kind = None;
    let (mut romanian, mut short) = (false, false);
    if let Some(first) = tokens.first().copied() {
        let (word, rest) = glued(first);
        if let Some(Label::Street(full)) = label(word) {
            kind = Some(full);
            romanian = romanian_type(word);
            short = folded(word) != folded(full);
            tokens.remove(0);
            if !rest.is_empty() {
                tokens.insert(0, rest);
            }
        }
    }
    let (mut name, mut number) = (vec![], None);
    let mut number_or_unit = false;
    let mut at = 0;
    while at < tokens.len() {
        let token = tokens[at];
        let (word, rest) = glued(token);
        match label(word) {
            Some(Label::Number) if !name.is_empty() && number.is_none() => {
                let n = if rest.is_empty() {
                    at += 1;
                    tokens.get(at).copied()?
                } else {
                    rest
                };
                numeric(n).then_some(())?;
                number = Some(n);
                number_or_unit = true;
            }
            // "bl. 1", "Scara C", "AP:121"; a bare "Etaj" may be part of a name
            Some(Label::Unit)
                if !name.is_empty()
                    && (!rest.is_empty() || token != word || at + 1 < tokens.len()) =>
            {
                number_or_unit = true;
                break;
            }
            _ if numeric(token) && number.is_none() && !name.is_empty() => number = Some(token),
            // a word after the number that labels nothing ("47 Sector 5")
            _ if number.is_some() => return None,
            _ => name.push(token),
        }
        at += 1;
    }
    if name.is_empty() {
        return None;
    }
    let mut written: Vec<&str> = kind.into_iter().collect();
    written.extend(&name);
    written.extend(number);
    Some(Street {
        written: written.join(" "),
        labelled: short || number_or_unit,
        romanian_type: romanian,
        // Polish "al." and Italian "int." also label numbered streets
        short_type: kind.is_some() && !romanian && !matches!(kind, Some("Aleea" | "Intrarea")),
        number_or_unit,
    })
}

/// `q` without its Romanian labels, read as a search reads an unlabelled address: the street
/// with its type written out and its number without "nr.", the units (bloc, scară, etaj,
/// apartament) dropped, the village, commune or town and the county as bare names, a Bucharest
/// sector as "Sector N" before the city, and Romania added when a county label, a numbered
/// sector or Bucharest says the address is Romanian. `None` when the query has no Romanian
/// label, names another country or has a part this cannot place.
pub fn plain(q: &str) -> Option<String> {
    let parts: Vec<&str> = q
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let mut head: Option<String> = None;
    let mut places: Vec<String> = vec![];
    let mut county = None;
    let mut sector_of = None;
    let mut city_at = None;
    let mut country = None;
    let mut romanian = false;
    let mut labelled = false;
    let (mut place_label, mut romanian_street, mut short_street) = (false, false, false);
    let mut number_or_unit = false;
    for (at, part) in parts.iter().enumerate() {
        let (word, rest) = first_word(part);
        match label(word) {
            Some(Label::County) if !rest.is_empty() => {
                county = Some(rest.to_string());
                romanian = true;
                labelled = true;
            }
            Some(Label::Commune | Label::Village | Label::Town) if !rest.is_empty() => {
                labelled = true;
                place_label = true;
                if bucharest(rest) {
                    romanian = true;
                    city_at = Some(places.len());
                }
                places.push(rest.to_string());
            }
            // "sector 6", "SECT 2 BUCURESTI"
            Some(Label::Sector) => {
                let (n, city) = first_word(rest);
                sector_of = Some(sector(n)?);
                if !city.is_empty() {
                    bucharest(city).then_some(())?;
                    city_at = Some(places.len());
                    places.push("București".into());
                }
                romanian = true;
                labelled = true;
            }
            Some(Label::Unit) => {
                labelled = true;
                number_or_unit = true;
            }
            Some(Label::Number) if head.is_some() && at > 0 => {
                let (n, after) = first_word(rest);
                (numeric(n)
                    && (after.is_empty() || label(first_word(after).0) == Some(Label::Unit)))
                .then_some(())?;
                let h = head.as_mut()?;
                (!h.ends_with(|c: char| c.is_ascii_digit())).then_some(())?;
                h.push(' ');
                h.push_str(n);
                labelled = true;
                number_or_unit = true;
            }
            _ if at == 0 => {
                let found = street(part)?;
                labelled |= found.labelled;
                romanian_street = found.romanian_type;
                short_street = found.short_type;
                number_or_unit |= found.number_or_unit;
                head = Some(found.written);
            }
            _ => {
                let cc = crate::matching::country_named(part);
                if !cc.is_empty() {
                    (cc == "ro").then_some(())?;
                    country = Some(part.to_string());
                    romanian = true;
                    continue;
                }
                // "Bucureşti Sectorul 1"
                let words: Vec<&str> = part.split_whitespace().collect();
                if let [.., s, n] = words[..]
                    && label(s) == Some(Label::Sector)
                    && let Some(n) = sector(n)
                    && bucharest(&words[..words.len() - 2].join(" "))
                {
                    sector_of = Some(n);
                    romanian = true;
                    labelled = true;
                    city_at = Some(places.len());
                    places.push("București".into());
                    continue;
                }
                if part.chars().any(|c| c.is_ascii_digit()) && !postcode_town(part) {
                    return None;
                }
                if bucharest(part) {
                    romanian = true;
                    city_at = Some(places.len());
                }
                places.push(part.to_string());
            }
        }
    }
    let evidence = romanian || place_label || romanian_street || (short_street && number_or_unit);
    if !labelled || !evidence {
        return None;
    }
    let mut out: Vec<String> = head.into_iter().collect();
    for (i, place) in places.into_iter().enumerate() {
        if Some(i) == city_at
            && let Some(n) = sector_of.take()
        {
            out.push(format!("Sector {n}"));
        }
        out.push(place);
    }
    if let Some(n) = sector_of {
        out.push(format!("Sector {n}"));
        out.push("București".into());
    }
    out.extend(county);
    match country {
        Some(c) => out.push(c),
        None if romanian => out.push("Romania".into()),
        None => {}
    }
    // the index spells ș and ț with a comma below; older keyboards type a cedilla
    let plain = out
        .join(", ")
        .replace('ş', "ș")
        .replace('ţ', "ț")
        .replace('Ş', "Ș")
        .replace('Ţ', "Ț");
    (plain != q && !out.is_empty()).then_some(plain)
}

/// A place written with its Romanian labels: "Comuna Hurezani, jud. Gorj", "sat Totea de
/// Hurezani, com. Hurezani, jud. Gorj", the county also bare and Romania after it. The commune
/// (or town) of that name in that county, as the index files a commune (a county), and the
/// village of that name in that commune; when the index lacks the village, its commune with
/// `false`, and when it lacks the commune or has two of its name, the county with `false`. Village names repeat across a county (Lunca, Deleni), and a commune's name is often
/// another commune's village's ("Comuna Stejaru" is not the village Stejaru in Crângeni), so
/// the labels say which. `None` when the query is not such a place or the commune is unknown.
pub(crate) fn place(index: &Index, q: &str) -> Option<(Hit, bool)> {
    let parts: Vec<&str> = q
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let (mut village, mut unit, mut county) = (None, None, None);
    let mut town = false;
    let last = parts.len().checked_sub(1)?;
    for (at, part) in parts.iter().enumerate() {
        let (word, rest) = first_word(part);
        let country = at == last && crate::matching::country_named(part) == "ro";
        match label(word) {
            _ if country => {}
            Some(Label::Village) if !rest.is_empty() && at == 0 => village = Some(rest),
            Some(label @ (Label::Commune | Label::Town)) if !rest.is_empty() && unit.is_none() => {
                unit = Some(rest);
                town = label == Label::Town;
            }
            Some(Label::County) if !rest.is_empty() && county.is_none() => county = Some(rest),
            // a bare county, last or before the country
            None if at + 2 >= parts.len() && at > 0 && county.is_none() => {
                index.region_spelt(part, "ro")?;
                county = Some(*part);
            }
            _ => return None,
        }
    }
    // "oraș Vlăhița" alone is read well enough by the search; a town's villages are not
    if town && village.is_none() {
        return None;
    }
    let (unit, county) = (unit?, county?);
    let region = index.region_spelt(county, "ro")?;
    let in_county = |id: u32| index.chain(id).contains(&region);
    // ponytail: the first 1,000 places of a name in Romania; no name repeats that often
    let named = |name: &str, subtype: &str| -> Vec<u32> {
        let key = name_key(name);
        index
            .top_of(
                Kind::Searched,
                Some("ro"),
                index.musts(index.f.names, name),
                1000,
            )
            .into_iter()
            .map(|a| index.fast(a, "id") as u32)
            .filter(|&id| {
                let place = &index.places[id as usize];
                place.subtype.as_ref() == subtype && place.named(key)
            })
            .collect()
    };
    let communes: Vec<u32> = named(unit, "county")
        .into_iter()
        .filter(|&id| in_county(id))
        .collect();
    // a commune the index lacks, or two of the name, leaves only the county
    let [commune] = communes[..] else {
        return Some((Hit::Place(region), false));
    };
    let within = |name: &str| {
        named(name, "locality")
            .into_iter()
            .find(|&id| index.chain(id).contains(&commune))
    };
    Some(match village {
        // the commune's village of its name, the place its name usually means
        None => (Hit::Place(within(unit).unwrap_or(commune)), true),
        Some(village) => match within(village) {
            Some(id) => (Hit::Place(id), true),
            None => (Hit::Place(commune), false),
        },
    })
}

/// The Bucharest sector a query states ("sector 6", "Sectorul 6", "SECT 6 BUCURESTI").
fn stated_sector(q: &str) -> Option<String> {
    plain(q)?
        .split(", ")
        .find(|p| {
            p.strip_prefix("Sector ")
                .is_some_and(|n| sector(n).is_some())
        })
        .map(str::to_owned)
}

/// A house answered in another Bucharest sector than the query states: the house of that
/// number on a street of that name in the stated sector, or `None` when that sector has none
/// (the answer then stays, but not as a good match). A street's name can repeat across
/// sectors; the sector is what tells them apart.
pub(crate) fn other_sector(index: &Index, q: &str, found: &FullAddress) -> Option<Option<Hit>> {
    let d = found.address_details.as_option()?;
    if d.country_code != "ro" || d.house_number.is_empty() {
        return None;
    }
    let sector = stated_sector(q)?;
    let areas = [&d.city, &d.town, &d.village, &d.suburb, &d.city_district];
    if areas.iter().any(|a| **a == sector) || !areas.iter().any(|a| a.starts_with("Sector ")) {
        return None;
    }
    let inside = |hit: &Hit| {
        index.render(hit, true)["address"]
            .as_object()
            .is_some_and(|a| a.values().any(|v| v.as_str() == Some(sector.as_str())))
    };
    Some(
        index
            .streets(
                &d.road,
                Some(&d.house_number),
                Some(&sector),
                None,
                Some("ro"),
                false,
            )
            .into_iter()
            .find(|h| {
                matches!(
                    h,
                    Hit::Street {
                        number: Some(_),
                        ..
                    }
                ) && inside(h)
            }),
    )
}

/// "Cluj-Napoca 400165": a town and its six-digit postcode, in either order.
fn postcode_town(part: &str) -> bool {
    let words: Vec<&str> = part.split_whitespace().collect();
    let code = |w: &&str| w.len() == 6 && w.bytes().all(|b| b.is_ascii_digit());
    words.iter().filter(|w| code(w)).count() == 1
        && words.iter().filter(|w| !code(w)).count() > 0
        && words
            .iter()
            .filter(|w| !code(w))
            .all(|w| !w.chars().any(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn labels_are_read_off() {
        for (q, want) in [
            (
                "Bulevardul Regina Elisabeta nr. 47, București",
                Some("Bulevardul Regina Elisabeta 47, București, Romania"),
            ),
            (
                "Bd. Regina Elisabeta 47, București",
                Some("Bulevardul Regina Elisabeta 47, București, Romania"),
            ),
            (
                "Strada Memorandumului 28, Cluj-Napoca, jud. Cluj",
                Some("Strada Memorandumului 28, Cluj-Napoca, Cluj, Romania"),
            ),
            (
                "Strada Memorandumului 28, Cluj-Napoca, județul Cluj",
                Some("Strada Memorandumului 28, Cluj-Napoca, Cluj, Romania"),
            ),
            (
                "Comuna Hurezani, judetul Gorj",
                Some("Hurezani, Gorj, Romania"),
            ),
            (
                "Bulevardul Iuliu Maniu 7, bl. 1, sc. A, ap. 12, București",
                Some("Bulevardul Iuliu Maniu 7, București, Romania"),
            ),
            (
                "Bd. Iuliu Maniu nr. 7, bl. 1, sc. A, et. 3, ap. 12, sector 6, Bucuresti",
                Some("Bulevardul Iuliu Maniu 7, Sector 6, Bucuresti, Romania"),
            ),
            (
                "sat Totea de Hurezani, com. Hurezani, jud. Gorj",
                Some("Totea de Hurezani, Hurezani, Gorj, Romania"),
            ),
            (
                "Sat Crețești, Comuna Bistra, Județul Alba",
                Some("Crețești, Bistra, Alba, Romania"),
            ),
            ("mun. Dej, jud. Cluj", Some("Dej, Cluj, Romania")),
            ("Comuna Hurezani, Gorj", Some("Hurezani, Gorj")),
            (
                "Str. Memorandumului nr. 28, Cluj-Napoca",
                Some("Strada Memorandumului 28, Cluj-Napoca"),
            ),
            ("Str.Teilor Nr.2, Curtici", Some("Strada Teilor 2, Curtici")),
            (
                "Str. Gheorghe Doja, Nr.3, Satu Mare 440030, Romania",
                Some("Strada Gheorghe Doja 3, Satu Mare 440030, Romania"),
            ),
            (
                "B-dul UNIRII, Nr. 80, Bloc J1, Scara 1, Etaj 9, Apartament 52, Sectorul 3, Bucureşti",
                Some("Bulevardul UNIRII 80, Sector 3, București, Romania"),
            ),
            (
                "Strada JIULUI, Nr. 8, Bucureşti Sectorul 1",
                Some("Strada JIULUI 8, Sector 1, București, Romania"),
            ),
            (
                "BD GARII OBOR NR 8C, SECT 2 BUCURESTI",
                Some("Bulevardul GARII OBOR 8C, Sector 2, București, Romania"),
            ),
            (
                "Calea Victoriei nr. 12, sector 1, București",
                Some("Calea Victoriei 12, Sector 1, București, Romania"),
            ),
            (
                "STR. PLOPILOR 68, SC:B, AP:121, CLUJ-NAPOCA",
                Some("Strada PLOPILOR 68, CLUJ-NAPOCA"),
            ),
        ] {
            assert_eq!(plain(q).as_deref(), want, "{q}");
        }
    }

    #[test]
    fn unlabelled_foreign_and_unreadable_queries_are_left_alone() {
        for q in [
            "Bulevardul Regina Elisabeta 47, București",
            "Strada Principală 120, Sânmartin, Harghita",
            "Bd Haussmann 5, Paris",
            "ul. Długa nr 5, Warszawa",
            "Hauptstr. Nr. 5, Berlin",
            "str. Ștefan cel Mare 1, mun. Chișinău, Moldova",
            "Bd. Iuliu Maniu 7, sector 9, București",
            "12TH FLOOR, ONE TOWER, 165, CALEA FLOREASCA",
            "al. Jerozolimskie nr 5, Warszawa",
            "Str. Memorandumului 28, Cluj-Napoca",
        ] {
            assert_eq!(plain(q), None, "{q}");
        }
    }
}
