#!/usr/bin/env python3
"""Move-animation differential harness — the FRLG counterpart of
open-pokered PR #78's scripts/move_animation_differential.py.

Verification layers (--selftest):

1. Cross-implementation differential: an independent Python re-computation
   of the interpreter math (delay/upload-frame callback hand-off,
   waitforvisualfinish polling, SE halves and the `Cmd_end` drain, sprite/task
   lifetime models) runs every move's command stream from
   assets/move_anims.json and compares frame totals + SFX frame stamps against
   the Rust interpreter's output (`firered-app --move-anim-audit OUT.json`).

   What the gate guarantees: the Rust side of the comparison is always the
   *current* tree. `rust_audit()` rebuilds the release binary and keys its
   cache on a fingerprint of the interpreter's sources + the generated assets
   (`crates/firered-app/src/**`, `crates/firered-data/src/**` + the generated
   `assets/move_anims.json` / `assets/move_anim_sprites.json`), so a stale
   audit left in /tmp cannot make the layer pass against numbers the Rust side
   no longer produces (that is exactly how M875's fade change slipped through:
   the old code reused a fixed /tmp/move_anim_audit.json whenever it existed).

2. Decomp source fidelity: randomly re-parses N move labels straight from
   the decomp's data/battle_anim_scripts.s and checks the command sequences
   match move_anims.json (same mnemonics, same operand counts).

3. SFX sanity: every emitted song id exists in the decomp's songs.h, and
   the SE_M_* ids spot-checked against the header values.

4. Visual-task coverage against a frozen baseline (M1019): the static audit of
   which `createvisualtask` names the move scripts ask for and the port's
   `cmd_createvisualtask` dispatch table does *not* know
   (`scripts/move_anim_tasks.py`, the same code `move_anim_sweep.py
   --task-coverage` runs) is compared with `scripts/move_anim_tasks_baseline.json`.
   The port drops an unknown task *silently* — the script runs, the frame count
   matches, the SE table matches, and a whole effect is simply missing from the
   picture — so none of layers 1-3 can see it.  The rules: a missing name may
   only disappear, never appear; the per-move missing-site count may only fall;
   and the baseline reports itself **stale** (rather than passing) when the move
   table's `createvisualtask` streams change, so a big move-table edit cannot go
   green against a frozen name→move map that no longer describes it.
   Regenerate with `--update-task-baseline` (and say why in the commit).

Usage:
    python3 scripts/move_animation_differential.py --selftest \
        [--port-binary path/to/firered-app] [--sample 30]

Exit code 0 = all layers PASS.
"""

import argparse
import hashlib
import json
import math
import os
import random
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import move_anim_tasks as mat  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
DECOMP = Path(os.environ.get("POKEFIRERED_DECOMP", ROOT.parent.parent / "pokefirered")).expanduser()
SCRIPTS = DECOMP / "data/battle_anim_scripts.s"
SONGS = DECOMP / "include/constants/songs.h"

# Model constants — MUST mirror firered-app/src/move_anim.rs.
# M876/M1026: the rendered SE table — a cue's player (1/2 = gMPlayInfo_SE1/SE2,
# the two `IsSEPlaying` watches) and how long its *sequence* holds `Cmd_end`:
# `track_frames` (the frames the m4a player walks the pattern) plus the one
# frame the cleared status reaches the script on, exactly like Rust's
# `play_se` (`SE_CLEAR_FRAME`).  Loaded from the same assets/sfx/index.json
# the Rust port reads — the WAV's own `seconds` stops at the audible tail and
# is 2-3× short of the pattern, which is what M1023 left and M1026 fixed.
SE_TABLE = {}
SE_CLEAR_FRAME = 1
_se_index = ROOT / "assets/sfx/index.json"
if _se_index.exists():
    for _se in json.loads(_se_index.read_text())["ses"]:
        SE_TABLE[_se["id"]] = (
            _se["player"],
            _se["track_frames"] + SE_CLEAR_FRAME,
            _se["loops"],
        )
# `Cmd_end`/`Cmd_waitsound`'s own halt: the ROM waits at most 90 calls for the
# SE to drain, then stops both players (src/battle_anim.c:479-490).
SE_HALT_FRAMES = 90
# M1023: how many `Task_ClearMonBg` runs before the `monbg` copy's
# `sMonAnimTaskIdArray[]` slot is released (src/battle_anim.c:794-813; the
# run count comes from the ROM probe, see move_anim.rs's CLEAR_MON_BG_RUNS).
CLEAR_MON_BG_RUNS = 3
SE_NEVER_ENDS = 10 ** 9

# The sprite tables the generated assets carry (tag/OAM/anim/affine), read by
# the sprite machines below that have to follow an affine table's own length.
SPRITE_TABLE = json.loads((ROOT / "assets/move_anim_sprites.json").read_text())["templates"]

# `gAnimMovePower`: the running move's own power, from the same move table the
# Rust side reads *battle_moves.h* into (assets/pokedex.json).  Only the
# scripts that shake with an amplitude of 0 need it (M877).
MOVE_POWER = {
    m["name"]: m.get("power", 0)
    for m in json.loads((ROOT / "assets/pokedex.json").read_text())["moves"]
}


def affine_total_frames(template, variant):
    """One affine table entry's own call count (RunAffineAnimFromTaskData):
    a command with duration 0 still takes a call, and the closing `end` op one
    more.  `None` when the template has no affine table."""
    entry = SPRITE_TABLE.get(template, {})
    table = entry.get("affine") or {}
    variants = table.get("variants") or []
    if not variants:
        return None
    ops = variants[min(variant, len(variants) - 1)]
    # Only the `frame` commands run calls; the closing `end` op is what stops
    # the runner, and a zero-duration frame still takes one.
    return sum(max(int(op.get("dur") or 0), 1) for op in ops if op.get("op") == "frame")

DEFAULT_SPRITE_LIFETIME = 25
HIT_SPLAT_LIFETIME = 8
MON_MOVE_LIFETIME = 9
BG_FADE_LIFETIME = 25
BLEND_LIFETIME = 13
CRY_HOLD_FRAMES = 45
MON_MOVE_TOKENS = ("Lunge", "Dip", "SlideMon", "Sway", "ScaleMon")

# Whether the run in progress played any cry (`cry_log`/`pending_cries` in
# the Rust port) — SoundTask_WaitForCry holds for CRY_HOLD_FRAMES once one
# has.  Reset by PyInterpreter.run.
_CRY_SEEN = [False]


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


class PaletteFade:
    """Port of the decomp's software palette-fade singleton
    (palette.c BeginNormalPaletteFade / UpdateNormalPaletteFade)."""

    def __init__(self, delay, start, target):
        delay = (delay + 128) % 256 - 128
        self.delta_y = (2 - min(delay, 0)) & 15
        self.delay = max(delay, 0) & 63
        self.delay_counter = self.delay
        self.y = start
        self.target = target
        self.obj_toggle = False
        self.finishing = False
        self.finishing_counter = 0
        self.active = True
        self.update()  # Begin runs the first UpdatePaletteFade call

    def update(self):
        if not self.active:
            return
        if self.finishing:
            # IsSoftwarePaletteFadeFinishing: the landing pass sets the flag
            # with the counter at 0 and the call that finds it at 4 clears the
            # fade, so the tail is *five* calls (M875) — the same count the
            # Rust `PaletteFade`'s pre-incremented `finishing` reaches.
            if self.finishing_counter == 4:
                self.active = False
            else:
                self.finishing_counter += 1
            return
        if not self.obj_toggle:
            if self.delay_counter < self.delay:
                self.delay_counter += 1
                return
            self.delay_counter = 0
        self.obj_toggle = not self.obj_toggle
        if not self.obj_toggle:
            if self.y == self.target:
                self.finishing = True
            elif self.y < self.target:
                self.y = min(self.y + self.delta_y, self.target)
            else:
                self.y = max(self.y - self.delta_y, self.target)


class HwFade:
    """gPaletteFade with mode HARDWARE_FADE (palette.c
    BeginHardwarePaletteFade / UpdateHardwarePaletteFade /
    UpdateBlendRegisters): y walks one unit every delay+1 frames and the
    frame after the overshoot clears active."""

    def __init__(self, delay, y, target):
        self.delay = delay
        self.delay_counter = delay
        self.y = y
        self.target = target
        self.y_dec = y >= target
        self.finishing = False
        self.active = True

    def tick(self):
        if self.finishing:
            self.finishing = False
            self.y = 0
            self.active = False
        if not self.active:
            return
        if self.delay_counter < self.delay:
            self.delay_counter += 1
            return
        self.delay_counter = 0
        if not self.y_dec:
            self.y += 1
            if self.y > self.target:
                self.finishing = True
                self.y -= 1
        else:
            old = self.y
            self.y -= 1
            if old - 1 < self.target:
                self.finishing = True
                self.y += 1


# ── M572 anchor model (mirror of move_anim.rs BattlerAnchor / AnimCtx) ──
# sBattlerCoords[FALSE]'s centres, indexed [player, enemy]; x2/y2 are the
# sprite's own offsets, which the mon-move callbacks and several tasks move.
PLAYER_ANCHOR = (72, 80)
ENEMY_ANCHOR = (176, 40)
DISPLAY_WIDTH = 240
DISPLAY_HEIGHT = 160


def new_battlers():
    return [
        {"x": PLAYER_ANCHOR[0], "y": PLAYER_ANCHOR[1], "x2": 0, "y2": 0},
        {"x": ENEMY_ANCHOR[0], "y": ENEMY_ANCHOR[1], "x2": 0, "y2": 0},
    ]


def anchor_slot(env, side):
    """The script-side id (ANIM_ATTACKER 0 / ANIM_TARGET 1) → its slot."""
    return env["tgt"] if side == 1 else env["atk"]


def anchor(env, side):
    return env["battlers"][anchor_slot(env, side)]


def pic_offset_y(env, side, is_player):
    """BATTLER_COORD_Y_PIC_OFFSET (GetBattlerSpriteFinal_Y, a3 TRUE)."""
    a = anchor(env, side)
    return min(a["y"] + (8 if is_player else 0), 104)


def cdiv(a, b):
    """C's integer division — it truncates toward zero, Python's // floors."""
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def wavy_note_velocity(dx, dy, speed_factor):
    """AnimWavyMusicNotes_CalcVelocity: sixteenths of a pixel a frame."""
    factor = -speed_factor if dx < 0 else speed_factor
    x2 = dx * 256
    time = x2 // factor if factor else 0
    if time == 0:
        time = 1
    return (x2 // time if time else 0, cdiv(dy * 256, time))


# ── M572 squash framework (mirror of move_anim.rs Squash / EruptionRock) ──
ERUPTION_ROCK_SPEEDS = [(-2, -5), (-1, -1), (3, -6), (4, -2), (2, -8), (-5, -5), (4, -7)]


def squash_set(s, x, y, x_end, y_end, duration):
    s["left"] = duration
    s["x"], s["y"] = x, y
    s["xe"], s["ye"] = x_end, y_end
    s["dx"] = cdiv(x_end - x, duration)
    s["dy"] = cdiv(y_end - y, duration)


def squash_run(s):
    """BattleAnimHelper_RunSpriteSquash; True while the leg runs."""
    if s["left"] == 0:
        return False
    s["left"] -= 1
    if s["left"] != 0:
        s["x"] += s["dx"]
        s["y"] += s["dy"]
    else:
        s["x"], s["y"] = s["xe"], s["ye"]
    return s["left"] != 0


def new_rock(x, y, vx, vy):
    return {"x": x, "y": y, "sx": x * 8, "sy": y * 8,
            "vx": vx * 8, "vy": vy * 8, "delay": 0, "stage": 0}


def rock_step(r):
    """UpdateEruptionLaunchRockPos; False once the rock left the screen."""
    r["delay"] += 1
    if r["delay"] > 2:
        r["delay"] = 0
        r["stage"] += 1
        r["sy"] += r["stage"] * r["stage"]
    r["sx"] += r["vx"]
    r["x"] = r["sx"] >> 3
    r["sy"] += r["vy"]
    r["y"] = r["sy"] >> 3
    return not (r["x"] < -8 or r["x"] > DISPLAY_WIDTH + 8 or r["y"] < -8 or r["y"] > 120)


def create_volt_bolt(env, sign, x3, x4, y, phase):
    """CreateVoltTackleBolt: one bolt at the head's x; True once the head
    crossed the target.  Returns (crossed, new x3, new phase)."""
    env["rocks_alive"][0] += 1
    env.setdefault("spawned", []).append(
        [["voltbolt", 13], "particle", 0, "gVoltTackleBoltSpriteTemplate", True])
    phase += sign
    if phase < 0:
        phase = 3
    elif phase > 3:
        phase = 0
    x3 += sign * 16
    return ((sign == 1 and x3 >= x4) or (sign == -1 and x3 <= x4), x3, phase)


def spawn_eruption_rocks(env):
    """CreateEruptionLaunchRocks: seven rocks off the attacker's picture top."""
    a = anchor(env, 0)
    y = a["y"] + a["y2"] - 64 + (74 if env["attacker_is_player"] else 44)
    if env["attacker_is_player"]:
        x, sign = a["x"] - 12, 1
    else:
        x, sign = a["x"] + 16, -1
    for vx, vy in ERUPTION_ROCK_SPEEDS:
        rock = new_rock(x, y, vx * sign, vy)
        env["rocks_alive"][0] += 1
        env.setdefault("spawned", []).append(
            [["erock", rock], "particle", 0,
             "gEruptionLaunchRockSpriteTemplate", False])


def sprite_step(m, env):
    """One sprite-callback step; returns False when DestroyAnimSprite fired.
    Machine forms mirror move_anim.rs SpriteMachine."""
    k = m[0]
    if k == "redx":
        # [kind, timer, age] — AnimRedX_Step (battle_anim_psychic.c:781-787):
        # the destroy check reads data[1] before it advances, so the sprite is
        # up `timer` frames and the (timer + 1)th call ends it (M1051).
        if m[2] == m[1]:
            return False
        m[2] += 1
        return True
    if k == "erock":
        alive = rock_step(m[1])
        if not alive:
            env["rocks_alive"][0] -= 1
        return alive
    if k == "sand":
        # [kind, x, x2, frac_x, frac_y, vx, vy, leftward]
        m[3] += m[5]
        m[4] += m[6]
        m[2] += m[3] >> 8
        m[3] &= 0xFF
        m[4] &= 0xFF
        px = m[1] + m[2]
        # only the far edge is tested, per the flight's direction
        return px >= -32 if m[7] else px <= DISPLAY_WIDTH + 32
    if k == "voltbolt":
        if m[1] > 0:
            m[1] -= 1
        if m[1] == 0:
            env["rocks_alive"][0] -= 1
            return False
        return True
    fade_active = env["fade"][0] is not None and env["fade"][0].active
    if k == "count":
        if m[1] > 0:
            m[1] -= 1
            return True
        return False
    if k == "linear":
        # StartAnimLinearTranslation's `AnimTranslateLinear_WithFollowup`: the
        # call that finds data[0] empty only installs the callback stored in
        # data[6] (`SetCallbackToStoredInData6`), so the sprite is on screen
        # for that frame too and goes on the next call (M857: the ROM's own
        # needle dump shows data[0] = 0 for two frames).
        if m[1] > 0:
            m[1] -= 1
            return True
        if m[1] == 0:
            m[1] = -1
            return True
        return False
    if k == "crosschop":
        # [kind, phase, hold, left] — AnimCrossChopHand / …_Step
        # (battle_anim_fight.c:512-536).  Phase 0's swap call (data[0] empty)
        # parks the stored `AnimCrossChopHand_Step`, whose elevens hold the
        # sprite before it lays the eight-call flight across.
        if m[1] == 0:
            if m[3] > 0:
                m[3] -= 1
                return True
            if m[3] == 0:
                m[3] = -1
                m[1] = 1
                m[2] = 11
                return True
            return False
        if m[1] == 1:
            m[2] -= 1
            if m[2] == 0:
                m[3] = 8
                m[1] = 2
            return True
        if m[3] > 0:
            m[3] -= 1
            return True
        if m[3] == 0:
            m[3] = -1
            return True
        return False
    if k == "lunge":
        if m[2] > 0:
            m[2] -= 1
            a = anchor(env, m[6])
            if m[5]:
                a["y2"] += m[4]
            else:
                a["x2"] += m[4]
            return True
        if not m[7]:
            m[7] = True
            return True
        if not m[3]:
            m[3] = True
            m[2] = m[1]
            m[4] = -m[4]
            m[7] = False
            return True
        return False
    if k == "note":
        m[1] += m[3]
        m[2] += m[4]
        sx, sy = m[1] >> 4, m[2] >> 4
        return -16 <= sx <= DISPLAY_WIDTH + 16 and -16 <= sy <= DISPLAY_HEIGHT - 32
    if k == "fixed":
        m[2] += 1
        return m[2] < m[1]
    if k == "confetti":
        m[1] += 1
        return m[1] < 31
    if k == "rock":
        # [kind, base, acc, accel, hold, y2] — AnimRockTomb_Step: while the
        # accumulator is non-zero the call writes `y2 = base + acc` and then
        # steps it by the acceleration (which grows by one every call, so the
        # rock falls 3, 4, 5 … px a call and lands `args[1] + 11` below its
        # base), clamping it to 0 once it crosses; from then on the call only
        # counts the hold down.
        if m[2] != 0:
            m[5] = m[1] + m[2]
            m[2] += m[3]
            m[3] += 1
            if m[2] > 0:
                m[2] = 0
            return True
        m[4] -= 1
        return m[4] != 0
    if k == "voltorb":
        # [kind, state, gate, step, x] — AnimVoltTackleOrbSlide_Step, with the
        # creation frame's own call folded into the state `sprite_machine`
        # builds: case 0 counts 41 calls, case 1 slides and dies once
        # `(u16)(x + 80) > 400` (so a foe's orb, whose x runs negative, dies on
        # the wrap).
        state, gate, step, x = m[1], m[2], m[3], m[4]
        if state == 0:
            gate += 1
            if gate > 40:
                state = 1
            m[1], m[2] = state, gate
            return True
        x += step
        m[4] = x
        return ((x + 80) & 0xFFFF) <= 400
    if k == "sleepz":
        # [kind, rise, age, drift, acc] — AnimSleepLetterZ_Step: both offsets
        # are written from the state as it stands (C division truncates toward
        # zero), the drift and the rise accumulate, and the 61st call dies.
        rise, age, drift, acc = m[1], m[2], m[3], m[4]
        acc += drift * 2
        rise += age
        age += 1
        m[1], m[2], m[4] = rise, age, acc
        return age <= 60
    if k == "yawn":
        # [kind, age, flash, count, acc_x, acc_y, step_x, step_y] —
        # AnimYawnCloud_Step: the position walks its sixteenths-of-a-pixel
        # accumulators, `data[0]` counts the calls, and past 58 every second
        # call bumps the flash counter until the fourth one destroys.
        age, flash, count = m[1] + 1, m[2], m[3]
        m[4] += m[6]
        m[5] += m[7]
        if age > 58:
            flash += 1
            if flash > 1:
                flash = 0
                count += 1
                if count > 3:
                    return False
        m[1], m[2], m[3] = age, flash, count
        return True
    if k == "wishstar":
        # [kind, acc_x, acc_y, age, x2, y2, mirrored, x] — AnimWishStar_Step:
        # both accumulators step, the star drops a mini twinkling star every
        # third call (uncounted in gAnimVisualTaskCount, like the ROM's own
        # `CreateSpriteAndAnimate`), and `(u32)(x + x2 + 32) > 304` destroys.
        m[1] += 72
        m[2] += 16
        m[4] = (m[1] >> 4) if m[6] else -(m[1] >> 4)
        m[5] = (m[5] + (m[2] >> 8)) & 0xFFFF
        if m[5] >= 0x8000:
            m[5] -= 0x10000
        m[3] += 1
        if m[3] % 3 == 0:
            # `CreateSpriteAndAnimate` never counted them (fifth slot False).
            env.setdefault("spawned", []).append(
                [["ministar", 0, 0], "particle", 0,
                 "gMiniTwinklingStarSpriteTemplate", False])
        return ((m[7] + m[4] + 32) & 0xFFFFFFFF) <= DISPLAY_WIDTH + 64
    if k == "ministar":
        # [kind, age, blink] — AnimMiniTwinklingStar_Step: DestroySprite on the
        # 61st call (never DestroyAnimSprite: the starlet was never counted).
        m[1] += 1
        return m[1] <= 60
    if k == "fadebound":
        return fade_active
    if k == "cmplx":
        if m[1] > 0:
            m[1] -= 1
            return True
        if fade_active:
            return True
        if m[4]:
            return False
        if m[2] == 0:
            m[4] = True
        else:
            m[2] -= 1
            m[1] = m[3] & 255
        return True
    raise AssertionError(f"unknown sprite machine {k}")


def shake_step(sh):
    """One `_Step` call of the `AnimTask_ShakeMon` family; True while alive.

    Mon/Mon2 write on every `interval+1`th call and count those writes down
    from `repeats`; `AnimTask_ShakeMonInPlace` counts its shakes *up* to
    `args[3]` (src/battle_anim_mon_movement.c:115-137, :171-196, :226-249).
    """
    if sh["phase"] != 0:
        sh["phase"] -= 1
        return True
    sh["phase"] = sh["interval"]
    if sh["in_place"]:
        sh["count"] += 1
        return sh["count"] < sh["num"]
    sh["repeats"] -= 1
    return sh["repeats"] > 0


def bg3_shake_step(st):
    """One `AnimTask_ShakeBattleTerrain_Step` (battle_anim_normal.c:875-905);
    True while alive.  The tick walks `tTimer` down `tShakeDelay` times and the
    next call toggles both registers; the toggle that empties `tNumShakes` also
    restores them and destroys the task."""
    if st["timer"] != 0:
        st["timer"] -= 1
        return True
    st["timer"] = st["delay"]
    st["num"] -= 1
    return st["num"] != 0


def task_step(m, env):
    """One task run; returns False when DestroyAnimVisualTask fired."""
    fade = env["fade"]
    k = m[0]
    if k == "bg3shake":
        return bg3_shake_step(m[1])
    if k == "metal":
        m[1] += 1
        if m[1] == 64:
            env["gpu_wait"] = 2
        return m[1] < 96
    if k == "surf":
        m[1] += 1
        if m[1] == 134:
            # Clear BG1 and BG2 during the first Step2 callback.
            env["gpu_wait"] = 4
        return m[1] <= 134
    if k == "cure":
        if m[1] == 90:
            return False
        m[1] += 1
        if m[1] == 90:
            env["gpu_wait"] = 1
        return True
    if k == "hshake":
        sh = m[1]
        state, delay, timer = sh["hstate"], sh["delay"], sh["timer"]
        if state in (0, 1):
            delay += 1
            if delay > 1:
                delay = 0
                off = sh["init"] if state == 0 else sh["offset"]
                if sh["terrain"]:
                    sh["bg3_x"] = off if timer % 2 == 0 else -off
                else:
                    # SetBattlersXOffsetForShake: half, rounded up on the even
                    # writes, the plain half negated on the odd ones.
                    x = (off // 2) + (off % 2) if timer % 2 == 0 else -(off // 2)
                    for slot in ((0, 1) if sh["all"] else (sh["side"],)):
                        env["battlers"][slot]["x2"] = x
                timer += 1
                if (state == 0 and timer == sh["max"]) or (state == 1 and timer == 4):
                    timer = 0
                    sh["offset"] -= 1
                    if state == 0:
                        sh["hstate"] = 1
                    elif sh["offset"] == 0:
                        sh["hstate"] = 2
            sh["delay"], sh["timer"] = delay, timer
            return True
        if sh["terrain"]:
            sh["bg3_x"] = 0
        else:
            for slot in ((0, 1) if sh["all"] else (sh["side"],)):
                env["battlers"][slot]["x2"] = 0
        return False
    if k == "slide":
        a = anchor(env, m[1])
        a["x2"] += m[2]
        x = a["x"] + a["x2"]
        return -32 <= x <= DISPLAY_WIDTH + 32
    if k == "volt":
        # [kind, state, sign, gate, x3, x4, x5, x6]
        state, sign, gate, x3, x4, x5, x6 = m[1], m[2], m[3], m[4], m[5], m[6], m[7]
        if state == 1:
            gate += 1
            if gate > 0:
                gate = 0
                crossed, x3, x6 = create_volt_bolt(env, sign, x3, x4, x5, x6)
                if crossed:
                    state = 2
                else:
                    _crossed, x3, x6 = create_volt_bolt(env, sign, x3, x4, x5, x6)
        elif env["rocks_alive"][0] == 0:
            return False
        m[1], m[2], m[3], m[4], m[7] = state, sign, gate, x3, x6
        return True
    if k == "hwfade":
        f = env["hw_fade"][0]
        return f is not None and f.active
    if k == "eruption":
        # [kind, state, t1, t2, t3, squash]
        state, t1, t2, t3, squash = m[1], m[2], m[3], m[4], m[5]
        player = env["attacker_is_player"]
        if state == 0:
            squash_set(squash, 0x100, 0x100, 0xE0, 0x200, 32)
            state = 1
        if state == 1:
            t1 += 1
            if t1 > 1:
                t1 = 0
                t2 += 1
            if not player:
                t3 += 1
                if t3 > 4:
                    t3 = 0
                    anchor(env, 0)["y"] += 1
            if not squash_run(squash):
                t1 = t2 = t3 = 0
                state = 2
        elif state == 2:
            t1 += 1
            if t1 > 4:
                squash_set(squash, 0xE0, 0x200, 0x180, 0xC0 if player else 0xF0, 6)
                t1 = 0
                state = 3
        elif state == 3:
            if not squash_run(squash):
                state = 4
                spawn_eruption_rocks(env)
        elif state == 4:
            t1 += 1
            if t1 > 1:
                t1 = 0
                t2 += 1
            t3 += 1
            if t3 > 24:
                squash_set(squash, 0x180, 0xC0 if player else 0xF0, 0x100, 0x100, 8)
                t1 = t2 = t3 = 0
                state = 5
        elif state == 5:
            if not squash_run(squash):
                state = 6
        elif env["rocks_alive"][0] == 0:
            return False
        m[1], m[2], m[3], m[4] = state, t1, t2, t3
        return True
    if k == "shake":
        # The three shake tasks' `_Step` bodies (M1017): Mon/Mon2 count their
        # *writes* down from `repeats`, InPlace counts its shakes up to
        # `args[3]` and dies on the write that reaches it.  What the write
        # itself puts on the sprite differs by kind and lives in the port's
        # own offsets (`move_anim.rs`'s `ShakeMon`), not here.
        return shake_step(m[1])
    if k == "fixed":
        m[2] += 1
        return m[2] < m[1]
    if k == "calls":
        # A task whose life is a count of body calls rather than frames
        # (`AnimTask_TranslateMonElliptical`, M1022): one call a frame, and the
        # call that takes the count to 0 is the one that destroys it — what the
        # write itself puts on the sprite lives in the port's own offsets
        # (`move_anim.rs`'s `Elliptical`), not here.
        m[1] -= 1
        return m[1] > 0
    if k == "colorcycle":
        f = fade[0]
        if f is not None and f.active:
            return True
        if m[1] == 0:
            return False
        s, t = (m[4], m[3]) if m[2] else (m[3], m[4])
        if m[1] == 1:
            t = 0
        fade[0] = PaletteFade(m[5], s, t)
        m[2] = not m[2]
        m[1] -= 1
        return True
    raise AssertionError(f"unknown task machine {k}")


def sprite_machine(env, template, argv):
    """Sprite destroy-decision machine by decomp template callback
    (mirror of move_anim.rs sprite_machine)."""
    fade = env["fade"]

    def arg(i):
        return argv[i] if i < len(argv) else 0

    if template == "gRecycleSpriteTemplate":
        # Two 64-callback fades around a ten-callback hold, then destroy.
        return ["fixed", 64 + 10 + 64 + 1, 1]
    if template == "gTrickBagSpriteTemplate":
        y, speed, falling = arg(0), 20, 0
        while y <= 78:
            y += speed // 10
            speed += 3
            falling += 1
        landing = 1 + affine_total_frames(template, 1) + 1
        orbit = sum(t + 1 for t in (24, 4, 16, 2, 16, 2, 16, 2, 16, 16)) + 1
        return ["fixed", falling + 1 + landing + orbit + 21, 1]
    if template == "gSpitUpOrbSpriteTemplate":
        return ["fixed", arg(1) + 1, 0]
    if template == "gBatonPassPokeballSpriteTemplate":
        # Six scaling callbacks (cases 1 and 2 fall through), then six pixels up
        # per callback until the ball's center passes -32.
        y = pic_offset_y(env, 0, env["attacker_is_player"])
        return ["fixed", 6 + (y + 32) // 6 + 1, 1]
    if template == "gSwallowBlueOrbSpriteTemplate":
        y = anchor(env, 0)["y"] + arg(1) - pic_offset_y(env, 0, env["attacker_is_player"])
        velocity, callbacks = 0x900, 0
        while True:
            y -= velocity >> 8
            velocity -= 96
            callbacks += 1
            if y > 0:
                return ["fixed", callbacks, 0]
    if template in ("gBasicHitSplatSpriteTemplate", "gWaterHitSplatSpriteTemplate",
                    "gHandleInvertHitSplatSpriteTemplate", "gMonEdgeHitSplatSpriteTemplate",
                    "gRandomPosHitSplatSpriteTemplate", "gPersistHitSplatSpriteTemplate"):
        # AnimHitSplat*: the OAM matrix plays the template's affine table variant
        # (args[1] for AnimHitSplatRandom, which the init already drew, args[3]
        # for the rest, M870), the sprite stays up for the call that ends it and
        # the stored callback's own first call (RunStoredCallbackWhenAffineAnim
        # Ends), then `DestroyAnimSprite`.
        variant = arg(1) if template == "gRandomPosHitSplatSpriteTemplate" else arg(3)
        total = affine_total_frames(template, max(variant, 0))
        if total is None:
            total = 8
        total += 1 if template in ("gBasicHitSplatSpriteTemplate", "gWaterHitSplatSpriteTemplate") else 2
        if template == "gPersistHitSplatSpriteTemplate":
            # AnimHitSplatPersistent's own timer (args[4]) on top of that.
            total += max(arg(4), 0)
        return ["fixed", total, 0]
    if template == "gFlashingHitSplatSpriteTemplate":
        return ["fixed", 13, 0]
    if template == "gSimplePaletteBlendSpriteTemplate":
        # BeginNormalPaletteFade returns FALSE while one is up, and is a fresh
        # Begin once the previous walk is done (M875: the closing blend-back
        # used to be swallowed by the `is None` test).
        if fade[0] is None or not fade[0].active:
            fade[0] = PaletteFade(arg(1), arg(2), arg(3))
        return ["fadebound"]
    if template == "gComplexPaletteBlendSpriteTemplate":
        machine = ["cmplx", arg(1), arg(2), arg(1), False]
        env["new_callbacks"].append(machine)
        return machine
    if template == "gFlatterConfettiSpriteTemplate":
        return ["confetti", 0]
    if template in ("gFistFootSpriteTemplate", "gElectricitySpriteTemplate"):
        return ["count", arg(2)]
    if template in ("gSandAttackDirtSpriteTemplate", "gMudSlapMudSpriteTemplate",
                    "gTealAlertSpriteTemplate", "gWeatherBallDownSpriteTemplate"):
        m = ["count", arg(2)]
        # init chains the first step (counters only; it reads no live state)
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gEllipticalGustSpriteTemplate":
        # The initializer and the first AnimateSprites are two of its 71 calls.
        return ["fixed", 71 - 2, 0]
    if template == "gGustToTargetSpriteTemplate":
        # The affine END installs the translation callback. Its final call,
        # after all data[0] movement steps, destroys the sprite.
        return ["fixed", affine_total_frames(template, 0) + 1 + arg(4), 0]
    if template in ("gLinearStingerSpriteTemplate", "gWaterGunDropletSpriteTemplate", "gAssistPawprintSpriteTemplate"):
        # AnimTranslateStinger / AnimWaterGunDroplet hand their flight to
        # StartAnimLinearTranslation with data[0] = args[4]: the spawn frame's
        # chained call runs the first step, and the call that finds data[0]
        # empty only swaps the stored destroy in.
        m = ["linear", arg(4)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gWaterGunProjectileSpriteTemplate":
        # AnimThrowProjectile → TranslateAnimHorizontalArc: a plain countdown
        # of args[4], first step chained (`spawned`).
        m = ["count", arg(4)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gBlackSmokeSpriteTemplate":
        return ["count", arg(4)]
    if template in ("gFireSpreadSpriteTemplate", "gSlideMonToOffsetSpriteTemplate"):
        return ["count", arg(4)]
    if template == "gSlideMonToOriginalPosSpriteTemplate":
        # SlideMonToOriginalPos_Step's own `data[0] == 0` half clears the axes
        # and destroys the sprite on the *same* call, and the family's first
        # call is the creation frame's (M1031): the sprite is up for
        # `args[2] - 1` frames after the one it is made on.
        return ["count", max(arg(2), 1) - 1]
    if template in ("gHorizontalLungeSpriteTemplate", "gVerticalDipSpriteTemplate"):
        vertical = template == "gVerticalDipSpriteTemplate"
        vel = arg(1) if vertical or env["attacker_is_player"] else -arg(1)
        m = ["lunge", arg(0), arg(0), False, vel, vertical, arg(2) if vertical else 0, False]
        env["new_callbacks"].append(m)
        return m
    if template == "gWavyMusicNotesSpriteTemplate":
        # battle_anim_effects_1.c:5336-5383 — the note starts on the
        # attacker's anchor and flies at the target-derived velocity.
        from_a = anchor(env, 0)
        f = (from_a["x"],
             pic_offset_y(env, 0, env["attacker_is_player"]))
        t = (anchor(env, 1)["x"],
             pic_offset_y(env, 1, env["target_is_player"]))
        vx, vy = wavy_note_velocity(t[0] - f[0], t[1] - f[1], 40)
        return ["note", f[0] << 4, f[1] << 4, vx, vy]
    if template == "gThunderboltOrbSpriteTemplate":
        return ["count", max(0, arg(0) - 1)]
    if template == "gSparkElectricityFlashingSpriteTemplate":
        return ["count", max(0, arg(3) - 2)]
    if template == "gSparkElectricitySpriteTemplate":
        return ["count", max(0, arg(3) - 1)]
    if template == "gRazorLeafParticleSpriteTemplate":
        # The rise starts on the creation frame, followed by the callback
        # handoff and eighty live descent frames.
        return ["count", arg(2) + 80]
    if template == "gThunderWaveSpriteTemplate":
        # Both halves blink together and finish on the 51st callback.
        return ["count", 49]
    if template in ("gSwiftStarSpriteTemplate", "gRazorLeafCutterSpriteTemplate"):
        # AnimTranslateLinearSingleSineWave keeps renewing its flight, so the
        # bounds and the same-side blink determine the last visible callback.
        ax, tx = anchor(env, 0)["x"], anchor(env, 1)["x"]
        player, target_player = env["attacker_is_player"], env["target_is_player"]
        x = ax + (-arg(0) if ax > tx or ax == tx and not player else arg(0))
        y = pic_offset_y(env, 0, player) + arg(1)
        dest = (tx + (arg(2) if player else -arg(2)), pic_offset_y(env, 1, target_player) + arg(3))
        duration = max(arg(4), 1)
        def velocity(diff):
            return (((abs(diff) << 8) & 0xffff) // duration & ~1) | int(diff < 0)
        dx, dy = velocity(dest[0] - x), velocity(dest[1] - y)
        angle_step = 0x8000 // duration
        previous, blink = 0, 0
        for step in range(1, 2049):
            phase = step * angle_step & 0xffff
            angle = phase - 0x10000 if phase >= 0x8000 else phase
            sine = int(256 * math.sin((phase >> 8) * math.tau / 256))
            ox = ((step * dx & 0xffff) >> 8) * (-1 if dx & 1 else 1)
            oy = ((step * dy & 0xffff) >> 8) * (-1 if dy & 1 else 1) + (sine * arg(5) >> 8)
            if player == target_player and not blink and previous > 200 and angle < 56:
                blink = 1
            if blink:
                blink += 1
            if blink == 30 or not (-16 <= x+ox <= 256 and -16 <= y+oy <= 160):
                return ["count", max(0, step - 2)]
            previous = angle
        raise AssertionError(f"{template}: projectile remained on screen")
    if template == "gWebThreadSpriteTemplate":
        # AnimTranslateLinearWithSpeed: the countdown is |dx| << 8 / args[2],
        # one lower because the ROM runs the sprite's own callback on its
        # creation frame (M1036: STRING_SHOT's `gSprites` dump reads every
        # thread's in-use run as exactly 42 frames with `data[0]` 41 → 0).
        a, t = anchor(env, 0), anchor(env, 1)
        init_x = a["x"] - arg(0) if a["x"] > t["x"] else a["x"] + arg(0)
        return ["count", (abs(t["x"] - init_x) << 8) // max(arg(2), 1) - 1]
    if template == "gEyeSparkleSpriteTemplate":
        return ["fixed", 21, 0]
    if template == "gWaterBubbleSpriteTemplate":
        return ["fixed", 21, 0]
    if template == "gRockFragmentSpriteTemplate":
        return ["count", arg(4)]
    if template == "gLargeFlameScatterSpriteTemplate":
        return ["fixed", max(arg(2), 0), 0]
    if template == "gHornHitSpriteTemplate":
        return ["fixed", min(max(arg(2), 2), 0x7F), 0]
    if template == "gFlyingSandCrescentSpriteTemplate":
        leftward = arg(3) != 0 and not env["attacker_is_player"]
        return ["sand", 304 if leftward else -64, 0, 0, 0,
                -arg(1) if leftward else arg(1), arg(2), leftward]
    if template == "gVoltTackleBoltSpriteTemplate":
        # spawned by AnimTask_VoltTackleBolt, not by a script
        return ["fixed", 13, 0]
    if template == "gSpinningSparkleSpriteTemplate":
        return ["fixed", 16, 0]
    if template == "gSpecialScreenSparkleSpriteTemplate":
        return ["fixed", 21, 0]
    if template == "gMagentaHeartSpriteTemplate":
        return ["fixed", 60, 0]
    if template in ("gJumpKickSpriteTemplate", "gKarateChopSpriteTemplate"):
        # AnimSlideHandOrFootToTarget → AnimTravelDiagonally: a linear flight
        # of args[4] frames whose destination is the target's anchor (M870).
        # KARATE CHOP's template *is* that callback (battle_anim_fight.c:88-97);
        # only its args differ from the jump kick's (M1028).
        m = ["linear", arg(4)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gCrossChopHandSpriteTemplate":
        # AnimCrossChopHand / …_Step (battle_anim_fight.c:512-536): thirty
        # calls out to `x ∓ 20, y - 20` from the target, eleven held, then the
        # eight-call flight across (the second leg is `-2 * x2`, from where the
        # hand is to the mirror of its base).  The creation frame's chained
        # call is folded in, like the jump kick's.
        return ["crosschop", 0, 0, 29]
    if template == "gFistFootRandomPosSpriteTemplate":
        # AnimFistOrFootRandomPos_Step (battle_anim_fight.c:495-510): data[0]
        # counts args[1] callbacks down; the hit splat it makes at the same
        # spot runs the same countdown (and is not counted).  The creation
        # frame's own chained call is folded in, like the jump kick's.
        return ["count", max(arg(1) - 1, 0)]
    if template == "gSlidingKickSpriteTemplate":
        # AnimSlidingKick / `AnimSlidingKick_Step` (battle_anim_fight.c:547-577):
        # the foot slides *itself* args[2] px over args[3] calls and is destroyed
        # by the call that finds data[0] empty.  The creation frame carries the
        # walk's first call (`CreateSpriteAndAnimate` chains one `AnimateSprite`
        # after the init callback — the ROM's own dump has it at `x2 = 5` with
        # data[0] already 7 on the frame it is made, M1032 §1), so `args[3] - 1`
        # calls are left to step.
        return ["count", max(arg(3) - 1, 0)]
    if template in ("gPoisonPowderParticleSpriteTemplate",
                    "gSleepPowderParticleSpriteTemplate",
                    "gStunSporeParticleSpriteTemplate"):
        # AnimMovePowderParticle: args[2] frames of fall/wave, with the
        # creation frame's own call already counted (M874).
        return ["count", max(arg(2) - 1, 0)]
    if template == "gCrossImpactSpriteTemplate":
        # AnimCrossImpact hands the sprite to WaitAnimForDuration(args[3]).
        return ["count", arg(3)]
    if template == "gWeakFrustrationAngerMarkSpriteTemplate":
        # After 20 waits, the 17th falling step takes y2 from 64 to 72.
        return ["fixed", 37, 1]
    if template == "gGrantingStarsSpriteTemplate":
        # AnimGrantingStars (battle_anim_effects_1.c:4159-4171) →
        # TranslateSpriteLinearFixedPoint with data[0] = args[5]: the counter
        # is the whole lifetime (the call that finds it empty only installs
        # the stored destroy, so the sprite is up for args[5] + 2 calls — the
        # same count `["count", n]` reaches from the spawn frame, M894).
        return ["count", arg(5)]
    if template == "gSludgeProjectileSpriteTemplate":
        # AnimSludgeProjectile (battle_anim_poison.c:187-205) →
        # InitAnimArcTranslation + TranslateAnimHorizontalArc: args[2] calls of
        # flight, the first one chained on the creation frame (`spawned`, like
        # Water Gun's projectile) and the sprite gone on the call that finds
        # the counter empty.
        m = ["count", arg(2)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gVoltTackleOrbSlideSpriteTemplate":
        # AnimVoltTackleOrbSlide (:900-926): 41 calls of growth, then the
        # slide, whose x is the attacker's X_2 (+16 a call for the player,
        # -16 for a foe).
        start_x = anchor(env, 0)["x"]
        step = 16 if env["attacker_is_player"] else -16
        # The creation frame's own call is the first of the 41 growth calls.
        return ["voltorb", 0, 1, step, start_x]
    if template == "gSleepLetterZSpriteTemplate":
        # AnimSleepLetterZ_Step (:4262-4273) with the creation frame's own
        # call already folded in (its `data[0] += data[1]` still has data[1]
        # at 0, so only the drift accumulator moves).
        drift = 1 if env["attacker_is_player"] else -1
        return ["sleepz", 0, 1, drift, drift * 2]
    if template == "gYawnCloudSpriteTemplate":
        # AnimYawnCloud (:3459-3486) over InitYawnCloudPosition: 64 calls from
        # the attacker's coords to the target's — the spot Cmd_createsprite
        # planted the sprite on — then the flash.  The creation frame's own
        # call is already folded in (`data[0]` reads 1).
        dest_x = anchor(env, 1)["x"]
        dest_y = pic_offset_y(env, 1, env["target_is_player"])
        start_x = anchor(env, 0)["x"]
        start_y = pic_offset_y(env, 0, env["attacker_is_player"])
        return ["yawn", 1, 0, 0,
                (start_x << 4), (start_y << 4),
                ((dest_x - start_x) << 4) // 64, ((dest_y - start_y) << 4) // 64]
    if template == "gWishStarSpriteTemplate":
        # AnimWishStar (:2077-2113): the star enters at the edge opposite the
        # attacker and flies by `data[0] += 72` (x2) and `data[1] += 16` (y2),
        # dying once `x + x2 + 32` leaves the u32 screen test.  The creation
        # frame's own call is folded in (`age` reads 1).
        mirrored = not env["attacker_is_player"]
        x = -16 if mirrored else DISPLAY_WIDTH + 16
        return ["wishstar", 72, 16, 1,
                (72 >> 4) if mirrored else -(72 >> 4), 0, mirrored, x]
    if template == "gStringWrapSpriteTemplate":
        # AnimStringWrap_Step: `++data[1] == 51` destroys — and the creation
        # frame carries a callback call of its own (`data[1]` is already 1 when
        # the sprite appears, M874), so 49 of the *stepped* calls are left.
        return ["count", 49]
    if template == "gNeedleArmSpikeSpriteTemplate":
        return ["count", arg(4)]
    if template == "gSmallBubblePairSpriteTemplate":
        return ["count", arg(2)]
    if template == "gSparklingStarsSpriteTemplate":
        return ["count", arg(5)]
    if template == "gBreathPuffSpriteTemplate":
        return ["count", 52]
    if template == "gEruptionFallingRockSpriteTemplate":
        # Delay, 8 pixels per fall callback, then 17 callbacks at the floor.
        fall = max(1, (arg(3) - arg(1) + 7) // 8)
        return ["fixed", arg(2) + fall + 17, 1]
    if template == "gEruptionLaunchRockSpriteTemplate":
        # spawned by AnimTask_EruptionLaunchRocks, not by a script
        return ["fixed", DEFAULT_SPRITE_LIFETIME, 0]
    if template == "gRedHeartBurstSpriteTemplate":
        return ["fixed", 41, 0]
    if template in ("gHealingBlueStarSpriteTemplate", "gExplosionSpriteTemplate"):
        # AnimSpriteOnMonPos destroys on the callback after the image reaches
        # END. AnimateSprites has already run once on the command frame.
        duration = sum(frame["dur"] for frame in SPRITE_TABLE[template]["variants"][0])
        return ["fixed", duration + 1, 1]
    if template == "gScratchSpriteTemplate":
        return ["fixed", 20, 0]
    if template == "gCuttingSliceSpriteTemplate":
        # 20 motion callbacks, three countdowns, a callback swap, then destruction.
        return ["fixed", 25, 1]
    if template == "gToxicBubbleSpriteTemplate":
        return ["fixed", 21, 0]
    if template == "gOctazookaSmokeSpriteTemplate":
        return ["fixed", 16, 0]
    if template == "gBellSpriteTemplate":
        return ["fixed", 106, 0]
    if template == "gOpeningEyeSpriteTemplate":
        return ["fixed", 89, 0]
    if template == "gEclipsingOrbSpriteTemplate":
        return ["fixed", 43, 0]
    if template in ("gIceCrystalHitLargeSpriteTemplate", "gIceCrystalHitSmallSpriteTemplate",
                    "gAngerMarkSpriteTemplate"):
        return ["fixed", 17, 0]
    if template == "gPoisonBubbleSpriteTemplate":
        return ["fixed", 21, 0]
    if template in ("gLusterPurgeCircleSpriteTemplate", "gPsychUpSpiralSpriteTemplate"):
        return ["fixed", 121, 0]
    if template in ("gThinRingExpandingSpriteTemplate", "gThinRingShrinkingSpriteTemplate"):
        # AnimSpriteOnMonPos observes the end of the default 30-step affine
        # sequence on the following callback. END_ALT(1) sets the ended flag.
        return ["fixed", 31, 0]
    if template == "gBowMonSpriteTemplate":
        # AnimBowMon: args[0] picks the phase chain (Step1 6 linear + 4
        # rotation, Step2 4 linear, Step3 9 + 3 rotation, else Step4 now).
        return ["fixed", {0: 13, 1: 7, 2: 13}.get(arg(0), 1), 0]
    if template == "gAbsorptionOrbSpriteTemplate":
        return ["count", arg(3)]
    if template == "gSlideMonToOffsetAndBackSpriteTemplate":
        # InitSpriteDataForLinearTranslation + TranslateSpriteLinearByIdFixedPoint
        # (battle_anim_mons.c:553-554, :977-987): `data[0] = args[4]` frames of
        # travel, then the call that finds it empty installs the stored callback
        # (`SetCallbackToStoredInData6`) and the one after that runs it — the
        # battler's snap back — before the sprite goes.  The first of the calls
        # is the creation frame's own (M1031), which is why the count the Rust
        # side carries into its `["count", n]` is the same `args[4]` the
        # `...ToOffset` entry above uses.
        return ["count", max(arg(4), 1)]
    if template == "gRockTombRockSpriteTemplate":
        # AnimRockTomb / _Step (battle_anim_rock.c:715-744): the parabola's
        # base is args[1] (`data[2]`), the launch speed args[2] (`data[3]`
        # starts at its negation), the acceleration 3 (`data[0]`) and args[3]
        # the landed rock's hold (`data[1]`).  The creation frame's chained
        # call already runs the first step, so the state starts one call in.
        base = arg(1)
        acc = -arg(2)
        y2 = base + acc
        acc += 3
        if acc > 0:
            acc = 0
        return ["rock", base, acc, 4, arg(3), y2]
    if template == "gRedXSpriteTemplate":
        # AnimRedX / _Step (battle_anim_psychic.c:781-800, M1051): data[0] =
        # args[1] is the call the X dies on, data[1] counts the calls, and the
        # blink (`invisible = data[1] & 1` over the last ten) does not change
        # the lifetime.  The state starts one call in, the way the Rust side's
        # `sprite_machine` seeds `red_x_step`: the sprite is *drawn* on the
        # frame the script creates it (this model's `tick_tasks` runs before
        # `exec_one`, so its own first step would land a frame late) — ROCK
        # TOMB's total went 162 → 173, the ROM's own 173.
        return ["redx", arg(1), 1]
    return ["fixed", sprite_lifetime(template), 0]


def task_machine(env, name, argv):
    """Visual-task machine by decomp task function (mirror of
    move_anim.rs cmd_createvisualtask). Returns (machine, lifetime)."""
    fade = env["fade"]
    attacker_is_player = env["attacker_is_player"]

    def arg(i):
        return argv[i] if i < len(argv) else 0

    if name == "AnimTask_SlideOffScreen":
        # battle_anim_mon_movement.c:626-672; the partner cases need a
        # visible partner (a single battle has none), so nothing queues.
        if arg(0) not in (0, 1):
            return (None, 0)
        speed = -arg(1) if env["target_is_player"] else arg(1)
        return (["slide", arg(0), speed], 0)
    if name == "AnimTask_AttackerStretchAndDisappear":
        return (["fixed", 9, 0], 9)
    # RunAffineAnimFromTaskData spends a callback on each FRAME delta, each
    # LOOP (including its final pass), and the terminating END. Main already
    # ran the first delta in the creation frame's RunTasks.
    affine = {
        "AnimTask_DefenseCurlDeformMon": ((8, 8), 2),
        "AnimTask_StrongFrustrationGrowAndShrink": ((7, 7), 2),
        "AnimTask_StockpileDeformMon": ((12, 12, 12), 1),
        "AnimTask_SpitUpDeformMon": ((20, 20, 6, 3, 15, 13), 0),
        "AnimTask_SwallowDeformMon": ((20, 20, 6, 20, 20), 0),
        "AnimTask_GrowAndShrink": ((12, 24, 12), 0),
        "AnimTask_StretchAttackerUp": ((10, 10), 0),
        "AnimTask_StretchTargetUp": ((10, 10), 0),
    }
    if name in affine:
        durations, repeats = affine[name]
        total = (sum(durations) + bool(repeats)) * (repeats + 1) + 1
        return (["fixed", total, 1], total)
    if name == "AnimTask_SlackOffSquish":
        return (["fixed", 57, 0], 57)
    if name == "AnimTask_ShakeAndSinkMon":
        total = max(arg(4), 1) - 1
        return (["fixed", total, 0], total)
    if name == "AnimTask_AttackerFadeFromInvisible":
        total = 16 * (max(arg(0), 0) + 1)
        return (["fixed", total, 0], total)
    if name == "AnimTask_HardwarePaletteFade":
        # BeginHardwarePaletteFade(args[0..5]); only delay/y/targetY drive
        # the task's own lifetime.
        if env["hw_fade"][0] is None or not env["hw_fade"][0].active:
            env["hw_fade"][0] = HwFade(arg(1), arg(2), arg(3))
        return (["hwfade"], 0)
    if name == "AnimTask_VoltTackleBolt":
        # battle_anim_electric.c:985-1010 (case 0) then the pair-a-frame loop.
        sign0 = 1 if env["attacker_is_player"] else -1
        a, t = anchor(env, 0), anchor(env, 1)
        n = arg(0)
        if n == 0:
            x3, x4 = a["x"], sign0 * 128 + 120
            x5 = pic_offset_y(env, 0, env["attacker_is_player"])
        elif n == 4:
            x3, x4 = 120 - sign0 * 128, t["x"] - sign0 * 32
            x5 = pic_offset_y(env, 1, env["target_is_player"])
        else:
            if n & 1:
                x3, x4 = 256, -16
            else:
                x3, x4 = -16, 256
            if sign0 == 1:
                x5 = 80 - n * 10
            else:
                x5 = n * 10 + 40
                x3, x4 = x4, x3
        sign = 1 if x3 < x4 else -1
        return (["volt", 1, sign, 0, x3, x4, x5, 0 if sign == 1 else 3], 0)
    if name == "AnimTask_EruptionLaunchRocks":
        # battle_anim_fire.c:754-875: squash chain, then wait the rocks out.
        squash = {"left": 0, "x": 0, "y": 0, "dx": 0, "dy": 0, "xe": 0, "ye": 0}
        return (["eruption", 0, 0, 0, 0, squash], 0)

    # the animations' own cries (src/battle_anim_sound_tasks.c): the task
    # stands in for the cry player, so it holds the anim for its duration.
    if name in ("SoundTask_PlaySE1WithPanning", "SoundTask_PlaySE2WithPanning"):
        return (None, 0)
    if name in ("AnimTask_GetReturnPowerLevel", "AnimTask_GetFrustrationPowerLevel"):
        friendship = env.get("friendship", 0)
        limits = (60, 91, 200) if name == "AnimTask_GetReturnPowerLevel" else (30, 100, 200)
        return (["query", sum(friendship > limit for limit in limits)], 0)
    if name == "AnimTask_TraceMonBlended":
        # The first clone is made in the initial RunTasks pass. Future clones
        # are interval+1 callbacks apart; AnimateSprites frees the last one
        # on the callback after its life counter reaches zero.
        total = (arg(3) - 1) * (arg(1) + 1) + arg(2) + 1 if arg(3) else 0
        return (["fixed", total, 0] if total else None, total)
    if name == "SoundTask_PlayCryHighPitch":
        _CRY_SEEN[0] = True
        return (["fixed", 1, 0], 1)
    if name in ("SoundTask_PlayDoubleCry", "SoundTask_PlayCryWithEcho"):
        _CRY_SEEN[0] = True
        return (["fixed", CRY_HOLD_FRAMES, 0], CRY_HOLD_FRAMES)
    if name == "SoundTask_WaitForCry":
        total = CRY_HOLD_FRAMES if _CRY_SEEN[0] else 2
        return (["fixed", total, 0], total)
    if name == "AnimTask_AnimateGustTornadoPalette":
        total = (arg(1) - 1) & 0xFFFF
        return (["fixed", total, 0], total)
    if name == "AnimTask_HorizontalShake":
        # AnimTask_HorizontalShake (battle_anim_ground.c:555-640): args[0] picks
        # the target — 5 the terrain, 4 every visible battler, 0-3 one battler
        # (2/3 are the partner ids `GetAnimBattlerSpriteId` cannot resolve in a
        # single battle, and the ROM destroys the task right there) — args[1]
        # the amplitude (`args[1] + 3`, or `gAnimMovePower / 10 + 3` when 0) and
        # args[2] the opening phase's length.
        kind = arg(0)
        if kind not in (0, 1, 4, 5):
            return (["fixed", 1, 0], 1)
        amp = arg(1) + 3 if arg(1) != 0 else (env["move_power"] // 10) + 3
        max_time = max(arg(2), 0)
        sh = {
            "hstate": 0, "delay": 1, "timer": 0,
            "offset": amp, "init": amp, "max": max_time,
            "terrain": kind == 5, "all": kind == 4,
            "side": 0 if kind == 0 else 1,
        }
        return (["hshake", sh], 2 * max_time + 8 * max(amp - 1, 0) + 1)
    if name == "AnimTask_Splash":
        # battle_anim_effects_2.c:2161-2232 (M1020): `[animBattler, hops]`.  A
        # hop is the affine animation's three eight-frame commands, case 2's
        # twelve `-2` writes and its bare switch, and case 3's eight frames
        # plus the `END` — 38 body calls, the first of them on the creation
        # frame (`move_anim.rs`'s `SplashMon` runs that one itself), so what is
        # queued is 38*hops - 1 further frames.  A zero hop count destroys the
        # task inside its own init.
        hops = max(arg(1), 0)
        if hops == 0:
            return (None, 0)
        return (["fixed", 38 * hops - 1, 0], 38 * hops - 1)
    if name == "AnimTask_SmokescreenImpact":
        # battle_anim_effects_3.c:1199-1207 (M1020): the init spawns the
        # four-quadrant puff on the target and destroys the task in the same
        # callback, so nothing is queued — and the quadrants are not in
        # `gAnimVisualTaskCount` either (the ROM makes them with
        # `CreateSprite`), so no `waitforvisualfinish` ever waits on them.
        return (None, 0)
    if name.startswith("AnimTask_ShakeMon"):
        in_place = name == "AnimTask_ShakeMonInPlace"
        interval = max(arg(4), 0)
        if in_place:
            sh = {"in_place": True, "count": 0, "num": max(arg(3), 0),
                  "interval": interval, "phase": 0}
        else:
            sh = {"in_place": False, "repeats": max(arg(3), 0),
                  "interval": interval, "phase": interval}
        # the immediate func(taskId) call the decomp's init ends with (`Cmd_
        # createvisualtask` runs the frame's own callback pass once more on top
        # of it — `createvisualtask` below)
        shake_step(sh)
        if in_place:
            return (["shake", sh], sh["num"] * (interval + 1) + 1)
        return (["shake", sh], 2 + sh["repeats"] * (interval + 1))
    if name.startswith("AnimTask_BlendColorCycle"):
        cycles = max(arg(2), 0)
        if fade[0] is None or not fade[0].active:
            fade[0] = PaletteFade(arg(1), 0, arg(4))
        return (["colorcycle", max(cycles - 1, 0), True, arg(3), arg(4), arg(1)], 0)
    if name in ("AnimTask_BlendBattleAnimPal", "AnimTask_BlendBattleAnimPalExclude",
                "AnimTask_BlendParticle"):
        # All three inits funnel into StartBlendAnimSpriteColor, which reads
        # args[1..4] as delay/start/end/colour for AnimTask_BlendSpriteColor_Step2.
        delay = max(arg(1), 0)
        steps = max(abs(arg(3) - arg(2)), 0)
        total = max(arg(1), 0) + steps * (delay + 1)
        if name == "AnimTask_BlendBattleAnimPal":
            total = max(0, total - 1)  # RunTasks follows the chained init in the creation frame.
        return (["fixed", total, 0], total)
    if name == "AnimTask_MetallicShine":
        return (["metal", 1], 96)
    if name == "AnimTask_ShakeTargetBasedOnMovePowerOrDmg":
        per = max(arg(1), 0) + 1
        total = max(arg(2), 0) * per
        return (["fixed", total, 0], total)
    if name == "AnimTask_ShakeTargetInPattern":
        total = max(arg(0), 0)
        return (["fixed", total, 0], total)
    if name == "AnimTask_DeepInhale":
        return (["fixed", 65, 0], 65)
    if name == "AnimTask_WindUpLunge":
        total = max(arg(3), 0) + max(arg(4), 0) + max(arg(6), 0)
        return (["fixed", total, 0], total)
    if name == "AnimTask_PainSplitMovement":
        return (["fixed", 14, 0], 14)
    if name == "AnimTask_CreateSurfWave":
        return (["surf", 0], 139)
    if name == "AnimTask_StatusClearedEffect":
        return (["cure", 1], 90)
    if name == "AnimTask_MoveSeismicTossBg":
        return (["fixed", 121, 0], 121)
    if name == "AnimTask_ScaleMonAndRestore":
        steps = max(arg(2), 0)
        return (["fixed", 2 * steps + 1, 0], 2 * steps + 1)
    if name == "AnimTask_SwayMon":
        speed = max(arg(2), 1)
        cycles = max(arg(3), 0)
        total = cycles * 32768 // speed + 1
        return (["fixed", total, 0], total)
    if name == "AnimTask_RotateMonSpriteToSide":
        # battle_anim_mon_movement.c:778-804 (M1030): the *same* `_Step` body as
        # `AnimTask_RotateMonToSideAndRestore` above, behind the sprite-to-side
        # init (`data[7]` = the named battler's side rather than a constant,
        # which only decides the sign the walk is mirrored by and whether the y
        # compensation is written).  The call schedule is therefore its twin's:
        # the init does not call the body, the creation frame's own `RunTasks`
        # pass runs it once (`createvisualtask` below), and every call after
        # that is one frame — `frames` of them a leg, mode 2 playing two legs
        # and resetting the sprite on the last call.  What the walk puts on the
        # battler sprite lives in the port's own state (`move_anim.rs`'s
        # `RotateMonToSide`), not here, so the differential only sees the calls.
        legs = 2 if arg(3) == 2 else 1
        calls = max(arg(0), 1) * legs
        return (["calls", calls], max(calls - 1, 0))
    if name.startswith("AnimTask_TranslateMonElliptical"):
        # battle_anim_mon_movement.c:330-380 (M1022): the body writes the
        # sprite's x2 *and* y2 (the port's `move_anim.rs`'s `Elliptical`) and
        # destroys the task on the same call as the lap's last write.  All the
        # differential sees is the call count: `laps` trips round a 256-unit
        # wheel `2^min(args[4], 5)` units a call, of which the init's own
        # `func(taskId)` is the first and the creation frame's `RunTasks` pass
        # the second (`createvisualtask` below), so `calls - 2` frames are
        # queued.  A lap of 0 destroys the task inside its own init.
        period = 1 << max(0, min(arg(4), 5))
        laps = max(arg(3), 0)
        calls = laps * max(256 // period, 1)
        if calls <= 1:
            return (None, 0)
        return (["calls", calls - 1], calls - 2)
    if name == "AnimTask_ShakeBattleTerrain":
        # battle_anim_normal.c:863-905 (M1027): ROCK_TOMB/BLAST_BURN/
        # HYPER_VOICE's terrain-only shake.  `[xOffset, yOffset, numShakes,
        # shakeDelay]` go straight into `gBattle_BG3_X`/`gBattle_BG3_Y`, and the
        # init then calls its own body once (`func(taskId)` at the end of it) —
        # the frame's `RunTasks` pass runs the second (`createvisualtask`
        # below), which is the one that toggles.  A toggle every `shakeDelay+1`
        # calls; the toggle that empties `numShakes` puts both registers back
        # to 0 and destroys the task.  What the two registers hold is the
        # port's own business (`move_anim.rs`'s `ShakeBattleTerrain`), so the
        # differential only sees the call count.
        num = max(arg(2), 0)
        st = {"num": num, "timer": max(arg(3), 0), "delay": max(arg(3), 0)}
        bg3_shake_step(st)  # the init's own `func(taskId)` call
        return (["bg3shake", st], max(num - 1, 0) * (max(arg(3), 0) + 1))
    if name == "AnimTask_RotateMonToSideAndRestore":
        # battle_anim_mon_movement.c:812-860 (M1027): PECK's tilt.  `[frames,
        # rotation, animBattler, mode]`; the init does not call the body, but
        # the creation frame's `RunTasks` pass runs it (`createvisualtask`
        # below), and every call after that is one frame — `frames` of them a
        # leg, mode 2 playing two legs and resetting the sprite on the last
        # call.  The rotation itself lives in the port's offsets.
        legs = 2 if arg(3) == 2 else 1
        frames = max(arg(0), 0)
        return (["calls", frames * legs], max(frames * legs - 1, 0))
    if name == "AnimTask_ElectricBolt":
        # battle_anim_electric.c:662-744 (M1027): THUNDER_SHOCK/THUNDER_WAVE/
        # THUNDER_BOLT's falling bolt.  `data[10]` walks 0..10, one call a
        # frame (`data[10] == 10` is the call that destroys the task), so
        # eleven calls in all — the first of them the creation frame's own
        # `RunTasks` pass, exactly what the `calls` machine counts down.  The
        # five segment sprites it makes on the even states are `CreateSprite`s
        # and never count.
        return (["calls", 11], 10)
    if name == "AnimTask_CreateSpotlight":
        # battle_anim_effects_3.c:1653-1682 (M1027): ENCORE/FLATTER's
        # spotlight sets WININ and window 1's own ranges and destroys the task
        # in the same callback — nothing is queued, the same shape as
        # `AnimTask_RemoveSpotlight` right below.
        return (None, 0)
    if name == "AnimTask_BlendMonInAndOut":
        if arg(0) not in (0, 1):
            return (None, 0)
        total = 2 * arg(2) * max(arg(3), 1) * arg(4)
        return (["fixed", total, 1], total)
    if name in ("AnimTask_SetPsychicBackground", "AnimTask_StartSlidingBg",
                "AnimTask_SetGrayscaleOrOriginalPal", "AnimTask_MusicNotesRainbowBlend",
                "AnimTask_MusicNotesClearRainbowBlend", "AnimTask_RemoveSpotlight",
                "AnimTask_SetAllNonAttackersInvisiblity", "AnimTask_CopyPalUnfadedFromBackup",
                "AnimTask_InvertScreenColor", "AnimTask_AllocBackupPalBuffer",
                "AnimTask_FreeBackupPalBuffer", "AnimTask_FreeMusicNotesPals"):
        return (None, 0)  # self-destroying: never queued
    if name in ("AnimTask_IsFuryCutterHitRight", "AnimTask_GetFuryCutterHitCount"):
        count = env.get("fury_cutter_count", 0)
        return (["query", count & 1 if name == "AnimTask_IsFuryCutterHitRight" else count], 0)
    if name == "AnimTask_IsPowerOver99":
        # `AnimTask_IsPowerOver99` (battle_anim_ground.c:713-717, M892): the
        # one-frame query MAGNITUDE's script opens with.  It writes
        # `gBattleAnimArgs[15] = gAnimMovePower > 99` — not the `ARG_RET_ID`
        # slot the jumprettrue family reads — and destroys itself in the same
        # callback, so the `waitforvisualfinish` right after it costs nothing
        # and `jumpargeq 15, …` picks MagnitudeRegular / MagnitudeIntense.
        power = env.get("move_power", 0)
        return (["query_arg", 15, 1 if power > 99 else 0], 0)
    if name in ("AnimTask_IsTargetPlayerSide", "AnimTask_GetAttackerSide",
                "AnimTask_IsContest", "AnimTask_IsTargetSameSide"):
        # writes gBattleAnimArgs[7] for the jumpret gates right after
        if name == "AnimTask_GetAttackerSide":
            ret = 1 if attacker_is_player else 0
        elif name == "AnimTask_IsTargetPlayerSide":
            ret = 0  # single-battle default: target is the foe
        else:
            ret = 0  # not a contest / opposite sides
        return (["query", ret], 0)
    return (["fixed", DEFAULT_SPRITE_LIFETIME, 0], DEFAULT_SPRITE_LIFETIME)


class PyInterpreter:
    """Independent re-computation of the move_anim.rs scheduling math."""

    def __init__(self, labels, label_order=None):
        self.labels = labels
        self.label_order = label_order or list(labels)

    def run(self, entry, attacker_is_player=True, turn=0, max_frames=2000):
        _CRY_SEEN[0] = False
        entry_name = entry
        stream = self.labels[entry]
        pc = 0
        stack = []  # (entry_name, pc)
        wait = 0
        callback = "run"
        active = True
        frame = 0
        sprites = []       # [machine, kind, side, template]
        visual_tasks = []  # [machine, lifetime_estimate]
        sound_tasks = []   # dicts: {next, interval, remaining}
        sfx = []
        deferred = [0, 0, 0]  # M1035: the tick's callback deaths (see gate_view)
        se_until = [0, 0]  # M876: gMPlayInfo_SE1/SE2, the frame each runs out
        se_wait = 0        # sSoundAnimFramesToWait
        mon_bg = [False]   # sMonAnimTaskIdArray[0]: the monbg copy is live
        clear_mon_bg = [None]  # Task_ClearMonBg's own data[1] run counter
        cur_tag = 0
        bargs = [0] * 16   # gBattleAnimArgs
        fade = [None]      # gPaletteFade singleton
        bg_fade = [None]   # Task_FadeToBg {out_done, in_done}
        # M572 anchor model: [player, enemy] battler sprites; in this
        # single-battle harness the script's target is always the enemy.
        env = {
            "fade": fade,
            # `gAnimMovePower`: the label's move (see `MOVE_POWER`).
            "move_power": MOVE_POWER.get(entry.removeprefix("Move_"), 0),
            "battlers": new_battlers(),
            "attacker_is_player": attacker_is_player,
            "target_is_player": not attacker_is_player,
            "atk": 0 if attacker_is_player else 1,
            "tgt": 1 if attacker_is_player else 0,
            "rocks_alive": [0],
            "hw_fade": [None],
            "new_callbacks": [],
        }

        def jump(name):
            nonlocal entry_name, stream, pc, active
            if name in self.labels:
                entry_name = name
                stream = self.labels[name]
                pc = 0
            else:
                active = False

        def play_se(song, at):
            nonlocal se_until
            info = SE_TABLE.get(int(song))
            if info is None:
                return
            player, frames, loops = info
            if player not in (1, 2):
                return
            se_until[player - 1] = at + (SE_NEVER_ENDS if loops else frames)

        def se_wait_step(tasks_done):
            nonlocal se_wait, se_until
            if not tasks_done:
                se_wait = 0
                return True
            if any(u > frame for u in se_until):
                se_wait += 1
                if se_wait <= SE_HALT_FRAMES:
                    return True
                se_until = [0, 0]
            se_wait = 0
            return False

        def tick_tasks():
            nonlocal sprites, visual_tasks, sound_tasks, sfx
            # Task_ClearMonBg (src/battle_anim.c:792-813, M1023): the run
            # counter climbs and the copy's own task is released on the third.
            if clear_mon_bg[0] is not None and frame - clear_mon_bg[0] == CLEAR_MON_BG_RUNS:
                mon_bg[0] = False
            if env["hw_fade"][0] is not None:
                env["hw_fade"][0].tick()
            keep = []
            for s in sprites:
                if sprite_step(s[0], env):
                    keep.append(s)
                elif s[4]:
                    # DestroyAnimSprite's gAnimVisualTaskCount-- (M1035): the
                    # script's own gates only see it on the *next* frame.
                    deferred[0] += 1
            sprites = keep
            if fade[0] is not None:
                fade[0].update()
            keep = []
            for t in visual_tasks:
                if task_step(t[0], env):
                    keep.append(t)
                else:
                    deferred[1] += 1
            visual_tasks = keep
            # sprites a task created this frame first step next frame
            sprites.extend(env.pop("spawned", []))
        def tick_sound_tasks():
            nonlocal sound_tasks
            for st in sound_tasks:
                if st.get("slide") and frame <= env.get("pan_block_through", 0):
                    continue
                if st["ticks"]:
                    st["ticks"] -= 1
                elif st["remaining"] > 0:
                    if not st.get("slide"):
                        sfx.append((frame, st["song"], st["pan"]))
                        play_se(st["song"], frame)
                    st["remaining"] -= 1
                    st["ticks"] = st["wait"]
            sound_tasks = [s for s in sound_tasks if s["remaining"] > 0]

        def gate_view():
            """The counters the script's own gates read this frame (M1035):
            the live ones plus the deaths the frame's callbacks have already
            applied — the ROM runs the script in `callback1`, before
            `AnimateSprites`/`RunTasks` in `callback2`."""
            return (len(visual_tasks) + deferred[1],
                    sum(1 for s in sprites if s[4]) + deferred[0],
                    len(sound_tasks))

        electric_sprites = 0
        def exec_one():
            nonlocal electric_sprites
            nonlocal pc, wait, callback, active, cur_tag, entry_name, stream, se_wait, se_until
            if pc >= len(stream):
                # linear script memory: fall through to the next label
                idx = self.label_order.index(entry_name) if entry_name in self.label_order else -1
                nxt = self.label_order[idx + 1] if 0 <= idx < len(self.label_order) - 1 else None
                if nxt is not None and nxt in self.labels:
                    entry_name = nxt
                    stream = self.labels[nxt]
                    pc = 0
                else:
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
                # stream layout (asm/macros/battle_anim_script.inc):
                # [op, template, anim_battler, subpriority_offset, a0, ...]
                template = args[0]
                if template in ("gThunderboltOrbSpriteTemplate", "gSparkElectricityFlashingSpriteTemplate"):
                    electric_sprites += 1
                side = num(args[1])
                argv = [num(v) for v in args[3:]]
                machine = sprite_machine(env, template, argv)
                # The fifth slot is `gAnimVisualTaskCount`'s own half: a sprite
                # `Cmd_createsprite` made counts, one a callback or task made
                # with `CreateSpriteAndAnimate` never does (M894's mini
                # twinkling stars, the eruption rocks and the volt bolts).
                sprites.append([machine, sprite_kind(template), side, template, True])
                for i, v in enumerate(argv[:16]):
                    bargs[i] = v
                pc += 1
            elif op == "createvisualtask":
                name = args[0]
                if name in ("AnimTask_MetallicShine", "AnimTask_StatusClearedEffect", "AnimTask_CreateSurfWave"):
                    if not env.pop("window_loaded", False):
                        # Two VBlanks pass within the initializer before
                        # Cmd_createvisualtask increments its visual count.
                        env.update(window_loaded=True, gpu_wait=1, pan_block_through=frame+2)
                        return
                if name == "AnimTask_CreateSurfWave":
                    env["wave_tail"] = frame + 1
                argv = [num(v) for v in args[2:]]
                if name in ("SoundTask_PlaySE1WithPanning", "SoundTask_PlaySE2WithPanning"):
                    sfx.append((frame, argv[0], argv[1]))
                    play_se(argv[0], frame)
                machine, _life = task_machine(env, name, argv)
                if machine is not None and machine[0] == "query":
                    bargs[7] = machine[1]
                elif machine is not None and machine[0] == "query_arg":
                    # A query that writes its own argument slot instead of
                    # `ARG_RET_ID` (M892's `AnimTask_IsPowerOver99` -> args[15]).
                    bargs[machine[1]] = machine[2]
                elif machine is not None:
                    if machine[0] in ("shake", "calls", "bg3shake", "eruption"):
                        # The frame's own callback pass runs the task once more,
                        # so the body runs *twice* on the frame it was created
                        # (M1017 for the shake family, M1022 for the ellipse:
                        # the port's `MoveAnim::tick` runs the script first, its
                        # tasks after, like `AgbMain`'s own order) — and a task
                        # this second call destroys is never alive.  For the
                        # tasks whose init does *not* call the body
                        # (`AnimTask_RotateMonToSideAndRestore`, M1027) this
                        # single call is the first one, not the second: the
                        # `calls` machine carries the whole count.
                        if task_step(machine, env):
                            visual_tasks.append([machine, 0])
                    else:
                        visual_tasks.append([machine, 0])
                pc += 1
            elif op == "delay":
                n = args[0]
                wait = -1 if n == 0 else n
                callback = "wait"
                pc += 1
            elif op == "waitforvisualfinish":
                counts = gate_view()
                if counts[0] == 0 and counts[1] == 0:
                    pc += 1
                    wait = 0
                else:
                    wait = 1
            elif op == "waitbgfadeout":
                b = bg_fade[0]
                if b is None or frame >= b["out_done"]:
                    pc += 1
                    wait = 0
                else:
                    wait = 1
            elif op == "waitbgfadein":
                b = bg_fade[0]
                if b is None or frame >= b["in_done"]:
                    bg_fade[0] = None
                    pc += 1
                    wait = 0
                else:
                    wait = 1
            elif op == "end":
                # Cmd_end: the task counts first, then the SE drain (M876).
                counts = gate_view()
                if se_wait_step(
                    counts[0] == 0
                    and counts[1] == 0
                    and counts[2] == 0
                    and not mon_bg[0]
                ):
                    wait = 1
                else:
                    active = False
            elif op == "waitsound":
                if se_wait_step(gate_view()[2] == 0):
                    wait = 1
                else:
                    pc += 1
            elif op == "stopsound":
                se_until = [0, 0]
                pc += 1
            elif op in ("playsewithpan", "playse", "panse", "panse_adjustnone",
                        "panse_adjustall"):
                sfx.append((frame, args[0], 0 if op == "playse" else args[1]))
                play_se(args[0], frame)
                if op.startswith("panse"):
                    # Default audit actor is the player. One priority-1
                    # callback per interval ends on arrival, including overshoot.
                    distance = abs(args[2] - args[1])
                    step = abs(args[3])
                    count = max(1, (distance + step - 1) // step) if step else 1
                    sound_tasks.append({"slide": True, "ticks": args[4],
                                        "wait": args[4], "remaining": count})
                pc += 1
            elif op == "monbg":
                mon_bg[0] = True
                pc += 1
            elif op == "monbg_static":
                pc += 1
            elif op == "clearmonbg":
                clear_mon_bg[0] = frame if mon_bg[0] else None
                pc += 1
            elif op == "clearmonbg_static":
                pc += 1
            elif op == "loopsewithpan":
                wait_ticks = args[2] & 0xff
                sfx.append((frame, args[0], args[1]))
                play_se(args[0], frame)
                remaining = (args[3] - 1) & 0xff
                if remaining:
                    sound_tasks.append({"ticks": wait_ticks, "wait": wait_ticks,
                                        "remaining": remaining, "song": args[0], "pan": args[1]})
                pc += 1
            elif op == "waitplaysewithpan":
                sound_tasks.append({"ticks": args[2] & 0xff, "wait": 0,
                                    "remaining": 1, "song": args[0], "pan": args[1]})
                pc += 1
            elif op in ("fadetobg", "fadetobgfromset", "restorebg"):
                # Task_FadeToBg is outside gAnimVisualTaskCount.
                bg_fade[0] = {"out_done": frame + 18, "in_done": frame + 36}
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
            if env.get("gpu_wait", 0):
                env["gpu_wait"] -= 1
                continue
            if electric_sprites >= 8:
                electric_sprites = 0
                continue
            electric_sprites = 0
            deferred[0] = deferred[1] = deferred[2] = 0
            tick_tasks()
            if env.get("gpu_wait", 0):
                continue
            if env.get("wave_tail") == frame:
                tick_sound_tasks()
                continue
            if clear_mon_bg[0] is not None and 2 <= frame - clear_mon_bg[0] <= CLEAR_MON_BG_RUNS:
                tick_sound_tasks()
                continue
            if callback == "wait":
                if wait <= 0:
                    callback = "run"
                    wait = 0
                else:
                    wait -= 1
            else:
                while True:
                    previous_fade = fade[0]
                    exec_one()
                    # A script sprite or task can call BeginNormalPaletteFade in
                    # callback1. The new fade also receives callback2's update
                    # on its creation frame, after Begin's own initial update.
                    if fade[0] is not previous_fade and fade[0] is not None:
                        fade[0].update()
                    if wait != 0 or not active or env.get("gpu_wait", 0):
                        break
            for machine in env["new_callbacks"]:
                sprite_step(machine, env)
            env["new_callbacks"].clear()
            if not env.get("gpu_wait", 0):
                tick_sound_tasks()
        return frame, sorted(sfx)

def layer1_cross_check(db, audit, verbose):
    """Independent Python re-computation vs the Rust interpreter audit."""
    it = PyInterpreter(db["labels"], db.get("label_order"))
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
        move_count = len({row.split(":", 1)[0] for row in fails})
        print(f"LAYER1 cross-check FAIL ({move_count} moves, {len(fails)} differences):")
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


# ── layer 4: the missing visual tasks, against a frozen baseline ─────────
#
# Layers 1-3 all watch the *script* half: which commands run, which SEs sound,
# how many frames pass.  A `createvisualtask` whose name the port's
# `cmd_createvisualtask` does not know is dropped without a word (`pc += 1`,
# unchanged counters), so a move can lose a whole effect and still pass every
# one of them.  The audit itself lives in `scripts/move_anim_tasks.py` (the same
# code `move_anim_sweep.py --task-coverage` prints); this layer is the gate that
# keeps its result from growing.
#
# Two kinds of failure, deliberately separated:
#   * STALE — the baseline no longer describes the tree (the move table's
#     resolved task streams changed).  Reporting "green" here would be a false
#     green against a name→move map that is about a different tree, so it is a
#     hard failure whose fix is to regenerate the baseline, not to edit code.
#   * GROWN — the tree did get worse under the frozen rules.

def layer4_task_coverage(baseline_path, verbose):
    if not baseline_path.exists():
        print(f"LAYER4 task coverage FAIL: baseline {baseline_path} is missing")
        return False
    base = json.loads(baseline_path.read_text())
    cur = mat.coverage_snapshot()

    stale = []
    if cur["moves_total"] != base["moves_total"]:
        stale.append(f"move table size {base['moves_total']} -> {cur['moves_total']}")
    if cur["streams_digest"] != base["streams_digest"]:
        stale.append("the moves' createvisualtask streams changed "
                     f"({base['streams_digest'][7:19]} -> {cur['streams_digest'][7:19]})")
    if cur["dispatch_exact"] < base["dispatch_exact"]:
        stale.append(f"dispatch table shrank: {base['dispatch_exact']} exact names -> "
                     f"{cur['dispatch_exact']} (a rename? implement nothing by removing)")
    if cur["dispatch_prefixes"] < base["dispatch_prefixes"]:
        stale.append(f"dispatch prefixes shrank: {base['dispatch_prefixes']} -> "
                     f"{cur['dispatch_prefixes']}")
    if stale:
        print(f"LAYER4 task coverage STALE ({len(stale)}):")
        for s in stale:
            print("  ", s)
        print("   -> python3 scripts/move_animation_differential.py --update-task-baseline")
        print("      (regenerate on purpose — never to make this layer pass)")
        return False

    grown = []
    gained_names = sorted(set(cur["missing_names"]) - set(base["missing_names"]))
    for name in gained_names:
        grown.append(f"new missing task {name}: "
                     f"{','.join(cur['missing_names'][name])}")
    for name, mvs in cur["missing_names"].items():
        if name not in base["missing_names"]:
            continue
        new_moves = sorted(set(mvs) - set(base["missing_names"][name]))
        if new_moves:
            grown.append(f"{name} now missing in {','.join(new_moves)}")
    for mv, n in cur["missing_sites_by_move"].items():
        was = base["missing_sites_by_move"].get(mv, 0)
        if n > was:
            grown.append(f"{mv}: missing sites {was} -> {n}")
    if grown:
        print(f"LAYER4 task coverage FAIL ({len(grown)} grown):")
        for g in grown[:20]:
            print("  ", g)
        return False

    gone = sorted(set(base["missing_names"]) - set(cur["missing_names"]))
    print(f"LAYER4 task coverage PASS: {cur['covered_sites']} sites implemented, "
          f"{cur['missing_sites']} missing / {len(cur['missing_names'])} names "
          f"({len(cur['missing_sites_by_move'])} moves) — baseline "
          f"{base['generated']}: {base['covered_sites']} impl / "
          f"{base['missing_sites']} miss / {len(base['missing_names'])} names"
          + (f"; {len(gone)} name(s) since implemented: {','.join(gone)}" if gone else ""))
    if verbose:
        print(f"      baseline {baseline_path} (digest {cur['streams_digest'][7:19]})")
    return True


# ── the Rust audit the cross-check compares against ──────────────────────
#
# The gate is only worth anything if the audit it compares against came from
# the *current* tree, so this never trusts a bare file path: the audit lives
# next to a fingerprint of everything it is a function of (the release
# binary's own bytes — which carry the interpreter's sources — and the two
# generated assets the interpreter reads), and a mismatch forces a rebuild and
# a re-run.  (M876: the old code reused /tmp/move_anim_audit.json whenever it
# existed, so a stale file made the gate report "ALL PASS" against numbers the
# Rust side no longer produced.)
AUDIT_DIR = ROOT.parent / "tmp" / "move-anim-audit"
AUDIT_FILE = AUDIT_DIR / "audit.json"
AUDIT_STAMP = AUDIT_DIR / ".fingerprint"


def audit_inputs():
    """Everything the Rust audit is a function of (paths, in the order fed to
    the fingerprint): the interpreter's own sources, the data crate that feeds
    them, and the two generated assets.  The release binary is deliberately
    *not* hashed — cargo builds are not bit-reproducible, so that would miss
    the cache on every run — but `rust_audit()` rebuilds it before the check,
    which is what makes the sources the whole story."""
    sources = sorted((ROOT / "crates/firered-app/src").rglob("*.rs"))
    sources += sorted((ROOT / "crates/firered-data/src").rglob("*.rs"))
    return sources + [
        ROOT / "assets/move_anims.json",
        ROOT / "assets/move_anim_sprites.json",
        ROOT / "Cargo.toml",
    ]


def audit_fingerprint():
    import frlg

    h = hashlib.sha256()
    h.update(f"{frlg.PROFILE}/firered-app/debug-server\0".encode())
    for path in audit_inputs():
        h.update(str(path).encode())
        h.update(path.read_bytes() if path.exists() else b"<missing>")
    return h.hexdigest()


def rust_audit(verbose=False, binary=None):
    """The Rust interpreter's own audit of every move, *guaranteed fresh*.

    With a pinned binary, execute it directly in a fresh private directory.
    By default, the returned dict was produced by the release binary built from
    the current sources and the current `assets/move_anims.json` /
    `assets/move_anim_sprites.json`.  The build is re-run (a no-op when it is
    already current) and the fingerprint checked before any cache is believed;
    on a mismatch the audit is regenerated into this script's own cache
    directory.  A stale audit can therefore never turn the cross-check green.
    """
    import subprocess

    import frlg

    if binary is not None:
        import tempfile
        AUDIT_DIR.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="pinned-", dir=AUDIT_DIR) as work:
            output = Path(work) / "audit.json"
            subprocess.run([str(Path(binary).resolve()), "--move-anim-audit", str(output)], cwd=ROOT, check=True)
            return json.loads(output.read_text())

    # The audit binary rides the same profile knob as the drives (M923), so
    # `FRLG_PROFILE=checked` sweeps this stage's arithmetic too.
    subprocess.run(
        ["cargo", "build", "--locked", "-q", "-p", "firered-app", "--bin", "firered-app",
         "--profile", frlg.PROFILE, "--features", "debug-server"],
        cwd=ROOT, check=True,
    )
    for path in audit_inputs():
        if not path.exists():
            raise SystemExit(f"move_animation_differential: missing {path}")
    fingerprint = audit_fingerprint()
    if (AUDIT_FILE.exists() and AUDIT_STAMP.exists()
            and AUDIT_STAMP.read_text().strip() == fingerprint):
        if verbose:
            print(f"[audit] cache hit ({fingerprint[:12]})")
        return json.loads(AUDIT_FILE.read_text())
    AUDIT_DIR.mkdir(parents=True, exist_ok=True)
    if verbose:
        print(f"[audit] regenerating (fingerprint {fingerprint[:12]})")
    subprocess.run(
        [str(frlg.BIN),
         "--move-anim-audit", str(AUDIT_FILE)],
        cwd=ROOT, check=True,
    )
    AUDIT_STAMP.write_text(fingerprint + "\n")
    return json.loads(AUDIT_FILE.read_text())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--sample", type=int, default=30)
    ap.add_argument("--port-binary", type=Path, help="audit the same prebuilt executable as the screen sweep")
    ap.add_argument("--task-baseline", type=Path, default=mat.BASELINE,
                    help="第 4 层的冻结基线（默认 scripts/move_anim_tasks_baseline.json）")
    ap.add_argument("--update-task-baseline", action="store_true",
                    help="按当前树重新生成第 4 层基线（只在**有理由**时跑："
                         "加了一招/改了一招的脚本；实现 task 不需要——那一条方向本来就绿）")
    args = ap.parse_args()
    if not (args.selftest or args.update_task_baseline):
        ap.error("only --selftest is supported (the ROM-side savestate "
                 "pixel differ is a documented gap, like the ball harness)")

    if args.update_task_baseline:
        import datetime
        note = ("M1019 冻结基线：全量口径（assets/move_anims.json 的 moves 全列）下，"
                "端口 cmd_createvisualtask 认得的 task 名字与脚本点名之间的差。"
                "规则见 scripts/move_animation_differential.py 的 layer4_task_coverage："
                "名字只许变少、每一招的缺失处数不许增加；moves_total / streams_digest "
                "对不上就是基线过期。重新生成：python3 "
                "scripts/move_animation_differential.py --update-task-baseline")
        body = mat.build_baseline(datetime.date.today().isoformat(), note)
        args.task_baseline.write_text(
            json.dumps(body, indent=2, ensure_ascii=False) + "\n")
        print(f"wrote {args.task_baseline}: {body['covered_sites']} impl / "
              f"{body['missing_sites']} miss / {len(body['missing_names'])} names")
        return

    db = json.loads((ROOT / "assets/move_anims.json").read_text())
    audit = rust_audit(verbose=True, binary=args.port_binary)

    ok = True
    ok &= layer1_cross_check(db, audit, args.sample > 0)
    ok &= layer2_decomp_fidelity(db, args.sample)
    ok &= layer3_sfx_sanity(db, audit)
    ok &= layer4_task_coverage(args.task_baseline, verbose=True)
    print()
    print("ALL PASS" if ok else "FAILURES — see above")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
