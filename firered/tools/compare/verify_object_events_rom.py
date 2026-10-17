#!/usr/bin/env python3
"""Extract read-only BPRE live/saved ObjectEvents and compare native fixtures.

--save executes the native menu save; --continue also reboots and enters the
field from Flash. These are native oracles, not proof that port integration
is complete.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import struct
import tempfile

ROM_SHA1 = "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
STATE_SHA256 = {
    "pallet": "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b",
    "route1": "5b1761c97749045dc7a70aa66beb47314d5f0c129f4060d9b33c10433d18c7d1",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, required=True)
    parser.add_argument("--state", type=Path, required=True)
    parser.add_argument("--fixture", choices=["pallet", "route1"], required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    parser.add_argument("--save", action="store_true", help="execute native save on Pallet fixture")
    parser.add_argument("--continue", dest="continue_game", action="store_true",
                        help="save, reboot and Continue, then skip Quest Log with B")
    args = parser.parse_args()
    if args.continue_game:
        args.save = True
    assert not args.save or args.fixture == "pallet", "native menu save is fixture-specific"
    repo = Path(__file__).resolve().parents[2]
    rom = args.rom.resolve()
    state = args.state.resolve()
    assert hashlib.sha1(rom.read_bytes()).hexdigest() == ROM_SHA1, "BPRE rev0 required"
    assert hashlib.sha256(state.read_bytes()).hexdigest() == STATE_SHA256[args.fixture], "fixture state differs"
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    # A fresh directory prevents prior oracle flash contents affecting the menu.
    # Never open the supplied ROM's save path or write back its emulator state.
    with tempfile.TemporaryDirectory(prefix="oe-rom-", dir=output) as isolated_dir:
        isolated = Path(isolated_dir) / "rom.gba"
        shutil.copyfile(rom, isolated)
        with (output / "probe.log").open("w") as log:
            result = subprocess.run(
                [str(args.mgba), str(isolated), str(repo / "tools/mgba/object_events_probe.lua")],
                env=dict(os.environ, OE_STATE=str(state), OE_OUT=str(output), OE_SAVE=str(int(args.save))),
                stdout=log, stderr=subprocess.STDOUT, timeout=30,
            )
        assert result.returncode == 0, "ObjectEvents extraction failed; see probe.log"
        if args.save:
            shutil.copyfile(isolated.with_suffix(".sav"), output / "native-save.sav")
        if args.continue_game:
            with (output / "continue-probe.log").open("w") as log:
                result = subprocess.run(
                    [str(args.mgba), str(isolated), str(repo / "tools/mgba/object_events_continue_probe.lua")],
                    env=dict(os.environ, OE_OUT=str(output)), stdout=log,
                    stderr=subprocess.STDOUT, timeout=30,
                )
            assert result.returncode == 0, "native Continue failed; see continue-probe.log"
            assert isolated.with_suffix(".sav").read_bytes() == (output / "native-save.sav").read_bytes(), "Continue altered Flash"
    assert result.returncode == 0, "ObjectEvents extraction failed; see probe.log"
    fixtures = repo / "docs/regression-object-events-rom"
    report = {"rom_sha1": ROM_SHA1, "state_sha256": hashlib.sha256(state.read_bytes()).hexdigest(),
              "fixture": args.fixture, "blocks": {}}
    for kind in ["live", "saved"]:
        raw = (output / f"{kind}.bin").read_bytes()
        assert len(raw) == 16 * 36, "native ObjectEvents size"
        fixture = fixtures / (f"{args.fixture}-live.bin" if kind == "live" else "pallet-saved.bin")
        assert raw == fixture.read_bytes(), f"{kind} differs from committed native fixture"
        active = [i for i in range(16) if raw[i * 36] & 1]
        report["blocks"][kind] = {"sha256": hashlib.sha256(raw).hexdigest(), "active_slots": active}
    assert report["blocks"]["live"]["active_slots"] == ([0, 1, 2] if args.fixture == "pallet" else [0, 1])
    assert report["blocks"]["saved"]["active_slots"] == [], "states precede first serialized save"
    if args.save:
        live = (output / "after-save-live.bin").read_bytes()
        saved = (output / "after-save-saved.bin").read_bytes()
        assert len(saved) == 576 and saved == live, "native save copies all 16 slots"
        assert saved == (fixtures / "pallet-after-save.bin").read_bytes(), "native save fixture changed"
        flash = (output / "native-save.sav").read_bytes()
        assert len(flash) == 32 * 4096, "native Flash save size"
        sectors = []
        for i in range(28):
            sector = flash[i * 4096:(i + 1) * 4096]
            section, checksum, signature, counter = struct.unpack_from("<HHII", sector, 0xFF4)
            if section == 1 and signature == 0x08012025:
                total = sum(struct.unpack("<992I", sector[:3968])) & 0xFFFFFFFF
                assert ((total >> 16) + (total & 65535)) & 65535 == checksum, "Flash sector checksum"
                sectors.append((counter, i, sector))
        assert len(sectors) == 1, "fresh oracle must contain exactly one SaveBlock1 first sector"
        counter, physical, sector = sectors[0]
        assert sector[0x6A0:0x8E0] == saved, "Flash ObjectEvents differs from saved RAM"
        report["native_menu_save"] = {"sha256": hashlib.sha256(saved).hexdigest(),
                                      "bytes_equal": len(saved), "flash_sector": physical,
                                      "flash_counter": counter, "flash_checksum_verified": True}
    if args.continue_game:
        saved = (fixtures / "pallet-after-save.bin").read_bytes()
        reloaded = (output / "reload-live.bin").read_bytes()
        assert reloaded == (fixtures / "pallet-reloaded.bin").read_bytes(), "native first reload frame differs"
        assert (output / "reload-saved.bin").read_bytes() == saved, "saved RAM did not reload from Flash"
        assert (output / "continue-saved.bin").read_bytes() == saved, "saved array changed after return to field"
        # Independent source-backed state transformation, allowing only the
        # observed sprite allocation IDs to come from the runtime snapshot.
        expected = bytearray(saved)
        for slot in range(16):
            start = slot * 36
            flags = int.from_bytes(saved[start:start + 4], "little")
            if flags & 1:
                mask = sum(1 << bit for bit in [1, 6, 7, 8, 17, 18, 19, 20, 21, 22])
                flags = (flags & ~mask) | 4
                expected[start:start + 4] = flags.to_bytes(4, "little")
                expected[start + 28] = 255
                expected[start + 4] = reloaded[start + 4]
                if flags & (1 << 16):
                    expected[start + 27] = reloaded[start + 27]
        assert bytes(expected) == reloaded, "Continue changed persistent object fields"
        report["native_continue"] = {"sha256": hashlib.sha256(reloaded).hexdigest(),
                                     "bytes_compared": len(reloaded), "saved_ram_matches_flash": True,
                                     "inactive_slots_preserved": 13}
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
