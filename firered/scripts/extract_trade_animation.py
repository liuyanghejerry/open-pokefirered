#!/usr/bin/env python3
"""Extract the wireless NPC trade pictures and callback tables from FireRed USA BPRE v1.0."""
import argparse
import hashlib
import struct
from pathlib import Path

from extract_teachy_tv_native import lz

ROOT = Path(__file__).resolve().parents[1]
# Symbol order is shared with ingame_trades::graphics::Art. A zero size denotes LZ77.
SECTIONS = [
    ("sGbaAffine_Gfx", 0x26701C, 0x2800), ("sGbaAffineMapWireless", 0x26995C, 0x100),
    ("sGbaMapWireless", 0x269A5C, 0x1000), ("sWirelessCloseup_Map", 0x26BA5C, 0),
    ("sWirelessSignal4bpp", 0x26BF7C, 0), ("sWirelessSignalTilemap", 0x26C60C, 0),
    ("sWirelessSignalAnimPals_Outbound", 0x26BB5C, 0x200), ("sWirelessSignalAnimPals_Inbound", 0x26BD5C, 0x200),
    ("sPokeball_Gfx", 0x26207C, 0x600), ("sPokeball_Pal", 0x26205C, 0x20),
    ("sLinkMonGlow_Gfx", 0x264A1C, 0x200), ("sLinkMonShadow_Gfx", 0x264C1C, 0x200),
    ("sGbaScreen_Gfx", 0x26501C, 0x1000), ("sLinkMon_Pal", 0x2649FC, 0x20),
    ("sGba_Pal", 0x26499C, 0x20), ("sLinkMonShadow_Pal", 0x26CF60, 0x18),
    ("sTradeBallVerticalVelocityTable", 0x26D1E4, 108), ("sWirelessSignalAnimParams", 0x26D250, 0x42),
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rom", type=Path, default=ROOT.parent / "assets/Pokemon - Fire Red.GBA")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    rom = args.rom.read_bytes()
    if hashlib.sha1(rom).hexdigest() != "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc":
        parser.error("expected FireRed USA BPRE v1.0")
    parts = [rom[start:start + size] if size else lz(rom, start) for _, start, size in SECTIONS]
    offsets = [4 * (len(parts) + 1)]
    for part in parts:
        offsets.append(offsets[-1] + len(part))
    packed = struct.pack(f"<{len(offsets)}I", *offsets) + b"".join(parts)
    target = ROOT / "assets/trade_animation.bin"
    if args.check:
        if target.read_bytes() != packed:
            parser.exit(1, "trade animation assets differ from retail\n")
    else:
        target.write_bytes(packed)
    print(f"{len(parts)} retail sections, {len(packed)} bytes")


if __name__ == "__main__":
    main()
