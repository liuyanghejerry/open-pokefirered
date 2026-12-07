#!/usr/bin/env python3
"""Extract the contiguous retail BPRE v1.0 Sappy/m4a soundbank (`~2.45 MiB`).

Reads `assets/Pokemon - Fire Red.GBA` (BPRE v1.0), validates all 347 `gSongTable`
entries (`0..=346`), 388 `gCryTable` entries, and 388 `gCryTable_Reverse` entries,
disassembles every track's `GOTO`/`PATT`/`REPT`/`MEMACC` targets and every
voicegroup's `ToneData` / `WaveData` / keysplit / CGB wave pointers to verify
100% self-containment, and writes `firered/assets/sfx/m4a_soundbank.bin`.

Header format (32 bytes, little-endian):
  0..4   magic           = b"M4SB"
  4..8   version         = 1
  8..12  base_rom_addr   = u32 (4-byte aligned start of ROM slice, e.g. 0x08489F74)
  12..16 payload_len     = u32 (length of ROM slice in bytes)
  16..20 cry_table_addr  = 0x0848C914
  20..24 cry_rev_addr    = 0x0848DB44
  24..28 song_table_addr = 0x084A32CC
  28..30 song_count      = 347
  30..32 cry_count       = 388
"""

from __future__ import annotations

import argparse
from pathlib import Path
import struct
import sys

ROM_BASE = 0x0800_0000
VOICEGROUP000_ADDR = 0x0848_9C8C
CRY_TABLE_ADDR = 0x0848_C914
CRY_REV_ADDR = 0x0848_DB44
SONG_TABLE_ADDR = 0x084A_32CC
SONG_COUNT = 347
CRY_COUNT = 388


def read_u16(rom: bytes, addr: int) -> int:
    return struct.unpack_from("<H", rom, addr - ROM_BASE)[0]


def read_u32(rom: bytes, addr: int) -> int:
    return struct.unpack_from("<I", rom, addr - ROM_BASE)[0]


def verify_and_measure_soundbank(rom: bytes) -> tuple[int, int]:
    if len(rom) < 0x0080_0000:
        raise ValueError(f"ROM too small: {len(rom)} bytes")
    game_code = rom[0xAC:0xB0]
    software_ver = rom[0xBC]
    if game_code != b"BPRE" or software_ver != 0:
        raise ValueError(
            f"Expected retail Pokemon FireRed BPRE v1.0, got code={game_code!r} rev={software_ver}"
        )

    min_addr = 0xFFFF_FFFF
    max_addr = 0

    def record(lo: int, hi: int) -> None:
        nonlocal min_addr, max_addr
        if not (ROM_BASE <= lo <= hi <= ROM_BASE + len(rom)):
            raise ValueError(f"Out-of-ROM pointer span 0x{lo:08X}..0x{hi:08X}")
        if lo < min_addr:
            min_addr = lo
        if hi > max_addr:
            max_addr = hi

    visited_tones: set[int] = set()

    def walk_tone(addr: int) -> None:
        if addr in visited_tones:
            return
        if not (ROM_BASE <= addr < ROM_BASE + len(rom)):
            return
        visited_tones.add(addr)
        record(addr, addr + 12)
        off = addr - ROM_BASE
        ttype = rom[off]
        wav = read_u32(rom, addr + 4)
        atk_or_split = read_u32(rom, addr + 8)
        if ttype & 0x80:  # rhythm set: 128 ToneData entries
            if ROM_BASE <= wav < ROM_BASE + len(rom):
                for k in range(128):
                    walk_tone(wav + k * 12)
        elif ttype & 0x40:  # keysplit: wav -> ToneData table, atk_or_split -> 128-byte index table
            if ROM_BASE <= atk_or_split < ROM_BASE + len(rom) and ROM_BASE <= wav < ROM_BASE + len(rom):
                record(atk_or_split, atk_or_split + 128)
                split_off = atk_or_split - ROM_BASE
                for idx in set(rom[split_off : split_off + 128]):
                    walk_tone(wav + idx * 12)
        else:
            cgb = ttype & 0x07
            if cgb == 0:
                if ROM_BASE <= wav < ROM_BASE + len(rom):
                    wtype = read_u16(rom, wav)
                    wsize = read_u32(rom, wav + 12)
                    if wtype == 0:
                        # Uncompressed 8-bit PCM + 1 interpolation guard sample
                        record(wav, wav + 16 + wsize + 1)
                    else:
                        # Compressed DPCM: 64 samples per 33-byte block
                        blocks = (wsize + 63) // 64
                        record(wav, wav + 16 + blocks * 33)
            elif cgb == 3:
                # 16-byte CGB programmable wave RAM
                if ROM_BASE <= wav < ROM_BASE + len(rom):
                    record(wav, wav + 16)

    visited_code: set[int] = set()

    def walk_track(start_addr: int) -> None:
        stack = [start_addr]
        while stack:
            pc = stack.pop()
            while True:
                if pc in visited_code:
                    break
                visited_code.add(pc)
                if not (ROM_BASE <= pc < ROM_BASE + len(rom)):
                    raise ValueError(f"Track PC escaped ROM at 0x{pc:08X}")
                b = rom[pc - ROM_BASE]
                record(pc, pc + 1)
                pc += 1
                if b < 0xB1:
                    # Data bytes (< 0x80) and W00..W96 (0x80..0xB0)
                    continue
                if b == 0xB1 or b == 0xB4:  # FINE or PEND
                    break
                if b == 0xB2:  # GOTO ptr
                    record(pc, pc + 4)
                    target = read_u32(rom, pc)
                    stack.append(target)
                    break
                if b == 0xB3:  # PATT ptr
                    record(pc, pc + 4)
                    target = read_u32(rom, pc)
                    stack.append(target)
                    pc += 4
                elif b == 0xB5:  # REPT count, ptr
                    record(pc, pc + 5)
                    target = read_u32(rom, pc + 1)
                    stack.append(target)
                    pc += 5
                elif b == 0xB9:  # MEMACC subcmd, adr, dat [, ptr]
                    sub = rom[pc - ROM_BASE]
                    if sub <= 5:
                        record(pc, pc + 3)
                        pc += 3
                    else:
                        record(pc, pc + 7)
                        target = read_u32(rom, pc + 3)
                        stack.append(target)
                        pc += 7
                elif b == 0xCD:  # XCMD subcmd + operands
                    sub = rom[pc - ROM_BASE]
                    if sub == 1 or sub == 13:  # xWAVE / xcmd_0D: sub + 4 bytes
                        if sub == 1:
                            wav_ptr = read_u32(rom, pc + 1)
                            if ROM_BASE <= wav_ptr < ROM_BASE + len(rom):
                                wtype = read_u16(rom, wav_ptr)
                                wsize = read_u32(rom, wav_ptr + 12)
                                if wtype == 0:
                                    record(wav_ptr, wav_ptr + 16 + wsize + 1)
                                else:
                                    record(wav_ptr, wav_ptr + 16 + ((wsize + 63) // 64) * 33)
                        record(pc, pc + 5)
                        pc += 5
                    elif sub == 12:  # xWAIT: sub + u16
                        record(pc, pc + 3)
                        pc += 3
                    elif sub in (2, 4, 5, 6, 7, 8, 9, 10, 11):  # sub + u8
                        record(pc, pc + 2)
                        pc += 2
                    else:
                        record(pc, pc + 1)
                        pc += 1
                elif 0xBA <= b <= 0xCC:
                    # 1-byte parameter commands (PRIO..TUNE; PORT 0xCC has reg + val)
                    step = 2 if b == 0xCC else 1
                    record(pc, pc + step)
                    pc += step
                else:
                    # 0xCE..0xFF: EOT / TIE / N01..N96 (any <0x80 note/vel/gate args follow naturally)
                    continue

    # 0. voicegroup000
    for k in range(128):
        walk_tone(VOICEGROUP000_ADDR + k * 12)

    # 1. Cries (forward + reverse)
    record(CRY_TABLE_ADDR, CRY_TABLE_ADDR + CRY_COUNT * 12)
    record(CRY_REV_ADDR, CRY_REV_ADDR + CRY_COUNT * 12)
    for tbl in (CRY_TABLE_ADDR, CRY_REV_ADDR):
        for i in range(CRY_COUNT):
            walk_tone(tbl + i * 12)

    # 2. Song table (0..347)
    record(SONG_TABLE_ADDR, SONG_TABLE_ADDR + SONG_COUNT * 8)
    for song_id in range(SONG_COUNT):
        entry_addr = SONG_TABLE_ADDR + song_id * 8
        hdr = read_u32(rom, entry_addr)
        ms = read_u16(rom, entry_addr + 4)
        me = read_u16(rom, entry_addr + 6)
        if ms >= 4 or me >= 4:
            raise ValueError(f"Invalid player indices on song {song_id}: ms={ms}, me={me}")
        tcnt = rom[hdr - ROM_BASE]
        if tcnt == 0:
            record(hdr, hdr + 4)
            continue
        record(hdr, hdr + 8 + tcnt * 4)
        tone_table = read_u32(rom, hdr + 4)
        for k in range(128):
            walk_tone(tone_table + k * 12)
        for t in range(tcnt):
            tp = read_u32(rom, hdr + 8 + t * 4)
            walk_track(tp)

    base_aligned = min_addr & ~3
    end_aligned = (max_addr + 3) & ~3
    return base_aligned, end_aligned


def main() -> int:
    repo_root = Path(__file__).resolve().parents[2]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--rom",
        type=Path,
        default=repo_root / "assets" / "Pokemon - Fire Red.GBA",
        help="Path to retail BPRE v1.0 GBA ROM",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=repo_root / "firered" / "assets" / "sfx" / "m4a_soundbank.bin",
        help="Output compact m4a soundbank binary",
    )
    args = parser.parse_args()

    rom = args.rom.read_bytes()
    base_addr, end_addr = verify_and_measure_soundbank(rom)
    payload = rom[base_addr - ROM_BASE : end_addr - ROM_BASE]
    header = struct.pack(
        "<4sIIIIIIHH",
        b"M4SB",
        1,
        base_addr,
        len(payload),
        CRY_TABLE_ADDR,
        CRY_REV_ADDR,
        SONG_TABLE_ADDR,
        SONG_COUNT,
        CRY_COUNT,
    )
    assert len(header) == 32
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_bytes(header + payload)
    print(
        f"Wrote {args.output} ({len(header) + len(payload):,} bytes = {(len(header) + len(payload)) / 1048576:.3f} MiB): "
        f"ROM slice 0x{base_addr:08X}..0x{end_addr:08X}, songs={SONG_COUNT}, cries={CRY_COUNT}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
