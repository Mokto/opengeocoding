# Spain

[Evaluation guide](../README.md) · [Source notice](../../../tests/registry/es.NOTICE)

Source: the IGN/CNIG **CartoCiudad address collection** through the official IDEE OGC API Features service. These are original harmonized source features, not the output of an address-text geocoder. Each source row identifies its originating authority and modification date. Reuse is under CC BY 4.0 and IGN's geographic-information conditions; retain attribution to IGN/CNIG and the originating providers. The exporter excludes postal-code properties because the relationship between the general address-data license and Correos's visualization-only postcode terms was not conclusively established. Postcodes are neither queried nor scored here.

## Capture and reproduction

```sh
python3 -u tests/registry/export-cartociudad-addresses.py --out SOURCE/cartociudad-2026-10-19 --seed es-2026-10
target/release/evaluate sample-es --cartociudad SOURCE/cartociudad-2026-10-19/cartociudad.json --seed es-2026-10 --out tests/registry/es.seeds.jsonl
target/release/evaluate build-gold --seeds tests/registry/es.seeds.jsonl --out tests/registry/es.jsonl --cartociudad SOURCE/cartociudad-2026-10-19/cartociudad.json
```

CNIG provincial bulk downloads currently require reCAPTCHA authorization. The anonymous official OGC feature endpoint is used instead. The official WFS province inventory supplies the frame, including the autonomous cities and the source's non-province territory category. For each populated province, take three seeded, contiguous, ID-ordered windows of up to 128 original features, deduplicating overlaps. Verify the province filter, returned/matched counts, unique IDs, point geometries and exclusion of postal-code fields. Re-fetch every selected window at the end and require identical features and population counts. These checks detect selected-window drift, not arbitrary changes elsewhere in the live register; this is not a transactional national snapshot. Keep raw responses, request URLs, metadata, license and checksums outside git, and start a new dated capture if a checkpoint changed. The final normalized snapshot is immutable.

This **clustered candidate frame is not a uniform national address sample**. Adjacent source IDs share roads, places and provider history. The adapter subsequently balances province and pattern classes, choosing at most five different municipality/street pairs per pool. It does not infer nationwide accuracy or adequate coverage of every language/rural-address family.

## Eligibility and variants

- Only positive integer address numbers with empty/alphabetic extensions and nonempty road, municipality, province and provider are used. Unknown/negative sentinel numbers, no-number forms such as s/n, decimal kilometre values and ambiguous extension codes are excluded, not converted into houses. The IGR-Redes de Transporte provider is excluded to avoid treating kilometre markers as numbered houses. Comprehensive kilometre/no-number validation needs its own source-resolution expectations.
- The source number and extension remain one complete house number. Full source road and municipality spellings are preserved. Where the municipality explicitly publishes slash-separated alternatives, each form is also queried; no machine-translated names are invented. CALLE/C/, AVENIDA/Av. and CARRETERA/Ctra. are derived conventional query variants, not additional registry records. This does not validate a comprehensive regional street-alias inventory.
- A differing source address area is retained alongside its municipality, rather than guessed to be a postal town. Pattern classes are suffix, area, other-road-type and plain. The other-road-type class includes CAMINO, LUGAR, ALDEA, BARRIO, DISEMINADO and CARRETERA prefixes; these are lexical proxies, **not verified rural labels**.
- A location key hashes province, municipality, address area, road and complete number. For duplicates choose the lowest feature ID; exclude a whole group if another point is more than 150 m from that selected point. Selection occurs before any service query. All query variants share the stable hold-out group.
- GeoJSON is OGC:CRS84 (longitude, latitude); expectations use latitude, longitude. Source point precision/quality is not surveyed entrance/rooftop accuracy. A 150 m radius checks proximity to the published address point. Shared cadastral/CartoCiudad ancestry with index inputs limits independence; human review remains pending.

SearchAddress checks country, house level, complete number, point proximity and goodMatch; SuggestAddress checks country/type/point among the first five. ReverseGeocode checks **country only**; ResolveRegion is unscored. These checks do not validate units, apartment coordinates, reverse building identity or all postal qualifiers.

## Validation

The 2026-10-19 capture has **19,968 original feature rows** from 156 windows across 52 populated province/city queries; the official inventory's extra non-province category has no matches. The summed province-query population is 15,618,730, while a separate unfiltered official API count is 15,619,055: **325 records are outside this province-name match frame**, for a reason not verified. They are not silently counted as sampled coverage. Retain the separate national-count-audit.json alongside the capture (SHA256 1bd58889c7e858d4ea6ef6267215f12c702a8127603ba8553239a0dc3c3541ba). It is an additional audit response, not part of the normalized snapshot's receipts. The snapshot's populations map records the actual per-province frame.

The normalized cartociudad.json is 12,080,379 bytes, SHA256 2f65fa1a621d1c302eb7b192dc417d50c6d300a92807d93962e1825a660b75d7. Acquisition timed out once; it resumed from the original checkpoints and all 156 selected windows were subsequently re-fetched unchanged, including their population counts. No failed window was omitted. The adapter finds 19,374 eligible groups, excludes zero conflicting-point groups, and selects **910 locations, 1,544 queries and 186 held-out locations**, with cases from all 52 populated province/city names. Seeds and corpus reproduce byte-for-byte from the saved snapshot and labels.

Local SearchAddress results:

| Pattern class | Locations | Queries | Passes |
|---|---:|---:|---:|
| Plain | 251 | 447 | 432 |
| Suffix | 257 | 452 | 0 |
| Address area | 229 | 397 | 220 |
| Other road type | 173 | 248 | 226 |

Overall, 878/1,544 pass; 508 are too coarse, 53 are near misses, 94 abstain, three have a goodMatch mismatch and eight are far misses. **Every suffix query fails**; streets are often found, but suffix-house coverage versus parsing/lookup causes has not been isolated for the entire class. SuggestAddress passes 659/1,544 full-string checks. All 1,544 ReverseGeocode country checks pass; they do not validate the building. Native forms, derived abbreviations and official municipal-name alternatives account for 910, 578 and 56 queries respectively.

### Critical baseline attribution

The first standalone run failed its absolute gate on eight far misses at four locations. Each keeps its original point, 150 m tolerance, house number, goodMatch requirement and failing class. The per-query labels in es.labels.jsonl record observed baseline defects; they are not passes or a resolver fix. Rescoring against those labels changed zero classes.

- Two Llívia-area houses in municipality/province Lleida (four queries) fall back to the other Llívia about 143 km away. The raw original queries have no candidate. The native parse makes Llívia the city and Lleida the state/district. A non-held-out DELS PARTIDORS 2 municipality-only control finds the correct indexed house, proving that dropping the published area would conceal a hierarchy failure. No extra held-out GREALO variants were probed or tuned. The returned namesake also claims Lleida ancestry, although a separate official CartoCiudad record for municipality Llívia near that returned point places it in Girona; the origin of this returned-ancestry defect is not isolated.
- LES ILLES BALEARS 3 in area La Granja, Tarragona (two queries) already has the correct source-point house as raw top-1. Matching rejects it and falls back to La Granja in Segovia, 439 km away. The non-held-out municipality-only control finds the source house; it is diagnostic evidence, not a replacement expectation.
- MAYOR 30 in area Aldehuela, Teruel (two queries) falls back to Aldehuela in Segovia, 263 km away. Its native parse collapses repeated Teruel qualifiers into state_district. The original raw house is already a near miss; the municipality-only control identifies another Calle Mayor 30, not the source house. Correct-house coverage is not established, and removing the area would lose necessary disambiguation.

These are diagnostic results on the documented last-known-good local world index, builder 4fb1fd818b46b2f6 / fingerprint e6df26bed27b, not a successful current-builder rebuild. Existing curated CartoCiudad gold cases remain unchanged. This registry-first addition changes neither resolver/index behavior nor evaluator scoring. The documented fresh-service grpcurl SearchAddress hang remains a known failure despite these runs reporting it passing.

### Extensions and address areas

The suffix failures had one cause in the index: Overture's Spanish rows (`es/countrywide`) carry CartoCiudad's extension as `unit` (number 47, unit B), which the builder dropped, so 47B was keyed as 47. It now keys an alphabetic extension as part of the number (`47b`). The bare number stays a key for the building, ranked after the source's own house 47, so a house 47 keeps its own point instead of the middle of 47, 47A and 47B, and 47 with only 47A and 47B still answers.

Most address-area failures were the parse. libpostal fuses the area and the municipality into one town (`antoñana campezo`) or takes the area for the road (`road=pinedo`). With Spain stated and five parts, the street part is parsed alone, the area becomes a suburb and the municipality the town. Where the municipality has several same-named streets holding the number, the house nearest the area's place answers, and none more than about 1.5 km from it. SuggestAddress skipped the same queries because it scoped streets to the area, which holds none of them; when that finds no house, the parts after the area scope the streets, if they name a town and the area names no place or one within 50 km of it (a named district elsewhere is not dropped); a named area also keeps only houses within 3 km of it.

On local world indexes built from the same sources (base builder `7ab597c193ca4bf7` and this change on it), same evaluator and models:

| Pattern class | Queries | SearchAddress base → head | SuggestAddress base → head |
|---|---:|---:|---:|
| Plain | 447 | 437 → 437 | 424 → 442 |
| Suffix | 452 | 160 → 422 | 133 → 432 |
| Address area | 397 | 237 → 368 | 2 → 375 (360 with the area checks) |
| Other road type | 248 | 241 → 242 | 244 → 245 |

Of the 77 SearchAddress failures left, 41 are too coarse (Balearic streets the index names in Catalan without the house, numbered polígonos), 18 near misses (one municipality's same-named streets where the index keeps two copies of a number per 0.1° cell and the area's house is a third, as Pinedo's Calle Real 7 in Valdegovía), the eight labelled far misses, five abstentions and five goodMatch mismatches. In the full gold suite no case fails that passed and no failure class worsens; the changes outside Spain are SuggestAddress passes from the same area rule (Egypt, Sierra Leone, Gabon and others).

Before the Danish addition, the full candidate run had 11,005 cases. It passes its absolute gate while all eight attributed Spanish far misses remain failures. Comparing it with the 8,939-case existing-suite baseline produces zero answer/scoring drift across all four RPCs, with no newly failing or worse-class cases; both new datasets' standalone classifications are unchanged in the full run. The local speed comparator passes, but the identical-binary head is 66–68% faster in total on a non-isolated, differently warmed host, so no speedup or request-latency claim follows. See [Denmark's validation](dk.md#validation) for the later three-country run and its failed, confounded local speed comparison. Check current-head CI quality and measured speed separately in the pull request.

Each case's `places`, the names ReverseGeocode's answer must include one of, are the address area and the municipality, each language of a bilingual name ("Alacant/Alicante") on its own.

### Registry road spellings in suggestions

When a qualified Spanish address finds no literal street result, suggestions can retry the registry spelling already used by search: `Calle del Castillo` becomes `CALLE CASTILLO`. The retry preserves the complete civic number and all locality, postcode and country qualifiers. It accepts one house only and refuses the repair if any supporting street lookup reaches its candidate limit; one house in a truncated list is not evidence of uniqueness. Literal street results take precedence, including a street that lacks the requested number.

This changes completion only, not search, reverse scoring, expected addresses or source selection. It does not resolve source-point/postcode conflicts or add houses absent from the address inputs.

### Cadastral path spellings

The Spain-only registry fallback used by search and suggestions also recognizes `Camí` and the existing `Camino`/`Cmno`/`Cno` forms as the cadastral `CM` type ([Catastro street-type codes, Annex II](https://www.catastro.hacienda.gob.es/ws/Webservices_Libres.pdf)), and drops the Catalan article `ses`. Thus `Camí de ses Pinedes` can reach `CM PINEDES`. The type is rewritten only in the street-type position; a name such as `Calle del Cami` retains `Cami`.

Complete civic numbers and all qualifiers remain unchanged. Literal house matches still win; suggestions retain their literal-street precedence, uniqueness and candidate-truncation checks. This adds no houses or source preference and does not bypass postcode conflicts.

### Leading numbers before Avenida

libpostal can read a leading civic number into the road (`40 Avenida de Galicia`). With Spain stated, the parser separates a plain integer from `Avenida` only when no house number was already parsed, there is exactly one road, and that road is the complete first comma-separated part. The street name and every locality, postcode and country qualifier stay unchanged. Existing house numbers, suffixes, ranges, fractions and numeric street names are not rewritten by this repair.

This fixes number extraction, not house coverage or source conflicts. An avenue whose indexed houses have a different street name can still return a street fallback with `goodMatch=false`.

## Messy inputs

`es-messy.seeds.jsonl` and `es-messy.jsonl` (400 cases, 267 locations) write `es_plain` and `es_other_road` locations (street without a digit) the way Spanish postal addresses are written; `tests/registry/es-messy.py` turns the seeds into queries and `evaluate build-gold` takes the expectation from CartoCiudad as for `es.jsonl`. CartoCiudad has no postcode, so these queries have none.

- `es_messy_abbrev` (100): "Avda.", "Avd.", "Pza.", "Plza.", "Ctra.", "Cno." and "C." for the road type.
- `es_messy_number` (100): "Calle Ermita nº 34".
- `es_messy_floor` (100): a floor or door after the number ("Calle Mayor 5 2º A", "7 Entlo.", "26 Bajo", "17 Ático").
- `es_messy_comma` (100): a comma between the street and the number ("Calle Sol, 31").

The 5-hour province capture was not repeated. `tests/registry/es-messy-capture.py` re-fetches each location's features by a 30 m bounding box around its point in `es.jsonl` and keeps the one with the seed's location hash (province, municipality, area, street, number); 19 of the 271 first-drawn locations had changed upstream since the October capture (a street renamed, a number moved) and were replaced by the next in each cohort's hash order. The snapshot's `capture.retrieval` says so. The shapes are copied from MESSY STREETS inputs, so this is not a hold-out.

On the production index of 2026-10-21 (SearchAddress `pass` only), before and after reading ordinal floors (`2º A`, `1º B`, `3ºC`) and, without a postcode, accepting the retry of the Spanish forms when it keeps the number and lies within 10 km of the first answer: abbreviations 98 → 100, number sign 92 → 98, floor 56 → 96 (every ordinal floor failed, `Bajo`, `Entlo.` and `Ático` already passed), comma 98 → 98. The rest are streets the index lacks or names differently (`Plaza Alameda` in Verín).

## Written forms

`es-forms.seeds.jsonl` and `es-forms.jsonl` (28 queries, 18 addresses) write CartoCiudad addresses the way people type them: with the street's articles ("Calle de Serrano"), in Catalan, Basque or Galician ("Carrer de Mallorca", "Passatge de Permanyer", "Sabino Arana etorbidea", "Rúa do Franco", "Praza do Obradoiro"), without the street type ("Gran Vía 28"), without a country, with a comma before the number, with "s/n" and without a number ("Gran Vía, Madrid"). `tests/registry/es-forms.py` looks each one up in the official OGC API by municipality, street (as the register spells it) and number, and keeps the feature; `evaluate build-gold --cartociudad` takes every expectation from that capture (2026-12-08, outside git). An "s/n" address (number `S-N`, a point of the register) expects the street within 500 m, with goodMatch true; the adapter reads `S-N` rows for such seeds only and never samples them. A query without a number expects the street within the seed's radius of the house (1 km for Gran Vía 28). Some queries carry the postcode a person would write; no case expects one. The cases are curated, not sampled, and were fixed against, so they are regression checks, not a hold-out.

```sh
python3 tests/registry/es-forms.py tests/registry/es-forms.seeds.jsonl SOURCE/cartociudad.json
target/release/evaluate build-gold --seeds tests/registry/es-forms.seeds.jsonl --out tests/registry/es-forms.jsonl --cartociudad SOURCE/cartociudad.json
```

What failed, on the local world index (Overture 2026-09-23.1; production's 2026-11-18.0 names these addresses the same):

- **The houses are on the register's spelling of the street, and the query's spelling was retried only when it named Spain.** Overture's Spanish addresses (`es/countrywide`, CartoCiudad; Barcelona's from Catalonia's IDEC) name the street as the cadastre does: type first, articles dropped or put after the name, Catalan and Basque types often in Spanish (`CALLE SERRANO`, `CALLE MALLORCA`, `AVENIDA CONSTITUCION`, `AVENIDA SABINO ARANA`). The map's street with the written name (`Calle de Serrano`, `Carrer de Mallorca`) has no houses. The lookup needs every written word, so "Calle de Serrano 41, Madrid" found the map street and answered it without the house. The register's spelling was tried only for a query whose country was stated. A Spanish street or town now found without the house is searched again under the register's spelling, stated country or not, and that answer stands when it is that street's house, in the town stated, with the postcode stated or within 10 km of the first answer.
- **A house of another town stopped the retry.** "Avenida de la Constitución 21, Sevilla, España": "Sevilla" also names Sevilla la Nueva, El Cuervo de Sevilla and some neighbourhoods, and streets whose postal city names it, and an `AV CONSTITUCION DE LA 21` of Alcalá de Guadaíra came first; the town check rejected it and the street of Seville answered without its house. The retry above runs after that.
- **Catalan elisions and Basque and Galician types had no register spelling.** "d'Aragó" was read as one word, "darago"; "etorbidea" (avenue) was not taken for a type. The retry drops "d'", "l'", "n'", "en" and "na" and writes `etorbidea`/`hiribidea` as `avenida`, `kalea` as `calle`, `praza` as `plaza` and `travesa` as `travesia`, as the register does. Barcelona's `TRAVESSERA` and `PASEO` (for "Passeig") need nothing more.
- **"Gran Vía 28, Madrid" answered "AV GRAN VIA DEL SURESTE 28".** Of a town's streets holding the number, those named exactly as written came first, then the most important; `CALLE GRAN VIA` is not exactly "Gran Vía", and Sureste is the more important street. A street whose name adds only a type, an article or a direction to the words written now comes before one that adds a word of its own. Separately, and in every country, an answer on a street whose name holds every word of the one written and adds a word of its own is not a good match when its town has another street named as written, 1 to 30 km away (see the [API guide](../../guides/api.md)).
- **"s/n" was read as a house number**, so the street answered without it, with goodMatch false. It now means no number.
- **A street the register names in another language than the one written had no way to its houses.** Valencia's register writes `CALLE COLÓN` only; "Carrer de Colom 20, València" found the map street `Carrer de Colón / Calle de Colón / Carrer de Colom`, which has no houses. When a Spanish street is answered without the house, the retry also tries the register's spelling of the street's other names (those of the street named as answered, within 300 m), with the same checks.
- **Catalonia's register abbreviates a passatge `PJ`** (`PJ PERMANYER`, `PJ BATLLO`, `PJ CONCEPCIO`, beside the house-less map street `Passatge de …`). The retry writes "Passatge" as `PJ`. Live CartoCiudad writes these streets `PASEO` (`PASEO PERMANYER`), as it writes a passeig; the `PJ` spelling keeps a passatge apart from a passeig of the same name, and the expectations come from the live register's points.
- **"Gran Vía, Madrid" answered the street "AV GRAN VIA DEL SURESTE"**, with goodMatch false since the rule above. When that rule finds the town's street named as written and the query has no number, that street answers.

On that index, with the same evaluator, models and corpus on both sides (SearchAddress `pass`):

| | Base (`main` at `d1ce50d`) | This change |
|---|---:|---:|
| `es-forms` | 8 / 24 | 22 / 24 |
| `es` registry | 1,496 / 1,544 | 1,497 / 1,544 |
| `es-messy` | 392 / 400 | 394 / 400 |
| Gold suite, every corpus | 39,814 / 47,661 | 39,831 / 47,661 |

In the whole gold suite (48,028 cases) no check newly fails and no failure class worsens; SuggestAddress, ReverseGeocode and ResolveRegion answers do not change. 21 SearchAddress answers change: the 14 `es-forms` fixes; "Plaza Alameda 41, Verín" (three queries), which answered `AL MONTEVELOSO 41`, 9 km away, whose `AL` abbreviates *alameda*, and now answers `PLAZA ALAMEDA 41`; two Spanish houses answered under another spelling of their street (`CALLE ALKOLEA` for `PASAJE, PASADIZO ALKOLEA`, `CALLE ROSAL` for `CL ROSAL (S ARRIBA)`), at the same point; and "rue Bani Maskin, Rabat" (two queries), answered with `Rue Bani Khalil`, which is now no good match (until the follow-up below, which found that judgement came from a matching error).

Follow-up changes (Colom, passatges, "Gran Vía" without a number) on the same index, base `main` at `929e883`:

| | Base (`main` at `929e883`) | This change |
|---|---:|---:|
| `es-forms` | 22 / 28 | 27 / 28 |
| `es` registry | 1,497 / 1,544 | 1,497 / 1,544 |
| `es-messy` | 394 / 400 | 394 / 400 |
| Gold suite, every corpus | 39,831 / 47,665 | 39,836 / 47,665 |

No check newly fails and no failure class worsens; SuggestAddress, ReverseGeocode and ResolveRegion answers do not change. 7 SearchAddress answers change: the 5 `es-forms` fixes, and "rue Bani Maskin, Rabat" (two queries, failing in both runs), whose parse drops "Maskin": its answer `Rue Bani Khalil` is a good match again, as before the rule above. The rule had judged it only because the type "rue" was taken for an abbreviation of `Rue Bani Ritoune`'s "Ritoune"; a word written as one of the name's own is no longer also an abbreviation or a typo of another.

One case stays failing, labelled in `es-forms.labels.jsonl`: "Rúa Real 20, A Coruña" answers `RUA REAL 20` in Oleiros, 8 km away, with goodMatch true. The index files the municipality Oleiros under the locality A Coruña, as it files Spain's villages under their municipality (about 68,000 Spanish localities sit under another locality), so Oleiros' street is in the town named and is named as written. The register writes the city's street `CALLE REAL`; the city's map street `Rúa Real / Calle Real` has no houses, and its other name finds `CALLE REAL 20` once it is the street answered. Preferring a town's own streets over those of a locality under it fixes this case but drops a village's house wherever its municipality's main town has a street of the same name; telling a municipality from a village needs municipality boundaries in the index.

Limits: a street the register names in another language than the one written is found only when the house's street holds the written words or the street answered bears the register's name among its names. Live CartoCiudad already writes some Basque types in Basque (`KALEA ERCILLA`, `ETORBIDEA SABINO ARANA`); the Overture releases used here do not yet. The register's spelling is retried by the resolver only; the index's own retry for a stated Spain is unchanged, because the elisions there would reach `CALLE ALTA DEL MAR; SAN JAIME 1a` for `CALLE D'ALTA MAR 1A, Sant Jaume, Alaior`, a house the sources place 385 m from the register's `1A` (whose point Overture gives to the same street's `1`).
