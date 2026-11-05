"""Reproduce original non-link trainer/wild directors and slide callbacks.

The C service harness records director commands and supplies asynchronous
controller completion; it does not emulate the ball/text implementations.
Their real owners are exercised separately through Game and shared-host tests.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest
from reproduce_party_summary_original import function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/double_opening"
GROUPS = {
    "director": ("src/battle_main.c", [
        "BattleIntroPrepareBackgroundSlide",
        "BattleIntroDrawTrainersOrMonsSprites", "BattleIntroDrawPartySummaryScreens",
        "BattleIntroPrintTrainerWantsToBattle", "BattleIntroPrintWildMonAttacked", "BattleIntroPrintOpponentSendsOut",
        "BattleIntroOpponentSendsOutMonAnimation", "BattleIntroRecordMonsToDex",
        "BattleIntroPrintPlayerSendsOut", "BattleIntroPlayerSendsOutMonAnimation"]),
    "slide": ("src/battle_gfx_sfx_util.c", ["SpriteCB_TrainerSlideIn"]),
    "controller": ("src/battle_controller_player.c", ["CompleteOnBattlerSpriteCallbackDummy"]),
    "wild_sprite": ("src/battle_main.c", ["SpriteCB_EnemyMon", "SpriteCB_MoveWildMonToRight", "SpriteCB_WildMonShowHealthbox"]),
    "wild_controller": ("src/battle_controller_opponent.c", ["TryShinyAnimAfterMonAnim"]),
    "wild_load": ("src/battle_controller_opponent.c", ["OpponentHandleLoadMonSprite"]),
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
        groups = {}
        for group, (path, names) in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / f"{group}.inc").write_text("\n\n".join(bodies.values()) + "\n")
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
    outputs = {}
    with tempfile.TemporaryDirectory(prefix="firered-opening-original-") as directory:
        for name, flags in [("expected.txt", []), ("single.txt", ["-DSINGLE_TRAINER=1"]),
                            ("wild.txt", ["-DWILD_SINGLE=0"]), ("safari.txt", ["-DWILD_SINGLE=128"]),
                            ("legendary.txt", ["-DWILD_SINGLE=270336"]), ("roamer.txt", ["-DWILD_SINGLE=1024"]),
                            ("ghost_concealed.txt", ["-DWILD_SINGLE=32768"])]:
            binary = Path(directory) / "opening"
            subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                            "-Wno-unused-variable", "-Wno-sign-compare", *flags,
                            str(FIXTURE / "runner.c"), "-o", str(binary)], check=True)
            outputs[name] = subprocess.check_output([str(binary)])
        binary = Path(directory) / "wild_sprite"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                        str(FIXTURE / "wild_sprite.c"), "-o", str(binary)], check=True)
        outputs["wild_sprite.txt"] = subprocess.check_output([str(binary)])
    if args.write:
        for name, output in outputs.items():
            (FIXTURE / name).write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        for name, output in outputs.items():
            assert output == (FIXTURE / name).read_bytes(), name
    print(f"PASS: {sum(len(output.splitlines()) for output in outputs.values())} original trainer/wild director/slide observations; temporary executables removed")

if __name__ == "__main__":
    main()
