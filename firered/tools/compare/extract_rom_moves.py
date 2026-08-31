#!/usr/bin/env python3
"""extract_rom_moves.py — 从参考反编译库提取 gBattleMoves 真值表（M281）。

源: /Users/liuyanghe02/develop/pokefirered/src/data/battle_moves.h（只读）
产物: tools/compare/rom_truth/moves.json（逐招全字段 + 6 个 flag 位展开）

用法: python3 tools/compare/extract_rom_moves.py [ROM_SRC] [OUT_JSON]
"""

import json
import re
import sys
from pathlib import Path

DEFAULT_SRC = Path("/Users/liuyanghe02/develop/pokefirered/src/data/battle_moves.h")
DEFAULT_OUT = Path(__file__).resolve().parent / "rom_truth" / "moves.json"

FLAG_BITS = {
    "FLAG_MAKES_CONTACT": 1 << 0,
    "FLAG_PROTECT_AFFECTED": 1 << 1,
    "FLAG_MAGIC_COAT_AFFECTED": 1 << 2,
    "FLAG_SNATCH_AFFECTED": 1 << 3,
    "FLAG_MIRROR_MOVE_AFFECTED": 1 << 4,
    "FLAG_KINGS_ROCK_AFFECTED": 1 << 5,
}

ENTRY_RE = re.compile(r"\[MOVE_(\w+)\]\s*=\s*\{", re.S)
FIELD_RE = re.compile(r"\.(\w+)\s*=\s*([^,\n]+)", re.S)


def parse(src: Path):
    text = src.read_text(encoding="utf-8")
    # 逐段切：每个 "[MOVE_X] = {" 到配对大括号
    moves = []
    matches = list(ENTRY_RE.finditer(text))
    for i, m in enumerate(matches):
        name = m.group(1)
        start = m.end() - 1
        depth = 0
        for j in range(start, len(text)):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    body = text[start:j]
                    break
        else:
            break
        fields = dict(FIELD_RE.findall(body))
        flags_raw = 0
        for tok in fields.get("flags", "0").replace("\n", " ").split("|"):
            tok = tok.strip()
            if tok in FLAG_BITS:
                flags_raw |= FLAG_BITS[tok]
            elif tok.isdigit():
                flags_raw |= int(tok)
        moves.append({
            "name": name,
            "effect": fields.get("effect", "").strip(),
            "power": int(fields["power"]),
            "type": fields.get("type", "").strip(),
            "accuracy": int(fields["accuracy"]),
            "pp": int(fields["pp"]),
            "secondary_effect_chance": int(fields.get("secondaryEffectChance", "0")),
            "target": fields.get("target", "").strip(),
            "priority": int(fields.get("priority", "0")),
            "flags_raw": flags_raw,
            "contact": bool(flags_raw & FLAG_BITS["FLAG_MAKES_CONTACT"]),
            "protect": bool(flags_raw & FLAG_BITS["FLAG_PROTECT_AFFECTED"]),
            "magic_coat": bool(flags_raw & FLAG_BITS["FLAG_MAGIC_COAT_AFFECTED"]),
            "snatch": bool(flags_raw & FLAG_BITS["FLAG_SNATCH_AFFECTED"]),
            "mirror_move": bool(flags_raw & FLAG_BITS["FLAG_MIRROR_MOVE_AFFECTED"]),
            "kings_rock": bool(flags_raw & FLAG_BITS["FLAG_KINGS_ROCK_AFFECTED"]),
        })
    return moves


def main():
    src = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SRC
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_OUT
    moves = parse(src)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(moves, indent=1) + "\n", encoding="utf-8")
    print(f"{len(moves)} moves -> {out}")


if __name__ == "__main__":
    main()
