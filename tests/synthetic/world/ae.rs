use super::*;
use crate::metres;
use opengeocoding::resolver::Resolver;

pub const PLACES: &[Place] = &[
    place!(
        "ae",
        "country",
        "",
        "AE",
        "",
        100_000,
        (55.0, 25.0),
        "",
        "United Arab Emirates",
        &[("ar", "الإمارات العربية المتحدة")]
    ),
    place!(
        "ae-du",
        "region",
        "",
        "AE",
        "AE-DU",
        50_000,
        (55.25, 25.15),
        "ae",
        "Dubai Emirate",
        &[("ar", "دبي")]
    ),
    place!(
        "ae-bay",
        "locality",
        "city",
        "AE",
        "AE-DU",
        30_000,
        (55.25, 25.15),
        "ae-du",
        "Coral Bay",
        &[("ar", "خليج المرجان")]
    ),
];

pub const AREAS: &[(&str, &str, bool, bool, f64, f64, f64)] =
    &[("ae-du", "region", true, true, 55.25, 25.15, 0.3)];

pub const FEATURES: &[Feature] = &[
    Feature {
        shape: Shape::Way(0.0002),
        lon: 55.26,
        lat: 25.16,
        tags: &[
            ("building", "yes"),
            ("name", "Pearl Tower"),
            ("name:en", "Pearl Tower"),
            ("name:ar", "برج اللؤلؤ"),
        ],
    },
    Feature {
        shape: Shape::Way(0.0002),
        lon: 55.27,
        lat: 25.17,
        tags: &[("building", "office"), ("name", "Sail Plaza")],
    },
    Feature {
        shape: Shape::Way(0.0002),
        lon: 55.28,
        lat: 25.18,
        tags: &[("building", "yes"), ("name:en", "Sail Plaza")],
    },
    Feature {
        shape: Shape::Way(0.0002),
        lon: 55.29,
        lat: 25.19,
        tags: &[
            ("building", "yes"),
            ("name", "Coffee House"),
            ("amenity", "cafe"),
        ],
    },
];

pub async fn check_search(resolver: &Resolver) {
    for (text, name, good) in [
        ("PEARL Tower, Coral Bay, UAE", "Pearl Tower", true),
        (
            "برج اللؤلؤ، خليج المرجان، الإمارات العربية المتحدة",
            "برج اللؤلؤ",
            true,
        ),
        (
            "Unit 709, Level 7, Pearl Tower, Coral Bay, Dubai, United Arab Emirates",
            "Pearl Tower",
            false,
        ),
    ] {
        let got = resolver.resolve(text).await.unwrap();
        assert_eq!(got.good_match, good, "{text}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_name, name, "{text}: {got:?}");
        assert_eq!(details.country_code, "ae");
        assert_eq!(details.city, "Coral Bay");
        assert!(details.house_number.is_empty() && details.road.is_empty());
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(at.bounding_box.as_option().is_none());
        assert!(metres((at.lon as f64, at.lat as f64), (55.26, 25.16)) < 1.);
    }
    for text in [
        "Sail Plaza, Coral Bay, UAE",
        "Coffee House, Coral Bay, UAE",
        "Pearl Tower, UAE",
        "Pearl Tower, Coral Bay",
        "Pearl Tower, Coral Bay, France",
        "Pearl Tower, Coral Bay, Dubai",
        "Pearl Tower, Coral Bay, UAE 1234",
        "Pearl Tower, Abu Dhabi, UAE",
        "Pearl Tower, Another District, Coral Bay, UAE",
        "Pearl Towers, Coral Bay, UAE",
        "21, Pearl Tower, Coral Bay, UAE",
    ] {
        let got = resolver.resolve(text).await.unwrap();
        assert!(
            got.address_details
                .as_option()
                .is_none_or(|d| d.house_name.is_empty()),
            "{text}: {got:?}"
        );
    }
}
