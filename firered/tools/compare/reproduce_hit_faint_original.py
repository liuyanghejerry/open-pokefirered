"""Reproduce original tryfaintmon's child admission, stack and physical PP cell.

Also pins the unchanged Grudge/DB/faint scripts and both controllers' single-PP
write cases. The host projects battle state/emit requests and skips friendship
bookkeeping. It does not emulate HP controllers, audio, animation or the ROM.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest
from reproduce_pursuit_original import function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/hit_faint"


def script(source, name):
    return re.search(r"^" + name + r"::\n(?:(?!^\S).*(?:\n|$))+", source, re.M)[0].rstrip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        source = (args.reference / "src/battle_script_commands.c").read_text()
        commands = [function(source, name) for name in ["TrySetDestinyBondToHappen", "Cmd_tryfaintmon"]]
        (FIXTURE / "commands.inc").write_text("\n\n".join(commands) + "\n")
        constants = []
        for path, names in {
            "include/constants/battle.h": ["B_SIDE_PLAYER", "STATUS2_DESTINY_BOND", "STATUS2_SUBSTITUTE", "STATUS3_GRUDGE", "SIDE_STATUS_SPIKES_DAMAGED", "HITMARKER_DESTINYBOND", "HITMARKER_PLAYER_FAINTED", "HITMARKER_GRUDGE", "HITMARKER_FAINTED"],
            "include/constants/battle_script_commands.h": ["BS_TARGET", "BS_ATTACKER"],
            "include/constants/moves.h": ["MOVE_STRUGGLE"],
            "include/constants/pokemon.h": ["MON_DATA_SPECIES"],
        }.items():
            text = (args.reference / path).read_text()
            constants += [re.search(r"^#define " + name + r"(?=\s|\().*$", text, re.M)[0] for name in names]
        (FIXTURE / "constants.h").write_text("\n".join(constants) + "\n")
        text = (args.reference / "data/battle_scripts_1.s").read_text()
        names = ["BattleScript_GrudgeTakesPp", "BattleScript_DestinyBondTakesLife", "BattleScript_FaintAttacker", "BattleScript_FaintTarget"]
        scripts = {name: script(text, name) for name in names}
        (FIXTURE / "scripts.s").write_text("\n\n".join(scripts.values()) + "\n")
        controllers = {}
        for name in ["player", "opponent"]:
            text = (args.reference / f"src/battle_controller_{name}.c").read_text()
            cases = re.findall(r"    case REQUEST_PPMOVE1_BATTLE:\n.*?        break;", text, re.S)
            case = next(case for case in cases if "SetMonData" in case)
            assert "MON_DATA_PP1 + gBattleBufferA[gActiveBattler][1] - REQUEST_PPMOVE1_BATTLE" in case
            controllers[name] = case
        (FIXTURE / "party_pp.inc").write_text("\n\n".join(controllers.values()) + "\n")
        data = {"reference": PIN, "scope": __doc__, "commands": {c.split("(", 1)[0].split()[-1]: digest(c.encode()) for c in commands}}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    # Check the ordering from the extracted original script, independently of
    # the Rust controller's phase names or numeric values.
    source = (FIXTURE / "scripts.s").read_text()
    commands = [line.strip().split()[0] for line in script(source, "BattleScript_DestinyBondTakesLife").splitlines()[1:]]
    assert commands == ["printstring", "waitmessage", "orword", "healthbarupdate", "datahpupdate", "tryfaintmon", "return"]
    assert "waitmessage B_WAIT_TIME_LONG" in source
    with tempfile.TemporaryDirectory(prefix="firered-hit-faint-original-") as directory:
        binary = Path(directory) / "oracle"
        subprocess.run(["cc", "-std=gnu11", "-O2", "-Wall", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p != manifest}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original faint-command rows and child-script order; temporary executable removed")


if __name__ == "__main__":
    main()
