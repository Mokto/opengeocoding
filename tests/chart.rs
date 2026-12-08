//! The chart names indexes by the builder hash it pins, and the build Job refuses an image whose
//! builder differs, so a builder change must update `manifests/values.yaml` in the same commit.
#[test]
fn chart_pins_this_builder() {
    let values = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/manifests/values.yaml"
    ))
    .unwrap();
    let pinned = values
        .lines()
        .find_map(|l| l.trim().strip_prefix("builderHash: "))
        .expect("index.builderHash in manifests/values.yaml")
        .trim_matches('"');
    assert_eq!(
        pinned,
        env!("BUILDER_HASH"),
        "the index builder changed: set index.builderHash in manifests/values.yaml to {} \
         (`build_index hash`), which makes the chart build a new index",
        env!("BUILDER_HASH")
    );
}

#[test]
fn chart_reads_new_caledonian_addresses_not_only_landmarks() {
    let (addresses, landmarks) = include_str!("../manifests/values.yaml")
        .split_once("    osm:\n")
        .unwrap()
        .1
        .split_once("    osmLandmarks:\n")
        .unwrap();
    let has_extract = |list: &str| list.lines().any(|line| line.trim() == "- new-caledonia");
    assert!(has_extract(addresses));
    assert!(!has_extract(landmarks));
}

#[test]
fn docker_dependency_stubs_cover_shared_builder_inputs() {
    let patterns = include_str!("../Dockerfile")
        .split_once("case \"$f\" in")
        .unwrap()
        .1
        .split_once(") body=''")
        .unwrap()
        .0;
    for path in include_str!("../build.rs")
        .lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\","))
        .filter(|path| path.starts_with("src/index/"))
    {
        assert!(
            patterns.contains(path),
            "missing Docker dependency stub: {path}"
        );
    }
}

#[test]
fn chart_enables_brazil_cnefe() {
    assert!(
        include_str!("../manifests/values.yaml")
            .lines()
            .any(|line| line == "    brazilCnefe: true")
    );
}

/// The index reads DENUE's establishments up to the month the Mexico corpus starts sampling them.
#[test]
fn chart_reads_denue_only_before_the_corpus_sample() {
    let values = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/manifests/values.yaml"
    ))
    .unwrap();
    let before = values
        .split_once("    denue:\n")
        .and_then(|(_, rest)| rest.lines().next()?.trim().strip_prefix("before: "))
        .expect("index.sources.denue.before in manifests/values.yaml")
        .trim_matches('"');
    assert_eq!(before, opengeocoding::eval::DENUE_SAMPLED_FROM);
}

/// libpostal has no runtime data-dir setting (`rustpostal` calls plain `libpostal_setup`), so
/// every `--models` the chart passes must be the `--datadir` the Dockerfile compiles in, plus
/// `/libpostal`; the build Job's Verify step loads the models from there.
#[test]
fn chart_models_are_where_libpostal_reads() {
    let read =
        |p: &str| std::fs::read_to_string(format!("{}/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let dockerfile = read("Dockerfile");
    let datadir = dockerfile
        .split_whitespace()
        .find_map(|w| w.strip_prefix("--datadir="))
        .expect("libpostal --datadir in the Dockerfile");
    let expected = format!("- {datadir}/libpostal");
    let chart = read("manifests/templates/_workloads.tpl");
    let lines: Vec<&str> = chart.lines().map(str::trim).collect();
    let models: Vec<&str> = lines
        .windows(2)
        .filter(|w| w[0] == "- --models")
        .map(|w| w[1])
        .collect();
    assert!(!models.is_empty(), "no --models in the chart");
    for m in models {
        assert_eq!(
            m, expected,
            "--models must be libpostal's compiled-in data dir"
        );
    }
}
