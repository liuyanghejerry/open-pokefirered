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
（跟随调用、两回合选择、条件跳转和按原地址顺序的标签贯穿）求差。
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
    """Read explicit dispatch cases, including delegated submodules."""
    src = INTERPRETER.read_text()
    visual_dispatch = INTERPRETER.parent / "move_anim" / "visual_dispatch.rs"
    if visual_dispatch.is_file():
        src += "\n" + visual_dispatch.read_text()
    body = re.search(r"\n    (?:pub(?:\([^)]+\))?\s+)?fn cmd_createvisualtask\(&mut self.*?\n    }", src, re.S)
    if body is None:
        raise SystemExit("move_anim_tasks: cmd_createvisualtask not found in move_anim")
    text = body.group(0)
    if "self.castform_task(&name," in text:
        module = (INTERPRETER.parent / "move_anim" / "form_change.rs").read_text()
        text += re.search(r"\bfn castform_task\(.*?\n    }", module, re.S).group(0)
    if "battler_affine::Program::for_task(&name)" in text:
        module = (INTERPRETER.parent / "move_anim" / "battler_affine.rs").read_text()
        text += re.search(r"\bfn for_task\(.*?\n    }", module, re.S).group(0)
    if "self.dispatch_extra_task(&name," in text:
        module = (INTERPRETER.parent / "move_anim" / "extra_tasks.rs").read_text()
        text += re.search(r"\bfn dispatch_extra_task\(.*?\n    }", module, re.S).group(0)
    text = re.sub(r"//[^\n]*", "", text)
    exact = set(re.findall(r'\bname\s*==\s*"([A-Za-z_][A-Za-z_0-9]*)"', text))
    # A match arm may group names or guard them by a script argument.
    case = r'"((?:AnimTask|SoundTask)_[A-Za-z_0-9]+)"'
    for group in re.finditer(r'matches!\(\s*name\.as_str\(\),\s*' + case + r'(?:\s*\|\s*' + case + r')*\s*\)', text):
        exact.update(re.findall(case, group.group()))
    for arm in re.finditer(case + r'(?:\s*\|\s*' + case + r')*(?:\s+if [^\n{}]*)?\s*=>', text):
        exact.update(re.findall(case, arm.group()))
    prefixes = set(re.findall(r'\bname\s*\.\s*starts_with\(\s*"([A-Za-z_0-9]+)"\s*\)', text))
    return exact, prefixes


def load_db():
    return json.loads(MOVE_ANIMS.read_text())


def task_streams(moves=None, db=None):
    """按招式列出脚本的静态调用处。条件两侧均计入，每一物理指令只计一次。"""
    db = db or load_db()
    labels = db["labels"]
    order = db["label_order"]
    following = dict(zip(order, order[1:]))
    # Operands include the opcode at index zero. Both destinations of a
    # two-turn selection transfer control unconditionally. Conditional targets
    # describe the script, including contest branches, not proof of playback.
    targets = {
        "call": (1,), "goto": (1,), "choosetwoturnanim": (1, 2),
        "jumpargeq": (3,), "jumpreteq": (2,), "jumpifmoveturn": (2,),
        "jumprettrue": (1,), "jumpretfalse": (1,), "jumpifcontest": (1,),
    }

    def stream(entry, seen):
        if entry in seen:
            return
        seen.add(entry)
        for ins in labels[entry]:
            op = ins[0]
            if op == "createvisualtask":
                yield ins[1]
            for operand in targets.get(op, ()):
                yield from stream(ins[operand], seen)
            if op in ("end", "return", "goto", "choosetwoturnanim"):
                return
        if entry in following:
            yield from stream(following[entry], seen)

    out = {}
    for mv, meta in db["moves"].items():
        if moves is not None and mv not in moves:
            continue
        out[mv] = list(stream(meta["entry"], set()))
    return out


def task_coverage(moves=None, db=None):
    """每一招的静态调用处里出现的 visualtask，按"端口有没有分派"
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
