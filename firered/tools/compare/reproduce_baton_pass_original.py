"""Unchanged AnimBatonPassPokeball callback with explicit sprite/matrix services.

This proves callback state, scale, visibility and lifetime, not full-ROM raster
or the timing of the battle/menu controller. Game tests exercise those owners.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/baton_pass"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        source = function((args.reference / "src/battle_anim_effects_3.c").read_text(), "AnimBatonPassPokeball")
        (FIXTURE / "callback.inc").write_text(source + "\n")
        data = {"reference": PIN, "scope": __doc__, "callback_sha256": digest(source.encode())}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    with tempfile.TemporaryDirectory(prefix="firered-baton-original-") as tmp:
        binary = Path(tmp) / "oracle"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p != manifest}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original Baton Pass callback rows; temporary executable removed")


if __name__ == "__main__":
    main()
