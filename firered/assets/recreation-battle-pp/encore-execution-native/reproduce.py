#!/usr/bin/env python3
"""Compile preserved original C and compare its output with frozen observations.

Only the new --output directory is written. No upstream checkout, ROM, save,
network access, Rust binary, or Cargo invocation is needed.
"""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess


HERE = Path(__file__).resolve().parent


def sha256(raw):
    return hashlib.sha256(raw).hexdigest()


def verify_fixture():
    manifest = {}
    for line in (HERE / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split("  ", 1)
        relative = Path(name)
        if relative.is_absolute() or ".." in relative.parts or name in manifest:
            raise ValueError("invalid fixture manifest entry: " + name)
        path = HERE / relative
        if path.is_symlink() or sha256(path.read_bytes()) != expected:
            raise ValueError("preserved fixture hash mismatch: " + name)
        manifest[name] = expected
    actual = {
        path.relative_to(HERE).as_posix()
        for path in HERE.rglob("*")
        if path.is_file() and path.name != "SHA256SUMS"
    }
    if actual != set(manifest):
        raise ValueError("fixture files differ from SHA256SUMS")

    provenance = json.loads((HERE / "provenance.json").read_text())
    oracle = (HERE / "oracle.c").read_bytes()
    if sha256(oracle) != provenance["oracle_sha256"]:
        raise ValueError("oracle does not match its original extraction receipt")
    for function in provenance["functions"]:
        body = (HERE / "source" / (function["symbol"] + ".c")).read_bytes()
        if sha256(body) != function["sha256"]:
            raise ValueError("original function body changed: " + function["symbol"])
        present = body in oracle
        if present != function["compiled_in_oracle"]:
            raise ValueError("compiled scope differs: " + function["symbol"])
    disable = (HERE / "source" / "DisableStruct.h").read_bytes()
    if sha256(disable[:-1]) != provenance["struct_disable_source_sha256"]:
        raise ValueError("original DisableStruct changed")
    scripts = (HERE / "source" / "battle_scripts_1.s").read_bytes()
    if sha256(scripts) != provenance["source_sha256"]["data/battle_scripts_1.s"]:
        raise ValueError("original battle scripts changed")
    expected = (HERE / "trace.jsonl").read_bytes()
    if sha256(expected) != provenance["trace_sha256"]:
        raise ValueError("frozen original-C observations changed")
    rows = [json.loads(line) for line in expected.decode().splitlines()]
    if len(rows) != provenance["cases"] or len({row["case"] for row in rows}) != len(rows):
        raise ValueError("original-C case inventory differs")
    return provenance, expected


def reproduce(output):
    provenance, expected = verify_fixture()
    output = output.resolve()
    if output == HERE or HERE in output.parents:
        raise ValueError("output must be outside the preserved fixture directory")
    # Require a fresh directory so a second run cannot replace its own evidence.
    output.mkdir(parents=True, exist_ok=False)
    binary = output / "encore-original-c"
    compiler = ["cc", "-std=c11", "-O2", "-Wall", "-Wextra", str(HERE / "oracle.c"), "-o", str(binary)]
    compiled = subprocess.run(compiler, check=True, text=True, capture_output=True)
    (output / "compiler.log").write_text(compiled.stdout + compiled.stderr)
    actual = subprocess.run([str(binary)], check=True, capture_output=True).stdout
    (output / "trace.jsonl").write_bytes(actual)
    if actual != expected:
        raise ValueError("actual original-C output differs from frozen original-C observations")
    # The extra field checks are observations copied from this same original-C
    # trace, not independently restated game rules or a Rust-based oracle.
    checked = subprocess.run(
        ["python3", str(HERE / "check.py"), "--trace", str(output / "trace.jsonl")],
        check=True, text=True, capture_output=True,
    )
    (output / "check-result.json").write_text(checked.stdout)
    receipt = {
        "verified": True,
        "cases": provenance["cases"],
        "source_commit": provenance["source_commit"],
        "oracle_sha256": sha256((HERE / "oracle.c").read_bytes()),
        "trace_sha256": sha256(actual),
        "binary_sha256": sha256(binary.read_bytes()),
        "compiler": compiler,
        "scope": provenance["scope"],
    }
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="fresh directory outside this preserved fixture")
    reproduce(parser.parse_args().output)
