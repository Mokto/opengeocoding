# Provider evaluation guide

[Documentation](../README.md) · [Evaluation](README.md) · [Scorecard](../../SCORECARD.md)

Run commands from the repository root.

[Offline comparisons](#offline-competitor-comparisons) · [OSM engines](#nominatim-photon-and-pelias) · [Aggregate-only mode](#aggregate-only-evaluations)

## Offline competitor comparisons

[SCORECARD.md](../../SCORECARD.md) is the single aggregate comparison record, including unresolved normalization and reproducibility limitations. Its corrected-adapter Google pass is complete, but the measurements remain provisional because some responses still lack required metadata or a supported native type.

`evaluate provider NAME` evaluates a competitor's first forward-geocoding result against the same corpus. Adapters live in `src/bin/evaluate/providers/{provider}.rs`; `providers/mod.rs` shares caching, request budgets, scoring and paired reports. It is **offline by default**: a cache miss fails before any network access. Use `--corpus FILE` or `--only REGEX` to select cases; otherwise it reads the gold suite, including registry-first samples. `evaluate mapbox` remains an alias for `evaluate provider mapbox`, with the same cache keys and paths.

| Provider | API | Credential environment variable | Offline-storage gate |
| --- | --- | --- | --- |
| `mapbox` | Geocoding v6 | `MAPBOX_ACCESS_TOKEN` | Always requests permanent geocoding |
| `google` | Google Geocoding v3 | `GOOGLE_MAPS_API_KEY` | Requires `--storage-authorized` |
| `here` | HERE Geocoding and Search v7 | `HERE_API_KEY` | Requires `--storage-authorized` |
| `tomtom` | TomTom Search v2 Geocode | `TOMTOM_API_KEY` | Requires `--storage-authorized` |
| `geoapify` | Geoapify Geocoding v1 | `GEOAPIFY_API_KEY` | Storage allowed with attribution |
| `opencage` | OpenCage Geocoding v1 | `OPENCAGE_API_KEY` | Storage allowed; retain data licences |
| `mapsco` | geocode.maps.co Search | `MAPSCO_API_KEY` | Result export allowed; retain OSM attribution and licence |
| `locationiq` | LocationIQ Search v1 | `LOCATIONIQ_ACCESS_TOKEN` | Requires `--storage-authorized`; plan-dependent retention |
| `geocodio` | Geocodio API v2 | `GEOCODIO_API_KEY` | Requires `--storage-authorized`; verify dataset terms |
| `arcgis` | Esri ArcGIS World Geocoding | `ARCGIS_API_KEY` | Requires `--storage-authorized`; always requests `forStorage=true` |
| `nominatim` | Nominatim Search (GeocodeJSON) | none; `NOMINATIM_URL` is required | Your own instance: ODbL, retain OpenStreetMap attribution |
| `photon` | Photon `/api` | none; `PHOTON_URL`, default `https://photon.komoot.io` | Public instance: fair use only; your own instance: ODbL |
| `pelias` | Pelias `/v1/search` | `PELIAS_API_KEY` (optional); `PELIAS_URL` is required | Your own instance, or the hosted plan's terms; retain data licences |

Mapbox [allows indefinite storage only for permanent geocoding](https://docs.mapbox.com/api/search/geocoding/#storing-geocoding-results). Its fetches always set `permanent=true`; the account needs a valid payment method or an enterprise contract permitting permanent geocoding. Caching avoids repeat charges, not the initial cost.

Other providers' storage rights are **not** inherited from Mapbox. [Google's standard policy restricts response storage](https://developers.google.com/maps/documentation/geocoding/policies); [HERE](https://www.here.com/terms/here-platform-terms) and [TomTom](https://developer.tomtom.com/terms-and-conditions) also have contract-specific restrictions. For these adapters, use `--storage-authorized` only after verifying that your applicable agreement permits retaining raw responses and normalized reports for this offline evaluation. The flag grants no rights, supplies no automatic expiry or deletion, and does not turn a temporary-cache allowance into permission for indefinite storage. Observe any retention deadline yourself. Confirm benchmarking and use terms too.

[Geoapify permits storage with attribution](https://www.geoapify.com/geocoding-api/) and [OpenCage permits retaining results](https://opencagedata.com/faq#caching); retain their source attributions and licences. [geocode.maps.co permits exporting and using results](https://geocode.maps.co/terms) subject to source-data licences; retain its OpenStreetMap attribution. Its adapter uses GeocodeJSON's address levels and explicit primary postcode tags, never inherited address components, to determine precision. LocationIQ retention depends on the plan or active subscription, so it is storage-gated. Geocodio is also conservatively gated pending review of the applicable dataset terms. ArcGIS always requests [stored geocoding](https://developers.arcgis.com/rest/geocode/find-address-candidates/#forstorage) (`forStorage=true`), which requires a token with the corresponding privilege and may consume credits.

Keep caches and reports private, under the ignored `eval-results/` directory or outside the checkout. Never commit provider responses or credentials. Provision the credential through your secret manager in the process environment, not a command-line argument or committed file:

```sh
# Inspect cache misses without a token or network access (fails on misses).
target/release/evaluate provider mapbox --cache eval-results/mapbox-cache --out eval-results/mapbox

# Fetch missing queries. Replace N with an approved request budget.
target/release/evaluate provider mapbox --cache eval-results/mapbox-cache --out eval-results/mapbox \
  --fetch --budget N

# Re-score offline against a saved local or competitor run directory or JSON snapshot.
target/release/evaluate provider mapbox --cache eval-results/mapbox-cache --out eval-results/mapbox \
  --compare eval-results/local-gold
```

For another adapter, replace `mapbox` in the command and paths; add `--storage-authorized` where the table requires it. A provider is never fetched automatically as part of another provider's run. A budget smaller than the missing-request count fails before sending any. Fetches are serialized at no more than five requests per second (one per second for OpenCage, LocationIQ and maps.co), without retries or redirects. Each HTTP 200 JSON response (including an empty result) and HTTP 422 response is checkpointed before scoring. OpenCage, Geoapify and maps.co HTTP 400 invalid-query responses are also cached and counted as errors, not empty geocodes; an empty query therefore does not stop collection of the other cases. Authentication, rate-limit and server failures stop the fetch. LocationIQ HTTP 404 `Unable to geocode` responses are cached as empty results; 404s from other providers still stop the fetch. For a successful API response, missing country metadata, invalid coordinates and unsupported result types are recorded as per-case `invalid_response` errors; collection continues, never treating them as abstentions or inferring missing facts from the query. Provider API errors inside HTTP 200 still stop the run and are retained for diagnosis, not scored as empty answers; after fixing the account or key, explicitly remove that failed cache entry before fetching again. A transport failure may already have been billed. A cache lock prevents concurrent fetches against the same directory; do not fetch into separate caches for the same experiment.

Cache keys include the exact query, provider endpoint and settings, never the credential or expected answer; different providers cannot share an entry. Raw responses, attribution and collection times are retained. Requests use English (`en-US` for TomTom; Geocodio uses its native language defaults), without country filters or proximity hints; Mapbox also uses `autocomplete=false` and `worldview=us`. Adapters request one result where supported and score only the first. Fixed settings and storage authorization are recorded in the manifest. Provider defaults can still bias answers; these are not optimized country-by-country configurations. Native result types determine granularity: a city is not promoted to a house because its context has an address. Google administrative short names and HERE state abbreviations are not assumed to be ISO 3166-2 codes. Google locality handling includes postal towns and all five sublocality levels; explicit political colloquial areas without a more specific native type are conservatively region-level. A malformed country short name can be resolved from the explicit native country name using the existing reference aliases, never from the query or expectation; genuinely missing country metadata remains an error. OpenCage `postal_city` results are localities, not postcode matches; `subregion` results remain at administrative-region precision. Mapbox secondary addresses are evaluated at building level, not for unit correctness. Geocodio is a regional provider and its native API defaults to the US, not worldwide search; compare relevant-country subsets separately. Its `place` accuracy type conflates ZIP and city centroids and is conservatively scored at locality level. Nearest-rooftop Geocodio matches and out-of-range ArcGIS street addresses are not credited as exact house matches.

`report.md` includes outcomes by cohort, expected country and holdout. `--compare` re-scores both sides against the current corpus, ignoring `goodMatch`; native confidence scores are not equated with it. The paired table counts both-pass, baseline-only, competitor-only and neither-pass cases, and lists different failure classes. Service-specific error-contract cases are excluded. Known-failure labels do not turn failures into passes. No latency comparison is made from cached responses. The curated corpus remains diagnostic, not an unbiased accuracy estimate: many cases were selected from index inputs, and registry expectations can share upstream sources with providers. Adapter tests use made-up responses; they establish neither live interoperability nor competitive accuracy.

### Nominatim, Photon and Pelias

The three engines OpenStreetMap users run themselves are scored by the same code as the hosted providers. They have no vendor API of their own: the adapter's base URL comes from the environment and is part of the cache key, so one cache never mixes instances. `nominatim` shares geocode.maps.co's GeocodeJSON normalizer, since maps.co serves Nominatim. `photon` reads `type` (`house`, `street`, `locality`, `district`, `city`, `county`, `state`, `country`) and an `osm_value` of `postcode`; results of type `other` (points of interest without an address) are `invalid_response` errors, as for the other adapters. `pelias` reads `layer` (`address` and `venue` at house level, then `street`, `locality`, `localadmin`, `borough`, `neighbourhood`, `county`, `region`, `postalcode`, `country`); `coarse` and other unknown layers are errors. Its country comes from `country_code`, else from the alpha-3 `country_a`.

```sh
NOMINATIM_URL=http://localhost:8080  target/release/evaluate provider nominatim --cache eval-results/nominatim-cache --out eval-results/nominatim --corpus FILE --fetch --budget N
PHOTON_URL=http://localhost:2322     target/release/evaluate provider photon   --cache eval-results/photon-cache   --out eval-results/photon   --corpus FILE --fetch --budget N
PELIAS_URL=http://localhost:4000     target/release/evaluate provider pelias   --cache eval-results/pelias-cache   --out eval-results/pelias   --corpus FILE --fetch --budget N
```

- **`nominatim.openstreetmap.org` is refused unless `NOMINATIM_ALLOW_PUBLIC=1`.** Its [usage policy](https://operations.osmfoundation.org/policies/nominatim/) allows at most one request per second, requires an identifying User-Agent (the evaluator sends `opengeocoding-eval/1.0 (+https://github.com/Mokto/opengeocoding)`), discourages bulk use and can withdraw access. With the opt-in the evaluator spaces requests at least 2 seconds apart, never retries, and caches every answer. The published run sent the 27,710-case corpus that way, which took about six days with restarts; the cache lets an interrupted run resume. Use your own instance for anything larger or more frequent.
- **Photon's public instance** (`photon.komoot.io`) asks for fair use and may throttle or ban extensive use. The adapter spaces requests one second apart. The published run sent all 27,710 cases at one request per second or slower (a week with restarts), and a rejected query (a URL as `q`) answered HTTP 403, which `photon` records as a failed case like an HTTP 400. Do not repeat that without the operator's agreement; use your own Photon index for repeats. `EVAL_MIN_INTERVAL_MS` raises the spacing of any provider.
- **Pelias** has no keyless public instance. Use your own instance (the project's [Docker setup](https://github.com/pelias/docker)), or a hosted one that takes `api_key`, such as Geocode Earth (14-day trial) or Stadia Maps. The Stadia free plan covers non-commercial use only, at 20 credits per search.
- **Same data for every engine.** A fair three-way comparison needs the same extent in every instance, the planet or the same extracts, and the same cases scored for every provider. Record the extent, the software version and the data's import date next to the results; the hosted instances report some of these (Photon `/status`: version and import date).
- **Defaults only.** The adapters send the query, `en`, and one result, as for every provider: no country filter, no focus point, no layer or source restriction, no structured search. Record any other setting you change in the scorecard next to the results, and do not tune it against this corpus.

Self-hosting is the setup the engines' own projects document; this repository does not run or ship them. Nominatim: [installation](https://nominatim.org/release-docs/latest/admin/Installation/) with a planet or [Geofabrik](https://download.geofabrik.de/) extract imported by `nominatim import`. Photon: the [published index](https://download1.graphhopper.com/public/) opened with the matching `photon-*.jar`. Pelias: `pelias compose` with the extent set in `pelias.json`. A planet import of any of them needs hundreds of gigabytes of disk and many hours.

[Pelias fuzzy tests](pelias-fuzzy-tests.md): what they cover and why they are not part of this corpus.

### Reverse geocoding

`--reverse` asks each adapter for the address at every case's expected point instead of geocoding its query; cases qualify as for the gold suite's ReverseGeocode check (one expected place, locality or finer), and cases sharing a point share one request. `evaluate provider opengeocoding --reverse --rpc URL` caches a running OpenGeocoding service's ReverseGeocode answers the same way, so every service is scored by one binary from one kind of cache. Caching, budgets, storage gating and failure handling are as for forward requests; Nominatim's `Unable to geocode` (LocationIQ, maps.co) is an empty answer. Each case gets two classes: the gold suite's reverse check (country, ISO 3166-2 codes and, among the answer's places, a locality's English name or one of a registry house's `places`; the house itself is left to the forward rules, and the 25 m offset check is not asked), kept on the record's `reverse`, and the forward rules applied to the answer (distance to the point within the case's radius, level, house number and postcode), its `class`. An answer finer than the case's place is never too fine, and missing region codes are not held against it, as in forward scoring. The report has no paired comparison; pair results offline by case id. Mapbox reverse requests are permanent, as forward ones. Geocodio is US-only by default; give it a US/Canada corpus.

```sh
target/release/evaluate provider geoapify --reverse --cache eval-results/geoapify-reverse-cache \
  --out eval-results/geoapify-reverse --fetch --budget N
```

### Aggregate-only evaluations

`--aggregate-only` makes one forward request per scored case and retains only aggregate outcome counts, paired pass counts, cohort/holdout and US/Canada groups, request accounting and reproducibility metadata. It never reads or writes a response cache, raw or normalized provider responses, per-case outcomes, coordinates, address summaries or response diagnostics. The output contains `aggregate.json`, `report.md` and an empty lock file, not `results.jsonl`. It requires `--fetch --budget N` and rejects `--cache` and `--storage-authorized`. Use a new output directory.

```sh
target/release/evaluate provider google --aggregate-only --fetch --budget N \
  --corpus cases.jsonl --out eval-results/google-aggregate --compare eval-results/local-gold
```

There are no automatic retries. `--resume` continues from aggregate checkpoints without repeating completed cases; keep the same binary, corpus, filter, baseline and total request budget. Attempts are checkpointed before network access. An interrupted in-flight request remains counted against the budget and may be repeated on explicit resume. Authentication and quota failures stop the run. Google HTTP 400 and `INVALID_REQUEST` responses count as query errors, not empty results. Aggregate-only mode discards declared HTTP query-error bodies without requiring JSON, so an HTML rejection of malformed input does not stop collection. Normalization failures count as adapter errors without retaining response details. Google failures also have fixed, whitelisted aggregate categories (for example, missing country or unsupported type); arbitrary diagnostic text is never retained. Cases without geographic expectations and service-specific error-contract cases are excluded.

No provider responses remain for offline inspection or re-scoring. This option minimizes retained data; it does **not** establish that benchmarking, aggregate retention or publication is permitted under the applicable provider agreement. Review those terms separately, including Google's applicable EEA or non-EEA terms. Never use provider answers as gold labels or to train the service.
