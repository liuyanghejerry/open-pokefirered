#!/usr/bin/env python3
"""Native grass departure flags before/after the owner sprite callback."""
import argparse
import csv
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("rom", "state", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    parser.add_argument("--record-fixtures", action="store_true")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == "c48c1bc8d55776c4d79281a762913c7160c36f1739be794287800e46485d82d1"
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    parser_cases = (("jump", 0x50, 16, 20), ("walk", 0x12, 16, 20),
                    ("slide", 0x3B, 2, 20), ("far", 0x16, 32, 36))
    for action, code, duration, frames in parser_cases:
        traces = {}
        departure = 16 if action == "far" else duration
        relocate = 1 if action == "slide" else 4
        for mode, stop in (("late", departure + 1), ("early", departure + 2)):
            with tempfile.TemporaryDirectory(prefix="grass-order-", dir=out) as temp:
                rom = Path(temp) / "rom.gba"
                shutil.copyfile(args.rom, rom)
                with (out / (mode + ".log")).open("w") as log:
                    result = subprocess.run([str(args.mgba), str(rom), str(repo / "tools/mgba/field_grass_order_probe.lua")],
                        env=dict(os.environ, GRASS_ORDER=mode, GRASS_STATE=str(args.state.resolve()), GRASS_OUT=str(out), GRASS_ACTION=str(code), GRASS_FRAMES=str(frames), GRASS_RELOCATE=str(relocate)),
                        stdout=log, stderr=subprocess.STDOUT, timeout=30)
                assert result.returncode == 0
            assert "GRASS_ORDER mode=" + mode in (out / (mode + ".log")).read_text()
            raw = (out / (mode + ".csv")).read_bytes()
            rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(raw.decode().splitlines())]
            assert len(rows) == frames + 1 and [r["frame"] for r in rows] == list(range(frames + 1))
            for frame, row in enumerate(rows):
                assert row["alive"] == row["ended"] == int(frame < stop)
                assert row["left_flag"] == int(frame == stop - 1)
                assert row["current_x"] == 26 - int(frame > 0) - int(action == "far" and frame >= 16)
                assert row["previous_x"] == 26 - (int(frame >= 16) + int(frame >= 32) if action == "far" else int(frame >= duration))
                assert row["current_y"] == row["previous_y"] == 23
                assert row["owner_sprite"] == (61 if mode == "early" and frame >= relocate else 2)
            traces[mode] = rows
            fixture = repo / "docs/regression-field-effect-animation-rom" / (mode + ("" if action == "jump" else "-" + action) + "-grass-order.csv")
            if args.record_fixtures and not fixture.exists():
                fixture.write_bytes(raw)
            else:
                assert fixture.read_bytes() == raw, "refuse to overwrite native evidence"
            print(action, mode, hashlib.sha256(raw).hexdigest())
        for late, early in zip(traces["late"], traces["early"]):
            for key in ("current_x", "current_y", "previous_x", "previous_y"):
                assert late[key] == early[key], "relocation changed original movement"
    print("verified native flag/destruction one callback later when grass precedes owner")


if __name__ == "__main__":
    main()
