#!/usr/bin/env python3
"""Blocking-dependency table — what each missing capability costs.

A review (2026-09-16) asked for the work order to follow
`frequency x severity x unblocked scenes / cost`, which needs the *unblocked
scenes* column to exist first. This script computes it from the assets the
engine actually ships:

  * every script the linear executor declines (`assets/scripts/*.json`), and
    which command / `special` name is the reason;
  * every animation template still on the declared fallback lifetime
    (`docs/regression-m582/lifetime_audit.json`), with its coverage frames;
  * the audio tables (`assets/{bgm,sfx,cries}/index.json`) — a gap here is a
    silent or missing cue rather than a blocked script.

Output: a Markdown table to stdout (and `--out PATH`). The counting rule is
"one blocker, counted once per script it appears in", grouped by kind, so a
command that only ever shows up next to three other missing commands is not
mistaken for a cheap win: the `alone` column says how many scripts would start
running if that blocker were the only thing left.
"""

import argparse
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"

SOURCES = [
    ("object", ASSETS / "scripts" / "objects.json"),
    ("trigger", ASSETS / "scripts" / "triggers.json"),
    ("map", ASSETS / "scripts" / "map_scripts.json"),
]

# The supported command set the extractor writes into `objects.json`, plus the
# `special` names it lets through — a command the executor *does* run is not a
# blocker, however often it appears.
_supported = json.loads((ASSETS / "scripts" / "objects.json").read_text())
SUPPORTED = set(_supported.get("supported", []))
SPECIALS = set(_supported.get("specials", []))
if not SPECIALS:
    # The names live in the extractor (the asset ships the command list only),
    # so read them from there. Reading them off the asset left the set empty
    # and every `special:` looked like a blocker (caught 2026-09-16).
    import re

    m = re.search(r'SPECIALS = frozenset\(\s*"""(.*?)"""',
                  (ROOT / "scripts" / "extract_object_scripts.py").read_text(),
                  re.S)
    SPECIALS = set(m.group(1).split()) if m else set()


def stmts_of(rec):
    for st in rec.get("stmts", {}).values():
        for s in st:
            yield s


def cmd_of(s):
    return s[0] if isinstance(s, list) else s.get("cmd")


def args_of(s):
    return s[1] if isinstance(s, list) and len(s) > 1 else s.get("args", [])


def special_name(s):
    for a in args_of(s) or []:
        if isinstance(a, str) and not a.startswith("VAR_"):
            return a
    return None


def script_tables():
    """(kind, label, record) for every compiled script the assets carry."""
    for kind, path in SOURCES:
        data = json.loads(path.read_text())
        for label, rec in data.get("scripts", {}).items():
            yield kind, label, rec


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", type=Path, help="write the report here too")
    args = ap.parse_args()

    blocked = Counter()  # blocker -> scripts it appears in
    alone = Counter()  # blocker -> scripts where it is the *only* blocker
    per_kind = Counter()  # kind -> declining scripts
    total = Counter()  # kind -> compiled scripts
    for kind, label, rec in script_tables():
        total[kind] += 1
        if rec.get("runnable"):
            continue
        per_kind[kind] += 1
        bad = set()
        for st in stmts_of(rec):
            c = cmd_of(st)
            if c in ("special", "specialvar"):
                name = special_name(st)
                if name not in SPECIALS:
                    bad.add(f"special:{name}")
            elif c and c not in SUPPORTED:
                bad.add(c)
        for b in bad:
            blocked[b] += 1
        if len(bad) == 1:
            alone[next(iter(bad))] += 1

    anim = []
    la_path = ROOT / "docs" / "regression-m582" / "lifetime_audit.json"
    if la_path.exists():
        la = json.loads(la_path.read_text())
        anim_meta = la.get("meta", {})
        rows = []
        for t in la.get("templates") or []:
            frames = t.get("covered_frames")
            if frames:
                rows.append((frames, t.get("name", "?"), t.get("kind", ""),
                             t.get("spawns"), t.get("moves_touched")))
        rows.sort(reverse=True)
        anim = rows[:20]
    else:
        anim_meta = {}

    audio = {}
    for name in ("bgm", "sfx", "cries"):
        p = ASSETS / name / "index.json"
        if p.exists():
            d = json.loads(p.read_text())
            keys = {k: v for k, v in d.items() if isinstance(v, (int, str, list))}
            audio[name] = keys

    lines = []
    lines.append("# 阻塞依赖表（自动生成）\n")
    lines.append("`scripts/blocking_dependencies.py` 从**引擎实际发布的资产**里现算："
                 "每条被线性执行器拒绝的脚本、拒绝它的命令/`special` 名，以及动画模板"
                 "与音频表的缺口。\n")
    lines.append("\n## 脚本层\n")
    lines.append(f"- 已编译脚本：对象 {total['object']}、触发器 {total['trigger']}、"
                 f"地图脚本表 {total['map']}；被拒绝：对象 {per_kind['object']}、"
                 f"触发器 {per_kind['trigger']}、地图 {per_kind['map']}。\n")
    lines.append("- `挡住` = 出现在多少条被拒脚本里；`独挡` = 只差它一条的脚本数"
                 "（后者才是『补完它立刻跑起来』的量）。\n\n")
    lines.append("| 阻塞项 | 类型 | 挡住 | 独挡 |\n|---|---|---:|---:|\n")
    for b, n in blocked.most_common(40):
        kind = "special" if b.startswith("special:") else "命令"
        lines.append(f"| `{b}` | {kind} | {n} | {alone.get(b, 0)} |\n")

    lines.append("\n## 动画层（残留兜底模板，按覆盖帧数）\n\n")
    if anim:
        lines.append(f"审计口径：{json.dumps(anim_meta, ensure_ascii=False)}\n\n")
        lines.append("| 模板 | 覆盖帧 | 类型 | spawns | 涉及招数 |\n"
                     "|---|---:|---|---:|---:|\n")
        for frames, name, kind, spawns, moves in anim:
            lines.append(f"| `{name}` | {frames} | {kind} | {spawns} | {moves} |\n")
    else:
        lines.append("（没有 `docs/regression-m582/lifetime_audit.json`——"
                     "先跑 `--move-anim-lifetime-audit`。）\n")

    lines.append("\n## 音频层\n\n")
    for name, keys in audio.items():
        lines.append(f"- `{name}`: {json.dumps(keys, ensure_ascii=False)}\n")

    text = "".join(lines)
    print(text)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text)
        print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
