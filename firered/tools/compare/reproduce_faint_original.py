#!/usr/bin/env python3
"""Reproduce original faint callbacks in a disposable C process, without audio.

--write --reference PATH extracts unchanged functions at the pinned revision.
This checks controllers, sprite/row writes and release, not an entire ROM run.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, FIXTURE, digest, function

FUNCTIONS = {
    "sprite": ("src/battle_main.c", ["SpriteCB_FaintOpponentMon", "SpriteCB_AnimFaintOpponent", "SpriteCB_FaintSlideAnim"]),
    "player": ("src/battle_controller_player.c", ["PlayerHandleFaintAnimation", "FreeMonSpriteAfterFaintAnim"]),
    "opponent": ("src/battle_controller_opponent.c", ["OpponentHandleFaintAnimation", "HideHealthboxAfterMonFaint"]),
}
CASES = [("BULBASAUR", 0, 0), ("CHARIZARD", 0, 0), ("GROUDON", 0, 0),
         ("UNOWN", 0, 0), ("UNOWN", 0, 0x01020000), ("CASTFORM", 0, 0),
         ("CASTFORM", 1, 0), ("CASTFORM", 2, 0), ("CASTFORM", 3, 0)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "faint-provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        hashes = {}
        for group, (path, names) in FUNCTIONS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / f"faint_{group}.inc").write_text("\n\n".join(bodies.values()) + "\n")
            hashes[group] = {name: digest(body.encode()) for name, body in bodies.items()}
        constants = (args.reference / "include/constants/species.h").read_text()
        coords = (args.reference / "src/data/pokemon_graphics/front_pic_coordinates.h").read_text()
        forms = (args.reference / "src/battle_anim_mons.c").read_text()
        table = forms[forms.index("const struct MonCoords gCastformFrontSpriteCoords"):]
        table = table[:table.index("};") + 2]
        castform = list(map(int, re.findall(r"\.y_offset\s*=\s*(\d+)", table)))
        names = {"NONE", "UNOWN", "CASTFORM"} | {name for name, _, _ in CASES}
        header = [re.search(r"^#define SPECIES_" + name + r"\s+.*$", constants, re.M)[0] for name in sorted(names)]
        header += [re.search(r"^#define " + name + r"\s+.*$", constants, re.M)[0] for name in ("SPECIES_EGG", "NUM_SPECIES")]
        rows = []
        for name, form, pid in CASES:
            letter = (((pid & 0x03000000) >> 18) | ((pid & 0x30000) >> 12) | ((pid & 0x300) >> 6) | (pid & 3)) % 28
            key = name if name != "UNOWN" or letter == 0 else "UNOWN_" + (chr(65 + letter) if letter < 26 else ["EMARK", "QMARK"][letter - 26])
            offset = castform[form] if name == "CASTFORM" else int(re.search(r"\[SPECIES_" + key + r"\].*?\.y_offset\s*=\s*(\d+)", coords, re.S)[1])
            rows.append(f'{{"{name}", SPECIES_{name}, {form}, {pid}u, {offset}}}')
        header += ["static const struct Case cases[] = {" + ",\n".join(rows) + "};"]
        (FIXTURE / "faint_coordinates.h").write_text("\n".join(header) + "\n")
        data = {"reference": PIN, "functions": hashes, "scope": __doc__}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data["functions"].items():
        source = (FIXTURE / f"faint_{group}.inc").read_text()
        for name, sha in hashes.items():
            assert digest(function(source, name).encode()) == sha
    with tempfile.TemporaryDirectory(prefix="firered-faint-original-") as tmp:
        binary = Path(tmp) / "faint"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "faint.c"), "-o", str(binary)], check=True)
        result = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "faint.csv").write_bytes(result)
        data["files"] = {name: digest((FIXTURE / name).read_bytes()) for name in
                         ["faint.c", "faint_coordinates.h", "faint_sprite.inc", "faint_player.inc", "faint_opponent.inc", "faint.csv"]}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert result == (FIXTURE / "faint.csv").read_bytes()
    print(f"PASS: {len(result.splitlines()) - 1} original faint callback frames")


if __name__ == "__main__":
    main()
