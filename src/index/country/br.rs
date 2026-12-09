/// CNEFE exports can put a site description in `SN (description)`, still *sem número*.
pub fn unnumbered(number: &str) -> bool {
    let number = number.trim();
    let marker = number
        .split_once(" (")
        .filter(|(_, detail)| detail.ends_with(')') && !number.contains(';'))
        .map_or(number, |(marker, _)| marker);
    marker.eq_ignore_ascii_case("SN") || marker.eq_ignore_ascii_case("S/N")
}

/// The statewide exports merge two register addresses at one point into "70 (ou 80)": both
/// numbers are that point's, in the `;` list the builder splits.
pub fn either_number(number: &str) -> Option<String> {
    let (first, rest) = number.trim().split_once(" (ou ")?;
    let second = rest.strip_suffix(')')?;
    let digits = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    (digits(first) && digits(second)).then(|| format!("{first};{second}"))
}

/// A Brazilian CEP is written NNNNN-NNN; some sources keep the dot of its older form (45.160-000).
pub(crate) fn undotted_cep(pc: String) -> String {
    let b = pc.as_bytes();
    let shaped = b.len() == 10
        && b[2] == b'.'
        && b[6] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 2 || i == 6 || c.is_ascii_digit());
    if shaped { pc.replacen('.', "", 1) } else { pc }
}

/// "Avenida Augusto de Lima, 1.715": a house number from 1000 on is written with a thousands
/// dot, which the index does not store. None when no word is such a number.
pub(crate) fn undotted_number(text: &str) -> Option<String> {
    let mut changed = false;
    let words: Vec<String> = text
        .split(' ')
        .map(|word| {
            let (number, tail) = match word.strip_suffix(',') {
                Some(n) => (n, ","),
                None => (word, ""),
            };
            match number.split_once('.') {
                Some((a, b))
                    if (1..=3).contains(&a.len())
                        && b.len() == 3
                        && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()) =>
                {
                    changed = true;
                    format!("{a}{b}{tail}")
                }
                _ => word.to_owned(),
            }
        })
        .collect();
    changed.then(|| words.join(" "))
}

/// The 27 federative units, as a municipality's "Itupiranga - PA" ends.
const UF: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE",
    "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
];

pub fn state(uf: &str) -> bool {
    UF.iter().any(|code| code.eq_ignore_ascii_case(uf))
}

pub fn cnefe_base(number: &str) -> bool {
    (1..=5).contains(&number.len())
        && !number.starts_with('0')
        && number.bytes().all(|b| b.is_ascii_digit())
}

pub fn cnefe_suffix(modifier: &str) -> bool {
    matches!(modifier.as_bytes(), [b'A'..=b'C'])
}

pub(crate) fn joined_suffix(part: &str) -> Option<String> {
    let (base, suffix) = part.split_once(' ')?;
    let suffix = suffix.trim_start();
    (cnefe_base(base) && suffix.len() == 1 && suffix.as_bytes()[0].is_ascii_alphabetic())
        .then(|| format!("{base}{suffix}"))
}

/// Two CEPs of one area, their first five digits, which were the whole CEP until 1992: a
/// municipality's general CEP ("36240-000") is written for houses its streets' CEPs
/// ("36240-057") now serve.
pub fn same_cep_area(a: &str, b: &str) -> bool {
    let digits = |p: &str| -> String { p.chars().filter(char::is_ascii_digit).collect() };
    let (a, b) = (digits(a), digits(b));
    a.len() == 8 && b.len() == 8 && a[..5] == b[..5]
}

/// A CEP as written, NNNNN-NNN or its eight digits.
pub fn cep(p: &str) -> bool {
    let (b, digits) = (p.as_bytes(), |r: &[u8]| r.iter().all(u8::is_ascii_digit));
    match b.len() {
        8 => digits(b),
        9 => b[5] == b'-' && digits(&b[..5]) && digits(&b[6..]),
        _ => false,
    }
}

/// "Itupiranga - PA" as the houses' postal town names it, "Itupiranga": with a CEP, the state
/// says nothing more.
pub(crate) fn municipality(part: String) -> String {
    match part.rsplit_once(" - ") {
        Some((town, uf)) if UF.contains(&uf.to_uppercase().as_str()) => town.to_owned(),
        _ => part,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thousands_dot_leaves_a_house_number() {
        for (typed, written) in [
            (
                "Avenida Augusto de Lima, 1.715",
                Some("Avenida Augusto de Lima, 1715"),
            ),
            (
                "Rua A, 1.715, Belo Horizonte",
                Some("Rua A, 1715, Belo Horizonte"),
            ),
            ("Rua A, 715", None),
            ("Rua A, 45.160-000", None),
            ("Rua A, 1.7", None),
        ] {
            assert_eq!(undotted_number(typed).as_deref(), written, "{typed}");
        }
    }

    #[test]
    fn merged_register_numbers_are_both_kept() {
        for (number, kept) in [
            ("70 (ou 80)", Some("70;80")),
            ("1593 (ou 1601)", Some("1593;1601")),
            ("SN (ou SN (CASA ))", None),
            ("70 (ou SN)", None),
            ("70", None),
        ] {
            assert_eq!(either_number(number).as_deref(), kept, "{number}");
        }
    }

    #[test]
    fn ceps_lose_their_old_dot_only() {
        for (stored, shown) in [
            ("45.160-000", "45160-000"),
            ("45160-000", "45160-000"),
            ("1234.5-678", "1234.5-678"),
            ("SW1A 2AA", "SW1A 2AA"),
        ] {
            assert_eq!(undotted_cep(stored.into()), shown);
        }
    }

    #[test]
    fn a_municipality_loses_only_a_states_code() {
        for (typed, kept) in [
            ("Itupiranga - PA", "Itupiranga"),
            ("Itupiranga - pa", "Itupiranga"),
            ("Lincoln - NE", "Lincoln - NE"),
            ("Itupiranga", "Itupiranga"),
        ] {
            assert_eq!(municipality(typed.into()), kept);
        }
        assert!(cep("68580-000") && cep("68580000"));
        assert!(same_cep_area("36240-000", "36240057"));
        assert!(!same_cep_area("83020-000", "83005550") && !same_cep_area("36240", "36240057"));
        assert!(!cep("6858-0000") && !cep("685800") && !cep("68580-0001"));
    }
}
