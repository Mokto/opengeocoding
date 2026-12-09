#!/usr/bin/env python3
"""Town-level gold seeds for Romania from Wikidata, checked against INS's SIRUTA register and
ANCPI's administrative-unit boundaries.

Romanian addresses name a village with its commune and county ("sat Totea de Hurezani, com.
Hurezani, jud. Gorj"), a commune with its county ("Comuna Hurezani, județul Gorj") and a town
with its county ("mun. Dej, jud. Cluj"). Each place comes from Wikidata (CC0): an item with a
SIRUTA code (P843), one point, one Romanian label and one parent (P131). It is eligible only when
SIRUTA (INS, CC BY 4.0) has that code with the same name and the parent's code as its superior
unit, and the Wikidata point lies inside the boundary ANCPI (CC BY 4.0) publishes for the
place's administrative unit (its own for a commune or town, its commune's or town's for a
village). A commune's or town's tolerance is its circle-equivalent radius doubled, at least 3 km
and at most 15 km; a village's is 3 km. SIRUTA and ANCPI only vet the cases; expectations come
later from `evaluate build-gold`, which reads each item from Wikidata again.

Each place is written with its labels and diacritics (comma below), with the short labels and
the cedilla letters older keyboards type ("com. Hurezani, jud. Gorj"), without diacritics
("Comuna Hurezani, judetul Gorj"), and in English ("Hurezani, Gorj County, Romania") when no
other SIRUTA locality or unit of the county has the name. Bucharest, which has no communes, is
left out. Places are picked in seeded-hash order per cohort."""
import argparse
import csv
import hashlib
import json
import math
import re
import time
import unicodedata
import urllib.parse
import urllib.request
from pathlib import Path

ENDPOINT = "https://query.wikidata.org/sparql"
USER_AGENT = "opengeocoding-eval/0.1 (https://github.com/Mokto/opengeocoding; test corpus curation)"
QUERY = """SELECT ?item ?code ?point ?label ?parent WHERE {
  ?item wdt:P843 ?code .
  OPTIONAL { ?item wdt:P625 ?point }
  OPTIONAL { ?item wdt:P131 ?parent }
  OPTIONAL { ?item rdfs:label ?label FILTER(LANG(?label) = "ro") }
  FILTER NOT EXISTS { ?item wdt:P576 [] }
}"""
# SIRUTA's TIP: county, municipality (county seat or not), town (county seat or not), commune,
# and the villages of a commune (seat or not), of a town and of a municipality.
COUNTY = {"40"}
MUNICIPALITY = {"1", "4"}
TOWN = {"2", "5"}
COMMUNE = {"3"}
VILLAGE = {"23": "com", "19": "oraș", "11": "mun"}
CEDILLA = str.maketrans("șțȘȚ", "şţŞŢ")


def fold(text):
    text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode().lower()
    return " ".join(re.sub(r"[^a-z0-9]+", " ", text).split())


def ascii(text):
    return unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode()


def siruta(path):
    """code -> row of the SIRUTA CSV (semicolon-separated, UTF-8 with a BOM)."""
    with open(path, encoding="utf-8-sig", newline="") as f:
        return {r["SIRUTA"]: r for r in csv.DictReader(f, delimiter=";")}


def unit_name(row):
    """A unit's name without the word SIRUTA writes before municipalities and towns."""
    return re.sub(r"^(MUNICIPIUL|ORAŞ|ORAȘ)\s+", "", row["DENLOC"])


def boundaries(path):
    """SIRUTA code -> (rings, area in km²) from ANCPI's 3rd-order administrative-unit KML."""
    text = Path(path).read_text(encoding="utf-8")
    out = {}
    for mark in re.finditer(r"<Placemark>(.*?)</Placemark>", text, re.S):
        body = mark.group(1)
        code = re.search(r'<SimpleData name="natCode">([^<]*)<', body)
        area = re.search(r'<SimpleData name="Shape_Area">([^<]*)<', body)
        if not code or not area:
            continue
        rings = [
            [tuple(map(float, xy.split(",")[:2])) for xy in ring.split()]
            for ring in re.findall(r"<coordinates>([^<]*)</coordinates>", body)
        ]
        out[code.group(1).strip()] = (rings, float(area.group(1)) / 1e6)
    return out


def inside(rings, lon, lat):
    """Even-odd rule over every ring, so holes and the parts of a multipolygon both count."""
    hit = False
    for ring in rings:
        for (x1, y1), (x2, y2) in zip(ring, ring[1:] + ring[:1]):
            if (y1 > lat) != (y2 > lat) and lon < x1 + (lat - y1) * (x2 - x1) / (y2 - y1):
                hit = not hit
    return hit


def sparql(query, cache):
    """The response body and its bindings, kept in `cache` and reused when present."""
    if not cache.exists():
        data = urllib.parse.urlencode({"query": query, "format": "json"}).encode()
        for attempt in range(5):
            try:
                req = urllib.request.Request(ENDPOINT, data=data, headers={"User-Agent": USER_AGENT})
                with urllib.request.urlopen(req, timeout=300) as r:
                    body = r.read()
                json.loads(body)
                break
            except (OSError, ValueError):
                if attempt == 4:
                    raise
                time.sleep(10 * (attempt + 1))
        cache.write_bytes(body)
    body = cache.read_bytes()
    return body, json.loads(body)["results"]["bindings"]


def read_items(rows):
    """qid -> {codes, names, points, parents}, each a set of what Wikidata states."""
    items = {}
    for r in rows:
        qid = r["item"]["value"].rsplit("/", 1)[1]
        item = items.setdefault(qid, {"qid": qid, "codes": set(), "names": set(), "points": set(), "parents": set()})
        item["codes"].add(r["code"]["value"])
        for key, field in (("label", "names"), ("point", "points"), ("parent", "parents")):
            if key in r:
                item[field].add(r[key]["value"].rsplit("/", 1)[1] if key == "parent" else r[key]["value"])
    return items


def single(item):
    """The item's one code, name, point and parent, or None when it states several or none."""
    if any(len(item[k]) != 1 for k in ("codes", "names", "points", "parents")):
        return None
    m = re.match(r"Point\(([-\d.eE]+) ([-\d.eE]+)\)", next(iter(item["points"])))
    if not m:
        return None
    return {"qid": item["qid"], "code": next(iter(item["codes"])), "name": next(iter(item["names"])),
            "parent": next(iter(item["parents"])), "lon": float(m.group(1)), "lat": float(m.group(2))}


def cohort(row):
    tip = row["TIP"]
    if tip in COMMUNE:
        return "commune"
    if tip in MUNICIPALITY or tip in TOWN:
        return "town"
    if tip in VILLAGE:
        return "village"
    return None


def vet(items, register, bounds):
    """The places SIRUTA and ANCPI agree with, each with its unit, county and tolerance, and the
    rejections counted."""
    by_code = {}
    for item in items.values():
        for code in item["codes"]:
            by_code.setdefault(code, []).append(item)

    def named(code):
        """The Romanian label of the one item with that code."""
        found = by_code.get(code, [])
        return next(iter(found[0]["names"])) if len(found) == 1 and len(found[0]["names"]) == 1 else None

    rejected = {"not_sampled": 0, "ambiguous": 0, "no_siruta": 0, "name_differs": 0, "parent_differs": 0,
                "odd_label": 0, "no_boundary": 0, "outside_boundary": 0}
    eligible = []
    for item in items.values():
        rows = [register[c] for c in item["codes"] if c in register]
        if not rows:
            rejected["no_siruta"] += 1
            continue
        if not any(cohort(r) for r in rows):
            rejected["not_sampled"] += 1
            continue
        v = single(item)
        if v is None or len(by_code[v["code"]]) != 1:
            rejected["ambiguous"] += 1
            continue
        row = register[v["code"]]
        kind = cohort(row)
        if fold(unit_name(row) if kind != "village" else row["DENLOC"]) != fold(v["name"]):
            rejected["name_differs"] += 1
            continue
        parent = items.get(v["parent"])
        if parent is None or row["SIRSUP"] not in parent["codes"]:
            rejected["parent_differs"] += 1
            continue
        unit = row if kind != "village" else register[row["SIRSUP"]]
        county = register.get(unit["SIRSUP"])
        unit_label, county_label = named(unit["SIRUTA"]), named(county["SIRUTA"]) if county else None
        if (county is None or county["TIP"] not in COUNTY or unit_label is None or county_label is None
                or re.search(r"[,()/]", v["name"] + unit_label + county_label)):
            rejected["odd_label"] += 1
            continue
        bound = bounds.get(unit["SIRUTA"])
        if bound is None:
            rejected["no_boundary"] += 1
            continue
        if not inside(bound[0], v["lon"], v["lat"]):
            rejected["outside_boundary"] += 1
            continue
        radius = 3.0 if kind == "village" else min(15.0, max(3.0, 2 * math.sqrt(bound[1] / math.pi)))
        eligible.append(dict(v, cohort=kind, tip=row["TIP"], unit=unit_label, county=county_label,
                             jud=row["JUD"], radius_km=round(radius, 1)))
    return eligible, rejected


def unit_label(tip, short):
    if tip in MUNICIPALITY:
        return "mun." if short else "Municipiul"
    if tip in TOWN:
        return "oraș" if short else "Orașul"
    return "com." if short else "Comuna"


def queries(v, unique_in_county):
    """The place as Romanian addresses write it, then in English when its name is the county's
    only one."""
    if v["cohort"] == "village":
        unit = VILLAGE[v["tip"]]
        long_unit = {"com": "Comuna", "oraș": "Orașul", "mun": "Municipiul"}[unit]
        short_unit = {"com": "com.", "oraș": "oraș", "mun": "mun."}[unit]
        labelled = f"Sat {v['name']}, {long_unit} {v['unit']}, Județul {v['county']}"
        short = f"sat {v['name']}, {short_unit} {v['unit']}, jud. {v['county']}"
        plain = f"sat {v['name']}, {short_unit} {v['unit']}, judetul {v['county']}"
    else:
        labelled = f"{unit_label(v['tip'], False)} {v['name']}, județul {v['county']}"
        short = f"{unit_label(v['tip'], True)} {v['name']}, jud. {v['county']}"
        plain = f"{unit_label(v['tip'], False)} {v['name']}, judetul {v['county']}"
    out = [("labelled", labelled), ("short", short.translate(CEDILLA)), ("ascii", ascii(plain))]
    if unique_in_county:
        out.append(("english", ascii(f"{v['name']}, {v['county']} County, Romania")))
    seen, unique = set(), []
    for form, q in out:
        if q not in seen:
            seen.add(q)
            unique.append((form, q))
    return unique


def names_by_county(register):
    """(county code, folded name) -> SIRUTA codes of the localities and units so named."""
    names = {}
    for row in register.values():
        if row["TIP"] in COUNTY:
            continue
        name = unit_name(row) if row["NIV"] == "2" else row["DENLOC"]
        names.setdefault((row["JUD"], fold(name)), set()).add(row["SIRUTA"])
    return names


def unique_in_county(v, register, names):
    """No other SIRUTA name of the county is the place's: a commune or town may share it with
    its own seat locality."""
    others = names[(v["jud"], fold(v["name"]))] - {v["code"]}
    if v["cohort"] == "village":
        return not others
    return all(register[o]["SIRSUP"] == v["code"] for o in others)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--siruta", required=True, help="siruta_s1_2026.csv from data.gov.ro")
    ap.add_argument("--boundaries", required=True, help="AdministrativeUnit_3rdOrder KMZ (KML) from data.gov.ro")
    ap.add_argument("--communes", type=int, default=80)
    ap.add_argument("--towns", type=int, default=40)
    ap.add_argument("--villages", type=int, default=120)
    ap.add_argument("--cache", type=Path, required=True, help="the raw SPARQL response, reused when present")
    ap.add_argument("--seed", default="ro-places-2026-12")
    ap.add_argument("--out", default="tests/gold.ro-places.seeds.jsonl")
    ap.add_argument("--manifest", default="tests/ro-places/manifest.json")
    args = ap.parse_args()

    register = siruta(args.siruta)
    bounds = boundaries(args.boundaries)
    body, rows = sparql(QUERY, args.cache)
    items = read_items(rows)
    eligible, rejected = vet(items, register, bounds)
    names = names_by_county(register)

    key = lambda v: hashlib.sha256(f"{args.seed}:{v['qid']}".encode()).hexdigest()
    counts = {"commune": args.communes, "town": args.towns, "village": args.villages}
    chosen = []
    for kind, count in counts.items():
        chosen += sorted((v for v in eligible if v["cohort"] == kind), key=key)[:count]
    with open(args.out, "w") as f:
        for v in sorted(chosen, key=lambda v: (v["cohort"], int(v["code"]))):
            for form, query in queries(v, unique_in_county(v, register, names)):
                seed = {"kind": "place", "cohort": v["cohort"], "qid": v["qid"], "queries": [query],
                        "radius_km": v["radius_km"], "tags": ["ro-places", f"form:{form}"]}
                f.write(json.dumps(seed, ensure_ascii=False) + "\n")

    sha = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
    Path(args.manifest).write_text(json.dumps({
        "seed": args.seed,
        "counts": counts,
        "siruta": {"file": Path(args.siruta).name, "sha256": sha(args.siruta), "rows": len(register)},
        "boundaries": {"file": Path(args.boundaries).name, "sha256": sha(args.boundaries), "units": len(bounds)},
        "wikidata": {"query": QUERY, "response_sha256": hashlib.sha256(body).hexdigest(), "items": len(items),
                     "eligible": {k: sum(v["cohort"] == k for v in eligible) for k in counts},
                     "rejected": rejected, "selected": len(chosen)},
    }, indent=2, sort_keys=True, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
