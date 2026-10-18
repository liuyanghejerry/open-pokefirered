#!/usr/bin/env python3
"""Run the complete original entry function under rev0 and rev0xA separately."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent


def sha(data):
    return hashlib.sha256(data).hexdigest()


def extract_entry(source):
    match = re.search(r"(?m)^bool8 EnterHallOfFame\(void\)\s*\n\{", source)
    assert match, "original complete entry function is required"
    start = source.index("{", match.start())
    depth = 0
    for token in re.finditer(r'/\*.*?\*/|//[^\n]*|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|[{}]', source[start:], re.S):
        if token.group() == "{":
            depth += 1
        elif token.group() == "}":
            depth -= 1
            if depth == 0:
                return source[match.start():start + token.end()]
    raise AssertionError("incomplete original entry function")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reference-file", type=Path,
                        help="optionally verify the upstream post_battle_event_funcs.c")
    args = parser.parse_args()
    receipt = json.loads((HERE / "source.json").read_text())
    original = (HERE / "EnterHallOfFame.c").read_bytes()
    assert sha(original) == receipt["file_sha256"]
    assert sha(extract_entry(original.decode()).encode()) == receipt["body_sha256"]
    if args.reference_file:
        reference = args.reference_file.read_bytes()
        assert sha(reference) == receipt["source_sha256"]
        assert sha(extract_entry(reference.decode()).encode()) == receipt["body_sha256"]
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    for name in ("host.c", "EnterHallOfFame.c"):
        (out / name).write_bytes((HERE / name).read_bytes())
    receipt["harness_sha256"] = sha((HERE / "host.c").read_bytes())
    receipt["builder_sha256"] = sha(Path(__file__).read_bytes())
    receipt["runs"] = []
    for revision in (0, 10):
        target = out / f"oracle-rev{revision}"
        command = ["cc", "-std=c11", "-O0", "-Wall", "-Wextra",
                   "-Werror=implicit-function-declaration", f"-DREVISION={revision}",
                   str(out / "host.c"), "-o", str(target)]
        compile_result = subprocess.run(command, capture_output=True)
        (out / f"compile-rev{revision}.log").write_bytes(compile_result.stdout + compile_result.stderr)
        assert compile_result.returncode == 0
        runs = []
        for suffix in ("", "-rerun"):
            result = subprocess.run([str(target)], capture_output=True)
            assert result.returncode == 0
            assert len(result.stdout.splitlines()) == 73
            (out / f"entry-rev{revision}{suffix}.csv").write_bytes(result.stdout)
            runs.append({"exit": result.returncode, "rows": 72, "sha256": sha(result.stdout)})
        assert runs[0] == runs[1], "the original entry oracle must be deterministic"
        receipt["runs"].append({"revision": revision, "compile_exit": compile_result.returncode,
                                "command": command, "run": runs[0], "rerun": runs[1]})
    (out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"out": str(out), "runs": receipt["runs"]}, indent=2))


if __name__ == "__main__":
    main()
