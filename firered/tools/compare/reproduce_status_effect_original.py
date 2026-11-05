#!/usr/bin/env python3
"""Reproduce SetMoveEffect's major-status and Tri Attack branches.

The command bodies are verbatim source slices. The omitted secondary switch
arms cannot run in this matrix; controller, weather and cancel services only
record requests. This is a command oracle, not a battle/animation emulator.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/status_effect"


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
        commands = (args.reference / "src/battle_script_commands.c").read_text()
        start = commands.index("#define INCREMENT_RETURN ")
        first = commands.index("            case MOVE_EFFECT_CONFUSION:", start)
        tri = commands.index("            case MOVE_EFFECT_TRI_ATTACK:", first)
        end = commands.index("            case MOVE_EFFECT_CHARGING:", tri)
        source = commands[start:first] + commands[tri:end] + "            }\n        }\n    }\n}\n"
        (FIXTURE / "command.inc").write_text(source)
        headers = ["include/constants/battle.h", "include/constants/pokemon.h",
                   "include/constants/battle_script_commands.h", "include/constants/abilities.h",
                   "include/constants/battle_string_ids.h", "include/battle_util.h", "include/random.h"]
        definitions = {}
        for path in headers:
            header = (args.reference / path).read_text()
            for match in re.finditer(r"^#define ([A-Za-z_][A-Za-z_0-9]*)(?:[^\n]*\\\n)*[^\n]*", header, re.M):
                definitions[match[1]] = match[0]
        definitions.pop("WEATHER_HAS_EFFECT", None)
        text = source + (FIXTURE / "oracle.c").read_text()
        needed = set()
        while True:
            names = set(re.findall(r"\b[A-Z][A-Z_0-9]*\b", text)) & definitions.keys() - needed
            if not names:
                break
            needed |= names
            text += "\n" + "\n".join(definitions[n] for n in names)
        (FIXTURE / "constants.h").write_text("\n".join(definitions[n] for n in sorted(needed)) + "\n")
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-status-effect-") as temporary:
        binary = Path(temporary) / "oracle"
        result = subprocess.run(["cc", "-std=c11", "-O2", str(FIXTURE / "oracle.c"), "-o", str(binary)], capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError(result.stderr)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        names = ["oracle.c", "command.inc", "constants.h", "trace.csv"]
        (FIXTURE / "provenance.json").write_text(json.dumps({
            "reference": PIN,
            "scope": "Verbatim SetMoveEffect major-status branch and Tri Attack arm; unrelated secondary arms omitted. Original LCG. Services observe data, script choice and multi-turn cancellation, not animation or full scheduling.",
            "files": {name: digest((FIXTURE / name).read_bytes()) for name in names},
        }, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original status command rows; temporary executable removed")


if __name__ == "__main__":
    main()
