#!/usr/bin/env python3
"""Unit and fault-injection tests for `tools/checks/check_gba_rom_budget.py`."""
from __future__ import annotations

import pathlib
import struct
import sys
import unittest

TOOLS_DIR = pathlib.Path(__file__).resolve().parents[1]
if str(TOOLS_DIR / "checks") not in sys.path:
    sys.path.insert(0, str(TOOLS_DIR / "checks"))

import check_gba_rom_budget as guard


def build_synthetic_gba_elf(
    *,
    text_code: bytes = b"\x82\xb0\x70\x47",  # sub sp, #8; bx lr
    rodata_size: int = 1024,
    iwram_size: int = 4096,
    ewram_size: int = 1024,
    bss_size: int = 512,
    func_symbols: list[tuple[str, int, int]] | None = None,
) -> bytes:
    """Construct a valid minimal 32-bit ARM little-endian ELF with PT_LOAD + .symtab."""
    if func_symbols is None:
        func_symbols = [("_ZN11firered_app6battle5state6Battle11update_main17h00E", 0x0800_1001, len(text_code))]

    shstr = b"\x00.shstrtab\x00.entrypoint\x00.iwram\x00.text\x00.rodata\x00.ewram\x00.bss\x00.symtab\x00.strtab\x00"
    name_offs = {}
    for nm in (".shstrtab", ".entrypoint", ".iwram", ".text", ".rodata", ".ewram", ".bss", ".symtab", ".strtab"):
        name_offs[nm] = shstr.index(nm.encode("ascii") + b"\x00")

    strtab = bytearray(b"\x00")
    symtab = bytearray(16)  # STN_UNDEF
    for sym_name, sym_val, sym_sz in func_symbols:
        noff = len(strtab)
        strtab.extend(sym_name.encode("utf-8") + b"\x00")
        st_info = (1 << 4) | guard.STT_FUNC
        symtab.extend(struct.pack("<IIIBBH", noff, sym_val, sym_sz, st_info, 0, 3))

    entry_blob = b"\x2e\x00\x00\xea" + b"\x00" * 188
    iwram_blob = b"\x00" * iwram_size
    rodata_blob = b"\x11" * rodata_size
    ewram_blob = b"\x22" * ewram_size

    # File layout: ELF hdr (52) + 2 PHDRs (64) = 116 -> align to 0x100
    cur = 0x100
    off_entry = cur
    cur += len(entry_blob)
    off_iwram = cur
    cur += len(iwram_blob)
    off_text = cur
    cur = (cur + len(text_code) + 3) & ~3
    off_rodata = cur
    cur = (cur + len(rodata_blob) + 3) & ~3
    off_ewram = cur
    cur = (cur + len(ewram_blob) + 3) & ~3
    off_shstr = cur
    cur = (cur + len(shstr) + 3) & ~3
    off_strtab = cur
    cur = (cur + len(strtab) + 3) & ~3
    off_symtab = cur
    cur = (cur + len(symtab) + 3) & ~3
    off_shdrs = cur

    phdrs = struct.pack(
        "<IIIIIIII",
        guard.PT_LOAD,
        off_entry,
        0x0800_0000,
        0x0800_0000,
        len(entry_blob),
        len(entry_blob),
        5,
        4,
    ) + struct.pack(
        "<IIIIIIII",
        guard.PT_LOAD,
        off_text,
        0x0800_1000,
        0x0800_1000,
        len(text_code),
        len(text_code),
        5,
        4,
    )

    def shdr(nm: str, sh_type: int, flags: int, addr: int, offset: int, size: int, link: int = 0, entsz: int = 0) -> bytes:
        return struct.pack(
            "<IIIIIIIIII",
            name_offs[nm],
            sh_type,
            flags,
            addr,
            offset,
            size,
            link,
            0,
            4,
            entsz,
        )

    shdrs = b"".join(
        [
            b"\x00" * 40,
            shdr(".entrypoint", 1, 6, 0x0800_0000, off_entry, len(entry_blob)),
            shdr(".iwram", 1, 6, 0x0300_0000, off_iwram, len(iwram_blob)),
            shdr(".text", 1, 6, 0x0800_1000, off_text, len(text_code)),
            shdr(".rodata", 1, 2, 0x0810_0000, off_rodata, len(rodata_blob)),
            shdr(".ewram", 1, 3, 0x0200_0000, off_ewram, len(ewram_blob)),
            shdr(".bss", 8, 3, 0x0200_0000 + len(ewram_blob), off_ewram + len(ewram_blob), bss_size),
            shdr(".shstrtab", 3, 0, 0, off_shstr, len(shstr)),
            shdr(".strtab", 3, 0, 0, off_strtab, len(strtab)),
            shdr(".symtab", guard.SHT_SYMTAB, 0, 0, off_symtab, len(symtab), link=8, entsz=16),
        ]
    )

    ehdr = struct.pack(
        "<16sHHIIIIIHHHHHH",
        b"\x7fELF\x01\x01\x01" + b"\x00" * 9,
        2,  # ET_EXEC
        40,  # EM_ARM
        1,
        0x0800_0000,
        52,
        off_shdrs,
        0,
        52,
        32,
        2,
        40,
        10,
        7,
    )

    buf = bytearray(off_shdrs + len(shdrs))
    buf[0:52] = ehdr
    buf[52 : 52 + len(phdrs)] = phdrs
    buf[off_entry : off_entry + len(entry_blob)] = entry_blob
    buf[off_iwram : off_iwram + len(iwram_blob)] = iwram_blob
    buf[off_text : off_text + len(text_code)] = text_code
    buf[off_rodata : off_rodata + len(rodata_blob)] = rodata_blob
    buf[off_ewram : off_ewram + len(ewram_blob)] = ewram_blob
    buf[off_shstr : off_shstr + len(shstr)] = shstr
    buf[off_strtab : off_strtab + len(strtab)] = strtab
    buf[off_symtab : off_symtab + len(symtab)] = symtab
    buf[off_shdrs : off_shdrs + len(shdrs)] = shdrs
    return bytes(buf)


class CheckGbaRomBudgetTests(unittest.TestCase):
    def test_clean_elf_passes_all_budgets_and_emits_valid_gba_header(self):
        elf = build_synthetic_gba_elf()
        rom = guard.extract_gba_rom_from_elf(elf)
        self.assertEqual(rom[0xA0:0xAC], b"POKEMON FIRE")
        self.assertEqual(rom[0xAC:0xB0], b"BPRE")
        self.assertEqual(rom[0xB0:0xB2], b"01")
        self.assertEqual(rom[0xB2], 0x96)
        self.assertEqual(rom[0xBD], guard.compute_gba_header_checksum(rom))
        errors, metrics = guard.check_gba_budgets(elf, len(rom))
        self.assertEqual(errors, [])
        self.assertEqual(metrics["static_ewram_bytes"], 1536)
        self.assertEqual(metrics["max_battle_func_stack_bytes"], 8)

    def test_rom_budget_and_32mib_overflow_are_caught(self):
        elf = build_synthetic_gba_elf()
        errors, _ = guard.check_gba_budgets(elf, 31 * 1024 * 1024)
        self.assertTrue(any("exceeds ratcheted CI budget" in e for e in errors), errors)
        errors_32m, _ = guard.check_gba_budgets(elf, 33 * 1024 * 1024)
        self.assertTrue(any("overflows GBA physical 32.00 MiB ceiling" in e for e in errors_32m), errors_32m)

    def test_static_ewram_and_iwram_stack_headroom_violations_are_caught(self):
        elf = build_synthetic_gba_elf(iwram_size=14 * 1024, ewram_size=6000, bss_size=3000)
        errors, _ = guard.check_gba_budgets(elf, 1024 * 1024)
        self.assertTrue(any("Static EWRAM" in e for e in errors), errors)
        self.assertTrue(any("Fast IWRAM code" in e for e in errors), errors)
        self.assertTrue(any("IWRAM hardware stack budget" in e for e in errors), errors)

    def test_forbidden_host_json_save_and_studio_symbols_are_rejected(self):
        elf = build_synthetic_gba_elf(
            func_symbols=[
                ("_ZN12firered_data4save9SaveState9from_json17habcdE", 0x0800_1001, 4),
                ("_ZN11firered_app4game20studio_scene_preview12ScenePreview3new17h1234E", 0x0800_1001, 4),
            ]
        )
        errors, _ = guard.check_gba_budgets(elf, 1024 * 1024)
        self.assertEqual(len(errors), 2, errors)
        self.assertTrue(any("SaveState JSON" in e for e in errors))
        self.assertTrue(any("Studio ScenePreview" in e for e in errors))

    def test_oversized_thumb_battle_stack_prologue_is_rejected(self):
        # Thumb prologue: ldr r3, [pc, #4] (0x4B01); add sp, r3 (0x449D); bx lr (0x4770); nop (0x46C0); .word -7476
        code = struct.pack("<HHHH i", 0x4B01, 0x449D, 0x4770, 0x46C0, -7476)
        elf = build_synthetic_gba_elf(
            text_code=code,
            func_symbols=[("_ZN11firered_app6battle5state6Battle15start_move_anim17h00E", 0x0800_1001, len(code))],
        )
        errors, metrics = guard.check_gba_budgets(elf, 1024 * 1024)
        self.assertEqual(metrics["max_battle_func_stack_bytes"], 7476)
        self.assertTrue(any("7,476 B exceeds 6,144 B budget" in e for e in errors), errors)


if __name__ == "__main__":
    unittest.main()
