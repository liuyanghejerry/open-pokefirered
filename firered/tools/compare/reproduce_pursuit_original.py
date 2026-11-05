"""Reproduce original Pursuit admission, damagecalc and Cmd_typecalc.

Admission executes the unchanged command twice, with its actual selected-action
and turn-order registers. Damage reuses the maintained original C base harness;
these Dark cases have no Cloud Nine/Air Lock/Plus/Minus or Enigma overrides.
This is a command/arithmetic oracle, not a whole battle/audio emulator.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "crates/firered-app/tests/fixtures/pursuit"
BASE = ROOT / "assets/recreation-battle-pp/present-double-damage-native/present-double-damage.original.c"
TYPE = ROOT / "assets/opponent_switch_native/oracle.c"


def function(source, name):
    match = re.search(r"^(?:static )?(?:void|s32|u8) " + name + r"\([^;]*?\)[^\n;]*\n\{", source, re.M)
    assert match, name
    depth = 0
    for end in range(source.index("{", match.start()), len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[match.start():end + 1]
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
        source = (args.reference / "src/battle_script_commands.c").read_text()
        body = function(source, "Cmd_jumpifnopursuitswitchdmg")
        (FIXTURE / "admission.inc").write_text(body + "\n")
        functions = {"Cmd_jumpifnopursuitswitchdmg": digest(body.encode())}
        type_functions = []
        for name in ["ModulateDmgByType", "Cmd_typecalc"]:
            original = function(source, name)
            functions[name] = digest(original.encode())
            type_functions.append(original)
        (FIXTURE / "type.inc").write_text("\n\n".join(type_functions) + "\n")
        original = function(source, "AttacksThisTurn")
        assert original == function(TYPE.read_text(), "AttacksThisTurn")
        functions["AttacksThisTurn"] = digest(original.encode())
        pattern = r"const u8 gTypeEffectiveness\[336\] =\n\{.*?\n\};"
        original_table = re.search(pattern, (args.reference / "src/battle_main.c").read_text(), re.S).group()
        assert original_table == re.search(pattern, TYPE.read_text(), re.S).group()
        functions["gTypeEffectiveness"] = digest(original_table.encode())
        for name, path in [("CalculateBaseDamage", "src/pokemon.c"), ("Cmd_damagecalc", "src/battle_script_commands.c")]:
            original = function((args.reference / path).read_text(), name)
            assert original == function(BASE.read_text(), name), name
            functions[name] = digest(original.encode())
        data = {"reference": PIN, "functions": functions, "base_harness": digest(BASE.read_bytes()), "type_harness": digest(TYPE.read_bytes()), "scope": __doc__}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        assert digest(BASE.read_bytes()) == data["base_harness"]
        assert digest(TYPE.read_bytes()) == data["type_harness"]
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    rows = 0
    with tempfile.TemporaryDirectory(prefix="firered-pursuit-original-") as directory:
        for name in ["admission", "damage", "type"]:
            binary = Path(directory) / name
            subprocess.run(["cc", "-std=c11", "-O2", str(FIXTURE / f"{name}.c"), "-o", str(binary)], check=True)
            result = subprocess.check_output([str(binary)])
            expected = FIXTURE / f"{name}.csv"
            if args.write:
                expected.write_bytes(result)
            else:
                assert result == expected.read_bytes(), name
            rows += len(result.splitlines())
    if args.write:
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    print(f"PASS: {rows} original Pursuit command/damage rows; temporary executables removed")


if __name__ == "__main__":
    main()
