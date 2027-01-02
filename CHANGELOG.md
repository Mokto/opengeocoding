# Changelog

## [1.18.1](https://github.com/Mokto/opengeocoding/compare/v1.18.0...v1.18.1) (2027-01-02)


### Bug Fixes

* suggest houses when the town follows the number without a comma ([#681](https://github.com/Mokto/opengeocoding/issues/681)) ([292a7a3](https://github.com/Mokto/opengeocoding/commit/292a7a3887f0abe4692c5357622f609be9f47ab5))

## [1.18.0](https://github.com/Mokto/opengeocoding/compare/v1.17.2...v1.18.0) (2027-01-01)


### Features

* choose the language of address suggestion labels ([#678](https://github.com/Mokto/opengeocoding/issues/678)) ([04f3179](https://github.com/Mokto/opengeocoding/commit/04f3179a79d9f68d39cd721a0e67bfa0af31acac))


### Bug Fixes

* find more streets past flat parts, split roads and missing apostrophes ([#674](https://github.com/Mokto/opengeocoding/issues/674)) ([bba5c68](https://github.com/Mokto/opengeocoding/commit/bba5c68591c29e3c9b7b934e50d4ef78a1996966))
* index Overture release 2026-12-16.0 ([#668](https://github.com/Mokto/opengeocoding/issues/668)) ([86c18b9](https://github.com/Mokto/opengeocoding/commit/86c18b98d782f319418afca34ca6c28df455ffc5))
* read DENUE editions with capital column headers ([#675](https://github.com/Mokto/opengeocoding/issues/675)) ([da45fcb](https://github.com/Mokto/opengeocoding/commit/da45fcbfb51051cd3a4eaf19d698464ee9831d81))
* read Japanese block addresses from OpenStreetMap ([#677](https://github.com/Mokto/opengeocoding/issues/677)) ([f636ee9](https://github.com/Mokto/opengeocoding/commit/f636ee90e9cb0cd3e62feae36cb4502913fb8d3a))
* skip the split DENUE record instead of stopping the build ([#676](https://github.com/Mokto/opengeocoding/issues/676)) ([f07e991](https://github.com/Mokto/opengeocoding/commit/f07e991cac8d37ae46055daa1a3ba2dcc84aec19))
* suggest streets and houses when the town is typed first ([#679](https://github.com/Mokto/opengeocoding/issues/679)) ([c552cb3](https://github.com/Mokto/opengeocoding/commit/c552cb348de578c14e57ff4e4c5a24dd0c2b3a0f))

## [1.17.2](https://github.com/Mokto/opengeocoding/compare/v1.17.1...v1.17.2) (2026-12-25)


### Bug Fixes

* find Brazilian houses written with a thousands dot in SearchAddress ([#671](https://github.com/Mokto/opengeocoding/issues/671)) ([e5d3c9c](https://github.com/Mokto/opengeocoding/commit/e5d3c9ca7a78491cba979b74308ee189f7dbad34))
* find streets past extra address parts and unknown postcodes, check county ([#670](https://github.com/Mokto/opengeocoding/issues/670)) ([4058a1d](https://github.com/Mokto/opengeocoding/commit/4058a1df1cc2bdb08779818f9aa0607d85b28952))

## [1.17.1](https://github.com/Mokto/opengeocoding/compare/v1.17.0...v1.17.1) (2026-12-15)


### Performance Improvements

* compact CRF class IDs and map CRF tries and weights to cut private serving memory ([#666](https://github.com/Mokto/opengeocoding/issues/666)) ([ff124db](https://github.com/Mokto/opengeocoding/commit/ff124db886393436ce5b0926834d4aed12e3a733))

## [1.17.0](https://github.com/Mokto/opengeocoding/compare/v1.16.4...v1.17.0) (2026-12-14)


### Features

* find named UAE buildings in SearchAddress ([#660](https://github.com/Mokto/opengeocoding/issues/660)) ([9f19d68](https://github.com/Mokto/opengeocoding/commit/9f19d68e546289c916e2d19ef48e86a3a632b4d3))


### Performance Improvements

* compact place names, map the postcode trie and avoid place reads in reverse geocoding ([#665](https://github.com/Mokto/opengeocoding/issues/665)) ([d19f9ff](https://github.com/Mokto/opengeocoding/commit/d19f9ff36aa9c41609bd40267adecfe5de2a69ae))
* inline single place name hashes and reserve room for synthetic provinces ([#663](https://github.com/Mokto/opengeocoding/issues/663)) ([60b9ea0](https://github.com/Mokto/opengeocoding/commit/60b9ea0a8234e2b5e445f2a3902a137f15d40edd))
* map libpostal postcode graph entries to cut private serving memory ([#664](https://github.com/Mokto/opengeocoding/issues/664)) ([e032274](https://github.com/Mokto/opengeocoding/commit/e0322746bc4ef246e224975364066861293e8b9f))
* map places.tsv and compact place names to cut private serving memory ([#662](https://github.com/Mokto/opengeocoding/issues/662)) ([a6fb208](https://github.com/Mokto/opengeocoding/commit/a6fb2085563102eafd273747a57b1765d1d9de80))
* share repeated place metadata to cut private serving memory ([#659](https://github.com/Mokto/opengeocoding/issues/659)) ([fd5c3f1](https://github.com/Mokto/opengeocoding/commit/fd5c3f1de41062caa1eb373d0eb96e8635e4fc62))

## [1.16.4](https://github.com/Mokto/opengeocoding/compare/v1.16.3...v1.16.4) (2026-12-11)


### Bug Fixes

* find Brazilian houses behind any number of bairros without cutting the retry loop ([#654](https://github.com/Mokto/opengeocoding/issues/654)) ([bbf9878](https://github.com/Mokto/opengeocoding/commit/bbf9878cac16544f98759786b2441159a4331a19))

## [1.16.3](https://github.com/Mokto/opengeocoding/compare/v1.16.2...v1.16.3) (2026-12-10)


### Bug Fixes

* find Czech houses whose orientation number Overture writes in the unit ([#651](https://github.com/Mokto/opengeocoding/issues/651)) ([457d750](https://github.com/Mokto/opengeocoding/commit/457d750666c4c65c91f0c9f449ea8c3107697e78))
* find Czech houses whose orientation number Overture writes in the unit ([#651](https://github.com/Mokto/opengeocoding/issues/651)) ([d9d2203](https://github.com/Mokto/opengeocoding/commit/d9d2203583985a53faab3f2cac9cbc5628ab06f0))
* keep a stated region when no country is stated ([#648](https://github.com/Mokto/opengeocoding/issues/648)) ([f40fa73](https://github.com/Mokto/opengeocoding/commit/f40fa7365cfb671dfd3e71eda410e6599ab863c4))
* rank Brazilian numbers the register qualifies after the plain number ([#650](https://github.com/Mokto/opengeocoding/issues/650)) ([36ed1cb](https://github.com/Mokto/opengeocoding/commit/36ed1cb117f4ec27935c08642fb0bfb17d1289ac))
* read Romanian addresses written with their labels ([#647](https://github.com/Mokto/opengeocoding/issues/647)) ([e5a9695](https://github.com/Mokto/opengeocoding/commit/e5a9695d234efc6b2b84f25d29127b2a1fc16690))

## [1.16.2](https://github.com/Mokto/opengeocoding/compare/v1.16.1...v1.16.2) (2026-12-09)


### Bug Fixes

* find Brazilian houses written "N (ou M)", number-first roads and bairros the places lack ([#641](https://github.com/Mokto/opengeocoding/issues/641)) ([08d9d3a](https://github.com/Mokto/opengeocoding/commit/08d9d3a00d6ad6b0727a420c04a393a7f188b579))
* give British counties, unitary authorities and boroughs their ISO 3166-2 code ([#642](https://github.com/Mokto/opengeocoding/issues/642)) ([22a1d70](https://github.com/Mokto/opengeocoding/commit/22a1d70d6afa94ddf831fc077f363671e11549b7))

## [1.16.1](https://github.com/Mokto/opengeocoding/compare/v1.16.0...v1.16.1) (2026-12-09)


### Bug Fixes

* find Faroese houses written with a letter suffix (27C) ([#638](https://github.com/Mokto/opengeocoding/issues/638)) ([4828040](https://github.com/Mokto/opengeocoding/commit/4828040bba28222d5d82a3605648ccd938fcfd66))
* prefer the stated US state's own place over alternate-name matches ([#639](https://github.com/Mokto/opengeocoding/issues/639)) ([04a061e](https://github.com/Mokto/opengeocoding/commit/04a061e6c286d0918893d3859846f053d97edf3a))

## [1.16.0](https://github.com/Mokto/opengeocoding/compare/v1.15.4...v1.16.0) (2026-12-08)


### Features

* score Photon and Nominatim on all 27,710 cases; add Pelias adapter ([#629](https://github.com/Mokto/opengeocoding/issues/629)) ([486641e](https://github.com/Mokto/opengeocoding/commit/486641e2d4ac457d713cba104a0289d2f28de618))


### Bug Fixes

* **deps:** update serde_json, kube, parquet and zstd past their RustSEC advisories ([#636](https://github.com/Mokto/opengeocoding/issues/636)) ([929e883](https://github.com/Mokto/opengeocoding/commit/929e883c6441374413cb8a51f41272170fa5c640))
* find Spanish houses under a street's other name or Catalonia's PJ for a passatge, and answer the street named as written for a query without a number ([#637](https://github.com/Mokto/opengeocoding/issues/637)) ([320a1a1](https://github.com/Mokto/opengeocoding/commit/320a1a11f471c158a285794df3ed1e1471ea89ab))
* find Spanish houses written with articles or regional street types ([#630](https://github.com/Mokto/opengeocoding/issues/630)) ([9e2d525](https://github.com/Mokto/opengeocoding/commit/9e2d525628edc77ef8441e2c10e661de6f211b7a))
* keep Brazilian sem número addresses off the house list and repair CNEFE suffixes in chart builds ([#631](https://github.com/Mokto/opengeocoding/issues/631)) ([c6a725c](https://github.com/Mokto/opengeocoding/commit/c6a725c6086a15c0abaf934c1fedb8b406ae9d8b))

## [1.15.4](https://github.com/Mokto/opengeocoding/compare/v1.15.3...v1.15.4) (2026-11-22)


### Bug Fixes

* find US buildings on numbered and ordinal streets from Overture Places listings ([#624](https://github.com/Mokto/opengeocoding/issues/624)) ([9878931](https://github.com/Mokto/opengeocoding/commit/98789319e2a212e35e97061c7425e28f77f74c29))
* find US buildings with a unit and ZIP5 by their corroborated municipality ([#622](https://github.com/Mokto/opengeocoding/issues/622)) ([7ca2e76](https://github.com/Mokto/opengeocoding/commit/7ca2e76c3cf8397ba4c6968ae989b645d521abba))
* patch url to 2.5.9 for RUSTSEC-2026-0592 ([#625](https://github.com/Mokto/opengeocoding/issues/625)) ([9a3bda8](https://github.com/Mokto/opengeocoding/commit/9a3bda88719ba429969a43715c8344cd03f14269))

## [1.15.3](https://github.com/Mokto/opengeocoding/compare/v1.15.2...v1.15.3) (2026-11-22)


### Bug Fixes

* find Canadian addresses whose street lost its trailing direction when a unit was removed ([#616](https://github.com/Mokto/opengeocoding/issues/616)) ([df47dac](https://github.com/Mokto/opengeocoding/commit/df47dac7233c96cf37a017acfa1d5b03280e03ca))
* find Queens addresses whose civic number is written without its hyphen ([#613](https://github.com/Mokto/opengeocoding/issues/613)) ([69cef8c](https://github.com/Mokto/opengeocoding/commit/69cef8c4dd1b6006b8be4a573c54978e8fcde25b))
* find US and Canadian addresses written after a separate P.O. Box component ([#617](https://github.com/Mokto/opengeocoding/issues/617)) ([93c199b](https://github.com/Mokto/opengeocoding/commit/93c199b6e031582dea48b6075388388182542355))
* find US buildings by ZIP+4 from corroborated Overture Places listings ([#618](https://github.com/Mokto/opengeocoding/issues/618)) ([aeac349](https://github.com/Mokto/opengeocoding/commit/aeac34908f4473d9626866a1b7e15ea1a5355d33))
* find US buildings with a unit and a ZIP5 from corroborated Overture Places listings ([#619](https://github.com/Mokto/opengeocoding/issues/619)) ([80e20be](https://github.com/Mokto/opengeocoding/commit/80e20be9b423168b74ce753b06aead7ae7698f34))
* find US buildings with a unit and a ZIP5 from OSM footprints corroborated by Overture Places listings ([#621](https://github.com/Mokto/opengeocoding/issues/621)) ([704a5f3](https://github.com/Mokto/opengeocoding/commit/704a5f37d29f9943027e0fa1c371b99fecb8553e))
* find US buildings written with a repeated town and region and a direction before the street ([#620](https://github.com/Mokto/opengeocoding/issues/620)) ([c672582](https://github.com/Mokto/opengeocoding/commit/c672582e06effea34d7d1ded5575b78784896119))

## [1.15.2](https://github.com/Mokto/opengeocoding/compare/v1.15.1...v1.15.2) (2026-11-20)


### Bug Fixes

* index Overture release 2026-11-18.0 ([#605](https://github.com/Mokto/opengeocoding/issues/605)) ([0fbd801](https://github.com/Mokto/opengeocoding/commit/0fbd801ebbf28304d4f39ca5094659950cae2d03))

## [1.15.1](https://github.com/Mokto/opengeocoding/compare/v1.15.0...v1.15.1) (2026-11-20)


### Bug Fixes

* ignore the humantime and chrono maintenance advisories in cargo-deny ([#609](https://github.com/Mokto/opengeocoding/issues/609)) ([63fad78](https://github.com/Mokto/opengeocoding/commit/63fad78cfcf1089f26e8bc0040d2cff586a54343))
* read hyphenated civic numbers, studio and compound suites, and US/CA road name variants ([#608](https://github.com/Mokto/opengeocoding/issues/608)) ([c44f69a](https://github.com/Mokto/opengeocoding/commit/c44f69a247c07a7da7b86b35bfb3c26b6fc64f49))
* read repeated town and region around a unit, county roads, sideroads and run-together streets in US and Canadian addresses ([#610](https://github.com/Mokto/opengeocoding/issues/610)) ([ae8dcba](https://github.com/Mokto/opengeocoding/commit/ae8dcba84004034e158a88ef303fee816270f32f))
* retry US and Canadian addresses with unit text, split region and postcode, or ZIP+4 ([#606](https://github.com/Mokto/opengeocoding/issues/606)) ([17c5d61](https://github.com/Mokto/opengeocoding/commit/17c5d613b88ebc02f5981e8aa058722dd00fa3b9))

## [1.15.0](https://github.com/Mokto/opengeocoding/compare/v1.14.3...v1.15.0) (2026-11-17)


### Features

* retry an area-only answer with the street, number and postcode a cluttered query opens with ([#600](https://github.com/Mokto/opengeocoding/issues/600)) ([e0f8263](https://github.com/Mokto/opengeocoding/commit/e0f8263710ed56d1b842d76b70db837324b479ba))


### Bug Fixes

* read Spanish ordinal floors and doors, and retry without a postcode ([#604](https://github.com/Mokto/opengeocoding/issues/604)) ([1f3d169](https://github.com/Mokto/opengeocoding/commit/1f3d1695544ee0d30b8b11a6cbc814779d33ba92))
* stop reading Clark County NV addresses, whose publisher disallows downloading ([#603](https://github.com/Mokto/opengeocoding/issues/603)) ([dd1ce9e](https://github.com/Mokto/opengeocoding/commit/dd1ce9e6f7ac0dd911f71fc8d85dae17690ab5f1))

## [1.14.3](https://github.com/Mokto/opengeocoding/compare/v1.14.2...v1.14.3) (2026-11-16)


### Bug Fixes

* find a street when the query names a town the postcode does not file it under ([#594](https://github.com/Mokto/opengeocoding/issues/594)) ([05b7978](https://github.com/Mokto/opengeocoding/commit/05b79783632093ad07ed41a9f31093d88aa1e743))
* suggest the street named as typed before streets of a town the last word names ([#601](https://github.com/Mokto/opengeocoding/issues/601)) ([db50422](https://github.com/Mokto/opengeocoding/commit/db50422dbae75278ff315c26180978c18a505938))

## [1.14.2](https://github.com/Mokto/opengeocoding/compare/v1.14.1...v1.14.2) (2026-11-16)


### Bug Fixes

* find Russian streets typed with е when the register writes ё ([#597](https://github.com/Mokto/opengeocoding/issues/597)) ([a70a1b9](https://github.com/Mokto/opengeocoding/commit/a70a1b9b2014f528952a5b66519de3c92fea736e))

## [1.14.1](https://github.com/Mokto/opengeocoding/compare/v1.14.0...v1.14.1) (2026-11-16)


### Bug Fixes

* place a US house by its street's range when the ZIP code is not the Census one ([#591](https://github.com/Mokto/opengeocoding/issues/591)) ([e05eb3a](https://github.com/Mokto/opengeocoding/commit/e05eb3a590fbb2a2af9b758291650ab1491bffec))
* read Spanish street abbreviations, nº numbers, number ranges and s/n ([#592](https://github.com/Mokto/opengeocoding/issues/592)) ([ef19be3](https://github.com/Mokto/opengeocoding/commit/ef19be3553ff5dc64641656a61b6f59d70c22050))
* resolve addresses that contain a U+FFFD replacement character ([#595](https://github.com/Mokto/opengeocoding/issues/595)) ([476dbb7](https://github.com/Mokto/opengeocoding/commit/476dbb735dba4f5681b0c433efc2d7b28e4e1bcf))
* suggest a Brazilian or Portuguese address typed with the wrong street type ([#596](https://github.com/Mokto/opengeocoding/issues/596)) ([56b78d1](https://github.com/Mokto/opengeocoding/commit/56b78d14e4f2052aa8a85faec58d89324f509b36))

## [1.14.0](https://github.com/Mokto/opengeocoding/compare/v1.13.0...v1.14.0) (2026-11-16)


### Features

* place a US house the index lacks along its street's Census address range ([#581](https://github.com/Mokto/opengeocoding/issues/581)) ([3447f51](https://github.com/Mokto/opengeocoding/commit/3447f512288ef1c19457aa839ffb5129cb78ac36))


### Bug Fixes

* find US houses with a stray unit letter or a wrong street type ([#578](https://github.com/Mokto/opengeocoding/issues/578)) ([592185b](https://github.com/Mokto/opengeocoding/commit/592185ba84fba6c6f66393e2e48d9962a8c8296c))
* improve address suggestions for street types, PT/BR missing numbers and BR thousands dots ([#585](https://github.com/Mokto/opengeocoding/issues/585)) ([5b79023](https://github.com/Mokto/opengeocoding/commit/5b790239babeda780cba5b13726ab33d950100bc))

## [1.13.0](https://github.com/Mokto/opengeocoding/compare/v1.12.0...v1.13.0) (2026-11-15)


### Features

* add PMGSY/GeoSadak habitations to Indian autocomplete and forward search ([#580](https://github.com/Mokto/opengeocoding/issues/580)) ([d99b7a4](https://github.com/Mokto/opengeocoding/commit/d99b7a4ed0f1b831940f0cf0c0e79a0daff36348))
* show postcode and town in house suggestions, find more numbered streets ([#582](https://github.com/Mokto/opengeocoding/issues/582)) ([491a1ba](https://github.com/Mokto/opengeocoding/commit/491a1ba07c197bb1cc043896b1ac1ac35ab218a0))

## [1.12.0](https://github.com/Mokto/opengeocoding/compare/v1.11.0...v1.12.0) (2026-11-15)


### Features

* add Indonesian district points to autocomplete from pinned GeoNames ADM3 ([#501](https://github.com/Mokto/opengeocoding/issues/501)) ([#572](https://github.com/Mokto/opengeocoding/issues/572)) ([6f8e237](https://github.com/Mokto/opengeocoding/commit/6f8e237f65a125e1004782388090b31d8c167c4f))


### Bug Fixes

* restore postcodes that lost their leading zero or were written spaced ([#575](https://github.com/Mokto/opengeocoding/issues/575)) ([4f831e6](https://github.com/Mokto/opengeocoding/commit/4f831e6530cc4f113695a071c58b5f0d6540b20f))
* suggest a street typed whole when the index holds its last word in short form ([#576](https://github.com/Mokto/opengeocoding/issues/576)) ([e7150d9](https://github.com/Mokto/opengeocoding/commit/e7150d9fc0b7c063e5a604ea370ef8ba22b1509c))

## [1.11.0](https://github.com/Mokto/opengeocoding/compare/v1.10.1...v1.11.0) (2026-11-13)


### Features

* add Indonesian district ancestry from a pinned names-only hierarchy ([#568](https://github.com/Mokto/opengeocoding/issues/568)) ([7ba2241](https://github.com/Mokto/opengeocoding/commit/7ba2241073c0b64a8a57e7813954a0843676b5c8))


### Bug Fixes

* complete more Indonesian suggestions with admin labels and joined or spaced names ([#566](https://github.com/Mokto/opengeocoding/issues/566)) ([64015fe](https://github.com/Mokto/opengeocoding/commit/64015fe9e6b1f708eb727751ec1a62935d29c228))
* find Indonesian villages and districts written with spaced or joined names ([#501](https://github.com/Mokto/opengeocoding/issues/501)) ([#571](https://github.com/Mokto/opengeocoding/issues/571)) ([c9057fb](https://github.com/Mokto/opengeocoding/commit/c9057fb84c19533c07aaa78601bc8c27b522c528))
* keep indexed Indonesian places suggested after adding their regency ([#565](https://github.com/Mokto/opengeocoding/issues/565)) ([5848463](https://github.com/Mokto/opengeocoding/commit/584846389d7a31bbe174e33f5596f7016ffd0641))
* keep Indonesian districts in their stated regency and complete area-labelled suggestions ([#563](https://github.com/Mokto/opengeocoding/issues/563)) ([ef5c70c](https://github.com/Mokto/opengeocoding/commit/ef5c70ceab6711416de1e4ea5fe725a71bc3076f))
* match bare Indonesian place names to indexed Kecamatan and Desa labels ([#567](https://github.com/Mokto/opengeocoding/issues/567)) ([58c30c6](https://github.com/Mokto/opengeocoding/commit/58c30c6225165a3cf6175abc13826b7f3b48c506))
* resolve country-first hyphen labels and Italian "Comune di" queries ([#570](https://github.com/Mokto/opengeocoding/issues/570)) ([951e9d1](https://github.com/Mokto/opengeocoding/commit/951e9d17ad304b05563c36c6908999e142c24802))

## [1.10.1](https://github.com/Mokto/opengeocoding/compare/v1.10.0...v1.10.1) (2026-11-09)


### Bug Fixes

* **deps:** update non-major dependencies ([#556](https://github.com/Mokto/opengeocoding/issues/556)) ([0df0980](https://github.com/Mokto/opengeocoding/commit/0df0980835475207ce64e295653969be415805b9))
* **deps:** update rust crate kube to v5 ([#557](https://github.com/Mokto/opengeocoding/issues/557)) ([f84eac0](https://github.com/Mokto/opengeocoding/commit/f84eac003c65af2caa7058000f183259963ceedf))

## [1.10.0](https://github.com/Mokto/opengeocoding/compare/v1.9.0...v1.10.0) (2026-11-09)


### Features

* **chart:** keep the serving index and models on the node across pods ([#560](https://github.com/Mokto/opengeocoding/issues/560)) ([e34d104](https://github.com/Mokto/opengeocoding/commit/e34d104132fc63bbf1d116cc5d6423283216d99f))

## [1.9.0](https://github.com/Mokto/opengeocoding/compare/v1.8.2...v1.9.0) (2026-11-09)


### Features

* **chart:** make the serving Deployment's rolling update configurable ([#558](https://github.com/Mokto/opengeocoding/issues/558)) ([788d0a4](https://github.com/Mokto/opengeocoding/commit/788d0a4bd4e0d581b40fb1fef4f3318255f3448e))

## [1.8.2](https://github.com/Mokto/opengeocoding/compare/v1.8.1...v1.8.2) (2026-11-06)


### Bug Fixes

* find British houses written with a village and post town, a village that is only a point, or a spaced number range ([#549](https://github.com/Mokto/opengeocoding/issues/549)) ([42cd1ad](https://github.com/Mokto/opengeocoding/commit/42cd1adc307de04c77817c0d1cf531f317d8b503))
* let reverse geocoding answer a street's far copy of a house number ([#550](https://github.com/Mokto/opengeocoding/issues/550)) ([3cf43f8](https://github.com/Mokto/opengeocoding/commit/3cf43f8adc0d4523cede64b309592771c0542aa1))


### Performance Improvements

* keep only the top reverse house results while scanning ([#554](https://github.com/Mokto/opengeocoding/issues/554)) ([da5b321](https://github.com/Mokto/opengeocoding/commit/da5b321fba5b724272c839e04799dbc8e190461d))
* serve requests with the mimalloc allocator ([#555](https://github.com/Mokto/opengeocoding/issues/555)) ([b2ee537](https://github.com/Mokto/opengeocoding/commit/b2ee537ff882ceb97d8af1690419a147478fecab))

## [1.8.1](https://github.com/Mokto/opengeocoding/compare/v1.8.0...v1.8.1) (2026-11-06)


### Bug Fixes

* keep New Caledonian street-first bis and ter numbers whole ([#548](https://github.com/Mokto/opengeocoding/issues/548)) ([90585ab](https://github.com/Mokto/opengeocoding/commit/90585abdf32d283765f54425cbcb281013d6f6ad))
* name a district's city as the answer's city (Mitte is in Berlin) ([#551](https://github.com/Mokto/opengeocoding/issues/551)) ([7ec1451](https://github.com/Mokto/opengeocoding/commit/7ec1451b596f6162d259cfc74caf1c398a56dd5e))

## [1.8.0](https://github.com/Mokto/opengeocoding/compare/v1.7.1...v1.8.0) (2026-11-06)


### Features

* add Korean shelter and protection-zone lot addresses ([#542](https://github.com/Mokto/opengeocoding/issues/542)) ([fd81b7b](https://github.com/Mokto/opengeocoding/commit/fd81b7b1f58f8c5f91557c2d2aac02c9791fc280))
* import corroborated Korean licensing lot addresses ([#531](https://github.com/Mokto/opengeocoding/issues/531)) ([6afed2e](https://github.com/Mokto/opengeocoding/commit/6afed2e6048a8e32e874e61d649bb22e470873be))
* read Korean register road addresses and Sejong shorthand ([#545](https://github.com/Mokto/opengeocoding/issues/545)) ([60d3be2](https://github.com/Mokto/opengeocoding/commit/60d3be2f82fc172178c5226fd1c5e749919af27c))


### Bug Fixes

* indonesian district searches jumping to a same-named village in another regency ([#544](https://github.com/Mokto/opengeocoding/issues/544)) ([8af6538](https://github.com/Mokto/opengeocoding/commit/8af6538a8d18fe1f18fa4aee3c62b202187302c7))
* name the US community below a kept town on reverse houses ([#539](https://github.com/Mokto/opengeocoding/issues/539)) ([5362267](https://github.com/Mokto/opengeocoding/commit/53622678a58d91303d59f0aa293043c55daa0d2f))
* name US reverse-house localities from TIGER/Line 2026 incorporated places ([#543](https://github.com/Mokto/opengeocoding/issues/543)) ([9439113](https://github.com/Mokto/opengeocoding/commit/9439113cb37ea7c0f5ae2ce274747efb561f9955))
* read Indonesian short forms and addresses without the country ([#541](https://github.com/Mokto/opengeocoding/issues/541)) ([2abe48a](https://github.com/Mokto/opengeocoding/commit/2abe48a3a97b6714dde93fbc5b47d19b2c03ff69))

## [1.7.1](https://github.com/Mokto/opengeocoding/compare/v1.7.0...v1.7.1) (2026-11-05)


### Bug Fixes

* constrain settlement assignment to municipality boundaries ([#534](https://github.com/Mokto/opengeocoding/issues/534)) ([6b72b4b](https://github.com/Mokto/opengeocoding/commit/6b72b4bc9b6f79b91daeac5e1667906aa091339f))
* fill missing US reverse-house municipalities from Census boundaries ([#532](https://github.com/Mokto/opengeocoding/issues/532)) ([ddac9f8](https://github.com/Mokto/opengeocoding/commit/ddac9f880c9139d5eefc10ce1858f43e20dd6812))
* find Canadian houses whose source leaves out the street type, with a letter O in the postcode, or written in Québec's comma forms ([#528](https://github.com/Mokto/opengeocoding/issues/528)) ([de598cf](https://github.com/Mokto/opengeocoding/commit/de598cf6504589c534d0922bb955f1b010a7d930))
* find Canadian houses written as street, province code and postcode, then country ([#527](https://github.com/Mokto/opengeocoding/issues/527)) ([175c5d4](https://github.com/Mokto/opengeocoding/commit/175c5d4844e4604104f0602d251e43eb45d78d4a))
* keep source-confirmed Polish settlement on reverse house results ([#522](https://github.com/Mokto/opengeocoding/issues/522)) ([f324410](https://github.com/Mokto/opengeocoding/commit/f3244108f85cd7d9a6981b21cc48b95199bafe18))
* name a Canadian reverse house filed under a town of no county outside its government by its own ([#529](https://github.com/Mokto/opengeocoding/issues/529)) ([b0ce02a](https://github.com/Mokto/opengeocoding/commit/b0ce02a4ecbc4e9cef3f4ec3b9fb7b137bf9ae98))
* name US unincorporated communities from Census CDP boundaries ([#537](https://github.com/Mokto/opengeocoding/issues/537)) ([52b7102](https://github.com/Mokto/opengeocoding/commit/52b71029fc7c2209ec1960593ad6572c95e9f75c))
* read Indonesian village, district and regency addresses in searches ([#538](https://github.com/Mokto/opengeocoding/issues/538)) ([f76195a](https://github.com/Mokto/opengeocoding/commit/f76195adcd569fd593e86d57c57e12b5e5f81d32))
* read New Caledonian addresses and keep foreign-postcode rows out of house points ([#530](https://github.com/Mokto/opengeocoding/issues/530)) ([2db3ed6](https://github.com/Mokto/opengeocoding/commit/2db3ed6fda6673970e0246894e8ca361306c9f0a))
* suggest Canadian houses whose register community is not the place the index files them under ([#525](https://github.com/Mokto/opengeocoding/issues/525)) ([bce81e3](https://github.com/Mokto/opengeocoding/commit/bce81e3dc06df1feba3174711be1701c7523d4a9))
* truncate gold PR comments without changing report artifacts ([#535](https://github.com/Mokto/opengeocoding/issues/535)) ([02325c7](https://github.com/Mokto/opengeocoding/commit/02325c7251ecf63cf13b9efcd2655863a251ac50))
* try the other house-number reading before suggesting only a street ([#533](https://github.com/Mokto/opengeocoding/issues/533)) ([1dee2df](https://github.com/Mokto/opengeocoding/commit/1dee2dfb6411d2b2cfea4e04dd28037c0e3b5aa8))

## [1.7.0](https://github.com/Mokto/opengeocoding/compare/v1.6.2...v1.7.0) (2026-11-04)


### Features

* index native Korean land-lot addresses from listed places ([#513](https://github.com/Mokto/opengeocoding/issues/513)) ([66e8e81](https://github.com/Mokto/opengeocoding/commit/66e8e81710d09b73691985495ba7014cf1a1ddb6))
* suggest the stated town for registered-office addresses the index can't fully place ([#511](https://github.com/Mokto/opengeocoding/issues/511)) ([48e62d0](https://github.com/Mokto/opengeocoding/commit/48e62d0dfdeb95ad5b708ff94951d4a421d50c91))


### Bug Fixes

* find Canadian houses whose possessive street name is written the other way ([#518](https://github.com/Mokto/opengeocoding/issues/518)) ([9fe4c84](https://github.com/Mokto/opengeocoding/commit/9fe4c84e8087df722087fec53071e1e98512068d))
* find Canadian houses written with a census-subdivision designator part ([#517](https://github.com/Mokto/opengeocoding/issues/517)) ([68d5604](https://github.com/Mokto/opengeocoding/commit/68d5604615334723d0b4276d07b5fc2b9d26bd44))
* find Latvian municipalities by English name and houses with compound building numbers ([#523](https://github.com/Mokto/opengeocoding/issues/523)) ([ebf889a](https://github.com/Mokto/opengeocoding/commit/ebf889a237d975c726b9f64e87911811b5f7d646))
* let a spaced postcode confirm a suggested house whose source writes it compact ([#520](https://github.com/Mokto/opengeocoding/issues/520)) ([2de90dd](https://github.com/Mokto/opengeocoding/commit/2de90ddfe3341f2907da1ab33c83a77ca58d5674))
* name Canadian reverse houses by the local government holding them and its nearest settlement ([#524](https://github.com/Mokto/opengeocoding/issues/524)) ([8630057](https://github.com/Mokto/opengeocoding/commit/8630057cfacf75bb1291cb1ef39966efa0938c1b))
* require station names and separate location diagnostics ([#486](https://github.com/Mokto/opengeocoding/issues/486)) ([195e07b](https://github.com/Mokto/opengeocoding/commit/195e07be5b033897b7cacc454de5ab2953f4aafe))
* stop consuming repeated address fields in suggestion retries ([#514](https://github.com/Mokto/opengeocoding/issues/514)) ([b3c3b74](https://github.com/Mokto/opengeocoding/commit/b3c3b746fc8e4bcd0c98ad7f11bcbbdd6bc1c730))
* suggest Canadian houses whose source leaves out the street direction, and never take the opposite one ([#515](https://github.com/Mokto/opengeocoding/issues/515)) ([9f5030e](https://github.com/Mokto/opengeocoding/commit/9f5030e00ce4b2ae0c99f0887d5284d9334e44fc))
* suggest houses with a spaced fractional civic number ([#516](https://github.com/Mokto/opengeocoding/issues/516)) ([62cd2e5](https://github.com/Mokto/opengeocoding/commit/62cd2e53af1670bab3d78924ec32d435b33351ab))

## [1.6.2](https://github.com/Mokto/opengeocoding/compare/v1.6.1...v1.6.2) (2026-11-03)


### Bug Fixes

* find Canadian houses written with a bare number part after the street ([#509](https://github.com/Mokto/opengeocoding/issues/509)) ([8aa7e78](https://github.com/Mokto/opengeocoding/commit/8aa7e78ae2ccfaaf41dc451545ddb27be3f9be51))
* find Spanish houses on Camí roads whose registry type is CM ([#504](https://github.com/Mokto/opengeocoding/issues/504)) ([7ff4033](https://github.com/Mokto/opengeocoding/commit/7ff4033c7aafe4221507c623dc70ffa412f0e011))
* match French Polynesian commune qualifiers and numbered street names ([#503](https://github.com/Mokto/opengeocoding/issues/503)) ([018c2ce](https://github.com/Mokto/opengeocoding/commit/018c2ce4431725036e0729906cc653942dfee161))
* name the containing Danish settlement on reverse house results ([#507](https://github.com/Mokto/opengeocoding/issues/507)) ([2bccbde](https://github.com/Mokto/opengeocoding/commit/2bccbde9146183515f53b3f86054d7bc5ee8a221))
* read country-first Korean addresses such as "South Korea, 서울특별시 …" in searches and suggestions ([#508](https://github.com/Mokto/opengeocoding/issues/508)) ([844193f](https://github.com/Mokto/opengeocoding/commit/844193f07d041eeb903bf463abb102ad27ed28d2))
* read shortened Korean province names in house searches and suggestions ([#502](https://github.com/Mokto/opengeocoding/issues/502)) ([0f16e06](https://github.com/Mokto/opengeocoding/commit/0f16e06f5028b7c3a27413b7c5ed292005f2764c))
* serve Japanese numbered-block addresses as street-level areas, not false residences ([#499](https://github.com/Mokto/opengeocoding/issues/499)) ([37c8fa8](https://github.com/Mokto/opengeocoding/commit/37c8fa86fd1ad9c4d3fa7b5d4dfe48b412ec8dd4))

## [1.6.1](https://github.com/Mokto/opengeocoding/compare/v1.6.0...v1.6.1) (2026-11-02)


### Bug Fixes

* answer Greenland B-number building references from Asiaq basemap ([#496](https://github.com/Mokto/opengeocoding/issues/496)) ([32154ee](https://github.com/Mokto/opengeocoding/commit/32154eeae36a1e46003426f83bc7b8884cad730a))
* corroborate qualified village names with GeoNames ([#492](https://github.com/Mokto/opengeocoding/issues/492)) ([fd4c0a3](https://github.com/Mokto/opengeocoding/commit/fd4c0a3fd5b9e5aef1a031eddcc29fd5c334535a))
* keep the stated Japanese ward when a house is indexed under its parent city ([#491](https://github.com/Mokto/opengeocoding/issues/491)) ([5104ea8](https://github.com/Mokto/opengeocoding/commit/5104ea806b548cdcc9caa501d1fefbb1d59cf356))
* name the containing Australian suburb on reverse house results ([#494](https://github.com/Mokto/opengeocoding/issues/494)) ([e12c4f1](https://github.com/Mokto/opengeocoding/commit/e12c4f1f3780403b8befb012c2fb12485542464a))
* read a leading house number before Avenida in Spanish addresses ([#500](https://github.com/Mokto/opengeocoding/issues/500)) ([5437798](https://github.com/Mokto/opengeocoding/commit/54377981998b78ade83dd33b18e39661d5819600))
* read official Icelandic dative street names and verified numberless addresses ([#493](https://github.com/Mokto/opengeocoding/issues/493)) ([df7608a](https://github.com/Mokto/opengeocoding/commit/df7608a9b1262c1b3b469117f034eec6aaaff7d7))
* suggest Spanish houses whose registry road name omits particles ([#498](https://github.com/Mokto/opengeocoding/issues/498)) ([b31aca0](https://github.com/Mokto/opengeocoding/commit/b31aca0760543cae0f2c33cb5315537da4389dbb))

## [1.6.0](https://github.com/Mokto/opengeocoding/compare/v1.5.1...v1.6.0) (2026-11-01)


### Features

* require the official district name in Taipei reverse-geocode cases ([#478](https://github.com/Mokto/opengeocoding/issues/478)) ([7cd4b37](https://github.com/Mokto/opengeocoding/commit/7cd4b37eaff85dbc06292c9f29d4b0f7ce39dfae))


### Bug Fixes

* answer small-town "Town, Country" searches from GeoNames' full populated-places list ([#455](https://github.com/Mokto/opengeocoding/issues/455)) ([78622dc](https://github.com/Mokto/opengeocoding/commit/78622dc6bac82a88b512c99ddca0e5a81d97c5c1))
* complete city-first landmark queries with scoped qualifiers ([#490](https://github.com/Mokto/opengeocoding/issues/490)) ([1988244](https://github.com/Mokto/opengeocoding/commit/19882443f33e0a086098ba9665be6fdea1477856))
* keep a namesake town and a metropolitan name from placing a house in the wrong state or municipality ([#479](https://github.com/Mokto/opengeocoding/issues/479)) ([419b9a2](https://github.com/Mokto/opengeocoding/commit/419b9a2c0c0446596eb695c695707b6e71262190))
* keep Unicode house-number prefixes from panicking and stop redundant postcode rewrites from looping ([#484](https://github.com/Mokto/opengeocoding/issues/484)) ([cbf0533](https://github.com/Mokto/opengeocoding/commit/cbf0533fae66d80b8ab9891f01af91c14ecf7e80))
* read complete Japanese residence numbers in search and suggestions ([#487](https://github.com/Mokto/opengeocoding/issues/487)) ([d26d5a4](https://github.com/Mokto/opengeocoding/commit/d26d5a41ab64564b1e6519230029c8b6ae0cb4d6))
* read Hong Kong bilingual village houses and mall shop identifiers ([#471](https://github.com/Mokto/opengeocoding/issues/471)) ([ca6c1e7](https://github.com/Mokto/opengeocoding/commit/ca6c1e70497a31ce4465fa2fa9c495ff41b81c2e))

## [1.5.1](https://github.com/Mokto/opengeocoding/compare/v1.5.0...v1.5.1) (2026-10-31)


### Bug Fixes

* corroborate numeric places and Vietnamese administrative names ([#473](https://github.com/Mokto/opengeocoding/issues/473)) ([3acd7b2](https://github.com/Mokto/opengeocoding/commit/3acd7b2ba9de526b6fba52f195c3072aeb4182d0))
* **evaluate:** score a reverse answer without a country as wrong_country, and compare postcodes by their letters and digits ([#449](https://github.com/Mokto/opengeocoding/issues/449)) ([8ccc903](https://github.com/Mokto/opengeocoding/commit/8ccc9033fd4cd0e03500e0b363fdf76e7b5eb801))
* hold a store transfer's permit until its range is written, bounding download memory ([#442](https://github.com/Mokto/opengeocoding/issues/442)) ([fef0ec3](https://github.com/Mokto/opengeocoding/commit/fef0ec32c10685f476bb8e41c8111716aef9e5af))
* index Uruguay's doors with a letter from IDE Uruguay's address register, and show a postcode in a form without a dot ([#454](https://github.com/Mokto/opengeocoding/issues/454)) ([f67b4db](https://github.com/Mokto/opengeocoding/commit/f67b4db7f2325b944b24a1ac2d2c6ffdf5ebb27e))
* join an Icelandic house letter to its number ([#453](https://github.com/Mokto/opengeocoding/issues/453)) ([3226464](https://github.com/Mokto/opengeocoding/commit/322646452c6399be7d876247d97d0e583b586f29))
* keep a trailing region code from being dropped as junk, so QC no longer resolves to a New Zealand namesake ([#476](https://github.com/Mokto/opengeocoding/issues/476)) ([3d65e3e](https://github.com/Mokto/opengeocoding/commit/3d65e3eed09263ba9c4ecd70b538104f13f703b4))
* keep answers inside the country, region or town a query states ([#469](https://github.com/Mokto/opengeocoding/issues/469)) ([9802fd1](https://github.com/Mokto/opengeocoding/commit/9802fd1be91d4900d322f4fc19af4ef2c66f5270))
* keep OSM houses far from any settlement, with their region and country ([#435](https://github.com/Mokto/opengeocoding/issues/435)) ([62b4277](https://github.com/Mokto/opengeocoding/commit/62b4277561b94f092a1e857bbd28726a96ce7080))
* preserve Japanese address administration and prefecture guards ([#477](https://github.com/Mokto/opengeocoding/issues/477)) ([0d14abc](https://github.com/Mokto/opengeocoding/commit/0d14abc7dbbe0b7346c6fd5a739f0fb03e021bfa))
* read addresses past a trailing label, a district or long town name, and fall back to the stated town ([#466](https://github.com/Mokto/opengeocoding/issues/466)) ([#467](https://github.com/Mokto/opengeocoding/issues/467)) ([7fa5073](https://github.com/Mokto/opengeocoding/commit/7fa50734aea2c85d22feb561d847699133842373))
* read Aruban and Curaçaoan house numbers before or after the street ([#457](https://github.com/Mokto/opengeocoding/issues/457)) ([e573dc7](https://github.com/Mokto/opengeocoding/commit/e573dc7019e13ee0c9841d3e1d93215b442c3c71))
* read Latvian register addresses part by part and file their streets and named houses as the register names them ([#433](https://github.com/Mokto/opengeocoding/issues/433)) ([33dade5](https://github.com/Mokto/opengeocoding/commit/33dade534b7800e1fa510b1df6bc5cde785656e6))
* read Thai addresses libpostal mislabels, and accept a house whose stated town is its province ([#458](https://github.com/Mokto/opengeocoding/issues/458)) ([d6cf041](https://github.com/Mokto/opengeocoding/commit/d6cf041733e27496837952c72c07f6332e8c6a2d))
* suggest every copy of a rural house with its country, and find the street named as written ([#451](https://github.com/Mokto/opengeocoding/issues/451)) ([a3e02db](https://github.com/Mokto/opengeocoding/commit/a3e02dbc7d2746b1a86b0209e17ae0e1dfb7731f))


### Performance Improvements

* parse each text once per request and build lookup memo keys from term bytes ([#464](https://github.com/Mokto/opengeocoding/issues/464)) ([ba96627](https://github.com/Mokto/opengeocoding/commit/ba96627f466a7b4180310a68a31959093d629864))
* read lookups from per-country words in one kind-ordered segment ([#465](https://github.com/Mokto/opengeocoding/issues/465)) ([b1ceb66](https://github.com/Mokto/opengeocoding/commit/b1ceb663f7eafad8e9eaa268192c037ea8fb913d))
* reuse lookup and document reads within a request ([#472](https://github.com/Mokto/opengeocoding/issues/472)) ([7205211](https://github.com/Mokto/opengeocoding/commit/7205211bdb4f1e6b9871e63117e34b4de284ec26))

## [1.5.0](https://github.com/Mokto/opengeocoding/compare/v1.4.1...v1.5.0) (2026-10-30)


### Features

* let the serving HPA take a scaling behavior, so new pods that pull the whole index can be added and removed slowly ([#447](https://github.com/Mokto/opengeocoding/issues/447)) ([3160751](https://github.com/Mokto/opengeocoding/commit/31607511a44f4e91b19913984ea12e486713cfcc))


### Bug Fixes

* suggest Thai houses typed with their village number or unit range ([#441](https://github.com/Mokto/opengeocoding/issues/441)) ([0c9d108](https://github.com/Mokto/opengeocoding/commit/0c9d108a630875658728b53adc21a16eabac3cf0))

## [1.4.1](https://github.com/Mokto/opengeocoding/compare/v1.4.0...v1.4.1) (2026-10-30)


### Bug Fixes

* stop an address whose rewrites lead back to it from recursing until the stack overflows ([#443](https://github.com/Mokto/opengeocoding/issues/443)) ([4bcc69c](https://github.com/Mokto/opengeocoding/commit/4bcc69c590d2640f082a2af0c3ffbbaf7d631a79))

## [1.4.0](https://github.com/Mokto/opengeocoding/compare/v1.3.0...v1.4.0) (2026-10-30)


### Features

* let a few OSM-panel losses pass the gold gate when far more locations are won ([#440](https://github.com/Mokto/opengeocoding/issues/440)) ([ed1e033](https://github.com/Mokto/opengeocoding/commit/ed1e033e9163b62a16611bb227da436c5a247a67))


### Bug Fixes

* store OSM buildings at their area centroid and prefer the postcode-matching house ([#436](https://github.com/Mokto/opengeocoding/issues/436)) ([345cc36](https://github.com/Mokto/opengeocoding/commit/345cc361e8cb51e903acd8f6e76f90dd68bd8872))
* suggest a house past a town's bigger namesakes abroad, or under the town a small island names all of itself after ([#438](https://github.com/Mokto/opengeocoding/issues/438)) ([40cc0bd](https://github.com/Mokto/opengeocoding/commit/40cc0bdd39e1b5efef77a3043101172f11bcbce5))

## [1.3.0](https://github.com/Mokto/opengeocoding/compare/v1.2.0...v1.3.0) (2026-10-30)


### Features

* read INEGI's DENUE establishments from before 2025 as Mexican houses ([#421](https://github.com/Mokto/opengeocoding/issues/421)) ([b9d3ee4](https://github.com/Mokto/opengeocoding/commit/b9d3ee45f2033b9e3d4154f3c83ba939148a67d2))


### Bug Fixes

* find a Mexican house under another main street type ([#424](https://github.com/Mokto/opengeocoding/issues/424)) ([89afa1a](https://github.com/Mokto/opengeocoding/commit/89afa1adb5848e67902c52a10be4a817ac347d03))
* read Taiwanese addresses written part by part as their commas say, and keep a 建 number prefix ([#432](https://github.com/Mokto/opengeocoding/issues/432)) ([145800f](https://github.com/Mokto/opengeocoding/commit/145800f181c7147b8f02f7f990e5d93bb46b0195))
* resolve Estonian addresses written county first, by farm name or with initials ([#414](https://github.com/Mokto/opengeocoding/issues/414)) ([e1757bb](https://github.com/Mokto/opengeocoding/commit/e1757bb6ec0194bcbe943eba845cd7fdb3a0e9e7))
* resolve Lithuanian addresses written municipality first, by village name or with given names spelt out ([#428](https://github.com/Mokto/opengeocoding/issues/428)) ([70687c4](https://github.com/Mokto/opengeocoding/commit/70687c4d74dc5468a7ee08bbbe71707fbad79ac2))
* resolve Slovenian addresses written with the municipality instead of a postcode ([#423](https://github.com/Mokto/opengeocoding/issues/423)) ([be83357](https://github.com/Mokto/opengeocoding/commit/be83357d813267625cd5f98a5234e4dc4bec7a17))
* store house longitudes to 15 cm and index Taiwan's 之 sub-numbers as their own houses ([#420](https://github.com/Mokto/opengeocoding/issues/420)) ([e04840e](https://github.com/Mokto/opengeocoding/commit/e04840e30d4ae40009c71a46d9c973671af8bb80))
* suggest a house when the text names a village beside its own, or a Thai district and province the index names otherwise ([#426](https://github.com/Mokto/opengeocoding/issues/426)) ([d8c01b1](https://github.com/Mokto/opengeocoding/commit/d8c01b170bd738a17807a10cafc897cf75b0b6f1))

## [1.2.0](https://github.com/Mokto/opengeocoding/compare/v1.1.0...v1.2.0) (2026-10-29)


### Features

* keep the landmark extracts' fetch through snapshot refreshes, and merge a clean snapshot refresh itself ([#392](https://github.com/Mokto/opengeocoding/issues/392)) ([ccb24f4](https://github.com/Mokto/opengeocoding/commit/ccb24f4aad82e66947230f6e45ac6a08bedb00db))


### Bug Fixes

* answer people place strings with the territory, town and district they name ([#395](https://github.com/Mokto/opengeocoding/issues/395)) ([00acdfc](https://github.com/Mokto/opengeocoding/commit/00acdfce49070fdd01085408dd9837d8544fe70d))
* let a town outreach a nearer hamlet in ReverseGeocode's locality answer ([#400](https://github.com/Mokto/opengeocoding/issues/400)) ([7fc562c](https://github.com/Mokto/opengeocoding/commit/7fc562c60260c0fe8755ec4188f8ec9a24f08f4b))
* mexican addresses in INEGI's standard order and in the stated state ([#399](https://github.com/Mokto/opengeocoding/issues/399)) ([183d257](https://github.com/Mokto/opengeocoding/commit/183d257ce464da9dcf14caa822c468a9f51fe4df))
* name the 2015 DENUE edition in its credit line ([#415](https://github.com/Mokto/opengeocoding/issues/415)) ([650d022](https://github.com/Mokto/opengeocoding/commit/650d022dbfd026a94e3dc0314b94df54edb9b199))
* read the Finnish addresses Ryhti names only in Swedish, which OpenAddresses publishes without a number ([#408](https://github.com/Mokto/opengeocoding/issues/408)) ([8b359fc](https://github.com/Mokto/opengeocoding/commit/8b359fc331b4af4143b57f5a8452135e08126b35))
* resolve Hong Kong addresses written with their territory, region, district and area ([#389](https://github.com/Mokto/opengeocoding/issues/389)) ([cd20a43](https://github.com/Mokto/opengeocoding/commit/cd20a43501c53c1945ff57b23a56b10750039075))
* suggest Hong Kong houses from whole addresses and Chinese roads typed with their number ([#396](https://github.com/Mokto/opengeocoding/issues/396)) ([a3fbcdd](https://github.com/Mokto/opengeocoding/commit/a3fbcdd134ad80129a832c1364d48c68bfcb6467))
* suggest Taiwan addresses that name Taiwan Province (台灣省) ([#407](https://github.com/Mokto/opengeocoding/issues/407)) ([edcfea4](https://github.com/Mokto/opengeocoding/commit/edcfea430508ec595bba052d6d0ac7c2a3947df7))

## [1.1.0](https://github.com/Mokto/opengeocoding/compare/v1.0.1...v1.1.0) (2026-10-28)


### Features

* share fetched sources across stores with a read-only sources mirror ([#386](https://github.com/Mokto/opengeocoding/issues/386)) ([c83cade](https://github.com/Mokto/opengeocoding/commit/c83cade9dafcbb6f21f49533e05e1d6a701705b6))
* stop answering in a different country or territory than the query states ([#382](https://github.com/Mokto/opengeocoding/issues/382)) ([7f02d3f](https://github.com/Mokto/opengeocoding/commit/7f02d3f92c53df996fc33d6c5c713f9cfed59cd5))


### Bug Fixes

* answer houses filed under a county named for the stated town's seat ([#358](https://github.com/Mokto/opengeocoding/issues/358)) ([#388](https://github.com/Mokto/opengeocoding/issues/388)) ([3ebf5b3](https://github.com/Mokto/opengeocoding/commit/3ebf5b3bd4f908c2d87c2cca596e2e0111b631cc))
* answer UK postcodes written with their local authority ([#359](https://github.com/Mokto/opengeocoding/issues/359)) ([#380](https://github.com/Mokto/opengeocoding/issues/380)) ([1f61af0](https://github.com/Mokto/opengeocoding/commit/1f61af0e7a45e838b9ad859f87c5f003b75fc3df))
* find houses behind two-script names, Palestinian Territory, spaced Eircodes and other misparses ([#358](https://github.com/Mokto/opengeocoding/issues/358)) ([#390](https://github.com/Mokto/opengeocoding/issues/390)) ([6c98eb3](https://github.com/Mokto/opengeocoding/commit/6c98eb37f6c1cf1e4d719f071c39524de9f1c997))
* find the house a town or empty answer misses with the completion lookup ([#358](https://github.com/Mokto/opengeocoding/issues/358)) ([#385](https://github.com/Mokto/opengeocoding/issues/385)) ([6b838bf](https://github.com/Mokto/opengeocoding/commit/6b838bf1224a83741b4a87fee60415c16b28c391))
* keep a complete source download from an earlier build while upstream has nothing newer ([#387](https://github.com/Mokto/opengeocoding/issues/387)) ([446c94d](https://github.com/Mokto/opengeocoding/commit/446c94da5b05a1bbb660aaf6ab7d692d2a342e52))
* suggest houses whose number carries a label (Plot, Lot, PT, Km) ([#378](https://github.com/Mokto/opengeocoding/issues/378)) ([bb7fcba](https://github.com/Mokto/opengeocoding/commit/bb7fcbaef438890688f2ec8e907e9e0ef8b89849))


### Performance Improvements

* build the world index about 40% faster ([#375](https://github.com/Mokto/opengeocoding/issues/375)) ([bcf1bcf](https://github.com/Mokto/opengeocoding/commit/bcf1bcfad20ab1e4c0b292fd1d8412f257c2443a))
* look up the places after the road once per suggestion, not once per number try ([#381](https://github.com/Mokto/opengeocoding/issues/381)) ([1c5bffb](https://github.com/Mokto/opengeocoding/commit/1c5bffbcb16f6b9c86d53063226ed383ee0a4691))

## [1.0.1](https://github.com/Mokto/opengeocoding/compare/v1.0.0...v1.0.1) (2026-10-28)


### Bug Fixes

* find Serbian houses written with a Cyrillic letter ([#356](https://github.com/Mokto/opengeocoding/issues/356)) ([#364](https://github.com/Mokto/opengeocoding/issues/364)) ([4ecf774](https://github.com/Mokto/opengeocoding/commit/4ecf774392f4c9109ba1a831a887a784893ea37d))
* free the build volume before downloading a new build's sources ([#376](https://github.com/Mokto/opengeocoding/issues/376)) ([fe9711a](https://github.com/Mokto/opengeocoding/commit/fe9711a58173053075e6fc0ba132f074b9016ec3))
* make index builds and reverse-lookup ties independent of arrival and segment order ([#372](https://github.com/Mokto/opengeocoding/issues/372)) ([f7d4a50](https://github.com/Mokto/opengeocoding/commit/f7d4a50725b281afbd97194396fb5ed1fc55e22a))
* retry a search without a postcode the index does not hold ([#365](https://github.com/Mokto/opengeocoding/issues/365)) ([9de8f4a](https://github.com/Mokto/opengeocoding/commit/9de8f4a9e8064cc050eff30b61671ffa27e129ea))

## [1.0.0](https://github.com/Mokto/opengeocoding/compare/v0.20.3...v1.0.0) (2026-10-28)


### Features

* read Korean shop-building addresses from the Small Enterprise and Market Service register ([#350](https://github.com/Mokto/opengeocoding/issues/350)) ([476a4f3](https://github.com/Mokto/opengeocoding/commit/476a4f3786dd8728ff6915a8b739a336eb915daf))


### Bug Fixes

* answer people-profile place strings in the country they state ([#369](https://github.com/Mokto/opengeocoding/issues/369)) ([2d6c288](https://github.com/Mokto/opengeocoding/commit/2d6c2880a12c500e401d2bd707801415d99b3aef))
* **deps:** update parquet's zstd for RUSTSEC-2026-0391 and document the unreachable connectrpc path ([#362](https://github.com/Mokto/opengeocoding/issues/362)) ([4d0febf](https://github.com/Mokto/opengeocoding/commit/4d0febfa443089e8705c90bcc78495feed13d8fc))
* find Estonian houses on streets written with tn, mnt or pst ([#366](https://github.com/Mokto/opengeocoding/issues/366)) ([29a42b1](https://github.com/Mokto/opengeocoding/commit/29a42b18fe3bad0b45a54b627d114dde5e1307ac)), closes [#354](https://github.com/Mokto/opengeocoding/issues/354)
* keep Korean land-lot aliases out of reverse lookups ([#370](https://github.com/Mokto/opengeocoding/issues/370)) ([925ce27](https://github.com/Mokto/opengeocoding/commit/925ce2796bb7ffd3cbaeb24f3cb357b9eda16be0))
* mirror an OpenAddresses layer the catalogue lists twice only once ([#367](https://github.com/Mokto/opengeocoding/issues/367)) ([2e04c82](https://github.com/Mokto/opengeocoding/commit/2e04c82287fa4548c50841499114ec3329176472))
* stop sealing corrupt OSM extracts from resumed downloads ([#373](https://github.com/Mokto/opengeocoding/issues/373)) ([33dd67c](https://github.com/Mokto/opengeocoding/commit/33dd67cace70b77330def775987dcf91b90a03c0))


### Performance Improvements

* halve the index builder's peak memory ([#371](https://github.com/Mokto/opengeocoding/issues/371)) ([6053415](https://github.com/Mokto/opengeocoding/commit/6053415134734fea615efd6533dfeefa87e5b258))
* lower the index builder's peak memory ([#368](https://github.com/Mokto/opengeocoding/issues/368)) ([958a928](https://github.com/Mokto/opengeocoding/commit/958a928aba85290527329da4936c4780fbe8b598))


### Documentation

* drop the experimental label for 1.0.0 and state what semver covers ([#352](https://github.com/Mokto/opengeocoding/issues/352)) ([e9e8ed6](https://github.com/Mokto/opengeocoding/commit/e9e8ed6dc73dd096bc28f801152c580c19f300ce))

## [0.20.3](https://github.com/Mokto/opengeocoding/compare/v0.20.2...v0.20.3) (2026-10-25)


### Bug Fixes

* index Overture release 2026-10-21.0 ([#334](https://github.com/Mokto/opengeocoding/issues/334)) ([229ee49](https://github.com/Mokto/opengeocoding/commit/229ee493f6ae439a7801e7229f55e7898179c9e5))

## [0.20.2](https://github.com/Mokto/opengeocoding/compare/v0.20.1...v0.20.2) (2026-10-25)


### Bug Fixes

* find Korean houses whose 리 the data puts outside the stated 읍 or 면 ([#337](https://github.com/Mokto/opengeocoding/issues/337)) ([d09301b](https://github.com/Mokto/opengeocoding/commit/d09301b89ea7f354b0aeeff0fa2ba84e4892964e))
* read Kosovo addresses, suggest Palestinian houses under Palestine, and index Bermuda, the Falklands, Jersey, Guernsey and the Isle of Man from OSM ([#342](https://github.com/Mokto/opengeocoding/issues/342)) ([9bd987a](https://github.com/Mokto/opengeocoding/commit/9bd987a537f84bb1ecdc811de5972be9461974bc))
* suggest Bogotá houses by their plate, as the register keys them ([#336](https://github.com/Mokto/opengeocoding/issues/336)) ([0f62cf2](https://github.com/Mokto/opengeocoding/commit/0f62cf2d017b37563dc89be06f82279e99e366d4))
* suggest houses of whole addresses written country-first, without commas or a letter off, with a Belgian box or a Brazilian state ([#344](https://github.com/Mokto/opengeocoding/issues/344)) ([855d212](https://github.com/Mokto/opengeocoding/commit/855d212371a7dab8b7014f833964538754050341)), closes [#333](https://github.com/Mokto/opengeocoding/issues/333)
* update tokio for I/O safety advisory ([#347](https://github.com/Mokto/opengeocoding/issues/347)) ([5e2cc5d](https://github.com/Mokto/opengeocoding/commit/5e2cc5d2820714079bf670b82ff76fe7f8ecf389))


### Performance Improvements

* try a Colombian plate once the street lacks the written house ([#339](https://github.com/Mokto/opengeocoding/issues/339)) ([a491c60](https://github.com/Mokto/opengeocoding/commit/a491c6087cc48e65fbfdbf1fb2727e6e76e3286b))

## [0.20.1](https://github.com/Mokto/opengeocoding/compare/v0.20.0...v0.20.1) (2026-10-22)


### Bug Fixes

* do not suggest another village's house when a place is left out of a full address ([#331](https://github.com/Mokto/opengeocoding/issues/331)) ([08b7372](https://github.com/Mokto/opengeocoding/commit/08b7372786ce3e6efdeb7eed0301c5ef2412f500))
* read Angola, Dominica and Congo as themselves, drop calling codes written as postcodes, and suggest houses past an extra place ([#329](https://github.com/Mokto/opengeocoding/issues/329)) ([7351483](https://github.com/Mokto/opengeocoding/commit/7351483ceb94e9f8cf800345e592b5a3d7a2aa77))
* spanish house extensions and address-area queries in search and suggest ([#322](https://github.com/Mokto/opengeocoding/issues/322)) ([c6c8810](https://github.com/Mokto/opengeocoding/commit/c6c8810a5da0ead21da4636a25e455508f40ace1))
* suggest Italian addresses written with a province sigla or a frazione ([#326](https://github.com/Mokto/opengeocoding/issues/326)) ([008aad0](https://github.com/Mokto/opengeocoding/commit/008aad086cc3b03bb30931e8c93db383fd6df5f8))

## [0.20.0](https://github.com/Mokto/opengeocoding/compare/v0.19.0...v0.20.0) (2026-10-22)


### Features

* report each source mirror's progress in files ([#309](https://github.com/Mokto/opengeocoding/issues/309)) ([f575847](https://github.com/Mokto/opengeocoding/commit/f5758479ee90c4ef7b6660302b4b6c0500bb6175))


### Bug Fixes

* **deps:** update non-major dependencies ([#316](https://github.com/Mokto/opengeocoding/issues/316)) ([04f9f6d](https://github.com/Mokto/opengeocoding/commit/04f9f6d63827f8721e8ecffdbdacbf82fc765044))
* find Berlin's lettered houses and numbered streets ([#307](https://github.com/Mokto/opengeocoding/issues/307)) ([83044da](https://github.com/Mokto/opengeocoding/commit/83044dacf3f3cc5ef1943757fcf2d510e66ff001))
* find Italian civic numbers with an exponent and addresses that name a frazione ([#321](https://github.com/Mokto/opengeocoding/issues/321)) ([188b351](https://github.com/Mokto/opengeocoding/commit/188b3516d1013252e8170edc4426e74c9b8bb718))
* read the country libpostal takes for a road after a postcode (Albania, North Macedonia) ([#317](https://github.com/Mokto/opengeocoding/issues/317)) ([8384799](https://github.com/Mokto/opengeocoding/commit/83847997b4f540c1bc179d4a7a29479c8e4e7321))
* suggest Egyptian addresses written with hamza variants and district prefixes ([#315](https://github.com/Mokto/opengeocoding/issues/315)) ([e8d9814](https://github.com/Mokto/opengeocoding/commit/e8d9814de47bf230d38e8d5a6ecc62c65d895990))
* suggest US addresses with units, state codes and ZIP+4, and UK postcodes with their district ([#320](https://github.com/Mokto/opengeocoding/issues/320)) ([5e1ebdf](https://github.com/Mokto/opengeocoding/commit/5e1ebdf4d706d792f88d4cdf1de1fb2d75ea7a85))
* time gold speed cases only after the suggestion warm-up ([#319](https://github.com/Mokto/opengeocoding/issues/319)) ([4a9b0bb](https://github.com/Mokto/opengeocoding/commit/4a9b0bb61998207270d68ee9818904bc9fd4471e))

## [0.19.0](https://github.com/Mokto/opengeocoding/compare/v0.18.1...v0.19.0) (2026-10-21)


### Features

* add a Berlin house-coordinate gold corpus for Germany ([#304](https://github.com/Mokto/opengeocoding/issues/304)) ([2810c15](https://github.com/Mokto/opengeocoding/commit/2810c153b12d04a17af8f26f216cbf88b772eb28))
* split every country's gold pass rates by evidence and keep a history in the nightly issue ([#297](https://github.com/Mokto/opengeocoding/issues/297)) ([0eca74f](https://github.com/Mokto/opengeocoding/commit/0eca74fb0ef58785b247e1d25bf9528cfacb8686))


### Bug Fixes

* fetch an OSM extract added under a sealed snapshot on its own ([#308](https://github.com/Mokto/opengeocoding/issues/308)) ([577440b](https://github.com/Mokto/opengeocoding/commit/577440b0677296dc51a01149c23b03ef0ea46323))
* index OSM addresses for Kosovo, Serbia and the Antilles ([#301](https://github.com/Mokto/opengeocoding/issues/301)) ([6dcf747](https://github.com/Mokto/opengeocoding/commit/6dcf747b0350c979b1f76161ca21097f80ae4532))
* index Uruguay's OSM addresses ([#303](https://github.com/Mokto/opengeocoding/issues/303)) ([a6229da](https://github.com/Mokto/opengeocoding/commit/a6229dae3be1a1da4ff2795466ccafaaaad9dab9))
* suggest a Luxembourg house when the postcode is written after the town ([#305](https://github.com/Mokto/opengeocoding/issues/305)) ([d397ffa](https://github.com/Mokto/opengeocoding/commit/d397ffae393af6b65608d78fccd5ad587720300b))

## [0.18.1](https://github.com/Mokto/opengeocoding/compare/v0.18.0...v0.18.1) (2026-10-21)


### Bug Fixes

* delete an earlier build's sources from a kept scratch volume ([#259](https://github.com/Mokto/opengeocoding/issues/259)) ([f3b90f1](https://github.com/Mokto/opengeocoding/commit/f3b90f1a32afa941f7e8bc12af72da370eb1ac90))
* **deps:** update rustls, rustls-webpki and webpki roots for RUSTSEC-2026-0346 to 0349 and 0381 to 0383 ([0b331b3](https://github.com/Mokto/opengeocoding/commit/0b331b35dbeed0edd4d8a9ab1c113bb6541c66aa))
* find Arabic houses written with the number before the street ([#262](https://github.com/Mokto/opengeocoding/issues/262)) ([d205d6d](https://github.com/Mokto/opengeocoding/commit/d205d6d7031ef50b559e106c0211f4b840944839))
* find Czech houses by orientation number alone and by č.p. or č.ev. mark ([#260](https://github.com/Mokto/opengeocoding/issues/260)) ([454ed5b](https://github.com/Mokto/opengeocoding/commit/454ed5bc1ad90e547eadf180afcc3560411fbacc))
* find Irish provinces by name and keep Wallis and Futuna district codes ([#167](https://github.com/Mokto/opengeocoding/issues/167)) ([#251](https://github.com/Mokto/opengeocoding/issues/251)) ([8307ab0](https://github.com/Mokto/opengeocoding/commit/8307ab09eb58e035684ad034470402c56fb359b5))
* index Brazil's OSM addresses ([#284](https://github.com/Mokto/opengeocoding/issues/284)) ([15c66ce](https://github.com/Mokto/opengeocoding/commit/15c66ce6b4406c2d0abd221bcd899fec94cf1ef4))


### Performance Improvements

* trust hard-linked store files by size instead of rehashing them ([#255](https://github.com/Mokto/opengeocoding/issues/255)) ([d17f3b5](https://github.com/Mokto/opengeocoding/commit/d17f3b568e0ca9f2230c15688247dc80e09c93ab))

## [0.18.0](https://github.com/Mokto/opengeocoding/compare/v0.17.1...v0.18.0) (2026-10-21)


### Features

* find houses the parse misses in Indian and other civic-number addresses ([#244](https://github.com/Mokto/opengeocoding/issues/244)) ([dc63545](https://github.com/Mokto/opengeocoding/commit/dc635458a347bdfea4ae0835c3098503939b0e80))


### Bug Fixes

* find Bogotá houses on a road whose name another locality shares ([#246](https://github.com/Mokto/opengeocoding/issues/246)) ([0b93cbd](https://github.com/Mokto/opengeocoding/commit/0b93cbd7d8c471fcdd9906065c36f84f73ed693a))
* find Bogotá houses written with plate numbers and avenue road types ([#236](https://github.com/Mokto/opengeocoding/issues/236)) ([8298239](https://github.com/Mokto/opengeocoding/commit/82982395fed3f89227f3ffa9573dd8d55401f160))
* find New Zealand houses by their town, a number after the road and an unheld postcode ([#247](https://github.com/Mokto/opengeocoding/issues/247)) ([e8a18f9](https://github.com/Mokto/opengeocoding/commit/e8a18f9e31e6cc8d4eace56fbf74a1fb3770e3c4))
* find Taiwanese houses written with Taiwan Province or a number after the road ([#250](https://github.com/Mokto/opengeocoding/issues/250)) ([519c5c9](https://github.com/Mokto/opengeocoding/commit/519c5c9637f8ca732757ba78a5da0f3898dc81b4))
* index Finland's OpenStreetMap addresses ([#249](https://github.com/Mokto/opengeocoding/issues/249)) ([7a6beca](https://github.com/Mokto/opengeocoding/commit/7a6beca61e4d3359e498bbbbc644f7988ec7cb78))
* index OSM addresses for Chile, Colombia, Mexico, Portugal and Taiwan ([#233](https://github.com/Mokto/opengeocoding/issues/233)) ([87f788e](https://github.com/Mokto/opengeocoding/commit/87f788e64da1119715a1e9563c3b0b78be86f42e))
* let a postcode and town state the country a query leaves out ([#242](https://github.com/Mokto/opengeocoding/issues/242)) ([2121761](https://github.com/Mokto/opengeocoding/commit/21217610620963f732bf2b51bb3bd55fbd099a45))
* spanish address search: place cadastre points, match registry street spellings, tell villages apart ([#226](https://github.com/Mokto/opengeocoding/issues/226)) ([403b6ef](https://github.com/Mokto/opengeocoding/commit/403b6ef18e8f511ccd9683a295e10aa6bd225f8e))
* suggest houses for a town that is part of their municipality, within the typed postcode ([#243](https://github.com/Mokto/opengeocoding/issues/243)) ([f654284](https://github.com/Mokto/opengeocoding/commit/f65428461aa20208ac1a6d4f77a505f052d3209c))
* suggest houses whose number keeps a space before its letter ([#248](https://github.com/Mokto/opengeocoding/issues/248)) ([bf4fd3a](https://github.com/Mokto/opengeocoding/commit/bf4fd3aa2cca85b10b04a356f2f6cb4b396e84de))
* take an extract moved between the OSM lists from the other sealed mirror ([#240](https://github.com/Mokto/opengeocoding/issues/240)) ([fafe73b](https://github.com/Mokto/opengeocoding/commit/fafe73b0349b675d9b6e586bdde23a1685344d39))


### Performance Improvements

* **evaluate:** load the direct index and probe grpcurl while the service starts ([#235](https://github.com/Mokto/opengeocoding/issues/235)) ([50036a3](https://github.com/Mokto/opengeocoding/commit/50036a3f1880f401f3d3fbf2ce91616c63450aa7))
* read landmark extracts beside the build's other passes ([#241](https://github.com/Mokto/opengeocoding/issues/241)) ([70cb37b](https://github.com/Mokto/opengeocoding/commit/70cb37b141b1c6935cd354c52679591f46360844))

## [0.17.1](https://github.com/Mokto/opengeocoding/compare/v0.17.0...v0.17.1) (2026-10-20)


### Bug Fixes

* answer Canadian suffixed civic numbers and French street directions ([#230](https://github.com/Mokto/opengeocoding/issues/230)) ([a0da3e0](https://github.com/Mokto/opengeocoding/commit/a0da3e07327673e05f8d55a1604fc6a72c1d2ab1))
* index Japan's OpenStreetMap addresses ([#228](https://github.com/Mokto/opengeocoding/issues/228)) ([8d50bdd](https://github.com/Mokto/opengeocoding/commit/8d50bdd82c78052a03b6291097d57320c3b70ae2))
* read a Japanese town or road and its number in either order ([#229](https://github.com/Mokto/opengeocoding/issues/229)) ([8efeafa](https://github.com/Mokto/opengeocoding/commit/8efeafa1ac5226416148aff821ad2db84b887947))
* resolve and suggest Portuguese addresses as they are usually written ([#231](https://github.com/Mokto/opengeocoding/issues/231)) ([43cc3e8](https://github.com/Mokto/opengeocoding/commit/43cc3e8914ef736e5bed48c0253fbf176ff64548))
* resolve AU streets written before their number to the right street ([#223](https://github.com/Mokto/opengeocoding/issues/223)) ([00818d1](https://github.com/Mokto/opengeocoding/commit/00818d198f9627e6e0fd55da0bedbadde1cae0dd))

## [0.17.0](https://github.com/Mokto/opengeocoding/compare/v0.16.0...v0.17.0) (2026-10-20)


### Features

* add a 48-market OSM address source-consistency benchmark to gold ([#219](https://github.com/Mokto/opengeocoding/issues/219)) ([7a02601](https://github.com/Mokto/opengeocoding/commit/7a02601cfd50b6cc3034febcfada7075c4daa6ae))
* import historical memberships from official datasets ([#218](https://github.com/Mokto/opengeocoding/issues/218)) ([5db596c](https://github.com/Mokto/opengeocoding/commit/5db596c5982ed35eb5056281c782c76f4321fee9)), closes [#216](https://github.com/Mokto/opengeocoding/issues/216)
* resolve and suggest Australian unit, state-code and suburb addresses ([#215](https://github.com/Mokto/opengeocoding/issues/215)) ([98595d0](https://github.com/Mokto/opengeocoding/commit/98595d0f8b7fe68d98b1bdc222cb0ea20edd31e6))
* show country names and pass-rate percentages in the gold diff country table ([#221](https://github.com/Mokto/opengeocoding/issues/221)) ([2d5b95d](https://github.com/Mokto/opengeocoding/commit/2d5b95d4141e02616f58bec4dcbb2aabd8f17a03))


### Bug Fixes

* answer Polish village, ul.-prefixed and ulica-named street addresses with the exact house ([#211](https://github.com/Mokto/opengeocoding/issues/211)) ([8240db2](https://github.com/Mokto/opengeocoding/commit/8240db2183b7626d6feabc338c52c257ad53183b))
* find Portuguese houses under the national register's abbreviated street names ([#224](https://github.com/Mokto/opengeocoding/issues/224)) ([94e6674](https://github.com/Mokto/opengeocoding/commit/94e6674c7128bcd055e37c5a21a908736488edf2))
* suggest houses on date-named roads and keep the best street part first ([#213](https://github.com/Mokto/opengeocoding/issues/213)) ([ef1d055](https://github.com/Mokto/opengeocoding/commit/ef1d0553f0b41e057b40cc294a79e9e2f42a6a1e))


### Performance Improvements

* time a 2,000-case sample and check the rest of the gold suite 16 at a time ([#217](https://github.com/Mokto/opengeocoding/issues/217)) ([62345f3](https://github.com/Mokto/opengeocoding/commit/62345f3c3ca04963b4888c060111591a7ffe8e98))

## [0.16.0](https://github.com/Mokto/opengeocoding/compare/v0.15.0...v0.16.0) (2026-10-20)


### Features

* add Canadian and Polish registry gold corpora ([#207](https://github.com/Mokto/opengeocoding/issues/207)) ([6ef3b5a](https://github.com/Mokto/opengeocoding/commit/6ef3b5a30a90791474900be48cdad23b2e00427a))
* recover places through reviewed historical memberships ([#198](https://github.com/Mokto/opengeocoding/issues/198)) ([3671e1c](https://github.com/Mokto/opengeocoding/commit/3671e1c8cb17b08bf14168c5077aa9b230038395))
* report passing checks per expected country in the gold diff ([#212](https://github.com/Mokto/opengeocoding/issues/212)) ([8cbb358](https://github.com/Mokto/opengeocoding/commit/8cbb3589ac4d5caae9296e61b16741e2ef7b8312))
* suggest native Taipei buildings with unverified floors ([#205](https://github.com/Mokto/opengeocoding/issues/205)) ([dc7dca3](https://github.com/Mokto/opengeocoding/commit/dc7dca30ba16e1bce19a92337955296c11892a9a))


### Bug Fixes

* complete addresses with joined city and region qualifiers ([#214](https://github.com/Mokto/opengeocoding/issues/214)) ([f9b47dd](https://github.com/Mokto/opengeocoding/commit/f9b47dd0ff3855b2732e03e9600d4bd22a77d66e))
* recover Canadian unit-address buildings ([#209](https://github.com/Mokto/opengeocoding/issues/209)) ([02d0d3f](https://github.com/Mokto/opengeocoding/commit/02d0d3f2d1df6fe2178d95fdc6d255fa283ad3a4))
* resolve and suggest remaining Danish unit and supplementary-place addresses ([#210](https://github.com/Mokto/opengeocoding/issues/210)) ([a98637c](https://github.com/Mokto/opengeocoding/commit/a98637c312d69e37c1501bb19313b735eafadb25))
* resolve Danish floor and door addresses to their building's house ([#206](https://github.com/Mokto/opengeocoding/issues/206)) ([6116516](https://github.com/Mokto/opengeocoding/commit/611651668a0ad28fb381e01234ab450234ea4895))
* retain New Zealand unit addresses from source fields ([#204](https://github.com/Mokto/opengeocoding/issues/204)) ([9b32941](https://github.com/Mokto/opengeocoding/commit/9b3294106c6ac35c39b80714792a528fc8a870fc))

## [0.15.0](https://github.com/Mokto/opengeocoding/compare/v0.14.0...v0.15.0) (2026-10-19)


### Features

* add Australian, Danish and Spanish registry gold corpora ([#202](https://github.com/Mokto/opengeocoding/issues/202)) ([7f3e72b](https://github.com/Mokto/opengeocoding/commit/7f3e72b555d6bd1b8866ab5e155a85443eb197eb))
* add Belgian, New Zealand, Taipei and Bogota registry gold corpora ([#190](https://github.com/Mokto/opengeocoding/issues/190)) ([96dc059](https://github.com/Mokto/opengeocoding/commit/96dc059dd631c4a5d93552d0bd88e29485389caa))


### Bug Fixes

* native Taipei addresses abstaining or returning Taiwan's centroid ([#201](https://github.com/Mokto/opengeocoding/issues/201)) ([8055894](https://github.com/Mokto/opengeocoding/commit/8055894616655fdbff0149de6c97dbcad7792877))
* repair New Zealand suburb and town comma addresses ([#200](https://github.com/Mokto/opengeocoding/issues/200)) ([5e96fbe](https://github.com/Mokto/opengeocoding/commit/5e96fbe74c60bd5bb2d290559047a6b8635502fa))

## [0.14.0](https://github.com/Mokto/opengeocoding/compare/v0.13.0...v0.14.0) (2026-10-19)


### Features

* add exact suggestion retrieval ([#191](https://github.com/Mokto/opengeocoding/issues/191)) ([097e167](https://github.com/Mokto/opengeocoding/commit/097e167521c3bbd6f1ce4aa777b95f2bc088de1a))

## [0.13.0](https://github.com/Mokto/opengeocoding/compare/v0.12.1...v0.13.0) (2026-10-19)


### Features

* resolve "South Denmark" as the Danish region DK-83 ([#187](https://github.com/Mokto/opengeocoding/issues/187)) ([69dcf9a](https://github.com/Mokto/opengeocoding/commit/69dcf9a82fdc7d9ce0a7f8607b39c8d1ce8558b5))


### Bug Fixes

* recover remaining source-backed postal-town houses ([#186](https://github.com/Mokto/opengeocoding/issues/186)) ([589c018](https://github.com/Mokto/opengeocoding/commit/589c018964ac3183efe3bf15c6a8b1384e2688ef))
* resolve native Korean road and land-lot addresses within their administrative hierarchy ([#184](https://github.com/Mokto/opengeocoding/issues/184)) ([a165cab](https://github.com/Mokto/opengeocoding/commit/a165cabff55336cddf017f12d3cad3e4303081b7))
* resolve subdivision-coded place names and correct Zallaq's region ([#189](https://github.com/Mokto/opengeocoding/issues/189)) ([a672736](https://github.com/Mokto/opengeocoding/commit/a6727368e17b7468624fdefacf5346809d05084b))

## [0.12.1](https://github.com/Mokto/opengeocoding/compare/v0.12.0...v0.12.1) (2026-10-19)


### Bug Fixes

* recover dotted str. compounds, damaged strasse suffixes and Straat/Street in road lookup ([#181](https://github.com/Mokto/opengeocoding/issues/181)) ([9794a6d](https://github.com/Mokto/opengeocoding/commit/9794a6d15865376a346e6f7a3a953c3c925e9ce0))
* stop foreign settlements and conflicting parents in import assignment ([#179](https://github.com/Mokto/opengeocoding/issues/179)) ([0491e8f](https://github.com/Mokto/opengeocoding/commit/0491e8f9f7f5a3e13c455801e1f2bd34bde7dbbc))

## [0.12.0](https://github.com/Mokto/opengeocoding/compare/v0.11.1...v0.12.0) (2026-10-18)


### Features

* add offline competitor geocoding comparisons and scorecard ([#144](https://github.com/Mokto/opengeocoding/issues/144)) ([cfc2780](https://github.com/Mokto/opengeocoding/commit/cfc2780e77209297c8455cc8e97d99d067ac98f7))
* add project-local wait_for_gold tool and /gold-loop command for pi ([#183](https://github.com/Mokto/opengeocoding/issues/183)) ([70d1c05](https://github.com/Mokto/opengeocoding/commit/70d1c05fb27186b78d2cc350f84b05b1bd0a1b33))


### Bug Fixes

* correct stale Isa Town region and document unresolved Dairy Lane and Ikorodu Road gold conflicts ([#180](https://github.com/Mokto/opengeocoding/issues/180)) ([dbd46f3](https://github.com/Mokto/opengeocoding/commit/dbd46f3a17fea72dca75b5966887d91dc47aeacd))
* recover indexed place names with scoped qualifiers ([#178](https://github.com/Mokto/opengeocoding/issues/178)) ([aa347e9](https://github.com/Mokto/opengeocoding/commit/aa347e9d34d53d74a4a7f1ff26f29b01bf76625c))

## [0.11.1](https://github.com/Mokto/opengeocoding/compare/v0.11.0...v0.11.1) (2026-10-18)


### Bug Fixes

* keep Danish buildings in autocomplete when a floor suffix is typed ([#171](https://github.com/Mokto/opengeocoding/issues/171)) ([32d1e3f](https://github.com/Mokto/opengeocoding/commit/32d1e3fe299f5782860c7d33a162b2d649958efc))
* keep source postal towns apart from settlement ancestry ([#176](https://github.com/Mokto/opengeocoding/issues/176)) ([7c84e75](https://github.com/Mokto/opengeocoding/commit/7c84e7540f3cf5913ed6bb406ac0e02d369ecd77))
* lower confidence on unexplained roads, recover invalid postcodes, prefer named county ([#172](https://github.com/Mokto/opengeocoding/issues/172)) ([4e2a3d7](https://github.com/Mokto/opengeocoding/commit/4e2a3d782a5732fa8d8d8263fb2855a88419b6da))
* recover country-scoped road abbreviations in SearchAddress ([#175](https://github.com/Mokto/opengeocoding/issues/175)) ([a728336](https://github.com/Mokto/opengeocoding/commit/a728336c1dece1aa8acddce4161c93cb60c8b7c8))
* resolve qualified Norwegian/Dutch road abbreviations and Dutch postcode letters ([#177](https://github.com/Mokto/opengeocoding/issues/177)) ([f7a6727](https://github.com/Mokto/opengeocoding/commit/f7a6727a611ba0d0290291735f736348d6219d20))
* suggest houses when a comma follows the house number ([#174](https://github.com/Mokto/opengeocoding/issues/174)) ([fa25879](https://github.com/Mokto/opengeocoding/commit/fa258795c1dd5667e7ad72483b917852954193d9))

## [0.11.0](https://github.com/Mokto/opengeocoding/compare/v0.10.1...v0.11.0) (2026-10-17)


### Features

* add opt-in SearchAddress diagnostic logging ([#162](https://github.com/Mokto/opengeocoding/issues/162)) ([7e6bd24](https://github.com/Mokto/opengeocoding/commit/7e6bd24df0c1ee25eafa6d53f6aca361cb8ade59))


### Bug Fixes

* corroborate house towns with indexed locality aliases ([#158](https://github.com/Mokto/opengeocoding/issues/158)) ([3960f49](https://github.com/Mokto/opengeocoding/commit/3960f49aae6f2ce1366106edc3000a85287a7827))
* fall back when a house's postcode contradicts the requested one on the same street ([#156](https://github.com/Mokto/opengeocoding/issues/156)) ([40425d8](https://github.com/Mokto/opengeocoding/commit/40425d89902c0f428ae67bfe0515dc39315199bb))

## [0.10.1](https://github.com/Mokto/opengeocoding/compare/v0.10.0...v0.10.1) (2026-10-17)


### Bug Fixes

* break equal-distance house ties by street id, not index layout ([#150](https://github.com/Mokto/opengeocoding/issues/150)) ([50818f6](https://github.com/Mokto/opengeocoding/commit/50818f6c5b61f9b7f6cdcd02b19bb134bc2e7871))
* complete native and numeric places and qualified postcodes ([#154](https://github.com/Mokto/opengeocoding/issues/154)) ([740be6d](https://github.com/Mokto/opengeocoding/commit/740be6d9cfebeecbc28efd25d695ae8ac7c18f61))
* registry address misses in France, Norway and Switzerland ([#151](https://github.com/Mokto/opengeocoding/issues/151)) ([8460735](https://github.com/Mokto/opengeocoding/commit/8460735f5d991c486456b61f11192eb4dfe69238))

## [0.10.0](https://github.com/Mokto/opengeocoding/compare/v0.9.0...v0.10.0) (2026-10-17)


### Features

* add France, Norway and Switzerland registry samples to the gold suite and report added-case rates ([#146](https://github.com/Mokto/opengeocoding/issues/146)) ([1e3d786](https://github.com/Mokto/opengeocoding/commit/1e3d786783222b844872ac414a0ff24a7d45dcc7))
* add opt-in landmark suggestions to SuggestAddress ([#142](https://github.com/Mokto/opengeocoding/issues/142)) ([6667600](https://github.com/Mokto/opengeocoding/commit/66676001ce96eeaa975313f9010e790f5be0b13d))


### Bug Fixes

* corroborate index-recognized postcodes conservatively ([#147](https://github.com/Mokto/opengeocoding/issues/147)) ([4ef106a](https://github.com/Mokto/opengeocoding/commit/4ef106ad821403436adec3f306e6e24f01256262))
* evaluate chart-only pull requests ([#149](https://github.com/Mokto/opengeocoding/issues/149)) ([295e196](https://github.com/Mokto/opengeocoding/commit/295e196a29ad9c35e8b5a9c332b2710a60f066dd))
* match neighbourhood names as the town and build staging from the exact PR head ([#145](https://github.com/Mokto/opengeocoding/issues/145)) ([5ef0e34](https://github.com/Mokto/opengeocoding/commit/5ef0e34db55273e641570b227730b10f04143a41))

## [0.9.0](https://github.com/Mokto/opengeocoding/compare/v0.8.0...v0.9.0) (2026-10-17)


### Features

* answer ResolveRegion from containing administrative polygons ([#138](https://github.com/Mokto/opengeocoding/issues/138)) ([d1857f1](https://github.com/Mokto/opengeocoding/commit/d1857f1e1e661953bc47ca12a02e8bca9e464534))
* answer ReverseGeocode with the nearest street when no house is in range ([#137](https://github.com/Mokto/opengeocoding/issues/137)) ([fbcd914](https://github.com/Mokto/opengeocoding/commit/fbcd91447ebdca1867fb126f10a3facb32f7bb74))
* measure house-number coverage and fill gaps from Overture places ([#143](https://github.com/Mokto/opengeocoding/issues/143)) ([abc5aa2](https://github.com/Mokto/opengeocoding/commit/abc5aa23bb16005d4a64db64a1045c7bc7f47e6e))
* SuggestAddress typo tolerance, focus position bias and later words of names ([#139](https://github.com/Mokto/opengeocoding/issues/139)) ([ce8e15d](https://github.com/Mokto/opengeocoding/commit/ce8e15d66bda68fcc4c61b7cab052963b4e7f94c)), closes [#135](https://github.com/Mokto/opengeocoding/issues/135)


### Bug Fixes

* answer city+postcode queries a foreign postcode site would drop ([#128](https://github.com/Mokto/opengeocoding/issues/128)) ([8eecc74](https://github.com/Mokto/opengeocoding/commit/8eecc74ff8dc3a0370e119ab8df3f1a3ad72f01d))
* list the four Irish provinces as regions and return them in answers ([#129](https://github.com/Mokto/opengeocoding/issues/129)) ([2d0c902](https://github.com/Mokto/opengeocoding/commit/2d0c90273993ccb8310b5e7a32c3260725477d8f))
* set TCP_NODELAY on RPC connections ([#131](https://github.com/Mokto/opengeocoding/issues/131)) ([15c9090](https://github.com/Mokto/opengeocoding/commit/15c90908de70534584fc4f7d299b9d16b722172b))


### Performance Improvements

* hard-link published and pulled directories in a local store ([#140](https://github.com/Mokto/opengeocoding/issues/140)) ([644a34c](https://github.com/Mokto/opengeocoding/commit/644a34c54d39c567ca77edb27acbee497751b86a))

## [0.8.0](https://github.com/Mokto/opengeocoding/compare/v0.7.2...v0.8.0) (2026-10-16)


### ⚠ BREAKING CHANGES

* rename service to opengeocoding.OpenGeocoding ([#125](https://github.com/Mokto/opengeocoding/issues/125))

### Features

* rename service to opengeocoding.OpenGeocoding ([#125](https://github.com/Mokto/opengeocoding/issues/125)) ([7c25390](https://github.com/Mokto/opengeocoding/commit/7c253905f1db0ef01fb37b69ffed137ef1ee8b59))

## [0.7.2](https://github.com/Mokto/opengeocoding/compare/v0.7.1...v0.7.2) (2026-10-16)


### Bug Fixes

* hand a build Job an earlier leader created over to Argo CD ([#120](https://github.com/Mokto/opengeocoding/issues/120)) ([1513604](https://github.com/Mokto/opengeocoding/commit/1513604299c1da6fe41dc63d72c00276411635a2))
* nest the build Job and serving Deployment under the workloads ConfigMap in Argo CD ([#122](https://github.com/Mokto/opengeocoding/issues/122)) ([ad34892](https://github.com/Mokto/opengeocoding/commit/ad348928317046740f6b8fe20dcec3630126aa42))

## [0.7.1](https://github.com/Mokto/opengeocoding/compare/v0.7.0...v0.7.1) (2026-10-16)


### Bug Fixes

* **chart:** load the build Job's libpostal models from libpostal's data dir ([#119](https://github.com/Mokto/opengeocoding/issues/119)) ([93a5034](https://github.com/Mokto/opengeocoding/commit/93a5034243bcc266d5e5a909eb0ca8bdc05d3b10))
* show the leader's build Job and serving Deployment as top-level Argo CD resources ([#116](https://github.com/Mokto/opengeocoding/issues/116)) ([d7fb236](https://github.com/Mokto/opengeocoding/commit/d7fb236197b9b3835061cd541b6145ff602b3ad8))
* stop the evaluated service where no kill binary is installed ([#118](https://github.com/Mokto/opengeocoding/issues/118)) ([c201cfa](https://github.com/Mokto/opengeocoding/commit/c201cfaffe4153c859a3e21da61df7a59ff327a7))

## [0.7.0](https://github.com/Mokto/opengeocoding/compare/v0.6.0...v0.7.0) (2026-10-16)


### Features

* add GeoNames populated places where Overture has none nearby ([#105](https://github.com/Mokto/opengeocoding/issues/105)) ([0a865e6](https://github.com/Mokto/opengeocoding/commit/0a865e666ba311904d0576237dfba8916b7b2542))
* **chart:** build the index and roll out serving from an in-cluster leader ([#99](https://github.com/Mokto/opengeocoding/issues/99)) ([edb90b9](https://github.com/Mokto/opengeocoding/commit/edb90b99bdbbe2603dc698d0e5e19d81d638c899))
* number the build log's phases and report transfer progress ([#100](https://github.com/Mokto/opengeocoding/issues/100)) ([aab0cd2](https://github.com/Mokto/opengeocoding/commit/aab0cd21dbf538712c2cc349cd8af78b1d22b745))


### Bug Fixes

* build the leader with the progress module that store.rs now needs ([#107](https://github.com/Mokto/opengeocoding/issues/107)) ([89ab9b9](https://github.com/Mokto/opengeocoding/commit/89ab9b977a323ff5d0976f2512c1162b6117ddaa))
* **chart:** keep the build Job's libpostal models on the scratch volume ([#97](https://github.com/Mokto/opengeocoding/issues/97)) ([a528181](https://github.com/Mokto/opengeocoding/commit/a528181c044ee64f6d69540ec64256ce63091c1d))
* hide unchanged evaluation check tables ([#113](https://github.com/Mokto/opengeocoding/issues/113)) ([49e66f3](https://github.com/Mokto/opengeocoding/commit/49e66f376cb780ab145ad9515049155f9555832c))
* ResolveRegion near borders and add county subdivision codes (ISO3166-2-lvl6) ([#104](https://github.com/Mokto/opengeocoding/issues/104)) ([b4509c9](https://github.com/Mokto/opengeocoding/commit/b4509c974e4c9a70865e3d52b775608aa237e1bc))


### Performance Improvements

* run the evaluator's local service without a rate limit or budget ([#93](https://github.com/Mokto/opengeocoding/issues/93)) ([eabf68f](https://github.com/Mokto/opengeocoding/commit/eabf68f624b6803f3923be15b1287e92ade2c23e))
* speed up the OSM build and house-number phase with decode-once and 64 shards ([#106](https://github.com/Mokto/opengeocoding/issues/106)) ([9e52127](https://github.com/Mokto/opengeocoding/commit/9e52127833b8b98b338502dc1a2fa4ac9e134090))

## [0.6.0](https://github.com/Mokto/opengeocoding/compare/v0.5.2...v0.6.0) (2026-10-16)


### Features

* make index builds reproducible and read reviewed OpenAddresses sources with no stated licence ([#85](https://github.com/Mokto/opengeocoding/issues/85)) ([c6fdc6b](https://github.com/Mokto/opengeocoding/commit/c6fdc6b3c34e5c3fe8b9aee8cde5175200093608))


### Bug Fixes

* answer queries with repeated parts, stated countries and stated regions ([#92](https://github.com/Mokto/opengeocoding/issues/92)) ([d845804](https://github.com/Mokto/opengeocoding/commit/d845804209e7673022aae876e0fa26ed3b375467))

## [0.5.2](https://github.com/Mokto/opengeocoding/compare/v0.5.1...v0.5.2) (2026-10-15)


### Bug Fixes

* repair SuggestAddress defects found by a 208-case gold set ([#84](https://github.com/Mokto/opengeocoding/issues/84)) ([8c22fd6](https://github.com/Mokto/opengeocoding/commit/8c22fd641a04e003d74cd387ee900a7b3c79a91a))
* resolve more US addresses and score ZIP+4 as its ZIP ([#81](https://github.com/Mokto/opengeocoding/issues/81)) ([2e01ca0](https://github.com/Mokto/opengeocoding/commit/2e01ca031b1430d7d55647f531a56508c7f4d67e))

## [0.5.1](https://github.com/Mokto/opengeocoding/compare/v0.5.0...v0.5.1) (2026-10-15)


### Bug Fixes

* answer the house when the stated town contradicts a matching number, road and postcode ([#75](https://github.com/Mokto/opengeocoding/issues/75)) ([a69b921](https://github.com/Mokto/opengeocoding/commit/a69b92193aa9bad431ac562b58d2458140f28510))
* match US addresses whose USPS town differs from the index's municipality ([#71](https://github.com/Mokto/opengeocoding/issues/71)) ([7fbd787](https://github.com/Mokto/opengeocoding/commit/7fbd7878b992db22f671ac8a2a0c303c5b562f91))


### Performance Improvements

* seek each kind's document runs, filter countries from a table and remember a request's lookups ([#80](https://github.com/Mokto/opengeocoding/issues/80)) ([6c1c595](https://github.com/Mokto/opengeocoding/commit/6c1c595a991ced17ef19d95ec3c2e9db033d7398))

## [0.5.0](https://github.com/Mokto/opengeocoding/compare/v0.4.0...v0.5.0) (2026-10-14)


### Features

* add ReverseGeocode RPC returning the nearest houses to a point ([#53](https://github.com/Mokto/opengeocoding/issues/53)) ([d22cc31](https://github.com/Mokto/opengeocoding/commit/d22cc3134922b7bf5d5686a8f4ea723882ab73c5))


### Bug Fixes

* return the stated town when a postcode blocks a match, and stop wrong-country matches ([#60](https://github.com/Mokto/opengeocoding/issues/60)) ([f7c4ce4](https://github.com/Mokto/opengeocoding/commit/f7c4ce45683215ff599050f8d2365947214cb423))


### Performance Improvements

* cut SuggestAddress tail latency (memoized labels, country search, work bounds, warm-up) ([#49](https://github.com/Mokto/opengeocoding/issues/49)) ([c6ba9c9](https://github.com/Mokto/opengeocoding/commit/c6ba9c9ed6a7f17a424d6d3817bb24a2e1039646))
* find the nearest locality from a startup grid, 35 ms to 0.2 ms ([#59](https://github.com/Mokto/opengeocoding/issues/59)) ([d3d5e8c](https://github.com/Mokto/opengeocoding/commit/d3d5e8c79849141d8ed505981ca80f8245f5add3))
* skip rehashing build_index sources already verified against MANIFEST ([#55](https://github.com/Mokto/opengeocoding/issues/55)) ([48e4118](https://github.com/Mokto/opengeocoding/commit/48e4118f46d960f218b584cf3476be28ef54779b))

## [0.4.0](https://github.com/Mokto/opengeocoding/compare/v0.3.0...v0.4.0) (2026-10-14)


### Features

* add SuggestAddress RPC for as-you-type address completion ([#43](https://github.com/Mokto/opengeocoding/issues/43)) ([8b01173](https://github.com/Mokto/opengeocoding/commit/8b01173e9b4a38718f1f9274ce3163e19368cff4))


### Bug Fixes

* stop confident wrong answers and recover results lost to junk tokens, format postcodes, answer territories under their sovereign ([#47](https://github.com/Mokto/opengeocoding/issues/47)) ([4957ceb](https://github.com/Mokto/opengeocoding/commit/4957cebcd1c9405d158d02033d1e5489d7f6e5ed))
* verify a sample of the built index's places, not a single one ([#41](https://github.com/Mokto/opengeocoding/issues/41)) ([a0a640f](https://github.com/Mokto/opengeocoding/commit/a0a640fc67d1ba329484fc8805565ecb91615a04))

## [0.3.0](https://github.com/Mokto/opengeocoding/compare/v0.2.1...v0.3.0) (2026-10-14)


### Features

* let the build Job reuse an existing scratch claim ([#38](https://github.com/Mokto/opengeocoding/issues/38)) ([f7bdc29](https://github.com/Mokto/opengeocoding/commit/f7bdc294c5c83bd8b62c9d6f55300512826585d2))
* log download progress per file ([#39](https://github.com/Mokto/opengeocoding/issues/39)) ([4575d2c](https://github.com/Mokto/opengeocoding/commit/4575d2c2690769e2bbaa0bd7be64339f22e25fa6))
* name ISO 3166-2 subdivisions Overture has no region code for ([#36](https://github.com/Mokto/opengeocoding/issues/36)) ([986b832](https://github.com/Mokto/opengeocoding/commit/986b832f4ecde3215bcaddf11c1b1c62d0150f02))
* replace GetRegionMap and RefreshRegionMap with typed ListRegions ([#34](https://github.com/Mokto/opengeocoding/issues/34)) ([99fb364](https://github.com/Mokto/opengeocoding/commit/99fb36476fb785eb64907d7beb71fd3a43ac7fa4))

## [0.2.1](https://github.com/Mokto/opengeocoding/compare/v0.2.0...v0.2.1) (2026-10-14)


### Bug Fixes

* keep AWS_ALLOW_HTTP when configuring the S3 store ([#32](https://github.com/Mokto/opengeocoding/issues/32)) ([706612d](https://github.com/Mokto/opengeocoding/commit/706612ddef98d8ae0ba481308f4282569a8eacce))

## [0.2.0](https://github.com/Mokto/opengeocoding/compare/v0.1.0...v0.2.0) (2026-10-14)


### Features

* add OSM, OpenAddresses and GeoNames postcodes to the CI index fixture ([#28](https://github.com/Mokto/opengeocoding/issues/28)) ([ca04ac9](https://github.com/Mokto/opengeocoding/commit/ca04ac92f3a052eb4944f3a45093aaa9e07ce92f))


### Performance Improvements

* merge index segments, filter kind in the collector, cache parses, faster startup and image builds ([#30](https://github.com/Mokto/opengeocoding/issues/30)) ([85c56d7](https://github.com/Mokto/opengeocoding/commit/85c56d7a54ecba973d869894c076de07ef1a06de))
