"""Check unchanged party-summary C callbacks, controllers and resource writes.

The service harness supplies sprite/task allocation and records register writes;
it does not emulate OAM scanout, audio playback or full battle scripts. Game
tests exercise the actual replacement command path and native raster separately.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/party_summary"
GROUPS = {
    "interface": ("src/battle_interface.c", [
        "CreatePartyStatusSummarySprites", "Task_HidePartyStatusSummary",
        "Task_HidePartyStatusSummary_BattleStart_1", "Task_HidePartyStatusSummary_BattleStart_2",
        "Task_HidePartyStatusSummary_DuringBattle", "SpriteCB_PartySummaryBar",
        "SpriteCB_PartySummaryBar_Exit", "SpriteCB_PartySummaryBall_OnBattleStart",
        "SpriteCB_PartySummaryBall_Exit", "SpriteCB_PartySummaryBall_OnSwitchout"]),
    "player": ("src/battle_controller_player.c", ["PlayerHandleDrawPartyStatusSummary", "EndDrawPartyStatusSummary", "PlayerHandleHidePartyStatusSummary"]),
    "opponent": ("src/battle_controller_opponent.c", ["OpponentHandleDrawPartyStatusSummary", "EndDrawPartyStatusSummary", "OpponentHandleHidePartyStatusSummary"]),
}

def function(source, name):
    start = re.search(r"^(?:static )?(?:void|u8) " + name + r"\([^;]*?\)\n\{", source, re.M)
    assert start, name
    depth = 0
    for end in range(source.index("{", start.start()), len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[start.start():end+1]
    raise AssertionError(name)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--write", action="store_true")
    p.add_argument("--reference", type=Path)
    args = p.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        groups = {}
        for group, (path, names) in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            prefix = ""
            if group == "interface":
                prefix = source[source.index("#define tBattler                data[0]"):source.index("u8 CreatePartyStatusSummarySprites(")] + "\n"
            (FIXTURE / f"{group}.inc").write_text(prefix + "\n\n".join(bodies.values()) + "\n")
            groups[group] = {name: digest(body.encode()) for name, body in bodies.items()}
        data = {"reference": PIN, "functions": groups, "scope": __doc__}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data["functions"].items():
        source = (FIXTURE / f"{group}.inc").read_text()
        for name, sha in hashes.items():
            assert digest(function(source, name).encode()) == sha
    with tempfile.TemporaryDirectory(prefix="firered-summary-original-") as directory:
        binary = Path(directory) / "summary"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-Wno-unused-variable", str(FIXTURE / "runner.c"), "-o", str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "expected.csv").write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert output == (FIXTURE / "expected.csv").read_bytes()
    print(f"PASS: {len(output.splitlines())} original party-summary frames; temporary executable removed")

if __name__ == "__main__":
    main()
