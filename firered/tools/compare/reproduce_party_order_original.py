"""Check non-MULTI party ordering against the original C functions.

Thirty starting pairs and every permutation/physical-ID swap on all four
battlers are covered. Only permutation digests and reusable source are kept.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path
from reproduce_battle_party_original import function
from reproduce_forced_switch_original import PIN, digest

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-data/tests/fixtures/party_order"
GROUPS = {
    "src/party_menu.c": ["BufferBattlePartyOrderBySide", "GetPartyIdFromBattleSlot",
                         "SetPartyIdAtBattleSlot", "SwitchPartyMonSlots", "GetPartyIdFromBattlePartyId"],
    "src/battle_main.c": ["UpdatePartyOwnerOnSwitch_NonMulti"],
}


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
    with tempfile.TemporaryDirectory(prefix="firered-party-order-original-") as directory:
        binary = Path(directory) / "party-order"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                        str(FIXTURE / "runner.c"), "-o", str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "expected.csv").write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert output == (FIXTURE / "expected.csv").read_bytes()
    print("PASS: 30 initial orders, 103680 original party swaps; temporary executable removed")


if __name__ == "__main__":
    main()
