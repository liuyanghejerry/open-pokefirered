#!/usr/bin/env python3
"""locate_rom_tables.py — 在 ROM 二进制中定位并逐字节验证 gBattleMoves。

真值: tools/compare/rom_truth/moves.json（extract_rom_moves.py 产物）
常量: 参考库 include/constants/{battle_move_effects,pokemon}.h
布局: struct BattleMove = 9×u8 紧凑（include/pokemon.h:238）

用法: python3 tools/compare/locate_rom_tables.py --rom ROM.gba --reference /path/to/pokefirered
退出码: 表找到且 355 条全对 0，否则 1。
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TRUTH = HERE / "rom_truth" / "moves.json"
ROM_BASE = 0x08000000

DEFINE_RE = re.compile(r"^#define\s+(\w+)\s+([0-9a-fA-Fx()<>|\s\-]+?)\s*$", re.M)


def load_defines(path):
    out = {}
    text = "\n".join(line.split("//")[0] for line in
                     path.read_text(encoding="utf-8").splitlines())
    for m in DEFINE_RE.finditer(text):
        name, expr = m.group(1), m.group(2).strip()
        try:
            out[name] = int(eval(expr, {"__builtins__": {}}, {}))
        except Exception:
            pass
    return out


def u8(v):
    return v & 0xFF


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    rom = ROOT / "assets" / "Pokemon - Fire Red.GBA"
    if not rom.is_file():
        rom = ROOT / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
    parser.add_argument("--rom", type=Path, default=rom)
    parser.add_argument("--reference", type=Path, default=ROOT.parent / "pokefirered")
    args = parser.parse_args()
    consts = {}
    for h in ("constants/battle_move_effects.h", "constants/pokemon.h",
              "battle.h"):
        consts.update(load_defines(args.reference / "include" / h))
    moves = json.loads(TRUTH.read_text(encoding="utf-8"))

    table = bytearray()
    for mv in moves:
        try:
            row = [
                u8(consts[mv["effect"]]),
                u8(mv["power"]),
                u8(consts[mv["type"]]),
                u8(mv["accuracy"]),
                u8(mv["pp"]),
                u8(mv["secondary_effect_chance"]),
                u8(consts[mv["target"]]),
                u8(mv["priority"]),
                u8(mv["flags_raw"]),
            ]
        except KeyError as e:
            print(f"error: unknown constant for {mv['name']}: {e}", file=sys.stderr)
            sys.exit(2)
        table.extend(row)

    rom = args.rom.read_bytes()
    pound = bytes(table[9:18])  # moves[1] = POUND，单条 9 字节连续
    offs = [m.start() for m in re.finditer(re.escape(pound), rom)]
    if not offs:
        print("error: POUND entry not found in ROM", file=sys.stderr)
        sys.exit(1)
    # stride 未定（结构 9 字段，agbcc 对齐到 12）——POUND 每个出现位置
    # 回推表头 start = off - stride，验证全部条目
    for off in offs:
        for stride in range(9, 17):
            start = off - stride
            if start < 0:
                continue
            ok = True
            for i in range(len(moves)):
                e = start + i * stride
                exp = table[i * 9:i * 9 + 9]
                if rom[e:e + 9] != bytes(exp):
                    ok = False
                    break
            if ok:
                print(f"gBattleMoves @ ROM 0x{ROM_BASE + start:08X} "
                      f"(file 0x{start:X}, stride {stride}): "
                      f"{len(moves)} entries, all bytes match")
                sys.exit(0)
    print("error: no candidate verified full table", file=sys.stderr)
    sys.exit(1)


if __name__ == "__main__":
    main()
