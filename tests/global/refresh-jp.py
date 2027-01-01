#!/usr/bin/env python3
"""Refresh retagged Japanese addresses without redrawing the original OSM sample."""
import argparse
import json
import math
from pathlib import Path
import runpy
import urllib.request

panel = runpy.run_path(str(Path(__file__).with_name("build-addresses.py")))
FIELDS = set(panel["FIELDS"]) | {"addr:block_number", "addr:quarter", "addr:neighbourhood"}


def osm(path):
    request = urllib.request.Request("https://api.openstreetmap.org/api/0.6/" + path,
                                     headers={"User-Agent": "OpenGeocoding-JP-panel/1.0"})
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)["elements"]


def building(way_id):
    from shapely.geometry import Polygon

    elements = osm(f"way/{way_id}/full.json")
    way = next(e for e in elements if e["type"] == "way" and e["id"] == way_id)
    points = {e["id"]: (e["lon"], e["lat"]) for e in elements if e["type"] == "node"}
    polygon = Polygon([points[n] for n in way["nodes"]])
    if not polygon.is_valid or way["nodes"][0] != way["nodes"][-1]:
        raise ValueError(f"not a building polygon: {way_id}")
    return dict(way, lat=polygon.centroid.y, lon=polygon.centroid.x)


def project(source, original):
    tags = source["tags"]
    area = tags.get("addr:quarter", "") + tags.get("addr:neighbourhood", "")
    number = "-".join(tags[k] for k in ("addr:block_number", "addr:housenumber") if k in tags)
    address = {**tags, "addr:place": area, "addr:housenumber": number}
    if "addr:postcode" in original["tags"]:
        address.setdefault("addr:postcode", original["tags"]["addr:postcode"])
    lat, lon = source["point"]
    record = panel["record"](dict(source, lat=lat, lon=lon), address, "JP", "Japan", "JPN")
    if not record or len(record["queries"]) != 2:
        raise ValueError(f"invalid block address: {source['id']}")
    record["location"] = original["location"]
    return record


def capture(originals):
    nodes = osm("nodes.json?nodes=" + ",".join(originals))
    current = {str(e["id"]): e for e in nodes}
    if current.keys() != originals.keys():
        raise ValueError("incomplete OSM node response")
    # Changeset 193544887 moved this node's address onto its building.
    if not current["8869368217"].get("visible", True):
        current["8869368217"] = building(1595949615)
    updates = {}
    for key, old in originals.items():
        e = current[key]
        tags = {k: v for k, v in e.get("tags", {}).items() if k in FIELDS}
        if not e.get("visible", True) or (e["type"] == "node" and e["version"] == old["version"]):
            continue
        if not tags.get("addr:block_number") or not (tags.get("addr:quarter") or tags.get("addr:neighbourhood")):
            continue
        if tags.get("addr:street") or tags.get("addr:place"):
            raise ValueError(f"review competing street and block: {key}")
        lat, lon = old["point"]
        if math.hypot(e["lat"] - lat, (e["lon"] - lon) * math.cos(math.radians(lat))) * 111200 > 10:
            raise ValueError(f"review moved point: {key}")
        source = {k: e[k] for k in ("id", "type", "version", "timestamp")}
        source.update(point=[round(e["lat"], 6), round(e["lon"], 6)], tags=tags)
        source["queries"] = project(source, old)["queries"]
        updates[key] = source
    return updates


def apply(lines, originals, snapshot):
    replacements = {}
    for key, source in json.loads(snapshot).items():
        record = project(source, originals[key])
        if record["queries"] != source["queries"]:
            raise ValueError(f"queries disagree with source: {key}")
        rows = panel["cases"]([record], {"source_sha256": panel["sha"](snapshot)})
        for variant, row in enumerate(rows):
            row["id"] = f"global-osm-jp-{key}-{variant}"
            replacements[row["id"]] = row
    out = []
    for line in lines:
        case = json.loads(line)
        replacement = replacements.pop(case["id"], None)
        out.append(json.dumps(replacement, ensure_ascii=False) if replacement else line)
    if replacements:
        raise ValueError("refresh names cases missing from the original panel")
    return "\n".join(out) + "\n"


def originals(manifest):
    jp = next(s for s in manifest["snapshots"] if s["country"] == "JP")
    return {str(r["id"]): r for r in jp["records"]}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--corpus", type=Path)
    parser.add_argument("--snapshot", type=Path)
    args = parser.parse_args()
    records = originals(json.loads(args.manifest.read_bytes()))
    if args.snapshot and args.corpus:
        data = apply(args.corpus.read_text().splitlines(), records, args.snapshot.read_bytes()).encode()
    elif args.snapshot or args.corpus:
        parser.error("replay requires both --snapshot and --corpus")
    else:
        data = panel["encoded"](capture(records))
    panel["immutable"](args.out, data)
