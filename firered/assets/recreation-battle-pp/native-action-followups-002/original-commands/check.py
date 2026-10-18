#!/usr/bin/env python3
"""Compare reproduced native C traces with frozen native C observations.

No Rust result, healing formula, target-selection algorithm, or hand-authored
semantic expectation is evaluated here. The expected bytes came from C.
"""
import argparse
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def check(directory):
    provenance = json.loads((HERE / "provenance.json").read_text())
    results = []
    for module in provenance["modules"]:
        actual = (directory / module["trace"]).read_bytes()
        frozen = (HERE / module["trace"]).read_bytes()
        if actual != frozen or digest(actual) != module["trace_sha256"]:
            raise ValueError("actual C output differs from frozen C observations: " + module["trace"])
        rows = [json.loads(line) for line in actual.decode().splitlines()]
        if len(rows) != module["rows"] or len({(r["case"], r["stage"]) for r in rows}) != len(rows):
            raise ValueError("native case/stage inventory differs: " + module["trace"])
        results.append({"trace": module["trace"], "rows": len(rows), "sha256": digest(actual)})
    return {"verified": True, "source_commit": provenance["source_commit"], "modules": results}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, default=HERE)
    print(json.dumps(check(parser.parse_args().directory), indent=2))
