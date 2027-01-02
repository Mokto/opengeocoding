//! The service against the made-up world of `world/`, built by the real `build_index`. Needs no
//! download. Expectations are the facts authored in `world/`, never this service's answers.
//!
//! `cargo test` runs the checks that read no libpostal models (suggestions, reverse lookups).
//! `cargo test --test synthetic -- --ignored` also resolves addresses, which needs the models.
mod world;

use opengeocoding::{
    index::{Index, Parser},
    resolver::Resolver,
};
use std::{
    path::PathBuf,
    process::Command,
    sync::{Arc, OnceLock},
};
use world::{FEATURES, PLACES, STREETS, house, road_end};

fn dir() -> &'static PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("synthetic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        world::write_release(&root.join("release"));
        world::write_osm(&root.join("osm"));
        world::write_geonames(&root.join("cities.txt"));
        world::gl::write(&root.join("buildings.tsv"));
        let out = root.join("index");
        let iceland = root.join("iceland.csv");
        let iceland_sha = world::is::write(&iceland);
        let licensing = root.join("korea-lots.tsv");
        world::kr::write_licensing(&licensing);
        let cnefe = root.join("cnefe-repairs.tsv");
        world::br::write_repairs(&cnefe);
        let danish = root.join("dk-localities.json.gz");
        world::dk::write_localities(&danish);
        let municipalities = root.join("us-municipalities.json.gz");
        world::us::write_municipalities(&municipalities);
        let cdps = root.join("us-cdps.json.gz");
        world::us::write_cdps(&cdps);
        world::us::write_ranges(&root.join("us-ranges"));
        let hierarchy = root.join("id-hierarchy.json.gz");
        world::id::write_hierarchy(&hierarchy);
        let geosadak = root.join("geosadak.parquet");
        let geosadak_sha = world::r#in::write_geosadak(&geosadak);
        let admin_points = root.join("id-admin-points.json.gz");
        world::id::write_admin_points(&admin_points);
        let built = Command::new(env!("CARGO_BIN_EXE_build_index"))
            .arg(root.join("release"))
            .arg(&out)
            .arg("--osm")
            .arg(root.join("osm"))
            .arg("--geonames-places")
            .arg(root.join("cities.txt"))
            .arg("--geosadak-habitations")
            .arg(&geosadak)
            .arg("--geosadak-habitations-sha256")
            .arg(&geosadak_sha)
            .arg("--asiaq-buildings")
            .arg(root.join("buildings.tsv"))
            .arg("--iceland-addresses")
            .arg(&iceland)
            .arg("--iceland-addresses-sha256")
            .arg(&iceland_sha)
            .arg("--indonesia-hierarchy")
            .arg(&hierarchy)
            .arg("--indonesia-admin-points")
            .arg(&admin_points)
            .arg("--denmark-localities")
            .arg(&danish)
            .arg("--us-municipalities")
            .arg(&municipalities)
            .arg("--us-cdps")
            .arg(&cdps)
            .arg("--us-ranges")
            .arg(root.join("us-ranges"))
            .arg("--korea-lots")
            .arg(&licensing)
            .arg("--brazil-cnefe-repairs")
            .arg(&cnefe)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "build_index failed:\n{}",
            String::from_utf8_lossy(&built.stderr)
        );
        out
    })
}

#[test]
fn indonesian_hierarchy_preserves_points_and_hides_names_only_parents() {
    world::id::check_hierarchy(index(), dir());
    world::id::check_admin_points(index(), dir());
}

fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| Index::open(dir(), Arc::new(Parser::unloaded(0))).unwrap())
}

/// What `f` returns and the messages it sends to Sentry; panics when it runs past 30 seconds.
fn reported<T: Send + 'static>(
    what: &str,
    f: impl FnOnce() -> T + Send + 'static,
) -> (T, Vec<Option<String>>) {
    let events = Arc::new(std::sync::Mutex::new(vec![]));
    let captured = events.clone();
    let mut options = sentry::ClientOptions::new();
    options.transport = Some(Arc::new(sentry::transports::DefaultTransportFactory));
    options.before_send = Some(Arc::new(move |event| {
        captured.lock().unwrap().push(event.message);
        None
    }));
    let client = sentry::Client::from_config(("https://public@example.invalid/1", options));
    assert!(client.is_enabled());
    let hub = sentry::Hub::new(Some(Arc::new(client)), Arc::new(sentry::Scope::default()));
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || sentry::Hub::run(hub.into(), || tx.send(f())));
    let found = rx
        .recv_timeout(std::time::Duration::from_secs(30))
        .unwrap_or_else(|_| panic!("{what} did not end"));
    (found, std::mem::take(&mut events.lock().unwrap()))
}

fn place(id: &str) -> &'static world::Place {
    PLACES.iter().find(|p| p.id == id).unwrap()
}

fn street(name: &str) -> &'static world::Street {
    STREETS.iter().find(|s| s.name == name).unwrap()
}

fn metres(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0) * a.1.to_radians().cos()).hypot(a.1 - b.1) * 111_195.0
}

#[test]
fn poi_houses_need_a_known_road_and_never_override_addresses_or_move_streets() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("synthetic-poi-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    world::write_release(&root.join("release"));
    world::write_poi_addresses(&root.join("release"));
    let out = root.join("index");
    let built = Command::new(env!("CARGO_BIN_EXE_build_index"))
        .arg(root.join("release"))
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let licences = std::fs::read_to_string(out.join("PLACES-LICENSES.txt")).unwrap();
    assert!(licences.contains("Copyright 2024 Foursquare Labs, Inc."));
    assert!(licences.contains("Community Data License Agreement"));
    assert!(licences.contains("Apache License"));
    let poi = Index::open(&out, Arc::new(Parser::unloaded(0))).unwrap();
    let at = |text: &str| poi.suggest(text, 5, Some("GB"), None, false);
    let added = at("High Street 999, Beacon");
    assert_eq!((added.len(), added[0].kind), (1, "address"));
    assert!(metres((added[0].x, added[0].y), (30.011, 10.0)) < 5.);
    let original = at("High Street 1, Beacon");
    assert!(
        metres(
            (original[0].x, original[0].y),
            house(street("High Street"), "1")
        ) < 5.
    );
    for query in [
        "Missing Road",
        "High Street 997, Beacon",
        "High Street 12, Beacon",
    ] {
        assert!(!at(query).iter().any(|s| s.kind == "address"), "{query}");
    }
    let market = at("Market Street, Beacon");
    assert_eq!(market[0].kind, "street");
    assert!(metres((market[0].x, market[0].y), (30.012, 10.0)) < 5.);
    let market_house = at("Market Street 888, Beacon");
    assert_eq!(market_house[0].kind, "address");
    assert!(metres((market_house[0].x, market_house[0].y), (30.013, 10.0)) < 5.);
    assert!(
        !poi.suggest("Main Street 994, Paris", 5, Some("US"), None, false)
            .iter()
            .any(|s| s.kind == "address")
    );
    world::kr::check_listed_houses(&poi);
    drop(poi);
    world::cover_address_countries(&root.join("release"));
    let covered = root.join("covered-index");
    let built = Command::new(env!("CARGO_BIN_EXE_build_index"))
        .arg(root.join("release"))
        .arg(&covered)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let covered = Index::open(&covered, Arc::new(Parser::unloaded(0))).unwrap();
    assert!(
        !covered
            .suggest("High Street 999, Beacon", 5, Some("GB"), None, false)
            .iter()
            .any(|s| s.kind == "address")
    );
    drop(covered);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn geonames_primary_names_survive_deduplication_without_exporting_other_labels() {
    for text in [
        "Северная Роща, Alpha",
        "Severnaya Roshcha, Alpha",
        "Severnaya Roshcha, Première",
        "Северная Роща, Francia, Austria",
    ] {
        let found = index().suggest(text, 5, Some("AT"), None, false);
        assert!(!found.is_empty(), "{text}");
        assert!(
            metres((found[0].x, found[0].y), (30.0, 0.21)) < 5.,
            "{text}"
        );
    }
    assert!(
        index()
            .suggest("Untrusted Alias", 5, None, None, false)
            .is_empty()
    );
    assert!(
        index()
            .suggest("Северная Роща, Francia", 5, None, None, false)
            .is_empty()
    );
    let bare = index().suggest("Severnaya Roshcha", 5, Some("AT"), None, false);
    assert!(metres((bare[0].x, bare[0].y), (80.0, -10.0)) < 5.);
}

#[test]
fn an_exact_small_place_survives_a_word_shared_by_many_streets() {
    use opengeocoding::index::schema;
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("synthetic-common-place-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let (_, mut writer, f) = schema::create(root.to_str().unwrap(), 1, 15_000_000);
    writer
        .add_document(tantivy::doc!(
            f.kind => "p", f.names => "Gleam", f.country => "GB",
            f.id => 1u64, f.importance => 10_100u64, f.x => 0.0, f.y => 50.0
        ))
        .unwrap();
    for id in 0..20_001u64 {
        writer
            .add_document(tantivy::doc!(
                f.kind => "s", f.names => "Gleam Road", f.name => "Gleam Road",
                f.country => "GB", f.id => id, f.place => 1u64,
                f.importance => 1u64, f.x => 0.0, f.y => 50.0
            ))
            .unwrap();
    }
    writer.commit().unwrap();
    drop(writer);
    std::fs::write(
        root.join("places.tsv"),
        "country\t\tGB\t\t0\t0\t0\t50\t0\t50\t0\t50\t\tUnited Kingdom\t\t\n\
         locality\tvillage\tGB\t\t0\t100\t0\t50\t0\t50\t0\t50\t0\tGleam\t\t\n",
    )
    .unwrap();
    std::fs::write(root.join("numbers.shards"), "1").unwrap();
    std::fs::write(
        root.join("numbers-00.fst"),
        tantivy_fst::MapBuilder::memory().into_inner().unwrap(),
    )
    .unwrap();
    let index = Index::open(&root, Arc::new(Parser::unloaded(0))).unwrap();
    for query in ["Gleam", "Gleam ", "Gleam, United Kingdom"] {
        let found = index.suggest(query, 5, None, None, false);
        assert_eq!(found[0].kind, "village", "{query}");
        assert!(found[0].display_name.starts_with("Gleam, "), "{query}");
    }
    drop(index);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn small_place_words_are_separate_from_ordinary_lookup_words() {
    use opengeocoding::index::schema;
    let raw = tantivy::Index::open_in_dir(dir()).unwrap();
    let searcher = raw.reader().unwrap().searcher();
    let (_, fields) = schema::schema();
    let qualified = schema::country_word("AT", "kleinweiler");
    for (field, word, expected) in [
        (fields.names, "kleinweiler", 0),
        (fields.cnames, qualified.as_str(), 0),
        (fields.small_names, "kleinweiler", 1),
        (fields.small_cnames, qualified.as_str(), 1),
    ] {
        let count: u64 = searcher
            .segment_readers()
            .iter()
            .map(|segment| {
                segment
                    .inverted_index(field)
                    .unwrap()
                    .terms()
                    .get(word.as_bytes())
                    .unwrap()
                    .map_or(0, |info| info.doc_freq as u64)
            })
            .sum();
        assert_eq!(count, expected, "{word}");
    }
}

#[test]
fn a_street_typed_whole_is_found_when_the_index_holds_it_in_its_short_form() {
    let found = index().suggest("Birkenstrasse", 5, Some("DE"), None, false);
    assert!(
        found
            .iter()
            .any(|s| s.kind == "street" && s.display_name.starts_with("Birkenstrasse")),
        "{:?}",
        found.iter().map(|s| &s.display_name).collect::<Vec<_>>()
    );
}

#[test]
fn a_house_suggestion_names_its_postcode_after_the_street() {
    let found = index().suggest("Birkenstrasse 24", 5, Some("DE"), None, false);
    let house = found.iter().find(|s| s.kind == "address").expect("a house");
    assert!(
        house.display_name.starts_with("24, Birkenstrasse, ")
            && house.display_name.contains("50667"),
        "{}",
        house.display_name
    );
}

#[test]
fn a_small_geonames_place_fills_only_a_gap_no_namesake_shares_and_names_no_point() {
    let found = |text: &str| index().suggest(text, 5, Some("AT"), None, false);
    let hamlet = found("Kleinweiler");
    assert_eq!(hamlet.len(), 1);
    assert!(metres((hamlet[0].x, hamlet[0].y), (40.0, 0.03)) < 5.);
    // reverse lookups name Overture's localities, not the hamlet on the point
    assert_eq!(
        index().reverse(0.03, 40.0)["address"]["village"],
        "Ohnecode"
    );
    // two of a name 111 km apart, or a name Overture's Mitcode has: neither is added
    assert!(found("Zwilling").is_empty());
    let mitcode = found("Mitcode");
    assert_eq!(mitcode.len(), 1);
    assert!(metres((mitcode[0].x, mitcode[0].y), (40.05, 0.0)) < 5.);
    // two rows of a name 2 km apart are one place; a small section (PPLX) is none
    assert_eq!(found("Doppelhof").len(), 1);
    assert!(found("Weilerteil").is_empty());
}

#[test]
fn a_town_answers_a_generic_word_and_only_geonames_other_names_no_namesake_shares() {
    let at = |name: &str| {
        index().locality_named(name, "at", true).map(|hit| {
            let r = index().render(&hit, true);
            let coord = |k: &str| r[k].as_str().unwrap().parse::<f64>().unwrap();
            (coord("lon"), coord("lat"))
        })
    };
    let near = |got: Option<(f64, f64)>| got.is_some_and(|p| metres(p, (40.0, 0.03)) < 5.);
    assert!(near(at("Kleinweiler")));
    assert!(near(at("Kleinweiler Village")));
    assert!(near(at("Weilerlein")));
    // another row 1,100 km away has it too; the Cyrillic one is not read
    assert_eq!(at("Zweinamig"), None);
    assert_eq!(at("Вейлер"), None);
}

#[test]
fn a_geonames_place_takes_the_region_that_holds_it_not_the_nearby_towns() {
    // nearest Randweiler (Delta, AT-4) but west of Delta's line, in Gamma (AT-3)
    let hit = index().locality_named("Grenzweiler", "at", true).unwrap();
    assert_eq!(
        index().render(&hit, true)["address"]["ISO3166-2-lvl4"],
        "AT-3"
    );
}

#[test]
fn place_slugs_require_a_known_subdivision_and_an_exact_settlement_name() {
    for (query, id) in [
        ("us-tx-paris", "us-tx-paris"),
        ("FR-IDF-PARIS", "fr-paris"),
        ("at-1-severnaya-roshcha", "at-nordhain"),
        ("at-2-severnaya-roshcha", "at-northgrove"),
        ("at-1-северная-роща", "at-nordhain"),
    ] {
        let hits = index().place_slug(query).unwrap();
        let rendered = index().render(&hits[0], true);
        let want = place(id);
        assert!(
            metres(
                (
                    rendered["lon"].as_str().unwrap().parse().unwrap(),
                    rendered["lat"].as_str().unwrap().parse().unwrap()
                ),
                (want.lon, want.lat)
            ) < 5.,
            "{query}"
        );
    }
    for query in [
        "us-ga-paris",
        "us-tx-severnaya-roshcha",
        "de-nw-paris",
        "de-tx-paris",
        "us-zz-paris",
        "us-tx-missing",
        "at-1-roshcha",
    ] {
        assert!(index().place_slug(query).unwrap().is_empty(), "{query}");
    }
    for query in [
        "Paris",
        "Paris, France",
        "us-tx-",
        "us-tx--paris",
        "us-tx-paris, france",
        "102-main-street",
    ] {
        assert!(index().place_slug(query).is_none(), "{query}");
    }
}

#[test]
fn an_unreviewed_place_cannot_acquire_a_historical_qualifier() {
    for query in [
        "Paris, Former Coast, France",
        "Severnaya Roshcha, Former Coast, Austria",
        "Paris, Ile-de-France, France",
        "Paris, Former Coast, United States",
        "2 Rue de Rivoli, Former Coast, France",
        "Paris, Former Coast, France, Austria",
        "Paris, Former Coast",
        "Paris",
    ] {
        assert!(index().historical_place(query).is_none(), "{query}");
    }
}

#[test]
fn a_typed_place_name_lists_every_place_by_size_and_a_country_narrows_it() {
    let paris = |cc| {
        index()
            .suggest("Par", 5, cc, None, false)
            .iter()
            .map(|s| (s.country_code.clone(), s.kind))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        paris(None),
        [
            ("fr".into(), "city"),
            ("us".into(), "city"),
            // later words: Arica y Parinacota, North 24 Parganas
            ("cl".into(), "region"),
            ("in".into(), "county")
        ]
    );
    assert_eq!(paris(Some("US")), [("us".into(), "city")]);
    assert!(paris(Some("DE")).is_empty());
}

#[test]
fn a_full_address_with_a_place_its_house_is_not_in_is_suggested() {
    let at = |text: &str| index().suggest(text, 5, None, None, false);
    let want = house(street("Acacia Street"), "7");
    for typed in [
        "7 Acacia Street, Veldhaven, Kloofdal, South Africa",
        "7 Acacia Street, Kloofdal, Veldhaven, South Africa",
    ] {
        let found = at(typed);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(metres((found[0].x, found[0].y), want) < 5.0, "{typed}");
    }
    // only the number typed, and not when the place left out is elsewhere
    for typed in [
        "9 Acacia Street, Veldhaven, Kloofdal, South Africa",
        "7 Acacia Street, Veldhaven, Verweg, South Africa",
    ] {
        assert!(at(typed).iter().all(|s| s.kind != "address"), "{typed}");
    }
}

#[test]
fn a_house_number_keyed_with_its_label_is_suggested_before_or_after_the_road() {
    let at = |text: &str| index().suggest(text, 5, None, None, false);
    for (typed, road, number) in [
        (
            "PT 421 Jalan Sultan Ibrahim, Kota Bharu, 15100, Malaysia",
            "Jalan Sultan Ibrahim",
            "PT 421",
        ),
        (
            "Jalan Sultan Ibrahim PT 421, Kota Bharu, 15100, Malaysia",
            "Jalan Sultan Ibrahim",
            "PT 421",
        ),
        (
            "Block 3 Lot 21 Jalan Hamzah, Kota Bharu, Malaysia",
            "Jalan Hamzah",
            "Block 3 Lot 21",
        ),
        (
            "Jalan Hamzah Block 3 Lot 21, Kota Bharu",
            "Jalan Hamzah",
            "Block 3 Lot 21",
        ),
        ("plot 5574 jalan hamzah", "Jalan Hamzah", "Plot 5574"),
    ] {
        let found = at(typed);
        assert_eq!(found.first().map(|s| s.kind), Some("address"), "{typed}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), number)) < 5.0,
            "{typed}"
        );
    }
    // a label the street has no house of is not dropped to find another house
    let found = at("Lot 21 Jalan Sultan Ibrahim, Kota Bharu, Malaysia");
    assert!(found.iter().all(|s| s.kind != "address"));
}

#[test]
fn city_first_suggestions_keep_the_street_in_the_named_place() {
    let at = |text, cc| index().suggest(text, 5, Some(cc), None, false);
    for text in [
        "Paris rue de Rivoli",
        "Paris, rue de Riv",
        "Paris rue de Rivo",
    ] {
        let found = at(text, "fr");
        assert_eq!(found[0].kind, "street", "{text}");
        assert!(
            found[0].display_name.starts_with("Rue de Rivoli, Paris"),
            "{text}"
        );
    }
    for (text, cc, road, number) in [
        ("Paris rue de Rivoli 2", "fr", "Rue de Rivoli", "2"),
        ("Paris, 2 rue de Riv", "fr", "Rue de Rivoli", "2"),
        (
            "Kota Bharu Jalan Sultan Ibrahim 21",
            "my",
            "Jalan Sultan Ibrahim",
            "21",
        ),
        (
            "Damnica, Mikołaja Kopernika 11",
            "pl",
            "Mikołaja Kopernika",
            "11",
        ),
    ] {
        let found = at(text, cc);
        assert_eq!(found.first().map(|s| s.kind), Some("address"), "{text}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), number)) < 5.0,
            "{text}"
        );
    }
    for (text, cc) in [
        // Cedar Avenue is filed under Ashford; North Ashford is only the mailing town.
        ("North Ashford Cedar Avenue 104", "us"),
        ("Damnica Szeroka", "pl"),
        ("Damnica, Szeroka 7", "pl"),
        ("Paris rue de Rivoli", "us"),
    ] {
        assert!(at(text, cc).is_empty(), "{text}");
    }
}

#[test]
fn a_town_after_the_house_number_needs_no_comma() {
    let at = |text, cc| index().suggest(text, 5, Some(cc), None, false);
    for (text, cc, road, number) in [
        ("Rue de Rivoli 2 Paris", "fr", "Rue de Rivoli", "2"),
        ("Rue de Rivoli 2 Par", "fr", "Rue de Rivoli", "2"),
        (
            "Jalan Sultan Ibrahim 21 Kota Bharu",
            "my",
            "Jalan Sultan Ibrahim",
            "21",
        ),
        (
            "Mikołaja Kopernika 11 Damnica",
            "pl",
            "Mikołaja Kopernika",
            "11",
        ),
    ] {
        let found = at(text, cc);
        assert_eq!(found.first().map(|s| s.kind), Some("address"), "{text}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), number)) < 5.0,
            "{text}"
        );
    }
    let unknown = at("Mikołaja Kopernika 9999 Damnica", "pl");
    assert_eq!(unknown.first().map(|s| s.kind), Some("street"));
    assert!(unknown[0].display_name.contains("Damnica"));
    for (text, cc) in [
        ("Mikołaja Kopernika 9999 Damn", "pl"),
        ("Rue de Rivoli 2 Damnica", "pl"),
        ("Rue de Rivoli 2 Par ", "fr"),
        ("Cedar Avenue 104 North Ashford", "us"),
    ] {
        assert!(at(text, cc).is_empty(), "{text}");
    }
}

#[test]
fn suggestions_find_houses_postcodes_and_names_in_other_languages() {
    world::id::check_suggest(index());
    let at = |text: &str, cc| index().suggest(text, 5, cc, None, false);
    let rivoli = at("Rue de Rivoli 2", None);
    assert_eq!((rivoli.len(), rivoli[0].kind), (1, "address"));
    let want = house(street("Rue de Rivoli"), "2");
    assert!(metres((rivoli[0].x, rivoli[0].y), want) < 5.0);
    for typed in [
        "2 Rue de Rivoli, 75001 Paris, France",
        "Rue de Rivoli 2, Paris 75001, France",
        "2 Rue de Rivoli, 75001 Par",
    ] {
        let found = at(typed, None);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(metres((found[0].x, found[0].y), want) < 5.0, "{typed}");
    }
    for typed in [
        "2 Rue de Rivoli, 75460 Paris, France",
        "2 Rue de Rivoli, 75001 Paris, United States",
        "1 Long Road, 75460 Paris, United States",
    ] {
        assert!(
            at(typed, None).iter().all(|s| s.kind != "address"),
            "{typed}"
        );
    }
    let own_postcode = at("1 Long Road, 75462 Paris, United States", None);
    assert!(!own_postcode.is_empty());
    assert_eq!(own_postcode[0].kind, "address");
    assert!(
        metres(
            (own_postcode[0].x, own_postcode[0].y),
            house(street("Long Road"), "1")
        ) < 5.0
    );
    assert!(at("2 Rue de Rivoli, 75001 Paris, France", Some("US")).is_empty());
    for typed in [
        "7 bis Rue de Rivoli, 75001 Paris, France",
        "Rue de Rivoli 7 bis, 75001 Paris, France",
    ] {
        let found = at(typed, None);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(
            metres(
                (found[0].x, found[0].y),
                house(street("Rue de Rivoli"), "7bis")
            ) < 5.0,
            "{typed}"
        );
    }
    // a letter after a space, as some sources key the house
    for typed in [
        "Rue de Rivoli 9 C, 75001 Paris, France",
        "9 C Rue de Rivoli, Paris",
    ] {
        let found = at(typed, None);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(
            metres(
                (found[0].x, found[0].y),
                house(street("Rue de Rivoli"), "9 C")
            ) < 5.0,
            "{typed}"
        );
    }
    let found = at("14 Meadow Road, Bayport, IL", None);
    assert!(!found.is_empty());
    assert_eq!(found[0].kind, "address");
    assert_eq!(found[0].country_code, "us");
    assert!(metres((found[0].x, found[0].y), house(street("Meadow Road"), "14")) < 5.0);
    // Quayside is a part of Beacon, whose houses its postcode holds
    for typed in [
        "2 High Street, Quayside, AA1 1AA, United Kingdom",
        "High Street 2, AA1 1AA Quayside",
    ] {
        let found = at(typed, None);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert!(
            metres((found[0].x, found[0].y), house(street("High Street"), "2")) < 5.0,
            "{typed}"
        );
    }
    // the stated country excludes the French street
    assert!(at("Rue de Rivoli 2", Some("US")).is_empty());
    assert_eq!(at("75460", None)[0].kind, "postcode");
    // Cologne's English name and the digraph spelling of its German one
    for typed in ["Colo", "Koeln"] {
        let found = at(typed, None);
        assert_eq!(found[0].country_code, "de", "{typed}");
    }
    // Delhi, the capital of India, comes before the town in Ontario
    let delhi: Vec<_> = at("Delh", None)
        .iter()
        .map(|s| (s.country_code.clone(), s.kind))
        .collect();
    assert_eq!(delhi[0], ("in".into(), "city"));
    assert!(delhi.contains(&("ca".into(), "town")));
}

#[test]
fn joined_city_and_region_suggestions_keep_both_constraints() {
    let index = index();
    let want = house(street("Birch Completion Road"), "12");
    let base = index.suggest(
        "12 Birch Completion Road, Delhi, ON N4B 1A1, Canada",
        1,
        None,
        None,
        false,
    );
    assert_eq!(base[0].kind, "address");
    for (query, cc) in [
        ("12 Birch Completion Road, Delhi ON N4B 1A1, Canada", None),
        ("Birch Completion Road 12, Delhi ON N4B1A1, Canada", None),
        ("12 Birch Completion Road, Delhi ON, Canada", None),
        ("12 Birch Completion Road, Delhi ON N4B 1A1", Some("CA")),
        ("12 Birch Completion Road, Delhi ON N4B 1A1", None),
    ] {
        let found = index.suggest(query, 1, cc, None, false);
        assert_eq!(found.len(), 1, "{query}");
        assert_eq!(found[0].kind, "address", "{query}");
        assert_eq!(found[0].id, base[0].id, "{query}");
        assert_eq!(found[0].retrieval_id, base[0].retrieval_id);
        assert!(metres((found[0].x, found[0].y), want) < 2., "{query}");
        let retrieved = index.retrieve_suggestion(&found[0].retrieval_id).unwrap();
        assert_eq!((retrieved.x, retrieved.y), (found[0].x, found[0].y));
    }
    let suffix = index.suggest(
        "12A Birch Completion Road, Delhi ON N4B 1A1, Canada",
        1,
        None,
        None,
        false,
    );
    assert_eq!(suffix[0].kind, "address");
    assert!(suffix[0].id.ends_with(":12a"));
    assert!(
        metres(
            (suffix[0].x, suffix[0].y),
            house(street("Birch Completion Road"), "12a")
        ) < 2.
    );
    for (query, cc) in [
        ("12B Birch Completion Road, Delhi ON N4B 1A1, Canada", None),
        ("12 Birch Completion Road, Delhi QC N4B 1A1, Canada", None),
        ("12 Birch Completion Road, Delhi ON G1A 0A2, Canada", None),
        ("12 Birch Completion Road, Delhi ON N4B 1A1, France", None),
        (
            "12 Birch Completion Road, Delhi ON N4B 1A1, Canada",
            Some("US"),
        ),
        ("12 Birch Completion Road, Unknown ON N4B 1A1, Canada", None),
        ("999 Birch Completion Road, Delhi ON N4B 1A1, Canada", None),
        ("12 Missing Road, Delhi ON N4B 1A1, Canada", None),
        (
            "12 Birch Completion Road, Delhi ON, Quebec, N4B 1A1, Canada",
            None,
        ),
    ] {
        assert!(
            !index
                .suggest(query, 5, cc, None, false)
                .iter()
                .any(|s| s.kind == "address"),
            "{query}"
        );
    }
    let query = "12 Birch Completion Road, Harbour ON, Canada";
    let found = index.suggest(query, 1, None, None, false);
    let literal = STREETS.iter().find(|s| s.city == "Harbour ON").unwrap();
    assert_eq!(found[0].kind, "address", "{query}");
    assert!(metres((found[0].x, found[0].y), house(literal, "12")) < 2.);
    assert!(
        index
            .suggest(
                "12 Birch Completion Road, Delhi ON, Canada",
                0,
                None,
                None,
                false
            )
            .is_empty()
    );
}

#[test]
fn a_full_address_ending_in_a_country_a_region_name_contains_is_suggested() {
    // "North Denmark Region" contains "Denmark" without being named so
    for (typed, road, number) in [
        ("Skibsgade 9, 8500 Havnholm, Denmark", "Skibsgade", "9"),
        (
            "Skibsgade 9, st. th, 8500 Havnholm, Denmark",
            "Skibsgade",
            "9",
        ),
        ("Kajgade 5, 8600 Postholm, Denmark", "Kajgade", "5"),
    ] {
        let want = house(street(road), number);
        let found = index().suggest(typed, 5, None, None, false);
        assert!(
            found
                .iter()
                .any(|s| s.kind == "address" && metres((s.x, s.y), want) < 5.0),
            "{typed}"
        );
    }
}

#[test]
fn native_and_numeric_place_names_work_while_the_last_word_is_unfinished() {
    for (text, id) in [
        ("桜森市", "gb-beacon"),
        ("松林市", "gb-beacon"),
        ("솔빛도시", "gb-beacon"),
        ("İncikent", "gb-beacon"),
        ("6th of Bramble", "gb-bramble"),
        ("Sixth of Bramble", "gb-bramble"),
        ("Bramble6", "gb-bramble"),
    ] {
        let expected = place(id);
        for query in [text.to_string(), format!("{text} "), format!("{text}, UK")] {
            let found = index().suggest(&query, 5, None, None, false);
            assert!(!found.is_empty(), "{query}");
            assert_eq!(
                (found[0].kind, found[0].country_code.as_str()),
                ("town", "gb"),
                "{query}"
            );
            assert!(
                metres((found[0].x, found[0].y), (expected.lon, expected.lat)) < 5.,
                "{query}"
            );
        }
    }
}

#[test]
fn a_postcodes_place_and_country_qualifiers_corroborate_it() {
    for (text, road) in [
        ("75001, Paris", "Rue de Rivoli"),
        ("75001, Par", "Rue de Rivoli"),
        ("75001, FR", "Rue de Rivoli"),
        ("75001, Paris, France", "Rue de Rivoli"),
        ("AA1 1AA, Beacon", "High Street"),
        ("AA1 1AA, UK", "High Street"),
    ] {
        let found = index().suggest(text, 5, None, None, false);
        assert!(!found.is_empty(), "{text}");
        assert_eq!(found[0].kind, "postcode", "{text}");
        assert_eq!(
            found[0].country_code,
            street(road).cc.to_lowercase(),
            "{text}"
        );
        assert!(
            metres((found[0].x, found[0].y), house(street(road), "1")) < 200.,
            "{text}"
        );
    }
    for text in [
        "75001, London",
        "75001, Paris, United States",
        "75001, Paris, France, Texas",
        "AA1 1AA, France",
    ] {
        assert!(
            index().suggest(text, 5, None, None, false).is_empty(),
            "{text}"
        );
    }
    assert!(
        index()
            .suggest("75001, Paris, France", 5, Some("US"), None, false)
            .is_empty()
    );
    for text in [
        "2 Rue de Rivoli, Paris, 75001",
        "2 Rue de Rivoli, Paris, 75001, France",
    ] {
        let found = index().suggest(text, 5, None, None, false);
        assert!(!found.is_empty(), "{text}");
        assert_eq!(found[0].kind, "address", "{text}");
        assert!(
            metres(
                (found[0].x, found[0].y),
                house(street("Rue de Rivoli"), "2")
            ) < 5.,
            "{text}"
        );
    }
}

#[test]
fn postal_towns_need_not_be_geographic_places_and_region_names_need_not_be_countries() {
    for (typed, road, number) in [
        (
            "15 Township Lane, 60001 Postalton, United States",
            "Township Lane",
            "15",
        ),
        ("15 Township Lane, 60001 Posta", "Township Lane", "15"),
        ("16 Cedar Road, Arbor, Georgia", "Cedar Road", "16"),
    ] {
        let found = index().suggest(typed, 5, None, None, false);
        assert!(!found.is_empty(), "{typed}");
        assert_eq!(found[0].kind, "address", "{typed}");
        assert_eq!(found[0].country_code, "us", "{typed}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), number)) < 5.0,
            "{typed}"
        );
    }
    for typed in [
        "15 Township Lane, 60001 Elsewhere, United States",
        "15 Township Lane, 60001 Postalton, France",
    ] {
        assert!(
            index()
                .suggest(typed, 5, None, None, false)
                .iter()
                .all(|s| s.kind != "address"),
            "{typed}"
        );
    }
}

#[test]
fn retrieves_exact_suggestions_without_a_search_or_session() {
    let index = index();
    let mut kinds = std::collections::BTreeSet::new();
    for query in [
        "Paris",
        "Rue de Rivoli",
        "2 Rue de Rivoli, Paris",
        "75001",
        "Paris Museum",
    ] {
        let suggestions = index.suggest(query, 15, None, None, true);
        assert!(!suggestions.is_empty(), "{query}");
        for suggestion in suggestions {
            let found = index.retrieve_suggestion(&suggestion.retrieval_id).unwrap();
            assert_eq!(found.id, suggestion.id);
            assert_eq!(found.display_name, suggestion.display_name);
            assert_eq!(
                (found.x, found.y, found.bbox),
                (suggestion.x, suggestion.y, suggestion.bbox)
            );
            assert_eq!(found.retrieval_id, suggestion.retrieval_id);
            kinds.insert(found.kind);
            let stale = format!(
                "stale/{}",
                suggestion.retrieval_id.split_once('/').unwrap().1
            );
            assert!(index.retrieve_suggestion(&stale).is_none());
        }
    }
    for kind in ["city", "street", "address", "postcode", "landmark"] {
        assert!(kinds.contains(kind), "missing {kind}: {kinds:?}");
    }
    for id in ["", "p1", "stale/p1", "💥"] {
        assert!(index.retrieve_suggestion(id).is_none());
    }
}

#[test]
fn landmark_flag_does_not_contaminate_default_suggestions() {
    let signature = |text, landmarks| {
        index()
            .suggest(text, 5, None, None, landmarks)
            .into_iter()
            .map(|s| {
                (
                    s.id,
                    s.display_name,
                    s.kind,
                    s.category,
                    s.country_code,
                    s.x,
                    s.y,
                    s.bbox,
                )
            })
            .collect::<Vec<_>>()
    };
    for text in ["PNV", "Paris", "Paris Gare", "Thingsmuseum"] {
        let before = signature(text, false);
        let on = signature(text, true);
        assert!(before.iter().all(|s| s.2 != "landmark" && s.3.is_empty()));
        assert!(on.iter().any(|s| s.2 == "landmark"));
        assert_eq!(before, signature(text, false));
        let towns: Vec<_> = before
            .iter()
            .filter(|s| s.2 == "city" || s.2 == "village")
            .collect();
        assert_eq!(towns, on.iter().take(towns.len()).collect::<Vec<_>>());
    }
}

#[test]
fn landmarks_come_only_when_asked_and_after_the_towns_of_their_name() {
    let at = |text: &str, cc, landmarks| index().suggest(text, 5, cc, None, landmarks);
    let landmarks = |text: &str, cc| -> Vec<_> {
        at(text, cc, true)
            .into_iter()
            .filter(|s| s.kind == "landmark")
            .collect()
    };
    for text in ["Paris", "PNV", "Paris Gare", "Paris Museum"] {
        assert!(at(text, None, false).iter().all(|s| s.kind != "landmark"));
    }
    let paris: Vec<_> = at("Paris", None, true)
        .iter()
        .map(|s| (s.country_code.clone(), s.kind, s.category))
        .collect();
    assert_eq!(
        paris,
        [
            ("fr".into(), "city", ""),
            ("us".into(), "city", ""),
            ("fr".into(), "landmark", "airport"),
            ("fr".into(), "landmark", "station"),
            ("fr".into(), "landmark", "museum"),
        ]
    );
    let kinds = |text: &str| -> Vec<_> {
        at(text, None, true)
            .iter()
            .map(|s| (s.kind, s.category))
            .collect()
    };
    assert_eq!(
        kinds("Thingsmuseum"),
        [("village", ""), ("landmark", "museum")]
    );
    assert_eq!(
        kinds("Nordville"),
        [
            ("village", ""),
            ("landmark", "airport"),
            ("landmark", "station")
        ]
    );
    assert_eq!(
        kinds("Twin Hall"),
        [("landmark", "station"), ("landmark", "museum")]
    );
    let focus = opengeocoding::index::Focus {
        lat: 33.66,
        lon: -95.56,
        scale_km: 100.0,
    };
    assert_eq!(
        index().suggest("Paris", 5, None, Some(&focus), true)[0].country_code,
        "us"
    );
    let airport = &FEATURES[0];
    let pnv = &at("PNV", None, true)[0];
    assert_eq!((pnv.kind, pnv.category), ("landmark", "airport"));
    assert_eq!(
        pnv.display_name,
        "Paris Nordville Airport, Paris, Ile-de-France, France"
    );
    // a way's and a relation's points are their nodes' mean
    assert!(metres((pnv.x, pnv.y), (airport.lon, airport.lat)) < 5.0);
    let museum = &landmarks("Paris Museum", None)[0];
    // a whole word starts a longer name too
    assert_eq!(landmarks("Paris Museum ", None)[0].id, museum.id);
    assert!(metres((museum.x, museum.y), (FEATURES[2].lon, FEATURES[2].lat)) < 5.0);
    // from a later word of its name
    assert_eq!(landmarks("gare de l'ouest", None)[0].category, "station");
    assert_eq!(landmarks("Paris Gare, France", None)[0].category, "station");
    assert_eq!(landmarks("Paris Gare, Paris", None)[0].category, "station");
    assert!(landmarks("Paris Gare, Texas", None).is_empty());
    assert!(landmarks("PNV", Some("US")).is_empty());
    // no Wikidata item; not a landmark's tag
    assert!(landmarks("Paris Unlisted", None).is_empty());
    assert!(landmarks("Paris Bakery", None).is_empty());
}

#[test]
fn city_first_landmarks_keep_the_place_country_and_word_boundaries() {
    for text in [
        "Paris, Paris Museum",
        "Paris, Paris Mus",
        "Paris, Paris Museum, France",
        "Paris, Paris Museum, France ",
        "Paris, Paris Museum, Franc",
    ] {
        let found = index().suggest(text, 5, None, None, true);
        let museum = found
            .iter()
            .find(|s| s.kind == "landmark" && s.category == "museum")
            .unwrap_or_else(|| panic!("missing museum for {text:?}"));
        assert!(
            museum
                .display_name
                .starts_with("Paris Museum of Things, Paris, ")
        );
        assert_eq!(museum.country_code, "fr");
        assert!(metres((museum.x, museum.y), (FEATURES[2].lon, FEATURES[2].lat)) < 5.0);
        assert!(
            index()
                .suggest(text, 5, None, None, false)
                .iter()
                .all(|s| s.kind != "landmark")
        );
        assert!(
            index()
                .suggest(text, 5, Some("us"), None, true)
                .iter()
                .all(|s| s.kind != "landmark")
        );
    }
    for text in [
        "Paris, Paris Mus ",
        "Paris, Paris Museum, Texas",
        "Paris, Paris Museum, United States",
        "Paris, Paris Museum, Germany",
        "Nordville, Paris Museum, France",
        "X, Paris Museum, France",
        "Franc, Paris Museum, France",
        "Par, Paris Museum, France",
        "Paris Museum, X, France",
        "Paris Museum, Franc, France",
    ] {
        assert!(
            index()
                .suggest(text, 5, None, None, true)
                .iter()
                .all(|s| s.kind != "landmark"),
            "{text:?}"
        );
    }
}

#[test]
fn reverse_names_the_nearest_locality_and_nothing_in_the_ocean() {
    let koeln = place("de-koeln");
    let found = index().reverse(koeln.lat + 0.01, koeln.lon);
    assert_eq!(found["address"]["country_code"], "de");
    // rendered in English
    assert_eq!(found["address"]["city"], "Cologne");
    assert_eq!(index().reverse(0.0, 0.0)["error"], "Unable to geocode");
}

#[test]
fn reverse_search_returns_the_nearest_houses_then_falls_back_to_the_locality() {
    let s = street("Main Street");
    let near = house(s, "102");
    let found = index().reverse_search(near.1, near.0, 100.0, 3);
    let mut numbers: Vec<_> = found
        .iter()
        .map(|(layer, v, _)| (*layer, v["address"]["house_number"].as_str().unwrap_or("")))
        .collect();
    // 100 and 104 stand the same distance away, so only the nearest is ordered
    assert_eq!(numbers[0], ("address", "102"));
    // house points are stored to a metre or so
    assert!(found[0].2 < 5.0, "{}", found[0].2);
    numbers.sort();
    assert_eq!(
        numbers,
        [("address", "100"), ("address", "102"), ("address", "104")]
    );

    let paris = place("fr-paris");
    let far = index().reverse_search(paris.lat + 0.02, paris.lon, 100.0, 3);
    assert_eq!(far.len(), 1);
    assert_eq!(far[0].0, "locality");
    assert_eq!(far[0].1["address"]["city"], "Paris");
}

/// A street's segment runs along its latitude from `lon` to `road_end`.
fn to_road(s: &world::Street, lon: f64, lat: f64) -> f64 {
    metres((lon, lat), (lon.clamp(s.lon, road_end(s)), s.lat))
}

fn coordinates(v: &serde_json::Value) -> (f64, f64) {
    let at = |k: &str| v[k].as_str().unwrap().parse::<f64>().unwrap();
    (at("lon"), at("lat"))
}

#[test]
fn reverse_search_names_the_nearest_street_when_no_house_is_in_range() {
    // 30 m north of the middle of a street that has no houses
    let s = street("Feldweg");
    let (lon, lat) = ((s.lon + road_end(s)) / 2.0, s.lat + 0.00027);
    let found = index().reverse_search(lat, lon, 500.0, 3);
    assert_eq!(found.len(), 1, "{found:?}");
    let (layer, v, m) = &found[0];
    assert_eq!(*layer, "street");
    assert_eq!(v["address"]["road"], "Feldweg");
    // Cologne's polygon holds the street, and the village point 330 m away lies in Cologne
    assert_eq!(v["address"]["village"], "Feldheim");
    assert_eq!(v["address"]["city"], "Cologne");
    assert!(v["address"].get("house_number").is_none());
    assert!(v["address"].get("postcode").is_none());
    // edges are stored to a metre or two
    assert!((m - to_road(s, lon, lat)).abs() < 3.0, "{m}");
    // at the street's point nearest the point
    assert!(metres(coordinates(v), (lon, s.lat)) < 3.0, "{v}");
    // a radius short of the street leaves the locality
    let short = index().reverse_search(lat, lon, 20.0, 1);
    assert_eq!(short[0].0, "locality");

    // 2.6 km from the houses of a long street, 33 m south of its line: the street, with the
    // postcode of its houses
    let s = street("Long Road");
    let (lon, lat) = (road_end(s) - 0.002, s.lat - 0.0003);
    let found = index().reverse_search(lat, lon, 500.0, 1);
    let (layer, v, m) = &found[0];
    assert_eq!(
        (*layer, &v["address"]["road"]),
        ("street", &"Long Road".into())
    );
    assert_eq!(v["address"]["postcode"], "75462");
    assert!((m - to_road(s, lon, lat)).abs() < 3.0, "{m}");
    // Paris's polygon holds the street; Reno, a city point beside it in the same state, names it
    assert_eq!(v["address"]["city"], "Reno");
    assert_eq!(v["address"]["suburb"], "Paris");
    // by its houses, the houses answer, as they did before streets did
    let (hx, hy) = house(s, "3");
    let found = index().reverse_search(hy + 0.0003, hx, 500.0, 1);
    assert_eq!(
        (found[0].0, found[0].1["address"]["house_number"].as_str()),
        ("address", Some("3"))
    );
    // 1.1 km from the street: the nearest locality
    let found = index().reverse_search(s.lat + 0.01, lon, 500.0, 1);
    assert_eq!(found[0].0, "locality");
    assert_eq!(found[0].1["address"]["city"], "Reno");

    // beside a path, with no street in range: the locality, not the path
    let p = street("Uferpfad");
    let found = index().reverse_search(p.lat + 0.0002, p.lon + 0.005, 500.0, 1);
    assert_eq!(found[0].0, "locality");
}

#[test]
fn reverse_streets_do_not_cross_the_containing_country_or_region() {
    for (lon, layer, cc, region) in [
        (60.499, "locality", "at", Some("AT-3")),
        (60.501, "street", "at", Some("AT-4")),
        (61.498, "street", "at", Some("AT-4")),
        (61.5005, "locality", "li", None),
    ] {
        let found = index().reverse_search(0.0, lon, 500.0, 3);
        assert!(!found.is_empty(), "{lon}");
        for (got_layer, v, _) in &found {
            assert_eq!(*got_layer, layer, "{lon}: {v}");
            assert_eq!(v["address"]["country_code"], cc, "{lon}: {v}");
            assert_eq!(
                v["address"]["ISO3166-2-lvl4"].as_str(),
                region,
                "{lon}: {v}"
            );
        }
    }
}

#[test]
fn resolve_region_prefers_a_house_then_a_region_coded_locality_and_not_a_faraway_guess() {
    let region = |lat: f64, lon: f64| {
        index().reverse_region(lat, lon)["address"]["ISO3166-2-lvl4"]
            .as_str()
            .map(String::from)
    };
    let (x, y) = house(street("Grenzgasse"), "1");
    // the nearest locality point (Nordhain) is across the line from the house's town
    assert_eq!(index().reverse(y, x)["address"]["village"], "Nordhain");
    assert_eq!(region(y, x).as_deref(), Some("AT-2"));
    // past the house's 100 m the locality answers
    assert_eq!(region(y + 0.002, x).as_deref(), Some("AT-1"));
    // Ohnecode's parents stop at the country, so its neighbour Mitcode names the region
    assert_eq!(index().reverse(0.0, 40.0)["address"]["village"], "Ohnecode");
    assert_eq!(region(0.0, 40.0).as_deref(), Some("AT-1"));
    // 51 km from the nearest locality, another region's 274 km away: it answers; between two
    // regions' localities it does not
    assert_eq!(region(-20.46, 100.0).as_deref(), Some("AT-2"));
    assert_eq!(region(-19.0, 100.0), None);
    // and no farther than 150 km
    assert_eq!(region(-23.0, 100.0), None);
}

#[test]
fn resolve_region_answers_the_polygon_that_holds_the_point() {
    let region = |lat: f64, lon: f64| {
        index().reverse_region(lat, lon)["address"]["ISO3166-2-lvl4"]
            .as_str()
            .map(String::from)
    };
    // Grenzdorf, across the border in Delta, is the nearest town
    let grenzdorf = place("at-grenzdorf");
    assert_eq!(region(0.0, 60.45).as_deref(), Some("AT-3"));
    assert_eq!(region(0.0, 60.55).as_deref(), Some("AT-4"));
    assert_eq!(region(0.0, grenzdorf.lon).as_deref(), Some("AT-4"));
    // and ReverseGeocode names a town of the point's own region, though farther
    assert_eq!(
        index().reverse(0.0, 60.45)["address"]["village"],
        "Gammadorf"
    );
    assert_eq!(
        index().reverse(0.0, 60.55)["address"]["village"],
        "Grenzdorf"
    );
    // offshore, in the territorial sea only
    assert_eq!(region(0.0, 59.55).as_deref(), Some("AT-3"));
    // Liechtenstein has no regions: Delta's Randdorf is nearer than Vaduz, but is in Austria
    assert_eq!(region(0.0, 61.52), None);
    assert_eq!(index().reverse(0.0, 61.52)["address"]["village"], "Vaduz");
}

#[test]
fn a_nearer_foreign_settlement_cannot_take_a_border_house() {
    let found = index().suggest("Uferweg 7, Eastufer", 5, Some("AT"), None, false);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].country_code, "at");
    assert_eq!(found[0].kind, "address");
    let (x, y) = house(street("Uferweg"), "7");
    let reverse = index().reverse_search(y, x, 100.0, 1);
    assert_eq!(reverse[0].1["address"]["country_code"], "at");
    assert_eq!(reverse[0].1["address"]["ISO3166-2-lvl4"], "AT-5");
}

#[test]
fn a_place_region_parent_agrees_with_its_containing_region() {
    let found = index().suggest("Falkenstadt", 5, Some("AT"), None, false);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].display_name.contains("Epsilon"),
        "{}",
        found[0].display_name
    );
    let p = place("at-falkenstadt");
    assert_eq!(
        index().reverse_region(p.lat, p.lon)["address"]["ISO3166-2-lvl4"],
        "AT-5"
    );
}

#[test]
fn an_explicit_region_parent_beats_an_inconsistent_child_region_column() {
    let city = place("us-il-bayport");
    assert_eq!(
        index().reverse(city.lat, city.lon)["address"]["ISO3166-2-lvl4"],
        "US-IL"
    );
}

#[test]
fn a_county_cannot_override_the_containing_region_of_a_house() {
    let parent = index()
        .region_places()
        .find(|(code, _)| *code == "AT-4")
        .unwrap()
        .1;
    let hit = |number| opengeocoding::index::Hit::Street {
        doc: tantivy::DocAddress::new(0, 0),
        sid: 0,
        place: parent,
        name: "Border Road".into(),
        x: 60.45,
        y: 0.0,
        number,
        postcode: None,
        city: None,
        postal_town: None,
        cc: "at".into(),
    };
    let house = index().render(&hit(Some("1".into())), true);
    assert_eq!(house["address"]["ISO3166-2-lvl4"], "AT-3");
    let road = index().render(&hit(None), true);
    assert_eq!(road["address"]["ISO3166-2-lvl4"], "AT-4");
}

#[test]
fn a_county_with_an_iso_code_adds_it_below_its_region_and_is_listed() {
    let colmar = place("fr-colmar");
    let address = &index().reverse(colmar.lat, colmar.lon)["address"];
    assert_eq!(address["ISO3166-2-lvl4"], "FR-IDF");
    assert_eq!(address["ISO3166-2-lvl6"], "FR-68");
    // a place outside the county has no second code
    let paris = place("fr-paris");
    let address = &index().reverse(paris.lat, paris.lon)["address"];
    assert_eq!(address["ISO3166-2-lvl4"], "FR-IDF");
    assert!(address.get("ISO3166-2-lvl6").is_none());
    let county = index()
        .region_places()
        .find(|(code, _)| *code == "FR-68")
        .unwrap()
        .1;
    assert_eq!(index().parent_region_code(county), Some("FR-IDF"));
    // the code names the county, as a search for it does
    let found = index().search("fr, FR-68");
    assert_eq!(
        index().render(&found[0], true)["address"]["county"],
        "Haut-Rhin"
    );
    let mut listed: Vec<_> = index()
        .region_places()
        .map(|(code, _)| code)
        .filter(|code| code.starts_with("FR-"))
        .collect();
    listed.sort();
    assert_eq!(listed, ["FR-68", "FR-972", "FR-IDF", "FR-WF"]);
}

#[test]
fn a_region_inside_a_territory_with_its_own_code_keeps_the_region_code() {
    let town = place("wf-lagoonport");
    let address = &index().reverse(town.lat, town.lon)["address"];
    assert_eq!(address["ISO3166-2-lvl4"], "WF-RF");
    let region = &index().reverse_region(town.lat, town.lon)["address"];
    assert_eq!(region["ISO3166-2-lvl4"], "WF-RF");
    for (query, code) in [("wf, WF-RF", "WF-RF"), ("fr, FR-WF", "FR-WF")] {
        let found = index().search(query);
        assert_eq!(
            index().render(&found[0], true)["address"]["ISO3166-2-lvl4"],
            code
        );
    }
}

enum Want {
    Abstain,
    /// A point, within some metres, and whether the match is a good one.
    At((f64, f64), f64, bool),
    /// What a people filter reads: the country, the city (its city, town or village, "" for
    /// none), the ISO 3166-2 codes and whether the match is a good one.
    Named(&'static str, &'static str, &'static [&'static str], bool),
}

struct Case {
    query: &'static str,
    want: Want,
    /// Why the case is known to fail; it must keep failing until the label is removed.
    known_failure: &'static str,
}

fn town(id: &str, good: bool) -> Want {
    let p = place(id);
    Want::At((p.lon, p.lat), 1000.0, good)
}

fn at_house(name: &str, n: &str) -> Want {
    Want::At(house(street(name), n), 25.0, true)
}

fn case(query: &'static str, want: Want) -> Case {
    Case {
        query,
        want,
        known_failure: "",
    }
}

fn named(
    query: &'static str,
    cc: &'static str,
    city: &'static str,
    codes: &'static [&'static str],
    good: bool,
) -> Case {
    case(query, Want::Named(cc, city, codes, good))
}

/// Search cases of no one country; each country's are in its `world` file.
fn cases() -> Vec<Case> {
    let mut cases = vec![
        case("us-ga-paris", Want::Abstain),
        case("us-tx-severnaya-roshcha", Want::Abstain),
        case("de-nw-paris", Want::Abstain),
        case("de-tx-paris", Want::Abstain),
        case("us-zz-paris", Want::Abstain),
        case("us-tx-missing", Want::Abstain),
        case("at-1-roshcha", Want::Abstain),
        case("75460", Want::At((-95.5559, 33.66), 1000.0, true)),
    ];
    cases.extend(world::cases());
    cases
}

#[test]
fn osm_site_boundaries_do_not_become_house_points() {
    for (number, point) in [
        ("702", (140.02, 35.02)),
        ("703", (140.03, 35.02)),
        ("704", (140.04, 35.02)),
        ("707", (140.07, 35.02)),
        ("708", (140.08, 35.02)),
    ] {
        let query = format!("가람도 솔빛시 새봄면 배움길 {number}, South Korea");
        let found = index().suggest(&query, 5, None, None, false);
        assert_eq!(found.len(), 1, "{query}");
        assert_eq!(found[0].kind, "address");
        assert!(metres((found[0].x, found[0].y), point) < 5.);
        let reverse = index().reverse_search(point.1, point.0, 5., 1);
        assert_eq!(reverse[0].1["address"]["house_number"], number);
    }
    let postcodes = index().postcode_hits("54399", Some("kr"));
    assert_eq!(postcodes.len(), 1);
    let postcode = index().render(&postcodes[0], true);
    assert!(
        metres(
            (
                postcode["lon"].as_str().unwrap().parse().unwrap(),
                postcode["lat"].as_str().unwrap().parse().unwrap()
            ),
            (140.055, 35.02)
        ) < 5.
    );
    for number in ["705", "706"] {
        let query = format!("가람도 솔빛시 새봄면 배움길 {number}, South Korea");
        assert!(
            index()
                .suggest(&query, 5, None, None, false)
                .iter()
                .all(|s| s.kind == "street"),
            "{query}"
        );
    }
}

#[test]
fn source_unit_columns_keep_each_units_point_and_the_building_key() {
    let unit_street = street("Courtyard Lane");
    for number in ["1/47", "2/47", "3A/49B", "4/51-53"] {
        let query = format!("{number} Courtyard Lane, Harbourton");
        let found = index().suggest(&query, 5, Some("NZ"), None, false);
        assert_eq!(found.first().map(|s| s.kind), Some("address"), "{query}");
        assert!(
            metres((found[0].x, found[0].y), house(unit_street, number)) < 5.,
            "{query}"
        );
    }
    let found = index().suggest("47 Courtyard Lane, Harbourton", 5, Some("NZ"), None, false);
    assert_eq!(found[0].kind, "address");
    assert!(metres((found[0].x, found[0].y), house(unit_street, "47")) < 5.);
}

#[test]
fn a_town_only_the_houses_register_names_places_them() {
    let (road, town) = world::TOWN_CITY_ROAD;
    for query in [
        format!("5 {road}, {town}, New Zealand"),
        format!("5 {road}, Fernleigh, {town}, New Zealand"),
        format!("{road} 5, Fernleigh, {town}, New Zealand"),
    ] {
        let found = index().suggest(&query, 5, None, None, false);
        assert_eq!(found.first().map(|s| s.kind), Some("address"), "{query}");
        assert!(
            metres((found[0].x, found[0].y), house(street(road), "5")) < 5.,
            "{query}"
        );
    }
    for query in [
        format!("6 {road}, {town}, New Zealand"),
        format!("5 {road}, Westbay, New Zealand"),
    ] {
        let found = index().suggest(&query, 5, None, None, false);
        assert!(found.iter().all(|s| s.kind != "address"), "{query}");
    }
}

#[test]
fn a_houses_postal_town_is_scoped_and_keeps_its_settlement_and_county() {
    for (number, postcode, town) in [
        ("31", "ZZ1 1AA", Some("Posthaven")),
        ("32", "ZZ1 1AB", Some("Farhaven")),
        ("33", "ZZ1 1AC", None),
        ("34", "ZZ1 1AC", None),
        ("35", "", Some("Posthaven")),
        ("36", "", Some("Farhaven")),
    ] {
        let street = STREETS
            .iter()
            .find(|s| s.name == "Courier Road" && s.numbers.contains(&number))
            .unwrap();
        let (lon, lat) = house(street, number);
        let found = index().reverse_search(lat, lon, 5.0, 1);
        assert_eq!(found.len(), 1, "{number}");
        let address = &found[0].1["address"];
        assert_eq!(address["house_number"], number);
        assert_eq!(address["village"], "Oakmere");
        assert_eq!(address["county"], "Posthaven");
        assert_eq!(address["state"], "Mailshire");
        assert_eq!(address["postal_town"].as_str(), town);
        assert_eq!(
            address["postcode"].as_str().unwrap_or(""),
            postcode.replace(' ', "")
        );
    }
}

#[test]
fn an_address_range_places_a_number_on_its_block_and_side() {
    let (zip, street) = (world::us::RANGE_ZIP, world::us::RANGE_STREET);
    let (lon0, lat0) = world::us::RANGE_START;
    let (lat, lon) = index().us_range_point(zip, street, 51).unwrap();
    assert!(
        metres((lon, lat), (lon0 + 0.005, lat0)) < 20.0 && lat < lat0,
        "odd numbers are south of an eastbound block: {lat} {lon}"
    );
    assert!(index().us_range_point(zip, street, 50).unwrap().0 > lat0);
    assert!(index().us_range_point(zip, street, 101).is_none());
    assert!(index().us_range_point("75499", street, 51).is_none());
}

/// The native parser is loaded once per process, so this runs inside the one resolving test.
async fn an_address_range_answers_a_number_the_index_lacks_but_never_a_good_match(
    resolver: &Resolver,
) {
    let (lon0, lat0) = world::us::RANGE_START;
    let got = resolver
        .resolve("51 Ranking Lane, Paris, TX 75498")
        .await
        .unwrap();
    let details = got.address_details.as_option().unwrap();
    assert!(got.interpolated && !got.good_match, "{got:?}");
    assert_eq!(
        (details.house_number.as_str(), details.postcode.as_str()),
        ("51", "75498")
    );
    assert!(got.display_name.starts_with("51, Ranking Lane"), "{got:?}");
    let at = got.geo_coordinates.as_option().unwrap();
    assert!(
        metres((at.lon as f64, at.lat as f64), (lon0 + 0.005, lat0)) < 20.0,
        "{got:?}"
    );
    // a house the index has stays the index's, a number no range holds stays a street
    let got = resolver
        .resolve("7 Ranking Lane, Paris, TX 75498")
        .await
        .unwrap();
    assert!(got.good_match && !got.interpolated, "{got:?}");
    let got = resolver
        .resolve("500 Ranking Lane, Paris, TX 75498")
        .await
        .unwrap();
    assert!(!got.interpolated && !got.good_match, "{got:?}");
}

#[tokio::test]
#[ignore = "needs the libpostal models; run with --ignored"]
async fn resolve_follows_the_authored_facts() {
    let resolver = Resolver::open(dir()).unwrap();
    an_address_range_answers_a_number_the_index_lacks_but_never_a_good_match(&resolver).await;
    world::lv::check_search(&resolver).await;
    world::ae::check_search(&resolver).await;
    world::gl::check_search(&resolver).await;
    world::ie::check_search(&resolver).await;
    world::kr::check_short_provinces(&resolver).await;
    world::kr::check_licensing_search(&resolver).await;
    world::pf::check_search(&resolver).await;
    world::pl::check_search(&resolver).await;
    world::nc::check_search(&resolver).await;
    world::br::check_repaired_houses(&resolver).await;
    world::ca::check_search(&resolver).await;
    world::us::check_search(&resolver).await;
    world::id::check_admin_search(&resolver).await;
    // a Japanese town, district or road and its number, in either order
    for (road, number, query) in [
        ("朝日町伊勢宮", "472-2", "朝日町伊勢宮 472-2, 松江市, Japan"),
        (
            "朝日町伊勢宮",
            "472-2",
            "472-2 朝日町伊勢宮, 松江市, 島根県, Japan",
        ),
        ("Koyodai", "258-2", "Koyodai 258-2, Matsue, Japan"),
        ("Koyodai", "258-2", "258-2 Koyodai, 松江市, Japan"),
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.country_code, "jp", "{query}: {got:?}");
        assert_eq!(details.house_number, number, "{query}: {got:?}");
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(
            metres((at.lon as f64, at.lat as f64), house(street(road), number)) < 5.0,
            "{query}: {got:?}"
        );
    }
    for query in [
        "朝日町伊勢宮 999, 松江市, Japan",
        "朝日町伊勢宮 472-2, 松江市, France",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(!got.good_match, "{query}: {got:?}");
    }
    for (number, query) in [
        ("86B 18", "AC 43 S # 86B-18, Bogotá, Colombia"),
        ("86B 18", "Avenida Calle 43 S # 86B-18, Bogotá, Colombia"),
        ("86B 18", "Avenida Calle 43 S 86B 18, Bogotá, Colombia"),
        ("54D 35 S", "AC 43 S # 54D-35 S, Bogotá, Colombia"),
        ("9C 18 E", "CL 22BIS S # 9C-18 E, Bogotá, Colombia"),
        ("9C 18 E", "Calle 22BIS S 9C-18 E, Bogotá, Colombia"),
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let at = got.geo_coordinates.as_option().unwrap();
        let road = STREETS
            .iter()
            .find(|s| s.cc == "CO" && s.numbers.contains(&number))
            .unwrap();
        assert!(
            metres((at.lon as f64, at.lat as f64), house(road, number)) < 5.0,
            "{query}: {got:?}"
        );
    }
    for query in [
        "AC 43 S # 86B-19, Bogotá, Colombia",
        "AC 44 S # 86B-18, Bogotá, Colombia",
        "CL 22BIS S # 9C-19 E, Bogotá, Colombia",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(!got.good_match, "{query}: {got:?}");
    }
    for query in [
        "D-112 Shastri Nagar, 342003, India",
        "Shastri Nagar D-112, 342003, India",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(
            details.house_number.to_lowercase(),
            "d-112",
            "{query}: {got:?}"
        );
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (at.lon as f64, at.lat as f64),
                house(street("Shastri Nagar"), "D-112")
            ) < 5.0,
            "{query}: {got:?}"
        );
    }
    for query in [
        "Shiv Vihar Plot No.14, 342011, India",
        "Plot No.14 Shiv Vihar, Jodhpur, 342011, India",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, "plot no.14", "{query}: {got:?}");
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (at.lon as f64, at.lat as f64),
                house(street("Shiv Vihar"), "Plot No.14")
            ) < 5.0,
            "{query}: {got:?}"
        );
    }
    let query = "A254 Gulistan e Johar Block 11, Karachi, Pakistan";
    let got = resolver.resolve(query).await.unwrap();
    assert!(got.good_match, "{query}: {got:?}");
    let at = got.geo_coordinates.as_option().unwrap();
    assert!(
        metres(
            (at.lon as f64, at.lat as f64),
            house(street("Gulistan e Johar Block 11"), "A254")
        ) < 5.0,
        "{query}: {got:?}"
    );
    for query in [
        "5 شارع الكنيسه, مركز منفلوط, اسيوط, 71621, Egypt",
        "شارع الكنيسه 5, مركز منفلوط, اسيوط, 71621, Egypt",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, "5", "{query}: {got:?}");
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (at.lon as f64, at.lat as f64),
                house(street("شارع الكنيسه"), "5")
            ) < 5.0,
            "{query}: {got:?}"
        );
    }
    for query in [
        "A254 Gulistan e Johar Block 11, Sindh, Pakistan",
        "Shastri Nagar Plot No.15, 342003, India",
        "Shiv Vihar Plot No.14, 342003, India",
        "Shastri Nagar D-113, 342003, India",
        "Shastri Nagar D-112, 342099, India",
        "Shastri Nagar D-112, Delhi, India",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(
            got.address_details
                .as_option()
                .is_none_or(|d| d.house_number.is_empty()),
            "{query}: {got:?}"
        );
    }
    for query in [
        "511 林森路二段, 虎尾鎮, 雲林縣, Taiwan",
        "林森路二段 511, 虎尾鎮, 雲林縣, Taiwan",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, "511", "{query}: {got:?}");
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (at.lon as f64, at.lat as f64),
                house(street("林森路二段"), "511")
            ) < 5.0,
            "{query}: {got:?}"
        );
    }
    for number in ["12", "12a", "12 1/2"] {
        for unit in ["100", "A", "BSMT", "UPPR", "APT"] {
            let query = format!("{unit}-{number} Maple Scope Road, Delhi, ON N4B 1A1, Canada");
            let found = resolver.resolve(&query).await.unwrap();
            assert!(found.good_match, "{query}: {found:?}");
            let details = found.address_details.as_option().unwrap();
            assert_eq!(details.country_code, "ca");
            assert_eq!(details.postcode, "N4B 1A1");
            assert_eq!(
                opengeocoding::index::schema::number_key(&details.house_number),
                opengeocoding::index::schema::number_key(number)
            );
            let point = found.geo_coordinates.as_option().unwrap();
            assert!(
                metres(
                    (point.lon as f64, point.lat as f64),
                    house(street("Maple Scope Road"), number)
                ) < 2.,
                "{query}: {found:?}"
            );
        }
    }
    // a venue's number is no house on a street that only starts with the town's name
    let venue = resolver
        .resolve("Grand Hotel 3, Wattleford, QLD, 4740, Australia")
        .await
        .unwrap();
    assert!(
        venue
            .address_details
            .as_option()
            .is_none_or(|d| d.house_number.is_empty()),
        "{venue:?}"
    );
    let literal = resolver
        .resolve("20-24 Maple Scope Road, Delhi, ON N4B 1A1, Canada")
        .await
        .unwrap();
    assert!(literal.good_match, "{literal:?}");
    assert_eq!(
        literal.address_details.as_option().unwrap().house_number,
        "20-24"
    );
    for (query, number) in [
        ("870 6e Rue Ouest, Harbour ON, QC G1A 0A3, Canada", "870"),
        ("55A 6e Rue Ouest, Harbour ON, QC G1A 0A3, Canada", "55.0 A"),
        (
            "29 1/2 6e Rue O, Harbour ON, QC G1A 0A3, Canada",
            "29.0 1/2",
        ),
    ] {
        let found = resolver.resolve(query).await.unwrap();
        assert!(found.good_match, "{query}: {found:?}");
        let point = found.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (point.lon as f64, point.lat as f64),
                house(street("6e Rue O"), number)
            ) < 2.,
            "{query}: {found:?}"
        );
    }
    for query in [
        "1-999 Maple Scope Road, Delhi, ON N4B 1A1, Canada",
        "APT-999 Maple Scope Road, Delhi, ON N4B 1A1, Canada",
        "1-12 Maple Scope Road, Delhi, ON M5T 0A8, Canada",
        "1-12 Missing Road, Delhi, ON N4B 1A1, Canada",
    ] {
        let found = resolver.resolve(query).await.unwrap();
        assert!(!found.good_match, "{query}: {found:?}");
    }
    for (road, number, stored) in [
        ("明光路三段389巷6弄", "11", "明光路3段389巷6弄"),
        ("明光路3段389巷6弄", "11之2", "明光路3段389巷6弄"),
        ("市民大道五段", "131", "市民大道五段"),
        ("市民大道五段", "7", "市民大道五段"),
    ] {
        let want = house(street(stored), number);
        let fullwidth = |text: &str| {
            text.chars()
                .map(|c| {
                    if c.is_ascii_digit() {
                        char::from_u32(c as u32 + 0xfee0).unwrap()
                    } else {
                        c
                    }
                })
                .collect::<String>()
        };
        for (road, number) in [
            (road.to_owned(), number.to_owned()),
            (fullwidth(road), fullwidth(number)),
        ] {
            for floor in ["", "三樓", "7樓", "地下二樓"] {
                let query = format!("青山市光華區{road}{number}號{floor}, Taiwan");
                let got = resolver.resolve(&query).await.unwrap();
                let point = got.geo_coordinates.as_option().unwrap();
                let details = got.address_details.as_option().unwrap();
                assert!(got.good_match, "{query}: {got:?}");
                assert_eq!(details.country_code, "tw", "{query}");
                assert_eq!(
                    details.house_number,
                    opengeocoding::index::schema::number_key(&number),
                    "{query}"
                );
                assert!(
                    metres((point.lon as f64, point.lat as f64), want) < 5.,
                    "{query}: {got:?}"
                );
            }
        }
    }
    for query in [
        "光華社區明光路999號三樓, Taiwan",
        "青山市光華區市民大道五段999號三樓, Taiwan",
        "青山市光華區明光路三段389巷6弄999號三樓, Taiwan",
        "青山市光華區明光路三段389巷6弄11之9號三樓, Taiwan",
        "青山市光華區明光路四段389巷6弄11號三樓, Taiwan",
        "青山市光華區明光路三段388巷6弄11號三樓, Taiwan",
        "青山市光華區明光路三段389巷5弄11號三樓, Taiwan",
        "碧海市光華區明光路三段389巷6弄11號三樓, Taiwan",
        "青山市未知區明光路三段389巷6弄11號三樓, Taiwan",
        "青山市光華區明光路三段389巷6弄11號三樓, France",
        "青山市光華區明光路三段389巷6弄11號三樓, Alpha, Taiwan",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(!got.good_match, "{query}: {got:?}");
        assert!(
            got.address_details.as_option().is_none_or(|d| {
                d.house_number.is_empty()
                    && (!d.city.is_empty() || !d.state.is_empty() || d.country.is_empty())
            }),
            "{query}: {got:?}"
        );
    }
    for query in ["Taiwan", "臺灣", "Taiwan, Taiwan"] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{query}: {got:?}");
        let point = got.geo_coordinates.as_option().unwrap();
        assert!(metres((point.lon as f64, point.lat as f64), (125.0, 20.0)) < 5.);
    }
    for number in ["1/47", "2/47", "3A/49B", "4/51-53"] {
        let query = format!("{number} Courtyard Lane, Kōwhai Bay, Harbourton, New Zealand");
        let found = resolver.resolve(&query).await.unwrap();
        assert!(found.good_match, "{query}: {found:?}");
        assert_eq!(
            found.address_details.as_option().unwrap().house_number,
            number.to_lowercase()
        );
        let point = found.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (point.lon as f64, point.lat as f64),
                house(street("Courtyard Lane"), number)
            ) < 5.,
            "{query}: {found:?}"
        );
    }
    for number in ["3/47", "4/51", "4/53"] {
        let query = format!("{number} Courtyard Lane, Kōwhai Bay, Harbourton, New Zealand");
        let found = resolver.resolve(&query).await.unwrap();
        assert!(!found.good_match, "{query}: {found:?}");
    }
    for road in ["Orchard Road", "Orchard Rd", "East Orchard Road"] {
        let expected = if road == "Orchard Rd" {
            "Orchard Road"
        } else {
            road
        };
        for number in ["5a", "10-12", "2/19"] {
            let query = format!("{number} {road}, Harbourton, New Zealand");
            let found = resolver.resolve(&query).await.unwrap();
            let details = found.address_details.as_option().unwrap();
            assert!(found.good_match, "{query}: {found:?}");
            assert_eq!(details.road, expected, "{query}: {found:?}");
            assert_eq!(details.house_number, number, "{query}: {found:?}");
            let point = found.geo_coordinates.as_option().unwrap();
            assert!(
                metres(
                    (point.lon as f64, point.lat as f64),
                    house(street(expected), number)
                ) < 5.,
                "{query}: {found:?}"
            );
        }
    }
    for number in ["99", "3/19", "99b", "20-22"] {
        let query = format!("{number} Orchard Road, Harbourton, New Zealand");
        let found = resolver.resolve(&query).await.unwrap();
        assert!(!found.good_match, "{query}: {found:?}");
        let details = found.address_details.as_option().unwrap();
        assert_eq!(details.road, "Orchard Road", "{query}: {found:?}");
        assert!(details.house_number.is_empty(), "{query}: {found:?}");
    }
    for suburb in ["Kōwhai Bay", "Kowhai Bay"] {
        for number in ["5a", "10-12", "2/19"] {
            let query = format!("{number} Orchard Road, {suburb}, Harbourton, New Zealand");
            let parsed = resolver.parse(&query).await.unwrap();
            assert_eq!(parsed["road"], "orchard road", "{query}: {parsed:?}");
            assert_eq!(parsed["city"], "harbourton", "{query}: {parsed:?}");
            assert_eq!(
                parsed["suburb"],
                suburb.to_lowercase(),
                "{query}: {parsed:?}"
            );
            let found = resolver.resolve(&query).await.unwrap();
            assert!(found.good_match, "{query}: {found:?}");
            let details = found.address_details.as_option().unwrap();
            assert_eq!(details.country_code, "nz", "{query}: {found:?}");
            assert_eq!(details.town, "Harbourton", "{query}: {found:?}");
            assert_eq!(details.house_number, number, "{query}: {found:?}");
            let point = found.geo_coordinates.as_option().unwrap();
            assert!(
                metres(
                    (point.lon as f64, point.lat as f64),
                    house(street("Orchard Road"), number)
                ) < 5.,
                "{query}: {found:?}"
            );
        }
    }
    let found = resolver
        .resolve("5a Orchard Road, Fern Bay, Harbourton, New Zealand")
        .await
        .unwrap();
    assert!(found.good_match, "{found:?}");
    let point = found.geo_coordinates.as_option().unwrap();
    assert!(
        metres((point.lon as f64, point.lat as f64), (170.15, -40.0)) < 5.,
        "{found:?}"
    );
    // a town only the register names, the suburb before it, and a number after the road
    let (road, town) = world::TOWN_CITY_ROAD;
    for (number, query) in [
        ("5", format!("5 {road}, {town}, New Zealand")),
        ("7b", format!("7B {road}, Fernleigh, {town}, New Zealand")),
        ("5", format!("{road} 5, Fernleigh, {town}, New Zealand")),
        ("5", format!("{road} 5, {town}, New Zealand")),
        ("5a", "Orchard Road 5a, Harbourton, New Zealand".to_string()),
    ] {
        let found = resolver.resolve(&query).await.unwrap();
        assert!(found.good_match, "{query}: {found:?}");
        let details = found.address_details.as_option().unwrap();
        assert_eq!(details.house_number, number, "{query}: {found:?}");
        let road = if query.contains(road) {
            road
        } else {
            "Orchard Road"
        };
        let point = found.geo_coordinates.as_option().unwrap();
        assert!(
            metres(
                (point.lon as f64, point.lat as f64),
                house(street(road), number)
            ) < 5.,
            "{query}: {found:?}"
        );
    }
    for query in [
        format!("6 {road}, {town}, New Zealand"),
        format!("5 {road}, Westbay, New Zealand"),
        format!("5 {road}, Kōwhai Bay, {town}, New Zealand"),
        format!("5 {road}, Fernleigh, Westbay, New Zealand"),
        format!("{road} 5, Kōwhai Bay, {town}, New Zealand"),
        format!("{road} 6, Fernleigh, {town}, New Zealand"),
    ] {
        let found = resolver.resolve(&query).await.unwrap();
        assert!(!found.good_match, "{query}: {found:?}");
    }
    for query in [
        "99 Orchard Road, Kōwhai Bay, Harbourton, New Zealand",
        "3/19 Orchard Road, Kōwhai Bay, Harbourton, New Zealand",
        "5a Orchard Road, Missing Bay, Harbourton, New Zealand",
        "5a Orchard Road, Kōwhai Bay, Eastport, New Zealand",
        "5a Orchard Road, Kōwhai Bay, Harbourton, Australia",
        "5a Orchard Road, Kōwhai Bay, Harbourton, NZ-AUK, New Zealand",
    ] {
        let found = resolver.resolve(query).await.unwrap();
        assert!(!found.good_match, "{query}: {found:?}");
    }
    for (number, precise) in [
        ("702", true),
        ("703", true),
        ("704", true),
        ("705", false),
        ("706", false),
        ("707", true),
        ("708", true),
    ] {
        let query = format!("가람도 솔빛시 새봄면 배움길 {number}, South Korea");
        let found = resolver.resolve(&query).await.unwrap();
        assert_eq!(found.good_match, precise, "{query}: {found:?}");
        assert_eq!(
            found.address_details.as_option().unwrap().house_number,
            if precise { number } else { "" }
        );
    }
    for (province, number, lon) in [
        ("가람도", "13-34", 140.0),
        ("가람도", "290", 140.0001),
        ("나래도", "13-34", 142.0),
    ] {
        let query = format!("{province} 솔빛시 새봄면 새로12길 {number}, South Korea");
        let found = resolver.resolve(&query).await.unwrap();
        assert!(found.good_match, "{query}: {found:?}");
        assert_eq!(
            found.address_details.as_option().unwrap().house_number,
            number
        );
        let point = found.geo_coordinates.as_option().unwrap();
        assert!(
            metres((point.lon as f64, point.lat as f64), (lon, 35.)) < 5.,
            "{query}"
        );
    }
    for query in [
        "가람도 솔빛시 새봄면 새로12길 999, South Korea",
        "가람도 솔빛시 새봄면 새로12길 99, South Korea",
        "가람도 솔빛시 새봄면 새로12길 13-34, Japan",
        "가람도 없는시 새봄면 새로12길 13-34, South Korea",
    ] {
        let found = resolver.resolve(query).await.unwrap();
        assert!(!found.good_match, "{query}: {found:?}");
    }
    let region = resolver.resolve("Garam, South Korea").await.unwrap();
    assert!(region.good_match);
    assert_eq!(
        region.address_details.as_option().unwrap().region_codes[0].code,
        "KR-41"
    );
    let ambiguous = resolver
        .resolve("가람도 솔빛시 새봄면 새로12길 17, South Korea")
        .await
        .unwrap();
    assert!(!ambiguous.good_match);
    assert!(
        ambiguous
            .address_details
            .as_option()
            .is_none_or(|d| d.house_number.is_empty())
    );
    for (number, query) in [
        ("31", "31 Courier Road, Posthaven, United Kingdom"),
        ("35", "35 Courier Road, Posthaven, United Kingdom"),
        ("31", "31 Courier Road, Mailshire, United Kingdom"),
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(got.good_match, "{got:?}");
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, number);
        assert_eq!(details.village, "Oakmere");
        assert_eq!(details.county, "Posthaven");
        assert_eq!(details.state, "Mailshire");
    }
    let got = resolver
        .resolve("61 Quay Road, Harbor City, United Kingdom")
        .await
        .unwrap();
    let details = got.address_details.as_option().unwrap();
    assert_eq!(details.house_number, "61", "{got:?}");
    assert_eq!(details.village, "Dockward", "{got:?}");
    assert_eq!(details.state, "Harbor City", "{got:?}");
    assert!(details.postcode.is_empty(), "{got:?}");
    assert!(got.good_match, "{got:?}");
    let point = got.geo_coordinates.as_option().unwrap();
    assert!(metres((point.lon as f64, point.lat as f64), (35.001, 12.0)) < 5.);
    for postcode in ["6799", "6781"] {
        let query = format!("Dispatchveien 51, {postcode} Postalvik, Norway");
        let got = resolver.resolve(&query).await.unwrap();
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, "51", "{query}: {got:?}");
        assert_eq!(details.postcode, "6780", "{query}: {got:?}");
        assert_eq!(details.village, "Birchlet", "{query}: {got:?}");
        assert_eq!(details.county, "Postalvik", "{query}: {got:?}");
        assert!(!got.good_match, "{query}: {got:?}");
        let point = got.geo_coordinates.as_option().unwrap();
        assert!(metres((point.lon as f64, point.lat as f64), (18.001, 62.0)) < 5.);
    }
    for query in [
        "61 Quay Road, Harbor City, France",
        "61 Quay Road, Harbor City, England, United Kingdom",
        "61 Quay Road, ZZ2 2AA Harbor City, United Kingdom",
        "Dispatchveien 51, 6782 Postalvik, Norway",
        "Dispatchveien 51, 6791 Postalvik, Norway",
        "Dispatchveien 99, 6799 Postalvik, Norway",
        "Dispatchveien 51, 6799 Postalvik, France",
        "Dispatchveien 51, 6799 Postalvik, Sweden",
        "Dispatchveien 51, 6799 Postalvik, Vestland, Norway",
        "Twin Road 51, 6799 Postalvik, Norway",
        "7 Acacia Straat, 9992 Veldhaven, South Africa",
        "7 Acacia Straat, 9991 Veldhaven, France",
        "9 Acacia Straat, 9991 Veldhaven, South Africa",
        "25 Ulstr., 50668 Köln, Germany",
        "25 Ulstr., 50667 Köln, France",
        "99 Birkenstarsse, 50667 Köln, Germany",
        "24 Birkenstarsse, 50668 Köln, Germany",
        "24 Birkenstarsse, 50667 Köln, France",
        "32 Courier Road, Posthaven, United Kingdom",
        "36 Courier Road, Posthaven, United Kingdom",
        "33 Courier Road, Amber Reach, United Kingdom",
        "31 Courier Road, Posthaven, France",
        "31 Courier Road, Posthaven, Scotland, United Kingdom",
        "31 Courier Road, ZZ2 2AA Posthaven, United Kingdom",
        "999 Courier Road, Posthaven, United Kingdom",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(!got.good_match, "{query}: {got:?}");
        assert!(
            got.address_details
                .as_option()
                .is_none_or(|d| d.house_number.is_empty()),
            "{query}: {got:?}"
        );
    }
    for query in [
        "Северная Роща, Alpha, Austria",
        "Severnaya Roshcha, Alpha, Austria",
        "Severnaya Roshcha, Première, Austria",
        "Nordhain Village, Alpha, Austria",
    ] {
        let found = resolver.resolve(query).await.unwrap();
        let point = found.geo_coordinates.as_option().unwrap();
        assert!(
            metres((point.lon as f64, point.lat as f64), (30.0, 0.21)) < 5.,
            "{query}: {found:?}"
        );
        assert!(found.good_match, "{query}: {found:?}");
    }
    let partial = resolver.resolve("Roshcha, Alpha, Austria").await.unwrap();
    assert!(
        !partial.geo_coordinates.as_option().is_some_and(|point| {
            metres((point.lon as f64, point.lat as f64), (85.0, -10.0)) < 5.
        }),
        "{partial:?}"
    );
    let bare = resolver
        .resolve("Severnaya Roshcha, Austria")
        .await
        .unwrap();
    let point = bare.geo_coordinates.as_option().unwrap();
    assert!(metres((point.lon as f64, point.lat as f64), (80.0, -10.0)) < 5.);
    for query in [
        "Северная Роща, Beta, Austria",
        "Северная Роща Village, Beta, Austria",
        "Severnaya Roshcha, Alpha, France",
    ] {
        let found = resolver.resolve(query).await.unwrap();
        assert!(
            !found.geo_coordinates.as_option().is_some_and(|point| {
                metres((point.lon as f64, point.lat as f64), (30.0, 0.21)) < 5.
            }),
            "{query}: {found:?}"
        );
    }
    // A province made from its counties is found by name, as by its code, in its stated country.
    for (query, province) in [
        ("Leinster, Ireland", Some("IE-L")),
        ("Laighin, Ireland", Some("IE-L")),
        ("Leinster, France", None),
        ("Leinster", None),
    ] {
        let got = resolver.resolve(query).await.unwrap();
        let codes: Vec<_> = got
            .address_details
            .as_option()
            .map(|d| d.region_codes.iter().map(|c| c.code.as_str()).collect())
            .unwrap_or_default();
        assert_eq!(
            codes.contains(&"IE-L"),
            province.is_some(),
            "{query}: {got:?}"
        );
        if province.is_some() {
            assert!(got.good_match, "{query}: {got:?}");
            let at = got.geo_coordinates.as_option().unwrap();
            let county = place("ie-d");
            assert!(
                metres((at.lon as f64, at.lat as f64), (county.lon, county.lat)) < 1.0,
                "{query}: {got:?}"
            );
        }
    }
    // a district the parse can't place is still the district, in its state
    let district = resolver
        .resolve("North 24 Parganas, West Bengal, India")
        .await
        .unwrap();
    assert_eq!(
        district
            .address_details
            .as_option()
            .map(|d| d.county.as_str()),
        Some("North 24 Parganas"),
        "{district:?}"
    );
    let mut wrong = vec![];
    for case in cases() {
        let got = resolver.resolve(case.query).await.unwrap();
        let point = got
            .geo_coordinates
            .as_option()
            .map(|g| (g.lon as f64, g.lat as f64));
        let details = got.address_details.as_option();
        let named = details.map(|d| {
            let city = [&d.city, &d.town, &d.village]
                .into_iter()
                .find(|c| !c.is_empty())
                .map_or("", |c| c.as_str());
            let codes: Vec<String> = d
                .region_codes
                .iter()
                .map(|c| c.code.to_uppercase())
                .collect();
            (d.country_code.as_str(), city, codes)
        });
        let right = match (&case.want, point) {
            (Want::Abstain, p) => p.is_none() && !got.good_match,
            (Want::At(want, within, good), Some(p)) => {
                metres(p, *want) <= *within && got.good_match == *good
            }
            (Want::At(..), None) => false,
            (Want::Named(cc, city, codes, good), _) => named.as_ref().is_some_and(|(c, t, r)| {
                c == cc && t == city && r == codes && got.good_match == *good
            }),
        };
        let line = format!(
            "{:?}: {:?}, good_match {}, at {point:?}, named {named:?}",
            case.query, got.display_name, got.good_match
        );
        match (right, case.known_failure.is_empty()) {
            (false, true) => wrong.push(format!("wrong: {line}")),
            (true, false) => wrong.push(format!(
                "fixed, remove its known_failure ({}): {line}",
                case.known_failure
            )),
            _ => {}
        }
    }
    world::hk::check_bilingual_safeguards(&resolver).await;
    world::is::check_safeguards(&resolver).await;
    world::r#in::check_safeguards(&resolver).await;
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    for country in ["Netherlands", "NL"] {
        let query = format!("Meadowln. 4a, 1234 TJ Polderdam, {country}");
        let parsed = resolver.parse(&query).await.unwrap();
        assert_eq!(parsed["house_number"], "4a", "{parsed:?}");
        assert_eq!(parsed["road"], "meadowln.", "{parsed:?}");
        assert_eq!(parsed["postcode"], "1234 tj", "{parsed:?}");
        let got = resolver.resolve(&query).await.unwrap();
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.country_code, "nl", "{got:?}");
        assert_eq!(details.postcode, "1234 TJ", "{got:?}");
        assert_eq!(details.house_number, "4a", "{got:?}");
        assert!(got.good_match, "{got:?}");
    }
    let separate_country = resolver
        .parse("Meadowln. 4a, 1234, TJ, Polderdam, Netherlands")
        .await
        .unwrap();
    assert_eq!(separate_country["postcode"], "1234", "{separate_country:?}");
    for query in ["7 Uferweg, 5555 Eastufer, Austria", "Falkenstadt, Austria"] {
        let got = resolver.resolve(query).await.unwrap();
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.country_code, "at", "{query}: {got:?}");
        assert!(
            details.region_codes.iter().any(|r| r.code == "AT-5"),
            "{query}: {got:?}"
        );
        assert!(got.good_match, "{query}: {got:?}");
    }
    for (query, cc) in [
        ("7 Uferweg, Eastufer, Liechtenstein", "li"),
        ("Falkenstadt, Germany", "de"),
    ] {
        let got = resolver.resolve(query).await.unwrap();
        if let Some(details) = got.address_details.as_option() {
            assert_eq!(details.country_code, cc, "{query}: {got:?}");
            assert!(details.house_number.is_empty(), "{query}: {got:?}");
        }
        assert!(!got.good_match, "{query}: {got:?}");
    }
    for query in ["Texas, Haut-Rhin", "Île-de-France, Haut-Rhin, Germany"] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(
            got.address_details
                .as_option()
                .is_none_or(|d| d.county != "Haut-Rhin"),
            "{query}: {got:?}"
        );
    }
    for query in [
        "Askvn. 7, 1234 Fjordvik, Norway",
        "Elmvn. - North 7, 1234 Fjordvik, Norway",
        "Birchvn. - South 5B, 1234 Fjordvik, Norway",
        "Birchvn. - North 5B, Fjordvik, Sweden",
        "Birchvn. - North 99, 1234 Fjordvik, Norway",
        "Granvn. 5B, Norway",
        "Granvn. 99, 1234 Fjordvik, Norway",
        "2 R. de Rivoli, 75001 Paris, Germany",
        "Willowln. 4a, Polderdam, Norway",
    ] {
        let got = resolver.resolve(query).await.unwrap();
        assert!(
            got.address_details
                .as_option()
                .is_none_or(|d| d.house_number.is_empty()),
            "{query}: {got:?}"
        );
        assert!(!got.good_match, "{query}: {got:?}");
    }
    for (postcode, number, good) in [
        ("75461", "2", true),
        ("75461-1234", "2", true),
        ("75469", "2", false),
        ("75462", "2", false),
        ("75460", "", false),
    ] {
        let query = format!("2 Canal Street, {postcode} Paris, United States");
        let got = resolver.resolve(&query).await.unwrap();
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.country_code, "us", "{got:?}");
        assert_eq!(details.house_number, number, "{query}: {got:?}");
        assert_eq!(got.good_match, good, "{query}: {got:?}");
        if number.is_empty() {
            assert!(details.road.is_empty(), "{query}: {got:?}");
        } else {
            assert_eq!(details.postcode, "75461", "{query}: {got:?}");
            let street = STREETS
                .iter()
                .find(|s| s.name == "Canal Street" && s.numbers.contains(&number))
                .unwrap();
            let at = got.geo_coordinates.as_option().unwrap();
            assert!(
                metres((at.lon as f64, at.lat as f64), house(street, number)) < 5.0,
                "{query}: {got:?}"
            );
        }
    }
    // A postcode centred far from the house covers too much to contradict the house's own.
    for (postcode, good) in [("75466", true), ("75465", false)] {
        let query = format!("170 Levee Road, {postcode} Paris, United States");
        let got = resolver.resolve(&query).await.unwrap();
        let details = got.address_details.as_option().unwrap();
        assert_eq!(details.house_number, "170", "{query}: {got:?}");
        assert_eq!(details.postcode, "75466", "{query}: {got:?}");
        assert_eq!(got.good_match, good, "{query}: {got:?}");
        let street = STREETS.iter().find(|s| s.name == "Levee Road").unwrap();
        let at = got.geo_coordinates.as_option().unwrap();
        assert!(
            metres((at.lon as f64, at.lat as f64), house(street, "170")) < 5.0,
            "{query}: {got:?}"
        );
    }
}
