#!/usr/bin/env python3
"""Replay original production/cycle and receipt identity/IV functions."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_daycare_mail_original import extract, PIN

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/daycare_breeding"


def digest(name):
    return hashlib.sha256((FIXTURE / name).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        parts = []
        for name, functions in {
            "src/random.c": ["Random"],
            "src/pokemon.c": ["CreateBoxMon", "CreateMon"],
            "src/daycare.c": ["_TriggerPendingDaycareEgg", "TriggerPendingDaycareEgg", "RemoveEggFromDayCare", "TryProduceOrHatchEgg", "RemoveIVIndexFromList", "InheritIVs", "SetInitialEggData"],
        }.items():
            source = (args.reference / name).read_text()
            parts.extend(extract(source, function) for function in functions)
        (FIXTURE / "original.inc").write_text("\n\n".join(parts) + "\n")
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest(name) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-daycare-breeding-c-") as temporary:
        binary = Path(temporary) / "oracle"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "cases.csv").write_bytes(actual)
        provenance = {
            "reference": PIN,
            "scope": "Unmodified Random, TryProduceOrHatchEgg, TriggerPendingDaycareEgg, RemoveEggFromDayCare, SetInitialEggData, CreateMon/CreateBoxMon and InheritIVs. Production covers score 0/20/50/70, missing parents, step wrap, pending marker, and bad/ready party eggs. Receipt covers saved low PID, the actual two-word random IV packing, all inheritance draws and cached pre-inheritance IVs. Box access is plain fields; encryption, strings, numeric stat calculation and initial moves are stubs. Compatibility score is supplied; species/parent/move selection, field scripts and hatch animation are outside this C oracle and have separate Rust/Game tests.",
            "files": {name: digest(name) for name in ("oracle.c", "original.inc", "cases.csv")},
        }
        (FIXTURE / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "cases.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original Day-Care breeding cases; temporary executable removed")


if __name__ == "__main__":
    main()
