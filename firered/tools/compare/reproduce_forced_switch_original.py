#!/usr/bin/env python3
"""Verify frozen original forced-switch commands and their small C fixture.

--write --reference PATH extracts from the pinned source and refreshes the CSV.
Without --write this only compiles in a temporary directory and compares output.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "assets/forced_switch_native"
ACCURACY_SOURCE = FIXTURE.parent / "recreation-battle-pp/present-double-accuracy-native/present-accuracy.original.c"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def function(source, name):
    match = re.search(r"^(?:static )?(?:void|bool8|u16) " + name + r"\([^;]*?\)\n\{", source, re.M)
    assert match, name
    depth = 0
    for end in range(source.index("{", match.start()), len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[match.start():end + 1]
    raise AssertionError(name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if args.write:
        assert args.reference, "--write requires --reference"
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        source = (args.reference / "src/battle_script_commands.c").read_text()
        random = function((args.reference / "src/random.c").read_text(), "Random")
        functions = {name: function(source, name) for name in ["TryDoForceSwitchOut", "Cmd_forcerandomswitch"]}
        macro = re.search(r"^#define MON_CAN_BATTLE\(mon\).*$", source, re.M)[0]
        (FIXTURE / "commands.inc").write_text(functions["TryDoForceSwitchOut"] + "\n\n" + macro + "\n\n" + functions["Cmd_forcerandomswitch"] + "\n")
        (FIXTURE / "random.inc").write_text(random + "\n")
        constants = []
        for path, names in {
            "include/constants/battle.h": ["B_SIDE_PLAYER", "BIT_FLANK", "BATTLE_TYPE_DOUBLE", "BATTLE_TYPE_TRAINER", "BATTLE_TYPE_MULTI"],
            "include/constants/global.h": ["PARTY_SIZE"],
            "include/constants/species.h": ["SPECIES_NONE"],
            "include/constants/pokemon.h": ["MON_DATA_SPECIES", "MON_DATA_IS_EGG", "MON_DATA_HP"],
            "include/random.h": ["RAND_MULT", "ISO_RANDOMIZE1"],
        }.items():
            header = (args.reference / path).read_text()
            constants.extend(re.search(r"^#define " + name + r"(?=\s|\().*$", header, re.M)[0] for name in names)
        (FIXTURE / "constants.h").write_text("\n".join(constants) + "\n")
        provenance = {
            "reference": PIN,
            "functions": {name: digest(body.encode()) for name, body in (functions | {"Random": random}).items()},
            "scope": "Unchanged original Cmd_forcerandomswitch, TryDoForceSwitchOut and Random; non-link trainer singles/doubles and wild singles, both sides, HP/egg/empty-party gates, level checks and rejection sampling over physical party slots. Host projects party access and no-op controller bookkeeping. These command traces exclude accuracy, animation and full-ROM execution; see the separate accuracy trace.",
            "accuracy_source_sha256": digest(ACCURACY_SOURCE.read_bytes()),
            "accuracy_scope": "Frozen original accuracy commands, every first draw for 720 Normal/zero-power/100-accuracy modifier profiles; CSV retains hit/miss boundaries. Reuses the host PRESENT table slot with EFFECT_ROAR operands, not a complete Roar script or controller.",
        }
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == expected, name
    for name, expected in provenance["functions"].items():
        filename = "random.inc" if name == "Random" else "commands.inc"
        assert digest(function((FIXTURE / filename).read_text(), name).encode()) == expected, name
    assert digest(ACCURACY_SOURCE.read_bytes()) == provenance["accuracy_source_sha256"]
    outputs = {}
    with tempfile.TemporaryDirectory(prefix="firered-forced-switch-") as temporary:
        for source, result in [("oracle.c", "trace.csv"), ("single.c", "single.csv"), ("accuracy.c", "accuracy.csv")]:
            binary = Path(temporary) / source
            subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Wno-unused-parameter", "-Werror", str(FIXTURE / source), "-o", str(binary)], check=True)
            outputs[result] = subprocess.check_output([str(binary)])
    if args.write:
        for name, actual in outputs.items():
            (FIXTURE / name).write_bytes(actual)
        provenance["files"] = {name: digest((FIXTURE / name).read_bytes()) for name in ["oracle.c", "single.c", "accuracy.c", "constants.h", "commands.inc", "random.inc", "trace.csv", "single.csv", "accuracy.csv"]}
        (FIXTURE / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    else:
        for name, actual in outputs.items():
            assert actual == (FIXTURE / name).read_bytes(), f"original output differs: {name}"
    print("PASS: " + ", ".join(f"{name}: {len(data.splitlines()) - 1} original C rows" for name, data in outputs.items()) + "; temporary executables removed")


if __name__ == "__main__":
    main()
