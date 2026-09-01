#!/usr/bin/env python3
"""extract_battle_cmds.py — 定位 gBattleScriptingCommandsTable 并命名全部指令。

源名表: 参考库 src/battle_script_commands.c:312 起的指针数组（注释含序号）
ROM 锚: entry[5] == &Cmd_damagecalc == 0x0801e68c（Ghidra 唯一调用者，
       见 docs/ROM_ANALYSIS.md）
产物: tools/compare/rom_truth/battle_cmds.json [{i,name,addr}]

用法: python3 tools/compare/extract_battle_cmds.py
"""

import json
import re
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROM = Path("/Users/liuyanghe02/develop/open-pokefirered/assets/"
           "1636 - Pokemon Fire Red (U)(Squirrels).gba")
REF_SRC = Path("/Users/liuyanghe02/develop/pokefirered/src/battle_script_commands.c")
OUT = HERE / "rom_truth" / "battle_cmds.json"
ROM_BASE = 0x08000000
DAMAGECALC = 0x0801e68c


def parse_names():
    """源码表: 'Cmd_xxx, //0xNN' -> {index: name}"""
    text = REF_SRC.read_text(encoding="utf-8")
    start = text.index("gBattleScriptingCommandsTable[]")
    body = text[start:start + 20000]
    names = {}
    for m in re.finditer(r"(Cmd_\w+),\s*//\s*0x([0-9A-Fa-f]+)", body):
        names[int(m.group(2), 16)] = m.group(1)
    return names


def main():
    names = parse_names()
    n = max(names) + 1
    print(f"source table: {len(names)} commands, max index 0x{n - 1:X}")
    rom = ROM.read_bytes()

    # 找表基：连续 n 个 0x08xxxxxx 字，且 entry[5]&~1 == DAMAGECALC
    cands = []
    for off in range(0, len(rom) - 4 * n, 4):
        w5 = struct.unpack_from("<I", rom, off + 4 * 5)[0]
        if w5 & ~1 != DAMAGECALC:
            continue
        ok = True
        for i in range(n):
            w = struct.unpack_from("<I", rom, off + 4 * i)[0]
            if w >> 24 != 0x08 or w & 1 == 0:
                ok = False
                break
        if ok:
            cands.append(off)
    if len(cands) != 1:
        print(f"error: expected 1 table candidate, got {[hex(c) for c in cands]}",
              file=sys.stderr)
        sys.exit(1)

    base = cands[0]
    rows = []
    for i in range(n):
        w = struct.unpack_from("<I", rom, base + 4 * i)[0]
        rows.append({"i": i, "name": names.get(i, f"UNK_{i:02X}"),
                     "addr": f"0x{w & ~1:08X}"})
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(rows, indent=1) + "\n", encoding="utf-8")
    print(f"gBattleScriptingCommandsTable @ ROM 0x{ROM_BASE + base:08X} "
          f"(file 0x{base:X}): {n} entries -> {OUT}")
    for want in ("Cmd_damagecalc", "Cmd_friendshiptodamagecalculation",
                 "Cmd_presentdamagecalculation"):
        hit = [r for r in rows if r["name"] == want]
        if hit:
            print(f"  {want}: {hit[0]['addr']} (cmd 0x{hit[0]['i']:X})")


if __name__ == "__main__":
    main()
