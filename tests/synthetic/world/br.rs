use super::*;
use crate::{Case, Want, case, index, metres, reported, street};

pub const PLACES: &[Place] = &[
    place!(
        "br",
        "country",
        "",
        "BR",
        "",
        200_000_000,
        (-50.0, -10.0),
        "",
        "Brazil",
        &[("en", "Brazil"), ("pt", "Brasil")]
    ),
    place!(
        "br-pa",
        "region",
        "",
        "BR",
        "BR-PA",
        8_000_000,
        (-52.0, -4.0),
        "br",
        "Grão-Norte",
        &[("pt", "Grão-Norte")]
    ),
    place!(
        "br-pedralva",
        "locality",
        "town",
        "BR",
        "BR-PA",
        50_000,
        (-49.3, -5.1),
        "br-pa",
        "Pedralva",
        &[("pt", "Pedralva")]
    ),
    // a bairro of another town, as Goiânia's is: "Setor Central" after a street in Pedralva
    // names no place of Pedralva
    place!(
        "br-setor-central",
        "neighborhood",
        "",
        "BR",
        "BR-PA",
        0,
        (-51.001, -3.001),
        "br-santa-cruz-1",
        "Setor Central",
        &[("pt", "Setor Central")]
    ),
    // Brazil's many towns and districts named Santa Cruz, all bigger than Aruba's
    place!(
        "br-santa-cruz-1",
        "locality",
        "town",
        "BR",
        "BR-PA",
        38_000,
        (-51.0, -3.0),
        "br-pa",
        "Santa Cruz",
        &[("pt", "Santa Cruz")]
    ),
    place!(
        "br-santa-cruz-2",
        "locality",
        "town",
        "BR",
        "BR-PA",
        29_000,
        (-51.1, -3.0),
        "br-pa",
        "Santa Cruz",
        &[("pt", "Santa Cruz")]
    ),
    place!(
        "br-santa-cruz-3",
        "locality",
        "town",
        "BR",
        "BR-PA",
        21_000,
        (-51.2, -3.0),
        "br-pa",
        "Santa Cruz",
        &[("pt", "Santa Cruz")]
    ),
    place!(
        "br-santa-cruz-do-sul",
        "locality",
        "town",
        "BR",
        "BR-PA",
        130_000,
        (-51.3, -3.0),
        "br-pa",
        "Santa Cruz do Sul",
        &[("pt", "Santa Cruz do Sul")]
    ),
    place!(
        "br-santa-cruz-do-capibaribe",
        "locality",
        "town",
        "BR",
        "BR-PA",
        110_000,
        (-51.4, -3.0),
        "br-pa",
        "Santa Cruz do Capibaribe",
        &[("pt", "Santa Cruz do Capibaribe")]
    ),
    place!(
        "br-santa-cruz-4",
        "locality",
        "town",
        "BR",
        "BR-PA",
        47_000,
        (-51.5, -3.0),
        "br-pa",
        "Santa Cruz",
        &[("pt", "Santa Cruz")]
    ),
    place!(
        "br-santa-cruz-5",
        "locality",
        "town",
        "BR",
        "BR-PA",
        30_000,
        (-51.6, -3.0),
        "br-pa",
        "Santa Cruz",
        &[("pt", "Santa Cruz")]
    ),
    place!(
        "br-santa-cruz-6",
        "locality",
        "town",
        "BR",
        "BR-PA",
        27_000,
        (-51.7, -3.0),
        "br-pa",
        "Santa Cruz",
        &[("pt", "Santa Cruz")]
    ),
];

pub const STREETS: &[Street] = &[
    Street {
        class: "residential",
        length: 0.0,
        name: "Rua Alagoas",
        postcode: "68580-000",
        city: "Pedralva",
        cc: "BR",
        lon: -49.301,
        lat: -5.1,
        numbers: &["127", "1715"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Avenida 2204",
        postcode: "68580-000",
        city: "Pedralva",
        cc: "BR",
        lon: -49.302,
        lat: -5.102,
        numbers: &["1370"],
    },
    Street {
        class: "residential",
        length: 0.0006,
        name: "Rua das Pedras",
        postcode: "68580-010",
        city: "Pedralva",
        cc: "BR",
        lon: -49.306,
        lat: -5.103,
        numbers: &["SN (FRENTE DA PRAÇA)", "s/n", "9A", "61 (ou 63)"],
    },
    Street {
        class: "residential",
        length: 0.0007,
        name: "Rua das Acácias",
        postcode: "68580-011",
        city: "Pedralva",
        cc: "BR",
        lon: -49.307,
        lat: -5.104,
        numbers: &["55", "56", "57", "58", "59"],
    },
    Street {
        class: "residential",
        length: 0.0005,
        name: "Rua Durval Vieira",
        postcode: "68580-013",
        city: "Pedralva",
        cc: "BR",
        lon: -49.33,
        lat: -5.106,
        numbers: &["10", "12"],
    },
    // the register's "10" with modifier "2" further along, exported as a plain "10"
    Street {
        class: "residential",
        length: 0.0005,
        name: "Rua Durval Vieira",
        postcode: "68580-013",
        city: "Pedralva",
        cc: "BR",
        lon: QUALIFIED_TEN.0,
        lat: QUALIFIED_TEN.1,
        numbers: &["10"],
    },
    // "Teixeira" spelt as the register spells this square, on another street of the town
    Street {
        class: "residential",
        length: 0.0005,
        name: "Praça Doutor Deocleciano Texeira",
        postcode: "68580-020",
        city: "Pedralva",
        cc: "BR",
        lon: -49.31,
        lat: -5.108,
        numbers: &["1", "7"],
    },
    Street {
        class: "residential",
        length: 0.0005,
        name: "Rua Anísio Teixeira",
        postcode: "68580-021",
        city: "Pedralva",
        cc: "BR",
        lon: -49.311,
        lat: -5.109,
        numbers: &["3"],
    },
    Street {
        class: "track",
        length: 0.0,
        name: "Ramal Boa Vista",
        postcode: "68580-000",
        city: "Pedralva",
        cc: "BR",
        lon: -49.32,
        lat: -5.12,
        numbers: &["21906"],
    },
];

pub fn cases() -> Vec<Case> {
    let road = street("Rua Alagoas");
    let mut cases: Vec<Case> = [
        "Rua Alagoas, 1715, Pedralva - PA, Brazil",
        "Rua Alagoas, 1.715, Pedralva - PA, Brazil",
        "Rua Alagoas 1.715, Pedralva, Brasil",
        "1.715 Rua Alagoas, Pedralva, Brazil",
        "Rua Alagoas, 1.715, Mutirão, Pedralva - PA, 68580-000, Brazil",
        "Rua Alagoas, 1.715, Pedralva - PA",
    ]
    .into_iter()
    .map(|query| case(query, Want::At(house(road, "1715"), 5.0, true)))
    .collect();
    cases.push(case(
        "Rua Alagoas, 1.999, Pedralva - PA, Brazil",
        Want::At((road.lon, road.lat), 25.0, false),
    ));
    // elsewhere a dotted number stays unread: the street answers, not its house 1194
    let road = street("Roštýnská");
    let middle = ((road.lon + road_end(road)) / 2.0, road.lat);
    for query in [
        "Roštýnská 1.194, 589 01 Třešť, Czechia",
        "Roštýnská 1.194, 589 01 Třešť",
    ] {
        cases.push(case(query, Want::At(middle, 5.0, false)));
    }
    cases
}

const QUALIFIED_TEN: (f64, f64) = (-49.3318, -5.106);

pub const FEATURES: &[Feature] = &[Feature {
    lon: -49.3063,
    lat: -5.104,
    shape: Shape::Node,
    tags: &[
        ("addr:street", "Rua das Acácias"),
        ("addr:housenumber", "59A"),
        ("addr:postcode", "68580-011"),
    ],
}];

pub fn sources<'a>(s: &'a Street, number: &str) -> impl Iterator<Item = [&'a str; 7]> {
    matches!(s.name, "Rua das Acácias" | "Rua Durval Vieira")
        .then_some([
            "open_addresses",
            "br/pa/statewide",
            "",
            "/number",
            "",
            "",
            "",
        ])
        .into_iter()
        .chain((s.name == "Rua das Acácias" && number == "58").then_some([
            "openstreetmap",
            "openstreetmap",
            "",
            "/number",
            "",
            "",
            "",
        ]))
}

pub fn write_repairs(out: &std::path::Path) {
    let road = street("Rua das Acácias");
    let mut tsv = String::from("uf\tstreet\tcep\tbase\tlon\tlat\tsuffix\n");
    for (number, state, postcode) in [
        ("55", "pa", "68580011"),
        ("56", "es", "68580011"),
        ("57", "pa", "68580012"),
        ("58", "pa", "68580011"),
        ("59", "pa", "68580011"),
    ] {
        let (lon, lat) = house(road, number);
        use std::fmt::Write as _;
        writeln!(
            tsv,
            "{state}\t{}\t{postcode}\t{number}\t{lon}\t{lat}\tA",
            road.name
        )
        .unwrap();
    }
    let (lon, lat) = QUALIFIED_TEN;
    tsv.push_str(&format!(
        "pa\tRua Durval Vieira\t68580013\t10\t{lon}\t{lat}\t\n"
    ));
    std::fs::write(out, tsv).unwrap();
}

#[test]
fn brazilian_repairs_replace_only_the_matching_statewide_number() {
    let road = street("Rua das Acácias");
    for (base, expected) in [("55", "55a"), ("56", "56"), ("57", "57"), ("58", "58")] {
        let (lon, lat) = house(road, base);
        let found = index().reverse_search(lat, lon, 8.0, 4);
        let numbers: Vec<_> = found
            .iter()
            .filter(|(kind, _, _)| *kind == "address")
            .map(|(_, result, _)| result["address"]["house_number"].as_str().unwrap())
            .collect();
        assert_eq!(numbers, [expected]);
    }
    for number in ["55A", "55 A"] {
        let query = format!("Rua das Acácias, {number}, Pedralva - PA, Brazil");
        let found = index().suggest(&query, 5, None, None, false);
        assert_eq!(found[0].kind, "address", "{query}");
        assert!(metres((found[0].x, found[0].y), house(road, "55")) < 5.0);
    }
}

#[test]
fn a_number_the_register_qualifies_gives_way_to_the_plain_one() {
    let plain = house(street("Rua Durval Vieira"), "10");
    for typed in [
        "Rua Durval Vieira, 10, Pedralva - PA, Brazil",
        "Rua Durval Vieira 10, Pedralva, Brazil",
    ] {
        let found = index().suggest(typed, 5, None, None, false);
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(metres((found[0].x, found[0].y), plain) < 5.0, "{typed}");
    }
}

#[test]
fn a_repaired_suffix_does_not_move_an_explicit_house() {
    let at = &FEATURES[0];
    let found = index().reverse_search(at.lat, at.lon, 5.0, 1);
    let (kind, result, _) = &found[0];
    assert_eq!(
        (*kind, result["address"]["house_number"].as_str()),
        ("address", Some("59a"))
    );
}

#[test]
fn a_bairro_the_places_lack_and_a_general_cep_still_suggest_the_house() {
    for (typed, road, number) in [
        (
            "Rua Alagoas 127, Setor Central, Pedralva, Brazil",
            "Rua Alagoas",
            "127",
        ),
        (
            "RUA ALAGOAS, 127, SETOR CENTRAL, Pedralva - PA, Brazil",
            "Rua Alagoas",
            "127",
        ),
        (
            "Rua das Acácias 57, Pedralva, 68580-000, Brazil",
            "Rua das Acácias",
            "57",
        ),
    ] {
        let found = index().suggest(typed, 5, None, None, false);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), number)) < 5.0,
            "{typed}"
        );
    }
    let found = index().suggest(
        "Rua Alagoas 127, Setor Central, Brazil",
        5,
        None,
        None,
        false,
    );
    assert!(found.iter().all(|s| s.kind != "address"));
}

pub async fn check_repaired_houses(resolver: &opengeocoding::resolver::Resolver) {
    // libpostal runs the road on past the comma into the bairro when the number comes first
    let query = "127 Rua Alagoas, Bairro Novo, Pedralva, Brazil";
    let got = resolver.resolve(query).await.unwrap();
    assert!(got.good_match, "{query}: {got:?}");
    let at = got.geo_coordinates.as_option().unwrap();
    assert!(
        metres(
            (at.lon as f64, at.lat as f64),
            house(street("Rua Alagoas"), "127")
        ) < 5.0
    );
    let query = "Rua Durval Vieira 10, Pedralva, Brazil";
    let got = resolver.resolve(query).await.unwrap();
    assert!(got.good_match, "{query}: {got:?}");
    let at = got.geo_coordinates.as_option().unwrap();
    assert!(
        metres(
            (at.lon as f64, at.lat as f64),
            house(street("Rua Durval Vieira"), "10")
        ) < 5.0,
        "{query}: {got:?}"
    );
    let square = street("Praça Doutor Deocleciano Texeira");
    for (number, house_found) in [("7", true), ("52", false)] {
        let query = format!("Praça Dr. Deocleciano Teixeira, {number}, Pedralva - PA, Brazil");
        let got = resolver.resolve(&query).await.unwrap();
        assert_eq!(got.good_match, house_found, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.road, square.name, "{query}");
        let at = got.geo_coordinates.as_option().unwrap();
        let want = if house_found {
            house(square, number)
        } else {
            (square.lon, square.lat)
        };
        assert!(
            metres((at.lon as f64, at.lat as f64), want) < 100.0,
            "{query}: {got:?}"
        );
    }
    let road = street("Rua das Acácias");
    for number in ["55A", "55 A"] {
        let query = format!("Rua das Acácias, {number}, Pedralva - PA, Brazil");
        let got = resolver.resolve(&query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, "55a", "{query}");
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(metres((at.lon as f64, at.lat as f64), house(road, "55")) < 5.0);
    }
    let got = resolver
        .resolve("Rua das Acácias, 55, Pedralva - PA, Brazil")
        .await
        .unwrap();
    assert!(!got.good_match, "{got:?}");
}

#[test]
fn unnumbered_brazilian_addresses_keep_the_street_and_cep_without_a_house() {
    let road = street("Rua das Pedras");
    for (number, expected) in [
        ("SN (FRENTE DA PRAÇA)", ("street", None)),
        ("s/n", ("street", None)),
        ("9A", ("address", Some("9a"))),
    ] {
        let (lon, lat) = house(road, number);
        let found = index().reverse_search(lat, lon, 5.0, 1);
        let (kind, result, _) = &found[0];
        let address = &result["address"];
        assert_eq!(
            (*kind, address["house_number"].as_str()),
            expected,
            "{number}"
        );
        assert_eq!(address["road"], road.name);
        assert_eq!(
            address["postcode"].as_str().unwrap().replace('-', ""),
            "68580010"
        );
    }
}

#[test]
fn brazilian_houses_are_suggested_past_the_bairro_and_the_state_and_after_a_numbered_road() {
    for (typed, road, number) in [
        (
            "RUA ALAGOAS, 127, MUTIRAO, Pedralva - PA, 68580-000, Brazil",
            "Rua Alagoas",
            "127",
        ),
        (
            "Rua Alagoas 127, Pedralva - PA, 68580-000, Brazil",
            "Rua Alagoas",
            "127",
        ),
        (
            "AVENIDA 2204, 1370, Pedralva - PA, Brazil",
            "Avenida 2204",
            "1370",
        ),
    ] {
        let found = index().suggest(typed, 5, None, None, false);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), number)) < 5.0,
            "{typed}"
        );
    }
}

#[test]
fn a_thousands_dot_is_read_and_a_missing_number_leaves_the_street() {
    let found = index().suggest("Rua Alagoas, 1.715", 5, Some("br"), None, false);
    assert_eq!(found[0].kind, "address");
    assert!(
        metres(
            (found[0].x, found[0].y),
            house(street("Rua Alagoas"), "1715")
        ) < 5.0
    );
    let found = index().suggest("Rua Alagoas, 999", 5, Some("br"), None, false);
    assert_eq!(found[0].kind, "street");
    assert!(found[0].display_name.starts_with("Rua Alagoas"));
}

#[test]
fn both_numbers_of_a_merged_register_point_are_houses() {
    let at = house(street("Rua das Pedras"), "61 (ou 63)");
    for number in ["61", "63"] {
        let typed = format!("Rua das Pedras, {number}, Pedralva - PA");
        let found = index().suggest(&typed, 5, Some("br"), None, false);
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(metres((found[0].x, found[0].y), at) < 5.0, "{typed}");
    }
}

#[test]
fn a_rural_number_of_five_digits_is_a_house() {
    let typed = "RAMAL BOA VISTA, 21906, Pedralva - PA, Brazil";
    let found = index().suggest(typed, 5, None, None, false);
    assert_eq!(found[0].kind, "address", "{typed}");
    assert!(
        metres(
            (found[0].x, found[0].y),
            house(street("Ramal Boa Vista"), "21906")
        ) < 5.0
    );
}

#[test]
fn a_wrong_street_type_still_finds_the_house() {
    let found = index().suggest("Av. Alagoas, 127", 5, Some("br"), None, false);
    assert_eq!(found[0].kind, "address");
    assert!(
        metres(
            (found[0].x, found[0].y),
            house(street("Rua Alagoas"), "127")
        ) < 5.0
    );
}

#[test]
fn bairros_the_places_lack_are_dropped_however_many_without_a_cut_retry_loop() {
    let typed = "Rua Alagoas 127, A, B, C, D, E, F, G, H, I, J, Pedralva, Brazil";
    let (found, events) = reported(typed, move || index().suggest(typed, 5, None, None, false));
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(found.first().map(|s| s.kind), Some("address"));
    assert!(
        metres(
            (found[0].x, found[0].y),
            house(street("Rua Alagoas"), "127")
        ) < 5.0
    );
    for typed in [
        "Rua Alagoas 999, A, B, C, D, E, F, G, H, I, J, 68580-000",
        "Rua Alagoas 999, Setor Central, Pedralva, Pedralva, Pedralva, Pedralva, Pedralva, Pedralva, Pedralva, Pedralva, Pedralva, Pedralva",
    ] {
        let (_, events) = reported(typed, move || {
            let mut found = index().suggest(typed, 5, None, None, false);
            found.extend(index().suggest_houses(typed, Some("br"), 5));
            found
        });
        assert!(events.is_empty(), "{typed}: {events:?}");
    }
}
