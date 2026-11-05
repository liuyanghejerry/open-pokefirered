#!/usr/bin/env python3
"""Replay the pinned ENDTURN_YAWN table slot and UproarWakeUpCheck.

Controller, cancellation and script services record requests; this fixture
does not emulate animations, the preceding move or a complete ROM frame.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/yawn"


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
        util = (args.reference / "src/battle_util.c").read_text()
        start = util.index("            case ENDTURN_YAWN:  // yawn")
        case = util[start:util.index("            case ENDTURN_BATTLER_COUNT:", start)]
        commands = (args.reference / "src/battle_script_commands.c").read_text()
        start = commands.index("bool8 UproarWakeUpCheck(u8 battlerId)\n{")
        uproar = commands[start:commands.index("\nstatic void Cmd_jumpifcantmakeasleep", start)]
        (FIXTURE / "case.inc").write_text(case)
        (FIXTURE / "uproar.inc").write_text(uproar)
        definitions = {}
        for path in ["include/constants/battle.h", "include/constants/pokemon.h", "include/constants/battle_script_commands.h",
                     "include/constants/abilities.h", "include/constants/battle_string_ids.h", "include/battle_controllers.h",
                     "include/pokemon.h", "src/battle_util.c"]:
            for match in re.finditer(r"^#define ([A-Za-z_][A-Za-z_0-9]*)(?:[^\n]*\\\n)*[^\n]*", (args.reference / path).read_text(), re.M):
                definitions[match[1]] = match[0]
        text = case + uproar + (FIXTURE / "oracle.c").read_text()
        needed = set()
        while True:
            names = set(re.findall(r"\b[A-Z][A-Z_0-9]*\b", text)) & definitions.keys() - needed
            if not names:
                break
            needed |= names
            text += "\n" + "\n".join(definitions[n] for n in names)
        controllers = (args.reference / "include/battle_controllers.h").read_text()
        enums = [match[0] for match in re.finditer(r"enum(?:\s+\w+)?\s*\{.*?\};", util + controllers, re.S)
                 if any(name in match[0] for name in ["ENDTURN_YAWN", "BUFFER_A", "REQUEST_STATUS_BATTLE"])]
        (FIXTURE / "constants.h").write_text("\n".join(definitions[n] for n in sorted(needed)) + "\n" + "\n".join(enums) + "\n")
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-yawn-") as temporary:
        binary = Path(temporary) / "oracle"
        result = subprocess.run(["cc", "-std=c11", "-O2", str(FIXTURE / "oracle.c"), "-o", str(binary)], capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError(result.stderr)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        files = ["oracle.c", "case.inc", "uproar.inc", "constants.h", "trace.csv"]
        (FIXTURE / "provenance.json").write_text(json.dumps({"reference": PIN,
            "scope": "Original end-turn Yawn slot and Uproar function: timer, status, guards, sleep RNG and cancellation/data/script requests; not initial move or controller timing.",
            "files": {name: digest((FIXTURE / name).read_bytes()) for name in files}}, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original Yawn expiry rows; temporary executable removed")


if __name__ == "__main__":
    main()
