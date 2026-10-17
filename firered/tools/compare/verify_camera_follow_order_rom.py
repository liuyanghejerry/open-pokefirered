#!/usr/bin/env python3
"""Camera helper sampling order during the real native Oak held script.

Late case requests helper following. Early case additionally relocates the
same existing native sprite into slot1, deactivating its previous occupant.
These are controlled RAM setups, not normal gameplay or a special-call replay.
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


def rows(path):
    with path.open() as f:
        return [{k: int(v) for k, v in row.items()} for row in csv.DictReader(f)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    parser.add_argument("--record-fixtures", action="store_true")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"
    original = rows(repo / "docs/regression-driver-timeline-rom/oak-timeline.csv")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    samples, hashes = {}, {}
    for case in ["late", "early"]:
        out = output / case
        out.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="camera-order-rom-", dir=out) as tmp:
            rom = Path(tmp) / "rom.gba"
            shutil.copyfile(args.rom, rom)
            with (out / "probe.log").open("w") as log:
                result = subprocess.run(
                    [str(args.mgba), str(rom), str(repo / "tools/mgba/camera_follow_order_probe.lua")],
                    env=dict(os.environ, CAMERA_OUT=str(out), CAMERA_STATE=str(args.state.resolve()),
                             CAMERA_EARLY="1" if case == "early" else "0"),
                    stdout=log, stderr=subprocess.STDOUT, timeout=30,
                )
            assert result.returncode == 0
        target = 1 if case == "early" else 4
        assert f"CAMERA_ORDER helper=2 target={target} real_oak_script frames=250" in (out / "probe.log").read_text()
        timeline = rows(out / "timeline.csv")
        assert len(timeline) == 248 and [r["frame"] for r in timeline] == list(range(3, 251))
        previous = (248, 224)
        for r, oak in zip(timeline, original, strict=True):
            assert r["object_slot"] == 3
            assert r["sprite_id"] == (4 if r["frame"] == 3 else target)
            for key in ["frame", "sprite_x", "sprite_y", "current_x", "current_y"]:
                assert r[key] == oak[key], f"native movement changed: {case}/{r['frame']}/{key}"
            assert r["held_finished"] == (oak["flags"] >> 7) & 1
            assert (r["map_group"], r["map_num"]) == (3, 0)
            sampled = previous if case == "late" or r["frame"] == 3 else (r["sprite_x"], r["sprite_y"])
            assert (r["helper_x"], r["helper_y"]) == sampled, f"wrong helper phase: {case}/{r['frame']}"
            previous = (r["sprite_x"], r["sprite_y"])
        samples[case] = {r["frame"]: r for r in timeline}
        data = (out / "timeline.csv").read_bytes()
        fixture = repo / f"docs/regression-camera-grid-rom/{case}-sprite.csv"
        if args.record_fixtures:
            assert not fixture.exists(), "refuse to overwrite existing oracle"
            fixture.write_bytes(data)
        else:
            assert fixture.read_bytes() == data, f"native fixture mismatch: {case}"
        hashes[case] = hashlib.sha256(data).hexdigest()
    late, early = samples["late"], samples["early"]
    def pair(r, prefix): return r[f"{prefix}_x"], r[f"{prefix}_y"]
    assert pair(late[3], "speed") == (0, 0)
    assert pair(late[4], "speed") == (-1, 0)
    assert pair(early[4], "speed") == (-2, 0), "relocation catches up the unsampled first pixel"
    assert pair(late[51], "speed") == (-1, 0)
    assert pair(early[51], "speed") == (0, -1)
    assert pair(late[51], "grid") == (3, 8)
    assert pair(early[51], "grid") == (3, 7)
    assert pair(late[210], "remainder") == (-15, 0)
    assert pair(early[210], "remainder") == (0, 0)
    assert pair(late[211], "speed") == (-1, 0)
    assert pair(early[211], "speed") == (0, 0)
    assert pair(late[250], "grid") == pair(early[250], "grid") == (-2, 3)
    report = {"controlled_helper_following": True, "early_case_relocates_existing_sprite": True,
              "real_oak_script_movement_unchanged": True, "helper_sprite": 2,
              "late_target_sprite": 4, "early_target_sprite": 1, "samples_per_case": 248,
              "late_reads_previous_frame": True, "early_reads_current_frame": True,
              "fixture_sha256": hashes}
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
