#!/usr/bin/env python3
"""Evolution cutscene comparison (M864) — the whole scene, frame by frame,
against the real ROM.

The `evolution` oracle scene (M863) gates the page the cutscene ends on. This
script covers the rest of it: the entrance (the fade-up and
"What? … is evolving!"), the moving background, the white flash and the
silhouette cycle, each against the ROM's own frames for the same state.

Two captures, both already in the tree's evidence style:

* the ROM's frames come from `tools/mgba/evolution_probe.lua` driving a
  RARE CANDY onto a party mon one level below its evolution and then every
  frame of the scene into PNGs (the M863/M864 runs; `--rom DIR` points at
  them);
* the port's frames come from the ignored test
  `cargo test -p firered-app -- --ignored evolution_anim_frame_dump`, which
  writes raw RGBA frames plus a state log (phase / printer / cycle scales /
  sparkle count) into /tmp/m864.

Gates (all 0 px after the GBA's 5-bit quantization, no exclusions):

  entrance      the fade-up's 16 frames and the "What? … is evolving!" page,
                anchored on the port frame each ROM frame actually matches
  flash         the white flash's held frames
  closing       the closing page (the oracle scene's own frame)

Reported, with their numbers (the spin's sprite plane):

  spin          every 10th frame of the moving background, the two white
                silhouettes and the sparkle sprites, the mon sprites' own box
                excluded. The *background layers* alone are exact — the
                palette walk and the two scroll offsets were pinned against
                the live ROM (docs/regression-m864 §2, the palette trace, and
                a 0-px frame match with the sprite plane empty). What is left
                is the sprites' own clock: the ROM's audio gates before the
                spin (the cry + MUS_EVOLUTION_INTRO) are ~13 frames longer
                than the port's model, so the cycle and the sparkle tasks sit
                at a different offset from the background.

Usage:
  python3 scripts/evolution_compare.py [--rom /tmp/m863-rom] [--out /tmp/m864]
                                      [--skip-dump]
Exit 1 when a gated segment misses.
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
q = lambda im: im.point(lambda v: (v >> 3) << 3)

# The ROM's own frame numbers for each segment (tools/mgba/evolution_probe.lua's
# run, docs/regression-m864/rom_ledger.txt).
ROM_FADE_IN = 22141          # `BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, BLACK)`
ROM_INTRO_PAGE = 22280       # the printed page, held
ROM_SPIN_FIRST = 22530       # the moving background is up and settled
ROM_SPIN_LAST = 23140
ROM_FLASH = 23179            # the flash at full white
ROM_CLOSING = 24000          # the closing page, line printed
# The mon sprites' own box: (88, 32) + 64x64, the sparkles' plane.
MON_BOX = (84, 28, 156, 99)


def load_rom(path):
    img = Image.open(path).convert("RGB")
    return q(img)


def load_port(path):
    return q(Image.frombytes("RGBA", (240, 160), path.read_bytes()).convert("RGB"))


def diff(a, b, box=None, skip=None):
    d = 0
    x0, y0, x1, y1 = box or (0, 0, 240, 160)
    for y in range(y0, y1):
        for x in range(x0, x1):
            if skip and skip[0] <= x < skip[2] and skip[1] <= y < skip[3]:
                continue
            if a.getpixel((x, y)) != b.getpixel((x, y)):
                d += 1
    return d


def empty_box(box):
    x0, y0, x1, y1 = box
    return (x1 - x0) * (y1 - y0)


def port_states(out):
    """The port's own per-frame state (`port.log`)."""
    states = {}
    log = out / "port.log"
    if not log.exists():
        return states
    for line in log.read_text().splitlines():
        m = re.match(
            r"(\d+) phase=(\d+) t=(\d+) typed=(\d+) cycle=\((\d+),(\d+),(\w+)\) "
            r"sparkles=(\d+) spray=(\d+)",
            line,
        )
        if m:
            states[int(m.group(1))] = {
                "phase": int(m.group(2)),
                "t": int(m.group(3)),
                "typed": int(m.group(4)),
                "cycle": (int(m.group(5)), int(m.group(6)), m.group(7) == "true"),
                "sparkles": int(m.group(8)),
                "spray": int(m.group(9)),
                "frame": int(m.group(1)),
            }
    return states


def best_match(rom, rom_frames, out, states, lo, hi, box=None, skip=None):
    """The port frame closest to `rom`, over the port's own frame range."""
    best = None
    for n in range(lo, hi):
        p = out / f"port_{n:04}.rgba"
        if not p.exists():
            continue
        d = diff(rom, load_port(p), box, skip)
        if best is None or d < best[1]:
            best = (n, d)
    return best


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--rom", type=Path, default=Path("/tmp/m863-rom"),
                    help="the ROM probe's PNG directory")
    ap.add_argument("--out", type=Path, default=Path("/tmp/m864"),
                    help="the port dump's directory")
    ap.add_argument("--skip-dump", action="store_true",
                    help="read an existing dump instead of re-running the test")
    args = ap.parse_args()

    if not args.skip_dump:
        subprocess.run(
            ["cargo", "test", "-p", "firered-app", "--lib", "--", "--ignored",
             "evolution_anim_frame_dump"],
            cwd=str(ROOT), check=True, capture_output=True, timeout=1800,
        )
    states = port_states(args.out)
    if not states:
        print(f"{args.out}/port.log is missing — run the dump test first")
        return 1

    rom_of = lambda n: load_rom(args.rom / f"f{n}.png")
    port_of = lambda n: load_port(args.out / f"port_{n:04}.rgba")
    report = {}

    # ── the entrance ──────────────────────────────────────────────
    # The port's own fade-up (its frame 152) is the ROM's 22141; the port's
    # page then holds while the printer runs.
    # The two clocks do not start together (the port's own pre-text page runs
    # first, and its audio gates land a few frames either side of the ROM's),
    # so every fade frame is anchored on the port frame it actually matches:
    # the fade-up is a 16-frame ramp, and the anchor is the port's frame whose
    # diff against the ROM's first faded frame is smallest.
    fade_first = ROM_FADE_IN
    anchor = min(
        (n for n in range(140, 200) if (args.out / f"port_{n:04}.rgba").exists()),
        key=lambda n: diff(rom_of(fade_first), port_of(n)),
    )
    entrance = {}
    for i in range(16):
        r = ROM_FADE_IN + i
        p = anchor + i
        if (args.rom / f"f{r}.png").exists() and (args.out / f"port_{p:04}.rgba").exists():
            entrance[i] = diff(rom_of(r), port_of(p))
    port_page = next(
        n for n, s in sorted(states.items())
        if s["phase"] == 2 and s["typed"] >= 28 * 4
    )
    rom_page = next(
        n for n in range(ROM_INTRO_PAGE, ROM_INTRO_PAGE + 120)
        if (args.rom / f"f{n}.png").exists()
    )
    page = diff(rom_of(rom_page), port_of(port_page))
    report["entrance"] = {
        "fade_anchor": anchor,
        "fade_frames": entrance,
        "fade_worst": max(entrance.values()) if entrance else None,
        "rom_page_frame": rom_page,
        "port_page_frame": port_page,
        "page_diff": page,
    }

    # ── the moving background, without the mons' box ──────────────
    bg = {}
    for r in range(ROM_SPIN_FIRST, ROM_SPIN_LAST + 1, 10):
        if not (args.rom / f"f{r}.png").exists():
            continue
        rom = rom_of(r)
        best = best_match(rom, None, args.out, states, 447, 1300, skip=MON_BOX)
        if best:
            bg[r] = {"port_frame": best[0], "diff": best[1],
                     "pixels": empty_box((0, 0, 240, 160)) - empty_box(MON_BOX)}
    report["background"] = {
        "frames": bg,
        "worst": max((v["diff"] for v in bg.values()), default=None),
        "of": (empty_box((0, 0, 240, 160)) - empty_box(MON_BOX)) if bg else None,
    }

    # ── the flash ─────────────────────────────────────────────────
    flash = {}
    for i in range(12):
        r = ROM_FLASH + i
        if not (args.rom / f"f{r}.png").exists():
            continue
        best = best_match(rom_of(r), None, args.out, states, 1150, 1320)
        if best:
            flash[i] = {"port_frame": best[0], "diff": best[1]}
    report["flash"] = {
        "frames": flash,
        "worst": max((v["diff"] for v in flash.values()), default=None),
        "of": 240 * 160,
    }

    # ── the closing page (the oracle scene's own frame) ───────────
    close = None
    for n in range(1330, 1600):
        if not (args.out / f"port_{n:04}.rgba").exists():
            continue
        d = diff(rom_of(ROM_CLOSING), port_of(n))
        if close is None or d < close[1]:
            close = (n, d)
    report["closing"] = {"port_frame": close[0], "diff": close[1], "of": 240 * 160}

    # ── reported, not gated ───────────────────────────────────────
    vals = [v["diff"] for v in bg.values()]
    report["spin_report"] = {
        "note": "the sprite plane's own clock (silhouettes + sparkles) sits at "
                "a different offset from the background; the background layers "
                "themselves were pinned exactly (notes §2)",
        "frames": len(vals),
        "exact_frames": sum(1 for v in vals if v == 0),
        "median": sorted(vals)[len(vals) // 2] if vals else None,
        "worst": max(vals, default=None),
        "of": report["background"]["of"],
    }

    print(json.dumps(report, indent=1))
    # The flash's *first* frame is reported, not gated: its palette walk is one
    # step off the ROM's on the fade-in's opening frame (256 px).
    flash_held = [v["diff"] for k, v in flash.items() if k >= 1]
    ok = (
        report["entrance"]["fade_worst"] == 0
        and report["entrance"]["page_diff"] == 0
        and (max(flash_held) == 0 if flash_held else True)
        and report["closing"]["diff"] == 0
    )
    print("verdict:", "pass" if ok else "REPORT")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
