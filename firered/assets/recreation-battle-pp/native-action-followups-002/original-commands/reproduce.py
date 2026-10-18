#!/usr/bin/env python3
"""Compile the preserved original-C bodies and reproduce both frozen traces.

Requires only Python 3 and a GNU-compatible C compiler. Writes a fresh external
directory. Does not use an upstream checkout, ROM, save, Rust binary, or Cargo.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def verify_fixture():
    manifest = {}
    for line in (HERE / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split("  ", 1)
        relative = Path(name)
        if relative.is_absolute() or ".." in relative.parts or name in manifest:
            raise ValueError("invalid fixture manifest: " + name)
        path = HERE / relative
        if path.is_symlink() or digest(path.read_bytes()) != expected:
            raise ValueError("fixture hash mismatch: " + name)
        manifest[name] = expected
    actual = {p.relative_to(HERE).as_posix() for p in HERE.rglob("*") if p.is_file() and p.name != "SHA256SUMS"}
    if actual != set(manifest):
        raise ValueError("fixture inventory differs from SHA256SUMS")

    provenance = json.loads((HERE / "provenance.json").read_text())
    units = {m["source"]: (HERE / m["source"]).read_bytes() for m in provenance["modules"]}
    for module in provenance["modules"]:
        if digest(units[module["source"]]) != module["source_sha256"]:
            raise ValueError("translation unit differs: " + module["source"])
    for record in provenance["functions"]:
        body = (HERE / record["file"]).read_bytes()
        if digest(body) != record["sha256"]:
            raise ValueError("original complete function differs: " + record["symbol"])
        present = [name for name, source in units.items() if body in source]
        if present != record["complete_body_in_translation_units"]:
            raise ValueError("compiled/source-only boundary differs: " + record["symbol"])
    for record in provenance["ability_fragments"]:
        fragment = (HERE / record["file"]).read_bytes()
        if digest(fragment) != record["sha256"]:
            raise ValueError("original ability fragment differs: " + record["name"])
        present = [name for name, source in units.items() if fragment in source]
        if present != record["complete_fragment_in_translation_units"]:
            raise ValueError("ability fragment scope differs: " + record["name"])
    if digest((HERE / "source/battle_scripts_1.s").read_bytes()) != provenance["full_battle_script_sha256"]:
        raise ValueError("original complete battle scripts differ")
    return provenance


def reproduce(output):
    provenance = verify_fixture()
    output = output.resolve()
    if output == HERE or HERE in output.parents:
        raise ValueError("output must be outside the preserved fixture")
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for module in provenance["modules"]:
        binary = output / Path(module["source"]).stem
        command = module["compiler"] + [str(HERE / module["source"]), "-o", str(binary)]
        compiled = subprocess.run(command, check=True, text=True, capture_output=True)
        (output / (binary.name + ".compiler.log")).write_text(compiled.stdout + compiled.stderr)
        actual = subprocess.run([str(binary)], check=True, capture_output=True).stdout
        (output / module["trace"]).write_bytes(actual)
        if actual != (HERE / module["trace"]).read_bytes():
            raise ValueError("original-C trace differs: " + module["trace"])
        results.append({"trace": module["trace"], "rows": module["rows"], "sha256": digest(actual),
                        "binary_sha256": digest(binary.read_bytes()), "compiler": command})
    checked = subprocess.run([sys.executable, str(HERE / "check.py"), "--directory", str(output)],
                             check=True, text=True, capture_output=True)
    (output / "check-result.json").write_text(checked.stdout)
    receipt = {"verified": True, "source_commit": provenance["source_commit"], "modules": results,
               "scope": provenance["scope"]}
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="fresh directory outside this fixture")
    reproduce(parser.parse_args().output)
