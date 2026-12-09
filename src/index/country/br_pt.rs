const TYPES: &[&str] = &[
    "r", "rua", "av", "avenida", "tv", "trav", "travessa", "al", "alameda", "estrada", "estr",
    "rodovia", "rod", "largo", "lg", "praca", "praça", "pc",
];

/// `text` without its road's street type ("Av. Waldemar Falcão, 121" for "Rua Waldemar Falcão"):
/// the types of a street are often mistaken or swapped ("Avenida" for "Rua"), and a lookup on the
/// name finds the street. None when the road has no type or nothing but it.
pub fn without_street_type(text: &str) -> Option<String> {
    let (road, rest) = text.split_once(',').unwrap_or((text, ""));
    let words: Vec<&str> = road.split_whitespace().collect();
    let at = words
        .iter()
        .position(|w| !w.starts_with(|c: char| c.is_ascii_digit()))?;
    let kind = words[at].trim_end_matches('.').to_lowercase();
    if !TYPES.contains(&kind.as_str()) || words.len() <= at + 1 {
        return None;
    }
    let mut kept = words;
    kept.remove(at);
    let rest = if rest.is_empty() {
        String::new()
    } else {
        format!(",{rest}")
    };
    Some(format!("{}{rest}", kept.join(" ")))
}

/// Street types written out that only Portuguese uses; Spanish has "Avenida" and "Alameda" too,
/// and French "av.".
const WRITTEN_OUT: &[&str] = &[
    "rua", "travessa", "praça", "praca", "estrada", "rodovia", "largo", "beco", "viela",
];

/// "02 Rua Santa Maria, Bairro Santa Maria, Godofredo Viana": libpostal lets a typed road with
/// its number first run on past the comma into the bairro, but reads the number written after
/// the road. That order and the number, when `whole`'s road ran on; the caller keeps it only if
/// libpostal then reads the number.
pub fn number_last(q: &str, whole: &[(String, String)]) -> Option<(String, String)> {
    let (head, rest) = q.split_once(',')?;
    let (number, road) = head.trim().split_once(' ')?;
    let road = road.trim();
    let kind = road.split_whitespace().next()?.to_lowercase();
    let stated = whole.iter().any(|(k, v)| {
        k == "country" && matches!(crate::matching::country_named(v).as_str(), "br" | "pt")
    });
    let ran_on = whole.iter().any(|(k, v)| {
        k == "road"
            && v.len() > road.len()
            && v.to_lowercase()
                .starts_with(&format!("{} ", road.to_lowercase()))
    });
    (!number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && (WRITTEN_OUT.contains(&kind.as_str())
            || (matches!(kind.as_str(), "avenida" | "alameda") && stated))
        && road.split_whitespace().count() >= 2
        && ran_on)
        .then(|| (format!("{road} {number},{rest}"), number.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_run_on_past_its_comma_takes_the_number_after_it() {
        let road = |v: &str| vec![("road".to_string(), v.to_string())];
        let q = "02 Rua Santa Maria, Bairro Santa Maria, Godofredo Viana, Brazil";
        assert_eq!(
            number_last(q, &road("rua santa maria bairro santa maria")),
            Some((
                "Rua Santa Maria 02, Bairro Santa Maria, Godofredo Viana, Brazil".into(),
                "02".into()
            ))
        );
        assert_eq!(number_last(q, &road("rua santa maria")), None);
        let q = "270 Alameda Pedroso, Distrito Comercial, Adamantina, Brazil";
        let mut whole = road("alameda pedroso distrito comercial");
        assert_eq!(number_last(q, &whole), None);
        whole.push(("country".into(), "brazil".into()));
        assert!(number_last(q, &whole).is_some());
        assert_eq!(
            number_last("02 Main Street, Bairro X", &road("main street bairro x")),
            None
        );
        assert_eq!(number_last("02 Rua, Bairro X", &road("rua bairro x")), None);
    }

    #[test]
    fn the_street_type_leaves_the_road() {
        for (typed, name) in [
            ("Av. Waldemar Falcão, 121", Some("Waldemar Falcão, 121")),
            ("Avenida Waldemar Falcão 121", Some("Waldemar Falcão 121")),
            (
                "121 Rua Waldemar Falcão, Salvador",
                Some("121 Waldemar Falcão, Salvador"),
            ),
            ("Waldemar Falcão, 121", None),
            ("Rua, 121", None),
            ("Rua", None),
        ] {
            assert_eq!(without_street_type(typed).as_deref(), name, "{typed}");
        }
    }
}
