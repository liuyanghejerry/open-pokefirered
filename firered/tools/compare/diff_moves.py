#!/usr/bin/env python3
"""diff_moves.py — 我方招式表 vs ROM 真值（rom_truth/moves.json）逐字段 diff。

用法: python3 tools/compare/diff_moves.py [OURS_JSON] [TRUTH_JSON]
退出码: 完全一致 0，有分歧 1（可接 CI）。
"""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OURS = HERE.parent.parent / "assets" / "pokedex.json"
TRUTH = HERE / "rom_truth" / "moves.json"

# 我方字段名 -> 真值字段名；target_user 需由 target 派生
DIRECT = ["power", "accuracy", "pp", "effect", "secondary_effect_chance", "priority"]
FLAG_FIELDS = {
    "makes_contact": "contact",
    "protect_affected": "protect",
    "magic_coat": "magic_coat",
    "snatch": "snatch",
    "mirror_move": "mirror_move",
    "kings_rock": "kings_rock",
}
# include/battle.h, MOVE_TARGET_* in gBattleMoves.
TARGETS = {
    "MOVE_TARGET_SELECTED": 0,
    "MOVE_TARGET_DEPENDS": 1,
    "MOVE_TARGET_USER_OR_SELECTED": 2,
    "MOVE_TARGET_RANDOM": 4,
    "MOVE_TARGET_BOTH": 8,
    "MOVE_TARGET_USER": 16,
    "MOVE_TARGET_FOES_AND_ALLY": 32,
    "MOVE_TARGET_OPPONENTS_FIELD": 64,
}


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
    for name in sorted(set(ours_ix) & set(truth_ix)):
        o, t = ours_ix[name], truth_ix[name]
        bad = []
        for f in DIRECT:
            if o.get(f) != t[f]:
                bad.append(f"{f}: ours={o.get(f)!r} rom={t[f]!r}")
        if o.get("move_type") != t["type"]:
            bad.append(f"move_type: ours={o.get('move_type')!r} rom={t['type']!r}")
        if ours_target_user(o) != (t["target"] == "MOVE_TARGET_USER"):
            bad.append(f"target_user: ours={ours_target_user(o)} "
                       f"rom={t['target']}")
        target = TARGETS[t["target"]]
        if o.get("target") != target:
            bad.append(f"target: ours={o.get('target')!r} rom={target} ({t['target']})")
        for port_key, rom_key in FLAG_FIELDS.items():
            if o.get(port_key) != t[rom_key]:
                bad.append(f"{port_key}: ours={o.get(port_key)!r} rom={t[rom_key]!r}")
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
    total_bad = len(mism) + len(only_rom) + len(only_ours)
    sys.exit(1 if total_bad else 0)


if __name__ == "__main__":
    main()
