#!/usr/bin/env python3
"""Extract the TM/HM compatibility bitmaps from pret/pokefirered.

The decomp's src/data/pokemon/tmhm_learnsets.h stores, per species, a
64-bit array where bit i = ITEM_(TM|HM...) - ITEM_TM01_FOCUS_PUNCH.
This script decodes it into firered/assets/tmhm_learnsets.json as
{"BULBASAUR": [6, 9, 10, ...], ...} with machine numbers 1..58
(TM01..TM50 = 1..50, HM01..HM08 = 51..58).

Usage: python3 scripts/gen_tmhm_learnsets.py [path/to/pokefirered]
"""
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DECOMP_DEFAULT = Path.home() / "develop" / "pokefirered"

TMHM_ITEM_BASE = "ITEM_TM01_FOCUS_PUNCH"


def main() -> None:
    decomp_root = Path(sys.argv[1]) if len(sys.argv) > 1 else DECOMP_DEFAULT
    src = (decomp_root / "src/data/pokemon/tmhm_learnsets.h").read_text()

    # Item id offset of every TM/HM constant (TM06_TOXIC -> 5, HM01_CUT -> 50).
    offsets: dict[str, int] = {}
    for name in re.findall(r"TMHM\(((?:TM|HM)[0-9]+_[A-Z0-9_]+)\)", src):
        if name not in offsets:
            pass
    # Constants appear as TM06_TOXIC / HM01_CUT — number is the machine no.
    def machine_no(const: str) -> int:
        kind = const[:2]  # TM or HM
        num = int(re.match(r"(?:TM|HM)(\d+)", const).group(1))
        return num if kind == "TM" else 50 + num

    # Parse per-species entries.
    out: dict[str, list[int]] = {}
    for m in re.finditer(r"\[SPECIES_([A-Z0-9_]+)\]\s*=\s*TMHM_LEARNSET\((.*?)\)\s*,", src, re.S):
        species, body = m.group(1), m.group(2)
        bits: set[int] = set()
        for const in re.findall(r"TMHM\((?:TM|HM)[0-9]+_[A-Z0-9_]+\)", body):
            inner = const[5:-1]
            bits.add(machine_no(inner))
        if species != "NONE":
            out[species] = sorted(bits)

    (REPO / "assets/tmhm_learnsets.json").write_text(
        json.dumps(out, sort_keys=True, indent=0) + "\n"
    )
    count = sum(len(v) > 0 for v in out.values())
    print(f"wrote {len(out)} species entries ({count} with machines)")


if __name__ == "__main__":
    main()
