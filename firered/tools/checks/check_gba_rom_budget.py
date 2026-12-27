#!/usr/bin/env python3
"""Bare-metal GBA (`thumbv4t-none-eabi`) ELF/ROM budget, stack-frame & symbol guard.

Parses ELF32 little-endian section headers, `PT_LOAD` segments, `.symtab` symbols,
and Thumb function prologues directly in pure Python (no external `binutils` or
`agb-gbafix` binary required) so both local builds and fresh CI runners can:
  1. Emit a valid Nintendo GBA `.gba` cartridge image (`--emit-rom`) with fixed
     192-byte header fields and complement checksum (`0xBD`).
  2. Enforce strict ratcheted hardware budgets well inside GBA physical limits:
     - Cartridge ROM size <= 30.00 MiB (2.00 MiB safety margin below 32.00 MiB)
     - Static EWRAM (`.ewram + .bss`) <= 8.00 KiB (preserving 248+ KiB heap)
     - Fast IWRAM code (`.iwram`) <= 12.00 KiB & stack headroom >= 20.00 KiB
     - Single-battle & move-anim (`Battle::*` / `MoveAnim::*`) Thumb function
       stack frames <= 6.00 KiB
     - Zero host JSON save / Studio preview / TCP debug symbols linked into ELF
"""
from __future__ import annotations

import argparse
from pathlib import Path
import re
import struct
import subprocess
import sys

GBA_ROM_PHYSICAL_LIMIT = 32 * 1024 * 1024        # 33,554,432 B (32.00 MiB)
DEFAULT_ROM_BUDGET_BYTES = 30 * 1024 * 1024      # 31,457,280 B (30.00 MiB)
DEFAULT_STATIC_EWRAM_BUDGET_BYTES = 8 * 1024     # 8,192 B
DEFAULT_IWRAM_CODE_BUDGET_BYTES = 12 * 1024      # 12,288 B
DEFAULT_MIN_IWRAM_STACK_BYTES = 20 * 1024        # 20,480 B
DEFAULT_BATTLE_FUNC_STACK_BUDGET_BYTES = 6 * 1024  # 6,144 B

GBA_ROM_BASE = 0x0800_0000
GBA_ROM_END = 0x0A00_0000
IWRAM_BASE = 0x0300_0000
IWRAM_STACK_TOP = 0x0300_7F00

# Standard 156-byte GBA cartridge header boot bitmap (`0x04..0xA0`), matching `agb-gbafix`.
GBA_HEADER_LOGO = bytes.fromhex(
    "24ffae51699aa2213d84820a84e409ad11248b98c0817f21a352be199309ce20"
    "10464a4af82731ec58c7e83382e3cebf85f4df94ce4b09c194568ac01372a7fc"
    "9f844d73a3ca9a615897a327fc039876231dc7610304ae56bf38840040a70efd"
    "ff52fe036f9530f197fbc08560d68025a963be03014e38e2f9a234ffbb3e0344"
    "780090cb88113a9465c07c6387f03cafd625e48b380aac7221d4f807"
)

PT_LOAD = 1
SHT_SYMTAB = 2
STT_FUNC = 2

# Forbidden mangled/demangled symbol substrings that indicate host JSON save,
# Studio scene preview, or TCP debug harness bloat leaked into `firered-gba`.
FORBIDDEN_SYMBOL_PATTERNS = (
    (
        "SaveState JSON serializer/deserializer",
        re.compile(r"SaveState.*deserialize|to_vec_pretty.*SaveState|SaveState6to_json|SaveState9from_json"),
    ),
    (
        "Studio ScenePreview runtime",
        re.compile(r"studio_scene_preview12ScenePreview|ScenePreview>::new"),
    ),
    (
        "Studio animation preview host renderer",
        re.compile(r"studio_animation_preview14frame_in_scene|studio_animation_preview::frame"),
    ),
    (
        "Host JSON debug protocol/server",
        re.compile(r"firered_app11debug_proto|firered_app9debug_srv|debug_proto::|debug_srv::"),
    ),
)

# Guard single-battle & move-animation functions against multi-KiB stack frame
# regressions (matching Rust v0 `_RNv...`, legacy `_ZN...`, and demangled names,
# while excluding `double_battle`).
GUARDED_STACK_SYMBOL_RE = re.compile(
    r"(?:5state6Battle|firered_app::battle::state::Battle"
    r"|5state8MoveAnim|firered_app::move_anim::state::MoveAnim)"
)
EXCLUDED_STACK_SYMBOL_RE = re.compile(r"double_battle|DoubleBattle")


def parse_elf32(elf_bytes: bytes) -> dict:
    """Parse an ARM/Thumb little-endian ELF32 binary."""
    if len(elf_bytes) < 52 or elf_bytes[:4] != b"\x7fELF":
        raise ValueError("not a valid ELF binary")
    ei_class, ei_data = elf_bytes[4], elf_bytes[5]
    if ei_class != 1 or ei_data != 1:
        raise ValueError(f"expected 32-bit little-endian ELF, got class={ei_class} data={ei_data}")

    (
        _e_type,
        _e_machine,
        _e_version,
        e_entry,
        e_phoff,
        e_shoff,
        _e_flags,
        _e_ehsize,
        e_phentsize,
        e_phnum,
        e_shentsize,
        e_shnum,
        e_shstrndx,
    ) = struct.unpack_from("<HHIIIIIHHHHHH", elf_bytes, 16)

    phdrs = []
    for idx in range(e_phnum):
        off = e_phoff + idx * e_phentsize
        p_type, p_offset, p_vaddr, p_paddr, p_filesz, p_memsz, p_flags, p_align = struct.unpack_from(
            "<IIIIIIII", elf_bytes, off
        )
        phdrs.append(
            {
                "type": p_type,
                "offset": p_offset,
                "vaddr": p_vaddr,
                "paddr": p_paddr,
                "filesz": p_filesz,
                "memsz": p_memsz,
                "flags": p_flags,
                "align": p_align,
            }
        )

    raw_shdrs = []
    for idx in range(e_shnum):
        off = e_shoff + idx * e_shentsize
        raw_shdrs.append(struct.unpack_from("<IIIIIIIIII", elf_bytes, off))

    shstr = b""
    if 0 <= e_shstrndx < len(raw_shdrs):
        _, _, _, _, sh_off, sh_sz, _, _, _, _ = raw_shdrs[e_shstrndx]
        shstr = elf_bytes[sh_off : sh_off + sh_sz]

    def read_cstr(blob: bytes, start: int) -> str:
        if start < 0 or start >= len(blob):
            return ""
        end = blob.find(b"\x00", start)
        if end < 0:
            end = len(blob)
        return blob[start:end].decode("utf-8", errors="replace")

    sections: dict[str, dict] = {}
    symtab_hdr = None
    for sh in raw_shdrs:
        sh_name, sh_type, sh_flags, sh_addr, sh_off, sh_size, sh_link, _info, _align, sh_entsize = sh
        name = read_cstr(shstr, sh_name)
        entry = {
            "name": name,
            "type": sh_type,
            "flags": sh_flags,
            "addr": sh_addr,
            "offset": sh_off,
            "size": sh_size,
            "link": sh_link,
            "entsize": sh_entsize,
        }
        if name:
            sections[name] = entry
        if sh_type == SHT_SYMTAB:
            symtab_hdr = entry

    symbols = []
    if symtab_hdr is not None and 0 <= symtab_hdr["link"] < len(raw_shdrs):
        str_sh = raw_shdrs[symtab_hdr["link"]]
        strtab = elf_bytes[str_sh[4] : str_sh[4] + str_sh[5]]
        entsize = symtab_hdr["entsize"] or 16
        base_off = symtab_hdr["offset"]
        count = symtab_hdr["size"] // entsize
        for idx in range(count):
            st_name, st_value, st_size, st_info, _other, st_shndx = struct.unpack_from(
                "<IIIBBH", elf_bytes, base_off + idx * entsize
            )
            if st_name == 0:
                continue
            sym_name = read_cstr(strtab, st_name)
            symbols.append(
                {
                    "name": sym_name,
                    "value": st_value,
                    "size": st_size,
                    "type": st_info & 0x0F,
                    "bind": st_info >> 4,
                    "shndx": st_shndx,
                }
            )

    return {
        "entry": e_entry,
        "phdrs": phdrs,
        "sections": sections,
        "symbols": symbols,
    }


def compute_gba_header_checksum(header: bytes | bytearray) -> int:
    """Official GBA complement check at `0xBD`: `-(sum(0xA0..0xBD) + 0x19) & 0xFF`."""
    return (-(sum(header[0xA0:0xBD]) + 0x19)) & 0xFF


def extract_gba_rom_from_elf(
    elf_bytes: bytes,
    *,
    title: str = "POKEMON FIRE",
    game_code: str = "BPRE",
    maker_code: str = "01",
    version: int = 0,
) -> bytes:
    """Extract `PT_LOAD` ROM LMA segments (`0x0800_0000..0x0A00_0000`) and fix GBA header."""
    parsed = parse_elf32(elf_bytes)
    load_segs = [
        p
        for p in parsed["phdrs"]
        if p["type"] == PT_LOAD
        and p["filesz"] > 0
        and GBA_ROM_BASE <= p["paddr"] < GBA_ROM_END
    ]
    if not load_segs:
        raise ValueError("ELF contains no non-empty PT_LOAD segments in GBA ROM (0x08000000..0x0A000000)")

    max_end = max((p["paddr"] - GBA_ROM_BASE) + p["filesz"] for p in load_segs)
    padded_len = max(192, (max_end + 3) & ~3)
    rom = bytearray(padded_len)
    for seg in load_segs:
        dst_off = seg["paddr"] - GBA_ROM_BASE
        src_off = seg["offset"]
        filesz = seg["filesz"]
        rom[dst_off : dst_off + filesz] = elf_bytes[src_off : src_off + filesz]

    title_bytes = title.encode("ascii")[:12].ljust(12, b"\x00")
    code_bytes = game_code.encode("ascii")[:4].ljust(4, b"\x00")
    maker_bytes = maker_code.encode("ascii")[:2].ljust(2, b"\x00")
    rom[0x04:0xA0] = GBA_HEADER_LOGO
    rom[0xA0:0xAC] = title_bytes
    rom[0xAC:0xB0] = code_bytes
    rom[0xB0:0xB2] = maker_bytes
    rom[0xB2] = 0x96
    rom[0xB3:0xBC] = b"\x00" * 9
    rom[0xBC] = version & 0xFF
    rom[0xBD] = compute_gba_header_checksum(rom)
    rom[0xBE:0xC0] = b"\x00\x00"
    return bytes(rom)


def estimate_thumb_prologue_stack_bytes(
    elf_bytes: bytes,
    text_vma: int,
    text_off: int,
    text_sz: int,
    func_addr: int,
    func_size: int,
) -> int:
    """Measure a Thumb function prologue's immediate/literal stack allocation (`sub sp` / `add sp, rM`)."""
    addr = func_addr & ~1
    if func_size < 4 or not (text_vma <= addr < text_vma + text_sz):
        return 0
    off = text_off + (addr - text_vma)
    code = elf_bytes[off : off + min(func_size, 128)]
    stack_sub = 0
    for i in range(0, len(code) - 1, 2):
        insn = struct.unpack_from("<H", code, i)[0]
        if (insn & 0xFF80) == 0xB080:
            stack_sub += (insn & 0x7F) * 4
        elif (insn & 0xFFC7) == 0x4485:  # add sp, rM
            rm = ((insn >> 3) & 0x7) | (((insn >> 6) & 0x1) << 3)
            if rm < 8:
                for j in range(max(0, i - 16), i, 2):
                    ld = struct.unpack_from("<H", code, j)[0]
                    if (ld & 0xFF00) == (0x4800 | (rm << 8)):
                        lit_addr = ((addr + j + 4) & ~3) + (ld & 0xFF) * 4
                        lit_off = text_off + (lit_addr - text_vma)
                        if 0 <= lit_off <= len(elf_bytes) - 4:
                            val = struct.unpack_from("<i", elf_bytes, lit_off)[0]
                            if -65536 <= val < 0:
                                stack_sub += -val
                        break
    return stack_sub


def check_gba_budgets(
    elf_bytes: bytes,
    rom_size_bytes: int,
    *,
    rom_budget_bytes: int = DEFAULT_ROM_BUDGET_BYTES,
    static_ewram_budget_bytes: int = DEFAULT_STATIC_EWRAM_BUDGET_BYTES,
    iwram_code_budget_bytes: int = DEFAULT_IWRAM_CODE_BUDGET_BYTES,
    min_iwram_stack_bytes: int = DEFAULT_MIN_IWRAM_STACK_BYTES,
    battle_func_stack_budget_bytes: int = DEFAULT_BATTLE_FUNC_STACK_BUDGET_BYTES,
    extra_demangled_names: list[str] | None = None,
) -> tuple[list[str], dict]:
    """Validate all bare-metal GBA ROM/RAM/stack/symbol budgets, returning `(errors, metrics)`."""
    parsed = parse_elf32(elf_bytes)
    secs = parsed["sections"]
    errors: list[str] = []

    text_sz = secs.get(".text", {}).get("size", 0)
    rodata_sz = secs.get(".rodata", {}).get("size", 0)
    iwram_sz = secs.get(".iwram", {}).get("size", 0)
    ewram_sz = secs.get(".ewram", {}).get("size", 0)
    bss_sz = secs.get(".bss", {}).get("size", 0)
    static_ewram = ewram_sz + bss_sz

    iwram_end = IWRAM_BASE + iwram_sz
    for sym in parsed["symbols"]:
        if sym["name"] == "__iwram_end" and IWRAM_BASE <= sym["value"] <= IWRAM_STACK_TOP:
            iwram_end = max(iwram_end, sym["value"])
    iwram_stack_budget = max(0, IWRAM_STACK_TOP - iwram_end)

    if rom_size_bytes > GBA_ROM_PHYSICAL_LIMIT:
        errors.append(
            f"ROM size {rom_size_bytes:,} B ({rom_size_bytes / (1024 * 1024):.2f} MiB) overflows "
            f"GBA physical 32.00 MiB ceiling ({GBA_ROM_PHYSICAL_LIMIT:,} B)"
        )
    elif rom_size_bytes > rom_budget_bytes:
        errors.append(
            f"ROM size {rom_size_bytes:,} B ({rom_size_bytes / (1024 * 1024):.2f} MiB) exceeds "
            f"ratcheted CI budget {rom_budget_bytes:,} B ({rom_budget_bytes / (1024 * 1024):.2f} MiB)"
        )

    if static_ewram > static_ewram_budget_bytes:
        errors.append(
            f"Static EWRAM (.ewram + .bss) = {static_ewram:,} B exceeds budget {static_ewram_budget_bytes:,} B"
        )

    if iwram_sz > iwram_code_budget_bytes:
        errors.append(
            f"Fast IWRAM code (.iwram) = {iwram_sz:,} B exceeds budget {iwram_code_budget_bytes:,} B"
        )

    if iwram_stack_budget < min_iwram_stack_bytes:
        errors.append(
            f"IWRAM hardware stack budget = {iwram_stack_budget:,} B is below minimum {min_iwram_stack_bytes:,} B"
        )

    symbol_corpus = [s["name"] for s in parsed["symbols"]]
    if extra_demangled_names:
        symbol_corpus.extend(extra_demangled_names)

    for label, pattern in FORBIDDEN_SYMBOL_PATTERNS:
        hit = next((name for name in symbol_corpus if pattern.search(name)), None)
        if hit is not None:
            errors.append(f"Forbidden host/Studio bloat symbol linked into firered-gba ({label}): {hit}")

    max_battle_func_stack = 0
    max_battle_func_name = ""
    if ".text" in secs:
        tsec = secs[".text"]
        for sym in parsed["symbols"]:
            if sym["type"] != STT_FUNC or sym["size"] < 4:
                continue
            nm = sym["name"]
            if not GUARDED_STACK_SYMBOL_RE.search(nm) or EXCLUDED_STACK_SYMBOL_RE.search(nm):
                continue
            st_bytes = estimate_thumb_prologue_stack_bytes(
                elf_bytes, tsec["addr"], tsec["offset"], tsec["size"], sym["value"], sym["size"]
            )
            if st_bytes > max_battle_func_stack:
                max_battle_func_stack = st_bytes
                max_battle_func_name = nm
            if st_bytes > battle_func_stack_budget_bytes:
                errors.append(
                    f"Single-battle/MoveAnim function stack frame {st_bytes:,} B exceeds "
                    f"{battle_func_stack_budget_bytes:,} B budget: {nm}"
                )

    metrics = {
        "rom_bytes": rom_size_bytes,
        "rom_headroom_vs_32mib_bytes": GBA_ROM_PHYSICAL_LIMIT - rom_size_bytes,
        "text_bytes": text_sz,
        "rodata_bytes": rodata_sz,
        "iwram_code_bytes": iwram_sz,
        "iwram_stack_budget_bytes": iwram_stack_budget,
        "static_ewram_bytes": static_ewram,
        "ewram_data_bytes": ewram_sz,
        "bss_bytes": bss_sz,
        "max_battle_func_stack_bytes": max_battle_func_stack,
        "max_battle_func_name": max_battle_func_name,
    }
    return errors, metrics


def try_demangle_nm(elf_path: Path) -> list[str]:
    """Optionally enrich symbol scan with `nm --demangle` when `nm` is installed."""
    try:
        proc = subprocess.run(
            ["nm", "--demangle", str(elf_path)],
            check=False,
            capture_output=True,
            text=True,
            timeout=15,
        )
    except (OSError, subprocess.TimeoutExpired):
        return []
    if proc.returncode != 0:
        return []
    return [line.split(None, 2)[-1] for line in proc.stdout.splitlines() if line.strip()]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--elf", type=Path, required=True, help="Path to linked firered-gba ELF")
    parser.add_argument("--rom", type=Path, help="Path to existing .gba ROM to measure")
    parser.add_argument("--emit-rom", type=Path, help="Extract PT_LOAD segments & write fixed .gba ROM")
    parser.add_argument("--rom-budget", type=int, default=DEFAULT_ROM_BUDGET_BYTES)
    parser.add_argument("--static-ewram-budget", type=int, default=DEFAULT_STATIC_EWRAM_BUDGET_BYTES)
    parser.add_argument("--iwram-code-budget", type=int, default=DEFAULT_IWRAM_CODE_BUDGET_BYTES)
    parser.add_argument("--min-iwram-stack", type=int, default=DEFAULT_MIN_IWRAM_STACK_BYTES)
    parser.add_argument("--battle-stack-budget", type=int, default=DEFAULT_BATTLE_FUNC_STACK_BUDGET_BYTES)
    args = parser.parse_args()

    elf_bytes = args.elf.read_bytes()
    rom_path = args.rom
    if args.emit_rom is not None:
        rom_bytes = extract_gba_rom_from_elf(elf_bytes)
        args.emit_rom.parent.mkdir(parents=True, exist_ok=True)
        args.emit_rom.write_bytes(rom_bytes)
        rom_size = len(rom_bytes)
    elif rom_path is not None and rom_path.is_file():
        rom_size = rom_path.stat().st_size
    else:
        rom_size = len(extract_gba_rom_from_elf(elf_bytes))

    errors, m = check_gba_budgets(
        elf_bytes,
        rom_size,
        rom_budget_bytes=args.rom_budget,
        static_ewram_budget_bytes=args.static_ewram_budget,
        iwram_code_budget_bytes=args.iwram_code_budget,
        min_iwram_stack_bytes=args.min_iwram_stack,
        battle_func_stack_budget_bytes=args.battle_stack_budget,
        extra_demangled_names=try_demangle_nm(args.elf),
    )

    print(
        f"GBA Budget Summary: ROM={m['rom_bytes']:,} B ({m['rom_bytes'] / (1024 * 1024):.2f} MiB, "
        f"32MiB headroom={m['rom_headroom_vs_32mib_bytes']:,} B) | "
        f".text={m['text_bytes']:,} B | .rodata={m['rodata_bytes']:,} B | "
        f"static EWRAM={m['static_ewram_bytes']:,} B | .iwram={m['iwram_code_bytes']:,} B "
        f"(stack budget={m['iwram_stack_budget_bytes']:,} B) | "
        f"max Battle/MoveAnim prologue stack={m['max_battle_func_stack_bytes']:,} B"
    )

    if errors:
        for err in errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1
    print("PASS: all bare-metal GBA ROM, EWRAM, IWRAM, stack-frame, and symbol-hygiene budgets satisfied")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
