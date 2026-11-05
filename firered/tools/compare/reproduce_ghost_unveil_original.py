"""Original Silph Scope script/controller gates and TransformMon callback.

The C bodies are unchanged. Text/animation/graphics services record requests;
their real owners are checked by Game tests, not emulated by this harness.
"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_forced_switch_original import PIN, digest
from reproduce_party_summary_original import function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/ghost_unveil"
GROUPS = {
    "commands": ("src/battle_script_commands.c", ["Cmd_pause", "Cmd_printstring", "Cmd_waitstate", "Cmd_playanimation", "Cmd_waitmessage", "Cmd_end2"]),
    "callback": ("src/battle_main.c", ["RunBattleScriptCommands_PopCallbacksStack"]),
    "transform": ("src/battle_anim_effects_3.c", ["AnimTask_TransformMon"]),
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
        script_source = (args.reference / "data/battle_scripts_1.s").read_text()
        script = script_source.split("BattleScript_SilphScopeUnveiled::\n", 1)[1].split("\n\n", 1)[0]
        (FIXTURE / "script.s").write_text(script + "\n")
        assert [line.strip() for line in script.splitlines()] == [
            "pause B_WAIT_TIME_SHORT", "printstring STRINGID_SILPHSCOPEUNVEILED", "waitstate",
            "playanimation BS_OPPONENT1, B_ANIM_SILPH_SCOPED", "pause B_WAIT_TIME_SHORT",
            "printstring STRINGID_GHOSTWASMAROWAK", "waitmessage B_WAIT_TIME_LONG", "end2"]
        data = {"reference": PIN, "functions": groups, "scope": __doc__}
    else:
        data = json.loads(manifest.read_text())
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data["functions"].items():
        source = (FIXTURE / f"{group}.inc").read_text()
        for name, sha in hashes.items():
            assert digest(function(source, name).encode()) == sha
    outputs = {}
    with tempfile.TemporaryDirectory(prefix="firered-ghost-original-") as directory:
        for name in ["script", "transform"]:
            binary = Path(directory) / name
            subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
                            "-Wno-unused-variable", str(FIXTURE / f"{name}.c"), "-o", str(binary)], check=True)
            outputs[f"{name}.txt"] = subprocess.check_output([str(binary)])
    if args.write:
        for name, output in outputs.items():
            (FIXTURE / name).write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        for name, output in outputs.items():
            assert output == (FIXTURE / name).read_bytes(), name
    print(f"PASS: {sum(len(output.splitlines()) for output in outputs.values())} original Silph Scope script/mosaic observations; temporary executables removed")

if __name__ == "__main__":
    main()
