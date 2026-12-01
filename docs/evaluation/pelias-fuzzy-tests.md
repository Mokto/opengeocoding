# Pelias fuzzy tests as a corpus source

[Documentation](../README.md) · [Evaluation](README.md) · [Providers](providers.md)

Checked on 1 December 2026. Nothing from these repositories is imported into this corpus.

## What it is

[`pelias/fuzzy-tester`](https://github.com/pelias/fuzzy-tester) is only the runner (MIT, Node 22 or later). The test cases live in two other repositories:

| Repository | Tests | Content |
| --- | ---: | --- |
| [`pelias/acceptance-tests`](https://github.com/pelias/acceptance-tests) | 847 (534 search, 182 autocomplete, 64 structured, 53 reverse, 10 place, 4 nearby) | Curated regressions, mostly US and Europe, many with `boundary.*` or `focus.*` hints |
| [`pelias/fuzzy-tests`](https://github.com/pelias/fuzzy-tests) `test_cases` | 8,182 search | Hand-picked addresses, cities, schools, post offices, transit stops, embassies |
| `pelias/fuzzy-tests` `big_test_cases` | 106,904 search | Florida food-inspection addresses and names, North American cities |

## Can we run it against another endpoint?

Yes, for Pelias-shaped APIs only. `fuzzy-tester -e NAME` reads the endpoint and optional `api_key` or header from `pelias.json` (`acceptance-tests.endpoints` and `credentials`), and `-r` caps requests per second. It sends Pelias parameters (`text`, `size`, `boundary.*`, `focus.*`, `layers`, `sources`) to `/v1/search`, `/v1/autocomplete`, `/v1/reverse` and others, and reads Pelias GeoJSON. Nominatim, Photon and this service's gRPC API do not answer that shape, so it cannot score them.

## Format

Each file is a suite (`name`, `priorityThresh`, `distanceThresh`, optional `normalizers`) holding tests: `in` (the API parameters), `expected.properties` (Pelias response properties to match, such as `layer`, `housenumber`, `street`, `name`, `country_a`, `region_a`, `match_type`) and sometimes `expected.coordinates` with a distance threshold (500 m by default). A test passes when a matching result is among the top `priorityThresh` (often 5, not the first result).

## Why it is not corpus material

- **Expectations are largely Pelias's own output.** Many tests assert Pelias labels and fields (`layer`, `match_type: interpolated`, `accuracy`, region and county names as Pelias writes them). 5,836 of the 8,182 `test_cases` have coordinates, but the repositories do not say where they come from. This project's rule is that expected answers come only from official registries, never from another geocoder's output. These expectations cannot be shown to meet it.
- **Different scoring.** Top-N within a distance, or a property match, against our first-result, level, country and region rules.
- **Hints.** About 5 % of the search tests carry boundary or focus parameters, which the scorecard never sends.
- **Coverage.** Almost all of it is the United States and a few European cities; the registries here already cover those countries, 40 of them at house level.
- **Licence.** Both test repositories declare MIT in `package.json` but ship no LICENSE file and GitHub reports none. The runner itself has a LICENSE file (MIT). Without a licence file we would not copy their data into this repository.

It is usable as a Pelias-only regression suite against a Pelias instance. It is not a neutral source for comparing engines. The `florida_food_inspections` suites come from a public food-inspection dataset (`riordan/what-is-geocode`); if the US corpus needs more Florida coverage, sample the underlying official addresses from a registry with a licence, not these files.
