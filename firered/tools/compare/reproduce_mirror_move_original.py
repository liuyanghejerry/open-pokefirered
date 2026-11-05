"""Original Mirror Move chooser, move-end writer and script-order fixtures.

The chooser executes the unchanged command and Random. GetMoveTarget is a
stub, so chooser rows exclude its RNG; the app's target producer is verified
separately. The writer is the verbatim Cmd_moveend case. This is not a ROM,
controller, animation or complete battle-script scheduler emulator.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/mirror_move"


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
        chooser = function(source, "Cmd_trymirrormove")
        writer = re.search(r"        case MOVEEND_MIRROR_MOVE:.*?(?=        case MOVEEND_NEXT_TARGET:)", source, re.S)[0].rstrip()
        random = function((args.reference / "src/random.c").read_text(), "Random")
        for name, value in [("chooser.inc", chooser), ("writer.inc", writer), ("random.inc", random)]:
            (FIXTURE / name).write_text(value + "\n")
        headers = {
            "include/constants/battle.h": ["MAX_BATTLERS_COUNT", "HITMARKER_ATTACKSTRING_PRINTED", "HITMARKER_OBEYS", "HITMARKER_FAINTED", "MOVE_RESULT_MISSED", "MOVE_RESULT_DOESNT_AFFECT_FOE", "MOVE_RESULT_FAILED", "MOVE_RESULT_NO_EFFECT"],
            "include/constants/pokemon.h": ["FLAG_MAKES_CONTACT", "FLAG_PROTECT_AFFECTED", "FLAG_MAGIC_COAT_AFFECTED", "FLAG_MIRROR_MOVE_AFFECTED", "FLAG_KINGS_ROCK_AFFECTED"],
            "include/constants/moves.h": ["MOVE_NONE", "MOVE_POUND", "MOVE_GROWL", "MOVE_MIRROR_MOVE", "MOVE_WATER_PULSE", "MOVE_UNAVAILABLE"],
            "include/random.h": ["RAND_MULT", "ISO_RANDOMIZE1"],
            "include/battle.h": ["NO_TARGET_OVERRIDE"],
            "include/gba/defines.h": ["TRUE"],
        }
        constants = ["#define MOVEEND_MIRROR_MOVE 15"]
        for path, names in headers.items():
            text = (args.reference / path).read_text()
            constants += [re.search(r"^#define " + name + r"(?=\s|\().*$", text, re.M)[0] for name in names]
        (FIXTURE / "constants.h").write_text("\n".join(constants) + "\n")
        moves = (args.reference / "src/data/battle_moves.h").read_text()
        entries = []
        for name in ["NONE", "POUND", "GROWL", "MIRROR_MOVE", "WATER_PULSE"]:
            flags = re.search(r"\[MOVE_" + name + r"\].*?\.flags = ([^,]+)", moves, re.S)[1]
            entries.append(f"[MOVE_{name}] = {{.flags = {flags}}},")
        (FIXTURE / "moves.inc").write_text("\n".join(entries) + "\n")
        scripts = (args.reference / "data/battle_scripts_1.s").read_text()
        script = re.search(r"^BattleScript_EffectMirrorMove::.*?(?=^BattleScript_EffectAttackUp::)", scripts, re.M | re.S)[0].rstrip()
        (FIXTURE / "script.s").write_text(script + "\n")
        data = {"reference": PIN, "scope": __doc__, "source_hashes": {"chooser": digest(chooser.encode()), "writer": digest(writer.encode()), "Random": digest(random.encode())}}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    commands = [line.strip().split()[0] for line in (FIXTURE / "script.s").read_text().splitlines()[1:] if line.strip()]
    assert commands == ["attackcanceler", "attackstring", "pause", "trymirrormove", "ppreduce", "orbyte", "printstring", "waitmessage", "goto"]
    count = 0
    with tempfile.TemporaryDirectory(prefix="firered-mirror-original-") as directory:
        binary = Path(directory) / "oracle"
        subprocess.run(["cc", "-std=gnu11", "-O2", "-Wall", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        for command in ["choose", "choose_single", "write"]:
            actual = subprocess.check_output([str(binary), command])
            path = FIXTURE / f"{command}.csv"
            if args.write:
                path.write_bytes(actual)
            else:
                assert actual == path.read_bytes(), command
            count += len(actual.splitlines())
    if args.write:
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p != manifest}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    print(f"PASS: {count} original Mirror Move chooser/writer rows and script order; temporary executable removed")


if __name__ == "__main__":
    main()
