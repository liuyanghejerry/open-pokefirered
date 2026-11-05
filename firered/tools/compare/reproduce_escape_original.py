#!/usr/bin/env python3
"""Reproduce the pinned original single-player TryRunFromBattle command.

The host controls Random's returned u16 and observes its call count. This is
a command oracle, not a full battle or controller emulator.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/escape"

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        source = (args.reference / "src/battle_main.c").read_text()
        start = source.index("bool8 TryRunFromBattle(u8 battler)\n{")
        end = source.index("\n}\n", start) + 3
        (FIXTURE / "command.inc").write_text(source[start:end])
        constants = []
        for path, names in {
            "battle.h": ["B_SIDE_PLAYER", "BATTLE_TYPE_DOUBLE", "BATTLE_TYPE_GHOST", "BATTLE_TYPE_GHOST_UNVEILED", "IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE", "FLEE_ITEM", "FLEE_ABILITY", "B_OUTCOME_RAN"],
            "items.h": ["ITEM_SMOKE_BALL", "ITEM_ENIGMA_BERRY"],
            "abilities.h": ["ABILITY_RUN_AWAY"],
            "hold_effects.h": ["HOLD_EFFECT_CAN_ALWAYS_RUN"],
        }.items():
            header = (args.reference / "include/constants" / path).read_text()
            for name in names:
                constants.append(re.search(r"^#define " + name + r"(?=\s|\().*$", header, re.M)[0])
        (FIXTURE / "constants.h").write_text("\n".join(constants) + "\n")
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-escape-") as temporary:
        binary = Path(temporary) / "oracle"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        provenance = {"reference": PIN, "scope": "Unmodified TryRunFromBattle, player bank 0 in singles; item/ability/ghost priority, raw speed, u8 threshold/runTries, controlled Random return and call count. No admission/controller/emulation claim; dynamic Enigma Berry remains outside Rust coverage.", "files": {name: digest((FIXTURE / name).read_bytes()) for name in ["oracle.c", "command.inc", "constants.h", "trace.csv"]}}
        (FIXTURE / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original escape command rows; temporary executable removed")

if __name__ == "__main__":
    main()
