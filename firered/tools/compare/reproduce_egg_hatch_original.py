#!/usr/bin/env python3
"""Replay the original hatch callback through the first cry, without devices."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_daycare_mail_original import extract, PIN

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/egg_hatch"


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
        for path, names in {
            "src/random.c": ["Random"],
            "src/trig.c": ["Sin"],
            "src/palette.c": ["IsSoftwarePaletteFadeFinishing", "UpdateNormalPaletteFade", "BeginNormalPaletteFade"],
            "src/daycare.c": ["Task_EggHatchPlayBGM", "CB2_EggHatch_1", "SpriteCB_Egg_0", "SpriteCB_Egg_1", "SpriteCB_Egg_2", "SpriteCB_Egg_3", "SpriteCB_Egg_4", "SpriteCB_Egg_5", "SpriteCB_EggShard", "CreateRandomEggShardSprite", "CreateEggShardSprite"],
        }.items():
            source = (args.reference / path).read_text()
            parts.extend(extract(source, name) for name in names)
        (FIXTURE / "original.inc").write_text("\n\n".join(parts) + "\n")
        tables = []
        for path, pattern in [
            ("src/trig.c", r"const s16 gSineTable\[\] =\s*\{.*?\};"),
            ("src/daycare.c", r"static const s16 sEggShardVelocities\[\]\[2\] =\s*\{.*?\};"),
        ]:
            tables.append(re.search(pattern, (args.reference / path).read_text(), re.S)[0])
        (FIXTURE / "tables.inc").write_text("\n\n".join(tables) + "\n")
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest(name) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-hatch-c-") as directory:
        binary = Path(directory) / "oracle"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-Wno-unused-parameter", "-Wno-sign-compare", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "frames.csv").write_bytes(actual)
        provenance = {
            "reference": PIN,
            "scope": "Unmodified CB2_EggHatch_1 through its first PlayCry_Normal, Task_EggHatchPlayBGM, all egg/shard callbacks, Random, Sin and normal palette fade functions. Four seeds/front-picture offsets; one original VBlank Random per callback, native sprite-slot callback ordering and s16 shard integration. Graphics/VRAM, affine matrices, text, audio players, mon creation, naming and field return are explicit service stubs or outside this trace; Game tests exercise those boundaries separately. This is not full ROM execution.",
            "files": {name: digest(name) for name in ("oracle.c", "original.inc", "tables.inc", "frames.csv")},
        }
        (FIXTURE / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "frames.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original hatch callback frames; temporary executable removed")


if __name__ == "__main__":
    main()
