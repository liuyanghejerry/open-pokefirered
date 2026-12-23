#!/usr/bin/env python3
"""Compile the decomp's local-ID table (M719) — every `local_id` in
`data/maps/*/map.json` into `assets/local_ids.json`.

`tools/mapjson` hands each object event its own `local_id` name and, in the
same pass, writes `include/constants/map_event_ids.h` with the *number* the
assembler will give it: the object's 1-based index in `object_events`
(tools/mapjson/mapjson.cpp:415-416). The scripts use both halves — they move
and remove objects by name (`removeobject LOCALID_OAKS_LAB_RIVAL`) and also
park a number in a var to use later (`setvar VAR_TEMP_4,
LOCALID_CHARMANDER_BALL` … `removeobject VAR_TEMP_4`,
data/maps/PalletTown_ProfessorOaksLab/scripts.inc:1104,1178) — so the port
needs the name → number table.

Usage:  python3 scripts/extract_local_ids.py [decomp] [--check]
"""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "local_ids.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

DEFINE = re.compile(r"^\s*#define\s+(LOCALID_\w+)\s+(\d+)\s*$")


def header_table(decomp: Path):
    """The generated header, for the cross-check: it is what the scripts
    actually assemble against."""
    path = decomp / "include" / "constants" / "map_event_ids.h"
    if not path.exists():
        return None
    out = {}
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        m = DEFINE.match(line)
        if m:
            out[m.group(1)] = int(m.group(2))
    return out


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = Path(args[0] if args else DEFAULT_DECOMP)
    maps_dir = decomp / "data" / "maps"
    if not maps_dir.is_dir():
        print("no map data at %s" % maps_dir)
        return 1

    ids: dict = {}
    maps: dict = {}
    for map_json in sorted(maps_dir.glob("*/map.json")):
        data = json.loads(map_json.read_text(encoding="utf-8"))
        per_map = {}
        for index, obj in enumerate(data.get("object_events") or []):
            name = obj.get("local_id")
            if not name:
                continue
            number = index + 1
            if name in ids and ids[name] != number:
                print("duplicate %s: %d vs %d" % (name, ids[name], number))
                return 1
            ids[name] = number
            per_map[name] = number
        if per_map:
            maps[map_json.parent.name] = per_map

    header = header_table(decomp)
    if header is not None:
        only_json = sorted(set(ids) - set(header))
        only_header = sorted(set(header) - set(ids))
        mismatch = sorted(n for n in set(ids) & set(header) if ids[n] != header[n])
        if only_json or only_header or mismatch:
            print("header disagrees: json-only=%s header-only=%s wrong-number=%s"
                  % (only_json[:5], only_header[:5], mismatch[:5]))
            return 1

    payload = {
        "source": "pret/pokefirered data/maps/*/map.json (local_id; number = "
                  "1-based index in object_events, tools/mapjson/mapjson.cpp:415)",
        "count": len(ids),
        "maps": len(maps),
        "local_ids": {k: ids[k] for k in sorted(ids)},
    }
    text = json.dumps(payload, indent=1, ensure_ascii=False, sort_keys=True)
    if "--check" in sys.argv:
        have = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        if have.strip() != text.strip():
            print("local id table is stale — re-run without --check")
            return 1
        print("local id table is up to date")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text + "\n", encoding="utf-8")
    print("wrote %s: %d local ids over %d maps" % (OUT.name, len(ids), len(maps)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
