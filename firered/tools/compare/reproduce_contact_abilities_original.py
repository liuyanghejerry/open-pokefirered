#!/usr/bin/env python3
"""Run the verbatim ON_DAMAGE ability switch from the pinned FireRed source.

The host records branch selection and writes. Gender decoding and script-stack
services are leaves; status children, animation and whole-battle scheduling are
not emulated by this command fixture.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/contact_abilities"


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
        start = util.index("        case ABILITYEFFECT_ON_DAMAGE: // Think contact abilities.")
        end = util.index("        case ABILITYEFFECT_IMMUNITY:", start)
        cases = util[start:end]
        (FIXTURE / "cases.inc").write_text(cases)
        definitions = {}
        for path in ["include/constants/battle.h", "include/constants/pokemon.h",
                     "include/constants/battle_script_commands.h", "include/constants/abilities.h",
                     "include/constants/moves.h", "include/battle.h", "include/battle_util.h", "src/battle_util.c"]:
            for match in re.finditer(r"^#define ([A-Za-z_][A-Za-z_0-9]*)(?:[^\n]*\\\n)*[^\n]*", (args.reference / path).read_text(), re.M):
                definitions[match[1]] = match[0]
        # Window buffers, type assignment and gender decoding are host leaves.
        for name in ["IS_BATTLER_OF_TYPE", "SET_BATTLER_TYPE", "PREPARE_TYPE_BUFFER"]:
            definitions.pop(name, None)
        text = cases + (FIXTURE / "oracle.c").read_text()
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
    with tempfile.TemporaryDirectory(prefix="firered-contact-") as temporary:
        binary = Path(temporary) / "oracle"
        result = subprocess.run(["cc", "-std=c11", "-O2", str(FIXTURE / "oracle.c"), "-o", str(binary)], capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError(result.stderr)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        files = ["oracle.c", "cases.inc", "constants.h", "trace.csv"]
        (FIXTURE / "provenance.json").write_text(json.dumps({
            "reference": PIN,
            "scope": "Verbatim ON_DAMAGE switch: seven abilities, both actors, 24 gate profiles and 16 RNG seeds. Records raw type/infatuation/damage/marker/effect-byte writes and child script choice; gender/stack services are stubs. No animation or complete ROM claim.",
            "files": {name: digest((FIXTURE / name).read_bytes()) for name in files},
        }, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original contact ability rows; temporary executable removed")


if __name__ == "__main__":
    main()
