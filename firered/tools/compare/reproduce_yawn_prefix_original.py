#!/usr/bin/env python3
"""Replay Yawn's original check commands in the original script order.

Inputs start after attackcanceler/attackstring/ppreduce. Only the no-calculation
branch of accuracycheck is included: no tutorial or ordinary accuracy branch.
Host pointers, ability bookkeeping and absorption services are adapters;
controllers, MoveEnd, animation and the complete ROM scheduler are not run.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/yawn_prefix"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def function(source, signature):
    start = source.index(signature + "\n{")
    return source[start:source.index("\n}", start) + 2] + "\n"


def extract(reference):
    assert subprocess.check_output(["git", "-C", str(reference), "rev-parse", "HEAD"], text=True).strip() == PIN
    source = (reference / "src/battle_script_commands.c").read_text()
    names = ["static void JumpIfMoveFailed(u8 adder, u16 move)",
             "static bool8 JumpIfMoveAffectedByProtect(u16 move)",
             "static void Cmd_jumpifability(void)",
             "static void Cmd_jumpifstatus2(void)",
             "static void Cmd_jumpifsideaffecting(void)",
             "bool8 UproarWakeUpCheck(u8 battlerId)",
             "static void Cmd_jumpifcantmakeasleep(void)",
             "static void Cmd_setyawn(void)"]
    commands = "\n".join(function(source, name) for name in names)
    start = source.index("    if (move == NO_ACC_CALC || move == NO_ACC_CALC_CHECK_LOCK_ON)")
    end = source.index("\n    else\n    {\n        u8 type,", start)
    commands += "\nstatic void no_calc_accuracy(void)\n{\n    u16 move = NO_ACC_CALC_CHECK_LOCK_ON;\n"
    commands += source[start:end] + "\n}\n"
    (FIXTURE / "commands.inc").write_text(commands)

    scripts = (reference / "data/battle_scripts_1.s").read_text()
    start = scripts.index("BattleScript_EffectYawn::")
    script = scripts[start:scripts.index("\tattackanimation", start)]
    (FIXTURE / "script.s").write_text(script)
    emitted = []
    checks = 0
    for line in script.splitlines()[4:]:
        opcode, operands = line.strip().split(None, 1)
        args = operands.split(", ")
        checks += 1
        emitted.append(f"    checks = {checks}; reset_command();")
        if opcode == "jumpifability":
            assert args[0] == "BS_TARGET" and args[2] == "BattleScript_PrintBankAbilityMadeIneffective"
            emitted += [f"    command[1] = BS_TARGET; command[2] = {args[1]};", "    Cmd_jumpifability();", "    if (failed()) return 311;"]
        elif opcode == "jumpifstatus2":
            assert args == ["BS_TARGET", "STATUS2_SUBSTITUTE", "BattleScript_ButItFailed"]
            emitted += ["    command[1] = BS_TARGET; put32(command + 2, STATUS2_SUBSTITUTE);", "    Cmd_jumpifstatus2();", "    if (failed()) return but_failed();"]
        elif opcode == "jumpifsideaffecting":
            assert args == ["BS_TARGET", "SIDE_STATUS_SAFEGUARD", "BattleScript_SafeguardProtected"]
            emitted += ["    command[1] = BS_TARGET; put32(command + 2, SIDE_STATUS_SAFEGUARD);", "    Cmd_jumpifsideaffecting();", "    if (failed()) return 80;"]
        elif opcode == "accuracycheck":
            assert args == ["BattleScript_ButItFailed", "NO_ACC_CALC_CHECK_LOCK_ON"]
            emitted += ["    no_calc_accuracy();", "    if (failed()) return but_failed();"]
        elif opcode in ["jumpifcantmakeasleep", "setyawn"]:
            assert args == ["BattleScript_ButItFailed"]
            emitted += [f"    Cmd_{opcode}();", "    if (failed()) return but_failed();"]
        else:
            raise AssertionError(opcode)
    assert checks == 7
    (FIXTURE / "sequence.inc").write_text("\n".join(emitted) + "\n    return 182;\n")

    definitions = {}
    for name in ["include/constants/battle.h", "include/constants/pokemon.h",
                 "include/constants/battle_script_commands.h", "include/constants/abilities.h",
                 "include/constants/battle_string_ids.h", "include/battle_util.h",
                 "src/battle_script_commands.c"]:
        for match in re.finditer(r"^#define ([A-Za-z_][A-Za-z_0-9]*)(?:[^\n]*\\\n)*[^\n]*", (reference / name).read_text(), re.M):
            definitions[match[1]] = match[0]
    text = commands + "\n".join(emitted) + (FIXTURE / "oracle.c").read_text()
    needed = set()
    while True:
        names = set(re.findall(r"\b[A-Z][A-Z_0-9]*\b", text)) & definitions.keys() - needed
        if not names:
            break
        needed |= names
        text += "\n" + "\n".join(definitions[n] for n in names)
    (FIXTURE / "constants.h").write_text("\n".join(definitions[n] for n in sorted(needed)) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    if args.write:
        assert args.reference
        extract(args.reference)
    else:
        provenance = json.loads((FIXTURE / "provenance.json").read_text())
        assert provenance["reference"] == PIN
        for name, expected in provenance["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == expected, name
    with tempfile.TemporaryDirectory(prefix="firered-yawn-prefix-") as temporary:
        binary = Path(temporary) / "oracle"
        result = subprocess.run(["cc", "-std=c11", "-O2", str(FIXTURE / "oracle.c"), "-o", str(binary)], capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError(result.stderr)
        actual = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "trace.csv").write_bytes(actual)
        names = ["oracle.c", "commands.inc", "constants.h", "script.s", "sequence.inc", "trace.csv"]
        (FIXTURE / "provenance.json").write_text(json.dumps({
            "reference": PIN,
            "scope": __doc__,
            "files": {name: digest((FIXTURE / name).read_bytes()) for name in names},
        }, indent=2) + "\n")
    else:
        assert actual == (FIXTURE / "trace.csv").read_bytes()
    print(f"PASS: {len(actual.splitlines())} original Yawn prefix rows; temporary executable removed")


if __name__ == "__main__":
    main()
