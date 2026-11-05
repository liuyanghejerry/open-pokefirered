#!/usr/bin/env python3
"""Reproduce original Synchronize + the primary-status part of SetMoveEffect.

The extracted command bodies are verbatim. Controller/script services record
requests; they do not emulate animation, printing, scheduling or a whole battle.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/synchronize"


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
        end = commands.index("\n    else\n    {\n        if (gBattleMons[gEffectBattler].status2", start)
        primary = commands[start:end] + "\n}\n"
        (FIXTURE / "primary.inc").write_text(primary)
        util = (args.reference / "src/battle_util.c").read_text()
        start = util.index("        case ABILITYEFFECT_SYNCHRONIZE: // 7")
        end = util.index("        case ABILITYEFFECT_INTIMIDATE1:", start)
        (FIXTURE / "cases.inc").write_text(util[start:end])
        headers = ["include/constants/battle.h", "include/constants/pokemon.h",
                   "include/constants/battle_script_commands.h",
                   "include/constants/abilities.h", "include/constants/battle_string_ids.h",
                   "include/battle_util.h"]
        definitions = {}
        for path in headers:
            header = (args.reference / path).read_text()
            for match in re.finditer(r"^#define ([A-Za-z_][A-Za-z_0-9]*)(?:[^\n]*\\\n)*[^\n]*", header, re.M):
                definitions[match[1]] = match[0]
        definitions.pop("WEATHER_HAS_EFFECT", None)  # Host service; no freeze cases in this matrix.
        text = primary + util[start:end] + (FIXTURE / "oracle.c").read_text()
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
    with tempfile.TemporaryDirectory(prefix="firered-synchronize-") as temporary:
        binary = Path(temporary) / "oracle"
        result = subprocess.run(["cc", "-std=c11", "-O2", str(FIXTURE / "oracle.c"), "-o", str(binary)], capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError(result.stderr)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        files = ["oracle.c", "primary.inc", "cases.inc", "constants.h", "trace.csv"]
        (FIXTURE / "provenance.json").write_text(json.dumps({
            "reference": PIN,
            "scope": "Verbatim Synchronize cases and primary-status SetMoveEffect. Poison/burn/paralysis/toxic; both cases/roles, status/sub/HP/type/ability/marker gates. Services only observe controller data and script selection; no animation or full emulator claim.",
            "files": {name: digest((FIXTURE / name).read_bytes()) for name in files},
        }, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original Synchronize command rows; temporary executable removed")


if __name__ == "__main__":
    main()
