#!/usr/bin/env python3
"""Move-animation differential harness — the FRLG counterpart of
open-pokered PR #78's scripts/move_animation_differential.py.

Verification layers (--selftest):

1. Cross-implementation differential: an independent Python re-computation
   of the interpreter math (delay/upload-frame callback hand-off,
   waitforvisualfinish polling, SFX scheduling, sprite/task lifetime models)
   runs every move's command stream from assets/move_anims.json and compares
   frame totals + SFX frame stamps against the Rust interpreter's output
   (`firered-app --move-anim-audit OUT.json`).

2. Decomp source fidelity: randomly re-parses N move labels straight from
   the decomp's data/battle_anim_scripts.s and checks the command sequences
   match move_anims.json (same mnemonics, same operand counts).

3. SFX sanity: every emitted song id exists in the decomp's songs.h, and
   the SE_M_* ids spot-checked against the header values.

Usage:
    python3 scripts/move_animation_differential.py --selftest \
        [--audit /tmp/move_anim_audit.json] [--sample 30]

Exit code 0 = all layers PASS.
"""

import argparse
import json
import random
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DECOMP = Path("/Users/liuyanghe02/develop/pokefirered")
SCRIPTS = DECOMP / "data/battle_anim_scripts.s"
SONGS = DECOMP / "include/constants/songs.h"

# Model constants — MUST mirror firered-app/src/move_anim.rs.
DEFAULT_SPRITE_LIFETIME = 32
HIT_SPLAT_LIFETIME = 8
MON_MOVE_LIFETIME = 12
BG_FADE_LIFETIME = 32
BLEND_LIFETIME = 16
MON_MOVE_TOKENS = ("Lunge", "Dip", "SlideMon", "Sway", "ScaleMon")


def sprite_lifetime(template: str) -> int:
    if "HitSplat" in template:
        return HIT_SPLAT_LIFETIME
    if any(t in template for t in MON_MOVE_TOKENS):
        return MON_MOVE_LIFETIME
    return DEFAULT_SPRITE_LIFETIME


def sprite_kind(template: str) -> str:
    if "HitSplat" in template or "Splat" in template:
        return "splat"
    if any(t in template for t in MON_MOVE_TOKENS):
        return "monmove"
    return "particle"


class PyInterpreter:
    """Independent re-computation of the move_anim.rs scheduling math."""

    def __init__(self, labels):
        self.labels = labels

    def run(self, entry, attacker_is_player=True, turn=0, max_frames=2000):
        entry_name = entry
        stream = self.labels[entry]
        pc = 0
        stack = []  # (entry_name, pc)
        wait = 0
        callback = "run"
        active = True
        frame = 0
        visual_tasks = []  # dicts: {lifetime, age, shake or None}
        sprites = []       # dicts: {lifetime, age}
        sound_tasks = []   # dicts: {next, interval, remaining}
        sfx = []
        cur_tag = 0
        bargs = [0] * 16   # gBattleAnimArgs

        def jump(name):
            nonlocal entry_name, stream, pc
            if name in self.labels:
                entry_name = name
                stream = self.labels[name]
                pc = 0
            else:
                nonlocal active
                active = False

        def tick_tasks():
            nonlocal visual_tasks, sprites, sound_tasks, sfx
            for t in visual_tasks:
                if t["shake"] is not None:
                    sh = t["shake"]
                    if t["age"] < t["lifetime"]:
                        if sh["phase"] == 0:
                            sh["on"] = not sh["on"]
                            sh["phase"] = sh["interval"]
                            sh["repeats"] -= 1
                            if sh["repeats"] <= 0:
                                t["age"] = t["lifetime"]
                        else:
                            sh["phase"] -= 1
                t["age"] += 1
            visual_tasks = [t for t in visual_tasks if t["age"] < t["lifetime"]]
            for sp in sprites:
                sp["age"] += 1
            sprites = [s for s in sprites if s["age"] < s["lifetime"]]
            due = []
            for st in sound_tasks:
                if st["remaining"] > 0 and st["next"] <= frame:
                    due.append((st["next"], st["song"], st["pan"]))
                    st["remaining"] -= 1
                    st["next"] += st["interval"]
            sfx.extend(due)
            sound_tasks = [s for s in sound_tasks if s["remaining"] > 0]

        def exec_one():
            nonlocal pc, wait, callback, active, cur_tag
            if pc >= len(stream):
                # Ran off the end without `end` — mirror move_anim.rs and
                # stop the playback instead of looping forever.
                active = False
                return
            cmd = stream[pc]
            op = cmd[0]
            args = cmd[1:]

            def num(v):
                return v if isinstance(v, int) else 0

            if op == "loadspritegfx":
                cur_tag = args[0]
                pc += 1
                wait = 1
                callback = "wait"
            elif op == "unloadspritegfx":
                pc += 1
            elif op == "createsprite":
                template = args[0]
                flags = args[1]
                argv = [num(v) for v in args[3:]]
                sprites.append({"lifetime": sprite_lifetime(template), "age": 0,
                                "kind": sprite_kind(template), "side": num(flags) & 0x80,
                                "tag": cur_tag})
                for i, v in enumerate(argv[:16]):
                    bargs[i] = v
                pc += 1
            elif op == "createvisualtask":
                name = args[0]
                argv = [num(v) for v in args[2:]]
                if name.startswith("AnimTask_ShakeMon") or name in (
                    "AnimTask_HorizontalShake", "AnimTask_ShakeMonInPlace"
                ):
                    repeats = max(argv[3] if len(argv) > 3 else 0, 0)
                    interval = max(argv[4] if len(argv) > 4 else 0, 0)
                    # Port of ShakeMon::new + its immediate step() (Rust):
                    # offset starts ON; the init call burns one phase tick.
                    sh = {"repeats": repeats, "interval": interval,
                          "phase": interval, "on": True}
                    if sh["phase"] == 0:
                        sh["on"] = not sh["on"]
                        sh["phase"] = sh["interval"]
                        sh["repeats"] -= 1
                    else:
                        sh["phase"] -= 1
                    visual_tasks.append({"lifetime": 1 + repeats * (interval + 1),
                                         "age": 0, "shake": sh, "done": False})
                elif name.startswith("AnimTask_Blend"):
                    visual_tasks.append({"lifetime": BLEND_LIFETIME, "age": 0,
                                         "shake": None, "done": False})
                else:
                    visual_tasks.append({"lifetime": DEFAULT_SPRITE_LIFETIME, "age": 0,
                                         "shake": None, "done": False})
                pc += 1
            elif op == "delay":
                n = args[0]
                wait = -1 if n == 0 else n
                callback = "wait"
                pc += 1
            elif op in ("waitforvisualfinish", "waitbgfadeout", "waitbgfadein"):
                if not visual_tasks and not sprites:
                    pc += 1
                    wait = 0
                else:
                    wait = 1
            elif op == "end":
                if not visual_tasks and not sprites and not sound_tasks:
                    active = False
                else:
                    wait = 1
            elif op in ("playsewithpan", "playse", "panse", "panse_adjustnone",
                        "panse_adjustall"):
                sfx.append((frame, args[0], 0 if op == "playse" else args[1]))
                pc += 1
            elif op == "loopsewithpan":
                sound_tasks.append({"next": frame, "interval": max(args[2], 0) + 1,
                                    "remaining": max(args[3], 0),
                                    "song": args[0], "pan": args[1]})
                pc += 1
            elif op == "waitplaysewithpan":
                sound_tasks.append({"next": frame + max(args[2], 0) + 1, "interval": 0,
                                    "remaining": 1, "song": args[0], "pan": args[1]})
                pc += 1
            elif op == "fadetobg" or op == "fadetobgfromset":
                visual_tasks.append({"lifetime": BG_FADE_LIFETIME, "age": 0,
                                     "shake": None, "done": False})
                pc += 1
            elif op == "restorebg":
                visual_tasks.append({"lifetime": BG_FADE_LIFETIME, "age": 0,
                                     "shake": None, "done": False})
                pc += 1
            elif op == "call":
                stack.append((entry_name, pc + 1))
                jump(args[0])
            elif op == "return":
                if stack:
                    name, rpc = stack.pop()
                    jump(name)
                    pc = rpc
                else:
                    active = False
            elif op in ("goto", "jumpifcontest"):
                if op == "goto":
                    jump(args[0])
                else:
                    pc += 1
            elif op == "choosetwoturnanim":
                jump(args[1] if turn & 1 else args[0])
            elif op == "jumpifmoveturn":
                if args[0] == turn:
                    jump(args[1])
                else:
                    pc += 1
            elif op == "setarg":
                aid = args[0]
                if 0 <= aid < 16:
                    bargs[aid] = args[1]
                pc += 1
            elif op == "jumpargeq":
                aid = args[0]
                if (bargs[aid] if 0 <= aid < 16 else 0) == args[1]:
                    jump(args[2])
                else:
                    pc += 1
            elif op == "jumpreteq":
                if bargs[7] == args[0]:
                    jump(args[1])
                else:
                    pc += 1
            elif op == "jumprettrue":
                if bargs[7] != 0:
                    jump(args[0])
                else:
                    pc += 1
            elif op == "jumpretfalse":
                if bargs[7] == 0:
                    jump(args[0])
                else:
                    pc += 1
            else:
                pc += 1

        while active and frame < max_frames:
            frame += 1
            tick_tasks()
            if callback == "wait":
                if wait <= 0:
                    callback = "run"
                    wait = 0
                else:
                    wait -= 1
            else:
                # RunAnimScriptCommand is a do-while: at least one command
                # executes every Run frame (this is what lets
                # waitforvisualfinish re-poll while wait == 1).
                while True:
                    exec_one()
                    if wait != 0 or not active:
                        break
        return frame, sorted(sfx)


def layer1_cross_check(db, audit, verbose):
    """Independent Python re-computation vs the Rust interpreter audit."""
    it = PyInterpreter(db["labels"])
    fails = []
    for name, meta in db["moves"].items():
        entry = meta["entry"]
        frames, sfx = it.run(entry)
        rust = audit.get(name)
        if rust is None:
            fails.append(f"{name}: missing from Rust audit")
            continue
        if not rust["terminated"]:
            fails.append(f"{name}: Rust interpreter did not terminate")
            continue
        if rust["frames"] != frames:
            fails.append(f"{name}: frames rust={rust['frames']} python={frames}")
        rust_sfx = sorted(tuple(e) for e in rust["sfx"])
        if rust_sfx != sorted(sfx):
            fails.append(f"{name}: sfx rust={rust_sfx} python={sorted(sfx)}")
    if fails:
        print(f"LAYER1 cross-check FAIL ({len(fails)} moves):")
        for f in fails[:20]:
            print("  ", f)
        return False
    print(f"LAYER1 cross-check PASS: {len(db['moves'])} moves, frames + SFX identical")
    return True


def layer2_decomp_fidelity(db, sample):
    """Re-parse random move labels from the decomp .s and compare."""
    text = SCRIPTS.read_text()
    # label -> raw command lines
    raw = {}
    current = None
    for line in text.splitlines():
        lm = re.match(r"^(\w+)\s*:(?:\s|$)", line)
        if lm:
            current = lm.group(1)
            raw[current] = []
            continue
        if current:
            body = line.split("@", 1)[0]
            cm = re.match(r"^\t([a-z_0-9]+)(?:\s+(.*))?$", body)
            if cm:
                raw[current].append((cm.group(1), cm.group(2) or ""))

    rng = random.Random(20260912)
    moves = sorted(db["moves"])
    picks = rng.sample(moves, min(sample, len(moves)))
    fails = []
    for mv in picks:
        entry = db["moves"][mv]["entry"]
        expect = [(c[0], len(c) - 1) for c in db["labels"][entry]]
        got = []
        for op, argstr in raw.get(entry, []):
            if argstr.strip():
                # count top-level commas (RGB-aware enough for op counts)
                depth = 0
                n = 1
                for ch in argstr:
                    if ch == "(":
                        depth += 1
                    elif ch == ")":
                        depth -= 1
                    elif ch == "," and depth == 0:
                        n += 1
                got.append((op, n))
            else:
                got.append((op, 0))
        if expect != got:
            fails.append(f"{mv}: ops {got[:6]}... != json {expect[:6]}...")
    if fails:
        print(f"LAYER2 decomp fidelity FAIL ({len(fails)}/{len(picks)}):")
        for f in fails[:10]:
            print("  ", f)
        return False
    print(f"LAYER2 decomp fidelity PASS: {len(picks)} sampled moves match the .s source")
    return True


def layer3_sfx_sanity(db, audit):
    songs = SONGS.read_text()
    defined = set(re.findall(r"^#define\s+(SE_\w+|MUS_\w+)\s+(\d+)", songs, re.M))
    ids = {int(v) for _, v in defined}
    bad = []
    for name, meta in audit.items():
        for frame, song, pan in meta["sfx"]:
            if song not in ids:
                bad.append(f"{name}: song id {song} not in songs.h")
    if bad:
        print(f"LAYER3 SFX sanity FAIL ({len(bad)}):")
        for b in bad[:10]:
            print("  ", b)
        return False
    # spot-check two decomp constants
    se = {n: int(v) for n, v in defined}
    assert se.get("SE_M_DOUBLE_SLAP") == 127, se.get("SE_M_DOUBLE_SLAP")
    print(f"LAYER3 SFX sanity PASS: all song ids defined ({len(ids)} ids in songs.h)")
    return True


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--audit", default="/tmp/move_anim_audit.json")
    ap.add_argument("--sample", type=int, default=30)
    args = ap.parse_args()
    if not args.selftest:
        ap.error("only --selftest is supported (the ROM-side savestate "
                 "pixel differ is a documented gap, like the ball harness)")

    db = json.loads((ROOT / "assets/move_anims.json").read_text())
    audit_path = Path(args.audit)
    if not audit_path.exists():
        print(f"regenerating Rust audit at {audit_path} ...")
        import subprocess
        subprocess.run(
            ["cargo", "run", "-q", "-p", "firered-app", "--",
             "--move-anim-audit", str(audit_path)],
            cwd=ROOT, check=True,
        )
    audit = json.loads(audit_path.read_text())

    ok = True
    ok &= layer1_cross_check(db, audit, args.sample > 0)
    ok &= layer2_decomp_fidelity(db, args.sample)
    ok &= layer3_sfx_sanity(db, audit)
    print()
    print("ALL PASS" if ok else "FAILURES — see above")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
