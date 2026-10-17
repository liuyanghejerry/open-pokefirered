#!/usr/bin/env python3
"""Original ROM shadow allocation, ground tracking, black mask and destruction.

Controlled RAM requests a native held jump. No original ROM/save is modified.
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
    parser.add_argument("--record-fixture", action="store_true")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"
    output = args.output.resolve(); output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="shadow-rom-", dir=output) as tmp:
        isolated = Path(tmp) / "rom.gba"; shutil.copyfile(args.rom, isolated)
        with (output / "probe.log").open("w") as log:
            result = subprocess.run([str(args.mgba), str(isolated), str(repo / "tools/mgba/field_shadow_probe.lua")],
                env=dict(os.environ, SHADOW_OUT=str(output), SHADOW_STATE=str(args.state.resolve())),
                stdout=log, stderr=subprocess.STDOUT, timeout=30)
        assert result.returncode == 0
    data = (output / "timeline.csv").read_bytes()
    rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(data.decode().splitlines())]
    assert len(rows) == 21 and [r["frame"] for r in rows] == list(range(21))
    assert "SHADOW player=0 shadow=60 controlled_action=52" in (output / "probe.log").read_text()
    assert "SHADOW baseline_tail_free=60" in (output / "probe.log").read_text()
    for r in rows[1:16]:
        assert r["has_shadow"] == r["alive"] == 1
        assert r["shadow_id"] == 60 and r["subpriority"] == 148
        assert r["shadow_x"] == r["player_x"] and r["shadow_y"] == r["player_y"] + 12
        assert r["offset_y"] == 12 and r["palette_num"] == r["palette_15"] == 0
    assert any(r["player_y2"] < 0 for r in rows[1:16])
    assert all((r["has_shadow"], r["alive"], r["player_y2"]) == (0, 0, 0) for r in rows[16:])
    # Independently convert native two-tile VRAM order to the port's linear
    # high-nibble-first mask, then compare all pixels with extracted PNG art.
    raw = (output / "medium-vram.bin").read_bytes(); assert len(raw) == 64
    pixels = []
    for y in range(8):
        for x in range(16):
            b = raw[(x // 8) * 32 + y * 4 + (x % 8) // 2]
            pixels.append((b >> (4 * (x % 2))) & 15)
    assert pixels.count(15) == 64 and set(pixels) == {0, 15}
    packed = bytes((pixels[i] << 4) | pixels[i + 1] for i in range(0, 128, 2))
    assert packed == (repo / "assets/field_effects/shadow_medium.bin").read_bytes()
    fixture = repo / "docs/regression-field-shadow-rom/timeline.csv"
    if args.record_fixture:
        assert not fixture.exists(), "refuse to overwrite existing oracle"
        fixture.parent.mkdir(parents=True, exist_ok=True); fixture.write_bytes(data)
    else:
        assert fixture.read_bytes() == data
    print("verified native shadow: 20 frames, slot 60, ground offset +12, palette 0 black mask, frame-16 destruction")
    print("timeline sha256", hashlib.sha256(data).hexdigest())

if __name__ == "__main__":
    main()
