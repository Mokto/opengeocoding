use super::*;
use crate::{Case, Want, at_house, case, place, street, town};

/// Romania as Overture files it: județe are regions, communes and municipalities counties, and
/// their villages and towns localities. Bucharest is a region whose sectors are localities, the
/// city's point in Sector 1. Gorj has two communes with a village Plopu each, and Bihor and
/// Harghita each a commune Sânmartin; only Bihor's has a Strada Principală.
pub const PLACES: &[Place] = &[
    place!(
        "ro",
        "country",
        "",
        "RO",
        "",
        19_000_000,
        (25.0, 46.0),
        "",
        "România",
        &[("ro", "România"), ("en", "Romania")]
    ),
    place!(
        "ro-b",
        "region",
        "",
        "RO",
        "RO-B",
        1_700_000,
        (26.1, 44.43),
        "ro",
        "București",
        &[("ro", "București"), ("en", "Bucharest")]
    ),
    place!(
        "ro-b-sector-1",
        "locality",
        "",
        "RO",
        "RO-B",
        0,
        (26.1, 44.46),
        "ro-b",
        "Sector 1",
        &[]
    ),
    place!(
        "ro-b-sector-5",
        "locality",
        "",
        "RO",
        "RO-B",
        0,
        (26.08, 44.4),
        "ro-b",
        "Sector 5",
        &[]
    ),
    place!(
        "ro-b-sector-6",
        "locality",
        "",
        "RO",
        "RO-B",
        0,
        (26.03, 44.44),
        "ro-b",
        "Sector 6",
        &[]
    ),
    place!(
        "ro-bucuresti",
        "locality",
        "city",
        "RO",
        "RO-B",
        1_700_000,
        (26.1, 44.45),
        "ro-b-sector-1",
        "București",
        &[("ro", "București"), ("en", "Bucharest")]
    ),
    place!(
        "ro-cj",
        "region",
        "",
        "RO",
        "RO-CJ",
        690_000,
        (23.6, 46.8),
        "ro",
        "Cluj",
        &[("ro", "Cluj")]
    ),
    place!(
        "ro-cj-cluj-napoca-mun",
        "county",
        "",
        "RO",
        "RO-CJ",
        290_000,
        (23.59, 46.77),
        "ro-cj",
        "Cluj-Napoca",
        &[]
    ),
    place!(
        "ro-cluj-napoca",
        "locality",
        "city",
        "RO",
        "RO-CJ",
        290_000,
        (23.59, 46.77),
        "ro-cj-cluj-napoca-mun",
        "Cluj-Napoca",
        &[("ro", "Cluj-Napoca")]
    ),
    place!(
        "ro-gj",
        "region",
        "",
        "RO",
        "RO-GJ",
        310_000,
        (23.4, 45.0),
        "ro",
        "Gorj",
        &[("ro", "Gorj")]
    ),
    place!(
        "ro-gj-hurezani",
        "county",
        "",
        "RO",
        "RO-GJ",
        1_200,
        (23.65, 44.8),
        "ro-gj",
        "Hurezani",
        &[]
    ),
    place!(
        "ro-gj-hurezani-village",
        "locality",
        "village",
        "RO",
        "RO-GJ",
        500,
        (23.652, 44.801),
        "ro-gj-hurezani",
        "Hurezani",
        &[]
    ),
    place!(
        "ro-gj-totea-de-hurezani",
        "locality",
        "village",
        "RO",
        "RO-GJ",
        300,
        (23.62, 44.82),
        "ro-gj-hurezani",
        "Totea de Hurezani",
        &[]
    ),
    place!(
        "ro-gj-plopu-hurezani",
        "locality",
        "village",
        "RO",
        "RO-GJ",
        200,
        (23.67, 44.78),
        "ro-gj-hurezani",
        "Plopu",
        &[]
    ),
    place!(
        "ro-gj-licurici",
        "county",
        "",
        "RO",
        "RO-GJ",
        2_000,
        (23.55, 44.9),
        "ro-gj",
        "Licurici",
        &[]
    ),
    place!(
        "ro-gj-plopu-licurici",
        "locality",
        "village",
        "RO",
        "RO-GJ",
        150,
        (23.53, 44.92),
        "ro-gj-licurici",
        "Plopu",
        &[]
    ),
    place!(
        "ro-hr",
        "region",
        "",
        "RO",
        "RO-HR",
        290_000,
        (25.6, 46.6),
        "ro",
        "Harghita",
        &[("ro", "Harghita")]
    ),
    place!(
        "ro-hr-sanmartin",
        "county",
        "",
        "RO",
        "RO-HR",
        2_800,
        (25.94, 46.27),
        "ro-hr",
        "Sânmartin",
        &[]
    ),
    place!(
        "ro-hr-sanmartin-village",
        "locality",
        "village",
        "RO",
        "RO-HR",
        1_300,
        (25.941, 46.271),
        "ro-hr-sanmartin",
        "Sânmartin",
        &[]
    ),
    place!(
        "ro-hr-vlahita-oras",
        "county",
        "",
        "RO",
        "RO-HR",
        6_000,
        (25.53, 46.35),
        "ro-hr",
        "Vlăhița",
        &[]
    ),
    place!(
        "ro-hr-vlahita",
        "locality",
        "town",
        "RO",
        "RO-HR",
        6_000,
        (25.531, 46.351),
        "ro-hr-vlahita-oras",
        "Vlăhița",
        &[]
    ),
    place!(
        "ro-bh",
        "region",
        "",
        "RO",
        "RO-BH",
        550_000,
        (22.0, 47.0),
        "ro",
        "Bihor",
        &[("ro", "Bihor")]
    ),
    place!(
        "ro-bh-sanmartin",
        "county",
        "",
        "RO",
        "RO-BH",
        11_000,
        (21.97, 47.0),
        "ro-bh",
        "Sânmartin",
        &[]
    ),
    place!(
        "ro-bh-sanmartin-village",
        "locality",
        "village",
        "RO",
        "RO-BH",
        3_000,
        (21.975, 47.005),
        "ro-bh-sanmartin",
        "Sânmartin",
        &[]
    ),
];

pub const POINT_ONLY: &[&str] = &[
    "ro-b-sector-1",
    "ro-b-sector-5",
    "ro-b-sector-6",
    "ro-bucuresti",
    "ro-cluj-napoca",
    "ro-gj-hurezani-village",
    "ro-gj-totea-de-hurezani",
    "ro-gj-plopu-hurezani",
    "ro-gj-plopu-licurici",
    "ro-hr-sanmartin-village",
    "ro-hr-vlahita",
    "ro-bh-sanmartin-village",
];

pub const AREAS: &[(&str, &str, bool, bool, f64, f64, f64)] = &[
    ("ro-b", "region", true, true, 26.06, 44.43, 0.1),
    ("ro-b-sector-1", "locality", true, true, 26.1, 44.46, 0.02),
    ("ro-b-sector-5", "locality", true, true, 26.08, 44.4, 0.02),
    ("ro-b-sector-6", "locality", true, true, 26.03, 44.44, 0.02),
    ("ro-cj", "region", true, true, 23.6, 46.8, 0.3),
    (
        "ro-cj-cluj-napoca-mun",
        "county",
        true,
        true,
        23.59,
        46.77,
        0.05,
    ),
    ("ro-gj", "region", true, true, 23.4, 45.0, 0.3),
    ("ro-gj-hurezani", "county", true, true, 23.65, 44.8, 0.04),
    ("ro-gj-licurici", "county", true, true, 23.55, 44.9, 0.04),
    ("ro-hr", "region", true, true, 25.7, 46.4, 0.3),
    ("ro-hr-sanmartin", "county", true, true, 25.94, 46.27, 0.04),
    (
        "ro-hr-vlahita-oras",
        "county",
        true,
        true,
        25.53,
        46.35,
        0.04,
    ),
    ("ro-bh", "region", true, true, 22.0, 47.0, 0.3),
    ("ro-bh-sanmartin", "county", true, true, 21.97, 47.0, 0.04),
];

/// Strada Gării is a street of Sector 1 and of Sector 5, each with a house 10.
pub const STREETS: &[Street] = &[
    Street {
        class: "primary",
        length: 0.0,
        name: "Bulevardul Regina Elisabeta",
        postcode: "",
        city: "București",
        cc: "RO",
        lon: 26.085,
        lat: 44.405,
        numbers: &["45", "47", "49"],
    },
    Street {
        class: "primary",
        length: 0.0,
        name: "Bulevardul Iuliu Maniu",
        postcode: "061072",
        city: "București",
        cc: "RO",
        lon: 26.03,
        lat: 44.445,
        numbers: &["5", "7", "9"],
    },
    Street {
        class: "primary",
        length: 0.0,
        name: "Calea Victoriei",
        postcode: "",
        city: "București",
        cc: "RO",
        lon: 26.095,
        lat: 44.455,
        numbers: &["12", "14"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Strada Gării",
        postcode: "",
        city: "București",
        cc: "RO",
        lon: 26.105,
        lat: 44.465,
        numbers: &["8", "10"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Strada Gării",
        postcode: "",
        city: "București",
        cc: "RO",
        lon: 26.075,
        lat: 44.395,
        numbers: &["10", "12"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Strada Memorandumului",
        postcode: "400114",
        city: "Cluj-Napoca",
        cc: "RO",
        lon: 23.585,
        lat: 46.769,
        numbers: &["26", "28", "30"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Aleea Teiului",
        postcode: "",
        city: "Cluj-Napoca",
        cc: "RO",
        lon: 23.6,
        lat: 46.775,
        numbers: &["1", "3"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Strada Principală",
        postcode: "",
        city: "Sânmartin",
        cc: "RO",
        lon: 21.976,
        lat: 47.006,
        numbers: &["10", "12"],
    },
];

fn failing(query: &'static str, want: Want, why: &'static str) -> Case {
    Case {
        query,
        want,
        known_failure: why,
    }
}

/// House `number` of the `nth` street called `name`.
fn nth_house(name: &str, nth: usize, number: &str) -> Want {
    let s = STREETS.iter().filter(|s| s.name == name).nth(nth).unwrap();
    Want::At(house(s, number), 25.0, true)
}

pub fn cases() -> Vec<Case> {
    const NR: &str =
        "parse: libpostal keeps \"nr.\" in the house number, and the resolver drops the house";
    const BD: &str = "index: \"Bd.\" folds to blvd, the map's \"Bulevardul\" does not";
    const JUD: &str = "parse: libpostal reads \"jud.\"/\"județul\" into the town";
    const UNITS: &str = "parse: libpostal reads \"bl. 1\" into the house number";
    const LABELS: &str = "parse: libpostal reads the com./sat/oraș/mun. labels into names";
    const MISSING: &str = "resolver: a number the street lacks falls back to the city's point in another sector, not the street";
    const COUNTY: &str =
        "resolver: with no country stated, Bihor's Strada Principală outranks the stated Harghita";
    let hurezani = town("ro-gj-hurezani", true);
    let unnumbered = |name: &str| Want::At(house(street(name), "47"), 300.0, false);
    vec![
        // the plain forms
        case(
            "Bulevardul Regina Elisabeta 47, București",
            at_house("Bulevardul Regina Elisabeta", "47"),
        ),
        case(
            "Strada Memorandumului 28, Cluj-Napoca",
            at_house("Strada Memorandumului", "28"),
        ),
        case(
            "Bulevardul Iuliu Maniu 7, sector 6, București",
            at_house("Bulevardul Iuliu Maniu", "7"),
        ),
        case(
            "Bulevardul Iuliu Maniu 7, Sector 6, Bucuresti",
            at_house("Bulevardul Iuliu Maniu", "7"),
        ),
        case("Comuna Hurezani, Gorj", hurezani),
        case(
            "Totea de Hurezani, Hurezani, Gorj",
            town("ro-gj-totea-de-hurezani", true),
        ),
        // "nr." before the number
        failing(
            "Bulevardul Regina Elisabeta nr. 47, București",
            at_house("Bulevardul Regina Elisabeta", "47"),
            NR,
        ),
        case(
            "Calea Victoriei nr. 12, sector 1, București",
            at_house("Calea Victoriei", "12"),
        ),
        // abbreviated street types
        failing(
            "Bd. Regina Elisabeta 47, București",
            at_house("Bulevardul Regina Elisabeta", "47"),
            BD,
        ),
        failing(
            "B-dul Regina Elisabeta 47, București",
            at_house("Bulevardul Regina Elisabeta", "47"),
            BD,
        ),
        failing(
            "Al. Teiului nr. 3, Cluj-Napoca, jud. Cluj",
            at_house("Aleea Teiului", "3"),
            JUD,
        ),
        // the county labelled, with and without diacritics
        failing(
            "Strada Memorandumului 28, Cluj-Napoca, jud. Cluj",
            at_house("Strada Memorandumului", "28"),
            JUD,
        ),
        failing(
            "Strada Memorandumului 28, Cluj-Napoca, județul Cluj",
            at_house("Strada Memorandumului", "28"),
            JUD,
        ),
        case(
            "Strada Memorandumului 28, Cluj-Napoca, judeţul Cluj",
            at_house("Strada Memorandumului", "28"),
        ),
        failing(
            "Comuna Hurezani, judetul Gorj",
            town("ro-gj-hurezani", true),
            JUD,
        ),
        // bloc, scară, etaj, apartament
        failing(
            "Bulevardul Iuliu Maniu 7, bl. 1, sc. A, ap. 12, București",
            at_house("Bulevardul Iuliu Maniu", "7"),
            UNITS,
        ),
        failing(
            "Bd. Iuliu Maniu nr. 7, bl. 1, sc. A, et. 3, ap. 12, sector 6, Bucuresti",
            at_house("Bulevardul Iuliu Maniu", "7"),
            UNITS,
        ),
        // the place labels
        failing(
            "sat Totea de Hurezani, com. Hurezani, jud. Gorj",
            town("ro-gj-totea-de-hurezani", true),
            LABELS,
        ),
        failing(
            "sat Plopu, com. Licurici, jud. Gorj",
            town("ro-gj-plopu-licurici", true),
            LABELS,
        ),
        failing(
            "Sat Plopu, Comuna Hurezani, Județul Gorj",
            town("ro-gj-plopu-hurezani", true),
            LABELS,
        ),
        failing(
            "mun. Cluj-Napoca, jud. Cluj",
            town("ro-cluj-napoca", true),
            LABELS,
        ),
        failing(
            "Orașul Vlăhița, județul Harghita",
            town("ro-hr-vlahita", true),
            LABELS,
        ),
        // the stated sector picks among a street's namesakes
        failing(
            "Strada Gării nr. 10, sectorul 5, București",
            nth_house("Strada Gării", 1, "10"),
            NR,
        ),
        case(
            "Strada Gării 10, sector 1, București",
            nth_house("Strada Gării", 0, "10"),
        ),
        // a number the street lacks is never a good house
        failing(
            "Bulevardul Regina Elisabeta 99, București",
            unnumbered("Bulevardul Regina Elisabeta"),
            MISSING,
        ),
        failing(
            "Bd. Regina Elisabeta nr. 99, bl. 1, ap. 12, București",
            unnumbered("Bulevardul Regina Elisabeta"),
            BD,
        ),
        // the stated county holds, even where only another county's commune has the street
        failing(
            "Strada Principală 120, Sânmartin, Harghita",
            Want::At(
                (place("ro-hr-sanmartin").lon, place("ro-hr-sanmartin").lat),
                1000.0,
                false,
            ),
            COUNTY,
        ),
        case(
            "Strada Principală 120, Sânmartin, Harghita, Romania",
            Want::At(
                (place("ro-hr-sanmartin").lon, place("ro-hr-sanmartin").lat),
                1000.0,
                false,
            ),
        ),
    ]
}
