#!/usr/bin/env python3
"""Replay original Day-Care mail transfers; growth and field callbacks are stubs."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/daycare_mail"


def extract(source, name):
    match = re.search(r"^(?:static )?[\w *]+\b" + name + r"\([^;]*?\)\n\{", source, re.M)
    assert match, name
    end = source.index("\n}\n", match.start()) + 3
    return source[match.start():end]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        functions = []
        for filename, names in {
            "src/string_util.c": ["StringCopy_Nickname"],
            "src/mail_data.c": ["ClearMailStruct", "MonHasMail", "GiveMailToMon", "SpeciesToMailSpecies", "GiveMailToMon2", "TakeMailFromMon"],
            "src/daycare.c": ["DayCare_GetMonNickname", "DayCare_GetBoxMonNickname", "StorePokemonInDaycare", "TakeSelectedPokemonFromDaycare", "ClearDaycareMonMail"],
        }.items():
            source = (args.reference / filename).read_text()
            functions.extend(extract(source, name) for name in names)
        (FIXTURE / "original.inc").write_text("\n\n".join(functions) + "\n")
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest(FIXTURE / name) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-daycare-mail-c-") as temporary:
        binary = Path(temporary) / "oracle"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "cases.csv").write_bytes(actual)
        provenance = {
            "reference": PIN,
            "scope": "Unmodified StorePokemonInDaycare/TakeSelectedPokemonFromDaycare and native mail functions. 12 stationery IDs, six old party slots, seven later allocation states including full. Explicit byte hashes cover all 16 bank records and DayCareMail names/payload/language; pickup also includes held item/mail ID. Box/stat/party-compaction services are stubs and mon level is 100, so this does not validate growth, RNG, field script or frame scheduling. C uses a normal Pikachu allocation snapshot; Unown conversion is outside this oracle.",
            "files": {name: digest(FIXTURE / name) for name in ("oracle.c", "original.inc", "cases.csv")},
        }
        (FIXTURE / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "cases.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original Day-Care mail transfer cases; temporary executable removed")


if __name__ == "__main__":
    main()
