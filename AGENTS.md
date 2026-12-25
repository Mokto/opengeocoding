# Agent instructions

## Scope and approach

This is a standalone public Rust geolocation service. Read `README.md` before changing behavior or deployment assumptions.

- Prefer the standard library and existing dependencies. Keep changes small; avoid speculative abstractions and unrelated cleanup.
- Comments explain hidden constraints, not what the code does.
- Add registry sources in `src/bin/evaluate/registry/`: declare the adapter module and catalogue entry in `mod.rs`, then keep source-specific sampling, preparation and metadata in its module. CLI flags/help and gold generation use that catalogue; do not add country branches to `main.rs` or `gold.rs`. Put country instructions in `docs/evaluation/registry/<cc>.md` and attribution in `tests/registry/<cc>.NOTICE`, not shared README/NOTICE inventories.
- Put a rule that exists for one country's addresses (its numbering, registers, parse quirks, unit forms) in `src/index/country/<cc>.rs`, and one shared by a few countries in a file of their codes joined in alphabetical order (`cz_sk.rs`, `cn_tw.rs`); the pipeline (`parse.rs`, `street.rs`, `suggest/`, `matching.rs`, `resolver.rs`) calls it as `cc::function`. Language- or script-wide rules (Arabic number order, CJK suffixes, umlaut folding) and per-country tables (postcode shapes) stay in the shared code. Synthetic places, streets, search cases and country-only tests go in `tests/synthetic/world/<cc>.rs`.
- Never include credentials, private endpoints, internal tickets, proprietary overrides or private checkout dependencies in source, documentation, commits or pull requests.
- Do not claim production accuracy, throughput or interoperability from compilation or unit tests alone. Keep known limitations visible.

## Repository map

- `docs/README.md`: technical entry point; `guides/` holds setup and usage, `evaluation/` correctness and curation evidence, `performance/` measurements and benchmarks, and `notes/` implementation investigations. Registry preparation helpers live in `tests/registry/`, not `docs/`.
- `.pi/extensions/gold-wait/`: project-local pi `wait_for_gold` tool and `/gold-loop PR_URL` command; waits for current-head gold quality and speed and guides the fix/validate/push/recheck loop. Reports stay in ignored `.pi/reports/gold/`. Check it with `node --experimental-strip-types --test .pi/extensions/gold-wait/gold.test.ts`.

- `src/matching.rs`: normalization, country/region corroboration and candidate selection.
- `src/resolver.rs`: parsing, index lookups, candidate formatting and fallback ordering.
- `src/index/`: the in-process lookup over a `build_index` output (`mod.rs`: `Index`, opening and fast fields), and the analyzer, schema and house-number format shared with the builder (`canon.rs`, `schema.rs`). Lookups are split by concern: `parse.rs` (the shared libpostal `Parser` and comma/street alignment), `place.rs` (places and regions), `street.rs` (street candidates for a parsed address), `postcode.rs`, `house.rs` (house-number FST reads), `search.rs` (`search`, `address` and rendering), `nearby.rs` (the reverse lookups), `stated.rs` (an address read part by part when the parse of the whole finds no street, and the check against the region stated), `collect.rs` (importance-ranked collection) and `fuzzy.rs` (one-edit matching); unit tests are in `tests.rs`.
- `src/index/country/`: rules of one country's (`<cc>.rs`) or a few countries' (`cz_sk.rs`) addresses, for the parser, street and house lookups, suggestions, matching and resolver fallbacks.
- `src/index/locality.rs`: the startup-built grid of locality points behind `Index::reverse` (not part of the index files, so it does not change the builder hash).
- `src/index/reverse.rs`: `reverse.bin`, the street-by-grid-cell file `ReverseGeocode` reads (the builder writes it after the final segment merge, from per-shard spills of `schema.rs`'s number pass); houses themselves stay in the number FSTs. It also holds `streets.bin`, the streets' simplified lines by grid cell, which `ReverseGeocode` reads when no house is in range (spilled by the segment pass, written next to `reverse.bin`).
- `src/index/area.rs`: `areas.bin`, the simplified county, region, dependency and country polygons `ResolveRegion` answers from (and `ReverseGeocode`'s locality fallback keeps to); the builder writes it from Overture's territorial `division_area` rows. Points no polygon with a region code holds fall back to the nearest-point rule in `Index::reverse_region`.
- `src/index/suggest/`: `SuggestAddress` completion (`place.rs`, `street.rs` for streets and houses, `postcode.rs`, `landmark.rs`) of a half-typed place, street, house or postcode, with one-edit typos, later words of a big place's name and an optional `focus`; reads the term dictionary and a name FST built at startup, never libpostal.
- `src/index/landmark.rs`: the separately memory-mapped `landmarks.tsv` and `landmarks.fst`, read only when a `SuggestAddress` request sets `include_landmarks`; landmarks follow the places named by the text and never displace them.
- `src/regions.rs`: the regions and region map derived from the index at startup.
- `src/service.rs`, `src/main.rs`, `src/metrics.rs`: RPCs, process lifecycle and observability.
- `proto/opengeocoding-v1.proto`, `build.rs`: the single wire contract and build-time generation.
- `data/`, `src/bin/update_reference.rs`: public reference data and its generator. `src/bin/update_history.rs` generates `data/historical_memberships.tsv` and `data/historical_sources.json` (dated memberships from official datasets, read by `src/index/history.rs`); see `docs/notes/historical-memberships.md`.
- `tests/matching.rs`, `tests/rpc.rs`: regression tests and the model-backed RPC integration test (ignored by default).
- `src/bin/benchmark.rs`, `src/bin/notices.rs`: SearchAddress benchmark across running services and third-party notice generation.
- `src/bin/build_index/`: experimental offline Overture-to-Tantivy index builder (polygon assignment, street merging, house-number FSTs; `sources.rs` reads OSM and OpenAddresses; `landmarks.rs` writes `landmarks.tsv` from the OSM extracts, `--osm-landmarks` ones included), plus `job`/`pull`/`hash` subcommands (`job.rs`): fetching and mirroring sources (`fetch.rs`) and publishing and pulling sealed directories in any S3-compatible store (`store.rs`). The service loads its output read-only from `INDEX_DIR`.
- `manifests/`: the Helm chart (the leader Deployment and its ConfigMap, which holds the rendered build Job and serving Deployment with a `pull` init container); `tests/chart.rs` checks that it pins this code's builder hash.
- `src/bin/leader/`: the in-cluster controller that creates the build Job when the store lacks the index and applies the serving Deployment once it is sealed; stateless, with a Lease for election. It includes `build_index/store.rs` by path and needs the bucket to exist.
- `src/bin/evaluate/`, `src/eval.rs`: geographic-correctness evaluator (scoring of SearchAddress and SuggestAddress, runs, reports, snapshots, gold builder) and the TSV/hold-out helpers it shares with external samplers.
- `tests/synthetic/`: a made-up world (`world/`: each country's places, streets, search cases and country-only tests in `<cc>.rs`, the parquet writer and shared features in `mod.rs`) written as Overture parquet and built by the real `build_index`; `main.rs` checks suggestions, reverse lookups and, with the libpostal models (`-- --ignored`, run in CI), SearchAddress against facts authored in `world/`, never this service's answers. Its libpostal test and the others hang when run in one process (`--include-ignored`); run them as two commands, as CI does. Add a case there for logic that needs no real data; a case that fails today carries a `known_failure` label and must keep failing until it is fixed.
- `tests/suggest.rs`, `tests/suggest.gold.tsv`: `SuggestAddress` golden cases (public facts, never this service's answers) and a typed-prefix latency run; both need `INDEX_DIR` and are ignored by default.
- `tests/gold.seeds.jsonl`, `tests/gold.jsonl`: curated gold case list and the corpus generated from it.
- `tests/gold.towns.seeds.jsonl`, `tests/gold.towns.jsonl`, `tests/towns/`: town-level Wikidata cases for the countries the address corpora leave out; seeds from `tests/towns/sample-towns.py`, corpus from `build-gold --seeds ... --out ...`, never hand-edited.
- `tests/gold.gleif.seeds.jsonl`, `tests/gold.gleif.jsonl`, `tests/gold.gleif.labels.jsonl`, `tests/gleif/`: GLEIF registered-office addresses checked at town level against the Wikidata settlement their city names, for countries without a registry corpus; seeds from `tests/gleif/sample-gleif.py` (a pinned Golden Copy zip, recorded in `tests/gleif/manifest.json`), corpus from `build-gold`, never hand-edited.
- `tests/gold.people.seeds.jsonl`, `tests/gold.people.jsonl`: people-profile and job-posting place strings ("City, Region, Country", "Hong Kong S.A.R."); part of the gold suite, regenerated with `build-gold --seeds ... --out ...`, never hand-edited.
- `tests/gold.id-villages.seeds.jsonl`, `tests/gold.id-villages.jsonl`, `tests/id-villages/`: Indonesian villages (Wikidata, vetted against BPS's village table) written with their kecamatan, kabupaten and province; seeds from `tests/id-villages/sample-villages.py`, corpus from `build-gold --seeds ... --out ...`, never hand-edited.
- `tests/gold.id-districts.seeds.jsonl`, `tests/gold.id-districts.jsonl`: Indonesian districts (kecamatan, Wikidata, vetted against BPS's district table) written after their regency and province; seeds from `tests/id-villages/sample-districts.py`, corpus from `build-gold`, never hand-edited.
- `tests/gold.ro-places.seeds.jsonl`, `tests/gold.ro-places.jsonl`, `tests/ro-places/`: Romanian communes, towns and villages (Wikidata, vetted against INS's SIRUTA register and ANCPI's unit boundaries) written with their commune and county labels; seeds from `tests/ro-places/sample-places.py`, corpus from `build-gold`, never hand-edited.
- `tests/gold.landmarks.seeds.jsonl`, `tests/gold.landmarks.jsonl`: landmarks (Wikidata items) typed into `SuggestAddress` with `include_landmarks`; part of the gold suite, regenerated with `build-gold --seeds ... --out ...`, never hand-edited.
- `tests/registry/`, `src/bin/evaluate/registry/`: registry-first corpora (`*.seeds.jsonl`, `*.labels.jsonl`, generated `*.jsonl`, per-country `*.NOTICE`) and their source adapters. CLI registration, input flags, provenance and gold preparation come from the adapter catalogue. Regenerate with `evaluate sample-CC` and `build-gold` using the source's input flag, never hand-edit. `docs/evaluation/registry/` holds per-country preparation and limitations; `docs/evaluation/README.md` covers the evaluator.
- `benches/`: CodSpeed benchmark suites (divan) for the index analyzer, candidate matching and libpostal parsing, each run on a pull request only when its files change; `.github/workflows/codspeed.yml` runs them. Search, suggest and reverse speed is `evaluate`'s speed section (`gold-speed`), not a bench.
- `tests/addresses.tsv`, `tests/snapshots/addresses.tsv`: unscored real-address corpus and its accepted snapshot for change detection.
- `Dockerfile`, `.github/workflows/`: runtime packaging, CI and GHCR publishing.

## Compatibility and safety

- The protobuf package is `opengeocoding`; the service is `OpenGeocoding`. The Rust crate and service executable are `opengeocoding`. Messages, field numbers and types of `SearchAddress` and `ResolveRegion` are unchanged from the earlier `geolocation.Geolocation` and `nominatim_geolocation.NominatimGeolocation` services (`RefreshRegionMap` and `GetRegionMap` were removed, `ListRegions` added), whose paths `src/main.rs` rewrites to the canonical ones. Preserve the contract and both legacy RPC paths for benchmarking. Modify `proto/` and regenerate through Cargo; never edit generated files under `target/`.
- Preserve deliberate fallback ordering, country/region conflict guards, postcode-area compatibility, local-language candidate corroboration and `good_match` semantics (false for structured fallbacks and for a missing requested house number). Other-language names (`namedetails`) corroborate settlements, and regions only for bare place names; they never justify overriding a recognized stated country.
- Coordinates use protobuf float32, which is deliberate.
- Preserve both legacy RPC routes for benchmarking, but do not restore Nominatim backend configuration or fallback. One process parses, looks up and serves; do not reintroduce an internal HTTP hop or a separate index server. The service reads indexes and models from read-only paths and never downloads anything. Only the chart's init container downloads them, from the installer's own store, sealed and checked against `MANIFEST`; never from upstream at startup.
- Validate input at trust boundaries. Do not expose backend details in RPC errors.
- The service has no database: regions come from the index, fixed for the life of the process, and served by `ListRegions`. Do not reintroduce a database or any write at runtime. Region rows must stay what a search for `<cc>, <ISO 3166-2 code>` returns; check region changes with the evaluator.
- libpostal is native C behind `rustpostal`, not a pure-Rust parser. The resolver and the index share one `index::Parser`; keep parsing and index lookups off the async executor and libpostal calls serialized until native thread-safety testing supports widening concurrency. Set up libpostal once per process.
- The RPCs currently have no authentication. Do not present them as safe to expose publicly without an authenticated proxy or trusted network.

## Builds and checks

Host builds require Rust 1.99+, Buf and compiled libpostal. Nonstandard library paths may require `RUSTFLAGS="-L native=/path/to/lib"`.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
docker build --target checks .
docker build --target runtime -t opengeocoding .
```

- Leave a regression check for nontrivial logic. Run the relevant checks and report exactly what ran, including failures and unavailable prerequisites.
- Do not skip tests, weaken assertions or add retries to disguise failures. Revert ineffective fixes before trying another approach.
- Run `cargo test --test rpc -- --ignored --nocapture` with an index (`INDEX_DIR`) and provisioned models for parsing, RPC or lifecycle changes. Install `grpcurl` to exercise its gRPC checks; its known failure is documented in the README.
- Evaluator and corpus checks run in `cargo test` (also `target/release/evaluate check`). After changing scoring or expectations, re-score saved runs with `evaluate report RUN_DIR --rescore` and explain every changed class. For changes to parsing, matching, fallbacks, reference data or the backend, also run the smoke or gold suite on an agreed index (`--index`) and compare snapshots with `--compare`; see the README's Geographic evaluation section.
- Gate a matching, fallback or parsing change on the full index, not only on a hunch from sample queries. When it touches shared code paths broadly (several countries, the parser, generic fallbacks) or changes the builder hash, run the gold suite for the base commit and the change on the same local full index (`~/opengeocoding-index/out`) before pushing and diff them with `evaluate diff BASE CANDIDATE`. For a change scoped to one country or one corpus, run that corpus (`evaluate run --corpus tests/registry/<cc>.jsonl`) and the synthetic tests, and let CI's full comparison catch regressions elsewhere. Read every section of a diff: **Newly failing** and **Worse failure class** both fail the gate, and an abstain that becomes a near_miss or far_miss is a regression (a wrong answer is worse than none), however plausible it looks. The one exception is `Gate: PASS (N newly failing OpenStreetMap-panel locations, outweighed by M newly passing ...)`: at most 5 OSM-panel locations lost, each outweighed by 5 won, nothing else regressed. Investigate each of those losses anyway and explain it in the pull request description; do not add unrelated fixes to a pull request to buy such a trade. CI repeats the comparison on the full index and comments it, with the speed comparison, on the pull request: after each push, read both comments and fix every listed case before calling the change done; they can list cases your local run did not. Never draw speed conclusions from local runs, whose timings vary by tens of percent between runs of one binary; CI's gold-speed is the speed gate.
- Debugging a case the CI gold comment lists: check the pull request's state first (a merged branch is not continued; branch from `main`). Re-run just that case on your own index with `evaluate run --suite gold --index DIR --only REGEX --repeat 1 --out DIR`, once with the base's and once with the head's builder-hash index, and compare the answer's `goodMatch`, level and postcode as well as its coordinates. Each run's untrimmed report is the artifact `gold-<head>-<run>-<attempt>` (`gh run download RUN_ID -n NAME`); it has no per-case responses, because the cluster endpoint returns only the report. A case that fails in CI but passes locally on an index from the same builder points to different source snapshots, not to the code: say so in the pull request, and do not change matching or add a `known_failure` to turn the gate green. A case whose failure matches its recorded `known_failure` class and was only "new" because the base scored differently is base noise; verify that locally and say so.
- Push only once the local diff is clean, so each push costs one CI cycle, not several. When a change runs the gold gate, use the project-local `wait_for_gold` tool rather than shell polling. Read both quality and speed reports, fix and validate regressions, push, and wait again until both quality and measured speed pass. Stop only on a concrete blocker, a closed/merged PR or no safe progress; do not stop after pushing or claim pending/skipped checks passed. Missing artifacts, infrastructure errors and unmeasured speed are verification blockers, not passes.
- A change that alters the builder hash needs a new index: rebuild locally with `~/opengeocoding-index/build.sh`, run the gold diff on it and update `builder.hash.txt`, rather than waiting for CI to build it.
- Preserve amd64 and arm64 support. CI unit checks do not download models or establish model-backed accuracy.
- Performance claims require comparable measurements and accuracy checks; synthetic CPU timings are not request-latency guarantees.

## Local workstation resource limits

For builds, tests and evaluations on local developer machines only, run heavy jobs sequentially: parallel runs have made a workstation unresponsive.

- Set `CARGO_BUILD_JOBS=1`, `RAYON_NUM_THREADS=2`, `TOKIO_WORKER_THREADS=2` and `RUST_TEST_THREADS=1` per command; pass `--workers 1` to `evaluate run`.
- Use `nice -n 19` for heavy commands; on macOS, also use `taskpolicy -b`.
- Before an index build, check `pgrep -fl build_index` and wait if one is running. If a local wrapper overwrites thread settings, apply the limits in the child builder command after the wrapper's defaults.
- Keep these limits in local command invocations. Do not apply them to CI or production jobs, bake them into container images, or change application defaults or global shell configuration.

## Local test index

A world index built by this repository's builder is kept in `~/opengeocoding-index/out`, with `builder.hash.txt` holding the `build_index hash` it was built with and `build.sh` the exact build. Look there before building anything: if `build_index hash` equals `builder.hash.txt`, use `INDEX_DIR=~/opengeocoding-index/out` as it is. Rebuild (`~/opengeocoding-index/build.sh`, about 6 minutes and 20 GB of memory) only when the hash differs, and update `builder.hash.txt`. The service and `tests/suggest.rs` need no libpostal models beyond what the service itself loads.

- When you build another index (next to `out` or in `/tmp`) for a comparison, delete it, its `build-*.sh` and its builder binary once the comparison is recorded in the pull request; keep `out` and `out-*-last-known-good`, and delete only what your own session built. Each index takes about 16 GB, and leftover ones fill the disk within weeks.
- Before a build, check free space with `df -h ~`: a full disk makes `build_index` panic midway with `PoisonError`.
- Keep each worktree's own `target/`; do not symlink it to another checkout's. `evaluate` runs the `target/release/opengeocoding` of the checkout it was built from, so a shared `target/` makes it run another branch's binary.

## Evaluation corpora

- Expected answers in `tests/gold.jsonl` come only from licensed authoritative sources via `evaluate build-gold`. Curate cases in `tests/gold.seeds.jsonl`, regenerate, and review the corpus diff as a data update. Never derive or regenerate expectations from Nominatim, this service or another geocoder's responses, and never hand-edit `tests/gold.jsonl`.
- Nonempty responses, `goodMatch=true`, agreement with another implementation and stored production coordinates are not ground truth.
- Do not weaken expectations, drop cases or skip known failures to make a gate pass. `known_failure` labels record triaged, attributed baseline failures (backend, parser, matching or reference data). Remove one only after verifying a fix. Triage every new critical result before labelling it.
- Keep the held-out subset (stable location hash) out of tuning. Variants of one place share a `location` key and are not independent samples.
- `tests/addresses.tsv` may contain only the columns in `opengeocoding::eval::ADDRESS_COLUMNS` (query strings and their geography; `cargo test` enforces this). Never add source or provider names, coordinates, company names, domains, people or profile identifiers, or imprint and other likely home addresses. It is regenerated by a sampler kept outside this repository; do not hand-edit it or add the sampler, its internal queries or raw pools here.
- Address cases measure change, not accuracy. Keep snapshots as one TSV row per case with the manifest in a separate file, so a PR diff shows only changed answers. Replace `tests/snapshots/addresses.tsv` only after reviewing the diff, and say in the PR which changes were accepted and why. Do not regenerate the snapshot to silence drift.
- Other corpora with production metadata (earlier geocodes, source labels) and their runs stay private and out of this repository.
- Use the same consumer binary, models and reference data on both sides of a comparison. Confirm a zero-drift rerun before trusting a diff. Treat a code/configuration change and a data/import change as separate experiments.
- Do not add evaluator retries. Load testing needs an approved isolated backend.
- The grpcurl SearchAddress hang remains a known failure even if a run reports it passing; it reproduces on a fresh service.

## Licensing, data and models

- Project source is PolyForm Shield 1.0.0 (source-available, not OSI open source); earlier published versions also remain under FSL-1.1-ALv2. Keep dependencies compatible with distribution under it and retain their required notices.
- Transliteration uses BSD-3-Clause `deunicode`. Do not copy or export GPL Unidecode tables to restore old outputs. Transliteration changes require multilingual accuracy checks.
- CLDR and GeoNames data retain their separate licenses and attribution. Refresh `data/` through `cargo run --bin update_reference`; review dataset changes and provenance together. `iso3166_2` in `data/reference.json` is a curated list of ISO 3166-2 codes Overture's `region` column lacks; the generator refreshes only their Wikidata items, so add a code there (empty list) before expecting it. Changing the pinned Unicode version is a data update too.
- Gold-corpus sources (Wikidata, BAN, PDOK/BAG, US Census, ONSPD via postcodes.io) are attributed in `NOTICE`; update it when adding a source. Do not add Google Maps or other restricted geocoder output to any corpus.
- Regenerate `THIRD_PARTY_NOTICES.txt` with `cargo run --bin notices` after dependency changes. Do not edit generated data or notices by hand.
- Models are external, large and not bundled in the runtime image. Do not add automatic startup downloads from upstream or commit model files. The container expects read-only models at `/data/libpostal`; the build Job mirrors them into the store with libpostal's own `libpostal_data`.
- Any change under `src/bin/build_index/` other than `fetch.rs` and `store.rs`, to `src/index/{schema,canon,reverse,area,landmark}.rs` or to the tantivy or deunicode versions changes the builder hash: update `index.builderHash` in `manifests/values.yaml` (`build_index hash`) in the same commit. That names a new index, which deployed charts rebuild. Store layout and `MANIFEST`/`_COMPLETE` sealing are a compatibility surface for existing buckets.
- Keep the runtime Python-free and non-root (uid/gid 1000). Do not conflate a parser/model upgrade with unrelated service changes.

## Git and publishing

- Use feature branches and pull requests; never push directly to `main` or continue a branch whose PR has merged.
- Do not build stacked pull requests here, even where the shared instructions would propose a stack: put changes that depend on each other in one pull request, and split only changes that can each merge on their own off `main`. Every pull request's gold gate builds a full index for its builder hash and compares against `main`, queued for the cluster's two slots, so a stack waits hours per layer and its upper layers measure the lower ones again.
- Open pull requests as ready for review by default. Create a draft only when the user explicitly asks for one; pending CI or validation is not a reason to make a PR a draft. Report outstanding checks in the PR description instead.
- Keep public PR descriptions accurate after every push and free of internal references.
- Pin GitHub Actions and reusable workflows by commit SHA. Keep publishing credentials out of pull-request jobs.
- Only `v*` tag pushes trigger checked, multi-platform image publishing to `ghcr.io/mokto/opengeocoding`; the tag also updates `latest`. release-please creates the tags when its Release PR is merged; commit titles must be conventional (`feat:`, `fix:`, `perf:`, `!`) to cause a release. The Helm chart is published to `oci://ghcr.io/mokto/charts` after the image, pinned to it.
- Do not merge, create release tags, publish crates or change package visibility without explicit authorization. GHCR publication already configured by this repository runs automatically on `v*` tags.
