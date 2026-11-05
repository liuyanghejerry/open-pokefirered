"""Verify initial party IDs, doubles eligibility and transition level sums.

The unchanged C functions run against declared GetMonData views. The exhaustive
8^6 input matrix includes fainted, Egg, Bad Egg, empty and statused records.
Only eight rolling digests are retained; no disposable trace/build is archived.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/battle_party"
GROUPS = {
    "src/battle_controllers.c": ["SetBattlePartyIds"],
    "src/pokemon.c": ["CalculatePlayerPartyCount", "GetMonsStateToDoubles"],
    "src/script_pokemon_util.c": ["HasEnoughMonsForDoubleBattle"],
    "src/battle_setup.c": ["GetSumOfPlayerPartyLevel"],
    "src/trainer_tower.c": ["GetPartyMaxLevel"],
}

def function(source, name):
    start = re.search(r"^(?:static )?(?:void|u8|u16|s32) " + name + r"\([^;]*?\)\n\{", source, re.M)
    assert start, name
    depth = 0
    for end in range(source.index("{", start.start()), len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[start.start():end+1]
    raise AssertionError(name)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        bodies = {}
        for path, names in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies.update({name: function(source, name) for name in names})
        (FIXTURE / "native.inc").write_text("\n\n".join(bodies.values()) + "\n")
        data = {"reference": PIN, "functions": {name: digest(body.encode()) for name, body in bodies.items()}, "scope": __doc__}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    source = (FIXTURE / "native.inc").read_text()
    for name, sha in data["functions"].items():
        assert digest(function(source, name).encode()) == sha
    with tempfile.TemporaryDirectory(prefix="firered-battle-party-original-") as directory:
        binary = Path(directory) / "party"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                        str(FIXTURE / "runner.c"), "-o", str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "expected.csv").write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert output == (FIXTURE / "expected.csv").read_bytes()
    print("PASS: 262144 original party-selection/eligibility/level cases; temporary executable removed")

if __name__ == "__main__":
    main()
