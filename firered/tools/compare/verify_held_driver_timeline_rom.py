#!/usr/bin/env python3
"""Verify native held-action timing using a controlled Pallet OnFrame scene.

Only its map variable is set. The original script interpreter, priority-50
movement task and sprite callbacks execute the original Oak movement script.
"""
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
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="driver-rom-", dir=output) as isolated_dir:
        isolated = Path(isolated_dir) / "rom.gba"
        shutil.copyfile(args.rom, isolated)
        with (output / "probe.log").open("w") as log:
            result = subprocess.run(
                [str(args.mgba), str(isolated), str(repo / "tools/mgba/held_driver_timeline_probe.lua")],
                env=dict(os.environ, MOVE_STATE=str(args.state.resolve()), MOVE_OUT=str(output)),
                stdout=log, stderr=subprocess.STDOUT, timeout=30,
            )
        assert result.returncode == 0, "native timeline failed; see probe.log"
    raw = (output / "timeline.csv").read_bytes()
    assert raw == (repo / "docs/regression-driver-timeline-rom/oak-timeline.csv").read_bytes(), "native timeline changed"
    rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(raw.decode().splitlines())]
    assert [row["frame"] for row in rows] == list(range(3, 251))
    assert all(row["object_slot"] == 3 for row in rows)
    for row in rows:
        f = row["frame"]
        if f <= 210:
            action_index, elapsed = divmod(f - 3, 16)
            assert row["action"] == (17 if 3 <= action_index < 8 else 18)
            assert bool(row["flags"] & 128) == (elapsed == 15)
            assert row["finished"] == 0
        elif f <= 214:
            assert row["action"] == 46 and row["finished"] == 0
            assert bool(row["flags"] & 128) == (f == 214)
        else:
            assert row["action"] == 255 and row["finished"] == 1
            assert row["flags"] & 256 and not row["flags"] & 192
    digest = hashlib.sha256(raw).hexdigest()
    (output / "report.txt").write_text(
        f"sha256={digest}\nframes=248\nfirst_action=3\nlast_action_finished=214\nstep_end_finished=215\n")
    print(f"native held timeline verified: 248 frames, sha256={digest}")


if __name__ == "__main__":
    main()
