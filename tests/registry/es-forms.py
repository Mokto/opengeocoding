#!/usr/bin/env python3
"""Seeds and CartoCiudad capture for `es-forms.jsonl`: Spanish addresses written as people write them.

  python3 tests/registry/es-forms.py tests/registry/es-forms.seeds.jsonl OUT/cartociudad.json
  evaluate build-gold --seeds tests/registry/es-forms.seeds.jsonl --out tests/registry/es-forms.jsonl --cartociudad OUT/cartociudad.json

Each case names one CartoCiudad address by the register's own fields (municipality, street as
the register spells it, number) and the queries a person would type for it: the street's
articles and prepositions ("Calle de Serrano"), the type in Catalan, Basque or Galician
("Carrer", "Passatge", "kalea", "etorbidea", "Rúa", "Praza"), no country, a comma before the
number, "s/n", no number.
The script looks each address up in the official OGC API by those fields and keeps the
feature, which `build-gold` then reads every expectation from; nothing comes from a geocoder.
A street's "s/n" address (number "S-N") expects the street, within 500 m of that point; a case
with a sixth field, the query without a number, expects the street within that many km of the
house.
"""
import hashlib
import json
import sys
import time
import unicodedata
import urllib.parse
import urllib.request

URL = "https://api-features.idee.es/collections/address/items"
FIELDS = open(__file__.replace("es-forms.py", "export-cartociudad-addresses.py")).read().split('FIELDS = "')[1].split('"')[0]

# (municipality, street as the register spells it, number, queries, cohort[, street km])
CASES = [
    ("Madrid", "CALLE SERRANO", "41", ["Calle de Serrano 41, Madrid", "Calle de Serrano 41, 28001 Madrid", "Calle de Serrano, 41, 28001 Madrid"], "es_forms_particle"),
    ("Madrid", "CALLE MAYOR", "10", ["Calle Mayor 10, Madrid"], "es_forms_plain"),
    ("Madrid", "CALLE GRAN VIA", "28", ["Gran Vía 28, Madrid"], "es_forms_untyped"),
    ("Madrid", "CALLE GRAN VIA", "28", ["Gran Vía, Madrid"], "es_forms_untyped", 1.0),
    ("Barcelona", "CALLE MALLORCA", "401", ["Carrer de Mallorca 401, Barcelona", "Carrer de Mallorca, 401, 08013 Barcelona"], "es_forms_catalan"),
    ("Barcelona", "TRAVESSERA GRACIA", "50", ["Travessera de Gràcia 50, Barcelona"], "es_forms_catalan"),
    ("Barcelona", "PASEO GRACIA", "50", ["Passeig de Gràcia 50, Barcelona"], "es_forms_catalan"),
    ("Barcelona", "CALLE D'ARAGO", "255", ["Carrer d'Aragó 255, Barcelona"], "es_forms_catalan"),
    ("Barcelona", "PASEO PERMANYER", "10", ["Passatge de Permanyer 10, Barcelona"], "es_forms_catalan"),
    ("Barcelona", "PASEO BATLLO", "5", ["Passatge de Batlló 5, Barcelona"], "es_forms_catalan"),
    ("Barcelona", "PASEO CONCEPCIO", "7", ["Passatge de la Concepció 7, Barcelona"], "es_forms_catalan"),
    ("Sevilla", "AVENIDA CONSTITUCION", "21", ["Avenida de la Constitución 21, Sevilla", "Avenida de la Constitución 21, 41004 Sevilla, España"], "es_forms_particle"),
    ("València", "CALLE COLÓN", "20", ["Calle de Colón 20, Valencia", "Carrer de Colom 20, València"], "es_forms_valencian"),
    ("Bilbao", "KALEA ERCILLA", "20", ["Ercilla kalea 20, Bilbao", "Calle de Ercilla 20, Bilbao"], "es_forms_basque"),
    ("Bilbao", "ETORBIDEA SABINO ARANA", "20", ["Sabino Arana etorbidea 20, Bilbao", "Avenida de Sabino Arana 20, Bilbao"], "es_forms_basque"),
    ("Santiago de Compostela", "RUA FRANCO", "21", ["Rúa do Franco 21, Santiago de Compostela"], "es_forms_galician"),
    ("Santiago de Compostela", "PLAZA OBRADOIRO", "1", ["Praza do Obradoiro 1, Santiago de Compostela"], "es_forms_galician"),
    ("A Coruña", "CALLE REAL", "20", ["Calle Real 20, A Coruña", "Rúa Real 20, A Coruña"], "es_forms_galician"),
    ("Fines", "CALLE VELAZQUEZ", "S-N", ["Calle Velázquez s/n, Fines", "Calle Velázquez s/n, Fines, Almería"], "es_forms_sin_numero"),
]


def location(f):
    p = {k: (v or "").strip() for k, v in f["properties"].items()}
    number = p["locator_designator_addressNumber"] + p["locator_designator_addressNumberExtension"]
    key = "\0".join([p["component_AdminUnitName_3"], p["component_AdminUnitName_4"], p["component_AddressAreaName"], p["component_ThoroughfareName"], number])
    return hashlib.sha256(key.encode()).hexdigest()


def get(params):
    query = urllib.parse.urlencode(dict(f="json", properties=FIELDS, limit=100, **params))
    for attempt in range(4):
        try:
            req = urllib.request.Request(f"{URL}?{query}", headers={"User-Agent": "OpenGeocoding registry capture"})
            return json.load(urllib.request.urlopen(req, timeout=90))
        except Exception:
            time.sleep(2 ** attempt)
    raise SystemExit(f"no answer for {params}")


def fetch(municipality, street, number):
    """The features of one address. The API's municipality filter misses some names ("A Coruña"):
    without it, every page of the street and number, kept by municipality here."""
    rows = get(dict(component_AdminUnitName_4=municipality, component_ThoroughfareName=street, locator_designator_addressNumber=number))["features"]
    if rows:
        return rows
    offset, rows = 0, []
    while True:
        page = get(dict(component_ThoroughfareName=street, locator_designator_addressNumber=number, offset=offset))
        rows += page["features"]
        offset += 100
        if offset >= page["numberMatched"] or offset >= 5000:
            break
    want = unicodedata.normalize("NFC", municipality)
    return [f for f in rows if unicodedata.normalize("NFC", f["properties"]["component_AdminUnitName_4"] or "") == want]


def main():
    seeds, out = sys.argv[1:3]
    features, lines = {}, []
    for municipality, street, number, queries, cohort, *street_km in CASES:
        rows = [f for f in fetch(municipality, street, number) if not (f["properties"]["locator_designator_addressNumberExtension"] or "").strip()]
        refs = {location(f) for f in rows}
        if len(refs) != 1:
            raise SystemExit(f"{street} {number}, {municipality}: {len(rows)} features, {len(refs)} locations")
        for f in rows:
            features[f["id"]] = f
        ref, p = refs.pop(), rows[0]["properties"]
        label = f"{street} {number}, {municipality}, {p['component_AdminUnitName_3']}, Spain"
        for query in queries:
            seed = {"kind": "address", "source": "cartociudad-features-json", "ref": ref, "cohort": cohort, "queries": [query], "label": label, "tags": ["registry-sample", "es", p["component_AdminUnitName_3"], "written_form"]}
            if number == "S-N":
                seed.update(level="street", radius_km=0.5)
            if street_km:
                seed.update(level="street", radius_km=street_km[0])
            lines.append(seed)
    capture = {"geometry_crs": "OGC:CRS84", "postal_codes": "excluded", "retrieval": f"OGC API features filtered by municipality, street and number for {len({c[:3] for c in CASES})} curated addresses, {time.strftime('%Y-%m-%d')}", "selection": "curated: addresses written with articles, regional street types, no country or s/n; not a sample"}
    value = {"type": "FeatureCollection", "capture": capture, "sources": [{"url": URL}], "features": sorted(features.values(), key=lambda f: f["id"])}
    open(out, "wb").write((json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")) + "\n").encode())
    open(seeds, "w").write("".join(json.dumps(line, ensure_ascii=False, sort_keys=True) + "\n" for line in lines))
    print(f"{out}: {len(features)} features; {seeds}: {len(lines)} seeds")


main()
