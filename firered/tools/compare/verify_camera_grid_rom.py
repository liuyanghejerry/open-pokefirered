#!/usr/bin/env python3
"""Original CameraUpdate CPU timeline with a controlled sprite pixel stream.

This is not a gameplay input replay. RAM setup moves sprite pixels and requests
native helper initialization; the ROM, checkpoint and original save are read-only.
"""
import argparse
import csv
import hashlib
import json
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
    parser.add_argument("--record-fixture", action="store_true")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    state_hash = hashlib.sha256(args.state.read_bytes()).hexdigest()
    assert state_hash == "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="camera-grid-rom-", dir=output) as tmp:
        isolated = Path(tmp) / "rom.gba"
        shutil.copyfile(args.rom, isolated)
        with (output / "probe.log").open("w") as log:
            result = subprocess.run(
                [str(args.mgba), str(isolated), str(repo / "tools/mgba/camera_grid_probe.lua")],
                env=dict(os.environ, CAMERA_OUT=str(output), CAMERA_STATE=str(args.state.resolve())),
                stdout=log, stderr=subprocess.STDOUT, timeout=30,
            )
        assert result.returncode == 0
    data = (output / "timeline.csv").read_bytes()
    rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(data.decode().splitlines())]
    assert len(rows) == 53 and [r["frame"] for r in rows] == list(range(53))
    assert "CAMERA gFieldCamera=03005050 callback=0805AB31" in (output / "probe.log").read_text()
    # Independent boundary expectations; do not derive these from a copy of
    # the CameraUpdate implementation or from the fixture comparison itself.
    def state(frame):
        r = rows[frame]
        return tuple(r[k] for k in ["grid_x", "grid_y", "remainder_x", "remainder_y"])
    assert state(0) == (6, 8, 0, 0)
    assert state(1) == (7, 8, 1, 0)
    assert state(8) == (7, 8, 8, 0)
    assert state(16) == (6, 8, 0, 0)
    assert state(24) == (6, 9, 0, 8)
    assert state(32) == (5, 9, 0, 0), "native vertical return changes X"
    assert state(33) == state(32), "retarget must not jump grid"
    assert state(41) == (6, 8, 8, -8)
    assert state(42) == state(41), "retarget must preserve nonzero signed remainder"
    assert state(46) == (5, 8, 0, -8)
    assert state(50) == (6, 8, 0, 0), "second vertical return also changes X"
    assert state(51) == state(52) == state(50)
    for row in rows:
        assert (row["speed_x"], row["speed_y"]) == (row["request_dx"], row["request_dy"]), "sprite stream was overwritten"
    for frame in [33, 42]:
        assert rows[frame]["speed_x"] == rows[frame]["speed_y"] == 0
    fixture = repo / "docs/regression-camera-grid-rom/timeline.csv"
    if args.record_fixture:
        assert not fixture.exists(), "refuse to overwrite existing oracle"
        fixture.parent.mkdir(parents=True, exist_ok=True)
        fixture.write_bytes(data)
    else:
        assert fixture.read_bytes() == data, "native timeline changed"
    report = {"controlled_sprite_stream": True, "frames": 52, "samples": 53,
              "gFieldCamera": "0x03005050", "callback": "0x0805AB31",
              "state_sha256": state_hash, "timeline_sha256": hashlib.sha256(data).hexdigest(),
              "vertical_reverse_x_quirk": True, "retarget_preserves_grid_and_remainder": True}
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
