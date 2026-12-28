use super::*;
use crate::*;

pub const PLACES: &[Place] = &[
    // ISO 3166-2:IE puts County Dublin in the province of Leinster, IE-L.
    place!(
        "ie",
        "country",
        "",
        "IE",
        "",
        5_000_000,
        (-8.0, 53.0),
        "",
        "Ireland",
        &[("en", "Ireland")],
    ),
    place!(
        "ie-d",
        "region",
        "",
        "IE",
        "IE-D",
        1_400_000,
        (-6.3, 53.4),
        "ie",
        "County Dublin",
        &[("en", "County Dublin")],
    ),
    place!(
        "ie-dublin",
        "locality",
        "city",
        "IE",
        "IE-D",
        590_000,
        (-6.2603, 53.3498),
        "ie-d",
        "Dublin",
        &[("en", "Dublin"), ("ga", "Baile Átha Cliath")],
    ),
    place!(
        "ie-swords",
        "locality",
        "town",
        "IE",
        "IE-D",
        40_000,
        (-8.62, 52.66),
        "ie-d",
        "Swords",
        &[("en", "Swords")],
    ),
    // near Dublin, filed under a district of its own rather than the city
    place!(
        "ie-quarrymount",
        "macrohood",
        "",
        "IE",
        "IE-D",
        0,
        (-6.32, 53.32),
        "ie-d",
        "Quarrymount",
        &[("en", "Quarrymount")],
    ),
    place!(
        "ie-g",
        "region",
        "",
        "IE",
        "IE-G",
        280_000,
        (-8.9, 53.6),
        "ie",
        "County Galway",
        &[("en", "County Galway"), ("ga", "Contae na Gaillimhe")],
    ),
    place!(
        "ie-ce",
        "region",
        "",
        "IE",
        "IE-CE",
        90_000,
        (-7.5, 53.6),
        "ie",
        "County Clare",
        &[("en", "County Clare")],
    ),
    // the larger of two namesakes, so the one a search without the county finds
    place!(
        "ie-millbrack-ce",
        "locality",
        "village",
        "IE",
        "IE-CE",
        4_000,
        (-7.5, 53.6),
        "ie-ce",
        "Millbrack",
        &[("en", "Millbrack")],
    ),
    place!(
        "ie-millbrack-g",
        "locality",
        "village",
        "IE",
        "IE-G",
        300,
        (-8.9, 53.6),
        "ie-g",
        "Millbrack",
        &[("en", "Millbrack")],
    ),
];

pub const STREETS: &[Street] = &[
    Street {
        class: "residential",
        length: 0.0,
        name: "Mallow Street",
        postcode: "D02 X285",
        city: "Dublin",
        cc: "IE",
        lon: -6.259,
        lat: 53.3498,
        numbers: &["18"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Mallow Street",
        postcode: "K67 Y2E3",
        city: "Swords",
        cc: "IE",
        lon: -8.619,
        lat: 52.66,
        numbers: &["18"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Tanner Street",
        postcode: "",
        city: "Dublin",
        cc: "IE",
        lon: -6.285,
        lat: 53.33,
        numbers: &["28"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "North Orbital Road",
        postcode: "",
        city: "Dublin",
        cc: "IE",
        lon: -6.286,
        lat: 53.331,
        numbers: &["300"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Inishglass",
        postcode: "",
        city: "Dublin",
        cc: "IE",
        lon: -6.315,
        lat: 53.325,
        numbers: &["67"],
    },
    // two apart from each other: the number is on the one out of Quarrymount's reach
    Street {
        class: "residential",
        length: 0.0,
        name: "Plover Walk",
        postcode: "",
        city: "Quarrymount",
        cc: "IE",
        lon: -6.34,
        lat: 53.31,
        numbers: &["9"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Plover Walk",
        postcode: "",
        city: "Dublin",
        cc: "IE",
        lon: -6.262,
        lat: 53.349,
        numbers: &["41"],
    },
    // one long road, its two parts 5 km apart
    Street {
        class: "residential",
        length: 0.0,
        name: "Gort Road",
        postcode: "",
        city: "Swords",
        cc: "IE",
        lon: -8.62,
        lat: 52.668,
        numbers: &["1"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Gort Road",
        postcode: "",
        city: "Swords",
        cc: "IE",
        lon: -8.62,
        lat: 52.713,
        numbers: &["90"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Bishop's Mill Avenue",
        postcode: "Dublin 8",
        city: "Swords",
        cc: "IE",
        lon: -8.6,
        lat: 52.66,
        numbers: &["2"],
    },
    Street {
        class: "residential",
        length: 0.0,
        name: "Cooper Row",
        postcode: "",
        city: "Swords",
        cc: "IE",
        lon: -8.64,
        lat: 52.66,
        numbers: &["2", "4", "6", "8", "20"],
    },
    // one in each Millbrack
    Street {
        class: "residential",
        length: 0.0,
        name: "Heron Lane",
        postcode: "",
        city: "Millbrack",
        cc: "IE",
        lon: -7.501,
        lat: 53.6,
        numbers: &["5"],
    },
];

#[test]
fn an_irish_county_names_its_province_which_is_listed_and_found_by_its_code() {
    let dublin = place("ie-dublin");
    let address = &index().reverse(dublin.lat, dublin.lon)["address"];
    assert_eq!(address["ISO3166-2-lvl4"], "IE-D");
    assert_eq!(address["ISO3166-2-lvl5"], "IE-L");
    let mut listed: Vec<_> = index()
        .region_places()
        .map(|(code, _)| code)
        .filter(|code| code.starts_with("IE-"))
        .collect();
    listed.sort();
    // no county of Ulster is in this world
    assert_eq!(listed, ["IE-C", "IE-CE", "IE-D", "IE-G", "IE-L", "IE-M"]);
    let found = index().search("ie, IE-L");
    let province = &index().render(&found[0], true)["address"];
    assert_eq!(province["state"], "Leinster");
    assert_eq!(province["ISO3166-2-lvl5"], "IE-L");
    assert!(province.get("ISO3166-2-lvl4").is_none());
    let (_, place) = index().region_places().find(|(c, _)| *c == "IE-L").unwrap();
    assert_eq!(index().details(place.into())["admin_level"], 5);
}

/// A postal district is not a postcode; "D6W" is the one routing key with a letter in the middle.
pub async fn check_search(resolver: &opengeocoding::resolver::Resolver) {
    let found = resolver
        .resolve("2 Bishop's Mill Avenue, Swords, Ireland")
        .await
        .unwrap();
    let details = found.address_details.as_option().unwrap();
    assert_eq!(details.house_number, "2");
    assert_eq!(details.postcode, "");
    assert!(opengeocoding::matching::postcode_fits("ie", "D6W XY12"));
}

/// Eircodes fused with their town ("Dublin D02 Y123") garble libpostal's parse. One the data lacks
/// is dropped unless the house's own contradicts its routing key; one the data holds stays.
pub fn cases() -> Vec<Case> {
    let dublin = house(&STREETS[0], "18");
    vec![
        case(
            "18 Mallow Street, Dublin D02 Y123, Ireland",
            Want::At(dublin, 25.0, false),
        ),
        // the house is not taken, the stated town still is
        case(
            "18 Mallow Street, Dublin D04 Y123, Ireland",
            town("ie-dublin", false),
        ),
        // Dublin's Eircode, not the Mallow Street of Swords
        case(
            "18 Mallow Street, Swords D02 X285, Ireland",
            Want::At(dublin, 25.0, false),
        ),
        // an Eircode of its own part, whose routing key libpostal runs into the road
        case(
            "18 Mallow Street, Swords, K67 Y2E3, Ireland",
            Want::At(house(&STREETS[1], "18"), 25.0, true),
        ),
        case(
            "18 Mallow Street, Swords K67 Y2E3, Ireland",
            Want::At(house(&STREETS[1], "18"), 25.0, true),
        ),
        // An Eircode the data lacks costs neither the street nor the house, spaced or not.
        case(
            "28 Tanner St, Quarrymount, Dublin 12, D12 WF4E, Ireland",
            at_house("Tanner Street", "28"),
        ),
        case(
            "28 Tanner St, Quarrymount, Dublin 12, D12WF4E, Ireland",
            at_house("Tanner Street", "28"),
        ),
        // ... but one of another area than the house's own rules the house out
        case(
            "18 Mallow Street, Dublin, D04 Y123, Ireland",
            town("ie-dublin", false),
        ),
        // libpostal joins a second road or a locality to the street's name
        case(
            "28 TANNER ST, NORTH ORBITAL ROAD, DUBLIN 8, Ireland",
            at_house("Tanner Street", "28"),
        ),
        case(
            "67 INISHGLASS, QUARRYMOUNT VILLAGE, DUBLIN 12, Ireland",
            at_house("Inishglass", "67"),
        ),
        // the number is on the city's other Plover Walk, so the one in Quarrymount isn't meant
        case(
            "41 PLOVER WALK, QUARRYMOUNT VILLAGE, DUBLIN 12, Ireland",
            town("ie-quarrymount", false),
        ),
        // the parts of one long road are one street, not namesakes
        case(
            "3 ARDNEW VIEW, GORT ROAD, SWORDS, Ireland",
            Want::At((-8.62, 52.668), 100.0, false),
        ),
        // a possessive written without its apostrophe
        case(
            "Bishops Mill Avenue, Bishops Mill, Swords, Ireland",
            Want::At((-8.6, 52.66), 100.0, false),
        ),
        // libpostal reads "TOP APT" as more than the flat it is
        case(
            "18 MALLOW ST, TOP APT, SWORDS, Ireland",
            Want::At(house(&STREETS[1], "18"), 25.0, true),
        ),
        // two neighbouring numbers: the first one's house, which is not the whole of them
        case(
            "20/21 Cooper Row, Swords, Ireland",
            Want::At(house(street("Cooper Row"), "20"), 5.0, false),
        ),
        // with no country written, the answer's own or the Eircode's
        case(
            "28 Tanner St, North Orbital Road, Dublin 8",
            at_house("Tanner Street", "28"),
        ),
        case(
            "28 Tanner St, Quarrymount, Dublin 12, D12 WF4E",
            at_house("Tanner Street", "28"),
        ),
        case("Millbrack, Co. Galway", town("ie-millbrack-g", true)),
        // an estate the data lacks can't be checked: the house, not as a good match
        case(
            "67 INISHGLASS, ORCHARD DEMESNE, DUBLIN 12, Ireland",
            Want::At(house(street("Inishglass"), "67"), 25.0, false),
        ),
        // the county stated, abbreviated or not, tells namesakes apart
        case(
            "MILLBRACK, CO GALWAY, Ireland",
            town("ie-millbrack-g", true),
        ),
        case(
            "Millbrack, Co. Galway, Ireland",
            town("ie-millbrack-g", true),
        ),
        case(
            "Millbrack, County Clare, Ireland",
            town("ie-millbrack-ce", true),
        ),
        case(
            "Rock Cottage, Doonbeg, Millbrack, Co. Galway, Ireland",
            town("ie-millbrack-g", false),
        ),
        // no town, only a second road and the county
        case(
            "5 Heron Lane, Lough Avenue, Co. Clare, Ireland",
            Want::At(house(street("Heron Lane"), "5"), 25.0, false),
        ),
        // the only Heron Lane is in another county: no answer rather than that one
        case("Block 3, Heron Lane, Co. Galway, Ireland", Want::Abstain),
        // Heron Lane is in the other county's Millbrack
        case(
            "5 Heron Lane, Millbrack, Co. Galway, Ireland",
            town("ie-millbrack-g", false),
        ),
    ]
}

/// An Eircode the data lacks, fused with its town, still lets the house be suggested; where no
/// line names a street the data holds, the town is, whether its Eircode is known or not.
#[test]
fn a_registered_address_suggests_its_house_or_town_past_an_eircode() {
    let at = |text: &str| index().suggest(text, 5, None, None, false);
    let found = at("18 Mallow Street, Dublin D02 Y123, Ireland");
    assert_eq!(found.first().map(|s| s.kind), Some("address"));
    assert!(metres((found[0].x, found[0].y), house(&STREETS[0], "18")) < 5.0);
    let dublin = place("ie-dublin");
    for typed in [
        "Office Suite 27, The Osprey Business Centre, Dublin D02 Y123, Ireland",
        "Unit 1A, Cleaboy Business Park, Dublin D02 X285, Ireland",
    ] {
        let found = at(typed);
        assert_eq!(found.first().map(|s| s.kind), Some("city"), "{typed}");
        assert!(
            metres((found[0].x, found[0].y), (dublin.lon, dublin.lat)) < 5.0,
            "{typed}"
        );
    }
    // a town an earlier part names rules out a namesake far from it: Swords lies 170 km from
    // this world's Dublin, so "Dublin, Swords" names no place
    assert!(at("Unit 4, Dublin, Swords, Ireland").is_empty());
    // and so does an Eircode the data holds, Dublin's here
    assert!(at("Unit 4, Business Park, Swords D02 X285, Ireland").is_empty());
    let swords = at("Unit 4, Swords, Ireland");
    assert_eq!(swords.first().map(|s| s.kind), Some("town"));
}
