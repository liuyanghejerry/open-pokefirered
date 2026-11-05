"""Reproduce unchanged recall callbacks and visual tasks; no audio/device.

The C services expose sprite/matrix writes and controller calls. This oracle
does not emulate full particle, palette, sound or animation-script scheduling.
Those resource lifetimes are exercised through the shared Game tests.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/return_to_ball"
GROUPS = {
    "player": ("src/battle_controller_player.c", ["PlayerHandleReturnMonToBall", "DoSwitchOutAnimation", "FreeMonSpriteAfterSwitchOutAnim"]),
    "opponent": ("src/battle_controller_opponent.c", ["OpponentHandleReturnMonToBall", "DoSwitchOutAnimation", "FreeMonSpriteAfterSwitchOutAnim"]),
    "visual": ("src/battle_anim_special.c", ["AnimTask_SwitchOutShrinkMon", "AnimTask_SwapMonSpriteToFromSubstitute"]),
    "offset": ("src/battle_anim_mons.c", ["SetBattlerSpriteYOffsetFromYScale"]),
}
SPECIES = ["BULBASAUR", "CHARIZARD", "PORYGON", "CASTFORM"]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        groups = {}
        for group, (path, names) in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / f"{group}.inc").write_text("\n\n".join(bodies.values()) + "\n")
            groups[group] = {name: digest(body.encode()) for name, body in bodies.items()}
        coords = []
        for side in ["back", "front"]:
            source = (args.reference / f"src/data/pokemon_graphics/{side}_pic_coordinates.h").read_text()
            coords.append([int(re.search(r"\[SPECIES_" + name + r"\].*?\.y_offset\s*=\s*(\d+)", source, re.S)[1]) for name in SPECIES])
        elevation_source = (args.reference / "src/data/pokemon_graphics/enemy_mon_elevation.h").read_text()
        elevation = []
        for name in SPECIES:
            match = re.search(r"\[SPECIES_" + name + r"\]\s*=\s*(\d+)", elevation_source)
            elevation.append(int(match[1]) if match else 0)
        forms = (args.reference / "src/battle_anim_mons.c").read_text()
        form_elevation = int(re.search(r"sCastformElevations.*?\[CASTFORM_NORMAL\]\s*=\s*(\d+)", forms, re.S)[1])
        form_back = int(re.search(r"sCastformBackSpriteYCoords.*?\[CASTFORM_NORMAL\]\s*=\s*(\d+)", forms, re.S)[1])
        positions = [coords[0].copy(), [y-e for y,e in zip(coords[1],elevation)]]
        positions[0][3] = form_back
        positions[1][3] = coords[1][3]-form_elevation
        header = ""
        for name, table in [("offsets",coords),("positions",positions)]:
            header += "static const int " + name + "[2][4] = {" + ",".join("{" + ",".join(map(str, row)) + "}" for row in table) + "};\n"
        (FIXTURE / "coordinates.h").write_text(header)
        data = {"reference": PIN, "functions": groups, "species": SPECIES, "scope": __doc__}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data["functions"].items():
        source = (FIXTURE / f"{group}.inc").read_text()
        for name, sha in hashes.items():
            assert digest(function(source, name).encode()) == sha
    with tempfile.TemporaryDirectory(prefix="firered-recall-original-") as directory:
        binary = Path(directory) / "recall"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "runner.c"), "-o", str(binary)], check=True)
        result = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "expected.csv").write_bytes(result)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert result == (FIXTURE / "expected.csv").read_bytes()
    print(f"PASS: {len(result.splitlines())} original recall controller/task rows; temporary executable removed")

if __name__ == "__main__":
    main()
