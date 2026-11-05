#!/usr/bin/env python3
"""Extract the original fly destinations and their independent visit flags."""

import argparse
import json
from pathlib import Path
import re


def extract(source: Path) -> dict:
    text = (source / "src/region_map.c").read_text()
    table = text.split("static const u8 sMapFlyDestinations[][3] = {", 1)[1].split("};", 1)[0]
    types = text.split("static u8 GetMapsecType(u8 mapsec)\n{", 1)[1].split("\nstatic u8 GetDungeonMapsecType", 1)[0]
    visits = {}
    for section, body in re.findall(r"case MAPSEC_(\w+):(.*?)(?=\n    case |\n    default:)", types, re.S):
        match = re.search(r"FlagGet\((FLAG_WORLD_MAP_\w+)\)", body)
        if match:
            visits[section] = match[1]
    rows = []
    for section, map_id, heal in re.findall(
        r"\[MAPSEC_(\w+)\s*- KANTO_MAPSEC_START\]\s*=\s*\{MAP\((MAP_\w+)\),\s*(HEAL_LOCATION_\w+)\}", table
    ):
        if heal == "HEAL_LOCATION_NONE":
            continue
        rows.append({"section": section, "map": map_id, "heal_location": heal, "visit_flag": visits[section]})
    assert len(rows) == 20 and len({row["section"] for row in rows}) == 20
    return {"source": "pret/pokefirered src/region_map.c: sMapFlyDestinations + GetMapsecType", "destinations": rows}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[2] / "assets/region_map_fly.json")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    encoded = json.dumps(extract(args.source), indent=2) + "\n"
    if args.check:
        assert args.output.read_text() == encoded, "Fly destination extraction differs from the original source"
    else:
        args.output.write_text(encoded)
    print(f"{'Verified' if args.check else 'Extracted'} 20 original fly destinations: {args.output}")


if __name__ == "__main__":
    main()
