#!/usr/bin/env python3
"""Verify extracted POKéMON data against the pret/pokefirered decompilation.

Independent re-parse of the decompilation sources the assets come from:

  src/data/pokemon/species_info.h  -> assets/growth.json   (growth_rate)
  src/data/wild_encounters.json    -> assets/encounters.json (rock_smash tables)

The engine reads the JSON through crates/firered-data (`Growth`,
`EncounterTables`). Run this after touching either asset or the matching
extract_* function in tools/firered-asset-converter/convert.py; it must report
0 diffs.

Usage:
  verify_pokemon_data.py [decomp_repo]          # diff mode (exit 1 on mismatch)
  verify_pokemon_data.py [decomp_repo] --stats  # counts only
"""

import json
import os
import re
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parent.parent
GROWTH_JSON = WORKSPACE / "assets/growth.json"
ENCOUNTERS_JSON = WORKSPACE / "assets/encounters.json"
MAP_INDEX = WORKSPACE / "assets/maps/index.json"
DEFAULT_DECOMP_REPO = next(
    (
        str(p)
        for p in (
            Path(os.environ["POKEFIRERED"]) if "POKEFIRERED" in os.environ else None,
            WORKSPACE.parent / "tmp" / "story-branches" / "reference",
            Path.home() / "develop" / "pokefirered",
            Path("/Users/liuyanghe02/develop/pokefirered"),
        )
        if p is not None and p.exists()
    ),
    "/Users/liuyanghe02/develop/pokefirered",
)


def expected_growth(repo: Path):
    """species_info.h -> {SPECIES_NAME: GROWTH_*}.

    Rows come in two shapes: the usual multi-line block and one-line
    placeholders (`[SPECIES_NONE] = {0},`) that must not be allowed to swallow
    the next species' block.
    """
    src = (repo / "src" / "data" / "pokemon" / "species_info.h").read_text()
    rows = re.findall(r"\[(SPECIES_\w+)\]\s*=\s*\{\n(.*?)\n    \},", src, re.S)
    rows += re.findall(r"\[(SPECIES_\w+)\]\s*=\s*\{([^{}]*)\},", src)
    out = {}
    for species, body in rows:
        m = re.search(r"\.growthRate\s*=\s*(GROWTH_\w+)", body)
        if not m:
            continue
        out[species.removeprefix("SPECIES_")] = m.group(1)
    return out


def expected_rock_smash(repo: Path):
    """wild_encounters.json -> {asset_map_name: table} for the FireRed tables."""
    src = json.loads((repo / "src" / "data" / "wild_encounters.json").read_text())
    index = json.loads(MAP_INDEX.read_text())
    names = {m["map_id"]: m["name"] for m in index["maps"]}
    out = {}
    for group in src["wild_encounter_groups"]:
        for entry in group["encounters"]:
            rs = entry.get("rock_smash_mons")
            if not rs or entry["map"] not in names:
                continue
            if "LeafGreen" in entry.get("base_label", ""):
                continue  # FireRed table wins, as in the converter
            out[names[entry["map"]]] = {
                "rate": rs["encounter_rate"],
                "mons": [
                    {
                        "species": m["species"].removeprefix("SPECIES_"),
                        "min_level": m["min_level"],
                        "max_level": m["max_level"],
                    }
                    for m in rs["mons"]
                ],
            }
    return out


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    stats_only = "--stats" in sys.argv
    repo = Path(args[0]) if args else Path(DEFAULT_DECOMP_REPO)

    want_growth = expected_growth(repo)
    want_rs = expected_rock_smash(repo)
    if stats_only:
        print(f"growth rates: {len(want_growth)} species")
        print(f"rock smash tables: {len(want_rs)} maps")
        return

    diffs = []

    growth = json.loads(GROWTH_JSON.read_text())["growth_rate"]
    for species, rate in want_growth.items():
        if growth.get(species) != rate:
            diffs.append(f"DIFF growth {species}: decomp={rate} json={growth.get(species)}")
    for extra in sorted(set(growth) - set(want_growth)):
        diffs.append(f"DIFF growth {extra}: in json, not in species_info.h")

    encounters = json.loads(ENCOUNTERS_JSON.read_text())["maps"]
    for name, table in want_rs.items():
        got = (encounters.get(name) or {}).get("rock_smash")
        if got != table:
            diffs.append(f"DIFF rock_smash {name}: decomp={table} json={got}")
    for name, entry in encounters.items():
        if "rock_smash" in entry and name not in want_rs:
            diffs.append(f"DIFF rock_smash {name}: in json, not in wild_encounters.json")

    if diffs:
        for line in diffs[:40]:
            print(line)
        if len(diffs) > 40:
            print(f"... {len(diffs) - 40} more")
        print(f"\nRESULT: {len(diffs)} diff(s)")
        sys.exit(1)
    print(f"checked {len(want_growth)} growth rates against species_info.h")
    print(f"checked {len(want_rs)} rock smash tables against wild_encounters.json")
    print("\nRESULT: 0 diffs — pokemon data matches the decompilation")


if __name__ == "__main__":
    main()
