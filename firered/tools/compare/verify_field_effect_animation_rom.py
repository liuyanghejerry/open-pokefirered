#!/usr/bin/env python3
"""Check native effect animation boundaries; ROM and save remain read-only."""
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
    for mode, end, stop, duration, count in (("grass", 51, 52, 10, 5), ("grass_seek", 11, 12, 10, 1), ("dust", 25, 26, 8, 3)):
        with tempfile.TemporaryDirectory(prefix="effect-animation-", dir=out) as temp:
            rom = Path(temp) / "rom.gba"
            shutil.copyfile(args.rom, rom)
            with (out / (mode + ".log")).open("w") as log:
                result = subprocess.run([str(args.mgba), str(rom), str(repo / "tools/mgba/field_effect_animation_probe.lua")],
                    env=dict(os.environ, EFFECT_MODE=mode, EFFECT_STATE=str(args.state.resolve()), EFFECT_OUT=str(out)),
                    stdout=log, stderr=subprocess.STDOUT, timeout=30)
            assert result.returncode == 0, mode
        raw = (out / (mode + ".csv")).read_bytes()
        rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(raw.decode().splitlines())]
        assert len(rows) == 56 and [r["frame"] for r in rows] == list(range(56))
        for frame, row in enumerate(rows):
            assert row["alive"] == int(frame < stop), (mode, row)
            assert row["ended"] == int(end <= frame < stop), (mode, row)
            if 1 <= frame < end:
                expected = 4 if mode == "grass_seek" else min((frame - 1) // duration, count - 1)
                assert row["command"] == expected, (mode, row)
                delay = duration - frame if mode == "grass_seek" else duration - 1 - ((frame - 1) % duration)
                assert row["delay"] == delay, (mode, row)
        fixture = repo / "docs/regression-field-effect-animation-rom" / (mode + ".csv")
        if args.record_fixtures and not fixture.exists():
            fixture.parent.mkdir(parents=True, exist_ok=True)
            fixture.write_bytes(raw)
        else:
            assert fixture.read_bytes() == raw, "existing oracle differs"
        print(mode, "ended", end, "destroyed", stop, hashlib.sha256(raw).hexdigest())


if __name__ == "__main__":
    main()
