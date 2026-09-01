#!/usr/bin/env python3
"""thumb_disasm.py — ROM Thumb 反汇编（方向 A 定点阅读用）。

用法: tools/.venv/bin/python3 tools/compare/thumb_disasm.py ROM_ADDR [LEN]
  python3 tools/compare/thumb_disasm.py 0x0802AE24 96
ROM 地址自动换算文件偏移（0x08000000 基）。capstone 在 tools/.venv。
"""

import sys
from pathlib import Path

from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB, CS_MODE_LITTLE_ENDIAN

ROM = Path("/Users/liuyanghe02/develop/open-pokefirered/assets/"
           "1636 - Pokemon Fire Red (U)(Squirrels).gba")
ROM_BASE = 0x08000000


def main():
    addr = int(sys.argv[1], 16 if sys.argv[1].startswith(("0x", "0X")) else 0)
    length = int(sys.argv[2], 0) if len(sys.argv) > 2 else 96
    off = addr - ROM_BASE
    code = ROM.read_bytes()[off:off + length]
    md = Cs(CS_ARCH_ARM, CS_MODE_THUMB | CS_MODE_LITTLE_ENDIAN)
    for ins in md.disasm(code, addr):
        print(f"  {ins.address:08X}: {ins.bytes.hex():<12} {ins.mnemonic} {ins.op_str}")
        # bl/ldr 字面量池注释
        if ins.mnemonic == "bl":
            print(f"           ; -> divide/mul helper? (target {ins.op_str})")


if __name__ == "__main__":
    main()
