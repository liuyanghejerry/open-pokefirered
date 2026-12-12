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
DECOMP = next(
    (
        p.expanduser()
        for p in (
            Path(os.environ["POKEFIRERED_DECOMP"]) if "POKEFIRERED_DECOMP" in os.environ else None,
            Path(os.environ["POKEFIRERED"]) if "POKEFIRERED" in os.environ else None,
            ROOT.parent / "tmp" / "story-branches" / "reference",
            ROOT.parent.parent / "pokefirered",
        )
        if p is not None and p.expanduser().exists()
    ),
    (ROOT.parent.parent / "pokefirered").expanduser(),
)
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
        [["voltbolt", 13], "particle", 0, "gVoltTackleBoltSpriteTemplate", False])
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
    if k == "hidden_power":
        return (env["bargs"][7] & 0xFFFF) != 0xFFFF
    if k == "moonlight":
        return not env.get("moonlight_done")
    if k == "soft_boiled":
        if m[1]:
            return False
        m[1] = env["bargs"][7] & 0xFFFF == 0xFFFF
        return True
    if k == "lock_on":
        m[1] += 1
        if m[1] in (24, 38, 52, 66):
            emit_se_py(env, 203, adjust_pan_py(env, 63))
        if m[1] == 98 and m[2]:
            emit_se_py(env, 185, adjust_pan_py(env, 63))
        if m[3] or env["bargs"][7] & 0xFFFF == 0xFFFF:
            m[3] = 3 if m[3] == 0 else m[3] + 1
        return m[3] < 24
    if k == "conversion":
        return env["bargs"][7] & 0xFFFF != 0xFFFF
    if k == "light_wall":
        m[1] += 1
        if m[1] == 58:
            env["gpu_wait"] = 2
        return m[1] < 60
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
    if k == "bullet_seed":
        m[1] += 1
        if m[1] == 22:
            emit_se_py(env, 159, adjust_pan_py(env, 63))
        return m[1] < 38
    if k == "wisp":
        m[1] += 1
        travel = m[1] - 32
        if travel > m[2]:
            return False
        old_angle = (4 * (travel - 1)) & 255
        if travel > 0 and m[3] and (old_angle == 0 or 196 < old_angle < 252):
            emit_se_py(env, 137, env.get("custom_pan", 0))
        return True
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
                [["ministar", 1, 1], "particle", 0,
                 "gMiniTwinklingStarSpriteTemplate", False])
        return ((m[7] + m[4] + 32) & 0xFFFFFFFF) <= DISPLAY_WIDTH + 64
    if k == "ministar":
        # [kind, age, blink] — AnimMiniTwinklingStar_Step: DestroySprite on the
        # 61st call (never DestroyAnimSprite: the starlet was never counted).
        m[1] += 1
        return m[1] <= 60
    if k == "constrict":
        # [kind, released, repeats, step_in_aff]
        if not m[1]:
            if (env["bargs"][7] & 0xFFFF) == 0xFFFF:
                m[1] = True
                m[3] = 1  # affine unpauses and steps cmd 1 on this same frame
            return True
        if m[3] == 13:
            m[2] -= 1
            if m[2] <= 0:
                return False
            m[3] = -1
        m[3] += 1
        return True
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
        m[1] += 1
        if m[1] == 90:
            env["gpu_wait"] = 1
        return m[1] <= 90
    if k == "window":
        m[1] += 1
        if m[1] == m[2]:
            env["gpu_wait"] = m[3]
        return m[1] <= m[2]
    if k == "hearts_bg":
        m[1] += 1
        if m[1] == 270:
            env["gpu_wait"] = 2
        return m[1] < 271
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
                if not crossed:
                    crossed, x3, x6 = create_volt_bolt(env, sign, x3, x4, x5, x6)
                if crossed:
                    state = 2
        elif env["rocks_alive"][0] == 0:
            return False
        m[1], m[2], m[3], m[4], m[7] = state, sign, gate, x3, x6
        return True
    if k == "hwfade":
        f = env["hw_fade"][0]
        return f is not None and f.active and not f.finishing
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
    if k == "extra":
        return extra_task_step(m, env)
    raise AssertionError(f"unknown task machine {k}")


SINE_TABLE_256 = [
    0, 6, 12, 18, 25, 31, 37, 43, 49, 56, 62, 68, 74, 80, 86, 92,
    97, 103, 109, 115, 120, 126, 131, 136, 142, 147, 152, 157, 162, 167, 171, 176,
    181, 185, 189, 193, 197, 201, 205, 209, 212, 216, 219, 222, 225, 228, 231, 234,
    236, 238, 241, 243, 244, 246, 248, 249, 251, 252, 253, 254, 254, 255, 255, 255,
    256, 255, 255, 255, 254, 254, 253, 252, 251, 249, 248, 246, 244, 243, 241, 238,
    236, 234, 231, 228, 225, 222, 219, 216, 212, 209, 205, 201, 197, 193, 189, 185,
    181, 176, 171, 167, 162, 157, 152, 147, 142, 136, 131, 126, 120, 115, 109, 103,
    97, 92, 86, 80, 74, 68, 62, 56, 49, 43, 37, 31, 25, 18, 12, 6,
    0, -6, -12, -18, -25, -31, -37, -43, -49, -56, -62, -68, -74, -80, -86, -92,
    -97, -103, -109, -115, -120, -126, -131, -136, -142, -147, -152, -157, -162, -167, -171, -176,
    -181, -185, -189, -193, -197, -201, -205, -209, -212, -216, -219, -222, -225, -228, -231, -234,
    -236, -238, -241, -243, -244, -246, -248, -249, -251, -252, -253, -254, -254, -255, -255, -255,
    -256, -255, -255, -255, -254, -254, -253, -252, -251, -249, -248, -246, -244, -243, -241, -238,
    -236, -234, -231, -228, -225, -222, -219, -216, -212, -209, -205, -201, -197, -193, -189, -185,
    -181, -176, -171, -167, -162, -157, -152, -147, -142, -136, -131, -126, -120, -115, -109, -103,
    -97, -92, -86, -80, -74, -68, -62, -56, -49, -43, -37, -31, -25, -18, -12, -6,
]

HAIL_COORDS = [
    (100, 120, 0, 2), (85, 120, 0, 0), (242, 120, 1, 1), (66, 120, 2, 1), (182, 120, 3, 0),
    (60, 120, 0, 2), (214, 120, 1, 0), (113, 120, 0, 1), (210, 120, 3, 1), (38, 120, 2, 0),
]


def s16(v):
    v &= 0xFFFF
    return v - 0x10000 if v >= 0x8000 else v


def s8(v):
    v &= 0xFF
    return v - 0x100 if v >= 0x80 else v


def adjust_pan_py(env, pan):
    pan = s8(pan)
    ap, tp = env["attacker_is_player"], env["target_is_player"]
    if ap:
        if tp:
            if pan == 63:
                pan = -64
            elif pan != -64:
                pan = -pan
    elif tp:
        pan = -pan
    elif pan == -64:
        pan = 63
    return max(-64, min(63, pan))


def emit_se_py(env, song, pan):
    fr = env["frame_ref"][0]
    env["sfx"].append((fr, song, pan))
    env["play_se"](song, fr)


def sway_total_calls(argv):
    speed = (argv[2] if len(argv) > 2 else 0) & 0xFFFF
    d3 = s16(argv[3] if len(argv) > 3 else 0)
    d10, d11, d12 = 0, 0, 1
    calls = 0
    for _ in range(4096):
        calls += 1
        d10 = (d10 + speed) & 0xFFFF
        wave = d10 >> 8
        if (wave > 0x7F and d11 == 0 and d12 == 1) or (wave < 0x7F and d11 == 1 and d12 == 0):
            d11 ^= 1
            d12 ^= 1
            d3 = s16(d3 - 1)
            if d3 == 0:
                return calls
    return calls


def extra_task_step(m, env):
    sub, st = m[1], m[2]
    fade = env["fade"]
    fade_active = fade[0] is not None and fade[0].active
    bargs = env["bargs"]
    if sub == "calls":
        if st["left"] <= 1:
            return False
        st["left"] -= 1
        return True
    if sub == "wait_i16":
        return s16(bargs[7]) != st["stop"]
    if sub == "wait_eq":
        return bargs[7] != st["stop"]
    if sub == "shrink_copy":
        if st["phase"] == 0:
            st["steps"] -= 1
            if st["steps"] <= 0:
                st["phase"] = 1
            return True
        if st["phase"] == 1:
            if (bargs[7] & 0xFFFF) == 0xFFFF:
                st["phase"] = 2
            return True
        st["phase"] += 1
        return st["phase"] < 3
    if sub == "conv_alpha":
        if st["phase"] == 1:
            bargs[7] = 0xFFFF
            st["phase"] = 2
            return True
        if st["phase"] >= 2:
            return False
        st["tick"] += 1
        if st["tick"] == 4:
            st["tick"] = 0
            st["alpha"] += 1
            if st["alpha"] == 16:
                st["phase"] = 1
        return True
    if sub == "sin_timer":
        bargs[7] = (bargs[7] + 3) & 0xFF
        st["left"] -= 1
        return st["left"] > 0
    if sub == "adjust_pan":
        old_t = st["timer"]
        st["timer"] += 1
        if old_t == st["wait"]:
            st["timer"] = 0
            st["cur"] = max(-64, min(63, st["cur"] + st["inc"]))
            env["custom_pan"] = st["cur"]
        return st["cur"] != st["target"]
    if sub == "curse_bg":
        if st["step"] < 16:
            st["step"] += 1
            return True
        if st["step"] == 16:
            if fade[0] is None or not fade[0].active:
                fade[0] = PaletteFade(0, 16, 16)
            st["step"] = 17
            return True
        return fade_active
    if sub == "flash_tag":
        if st["phase"] == 0:
            if st["timer"] > 0:
                st["timer"] -= 1
                return True
            if fade_active:
                return True
            if st["flashes"] == 0:
                st["phase"] = 1
                return True
            amt = st["amt1"] if (st["flags"] & 0x100) else st["amt2"]
            fade[0] = PaletteFade(0, amt, amt)
            st["flags"] ^= 0x100
            st["timer"] = st["flags"] & 0xFF
            st["flashes"] -= 1
            return True
        if not fade_active:
            fade[0] = PaletteFade(0, 0, 0)
            return False
        return True
    if sub == "moonlight_end":
        ph = st["phase"]
        if ph == 0:
            st["timer"] += 1
            if st["timer"] > 0:
                st["timer"] = 0
                st["step"] += 1
                if st["step"] > 15:
                    st["phase"] = 1
            return True
        if ph == 1:
            if not fade_active:
                st["timer"] = 0
                st["phase"] = 2
                env["moonlight_done"] = True
            return True
        if ph == 2:
            st["timer"] += 1
            if st["timer"] > 30:
                fade[0] = PaletteFade(0, 16, 0)
                st["phase"] = 3
            return True
        return fade_active
    if sub == "morning_sun":
        ph = st["phase"]
        if ph == 0:
            emit_se_py(env, 221, st["pan"])
            st["phase"] = 1
            return True
        if ph == 1:
            old = st["delay"]
            st["delay"] += 1
            if old > 0:
                st["delay"] = 0
                st["alpha"] = min(st["alpha"] + 1, 12)
                if st["alpha"] == 12:
                    st["phase"] = 2
            return True
        if ph == 2:
            st["alpha"] = max(st["alpha"] - 1, 0)
            if st["alpha"] == 0:
                st["beam"] += 1
                st["phase"] = 4 if st["beam"] == 4 else 3
            return True
        if ph == 3:
            st["delay"] += 1
            if st["delay"] == 4:
                st["delay"] = 0
                st["phase"] = 1
                emit_se_py(env, 221, st["pan"])
            return True
        if ph == 4:
            st["phase"] = 5
            env["gpu_wait"] = 1
            return True
        return False
    if sub == "drill_peck":
        ang = st["angle"]
        if ang % 32 == 0:
            env.setdefault("spawned", []).append(
                [["fixed", 14 - (1 if ang == 0 else 0), 0], "hitsplat", 1,
                 "gFlashingHitSplatSpriteTemplate", True])
        st["angle"] += 8
        return st["angle"] <= 255
    if sub == "air_cutter":
        st["children"] = [t - 1 for t in st["children"] if t - 1 > 0]
        if st["phase"] == 0:
            prev = st["timer"]
            st["timer"] -= 1
            if prev <= 0:
                st["children"].append(st["first_leg"] + 41)
                st["timer"] = st["delay"]
                st["count"] += 1
                emit_se_py(env, 198, st["pan"])
                if st["count"] > 2:
                    st["phase"] = 1
            return True
        return len(st["children"]) > 0
    if sub == "elec_charge":
        st["children"] = [t - 1 for t in st["children"] if t - 1 > 0]
        if st["left"] != 0:
            st["timer"] += 1
            if st["timer"] > st["interval"]:
                st["timer"] = 0
                st["children"].append(48 - st["stage"] * 5)
                st["scount"] += 1
                if st["scount"] >= st["slimit"]:
                    st["scount"] = 0
                    if st["stage"] <= 5:
                        st["stage"] += 1
                st["left"] -= 1
            return True
        return len(st["children"]) > 0
    if sub == "shock_bolt":
        st["children"] = [t - 1 for t in st["children"] if t - 1 > 0]
        s = st["state"]
        if s == 0:
            st["state"] = 1
            return True
        if s == 1:
            st["timer"] += 1
            if st["timer"] > 0:
                st["timer"] = 0
                st["children"].append(13)
                st["tile"] += st["dir"]
                if st["tile"] < 0:
                    st["tile"] = 7
                elif st["tile"] > 7:
                    st["tile"] = 0
                if st["tile"] == 0 and st["dir"] > 0:
                    st["pan"] = s16(st["pan"] + st["pan_step"])
                    emit_se_py(env, 206, st["pan"])
                if (st["dir"] < 0 and st["y"] <= st["ty"]) or (st["dir"] > 0 and st["y"] >= st["ty"]):
                    st["leg"] += 1
                    st["state"] = 3 if st["leg"] == 5 else 2
                else:
                    st["y"] += st["dir"] * 8
            if st["hold"] > 0:
                st["hold"] -= 1
            return True
        if s == 2:
            if st["hold"] > 0:
                st["hold"] -= 1
            st["timer"] += 1
            if st["timer"] > 4:
                st["timer"] = 0
                if st["leg"] & 1:
                    st["y"], st["ty"], st["tile"], st["dir"] = 4, 68, 0, 1
                else:
                    st["y"], st["ty"], st["tile"], st["dir"] = 68, 4, 7, -1
                st["state"] = 4 if st["hold"] != 0 else 1
            return True
        if s == 3:
            return len(st["children"]) > 0
        if st["hold"] != 0:
            st["hold"] -= 1
        else:
            st["state"] = 1
        return True
    if sub == "shock_ltng":
        st["children"] = [t - 1 for t in st["children"] if t - 1 > 0]
        if st["state"] == 0:
            st["state"] = 1
            return True
        if st["state"] == 1:
            st["timer"] += 1
            if st["timer"] > 1:
                st["timer"] = 0
                st["children"].append(30)
                if st["y"] >= st["end_y"]:
                    st["state"] = 2
                else:
                    st["y"] += 32
            return True
        return len(st["children"]) > 0
    if sub == "rollout":
        st["children"] = [t - 1 for t in st["children"] if t - 1 > 0]
        s = st["state"]
        if s == 0:
            st["counter"] += 1
            if st["counter"] == 10:
                st["hold"] = 20
                st["state"] = 1
            emit_se_py(env, 123, st["pan"])
            return True
        if s == 1:
            st["hold"] -= 1
            if st["hold"] == 0:
                st["state"] = 2
            return True
        if s == 2:
            st["counter"] -= 1
            if st["counter"] == 0:
                st["state"] = 3
            return True
        if s == 3:
            st["counter"] += 1
            if st["counter"] >= st["dirt_iv"]:
                st["counter"] = 0
                st["children"].append(19)
                st["pan"] = s16(st["pan"] + st["pan_step"])
                emit_se_py(env, 203, st["pan"])
            st["steps"] -= 1
            if st["steps"] == 0:
                st["state"] = 4
            return True
        return len(st["children"]) > 0
    if sub == "torment":
        if st["bubbles"] > 0:
            st["bubbles"] -= 1
        s = st["state"]
        if s == 0:
            emit_se_py(env, 221, st["pan"])
            st["aff"] = 0
            st["count"] += 1
            st["state"] = 1
            return True
        if s == 1:
            if st["aff"] < 12:
                st["aff"] += 1
            else:
                if st["count"] == 6:
                    st["wait"] = 8
                    st["state"] = 3
                else:
                    st["wait"] = 10 if st["count"] <= 2 else 0
                    st["state"] = 2
            return True
        if s == 2:
            if st["wait"] != 0:
                st["wait"] -= 1
            else:
                st["state"] = 0
            return True
        if s == 3:
            if st["wait"] != 0:
                st["wait"] -= 1
            else:
                st["state"] = 4
            return True
        if s == 4:
            st["bubbles"] = 10
            st["state"] = 5
            return True
        return st["bubbles"] > 0
    if sub == "leaf_blade":
        # Seven 11-call crossings with six intervening waits and setups.
        # The 77th trail starts on an even index, lives for nine pairs
        # of sprite callbacks, then the task sees its count hit zero.
        st["elapsed"] += 1
        return st["elapsed"] < 7 * 11 + 6 * 7 + 9 * 2
    if sub == "hail":
        nxt = []
        for x, y, tx, ty, poss, aff, cont in st["children"]:
            if cont > 0:
                cont += 1
                if cont <= 20:
                    nxt.append([x, y, tx, ty, poss, aff, cont])
                continue
            x += 4
            y += 8
            if x < tx and y < ty:
                nxt.append([x, y, tx, ty, poss, aff, cont])
            elif poss and aff == 0:
                nxt.append([x, y, tx, ty, poss, aff, 1])
        st["children"] = nxt
        if st["state"] == 0:
            st["wait"] += 1
            if st["wait"] > 2:
                st["wait"] = 0
                st["delay"] = 0
                st["sub"] = 0
                st["state"] = 1
            return True
        if st["state"] == 1:
            if st["delay"] == 0:
                hx, hy, pos, unk = HAIL_COORDS[st["idx"]]
                poss = False
                bx, by = hx, hy
                if unk != 2 and pos < 2:
                    poss = True
                    bx, by = st["coords"][pos]
                    if unk == 0:
                        bx -= 64 // 6
                        by -= 64 // 6
                    elif unk == 1:
                        bx += 64 // 6
                        by += 64 // 6
                sx = bx - cdiv(by + 8, 2)
                st["children"].append([sx, -8, bx, by, poss, st["sub"], 0])
                st["sub"] += 1
                if st["sub"] == 3:
                    st["idx"] += 1
                    st["state"] = 2 if st["idx"] == 10 else 0
                else:
                    st["delay"] = 1
            else:
                st["delay"] -= 1
            return True
        return len(st["children"]) > 0
    if sub == "water_sport":
        nxt = []
        for cst, cleft in st["children"]:
            if cleft <= 0:
                if cst == 0:
                    nxt.append([1, 6])
                else:
                    st["landed"] = True
            else:
                nxt.append([cst, cleft - 1])
        st["children"] = nxt

        def sp():
            st["toggle"] += 1
            if st["toggle"] > 1:
                st["toggle"] = 0
                st["children"].append([0, 16])

        s = st["state"]
        if s == 0:
            sp()
            if st["landed"]:
                st["state"] = 1
            return True
        if s == 1:
            sp()
            st["timer"] += 1
            if st["timer"] > 16:
                st["timer"] = 0
                st["state"] = 2
            return True
        if s == 2:
            sp()
            st["x"] += st["sign"] * 6
            if not (-16 <= st["x"] <= 256):
                st["passes"] += 1
                st["timer"] = 0
                st["state"] = 6 if st["passes"] > 2 else 3
            return True
        if s == 3:
            sp()
            st["timer"] += 1
            if st["timer"] > 7:
                st["state"] = 4
            return True
        if s == 4:
            sp()
            st["x"] -= st["sign"] * 6
            if not (-16 <= st["x"] <= 256):
                st["passes"] += 1
                st["timer"] = 0
                st["state"] = 5
            return True
        if s == 5:
            sp()
            st["timer"] += 1
            if st["timer"] > 7:
                st["state"] = 2
            return True
        if s == 6:
            if not st["children"]:
                st["state"] = 7
            return True
        return False
    if sub == "ws_launch":
        nxt = []
        for ost, idx, px, py, vx, vy in st["children"]:
            if ost == 0:
                vx += (idx % 6) * 3
                vy += (idx % 3) * 3
                ost = 1
            px += vx
            py += vy
            if -8 <= (px >> 4) <= 248 and -8 <= (py >> 4) <= 120:
                nxt.append([ost, idx, px, py, vx, vy])
        st["children"] = nxt
        s = st["state"]
        if s == 0:
            st["squash"] = 31
            st["timer"] += 1
            st["state"] = 1
            return True
        if s == 1:
            st["timer"] += 1
            if st["timer"] > 1:
                st["timer"] = 0
                st["wobble"] += 1
            st["squash"] -= 1
            if st["squash"] <= 0:
                st["timer"] = st["wobble"] = 0
                st["state"] = 2
            return True
        if s == 2:
            st["timer"] += 1
            if st["timer"] > 4:
                st["squash"] = 8
                st["timer"] = 0
                st["state"] = 3
            return True
        if s == 3:
            st["squash"] -= 1
            if st["squash"] <= 0:
                st["timer"] = st["wobble"] = 0
                st["state"] = 4
            return True
        if s == 4:
            inc = max(1, 4 - st["power"])
            trig, cnt, i = 172, 0, 0
            while i < 20:
                vx = (SINE_TABLE_256[(trig + 64) & 0xFF] * 64) >> 8
                vy = (SINE_TABLE_256[trig & 0xFF] * 64) >> 8
                px, py, ost = st["bx"] * 16, st["by"] * 16, 0
                if cnt & 1:
                    vx += (i % 6) * 3
                    vy += (i % 3) * 3
                    ost = 1
                    px += vx
                    py += vy
                if -8 <= (px >> 4) <= 248 and -8 <= (py >> 4) <= 120:
                    st["children"].append([ost, i, px, py, vx, vy])
                cnt += 1
                trig = (trig + inc * 2) & 0xFF
                i += inc
            st["state"] = 5
            st["timer"] += 1
            return True
        if s == 5:
            st["timer"] += 1
            if st["timer"] > 1:
                st["timer"] = 0
                st["wobble"] += 1
                if st["wobble"] == 10:
                    st["squash"] = 8
                    st["timer"] = st["wobble"] = 0
                    st["state"] = 6
            return True
        if s == 6:
            st["squash"] -= 1
            if st["squash"] <= 0:
                st["state"] = 7
            return True
        return len(st["children"]) > 0
    if sub == "ws_rain":
        nxt_sp = []
        for d1, d2 in st["splats"]:
            d1 += 1
            if d1 > 1:
                d1 = 0
                d2 += 1
                if d2 == 12:
                    continue
            nxt_sp.append([d1, d2])
        st["splats"] = nxt_sp
        nxt_f = []
        for y, ty in st["falls"]:
            y += 8
            if y >= ty:
                st["hit"] = True
                st["splats"].append([0, 0])
            else:
                nxt_f.append([y, ty])
        st["falls"] = nxt_f
        if st["state"] == 0:
            st["timer"] += 1
            if st["timer"] > 2:
                st["timer"] = 0
                ty = ((SINE_TABLE_256[st["sine"]] + 3) >> 4) + st["y_base"]
                st["falls"].append([0, ty])
                st["spawned"] += 1
                st["sine"] = (st["sine"] + 39) & 0xFF
            if st["hit"] and not st["shook"]:
                st["shook"] = True
                amp = (env["move_power"] // 10) + 3
                sh = {
                    "hstate": 0, "delay": 1, "timer": 0,
                    "offset": amp, "init": amp, "max": 12,
                    "terrain": False, "all": False, "side": 1,
                }
                env.setdefault("spawned_tasks", []).append([["hshake", sh], 0])
            if st["spawned"] >= st["total"]:
                st["state"] = 1
            return True
        return len(st["falls"]) > 0 or len(st["splats"]) > 0
    if sub == "dig_down":
        s = st["state"]
        if s == 0:
            st["state"] = 1
            return True
        if s == 1:
            st["state"] = 2
            return True
        if s == 2:
            st["sine"] = (st["sine"] + 6) & 0x7F
            st["sub"] += 1
            if st["sub"] > 2:
                st["sub"] = 0
                st["rise"] += 1
            if st["rise"] + (SINE_TABLE_256[st["sine"]] >> 4) > 63:
                st["state"] = 3
            return True
        if s == 3:
            st["state"] = 4
            return True
        return False
    if sub == "mon_to_sub":
        ph = st["phase"]
        a = env["battlers"][st["slot"]]
        if ph == 0:
            st["phase"] = 1
        elif ph == 1:
            st["count"] += 1
            if st["count"] == 9:
                st["phase"] = 2
        elif ph == 2:
            st["vel"] = 0
            st["phase"] = 3
        elif ph == 3:
            a["y2"] = -200
            a["x2"] = 200
            st["phase"] = 4
        elif ph == 4:
            st["vel"] += 112
            a["y2"] += st["vel"] >> 8
            if a["y"] + (17 if st["slot"] % 2 == 0 else 16) + a["y2"] >= -32:
                a["x2"] = 0
            a["y2"] = min(a["y2"], 0)
            if a["y2"] == 0:
                emit_se_py(env, 118, -64 if st["slot"] % 2 == 0 else 63)
                st["vel"] -= 0x800
                st["phase"] = 5
        elif ph == 5:
            st["vel"] = max(st["vel"] - 112, 0)
            a["y2"] -= st["vel"] >> 8
            if st["vel"] == 0:
                st["phase"] = 6
        else:
            st["vel"] += 112
            a["y2"] = min(a["y2"] + (st["vel"] >> 8), 0)
            if a["y2"] == 0:
                emit_se_py(env, 118, -64 if st["slot"] % 2 == 0 else 63)
                return False
        return True
    raise AssertionError(f"unknown extra task {sub}")


def snow_frames(env, argv, swirl):
    """Count in-bounds samples from the opposite edge through the exit.

    All three scripts travel between battler X coordinates. The orbiting
    particle uses the target's picture Y and makes two turns before exiting.
    """
    x, tx = anchor(env, 0)["x"], anchor(env, 1)["x"]
    y = pic_offset_y(env, 0, env["attacker_is_player"]) + argv[1]
    ty = pic_offset_y(env, 1, env["target_is_player"]) + (0 if swirl else argv[3])

    def velocity():
        duration = max(1, abs(tx - x) * 16 // argv[4])
        def fixed(delta):
            return (abs(delta) * 16 // duration & ~1) | int(delta < 0)
        return duration, fixed(tx - x), fixed(ty - y)

    def distance(step, ticks):
        pixels = step * ticks >> 4
        return -pixels if step & 1 else pixels

    def visible(px, py):
        bottom = DISPLAY_HEIGHT if swirl else DISPLAY_HEIGHT + 16
        return -16 <= px <= DISPLAY_WIDTH + 16 and -16 <= py <= bottom

    _, dx, dy = velocity()
    back = 1
    while visible(x + distance(dx ^ 1, back), y + distance(dy ^ 1, back)):
        back += 1
    x += distance(dx ^ 1, back)
    y += distance(dy ^ 1, back)
    elapsed = 0
    if swirl:
        approach, dx, dy = velocity()
        # Last ellipse sample at angle 112 is folded into the exit origin.
        x += distance(dx, approach) + (SINE_TABLE_256[112] * -20 >> 8)
        y += distance(dy, approach) + (SINE_TABLE_256[176] * 15 >> 8) + 15
        elapsed = approach + 1 + 32 + 1
    tick = 1
    while True:
        wave = 0 if swirl else SINE_TABLE_256[((tick - 1) * argv[6]) & 255] * argv[5] >> 8
        if not visible(x + distance(dx, tick), y + distance(dy, tick) + wave):
            return elapsed + tick - 1
        tick += 1


def sprite_machine(env, template, argv):
    """Sprite destroy-decision machine by decomp template callback
    (mirror of move_anim.rs sprite_machine)."""
    fade = env["fade"]

    def arg(i):
        return argv[i] if i < len(argv) else 0

    if template in ("gAirWaveCrescentSpriteTemplate", "gDragonBreathFireSpriteTemplate",
                    "gZapCannonBallSpriteTemplate", "gHydroCannonBeamSpriteTemplate"):
        return ["fixed", arg(4) + 1, 0]
    if template == "gZapCannonSparkSpriteTemplate":
        return ["fixed", arg(3), 0]
    if template == "gWaterBubbleProjectileSpriteTemplate":
        # Two calls on creation, then twenty-four calls for the burst.
        return ["fixed", arg(6) - 2 + 24 + 1, 0]
    if template == "gDizzyPunchDuckSpriteTemplate":
        return ["fixed", 40, 0]
    if template == "gGuillotineSpriteTemplate":
        return ["fixed", 6 + 52 + 6, 0]
    if template == "gPerishSongMusicNoteSpriteTemplate":
        # Fall after the half turn and stop at the fourth bounce.
        velocity, y, bounces, ticks = 5, 0, 0, 121 + 11
        while bounces < 4:
            ticks += 1
            y += velocity
            velocity += 1
            if y > 48 and velocity > 0:
                velocity = bounces - 5
                bounces += 1
        return ["fixed", ticks - 2, 0]
    if template == "gPerishSongMusicNote2SpriteTemplate":
        return ["fixed", 183, 0]
    if template == "gCurseNailSpriteTemplate":
        return ["fixed", 60 + 4 + 2 * (40 + 4) + 30 + 2 + 3 * 16, 0]
    if template == "gCurseGhostSpriteTemplate":
        return ["fixed", 29 + 11, 0]
    if template == "gMeanLookEyeSpriteTemplate":
        return ["fixed", 72 + 10 + 7 + 17 + 3 * 17, 0]
    if template == "gConfuseRayBallBounceSpriteTemplate":
        distance = abs(anchor(env, 1)["x"] - anchor(env, 0)["x"]) - arg(0)
        return ["fixed", distance * 256 // max(arg(2), 1) + 8, 0]
    if template == "gConfuseRayBallSpiralSpriteTemplate":
        return ["fixed", 60 - 1, 0]
    if template == "gWillOWispOrbSpriteTemplate":
        distance = abs(anchor(env, 1)["x"] - anchor(env, 0)["x"]) + 1
        return ["wisp", 1, distance, arg(2) == 0]
    if template == "gWillOWispFireSpriteTemplate":
        return ["fixed", 30, 2]
    if template == "gFrenzyPlantRootSpriteTemplate":
        return ["fixed", arg(5), 0]
    if template == "gHydroCannonChargeSpriteTemplate":
        return ["fixed", affine_total_frames(template, 0), 0]
    if template in ("gTailGlowOrbSpriteTemplate", "gGrowingChargeOrbSpriteTemplate"):
        # Count each interval between the two affine loop markers again
        # for every repetition. The closing END and destroy handoff are
        # offset by the pair of AnimateSprite calls at birth.
        ops = SPRITE_TABLE[template]["affine"]["variants"][0]
        frames, top = 0, 0
        for op in ops:
            if op["op"] == "frame":
                frames += max(1, op["dur"])
            elif op["op"] == "loop":
                frames += (frames - top) * op["count"]
                top = frames
        return ["fixed", frames + 1, 0]
    if template == "gWeatherBallUpSpriteTemplate":
        origin = pic_offset_y(env, 0, env["attacker_is_player"])
        speed, y, ticks = -40, 0, 0
        while origin + cdiv(y, 10) >= -32:
            ticks += 1
            y += speed
            speed = min(-20, speed + 1)
        return ["fixed", ticks, 1]
    if template.startswith("gWeatherBall") and template.endswith("DownSpriteTemplate"):
        return ["fixed", arg(2) + 1, 0]
    if template == "gSpotlightSpriteTemplate":
        return ["fixed", 43 + 84, 0]
    if template == "gFlatterSpotlightSpriteTemplate":
        return ["fixed", 43 + arg(2), 0]
    if template in ("gClappingHandSpriteTemplate", "gClappingHand2SpriteTemplate"):
        return ["fixed", 12 * arg(4), 1]
    if template == "gSmellingSaltsHandSpriteTemplate":
        return ["fixed", 32 + 14 * arg(2), 1]
    if template == "gSmellingSaltExclamationSpriteTemplate":
        return ["fixed", arg(1) * (2 * arg(2) - 1), 1]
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
        return ["fixed", max(arg(1), 0), 0]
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
        total += 1 if template in ("gBasicHitSplatSpriteTemplate", "gWaterHitSplatSpriteTemplate",
                                   "gRandomPosHitSplatSpriteTemplate", "gPersistHitSplatSpriteTemplate", "gMonEdgeHitSplatSpriteTemplate") else 2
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
        return ["fixed", 31, 1]
    if template in ("gFistFootSpriteTemplate", "gElectricitySpriteTemplate"):
        return ["count", arg(2)]
    if template in ("gTwisterLeafSpriteTemplate", "gTwisterRockSpriteTemplate"):
        return ["fixed", arg(0), 1]
    if template == "gMeteorMashStarSpriteTemplate":
        return ["fixed", arg(4) + 1, 1]
    if template == "gBulletSeedSpriteTemplate":
        return ["bullet_seed", 1]
    if template == "gWaterPulseBubbleSpriteTemplate":
        return ["fixed", arg(5), 1]
    if template == "gWaterPulseRingSpriteTemplate":
        return ["fixed", arg(2) + 1, 1]
    if template == "gFallingFeatherSpriteTemplate":
        speed = max(1, arg(4))
        drops = ((arg(6) - arg(1)) * 256 + speed - 1) // speed
        holds = sum((arg(2) + arg(3) * i) % 256 in (0, 64, 128) for i in range(1, drops))
        return ["fixed", drops + holds + 1, 1]
    if template == "gOverheatFlameSpriteTemplate":
        return ["fixed", arg(3) + 1, 1]
    if template == "gMudsportMudSpriteTemplate":
        if arg(0) == 0:
            y = pic_offset_y(env, 0, env["attacker_is_player"]) + arg(2)
            return ["fixed", (y + 4) // 4 + 1, 1]
        return ["fixed", (arg(2) + 3) // 4 + 10, 1]
    if template in ("gSandAttackDirtSpriteTemplate", "gMudSlapMudSpriteTemplate"):
        return ["linear", arg(2) - 1]
    if template == "gTealAlertSpriteTemplate":
        return ["fixed", arg(2) + 1, 0]
    if template == "gMegahornHornSpriteTemplate":
        return ["fixed", arg(4) + 1, 0]
    if template == "gWeatherBallDownSpriteTemplate":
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
    if template in ("gFlamethrowerFlameSpriteTemplate", "gHydroPumpOrbSpriteTemplate",
                    "gMudShotOrbSpriteTemplate", "gPsywaveRingSpriteTemplate",
                    "gSignalBeamRedOrbSpriteTemplate", "gSignalBeamGreenOrbSpriteTemplate"):
        # Two of 30 translations run on the creation frame, then direct disposal.
        return ["count", 30 - 2]
    if template == "gShadowBallSpriteTemplate":
        return ["fixed", sum(argv[:3]), 0]
    if template == "gAuroraBeamRingSpriteTemplate":
        # Two calls on creation, direct destruction on arrival.
        return ["count", arg(4) - 2]
    if template == "gMistBallSpriteTemplate":
        return ["linear", arg(4)]
    if template in ("gIceBeamOuterCrystalSpriteTemplate", "gIceBeamInnerCrystalSpriteTemplate",
                    "gGoldRingSpriteTemplate", "gMetalSoundSpriteTemplate",
                    "gScreechRingSpriteTemplate", "gSupersonicRingSpriteTemplate",
                    "gOctazookaBallSpriteTemplate"):
        # One translation on birth, then a stored callback after arrival.
        return ["linear", arg(4) - 1]
    if template in ("gPowderSnowSnowballSpriteTemplate", "gBlizzardIceCrystalSpriteTemplate",
                    "gSwirlingSnowballSpriteTemplate"):
        return ["fixed", snow_frames(env, argv, template == "gSwirlingSnowballSpriteTemplate"), 0]
    if template == "gSpikesSpriteTemplate":
        return ["fixed", arg(4) + 47, 0]
    if template == "gSwordsDanceBladeSpriteTemplate":
        return ["fixed", 54, 0]
    if template == "gLeerSpriteTemplate":
        return ["fixed", 16, 0]
    if template == "gRoarNoiseLineSpriteTemplate":
        return ["fixed", 13, 0]
    if template in ("gPinMissileSpriteTemplate", "gIcicleSpearSpriteTemplate"):
        return ["fixed", arg(4), 0]
    if template in ("gLinearStingerSpriteTemplate", "gSonicBoomSpriteTemplate", "gWaterGunDropletSpriteTemplate", "gAssistPawprintSpriteTemplate", "gSpinningBoneSpriteTemplate"):
        # AnimTranslateStinger / AnimWaterGunDroplet hand their flight to
        # StartAnimLinearTranslation with data[0] = args[4]: the spawn frame's
        # chained call runs the first step, and the call that finds data[0]
        # empty only swaps the stored destroy in.
        m = ["linear", arg(4)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template in ("gWaterGunProjectileSpriteTemplate", "gEggThrowSpriteTemplate"):
        # AnimThrowProjectile → TranslateAnimHorizontalArc: a plain countdown
        # of args[4], first step chained (`spawned`).
        m = ["count", arg(4)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gIceBallChunkSpriteTemplate":
        return ["fixed", arg(4) + 18, 0]
    if template == "gIceBallImpactShardSpriteTemplate":
        return ["fixed", 20, 0]
    if template in ("gBlackSmokeSpriteTemplate", "gBlackBallSpriteTemplate"):
        return ["fixed", arg(4), 0]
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
    if template == "gSpiderWebSpriteTemplate":
        return ["fixed", 52, 0]
    if template in ("gFirePlumeSpriteTemplate", "gLargeFlameSpriteTemplate", "gLargeFlameScatterSpriteTemplate"):
        return ["fixed", arg(2), 1]
    if template == "gEyeSparkleSpriteTemplate":
        return ["fixed", 20, 0]
    if template == "gWaterBubbleSpriteTemplate":
        return ["fixed", 21, 0]
    if template == "gRockFragmentSpriteTemplate":
        return ["count", arg(4)]
    if template == "gProtectSpriteTemplate":
        return ["fixed", arg(2) + 20, 0]
    if template == "gFalseSwipeSliceSpriteTemplate":
        return ["fixed", 57, 0]
    if template == "gFalseSwipePositionedSliceSpriteTemplate":
        return ["fixed", 17, 0]
    if template == "gOutrageFlameSpriteTemplate":
        return ["fixed", arg(2) + 1, 0]
    if template == "gSpinningHandOrFootSpriteTemplate":
        return ["fixed", arg(3) + 23, 0]
    if template == "gTriAttackTriangleSpriteTemplate":
        return ["fixed", 81, 0]
    if template == "gFireSpiralInwardSpriteTemplate":
        return ["fixed", 30, 0]
    if template == "gFireSpiralOutwardSpriteTemplate":
        return ["fixed", arg(2) + arg(3) + 1, 0]
    if template == "gFireSpinSpriteTemplate":
        return ["fixed", arg(3), 0]
    if template == "gFireBlastRingSpriteTemplate":
        return ["fixed", 73, 0]
    if template == "gFireBlastCrossSpriteTemplate":
        return ["fixed", arg(2) + 1, 0]
    if template == "gDragonRageFireSpitSpriteTemplate":
        return ["fixed", arg(4) + 1, 0]
    if template == "gDragonRageFirePlumeSpriteTemplate":
        return ["fixed", 26, 0]
    if template == "gHornHitSpriteTemplate":
        return ["fixed", min(max(arg(2), 2), 0x7F) - 1, 0]
    if template in ("gSharpTeethSpriteTemplate", "gClampJawSpriteTemplate"):
        return ["fixed", 2 * max(arg(5), 1) - 1, 0]
    if template in ("gVineWhipSpriteTemplate", "gSlamHitSpriteTemplate"):
        return ["fixed", 15, 0]
    if template == "gFurySwipesSpriteTemplate":
        return ["fixed", 16, 0]
    if template == "gLickSpriteTemplate":
        return ["fixed", 50, 0]
    if template == "gViceGripSpriteTemplate":
        return ["fixed", 26, 0]
    if template == "gSlashSliceSpriteTemplate":
        return ["fixed", 34, 0]
    if template == "gStompFootSpriteTemplate":
        return ["fixed", arg(2) + 25, 0]
    if template == "gFlyingSandCrescentSpriteTemplate":
        leftward = arg(3) != 0 and not env["attacker_is_player"]
        return ["sand", 304 if leftward else -64, 0, 0, 0,
                -arg(1) if leftward else arg(1), arg(2), leftward]
    if template == "gVoltTackleBoltSpriteTemplate":
        # spawned by AnimTask_VoltTackleBolt, not by a script
        return ["fixed", 13, 0]
    if template == "gSpinningSparkleSpriteTemplate":
        return ["fixed", 16, 0]
    if template in ("gLightScreenWallSpriteTemplate", "gReflectWallSpriteTemplate",
                    "gMagicCoatWallSpriteTemplate", "gMirrorCoatWallSpriteTemplate",
                    "gBarrierWallSpriteTemplate"):
        return ["light_wall", 0]
    if template == "gReflectSparkleSpriteTemplate":
        return ["fixed", 15, 0]
    if template == "gSpecialScreenSparkleSpriteTemplate":
        return ["fixed", 20, 0]
    if template == "gEndureEnergySpriteTemplate":
        return ["fixed", 24, 0]
    if template == "gSuperFangSpriteTemplate":
        return ["fixed", 9, 0]
    if template == "gMagentaHeartSpriteTemplate":
        return ["fixed", 58, 0]
    if template in ("gRevengeSmallScratchSpriteTemplate", "gRevengeBigScratchSpriteTemplate"):
        return ["fixed", 13, 0]
    if template == "gQuestionMarkSpriteTemplate":
        return ["fixed", 123, 0]
    if template == "gBentSpoonSpriteTemplate":
        return ["fixed", 188, 0]
    if template == "gKinesisZapEnergySpriteTemplate":
        return ["fixed", 43, 0]
    if template == "gFocusPunchFistSpriteTemplate":
        return ["fixed", 49, 0]
    if template == "gMegaPunchKickSpriteTemplate":
        return ["fixed", arg(3) + 23, 0]
    if template == "gHyperVoiceRingSpriteTemplate":
        return ["fixed", arg(0) - 1, 0]
    if template in ("gJumpKickSpriteTemplate", "gKarateChopSpriteTemplate", "gSnoreZSpriteTemplate"):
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
    if template in ("gSludgeProjectileSpriteTemplate", "gAcidPoisonBubbleSpriteTemplate"):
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
    if template in ("gMoonSpriteTemplate", "gMoonlightSparkleSpriteTemplate"):
        return ["moonlight"]
    if template == "gMilkBottleSpriteTemplate":
        return ["fixed", 103, 0]
    if template == "gSoftBoiledEggSpriteTemplate":
        return ["soft_boiled", False]
    if template == "gBellyDrumHandSpriteTemplate":
        return ["fixed", 9, 0]
    if template == "gFastFlyingMusicNotesSpriteTemplate":
        return ["fixed", 47, 0]
    if template == "gSlowFlyingMusicNotesSpriteTemplate":
        return ["fixed", 40, 0]
    if template == "gTearDropSpriteTemplate":
        return ["fixed", 32, 0]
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
        return ["fixed", arg(4), 0]
    if template == "gLeechSeedSpriteTemplate":
        return ["fixed", arg(4) + (10 + 2) + (60 + 2), 0]
    if template == "gSwirlingDirtSpriteTemplate":
        return ["fixed", arg(3), 0]
    if template == "gThoughtBubbleSpriteTemplate":
        return ["fixed", max(0, arg(1)) + 18, 0]
    if template == "gFollowMeFingerSpriteTemplate":
        return ["fixed", 179, 0]
    if template == "gMetronomeFingerSpriteTemplate":
        return ["fixed", 102, 0]
    if template == "gTauntFingerSpriteTemplate":
        return ["fixed", 45, 0]
    if template in ("gUproarRingSpriteTemplate", "gJaggedMusicNoteSpriteTemplate"):
        return ["fixed", 16, 0]
    if template == "gMovementWavesSpriteTemplate":
        return ["fixed", 1 + 32 * max(1, arg(2)), 0]
    if template == "gPencilSpriteTemplate":
        return ["fixed", 34 + 4 * 64, 0]
    if template == "gMimicOrbSpriteTemplate":
        return ["fixed", 16 + 25 + 1, 0]
    if template == "gBlockXSpriteTemplate":
        return ["fixed", 10 + 32 + 22 + 9 + 7 * 9 - 1, 0]
    if template == "gWhirlwindLineSpriteTemplate":
        return ["fixed", arg(3), 0]
    if template == "gGuardRingSpriteTemplate":
        return ["linear", 12]
    if template == "gForesightMagnifyingGlassSpriteTemplate":
        return ["fixed", 4 * (12 + 6) + (24 + 2) + (6 + 2) + 32, 0]
    if template == "gKnockOffStrikeSpriteTemplate":
        return ["fixed", 8, 0]
    if template == "gFallingCoinSpriteTemplate":
        return ["fixed", 2 * ((128 + 4) // 5) - 1, 0]
    if template == "gCoinThrowSpriteTemplate":
        dx = abs(anchor(env, 1)["x"] - anchor(env, 0)["x"]) + arg(2) - arg(0)
        return ["linear", (abs(dx) << 8) // max(1, arg(4)) - 1]
    if template == "gSmallBubblePairSpriteTemplate":
        return ["fixed", arg(2), 0]
    if template == "gDirtMoundSpriteTemplate":
        return ["fixed", max(0, arg(2)) + 1, 0]
    if template == "gDirtPlumeSpriteTemplate":
        return ["fixed", arg(5), 0]
    if template in ("gFlyBallUpSpriteTemplate", "gDiveBallSpriteTemplate"):
        y = pic_offset_y(env, 0, env["attacker_is_player"]) + arg(1)
        speed = distance = 0
        ticks = arg(2)
        dive = template == "gDiveBallSpriteTemplate"
        while distance < y + 32 + int(not dive) and ticks < 1024:
            ticks += 1
            speed += arg(3)
            distance += speed >> 8
        if dive:
            ticks += 22 + distance // max(1, speed >> 8) + 1
        return ["fixed", ticks - 1, 0]
    if template == "gBounceBallShrinkSpriteTemplate":
        return ["fixed", 24, 0]
    if template == "gDiveWaterSplashSpriteTemplate":
        return ["fixed", 23, 0]
    if template == "gRazorWindTornadoSpriteTemplate":
        return ["fixed", arg(6), 0]
    if template in ("gStockpileAbsorptionOrbSpriteTemplate", "gPowerAbsorptionOrbSpriteTemplate"):
        return ["fixed", arg(2) + 1, 0]
    if template == "gSharpenSphereSpriteTemplate":
        return ["fixed", 2 * sum(range(2, 17)) + 16, 0]
    if template == "gRockBlastRockSpriteTemplate":
        return ["fixed", arg(4) + 1, 0]
    if template == "gBonemerangSpriteTemplate":
        return ["fixed", 41, 0]
    if template == "gSprayWaterDropletSpriteTemplate":
        return ["fixed", 30, 0]
    if template == "gSmallDriftingBubblesSpriteTemplate":
        return ["fixed", 20, 0]
    if template == "gArmThrustHandSpriteTemplate":
        return ["fixed", arg(2), 0]
    if template in ("gEmberSpriteTemplate", "gEmberFlareSpriteTemplate"):
        return ["fixed", arg(4) + 1, 0]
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
    if template == "gHiddenPowerOrbSpriteTemplate":
        return ["hidden_power"]
    if template == "gHiddenPowerOrbScatterSpriteTemplate":
        x = anchor(env, 0)["x"]
        y = pic_offset_y(env, 0, env["attacker_is_player"])
        vx = SINE_TABLE_256[arg(0) & 255] * 10 >> 8
        vy = SINE_TABLE_256[(arg(0) + 64) & 255] * 7 >> 8
        count = 0
        while -16 <= x + vx <= 256 and -16 <= y + vy <= 160:
            x += vx
            y += vy
            count += 1
        return ["fixed", count, 0]
    if template == "gReversalOrbSpriteTemplate":
        return ["fixed", 2 * max(1, arg(0)) - 2, 0]
    if template == "gSporeParticleSpriteTemplate":
        return ["fixed", arg(3) - 1, 0]
    if template == "gAngelSpriteTemplate":
        return ["fixed", 99, 0]
    if template == "gDevilSpriteTemplate":
        return ["fixed", 89, 0]
    if template == "gPinkHeartSpriteTemplate":
        return ["fixed", 54, 0]
    if template == "gRedHeartBurstSpriteTemplate":
        return ["fixed", 40, 0]
    if template == "gRedHeartProjectileSpriteTemplate":
        return ["fixed", 95, 0]
    if template == "gRedHeartRisingSpriteTemplate":
        wait = max(arg(2) - 1, 0) if arg(2) > 0 else 0
        swapped_wait = wait + (1 if arg(2) > 0 else 0)
        acc, steps = 0, 0
        while True:
            acc = (acc + arg(1)) & 0xFFFF
            if acc >= 0x8000:
                acc -= 0x10000
            y2 = -((acc & 0xFFFF) >> 8)
            steps += 1
            if DISPLAY_HEIGHT + y2 <= 64:
                break
        return ["fixed", swapped_wait + steps - 1, 0]
    if template == "gShakeMonOrTerrainSpriteTemplate":
        return ["count", max(arg(2) - 1, 0)]
    if template == "gLetterZSpriteTemplate":
        ax = anchor(env, 0)["x"]
        init_x = ax - arg(0) if ax > anchor(env, 1)["x"] else ax + arg(0)
        sign = 1 if env["attacker_is_player"] else -1
        dx = sign * arg(2)
        acc = ((dx & 0xFFFF) - 0x10000 if (dx & 0xFFFF) >= 0x8000 else (dx & 0xFFFF))
        calls = 0
        while True:
            acc = (acc + dx) & 0xFFFF
            if acc >= 0x8000:
                acc -= 0x10000
            x2 = cdiv(acc, 2)
            calls += 1
            if ((init_x + x2) & 0xFFFF) > 240:
                return ["fixed", calls - 1, 0]
    if template == "gLeechLifeNeedleSpriteTemplate":
        m = ["linear", arg(2)]
        if m[1] > 0:
            m[1] -= 1
        return m
    if template == "gElectricPuffSpriteTemplate":
        duration = sum(frame["dur"] for frame in SPRITE_TABLE[template]["variants"][0])
        return ["fixed", duration + 1, 0]
    if template in ("gHealingBlueStarSpriteTemplate", "gExplosionSpriteTemplate", "gLightningSpriteTemplate"):
        # AnimSpriteOnMonPos destroys on the callback after the image reaches
        # END. AnimateSprites has already run once on the command frame.
        duration = sum(frame["dur"] for frame in SPRITE_TABLE[template]["variants"][0])
        return ["fixed", duration + 1, 1]
    if template == "gScratchSpriteTemplate":
        return ["fixed", 20, 0]
    if template == "gClawSlashSpriteTemplate":
        return ["fixed", 21, 0]
    if template in ("gCuttingSliceSpriteTemplate", "gAirCutterSliceSpriteTemplate"):
        # 20 motion callbacks, three countdowns, a callback swap, then destruction.
        return ["fixed", 25, 1]
    if template == "gToxicBubbleSpriteTemplate":
        return ["fixed", 21, 0]
    if template == "gFangSpriteTemplate":
        return ["fixed", 32, 0]
    if template == "gSludgeBombHitParticleSpriteTemplate":
        return ["fixed", arg(2) - 1, 0]
    if template == "gAcidPoisonDropletSpriteTemplate":
        return ["fixed", arg(4) + 1, 0]
    if template in ("gSilverWindBigSparkSpriteTemplate", "gSilverWindMediumSparkSpriteTemplate",
                    "gSilverWindSmallSparkSpriteTemplate"):
        speed = max(1, arg(3))
        return ["fixed", (264 + speed - 1) // speed, 0]
    if template in ("gSmogCloudSpriteTemplate", "gMistCloudSpriteTemplate"):
        return ["fixed", arg(3) - 1, 0]
    if template == "gOctazookaSmokeSpriteTemplate":
        return ["fixed", 15, 0]
    if template in ("gIngrainRootSpriteTemplate", "gIngrainOrbSpriteTemplate"):
        return ["fixed", arg(4) - 1, 0]
    if template == "gPoisonGasCloudSpriteTemplate":
        tx = anchor(env, 1)["x"]
        right = tx > anchor(env, 0)["x"]
        phase = (204 if right else 80) + 2 + 79 * 4
        x = tx + (SINE_TABLE_256[phase & 255] >> 3)
        return ["fixed", arg(0) + 80 + max(1, abs((256 if right else -16) - x) // 3), 0]
    if template == "gIceGroundSpikeSpriteTemplate":
        return ["fixed", 35, 0]
    if template == "gSunlightRaySpriteTemplate":
        return ["fixed", 61, 0]
    if template == "gWhirlpoolSpriteTemplate":
        return ["fixed", arg(3), 0]
    if template == "gRapidSpinSpriteTemplate":
        return ["fixed", abs(arg(3) - arg(2)) // max(1, abs(arg(5))), 0]
    if template == "gDragonDanceOrbSpriteTemplate":
        return ["fixed", 81, 0]
    if template in ("gAromatherapySmallFlowerSpriteTemplate", "gAromatherapyBigFlowerSpriteTemplate"):
        speed = max(1, arg(3))
        return ["fixed", (240 + 32 + speed - 1) // speed, 0]
    if template == "gBellSpriteTemplate":
        return ["fixed", 105, 0]
    if template == "gHealBellMusicNoteSpriteTemplate":
        return ["fixed", arg(4) + 1, 0]
    if template == "gPainSplitProjectileSpriteTemplate":
        return ["fixed", 19, 0]
    if template == "gWhiteHaloSpriteTemplate":
        return ["fixed", 99, 0]
    if template == "gOpeningEyeSpriteTemplate":
        return ["fixed", 88, 0]
    if template == "gEclipsingOrbSpriteTemplate":
        return ["fixed", 42, 0]
    if template in ("gIceCrystalSpiralInwardSmall", "gIceCrystalSpiralInwardLarge"):
        # Two samples at creation, then 28 more and a stored destroy callback.
        return ["linear", 30 - 2]
    if template in ("gIceCrystalHitLargeSpriteTemplate", "gIceCrystalHitSmallSpriteTemplate"):
        return ["fixed", affine_total_frames(template, 0) + 20, 0]
    if template == "gAngerMarkSpriteTemplate":
        return ["fixed", 17, 0]
    if template == "gPoisonBubbleSpriteTemplate":
        return ["fixed", 21, 0]
    if template in ("gLusterPurgeCircleSpriteTemplate", "gPsychUpSpiralSpriteTemplate"):
        return ["fixed", 121, 0]
    if template in ("gBlendThinRingExpandingSpriteTemplate", "gThinRingExpandingSpriteTemplate", "gThinRingShrinkingSpriteTemplate"):
        # AnimSpriteOnMonPos observes the end of the default 30-step affine
        # sequence on the following callback. END_ALT(1) sets the ended flag.
        return ["fixed", 31, 0]
    if template == "gBowMonSpriteTemplate":
        # AnimBowMon: args[0] picks the phase chain (Step1 6 linear + 4
        # rotation, Step2 4 linear, Step3 9 + 3 rotation, else Step4 now);
        # creation frame's AnimateSprites folds the first callback for 0..2.
        return ["fixed", {0: 12, 1: 6, 2: 12}.get(arg(0), 1), 0]
    if template == "gAbsorptionOrbSpriteTemplate":
        m = ["count", arg(3)]
        if m[1] > 0:
            m[1] -= 1
        return m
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
    if template == "gFallingRockSpriteTemplate":
        return ["fixed", 49, 0]
    if template == "gAncientPowerRockSpriteTemplate":
        return ["fixed", arg(3) + 1, 0]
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
    if template == "gConstrictBindingSpriteTemplate":
        return ["constrict", False, arg(3), 0]
    if template in ("gLockOnTargetSpriteTemplate", "gLockOnMoveTargetSpriteTemplate"):
        return ["lock_on", 0, template == "gLockOnTargetSpriteTemplate", 0]
    if template == "gConversionSpriteTemplate":
        return ["conversion"]
    if template == "gConversion2SpriteTemplate":
        return ["fixed", arg(2) + 33, 0]
    if template == "gPresentSpriteTemplate":
        return ["fixed", 110, 0]
    if template == "gPresentHealParticleSpriteTemplate":
        duration = sum(frame["dur"] for frame in SPRITE_TABLE[template]["variants"][0])
        return ["fixed", duration + 1, 0]
    if template == "gHelpingHandClapSpriteTemplate":
        return ["fixed", 59, 0]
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
        task = ["slide", arg(0), speed]
        return (task if task_step(task, env) else None, 0)
    # RunAffineAnimFromTaskData spends a callback on each FRAME delta, each
    # LOOP (including its final pass), and the terminating END. Main already
    # ran the first delta in the creation frame's RunTasks.
    affine = {
        "AnimTask_AttackerStretchAndDisappear": ((8,), 0),
        "AnimTask_DefenseCurlDeformMon": ((8, 8), 2),
        "AnimTask_StrongFrustrationGrowAndShrink": ((7, 7), 2),
        "AnimTask_StockpileDeformMon": ((12, 12, 12), 1),
        "AnimTask_SpitUpDeformMon": ((20, 20, 6, 3, 15, 13), 0),
        "AnimTask_SwallowDeformMon": ((20, 20, 6, 20, 20), 0),
        "AnimTask_GrowAndShrink": ((12, 24, 12), 0),
        "AnimTask_StretchAttackerUp": ((10, 10), 0),
        "AnimTask_StretchTargetUp": ((10, 10), 0),
        "AnimTask_MeditateStretchAttacker": ((16, 16, 8), 0),
        "AnimTask_ThrashMoveMonHorizontal": ((7, 7, 7, 7), 2),
        "AnimTask_UproarDistortion": ((4, 4, 4), 0),
    }
    if name in affine:
        if name == "AnimTask_UproarDistortion" and arg(0) not in (0, 1):
            return (None, 0)
        durations, repeats = affine[name]
        total = (sum(durations) + bool(repeats)) * (repeats + 1) + 1
        return (["fixed", total, 1], total)
    if name == "AnimTask_SlackOffSquish":
        return (["fixed", 56, 0], 56)
    if name == "AnimTask_ShakeAndSinkMon":
        return (["extra", "calls", {"left": max(arg(4), 1)}, True], 0)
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
        x6 = 0 if sign == 1 else 3
        state = 1
        crossed, x3, x6 = create_volt_bolt(env, sign, x3, x4, x5, x6)
        if not crossed:
            crossed, x3, x6 = create_volt_bolt(env, sign, x3, x4, x5, x6)
        if crossed:
            state = 2
        env["sprites_ref"].extend(env.pop("spawned", []))
        return (["volt", state, sign, 0, x3, x4, x5, x6], 0)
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
        return (None, 0)
    if name in ("SoundTask_PlayDoubleCry", "SoundTask_PlayCryWithEcho"):
        _CRY_SEEN[0] = True
        return (["fixed", CRY_HOLD_FRAMES, 0], CRY_HOLD_FRAMES)
    if name == "SoundTask_WaitForCry":
        total = CRY_HOLD_FRAMES if _CRY_SEEN[0] else 2
        return (["fixed", total, 0], total)
    if name in ("AnimTask_AnimateGustTornadoPalette", "AnimTask_RotateAuroraRingColors"):
        total = (arg(1 if name == "AnimTask_AnimateGustTornadoPalette" else 0) - 1) & 0xFFFF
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
        return (["fixed", 38 * hops - 1, 0, "splash"], 38 * hops - 1)
    if name == "AnimTask_SmokescreenImpact":
        # battle_anim_effects_3.c:1199-1207 (M1020): the init spawns the
        # four-quadrant puff on the target and destroys the task in the same
        # callback, so nothing is queued — and the quadrants are not in
        # `gAnimVisualTaskCount` either (the ROM makes them with
        # `CreateSprite`), so no `waitforvisualfinish` ever waits on them.
        return (None, 0)
    if name.startswith("AnimTask_ShakeMon"):
        if name == "AnimTask_ShakeMon2":
            if arg(0) not in (0, 1, 4, 6, 8):
                return (None, 0)
        elif arg(0) not in (0, 1):
            return (None, 0)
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
        if name == "AnimTask_BlendParticle" and total == 0:
            return (None, 0)
        total = max(0, total - 1)  # RunTasks follows the chained init in the creation frame.
        return (["fixed", total, 0], total)
    if name == "AnimTask_MetallicShine":
        return (["metal", 1], 96)
    if name == "AnimTask_ShakeTargetBasedOnMovePowerOrDmg":
        per = max(arg(1), 0) + 1
        total = max(arg(2), 1) * per
        return (["extra", "calls", {"left": total}, False], 0)
    if name == "AnimTask_ShakeTargetInPattern":
        total = max(arg(0), 0)
        return (["extra", "calls", {"left": total}, True], 0)
    if name == "AnimTask_DeepInhale":
        return (["fixed", 64, 0], 64)
    if name == "AnimTask_WindUpLunge":
        total = max(arg(3), 0) + max(arg(4), 0) + max(arg(6), 0) - 1
        return (["fixed", total, 0], total)
    if name == "AnimTask_PainSplitMovement":
        return (["calls", 13], 12)
    if name == "AnimTask_CreateSurfWave":
        return (["surf", 0], 139)
    if name == "AnimTask_StatusClearedEffect":
        return (["cure", 1], 90)
    if name == "AnimTask_MoveSeismicTossBg":
        return (["extra", "calls", {"left": 121}, True], 0)
    if name == "AnimTask_ScaleMonAndRestore":
        steps = max(arg(2), 1)
        return (["extra", "calls", {"left": 2 * steps}, False], 0)
    if name == "AnimTask_SwayMon":
        total = max(sway_total_calls(argv) - 1, 0)
        return ((["fixed", total, 0], total) if total > 0 else (None, 0))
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
            ret = 0 if attacker_is_player else 1
        elif name == "AnimTask_IsTargetPlayerSide":
            ret = 0  # single-battle default: target is the foe
        else:
            ret = 0  # not a contest / opposite sides
        return (["query", ret], 0)
    if name == "AnimTask_Conversion2AlphaBlend":
        return (["fixed", 63, 0], 63)
    if name == "AnimTask_Minimize":
        return (["fixed", 150, 0], 150)
    if name == "AnimTask_RolePlaySilhouette":
        return (["fixed", 39, 0], 39)
    if name == "AnimTask_SkillSwap":
        return (["fixed", 95, 0], 95)
    if name == "AnimTask_TransformMon":
        # Two directions, 15 mosaic levels held for three callbacks each,
        # plus swap and release. The first call is on the launch frame.
        return (["fixed", 2 * 15 * 3 + 1, 0], 91)
    if name == "AnimTask_MonToSubstitute":
        return (["extra", "mon_to_sub", {"phase": 1, "count": 1, "vel": 0, "slot": env["atk"]}], 0)
    if name == "AnimTask_SubstituteFadeToInvisible":
        return (["fixed", 50, 0], 50)
    if name == "AnimTask_IsHealingMove":
        return (["query", 1 if env.get("move_damage", 0) <= 0 else 0], 0)
    if name == "GetIsDoomDesireHitTurn":
        return (["query", 1 if env.get("turn", 0) == 2 else 0], 0)
    if name == "AnimTask_GetBattleTerrain":
        return (["query_arg", 0, env.get("battle_terrain", 0)], 0)
    if name == "AnimTask_GetRolloutCounter":
        dst = max(0, min(15, arg(0)))
        return (["query_arg", dst, env.get("rollout_counter", 1) - 1], 0)
    if name == "AnimTask_GetSeismicTossDamageLevel":
        dmg = env.get("move_damage", 0)
        return (["query", 0 if dmg < 33 else (1 if dmg < 66 else 2)], 0)
    if name == "AnimTask_GetTargetIsAttackerPartner":
        return (["query", 0], 0)
    if name == "AnimTask_GetTargetSide":
        return (["query", 0 if env["target_is_player"] else 1], 0)
    if name == "AnimTask_GetWeather":
        return (["query", env.get("anim_weather", 0)], 0)
    if name in ("AnimTask_InitAttackerFadeFromInvisible", "AnimTask_BlendBackground",
                "AnimTask_CopyPalFadedToUnfaded", "AnimTask_CopyPalUnfadedToBackup",
                "AnimTask_InitMementoShadow", "AnimTask_LoadMusicNotesPals",
                "AnimTask_MementoHandleBg", "AnimTask_SporeDoubleBattle",
                "AnimTask_SetAttackerInvisibleWaitForSignal",
                "AnimTask_PositionFissureBgOnBattler", "AnimTask_SetAnimTargetToBattlerTarget"):
        return (None, 0)
    if name == "AnimTask_SetCamouflageBlend":
        delay = max(arg(1), 0)
        steps = abs(arg(3) - arg(2))
        if delay == 0 and steps == 0:
            return (None, 0)
        total = max(0, delay + steps * (delay + 1) - 1)
        return (["fixed", total, 0] if total > 0 else None, total)
    if name == "AnimTask_BlendNonAttackerPalettes":
        delay = max(arg(0), 0)
        steps = abs(arg(2) - arg(1))
        if delay == 0 and steps == 0:
            return (None, 0)
        total = max(0, delay + steps * (delay + 1) - 1)
        return (["fixed", total, 0] if total > 0 else None, total)
    if name == "AnimTask_BlendPalInAndOutByTag":
        total = 2 * max(arg(2), 0) * max(arg(3), 1) * max(arg(4), 0)
        return ((["extra", "calls", {"left": total}, False], 0) if total > 0 else (None, 0))
    if name in ("AnimTask_CycleMagicalLeafPal", "AnimTask_MoveSkyUppercutBg"):
        return (["extra", "wait_i16", {"stop": -1}, True], 0)
    if name == "AnimTask_SeismicTossBgAccelerateDownAtEnd":
        return (["extra", "wait_eq", {"stop": 0xFFF}, True], 0)
    if name == "AnimTask_ShrinkTargetCopy":
        return (["extra", "shrink_copy", {"steps": max(arg(1), 1), "phase": 0}, False], 0)
    if name == "AnimTask_ConversionAlphaBlend":
        return (["extra", "conv_alpha", {"tick": 0, "alpha": 0, "phase": 0}, True], 0)
    if name == "AnimTask_StartSinAnimTimer":
        env["bargs"][7] = 0
        return (["extra", "sin_timer", {"left": s16(arg(0))}, False], 0)
    if name == "SoundTask_AdjustPanningVar":
        src = adjust_pan_py(env, arg(0))
        dst = adjust_pan_py(env, arg(1))
        mag = abs(s8(arg(2)))
        inc = mag if src < dst else (-mag if src > dst else 0)
        return (["extra", "adjust_pan", {"cur": src, "target": dst, "inc": inc, "wait": s16(arg(3)), "timer": 0}, True], 0)
    if name == "AnimTask_CreateRaindrops":
        return (["extra", "calls", {"left": max(arg(2), 1)}, True], 0)
    if name == "AnimTask_CreateSmallSolarBeamOrbs":
        return (["extra", "calls", {"left": 105}, True], 0)
    if name == "AnimTask_CurseStretchingBlackBg":
        return (["extra", "curse_bg", {"step": 0}, False], 0)
    if name == "AnimTask_FlashAnimTagWithColor":
        if fade[0] is None or not fade[0].active:
            fade[0] = PaletteFade(0, arg(4), arg(4))
        return (["extra", "flash_tag", {
            "timer": s16(arg(1)), "flags": s16(arg(1)), "flashes": s16(arg(2)),
            "amt1": arg(4), "amt2": arg(6), "phase": 0,
        }, False], 0)
    if name == "AnimTask_MoonlightEndFade":
        if fade[0] is None or not fade[0].active:
            fade[0] = PaletteFade(0, 0, 16)
        return (["extra", "moonlight_end", {"phase": 0, "timer": 0, "step": 0}, True], 0)
    if name == "AnimTask_MorningSunLightBeam":
        return (["extra", "morning_sun", {"phase": 0, "alpha": 0, "beam": 0, "delay": 0, "pan": adjust_pan_py(env, -64)}, False], 0)
    if name == "AnimTask_DrillPeckHitSplats":
        return (["extra", "drill_peck", {"angle": 0}, True], 0)
    if name == "AnimTask_AirCutterProjectile":
        a0, a1, a2 = s16(arg(0)), s16(arg(1)), s16(arg(2))
        if env["target_is_player"]:
            a0, a1 = -a0, -a1
            a2 = (a2 & ~1) if (a2 & 1) else (a2 | 1)
        ax = anchor(env, 0)["x"]
        tx = anchor(env, 1)["x"] + a0
        xdiff = abs(tx - ax)
        inv = cdiv(0x10000, a2 & ~1) if (a2 & ~1) else 0
        d5 = s16((xdiff * s16(inv)) >> 8)
        d6 = s16((d5 * 0x80) >> 8)
        return (["extra", "air_cutter", {
            "phase": 0, "timer": 0, "delay": s16(arg(3)), "count": 0,
            "pan": adjust_pan_py(env, -63), "children": [], "first_leg": s16(d5 - d6),
        }, False], 0)
    if name == "AnimTask_ElectricChargingParticles":
        return (["extra", "elec_charge", {
            "left": s16(arg(1)), "timer": 0, "interval": s16(arg(2)),
            "stage": 0, "scount": 0, "slimit": s16(arg(3)), "children": [],
        }, False], 0)
    if name == "AnimTask_ShockWaveProgressingBolt":
        ay = pic_offset_y(env, 0, env["attacker_is_player"])
        p1, p2 = adjust_pan_py(env, -64), adjust_pan_py(env, 63)
        return (["extra", "shock_bolt", {
            "state": 0, "timer": 0, "leg": 0, "y": ay, "ty": 4, "dir": -1, "tile": 7,
            "hold": 12, "pan": p1, "pan_step": cdiv(p2 - p1, 3), "children": [],
        }, True], 0)
    if name == "AnimTask_ShockWaveLightning":
        end_y = anchor(env, 1)["y"] + 32
        y = end_y
        while y > 16:
            y -= 32
        return (["extra", "shock_ltng", {"state": 0, "timer": 0, "y": y, "end_y": end_y, "children": []}, True], 0)
    if name == "AnimTask_Rollout":
        p1, p2 = adjust_pan_py(env, -64), adjust_pan_py(env, 63)
        steps = 32
        return (["extra", "rollout", {
            "state": 0, "counter": 0, "hold": 0, "steps": steps, "dirt_iv": 3,
            "pan": p1, "pan_step": cdiv(p2 - p1, steps), "children": [],
        }, False], 0)
    if name == "AnimTask_TormentAttacker":
        return (["extra", "torment", {
            "state": 0, "count": 0, "wait": 0, "aff": 0,
            "pan": adjust_pan_py(env, -64), "bubbles": 0,
        }, False], 0)
    if name == "AnimTask_LeafBlade":
        return (["extra", "leaf_blade", {"elapsed": 0}, False], 0)
    if name == "AnimTask_Hail":
        coords = [
            (PLAYER_ANCHOR[0], pic_offset_y(env, 0 if attacker_is_player else 1, True)),
            (ENEMY_ANCHOR[0], pic_offset_y(env, 1 if attacker_is_player else 0, False)),
        ]
        return (["extra", "hail", {"state": 0, "wait": 0, "sub": 0, "idx": 0, "delay": 0, "coords": coords, "children": []}, False], 0)
    if name == "AnimTask_WaterSport":
        ax = anchor(env, 0)["x"]
        sign = 1 if attacker_is_player else -1
        return (["extra", "water_sport", {
            "state": 0, "sign": sign, "timer": 0, "toggle": 0,
            "x": ax + sign * 8, "passes": 0, "landed": False, "children": [],
        }, False], 0)
    if name == "AnimTask_WaterSpoutLaunch":
        bx = anchor(env, 0)["x"]
        by = pic_offset_y(env, 0, attacker_is_player)
        return (["extra", "ws_launch", {
            "state": 0, "power": 3, "timer": 0, "wobble": 0, "squash": 0,
            "bx": bx, "by": by, "children": [],
        }, False], 0)
    if name == "AnimTask_WaterSpoutRain":
        xb = 136 if attacker_is_player else 16
        yb = 40 if attacker_is_player else 80
        return (["extra", "ws_rain", {
            "state": 0, "timer": 0, "spawned": 0, "total": 20,
            "y_base": yb, "sine": 0, "hit": False, "shook": False, "falls": [], "splats": [],
        }, False], 0)
    if name == "AnimTask_DigDownMovement":
        if arg(0) == 0:
            return (["extra", "dig_down", {"state": 0, "sine": 0, "rise": 0, "sub": 0}, True], 0)
        return (None, 0)
    if name == "AnimTask_DigUpMovement":
        return (["extra", "calls", {"left": 1 if arg(0) == 0 else 15}, False], 0)
    window_ticks = {"AnimTask_ScaryFace": 78, "AnimTask_HazeScrollingFog": 194, "AnimTask_MistBallFog": 121}
    if name in window_ticks:
        ticks = window_ticks[name]
        return (["window", 0, ticks, 3], ticks + 1)
    if name == "AnimTask_LoadSandstormBackground":
        return (["window", 0, 158, 2], 159)
    if name == "AnimTask_HeartsBackground":
        return (["hearts_bg", 0], 271)
    fixed_extra = {
        "AnimTask_AcidArmor": 109,
        "AnimTask_AttackerPunchWithTrace": 17,
        "AnimTask_BarrageBall": 58,
        "AnimTask_DoubleTeam": 130,
        "AnimTask_DragonDanceWaver": 75,
        "AnimTask_DrawFallingWhiteLinesOnAttacker": 64,
        "AnimTask_ExtremeSpeedImpact": 60,
        "AnimTask_ExtremeSpeedMonReappear": 28,
        "AnimTask_FakeOut": 16,
        "AnimTask_Flash": 40,
        "AnimTask_FrozenIceCube": 105,
        "AnimTask_GlareEyeDots": 89,
        "AnimTask_GrowAndGrayscale": 81,
        "AnimTask_GrudgeFlames": 88,
        "AnimTask_HelpingHandAttackerMovement": 61,
        "AnimTask_ImprisonOrbs": 79,
        "AnimTask_MoveHeatWaveTargets": 129,
        "AnimTask_NightmareClone": 84,
        "AnimTask_OdorSleuthMovement": 73,
        "AnimTask_SpeedDust": 133,
        "AnimTask_SpiteTargetShadow": 134,
        "AnimTask_TeeterDanceMovement": 161,
        "AnimTask_ThrashMoveMonVertical": 84,
        "AnimTask_Withdraw": 74,
    }
    if name in fixed_extra:
        return (["extra", "calls", {"left": fixed_extra[name]}, False], 0)
    if name == "AnimTask_VoltTackleAttackerReappear":
        return (["extra", "calls", {"left": 52}, True], 0)
    if name == "AnimTask_AlphaFadeIn":
        d0, d1 = abs(arg(2) - arg(0)), abs(arg(3) - arg(1))
        pairs = max(d0, d1) * 2 - (1 if d0 > d1 else 0)
        return (["extra", "calls", {"left": max(pairs, 1) * (max(arg(4), 0) + 1)}, False], 0)
    if name in ("AnimTask_AttackerFadeToInvisible", "AnimTask_AttackerFadeFromInvisible"):
        return (["extra", "calls", {"left": 16 * (max(arg(0), 0) + 1)}, False], 0)
    if name == "AnimTask_DestinyBondWhiteShadow":
        return (["extra", "calls", {"left": max(48, max(arg(0), 0) + 1) + 50}, False], 0)
    if name == "AnimTask_ExtrasensoryDistortion":
        return (["extra", "calls", {"left": 26}, False], 0)
    if name == "AnimTask_TransparentCloneGrowAndShrink":
        if arg(0) not in (0, 1):
            return (None, 0)
        return (["extra", "calls", {"left": 26}, False], 0)
    if name == "AnimTask_FacadeColorBlend":
        return (["extra", "calls", {"left": max(arg(1), 0) + 1}, False], 0)
    if name == "AnimTask_FlailMovement":
        if arg(0) not in (0, 1):
            return (None, 0)
        return (["extra", "calls", {"left": 42}, False], 0)
    if name == "AnimTask_MoveAttackerMementoShadow":
        top = pic_offset_y(env, 0, attacker_is_player) - 32 - 7
        limit = -12 if attacker_is_player else -64
        c1 = max(1, (top - limit) // 8 + 1)
        return (["extra", "calls", {"left": 56 + c1}, False], 0)
    if name == "AnimTask_MoveTargetMementoShadow":
        y_bot = anchor(env, 1)["y"] + 31
        top = pic_offset_y(env, 1, env["target_is_player"]) - 32 - 7
        start = -12 if env["target_is_player"] else -64
        c0 = max(1, (y_bot - start + 7) // 8)
        c1 = max(8, max(1, (top - start + 7) // 8))
        return (["extra", "calls", {"left": 5 + c0 + c1 + 48}, True], 0)
    if name == "AnimTask_NightShadeClone":
        return (["extra", "calls", {"left": 27 + max(arg(0), 0) + 16}, False], 0)
    if name == "AnimTask_RapinSpinMonElevation":
        side = 0 if arg(0) == 0 else 1
        var0 = anchor(env, side)["y"]
        d0, d2 = var0 + 36, max(0, var0 - 33)
        shrink = max(1, (d0 - d2) // max(arg(1), 1) + 1)
        return (["extra", "calls", {"left": 8 + shrink}, False], 0)
    if name == "AnimTask_RockMonBackAndForth":
        if arg(1) == 0 or arg(0) not in (0, 1):
            return (None, 0)
        a2 = max(0, min(2, arg(2)))
        return (["extra", "calls", {"left": max(arg(1), 1) * (4 * (8 - 2 * a2)) + 1}, False], 0)
    if name == "AnimTask_SketchDrawMon":
        return (["extra", "calls", {"left": 22 + 63 * 4}, False], 0)
    if name == "AnimTask_SkullBashPosition":
        if arg(0) == 0:
            return (["extra", "calls", {"left": 52}, False], 0)
        if arg(0) == 1:
            return (["extra", "calls", {"left": 9}, False], 0)
        return (None, 0)
    if name == "AnimTask_SmellingSaltsSquish":
        if arg(0) == 0 or arg(0) not in (0, 1) or arg(1) <= 0:
            return (None, 0)
        return (["extra", "calls", {"left": 13 * arg(1)}, False], 0)
    if name == "AnimTask_SquishAndSweatDroplets":
        if arg(1) <= 0 or arg(0) not in (0, 1):
            return (None, 0)
        return (["extra", "calls", {"left": 25 * arg(1) + 1}, False], 0)
    if name == "AnimTask_Teleport":
        return (["extra", "calls", {"left": 20 + (9 if attacker_is_player else 5)}, False], 0)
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
        restarted = [None, None]
        mon_bg = [False]   # sMonAnimTaskIdArray[0]: the monbg copy is live
        clear_mon_bg = [None]  # Task_ClearMonBg's own data[1] run counter
        clear_runs = [CLEAR_MON_BG_RUNS]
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
            "bargs": bargs,
            "sfx": sfx,
            "frame_ref": [0],
            "turn": turn,
            "spawned_tasks": [],
            "sprites_ref": sprites,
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
            restarted[player - 1] = at if se_until[player - 1] > at else None
            se_until[player - 1] = at + (SE_NEVER_ENDS if loops else frames)
        env["play_se"] = play_se

        def se_wait_step(tasks_done):
            nonlocal se_wait, se_until
            if not tasks_done:
                se_wait = 0
                return True
            if any(u > frame and t != frame for u, t in zip(se_until, restarted)):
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
            if clear_mon_bg[0] is not None and frame - clear_mon_bg[0] == clear_runs[0]:
                mon_bg[0] = False
            if env["hw_fade"][0] is not None:
                env["hw_fade"][0].tick()
            keep = []
            stalled_clear = clear_mon_bg[0] is not None and 2 <= frame - clear_mon_bg[0] <= clear_runs[0]
            for s in sprites:
                if stalled_clear:
                    keep.append(s)
                elif sprite_step(s[0], env):
                    keep.append(s)
                elif s[4]:
                    # DestroyAnimSprite's gAnimVisualTaskCount-- (M1035): the
                    # script's own gates only see it on the *next* frame.
                    deferred[0] += 1
            sprites[:] = keep
            if not stalled_clear and fade[0] is not None:
                fade[0].update()
            keep = []
            for t in visual_tasks:
                if (stalled_clear and (t[0][0] == "hshake" or t[0][-1] == "splash" or t[0][1] == "ws_rain" or t[1] == "battle_pal")) or task_step(t[0], env):
                    keep.append(t)
                else:
                    deferred[1] += 1
            visual_tasks = keep
            # sprites a task created this frame first step next frame
            sprites.extend(env.pop("spawned", []))
            visual_tasks.extend(env.pop("spawned_tasks", []))
        def tick_sound_tasks():
            nonlocal sound_tasks
            clearing = clear_mon_bg[0] is not None and 2 <= frame - clear_mon_bg[0] <= clear_runs[0]
            for st in sound_tasks:
                if clearing or (st.get("slide") and frame <= env.get("pan_block_through", 0)):
                    continue
                if "fire_blast" in st:
                    elapsed = 118 - st["remaining"]
                    st["remaining"] -= 1
                    if elapsed < 110 and elapsed % 11 == 0:
                        song = st["fire_blast"][0]
                        pan = adjust_pan_py(env, min(63, -64 + 2 * elapsed))
                    elif elapsed in (111, 117):
                        song = st["fire_blast"][1]
                        pan = adjust_pan_py(env, 63)
                    else:
                        continue
                    sfx.append((frame, song, pan))
                    play_se(song, frame)
                    continue
                if st["ticks"]:
                    st["ticks"] -= 1
                elif st["remaining"] > 0:
                    if not st.get("slide"):
                        pan = st["pan"]
                        if "pan_step" in st:
                            # Count callbacks since the initial play, including
                            # the initializer and this frame's previous passes.
                            steps = (frame - st["start"] + 1) // st["pan_period"]
                            delta = st["target"] - pan
                            shift = min(abs(delta), steps * st["pan_step"])
                            pan += shift if delta > 0 else -shift
                        sfx.append((frame, st["song"], pan))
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

        affine_batch_size = 0
        def exec_one():
            nonlocal affine_batch_size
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
                if template == "gDragonDanceOrbSpriteTemplate":
                    affine_batch_size += 2
                if template in ("gThunderboltOrbSpriteTemplate", "gSparkElectricityFlashingSpriteTemplate",
                                "gSpitUpOrbSpriteTemplate", "gNeedleArmSpikeSpriteTemplate", "gConversion2SpriteTemplate",
                                "gHiddenPowerOrbScatterSpriteTemplate", "gFirePlumeSpriteTemplate", "gOverheatFlameSpriteTemplate",
                                "gZapCannonSparkSpriteTemplate"):
                    affine_batch_size += 1
                side = num(args[1])
                argv = [num(v) for v in args[3:]]
                machine = sprite_machine(env, template, argv)
                # The fifth slot is `gAnimVisualTaskCount`'s own half: a sprite
                # `Cmd_createsprite` made counts, one a callback or task made
                # with `CreateSpriteAndAnimate` never does (M894's mini
                # twinkling stars, the eruption rocks and the volt bolts).
                sprites.append([machine, sprite_kind(template), side, template, True])
                if template == "gPerishSongMusicNoteSpriteTemplate":
                    if sum(s[3] == template for s in sprites) == 15:
                        env["resume_script"] = True
                if template == "gFlatterConfettiSpriteTemplate":
                    created = sum(s[3] == template for s in sprites)
                    if created in (17, 33):
                        env["resume_script"] = True
                    elif created == 38:
                        affine_batch_size = 8
                for i, v in enumerate(argv[:16]):
                    bargs[i] = v
                pc += 1
            elif op == "createvisualtask":
                name = args[0]
                if name == "AnimTask_MementoHandleBg":
                    env["gpu_wait"] = 1
                full_screen = name in ("AnimTask_HeartsBackground", "AnimTask_ScaryFace",
                                       "AnimTask_HazeScrollingFog", "AnimTask_MistBallFog", "AnimTask_LoadSandstormBackground")
                if full_screen or name in ("AnimTask_MetallicShine", "AnimTask_StatusClearedEffect",
                                           "AnimTask_CreateSurfWave", "AnimTask_MorningSunLightBeam"):
                    if not env.pop("window_loaded", False):
                        # VBlanks pass within the initializer before
                        # Cmd_createvisualtask increments its visual count.
                        # Attract interrupts the following heart sprite batch
                        # for one additional VBlank after loading the window.
                        wait_vblanks = 2 if name == "AnimTask_HeartsBackground" else 1
                        if name == "AnimTask_MorningSunLightBeam":
                            wait_vblanks = 0
                        block = 3 if full_screen else 2
                        if name == "AnimTask_LoadSandstormBackground":
                            block = 1
                        env.update(window_loaded=True, gpu_wait=wait_vblanks, pan_block_through=frame+block)
                        if wait_vblanks == 0:
                            env["resume_script"] = True
                        return
                if name in ("AnimTask_CreateSurfWave", "AnimTask_MorningSunLightBeam"):
                    env["bg_tail"] = frame + 1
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
                    if machine[0] == "extra" and len(machine) == 4:
                        cb1_steps = machine.pop()
                        alive = True
                        if cb1_steps:
                            alive = task_step(machine, env)
                        if alive:
                            alive = task_step(machine, env)
                        if alive:
                            visual_tasks.append([machine, 0])
                    elif machine[0] in ("shake", "calls", "bg3shake", "eruption", "hearts_bg", "window"):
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
                        visual_tasks.append([machine, "battle_pal" if name == "AnimTask_BlendBattleAnimPal" else 0])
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
                    wait = 0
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
                clear_runs[0] = 2 if entry_name in ("Move_COUNTER", "Move_NIGHTMARE") else CLEAR_MON_BG_RUNS
                clear_mon_bg[0] = frame if mon_bg[0] else None
                pc += 1
            elif op == "clearmonbg_static":
                if entry_name == "Move_MEMENTO":
                    env["gpu_wait"] = 1
                if entry_name == "DigSetUp":
                    # Resume on the second VBlank, after one skipped callback.
                    env["gpu_wait"] = 1
                pc += 1
            elif op == "createsoundtask" and args[0] == "SoundTask_FireBlast":
                sound_tasks.append({"fire_blast": args[1:3], "remaining": 118})
                pc += 1
            elif op == "createsoundtask" and args[0] == "SoundTask_LoopSEAdjustPanning":
                _, song, initial, target, step, count, pan_wait, wait_ticks = args
                initial = adjust_pan_py(env, initial)
                sfx.append((frame, song, initial))
                play_se(song, frame)
                if count > 1:
                    sound_tasks.append({"ticks": wait_ticks, "wait": wait_ticks,
                                        "remaining": count - 1, "song": song, "pan": initial,
                                        "target": adjust_pan_py(env, target), "pan_step": abs(step),
                                        "pan_period": pan_wait + 1, "start": frame})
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
            elif op == "changebg" and args[0] in (4, 5):
                env["resume_script"] = True
                pc += 1
            elif op in ("fadetobg", "fadetobgfromset", "restorebg"):
                # Task_FadeToBg is outside gAnimVisualTaskCount.
                extra = int(op == "fadetobg" and (args[0] in (4, 5) or
                            (args[0] == 2 and entry_name.startswith("Move_") and entry_name != "Move_SHADOW_BALL")))
                if op == "fadetobgfromset" and args[0] == 12:
                    extra = 1
                bg_fade[0] = {"out_done": frame + 19 + extra, "in_done": frame + 38 + extra}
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
                if aid == 7 and (args[1] & 0xFFFF) == 0xFFFF:
                    sprites[:] = [s for s in sprites if s[0][0] != "hidden_power"]
                    for s in sprites:
                        if s[0][0] == "constrict" and not s[0][1]:
                            s[0][1] = True
                            s[0][3] = 1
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
            env["frame_ref"][0] = frame
            if env.get("gpu_wait", 0):
                env["gpu_wait"] -= 1
                continue
            if affine_batch_size >= 8:
                affine_batch_size = 0
                continue
            affine_batch_size = 0
            deferred[0] = deferred[1] = deferred[2] = 0
            if not env.pop("resume_script", False) and not env.get("window_loaded", False):
                tick_tasks()
            if env.get("gpu_wait", 0):
                continue
            if env.get("bg_tail") == frame:
                tick_sound_tasks()
                continue
            if clear_mon_bg[0] is not None and 2 <= frame - clear_mon_bg[0] <= clear_runs[0]:
                if bg_fade[0] is not None:
                    bg_fade[0]["out_done"] += 1
                    bg_fade[0]["in_done"] += 1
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
                    if wait != 0 or not active or env.get("gpu_wait", 0) or env.get("resume_script"):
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


def retail_script_lines(text):
    """Select the US v1.0 assembly branch independently of the generator."""
    revision = 0
    active = []
    for line in text.splitlines():
        directive = line.partition("@")[0].strip()
        if directive.startswith(".if "):
            condition = re.fullmatch(r"\.if\s+REVISION\s*>=\s*(0[xX][\da-fA-F]+|\d+)", directive)
            if not condition:
                raise ValueError(f"unsupported animation script condition: {directive}")
            active.append(revision >= int(condition.group(1), 0))
        elif directive == ".else":
            active[-1] = not active[-1]
        elif directive == ".endif":
            active.pop()
        elif all(active):
            yield line
    if active:
        raise ValueError("unclosed animation script condition")


def layer2_decomp_fidelity(db, sample):
    """Re-parse random move labels from the decomp .s and compare."""
    text = SCRIPTS.read_text()
    # label -> raw command lines
    raw = {}
    current = None
    for line in retail_script_lines(text):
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
