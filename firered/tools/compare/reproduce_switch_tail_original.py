"""Original Cmd_moveend command-level switch-tail fixtures.

The unchanged command runs with Current=NONE, no pending damage/Synchronize,
no changed items and no active item/ability child. Hooks are explicit no-op
stubs, so rows prove history gates and visibility requests, not those hooks'
rules, controller timing, complete scripts, audio or ROM equivalence. Actual
Game tests cover immune/berry children and EXP-before-replacement ordering.
The separate item oracle runs the unchanged King's Rock/Shell Bell case
and Random with Current=NONE. It proves bank gates, RNG and child dispatch,
not the dispatched child's animation or controller timing.
The restoration oracle executes the unchanged MOVE_END item scan in two
banks, including fainted holders, combined status and non-restoration items.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/switch_tail"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        command = function((args.reference / "src/battle_script_commands.c").read_text(), "Cmd_moveend")
        (FIXTURE / "command.inc").write_text(command + "\n")
        item_function = (args.reference / "src/battle_util.c").read_text().split("\nu8 ItemBattleEffects(", 1)[1]
        item_case = re.search(r"    case ITEMEFFECT_KINGSROCK_SHELLBELL:.*?(?=\n    \}\n\n    return effect;)", item_function, re.S)[0]
        (FIXTURE / "item.inc").write_text(item_case + "\n")
        restore_case = re.search(r"    case ITEMEFFECT_MOVE_END:.*?(?=\n    case ITEMEFFECT_KINGSROCK_SHELLBELL:)", item_function, re.S)[0]
        (FIXTURE / "restore.inc").write_text(restore_case + "\n")
        random = function((args.reference / "src/random.c").read_text(), "Random")
        (FIXTURE / "random.inc").write_text(random + "\n")
        defines = {}
        headers = ["battle.h", "battle_util.h", "gba/defines.h", "random.h"] + ["constants/" + n + ".h" for n in ["global", "battle", "battle_script_commands", "battle_string_ids", "pokemon", "items", "hold_effects", "battle_move_effects", "moves"]]
        for header in headers:
            lines = iter((args.reference / "include" / header).read_text().splitlines())
            for line in lines:
                match = re.match(r"#define\s+(\w+)", line)
                if not match:
                    continue
                body = line
                while body.endswith("\\"):
                    body += "\n" + next(lines)
                defines[match[1]] = body
        moves = (args.reference / "src/data/battle_moves.h").read_text()
        entries = []
        for name in ["NONE", "POUND", "GROWL", "BATON_PASS", "WATER_PULSE"]:
            row = re.search(r"\[MOVE_" + name + r"\]\s*=\s*\{(.*?)\n    \}", moves, re.S)[1]
            fields = []
            for field in ["effect", "power", "type", "target", "flags"]:
                value = re.search(r"\." + field + r"\s*=\s*([^,]+)", row)[1]
                fields.append(f".{field} = {value}")
            entries.append(f"[MOVE_{name}] = {{" + ", ".join(fields) + "},")
        move_text = "\n".join(entries) + "\n"
        (FIXTURE / "moves.inc").write_text(move_text)
        needed = set(re.findall(r"\b[A-Z][A-Z0-9_]+\b", command + move_text + item_case + restore_case + random + (FIXTURE / "oracle.c").read_text() + (FIXTURE / "item_oracle.c").read_text() + (FIXTURE / "restore_oracle.c").read_text())) & defines.keys()
        while True:
            expanded = set(re.findall(r"\b[A-Z][A-Z0-9_]+\b", "\n".join(defines[n] for n in needed))) & defines.keys()
            if expanded <= needed:
                break
            needed |= expanded
        controllers = (args.reference / "include/battle_controllers.h").read_text()
        enums = [block[0] for block in re.finditer(r"enum\s*\{.*?\};", controllers, re.S)
                 if re.search(r"\b(BUFFER_A|REQUEST_STATUS_BATTLE)\b", block[0])]
        assert len(enums) == 2
        enums.extend(block[0] for block in re.finditer(r"enum\s*\{.*?\};", (args.reference / "src/battle_util.c").read_text(), re.S)
                     if re.search(r"\bITEM_STATUS_CHANGE\b", block[0]))
        assert len(enums) == 3
        (FIXTURE / "constants.h").write_text("\n".join(defines[n] for n in sorted(needed)) + "\n" + "\n".join(enums) + "\n")
        scripts = (args.reference / "data/battle_scripts_1.s").read_text()
        labels = ["BattleScript_ActionSwitch", "BattleScript_SpikesOnAttackerFainted", "BattleScript_FaintedMonSendOutNew", "BattleScript_PursuitDmgOnSwitchOut", "BattleScript_ItemHealHP_Ret"]
        blocks = [re.search(r"^" + name + r"::.*?(?=^\w+::|\Z)", scripts, re.M | re.S)[0].rstrip() for name in labels]
        # ActionSwitch contains local labels before its actual tail.
        blocks[0] = re.search(r"^BattleScript_DoSwitchOut::.*?(?=^BattleScript_PursuitDmgOnSwitchOut::)", scripts, re.M | re.S)[0].rstrip()
        blocks.append(re.search(r"^BattleScript_FaintedMonEnd::.*?(?=^\w+::)", scripts, re.M | re.S)[0].rstrip())
        (FIXTURE / "scripts.s").write_text("\n\n".join(blocks) + "\n")
        data = {"reference": PIN, "scope": __doc__, "command_sha256": digest(command.encode())}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    scripts = (FIXTURE / "scripts.s").read_text()
    assert re.search(r"switchineffects BS_ATTACKER\s+moveendcase MOVEEND_IMMUNITY_ABILITIES\s+moveendcase MOVEEND_MIRROR_MOVE\s+end2", scripts)
    assert re.search(r"getexp BS_ATTACKER\s+moveendall\s+goto BattleScript_HandleFaintedMon", scripts)
    assert "moveendfromto MOVEEND_ON_DAMAGE_ABILITIES, MOVEEND_CHOICE_MOVE" in scripts
    assert re.search(r"BattleScript_ItemHealHP_Ret::\s+playanimation BS_ATTACKER, B_ANIM_HELD_ITEM_EFFECT\s+printstring STRINGID_PKMNSITEMRESTOREDHPALITTLE\s+waitmessage B_WAIT_TIME_LONG", scripts)
    assert re.search(r"switchineffects BS_FAINTED\s+jumpifbattletype BATTLE_TYPE_DOUBLE, BattleScript_FaintedMonEnd", scripts)
    with tempfile.TemporaryDirectory(prefix="firered-switch-tail-original-") as directory:
        binary = Path(directory) / "oracle"
        subprocess.run(["cc", "-std=gnu11", "-O2", "-Wall", "-Werror", str(FIXTURE / "oracle.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
        subprocess.run(["cc", "-std=gnu11", "-O2", "-Wall", "-Werror", str(FIXTURE / "item_oracle.c"), "-o", str(binary)], check=True)
        items = subprocess.check_output([str(binary)])
        subprocess.run(["cc", "-std=gnu11", "-O2", "-Wall", "-Werror", str(FIXTURE / "restore_oracle.c"), "-o", str(binary)], check=True)
        restores = subprocess.check_output([str(binary)])
        if args.write:
            (FIXTURE / "trace.csv").write_bytes(actual)
            (FIXTURE / "items.csv").write_bytes(items)
            (FIXTURE / "restores.csv").write_bytes(restores)
            data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p != manifest}
            manifest.write_text(json.dumps(data, indent=2) + "\n")
        else:
            assert actual == (FIXTURE / "trace.csv").read_bytes()
            assert items == (FIXTURE / "items.csv").read_bytes()
            assert restores == (FIXTURE / "restores.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} history, {len(items.splitlines())} attacker item and {len(restores.splitlines())} restoration rows; temporary executable removed")


if __name__ == "__main__":
    main()
