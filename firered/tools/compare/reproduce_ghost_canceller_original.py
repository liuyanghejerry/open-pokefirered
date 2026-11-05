"""Replay the original AtkCanceller prefix in concealed-ghost encounters.

The full C function and constants are copied unchanged from the pinned source.
Script-return services resume wake/thaw/confusion notices; damage, animation,
controller timing and MoveEnd are outside this prefix oracle.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_forced_switch_original import PIN, digest
from reproduce_party_summary_original import function

FIXTURE = Path(__file__).resolve().parents[2] / "crates/firered-app/tests/fixtures/ghost_canceller"
HEADERS = ["battle.h", "battle_script_commands.h", "battle_string_ids.h", "moves.h", "abilities.h", "battle_move_effects.h"]


def original_function(source, name):
    if name == "Random":
        return re.search(r"u16 Random\(void\)\n\{[^}]+\}", source)[0]
    return function(source, name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / "provenance.json"
    if args.write:
        assert args.reference
        assert subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip() == PIN
        source = (args.reference / "src/battle_util.c").read_text()
        body = function(source, "AtkCanceller_UnableToUseMove")
        enum = source[source.index("enum\n{\n    CANCELLER_FLAGS"):source.index("u8 AtkCanceller_UnableToUseMove(void)\n{")].strip()
        (FIXTURE / "canceller.inc").write_text(enum + "\n\n" + body + "\n")
        random = original_function((args.reference / "src/random.c").read_text(), "Random")
        (FIXTURE / "random.inc").write_text(random + "\n")
        macros = {}
        for header in [f"include/constants/{h}" for h in HEADERS] + ["include/random.h", "include/battle.h"]:
            text = (args.reference / header).read_text()
            for match in re.finditer(r"^#define\s+(\w+)(?:[^\n\\]|\\\n)*", text, re.M):
                macros[match[1]] = match[0]
        needed = set(re.findall(r"\b[A-Z][A-Z0-9_]+\b", body + random + (FIXTURE / "host.c").read_text()))
        selected = {}
        while needed:
            name = needed.pop()
            if name in macros and name not in selected:
                selected[name] = macros[name]
                needed.update(re.findall(r"\b[A-Z][A-Z0-9_]+\b", macros[name]))
        (FIXTURE / "constants.inc").write_text("\n".join(selected[k] for k in sorted(selected)) + "\n")
        data = {"reference": PIN, "scope": __doc__, "functions": {"AtkCanceller_UnableToUseMove": digest(body.encode()), "Random": digest(random.encode())}}
    else:
        data = json.loads(manifest.read_text())
        for name, sha in data["files"].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for name, path in [("AtkCanceller_UnableToUseMove", "canceller.inc"), ("Random", "random.inc")]:
        assert digest(original_function((FIXTURE / path).read_text(), name).encode()) == data["functions"][name]
    with tempfile.TemporaryDirectory(prefix="firered-ghost-canceller-") as directory:
        binary = Path(directory) / "prefix"
        subprocess.run(["cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-Wno-unused-parameter", str(FIXTURE / "host.c"), "-o", str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / "expected.txt").write_bytes(output)
        data["files"] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + "\n")
    else:
        assert output == (FIXTURE / "expected.txt").read_bytes()
    print(f"PASS: {len(output.splitlines())} original ghost cancellation prefixes; temporary executable removed")


if __name__ == "__main__":
    main()
