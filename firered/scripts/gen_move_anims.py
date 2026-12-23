#!/usr/bin/env python3
"""Extract the FRLG battle-animation script command streams into JSON.

Parses the decomp's data/battle_anim_scripts.s (the gBattleAnims_Moves table
plus every label it can reach) into assets/move_anims.json:

    {"meta": {...},
     "moves":  {"POUND": {"id": 1, "entry": "Move_POUND"}, ...},
     "labels": {"Move_POUND": [["loadspritegfx", 10135], ...], ...}}

Every numeric argument is evaluated against the decomp's constant headers
(ANIM_TAG_*, SE_*/MUS_* song ids, SOUND_PAN_*, F_PAL_* blend flags,
ANIM_ATTACKER/ANIM_TARGET battler ids, RGB(r,g,b) 15-bit colours).  Command
names and operand order follow asm/macros/battle_anim_script.inc one-to-one,
so the Rust interpreter in firered-app/src/move_anim.rs can treat the arrays
as the original byte streams.

All labels in the file are globally unique (verified by the generator), so
label references (goto/call/...) are kept verbatim as the label name.
"""

import json
import os
import re
import sys
from collections import Counter
from pathlib import Path

DECOMP = Path(os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")
SCRIPTS = DECOMP / "data/battle_anim_scripts.s"
OUT = Path(__file__).resolve().parent.parent / "assets/move_anims.json"

# Command operand shapes per asm/macros/battle_anim_script.inc; "@args" is the
# vararg tail (createsprite argv / createvisualtask argv).
COMMANDS = {
    "loadspritegfx": ["tag"],
    "unloadspritegfx": ["tag"],
    "createsprite": ["template", "anim_battler", "subpriority_offset", "@args"],
    "createvisualtask": ["addr", "priority", "@args"],
    "delay": ["frames"],
    "waitforvisualfinish": [],
    "nop": [],
    "nop2": [],
    "end": [],
    "playse": ["se"],
    "monbg": ["battler"],
    "clearmonbg": ["battler"],
    "setalpha": ["eva", "evb"],
    "blendoff": [],
    "call": ["ptr"],
    "return": [],
    "setarg": ["argId", "value"],
    "choosetwoturnanim": ["ptr1", "ptr2"],
    "jumpifmoveturn": ["value", "ptr"],
    "goto": ["ptr"],
    "fadetobg": ["bg"],
    "restorebg": [],
    "waitbgfadeout": [],
    "waitbgfadein": [],
    "changebg": ["bg"],
    "playsewithpan": ["se", "pan"],
    "setpan": ["pan"],
    "panse": ["se", "currentPan", "targetPan", "incrementPan", "delay"],
    "loopsewithpan": ["se", "pan", "wait", "times"],
    "waitplaysewithpan": ["se", "pan", "wait"],
    "setbldcnt": ["bldcnt"],
    "createsoundtask": ["addr", "@args"],
    "waitsound": [],
    "jumpargeq": ["argId", "value", "ptr"],
    "monbg_static": ["battler"],
    "clearmonbg_static": ["battler"],
    "jumpifcontest": ["ptr"],
    "fadetobgfromset": ["bgOpponent", "bgPlayer", "bgContest"],
    "panse_adjustnone": ["se", "currentPan", "targetPan", "incrementPan", "delay"],
    "panse_adjustall": ["se", "currentPan", "targetPan", "incrementPan", "delay"],
    "splitbgprio": ["battler"],
    "splitbgprio_all": [],
    "splitbgprio_foes": ["battler"],
    "invisible": ["battler"],
    "visible": ["battler"],
    "teamattack_moveback": ["battler"],
    "teamattack_movefwd": ["battler"],
    "stopsound": [],
    # pseudo-macros that expand to jumpargeq variants
    "jumpreteq": ["value", "ptr"],
    "jumprettrue": ["ptr"],
    "jumpretfalse": ["ptr"],
}

# Operand index (1-based) that holds a label reference per branching command.
PTR_FIELDS = {
    "goto": [1], "call": [1], "jumpifcontest": [1],
    "jumpifmoveturn": [2], "jumpargeq": [3],
    "jumpreteq": [2], "jumprettrue": [1], "jumpretfalse": [1],
    "choosetwoturnanim": [1, 2],
}

LABEL_RE = re.compile(r"^(\w+)\s*:(?:\s|$)")
CMD_RE = re.compile(r"^\t([a-z_0-9]+)(?:\s+(.*))?$")


def load_defines(*headers):
    defines = {}
    for header in headers:
        text = (DECOMP / header).read_text()
        for m in re.finditer(r"^#define\s+(\w+)\s+(.+?)\s*(?://.*)?$", text, re.M):
            defines[m.group(1)] = m.group(2).strip()
    return defines


class Evaluator:
    """Tiny expression evaluator over the decomp constant headers."""

    def __init__(self):
        self.defines = load_defines(
            "include/constants/battle_anim.h",
            "include/constants/songs.h",
            "include/constants/sound.h",
            "include/constants/battle.h",
            "include/constants/rgb.h",
            "include/constants/global.h",
            "include/constants/battle_string_ids.h",
        )
        self.defines.setdefault("TRUE", "1")
        self.defines.setdefault("FALSE", "0")
        self.unresolved = Counter()

    def eval(self, expr):
        squashed = expr.replace(" ", "")
        val, pos = self._expr(squashed, 0)
        if pos != len(squashed):
            raise ValueError(f"trailing junk in {expr!r}")
        return val

    def _expr(self, s, pos):
        val, pos = self._term(s, pos)
        while pos < len(s) and s[pos] in "|+^":
            op = s[pos]
            rhs, pos = self._term(s, pos + 1)
            if op == "|":
                val |= rhs
            elif op == "+":
                val += rhs
            else:
                val ^= rhs
        return val, pos

    def _term(self, s, pos):
        val, pos = self._atom(s, pos)
        while pos < len(s) and (s[pos : pos + 2] in ("<<", ">>") or s[pos] == "*"):
            if s[pos : pos + 2] == "<<":
                rhs, pos = self._atom(s, pos + 2)
                val <<= rhs
            elif s[pos : pos + 2] == ">>":
                rhs, pos = self._atom(s, pos + 2)
                val >>= rhs
            else:
                rhs, pos = self._atom(s, pos + 1)
                val *= rhs
        return val, pos

    def _atom(self, s, pos):
        if s[pos] == "(":
            val, pos = self._expr(s, pos + 1)
            if pos >= len(s) or s[pos] != ")":
                raise ValueError(f"unbalanced parens in {s!r}")
            return val, pos + 1
        if s[pos] == "-":
            val, pos = self._atom(s, pos + 1)
            return -val, pos
        if s[pos] == "+":
            return self._atom(s, pos + 1)
        if s[pos] == "~":
            val, pos = self._atom(s, pos + 1)
            return ~val, pos
        m = re.match(r"0[xX][0-9a-fA-F]+|\d+", s[pos:])
        if m:
            return int(m.group(0), 0), pos + m.end()
        m = re.match(r"[A-Za-z_]\w*", s[pos:])
        if not m:
            raise ValueError(f"cannot parse {s[pos:]!r}")
        name = m.group(0)
        pos += len(name)
        if name == "RGB":
            if pos >= len(s) or s[pos] != "(":
                raise ValueError("RGB without parens")
            r, pos = self._expr(s, pos + 1)
            g, pos = self._after_comma(s, pos)
            b, pos = self._after_comma(s, pos)
            if pos >= len(s) or s[pos] != ")":
                raise ValueError("unbalanced RGB()")
            return r | (g << 5) | (b << 10), pos + 1
        if name not in self.defines:
            self.unresolved[name] += 1
            raise KeyError(name)
        try:
            return self.eval(self.defines[name]), pos
        except (KeyError, ValueError):
            self.unresolved[name] += 1
            raise

    def _after_comma(self, s, pos):
        if s[pos] != ",":
            raise ValueError(f"expected comma at {s[pos:]!r}")
        return self._expr(s, pos + 1)


def split_args(text):
    """Comma-split aware of parens (RGB(r, g, b))."""
    parts, depth, cur = [], 0, []
    for ch in text:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    if cur:
        parts.append("".join(cur).strip())
    return parts


def parse_scripts():
    """-> (labels: name -> [(op, raw_args)], moves_table: [label])"""
    text = SCRIPTS.read_text()
    labels = {}
    moves_table = []

    current = None
    in_moves_table = False
    cond_stack = []  # list of bool: whether each enclosing .if/.else branch is active

    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith(".if "):
            expr = stripped[4:].split("@", 1)[0].strip()
            # Retail USA FireRed v1.0 baseline has REVISION == 0.
            active = (not cond_stack or cond_stack[-1]) and bool(
                eval(expr, {"__builtins__": {}}, {"REVISION": 0})
            )
            cond_stack.append(active)
            continue
        if stripped == ".else":
            parent_active = len(cond_stack) < 2 or cond_stack[-2]
            cond_stack[-1] = parent_active and not cond_stack[-1]
            continue
        if stripped == ".endif":
            cond_stack.pop()
            continue
        if cond_stack and not cond_stack[-1]:
            continue
        if line.startswith("gBattleAnims_Moves::"):
            in_moves_table = True
            current = None
            continue
        if in_moves_table:
            m = re.match(r"\s*\.4byte\s+(\w+)", line)
            if m:
                if m.group(1).startswith("Move_"):
                    moves_table.append(m.group(1))
                    continue
            elif line.strip().startswith((".align", "@")):
                continue
            in_moves_table = False
        lm = LABEL_RE.match(line)
        if lm:
            name = lm.group(1)
            in_moves_table = False
            if name in labels:
                raise SystemExit(f"duplicate label {name}")
            labels[name] = []
            current = name
            continue
        if current is None:
            continue
        cm = CMD_RE.match(line.split("@", 1)[0])
        if cm:
            op, raw = cm.group(1), cm.group(2)
            if op not in COMMANDS:
                raise SystemExit(f"unknown command {op!r} in {current}")
            args = split_args(raw) if raw else []
            labels[current].append((op, args))

    return labels, moves_table


def resolve_reference(target):
    if target not in labels_global:
        raise SystemExit(f"unresolved label reference {target!r}")
    return target


labels_global = {}


def encode(labels, ev):
    out = {}
    unresolved = Counter()
    for name, cmds in labels.items():
        encoded = []
        for op, raw_args in cmds:
            shapes = COMMANDS[op]
            row = [op]
            ai = 0
            for shape in shapes:
                if shape == "@args":
                    while ai < len(raw_args):
                        row.append(operand(raw_args[ai], ev, unresolved))
                        ai += 1
                    break
                if ai >= len(raw_args):
                    raise SystemExit(f"{name}: {op} missing operand {shape}")
                expr = raw_args[ai]
                ai += 1
                if shape in ("template", "addr"):
                    row.append(expr)  # symbol kept verbatim
                elif shape.startswith("ptr"):
                    row.append(resolve_reference(expr))
                else:
                    row.append(operand(expr, ev, unresolved))
            if ai < len(raw_args):
                raise SystemExit(f"{name}: {op} extra operands {raw_args[ai:]}")
            encoded.append(row)
        out[name] = encoded
    return out, unresolved


def operand(expr, ev, unresolved):
    try:
        return ev.eval(expr)
    except (KeyError, ValueError):
        unresolved[expr] += 1
        return expr  # symbolic fallback; interpreter treats it conservatively


def main():
    global labels_global
    ev = Evaluator()
    labels, moves_table = parse_scripts()
    labels_global = labels

    out_labels, unresolved = encode(labels, ev)

    moves = {}
    for i, label in enumerate(moves_table):
        moves[label[len("Move_"):]] = {"id": i, "entry": label}

    data = {
        "meta": {
            "source": "data/battle_anim_scripts.s",
            "decomp": "pret/pokefirered",
            "generator": "scripts/gen_move_anims.py",
            "moves": len(moves),
            "labels": len(out_labels),
            "note": "Command streams mirror asm/macros/battle_anim_script.inc; "
                    "operands are evaluated decomp constants. Private labels are "
                    "namespaced Move_X.Label.",
        },
        "moves": moves,
        "labels": out_labels,
        "label_order": list(out_labels.keys()),
    }
    OUT.write_text(json.dumps(data, separators=(",", ":")))

    if unresolved:
        print("UNRESOLVED OPERANDS (kept symbolic):", file=sys.stderr)
        for name, count in unresolved.most_common(40):
            print(f"  {name} x{count}", file=sys.stderr)
    print(f"{len(moves)} moves, {len(out_labels)} labels -> {OUT}")


if __name__ == "__main__":
    main()
