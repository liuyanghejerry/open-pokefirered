#!/usr/bin/env python3
"""Replay observed double-battle controller inputs through the original C core.

Rust tests emit observations only when FIRERED_DOUBLE_REPLACEMENT_TRACE_DIR is
set. This verifier never writes game state, expected choices or source fixtures.
"""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trace-dir", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    fixture = root / "assets/opponent_switch_native"
    subprocess.run(["python3", str(fixture / "verify.py")], check=True)
    spec = importlib.util.spec_from_file_location("opponent_c_cases", fixture / "cases.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    observed = []
    inputs = []
    expected = []
    hashes = {}
    fields = ["damage", "move_power", "dynamic_power", "dynamic_type",
              "damage_multiplier", "critical_multiplier", "result_flags",
              "last_ability", "pending", "ai_choice"]
    for path in sorted(args.trace_dir.glob("*.json")):
        hashes[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
        for index, row in enumerate(json.loads(path.read_text())):
            state = row["input"]
            state["current_move"] = state["current_move"]["id"]
            for mon in state["party"]:
                mon["moves"] = [move["id"] for move in mon["moves"]]
            mode = row["mode"]
            assert mode in (0, 1)
            inputs.append(module.encode(state, mode, row["random"] or 0, 0, 0))
            want = {key: row["output"][key] for key in fields}
            want.update(chosen=row["chosen"], completed=int(mode == 0),
                        draws=int(row["random"] is not None))
            if row["random"] is None:
                assert row["before_rng"] == row["after_rng"]
            else:
                assert row["random"] == row["after_rng"] >> 16
            expected.append(want)
            observed.append(dict(file=path.name, index=index, mode=mode,
                                 active=state["active"], chosen=row["chosen"]))
    assert inputs, "no observed controller inputs"
    with tempfile.TemporaryDirectory(prefix="firered-double-choice-") as directory:
        exe = Path(directory) / "oracle"
        subprocess.run(["cc", "-std=c11", "-O2", "-fwrapv", str(fixture / "oracle.c"), "-o", str(exe)], check=True)
        raw = subprocess.check_output([str(exe)], input=("\n".join(inputs) + "\n").encode())
    actual = [json.loads(line) for line in raw.splitlines()]
    assert len(actual) == len(expected)
    for i, (got, want) in enumerate(zip(actual, expected)):
        assert got == want, (observed[i], got, want)
    report = dict(passed=True, rows=len(actual), trace_hashes=hashes,
                  original_fixture="firered/assets/opponent_switch_native",
                  original_trace_sha256=hashlib.sha256(raw).hexdigest(),
                  observations=observed,
                  scope="Observed runtime-adapter inputs replayed through nine original C functions; selection, pending/cache changes, damage/type side effects and random draw counts compared. Not a full ROM execution.")
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(dict(passed=True, rows=len(actual), report=str(args.output))))


if __name__ == "__main__":
    main()
