#!/usr/bin/env python3
"""Verify the original single-battler switch-in callback service trace.

--write --reference PATH refreshes literal functions at the pinned revision.
Compilation and execution use a temporary directory; no reports are archived.
"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_forced_switch_original import PIN, FIXTURE, digest, function

FUNCTIONS = {
    "player": ["SwitchIn_TryShinyAnimShowHealthbox", "SwitchIn_CleanShinyAnimShowSubstitute", "SwitchIn_HandleSoundAndEnd"],
    "opponent": ["SwitchIn_TryShinyAnim", "SwitchIn_ShowHealthbox", "SwitchIn_ShowSubstitute", "SwitchIn_HandleSoundAndEnd"],
}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--write", action="store_true")
    p.add_argument("--reference", type=Path)
    args = p.parse_args()
    manifest = FIXTURE / "controllers-provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        hashes = {}
        for side, names in FUNCTIONS.items():
            source = (args.reference / f"src/battle_controller_{side}.c").read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / f"{side}_switch_in.inc").write_text("\n\n".join(bodies.values()) + "\n")
            hashes[side] = {name: digest(body.encode()) for name, body in bodies.items()}
        data = {"reference": PIN, "functions": hashes,
                "scope": "Seven unchanged original switch-in callbacks; all four battlers and 256 flag combinations per reachable phase. Checks callback transitions and ordered service requests, including cry short-circuiting. Services are recorded, not simulated: this is not a full ball/shiny/audio/ROM trace."}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for filename, value in data["files"].items():
            assert digest((FIXTURE / filename).read_bytes()) == value, filename
    for side, hashes in data["functions"].items():
        source = (FIXTURE / f"{side}_switch_in.inc").read_text()
        for name, value in hashes.items():
            assert digest(function(source, name).encode()) == value, name
    with tempfile.TemporaryDirectory(prefix="firered-switch-in-") as directory:
        binary = Path(directory) / "controllers"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "controllers.c"), "-o", str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "controllers.csv").write_bytes(output)
        data["files"] = {name: digest((FIXTURE / name).read_bytes()) for name in
                         ["controllers.c", "player_switch_in.inc", "opponent_switch_in.inc", "controllers.csv"]}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert output == (FIXTURE / "controllers.csv").read_bytes()
    print(f"PASS: {len(output.splitlines())-1} original switch-in callback cases; temporary executable removed")


if __name__ == "__main__":
    main()
