#!/usr/bin/env python3
"""招式动画的 visualtask 覆盖审计 —— **纯静态**、不编译、不碰真机。

M1019 把 M1015 那份审计（原先长在 `move_anim_sweep.py` 里、只有
`--task-coverage` 一个手工入口）抽成这个共用模块，给两处用：

* `move_anim_sweep.py --task-coverage`（原来的手工入口，命令行输出照旧）；
* `move_animation_differential.py --selftest` 的**第 4 层**（对着
  `scripts/move_anim_tasks_baseline.json` 那份冻结基线卡住"缺失只许变少"）。

一份逻辑、两处调用：审计只在这里实现一次（M1019 的作业单点名不许复制粘贴两套）。

**为什么要有这一层**：`move_anim.rs` 的 `cmd_createvisualtask` 对不认得的名字是
**静默**的（照常 `pc += 1`、照常计数），于是脚本照跑、帧数照对、SFX 表照配，
只是画面上少一整块效果 —— 三层自检（命令流 / SFX / 解释器帧数）里**没有一处**
问过"这一招点名的 task 端口到底有没有实现"。

口径：把 `move_anim.rs` 里 `cmd_createvisualtask` 那张 dispatch 表抠出来
（`name == "…"` 与 `name.starts_with("…")` 两种），与每一招的命令流
（跟 `call`/`goto` 走）求差。
"""

import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INTERPRETER = ROOT / "crates" / "firered-app" / "src" / "move_anim.rs"
MOVE_ANIMS = ROOT / "assets" / "move_anims.json"

# 第 4 层用的冻结基线（M1019）。
BASELINE = Path(__file__).resolve().parent / "move_anim_tasks_baseline.json"


def interpreter_tasks():
    """解释器认得的 task 名字：精确名 + 前缀（`SoundTask_PlayCry*` 那种）。"""
    src = INTERPRETER.read_text()
    body = re.search(r"\n    fn cmd_createvisualtask\(&mut self.*?\n    fn ", src, re.S)
    if body is None:
        raise SystemExit("move_anim_tasks: cmd_createvisualtask not found in move_anim.rs")
    text = body.group(0)
    exact = set(re.findall(r'name == "([A-Za-z_][A-Za-z_0-9]*)"', text))
    prefixes = set(re.findall(r'name\.starts_with\("([A-Za-z_0-9]+)"\)', text))
    return exact, prefixes


def load_db():
    return json.loads(MOVE_ANIMS.read_text())


def task_streams(moves=None, db=None):
    """每一招**解析后**的 visualtask 名字序列（跟 `call`/`goto` 走、按命令序）。

    `moves=None` = 全部招式。这个序列（而不是整条命令流）就是第 4 层基线的
    指纹口径：只要它逐字不变，冻结的"名字 → 招式"映射就仍然描述现状。
    """
    db = db or load_db()
    labels = db["labels"]

    def stream(entry, seen):
        for ins in labels.get(entry, []):
            if ins[0] == "createvisualtask":
                yield ins[1]
            if ins[0] in ("call", "goto") and ins[1] not in seen:
                seen.add(ins[1])
                yield from stream(ins[1], seen)

    out = {}
    for mv, meta in db["moves"].items():
        if moves is not None and mv not in moves:
            continue
        out[mv] = list(stream(meta["entry"], set()))
    return out


def task_coverage(moves=None, db=None):
    """每一招的命令流（跟 `call`/`goto` 走）里出现的 visualtask，按"端口有没有"
    分类。返回 `(实现处数, {缺失的名字: [招式…]})`。"""
    exact, prefixes = interpreter_tasks()

    def supported(t):
        return t in exact or any(t.startswith(p) for p in prefixes)

    covered = 0
    missing = {}
    for mv, names in task_streams(moves, db).items():
        for t in names:
            if supported(t):
                covered += 1
            else:
                missing.setdefault(t, []).append(mv)
    return covered, missing


def coverage_snapshot(moves=None, db=None):
    """一次算全：审计结果 + 第 4 层基线要记的那几样。

    返回的 dict 就是基线文件的 `body`（见 `build_baseline`）。"""
    db = db or load_db()
    streams = task_streams(moves, db)
    covered, missing = task_coverage(moves, db)
    exact, prefixes = interpreter_tasks()
    # 指纹：**每一招的 task 名字序列**。招式表大改（加招/删招/某一招的脚本换了
    # task）都会让它变，于是基线被报成"过期"而不是假绿。
    digest = hashlib.sha256()
    for mv in sorted(streams):
        digest.update(mv.encode())
        digest.update(b"\0")
        digest.update("\x1f".join(streams[mv]).encode())
        digest.update(b"\n")
    by_move = {}
    for mvs in missing.values():
        for mv in mvs:
            by_move[mv] = by_move.get(mv, 0) + 1
    return {
        "moves_total": len(db["moves"]),
        "moves_scanned": len(streams),
        "dispatch_exact": len(exact),
        "dispatch_prefixes": len(prefixes),
        "streams_digest": "sha256:" + digest.hexdigest(),
        "covered_sites": covered,
        "missing_sites": sum(len(v) for v in missing.values()),
        # 名字 → 招式（去重，人读的那一份）
        "missing_names": {t: sorted(set(v)) for t, v in sorted(missing.items())},
        # 招式 → 缺失**处数**（名字在同一招里可能被点名几次，去重的映射看不出这个）
        "missing_sites_by_move": dict(sorted(by_move.items())),
    }


def build_baseline(date, note, moves=None, db=None):
    body = coverage_snapshot(moves, db)
    return {"generated": date, "note": note, **body}
