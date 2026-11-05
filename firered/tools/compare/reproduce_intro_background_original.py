"""Run unchanged non-link intro tasks and ScanlineEffect VBlank against service stubs.

The harness supplies Task/GPU/VRAM storage and publishes DMA rows. It does not
reimplement the slide rules. Ten terrain profiles cover every task callback.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/intro_background"
GROUPS = {
    "slide": ("src/battle_intro.c", ["HandleIntroSlide", "BattleIntroSlideEnd", "BattleIntroSlide1", "BattleIntroSlide2", "BattleIntroSlide3"]),
    "scanline": ("src/scanline_effect.c", ["ScanlineEffect_InitHBlankDmaTransfer", "CopyValue16Bit"]),
}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        groups = {}
        for group, (path, names) in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / (group + ".inc")).write_text("\n\n".join(bodies.values()) + "\n")
            groups[group] = {name: digest(body.encode()) for name, body in bodies.items()}
        source = (args.reference / "src/trig.c").read_text()
        table = re.search(r"const s16 gSineDegreeTable\[\] =\n\{.*?\n\};", source, re.S)[0]
        # Preserve the actual degree table and Sin2/Cos2, including Q4.12.
        trig = table + "\n" + source[source.index("s16 Sin2("):]
        (FIXTURE / "trig.inc").write_text(trig)
        data = {"reference": PIN, "scope": __doc__, "functions": groups, "trig_sha256": digest(trig.encode())}
    else:
        data = json.loads(manifest.read_text())
        assert data["reference"] == PIN
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data["functions"].items():
        source = (FIXTURE / (group + ".inc")).read_text()
        for name, sha in hashes.items():
            assert digest(function(source, name).encode()) == sha
    assert digest((FIXTURE / "trig.inc").read_bytes()) == data["trig_sha256"]
    with tempfile.TemporaryDirectory(prefix="firered-intro-background-original-") as directory:
        binary = Path(directory) / "intro"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", str(FIXTURE / "runner.c"), "-o", str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "expected.csv").write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert output == (FIXTURE / "expected.csv").read_bytes()
    print(f"PASS: {len(output.splitlines())} original intro/scanline frames; temporary executable removed")

if __name__ == "__main__":
    main()
