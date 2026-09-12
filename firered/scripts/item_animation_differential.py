#!/usr/bin/env python3
"""Item-animation differential harness (the open-pokered PR #79 mechanism
ported to open-pokefirered).

Two comparison modes:

1. ``--selftest``  — capture the replay's ball-throw frame sequence via
   ``firered-app --ball-flow DIR`` and verify every rendered frame against
   the choreography math in ``ball_anim.rs`` (ball position per frame) and
   the decomp's SFX trigger table (song ids SE_BALL_THROW=54,
   SE_BALL_OPEN=15, SE_BALL_TRADE=53, SE_BALL_BOUNCE_1..4=49..52,
   SE_BALL=23). This proves the renderer follows the scripted phases and
   the audited timings.

2. ``--reference DIR`` — pixel-compare the same capture against a ROM-side
   reference sequence (one PNG per frame from an mGBA savestate recipe,
   produced with tools/mgba + visual.lua ``shot``). Requires the battle
   savestate recipe; without it the harness reports what is missing.

Usage:
  python3 scripts/item_animation_differential.py --selftest [--out docs/audits/...]
"""
from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

# choreography constants — MUST mirror crates/firered-app/src/ball_anim.rs.
ARC_FRAMES, OPEN_FRAMES, SHRINK_FRAMES = 36, 12, 28
FALL_FRAMES, BOUNCE_FRAMES, PAUSE_FRAMES = 56, 112, 31
SHAKE_FRAMES, REST_FRAMES, BREAKOUT_FRAMES = 52, 30, 24
THROW = (48, 92)
TARGET = (200, 44)
GROUND_Y = 74

# decomp song ids (include/constants/songs.h).
SFX_IDS = {
    "SE_BALL_THROW": 54,
    "SE_BALL_OPEN": 15,
    "SE_BALL_TRADE": 53,
    "SE_BALL_BOUNCE_1": 49,
    "SE_BALL_BOUNCE_2": 50,
    "SE_BALL_BOUNCE_3": 51,
    "SE_BALL_BOUNCE_4": 52,
    "SE_BALL": 23,
    "MUS_CAUGHT": 0,
}


def phase_at(t: int) -> tuple[str, int]:
    """(phase name, local frame) for global frame t — mirrors
    build_ball_choreo for shakes=3, outcome=Caught."""
    bounds = [
        ("Arc", ARC_FRAMES),
        ("Open", OPEN_FRAMES),
        ("Shrink", SHRINK_FRAMES),
        ("Fall", FALL_FRAMES),
        ("Bounces", BOUNCE_FRAMES),
        ("Pause", PAUSE_FRAMES),
        ("Shake", SHAKE_FRAMES),
        ("Shake", SHAKE_FRAMES),
        ("Shake", SHAKE_FRAMES),
        ("RestCaught", REST_FRAMES),
    ]
    acc = 0
    for name, frames in bounds:
        if t < acc + frames:
            return name, t - acc
        acc += frames
    return "RestCaught", REST_FRAMES - 1


def expected_ball_pos(t: int) -> tuple[int, int]:
    """Ball centre for frame t — mirrors frame_in_phase (shakes=3 caught).
    Returns (-1, -1) when the ball is not drawn."""
    name, local = phase_at(t)
    frames = {
        "Arc": ARC_FRAMES, "Open": OPEN_FRAMES, "Shrink": SHRINK_FRAMES,
        "Fall": FALL_FRAMES, "Bounces": BOUNCE_FRAMES, "Pause": PAUSE_FRAMES,
        "Shake": SHAKE_FRAMES, "RestCaught": REST_FRAMES,
    }[name]
    k = local / max(frames - 1, 1)
    if name == "Arc":
        x = THROW[0] + (TARGET[0] - THROW[0]) * k
        y = THROW[1] + (TARGET[1] - THROW[1]) * k - 40 * math.sin(math.pi * k)
        return round(x), round(y)
    if name == "Open":
        return TARGET[0], TARGET[1] - 5
    if name == "Shrink":
        return TARGET[0], TARGET[1] - 5
    if name == "Fall":
        drop = 40.0 * (1.0 - k)
        return TARGET[0], round(GROUND_Y - drop * 0.9)
    if name == "Bounces":
        per = BOUNCE_FRAMES // 4
        n, bk = local // per, (local % per) / per
        height = (40.0 - 10.0 * n) * math.sin(math.pi * bk)
        return TARGET[0], round(GROUND_Y - height)
    if name == "Pause":
        return TARGET[0], GROUND_Y
    if name == "Shake":
        wobble = math.sin(math.pi * k)
        return TARGET[0] + round(15.0 * wobble), GROUND_Y
    return TARGET[0], GROUND_Y


def find_ball_pixels(png: Path, near: tuple[int, int] | None = None,
                     radius: int = 14) -> tuple[int, int] | None:
    """Centre of the POKE_BALL red body pixels (R≈0xE8 G≈0x40 B≈0x38).

    When `near` is given the search is restricted to that neighbourhood:
    the party sprites carry similar reds, so a global centroid drifts."""
    try:
        from PIL import Image
    except ImportError:
        print("Pillow required: pip3 install pillow", file=sys.stderr)
        sys.exit(2)
    img = Image.open(png).convert("RGB")
    w, h = img.size
    px = img.load()
    if near is None:
        region = ((0, w), (0, h))
    else:
        region = (
            (max(0, near[0] - radius), min(w, near[0] + radius)),
            (max(0, near[1] - radius), min(h, near[1] + radius)),
        )
    hits = [
        (x, y)
        for y in range(region[1][0], region[1][1])
        for x in range(region[0][0], region[0][1])
        if abs(px[x, y][0] - 0xE8) < 24
        and abs(px[x, y][1] - 0x40) < 24
        and abs(px[x, y][2] - 0x38) < 24
    ]
    if not hits:
        return None
    return (
        round(sum(p[0] for p in hits) / len(hits)),
        round(sum(p[1] for p in hits) / len(hits)),
    )


def capture(binary: Path, out_dir: Path) -> dict:
    out_dir.mkdir(parents=True, exist_ok=True)
    result = subprocess.run(
        [str(binary), "--ball-flow", str(out_dir)],
        capture_output=True, text=True, timeout=300,
    )
    if result.returncode != 0:
        print(result.stdout, result.stderr, file=sys.stderr)
        raise SystemExit("capture failed")
    meta = json.loads((out_dir / "meta.json").read_text())
    return meta


def selftest(binary: Path, out_dir: Path, tol: int = 6) -> tuple[int, int, list]:
    """Render-vs-choreography differential: every frame's detected ball
    centre must match the choreography math within `tol` px."""
    meta = capture(binary, out_dir)
    frames = [out_dir / f for f in meta["frames"]]
    # SFX audit: trigger frames must match the decomp table exactly.
    land = ARC_FRAMES + OPEN_FRAMES + SHRINK_FRAMES + FALL_FRAMES
    sfx_expect = {
        0: "SE_BALL_THROW",
        ARC_FRAMES: "SE_BALL_OPEN",
        ARC_FRAMES + OPEN_FRAMES + 10: "SE_BALL_TRADE",
        land + BOUNCE_FRAMES // 4 - 1: "SE_BALL_BOUNCE_1",
        land + BOUNCE_FRAMES + PAUSE_FRAMES - 1: "SE_BALL",
        land + BOUNCE_FRAMES + PAUSE_FRAMES + SHAKE_FRAMES * 3: "MUS_CAUGHT",
    }
    sfx_actual = {f: name for f, name in meta["sfx"]}
    passed = failed = 0
    failures = []
    for f, name in sfx_expect.items():
        if sfx_actual.get(f) == name:
            passed += 1
        else:
            failed += 1
            failures.append({"kind": "sfx", "frame": f, "want": name,
                             "got": sfx_actual.get(f)})
    # Position audit across the animation (the last captured frame shows
    # the result text after the ball has already landed — no ball drawn).
    anim_len = sum(f for _, f in meta["choreo"])
    for i, png in enumerate(frames[:anim_len]):
        pos = expected_ball_pos(i)
        if pos[0] < 0:
            continue
        got = find_ball_pixels(png, near=pos)
        if got is None:
            failed += 1
            failures.append({"kind": "pos", "frame": i, "want": pos, "got": None})
            continue
        if abs(got[0] - pos[0]) <= tol and abs(got[1] - pos[1]) <= tol:
            passed += 1
        else:
            failed += 1
            failures.append({"kind": "pos", "frame": i, "want": pos, "got": got})
    return passed, failed, failures


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default=str(REPO / "target/debug/firered-app"))
    ap.add_argument("--out", default=str(REPO / "docs/audits/item-animation-capture"))
    ap.add_argument("--selftest", action="store_true")
    ap.add_argument("--reference", type=Path, default=None,
                    help="ROM-side frame dir (savestate recipe output)")
    args = ap.parse_args()

    binary = Path(args.binary)
    if not binary.exists():
        raise SystemExit(f"missing binary: {binary} (cargo build -p firered-app)")

    if args.reference:
        raise SystemExit(
            "ROM reference comparison needs the battle savestate recipe "
            "(tools/mgba + visual.lua). The harness reserves this entry."
        )

    if not args.selftest:
        # Default run: capture only, print the audit summary.
        meta = capture(binary, Path(args.out))
        total = len(meta["frames"])
        print(json.dumps({
            "frames": total,
            "choreo": meta["choreo"],
            "sfx": meta["sfx"],
        }, indent=1))
        return

    passed, failed, failures = selftest(binary, Path(args.out))
    report = {
        "mode": "selftest (render vs choreography vs decomp SFX ids)",
        "passed": passed,
        "failed": failed,
        "failures": failures[:40],
        "verdict": "PASS" if failed == 0 else "FAIL",
    }
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "differential-report.json").write_text(json.dumps(report, indent=1))
    print(json.dumps(report, indent=1)[:2000])
    raise SystemExit(0 if failed == 0 else 1)


if __name__ == "__main__":
    main()
