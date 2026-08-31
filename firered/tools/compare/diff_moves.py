#!/usr/bin/env python3
"""diff_moves.py — 我方招式表 vs ROM 真值（rom_truth/moves.json）逐字段 diff。

用法: python3 tools/compare/diff_moves.py [OURS_JSON] [TRUTH_JSON]
退出码: 完全一致 0，有分歧 1（可接 CI）。
"""

import json
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
OURS = HERE.parent.parent / "assets" / "pokedex.json"
TRUTH = HERE / "rom_truth" / "moves.json"

# 我方字段名 -> 真值字段名；target_user 需由 target 派生
DIRECT = ["power", "accuracy", "pp", "effect", "secondary_effect_chance", "priority"]
TYPE_KEY = "move_type"


def ours_target_user(m):
    return m.get("target_user", False)


def main():
    ours_p = Path(sys.argv[1]) if len(sys.argv) > 1 else OURS
    truth_p = Path(sys.argv[2]) if len(sys.argv) > 2 else TRUTH
    ours_raw = json.loads(ours_p.read_text(encoding="utf-8"))
    truth = json.loads(truth_p.read_text(encoding="utf-8"))
    ours = ours_raw["moves"] if isinstance(ours_raw, dict) else ours_raw
    ours_ix = {m["name"]: m for m in ours}
    truth_ix = {m["name"]: m for m in truth}

    only_rom = sorted(set(truth_ix) - set(ours_ix))
    only_ours = sorted(set(ours_ix) - set(truth_ix))
    mism = []
    flag_missing = Counter()
    for name in sorted(set(ours_ix) & set(truth_ix)):
        o, t = ours_ix[name], truth_ix[name]
        bad = []
        for f in DIRECT:
            if o.get(f) != t[f]:
                bad.append(f"{f}: ours={o.get(f)!r} rom={t[f]!r}")
        if o.get(TYPE_KEY) != t["type"]:
            bad.append(f"{TYPE_KEY}: ours={o.get(TYPE_KEY)!r} rom={t['type']!r}")
        if ours_target_user(o) != (t["target"] == "MOVE_TARGET_USER"):
            bad.append(f"target_user: ours={ours_target_user(o)} "
                       f"rom={t['target']}")
        # 我方仅存 2/6 flag 位：保护位可比，其余 4 位直接报缺
        if o.get("makes_contact") != t["contact"]:
            bad.append(f"makes_contact: ours={o.get('makes_contact')} rom={t['contact']}")
        if o.get("protect_affected") != t["protect"]:
            bad.append(f"protect_affected: ours={o.get('protect_affected')} rom={t['protect']}")
        for rom_key in ("magic_coat", "snatch", "mirror_move", "kings_rock"):
            if t[rom_key]:
                flag_missing[rom_key] += 1
        if bad:
            mism.append((name, bad))

    print(f"moves: ours {len(ours)}, rom {len(truth)}, common {len(set(ours_ix) & set(truth_ix))}")
    if only_rom:
        print(f"only in ROM ({len(only_rom)}): {', '.join(only_rom[:12])}{' …' if len(only_rom) > 12 else ''}")
    if only_ours:
        print(f"only in ours ({len(only_ours)}): {', '.join(only_ours[:12])}{' …' if len(only_ours) > 12 else ''}")
    print(f"field mismatches: {len(mism)} moves")
    for name, bad in mism[:25]:
        print(f"  {name}: {'; '.join(bad)}")
    if len(mism) > 25:
        print(f"  … +{len(mism) - 25} more")
    print("ROM flag bits 我方数据缺失的招数统计（字段级缺口，非错误值）:")
    for k in ("magic_coat", "snatch", "mirror_move", "kings_rock"):
        print(f"  {k}: {flag_missing[k]} moves 为 true（我方无此字段）")
    total_bad = len(mism) + len(only_rom) + len(only_ours)
    sys.exit(1 if total_bad else 0)


if __name__ == "__main__":
    main()
