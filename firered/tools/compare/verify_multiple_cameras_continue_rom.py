#!/usr/bin/env python3
"""Controlled Flash oracle: native Continue restores two map-local cameras.

Only an isolated copy of a verified native menu save is modified. The ROM
cold-boots and loads it normally, without boot-time RAM/script injection.
This proves restoration, not that normal gameplay spawned the input objects.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--flash", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    parser.add_argument("--record-fixtures", action="store_true")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    fixtures = repo / "docs/regression-object-events-rom"
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    raw = bytearray(args.flash.read_bytes())
    assert len(raw) == 131072
    sections = []
    for i in range(28):
        sector = raw[i * 4096:(i + 1) * 4096]
        section, checksum, signature, _ = struct.unpack_from("<HHII", sector, 0xFF4)
        if section == 1 and signature == 0x08012025:
            total = sum(struct.unpack("<992I", sector[:3968])) & 0xFFFFFFFF
            assert ((total >> 16) + (total & 65535)) & 65535 == checksum
            sections.append(i)
    assert len(sections) == 1
    base = sections[0] * 4096
    assert raw[base + 0x6A0:base + 0x8E0] == (fixtures / "pallet-after-save.bin").read_bytes()
    graphics = json.loads((repo / "assets/object_graphics.json").read_text())
    assert graphics["OBJ_EVENT_GFX_YOUNGSTER"] == 18
    # Both camera IDs are 127. Distinct map identities are intentional; the
    # second does not belong to the current Pallet map (3.0).
    specs = [(3, 0, (19, 20), 3), (4, 19, (18, 20), 2)]
    for slot, map_num, coords, direction in specs:
        camera = bytearray(36)
        struct.pack_into("<I", camera, 0, 0x2001)  # active + invisible
        camera[4:12] = bytes([slot + 1, 18, 8, 0, 127, map_num, 3, 0x33])
        for offset in [12, 16, 20]:
            struct.pack_into("<hh", camera, offset, *coords)
        camera[24] = direction | (direction << 4)
        camera[28] = 255
        camera[32] = direction
        offset = base + 0x6A0 + slot * 36
        raw[offset:offset + 36] = camera
    total = sum(struct.unpack("<992I", raw[base:base + 3968])) & 0xFFFFFFFF
    checksum = ((total >> 16) + (total & 65535)) & 65535
    struct.pack_into("<H", raw, base + 0xFF6, checksum)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="multi-camera-rom-", dir=output) as isolated_dir:
        isolated = Path(isolated_dir) / "rom.gba"
        shutil.copyfile(args.rom, isolated)
        isolated.with_suffix(".sav").write_bytes(raw)
        with (output / "probe.log").open("w") as log:
            result = subprocess.run(
                [str(args.mgba), str(isolated), str(repo / "tools/mgba/object_events_continue_probe.lua")],
                env=dict(os.environ, OE_OUT=str(output)), stdout=log,
                stderr=subprocess.STDOUT, timeout=30,
            )
        assert result.returncode == 0, "native Continue failed; see probe.log"
        assert isolated.with_suffix(".sav").read_bytes() == raw, "Continue changed the copied Flash"
    saved = bytes(raw[base + 0x6A0:base + 0x8E0])
    assert (output / "reload-saved.bin").read_bytes() == saved
    assert (output / "continue-saved.bin").read_bytes() == saved
    live = (output / "reload-live.bin").read_bytes()
    for slot, map_num, coords, direction in specs:
        camera = live[slot * 36:(slot + 1) * 36]
        assert int.from_bytes(camera[:4], "little") & 0x2001 == 0x2001
        assert camera[5:11] == bytes([18, 8, 0, 127, map_num, 3])
        assert camera[11] == 0x33
        for offset in [12, 16, 20]:
            assert struct.unpack_from("<hh", camera, offset) == coords
        assert camera[24] == direction | (direction << 4)
        assert camera[28] == 255
        assert camera[32] == direction
    for name, data in [("multiple-cameras-controlled-input.bin", saved),
                       ("multiple-cameras-controlled-reloaded.bin", live)]:
        path = fixtures / name
        if args.record_fixtures:
            assert not path.exists(), "recording must not overwrite an existing oracle"
            path.write_bytes(data)
        else:
            assert data == path.read_bytes(), f"native oracle mismatch: {name}"
    report = {
        "controlled_flash": True, "checksum": checksum,
        "camera_slots": [3, 4], "camera_maps": ["3.0", "3.19"],
        "flash_unchanged_by_continue": True,
        "input_sha256": hashlib.sha256(saved).hexdigest(),
        "reload_sha256": hashlib.sha256(live).hexdigest(),
    }
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
