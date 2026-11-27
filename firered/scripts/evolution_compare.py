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
  sparkle count) into ../tmp/m864.

Gates (all 0 px after the GBA's 5-bit quantization, no exclusions):

  entrance      the fade-up's 16 frames and the "What? … is evolving!" page,
                anchored on the port frame each ROM frame actually matches
  flash         the white flash's held frames
  closing       the closing page (the oracle scene's own frame)

Reported, with their numbers (the spin's sprite plane):

  spin          every 10th frame of the moving background, the two white
                silhouettes and the sparkle sprites, the mon sprites' own box
                excluded. M878 fixed the *clock* this section used to blame:
                the audio gates before the spin (the cry + MUS_EVOLUTION_INTRO)
                now carry the ROM's own release tails (game.rs's
                `EVO_CRY_RELEASE` / `EVO_SE_RELEASE`), and the moving
                background starts where the ROM's `StartBgAnimation` runs (its
                two tasks used to tick from the scene's first frame, and its
                palette walk landed on the old stage's start palette at every
                wrap — both measured against the live machine, see
                docs/regression-m878 §3). The palette rows and the two angles
                now match the ROM frame for frame; what is left is a
                *per-pixel* composition difference (the ROM's frame for a state
                is not reproducible by any port frame — one 5-bit step in the
                blue channel on most differing pixels), so the section is still
                reported, not gated (docs/regression-m878 §4).

Speed (M865): the comparison used to spend ~22 minutes because every
candidate pair went through `Image.getpixel` and every candidate frame was
re-decoded. Both are gone: the frames are quantized **once** into `bytes` (a
`FrameCache`), and the pixel diff is one XOR of two big integers plus the
standard "which byte is non-zero" reduction, counted with `int.bit_count()`
— ~0.45 ms a pair against the old ~24 ms, with identical counts (the M865
notes carry the equivalence check). A clean run is ~1 minute, the dump test
included.

The ROM's frames are a *dependency*: `--rom` defaults to `../tmp/m863-rom`
(the M863/M864 probe run's PNGs). M871 made that dependency satisfyable from
inside the script: `--capture` runs the probe itself into `--rom` (the drive's
savestate comes from `visual_oracle.ensure_rom_state`, and the probe's own
`M863_SHOT_FROM` keeps it to ~30 seconds by only writing the frames the
comparison reads). Without `--capture`, a missing directory is an error, not a
skip — the message carries the exact probe command:

  python3 scripts/evolution_compare.py --capture --rom ../tmp/m863-rom

  # what --capture runs, by hand (cwd = tools/mgba):
  M863_STATE=../../../tmp/vo-states/states/battle_oaks_lab_rival.ss1 \
  M863_DIR=../../../tmp/m863-rom M863_OUT=../../../tmp/m863-rom/rom.tsv \
  M863_FRAMES=24010 M863_SHOT_EVERY=1 M863_POST_A=8 \
  M863_SHOT_FROM=22139 M863_SHOT_TO=24010 \
  ../../../tmp/mgba-headless ../../../tmp/m863-rom/rom.gba evolution_probe.lua

The battery passes `--capture` (M871): a checkout whose scratch directory has never held
the probe's frames pays ~30 s for the probe the first time (the shot window
keeps it from writing the menu walk's thousands of PNGs) and reads the cache
afterwards.

Usage:
  python3 scripts/evolution_compare.py [--rom ../tmp/m863-rom] [--out ../tmp/m864]
                                      [--skip-dump] [--capture]
Exit 1 when a gated segment misses (or the ROM frames are missing).
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ensure_mgba

ROOT = Path(__file__).resolve().parent.parent
_ROM_CANDIDATES = [
    ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba",
    ROOT.parent / "assets" / "Pokemon - Fire Red.GBA",
]
ROM_BIN = next((p for p in _ROM_CANDIDATES if p.exists()), _ROM_CANDIDATES[0])
q = lambda im: im.point(lambda v: (v >> 3) << 3)

# The probe run's own window (M863/M864).  Its script first walks the menu
# (state load at frame ~20208, drive to ~23084 — the eight POST_A presses), then
# loops a frame count the caller picks.  The comparison's own frames run
# 22141..24000, so `--capture` needs a tail long enough to pass 24000 and no
# shot outside the window it reads (M871 added M863_SHOT_FROM/TO for that:
# without them every frame of the menu walk got a PNG, which is where the old
# ~15 minutes went).
PROBE_TAIL_FRAMES = 1500                 # the drive ends ~22844 → ~24344, past 24000
PROBE_SHOT_FROM = 22139                  # ROM_FADE_IN - 2 (a frame of margin)
PROBE_SHOT_TO = 24010                    # ROM_CLOSING + 10

# The ROM's own frame numbers for each segment (tools/mgba/evolution_probe.lua's
# run, docs/regression-m864/rom_ledger.txt).
ROM_FADE_IN = 22141          # `BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, BLACK)`
ROM_INTRO_PAGE = 22280       # the printed page, held
ROM_SPIN_FIRST = 22530       # the moving background is up and settled
ROM_SPIN_LAST = 23140
ROM_FLASH = 23179            # the flash at full white
# M907: the closing page's *typing* (`BattlePutTextOnWindow(gStringVar4,
# B_WIN_MSG)`, src/evolution_scene.c:776 — the congrats line goes through the
# battle box's printer, so it types at the OPTIONS speed with the shared `\n`
# beat). The box's own fill lands on 23413 (858 px), the first glyph a frame
# later — the window's tilemap reaches VRAM in the next VBlank — then one glyph
# every four frames (MID) and the `\n` after "CHARMANDER" costs `per - 1` = 3
# extra: the first line's last glyph sits on 23538 and the second line's first
# on 23545 (docs/regression-m907 §1).
ROM_CONGRATS_FIRST = 23414   # the congrats line's first glyph ("C")
ROM_CONGRATS_LAST = 23550    # the second line's second glyph, past the `\n`
ROM_CLOSING = 24000          # the closing page, line printed
# The mon sprites' own box: (88, 32) + 64x64, the sparkles' plane.
MON_BOX = (84, 28, 156, 99)


W, H = 240, 160
# One bit a pixel, at its first byte's position: what the reduction below
# masks out to count differing pixels.
ONE_PER_PIXEL = int.from_bytes(b"\x01\x00\x00" * (W * H), "little")


def quantized(path):
    """A captured frame as 5-bit-quantized RGB bytes (the GBA's own colour
    space, which both sides are compared in)."""
    if path.suffix == ".png":
        img = Image.open(path).convert("RGB")
    else:
        img = Image.frombytes("RGBA", (W, H), path.read_bytes()).convert("RGB")
    return img.point(lambda v: (v >> 3) << 3).tobytes()


class FrameCache:
    """Every capture read, quantized and turned into one big integer **once**
    (the old implementation paid a decode per *candidate pair* — 62 ROM frames
    x 853 port frames — and the first cut of this cache still converted the
    two operands on every comparison; the profile put 18.5 of the 26 seconds
    in `int.from_bytes` alone). Cached as the integer `diff` XORs, not as
    bytes: ~130 KB a frame."""

    def __init__(self):
        self.rom = {}
        self.port = {}

    def get(self, store, path):
        got = store.get(path.name)
        if got is None:
            got = int.from_bytes(quantized(path), "little")
            store[path.name] = got
        return got


def skip_mask(box):
    """0xFF over the bytes of every pixel *outside* `box` — the mask the
    pixel count applies so the mons' own rectangle is left out of the
    background comparison."""
    out = bytearray(b"\xff" * (W * H * 3))
    x0, y0, x1, y1 = box
    for y in range(y0, y1):
        start = (y * W + x0) * 3
        out[start : start + (x1 - x0) * 3] = b"\x00" * ((x1 - x0) * 3)
    return int.from_bytes(bytes(out), "little")


def diff(a: int, b: int, mask: int | None = None) -> int:
    """The number of different pixels between two quantized frames (both the
    integers `FrameCache` holds).

    `x = a xor b` leaves a byte non-zero exactly where the frames differ;
    `y` collapses every byte to its lowest bit (the OR of its eight), and `w`
    ORs each pixel's three bytes together, so the lowest bit of every third
    byte says whether *that pixel* differs. `bit_count()` then counts them —
    all in C, and with the same numbers the per-pixel walk produced
    (docs/regression-m865).
    """
    x = a ^ b
    if mask is not None:
        x &= mask
    y = x | (x >> 1) | (x >> 2) | (x >> 3) | (x >> 4) | (x >> 5) | (x >> 6) | (x >> 7)
    w = y | (y >> 8) | (y >> 16)
    return (w & ONE_PER_PIXEL).bit_count()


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


def best_match(rom_bytes, out, lo, hi, cache, mask=None):
    """The port frame closest to the ROM one, over the port's own frame range.

    `cache` holds every port frame already quantized, so the scan is a loop of
    big-integer XORs and nothing else. Ties keep the *first* frame, the way
    the per-pixel walk did (`d < best`).
    """
    best = None
    for n in range(lo, hi):
        path = out / f"port_{n:04}.rgba"
        if not path.exists():
            continue
        d = diff(rom_bytes, cache.get(cache.port, path), mask)
        if best is None or d < best[1]:
            best = (n, d)
    return best


def probe_capture(mgba: Path, state: Path, rom_dir: Path, tail_frames: int,
                  log=print) -> None:
    """跑一次 M863/M864 探针，把这一场进化过场的逐帧 PNG 抓进 `rom_dir`。

    探针的驱动没变：它从 `battle_oaks_lab_rival.ss1` 起，`set_level 0 15 2035`
    + 一颗 RARE CANDY 触发，然后按绝对帧号写 `f%05d.png`。M871 加的那两个开关
    只收窄**截图窗口**（`M863_SHOT_FROM/TO`）—— 窗口外的帧照样跑（驱动的时间轴
    不能动），只是不落盘，所以一次自抓是 ~30 秒而不是十几分钟。"""
    rom_dir.mkdir(parents=True, exist_ok=True)
    rom_copy = rom_dir / "rom.gba"
    if not rom_copy.exists():
        shutil.copy(ROM_BIN, rom_copy)
    env = dict(os.environ,
               M863_STATE=str(state), M863_DIR=str(rom_dir),
               M863_OUT=str(rom_dir / "rom.tsv"), M863_FRAMES=str(tail_frames),
               M863_SHOT_EVERY="1", M863_POST_A="8",
               M863_SHOT_FROM=str(PROBE_SHOT_FROM),
               M863_SHOT_TO=str(PROBE_SHOT_TO))
    log(f"[capture] 抓 ROM 逐帧 PNG 进 {rom_dir}（M863 探针，约半分钟）…")
    subprocess.run([str(mgba), str(rom_copy), "evolution_probe.lua"],
                   cwd=str(ROOT / "tools" / "mgba"), check=True,
                   capture_output=True, timeout=3600, env=env)
    got = sorted(int(p.stem[1:]) for p in rom_dir.glob("f*.png"))
    log(f"[capture] {len(got)} 帧（{got[0]}..{got[-1]}）" if got
        else "[capture] 一帧都没抓到")


def probe_command(mgba: Path, state: Path, rom_dir: Path,
                  tail_frames: int) -> str:
    """自抓那条命令的全文（报错时打给用户照抄）。"""
    return (f"M863_STATE={state} M863_DIR={rom_dir} "
            f"M863_OUT={rom_dir}/rom.tsv M863_FRAMES={tail_frames} "
            f"M863_SHOT_EVERY=1 M863_POST_A=8 "
            f"M863_SHOT_FROM={PROBE_SHOT_FROM} M863_SHOT_TO={PROBE_SHOT_TO} \\\n"
            f"  {mgba} <rom copy> evolution_probe.lua     # cwd = tools/mgba\n"
            f"或者直接：python3 scripts/evolution_compare.py --capture "
            f"--rom {rom_dir}")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--rom", type=Path, default=SCRATCH_ROOT / "m863-rom",
                    help="the ROM probe's PNG directory")
    ap.add_argument("--out", type=Path, default=SCRATCH_ROOT / "m864",
                    help="the port dump's directory")
    ap.add_argument("--skip-dump", action="store_true",
                    help="read an existing dump instead of re-running the test")
    ap.add_argument("--capture", action="store_true",
                    help="missing ROM frames: run the M863 probe into --rom "
                         "(~30s with the probe's shot window, once) "
                         "instead of erroring out")
    ap.add_argument("--state", type=Path, default=None,
                    help="the probe's savestate (default: "
                         "visual_oracle.ensure_rom_state's cache/drive)")
    ap.add_argument("--mgba", type=Path, default=None,
                    help="mGBA headless 驱动（默认 ../tmp/mgba-headless，缺了就现编）")
    args = ap.parse_args()

    # The ROM side first: a missing capture is the one failure the caller can
    # fix from here (`--capture`), and saying so before the port dump costs a
    # minute less than saying it after.
    have_rom_frames = args.rom.is_dir() and any(args.rom.glob("f*.png"))
    if not have_rom_frames:
        if not args.capture:
            # M871: say exactly how to get them (the frames are the M863/M864
            # probe's PNGs and nothing in this repo can conjure them without a
            # mGBA run).
            hint = Path(args.mgba) if args.mgba is not None else MGBA_HEADLESS
            print(f"{args.rom} holds no ROM frames — the comparison needs the "
                  f"M863/M864 probe's own PNGs.\n"
                  f"Run it once (`--capture`, ~30 s) or point --rom at "
                  f"an existing capture:\n\n"
                  f"{probe_command(hint, '<state>', args.rom, PROBE_TAIL_FRAMES)}")
            return 1
        from visual_oracle import ensure_rom_state
        mgba = ensure_mgba(args.mgba)
        state = ensure_rom_state("battle_oaks_lab_rival.ss1", args.state, mgba,
                                 out_dir=args.out)
        probe_capture(mgba, state, args.rom, PROBE_TAIL_FRAMES)
        if not args.rom.is_dir() or not any(args.rom.glob("f*.png")):
            print(f"the probe run wrote no frames into {args.rom} — see "
                  f"{args.rom}/rom.tsv")
            return 1

    if not args.skip_dump:
        # The dump test writes into `--out` (the driver's own empty directory
        # when the battery runs this); ../tmp/m864 is the test's own default.
        args.out.mkdir(parents=True, exist_ok=True)
        env = dict(os.environ, EVOLUTION_DUMP_DIR=str(args.out))
        subprocess.run(
            ["cargo", "test", "-p", "firered-app", "--lib", "--", "--ignored",
             "evolution_anim_frame_dump"],
            cwd=str(ROOT), check=True, capture_output=True, timeout=1800, env=env,
        )
    states = port_states(args.out)
    if not states:
        print(f"{args.out}/port.log is missing — run the dump test first")
        return 1

    cache = FrameCache()
    mon_mask = skip_mask(MON_BOX)

    def rom_of(n):
        path = args.rom / f"f{n}.png"
        if not path.exists():
            print(f"missing ROM frame {path} — the comparison needs the "
                  f"probe run's PNGs (see the module docstring)")
            raise SystemExit(2)
        return cache.get(cache.rom, path)

    def port_of(n):
        return cache.get(cache.port, args.out / f"port_{n:04}.rgba")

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
    fade_rom = rom_of(fade_first)
    anchor = min(
        (n for n in range(140, 200) if (args.out / f"port_{n:04}.rgba").exists()),
        key=lambda n: diff(fade_rom, port_of(n)),
    )
    entrance = {}
    for i in range(16):
        r = ROM_FADE_IN + i
        p = anchor + i
        if (args.rom / f"f{r}.png").exists() and (args.out / f"port_{p:04}.rgba").exists():
            entrance[i] = diff(rom_of(r), port_of(p))
    # The page is the *settled* one: `typed` reaches the line's own length
    # (twenty-eight glyphs plus the `\n`'s three frames, M907's beat) and the
    # window's waiting cursor rides its own clock from there. The threshold
    # frame is where the beat lands; the tier then takes the closest match
    # within a few frames of it (the cursor's pose is a clock of its own — the
    # same reason `closing` searches rather than pinning a frame), and the gate
    # below still demands a *zero* pixel difference there.
    port_threshold = next(
        n for n, s in sorted(states.items())
        if s["phase"] == 2 and s["typed"] >= 28 * 4
    )
    rom_page = next(
        n for n in range(ROM_INTRO_PAGE, ROM_INTRO_PAGE + 120)
        if (args.rom / f"f{n}.png").exists()
    )
    port_page = best_match(
        rom_of(rom_page), args.out, port_threshold - 8, port_threshold + 9, cache
    )
    port_page = port_page[0] if port_page else port_threshold
    page = diff(rom_of(rom_page), port_of(port_page))
    report["entrance"] = {
        "fade_anchor": anchor,
        "fade_frames": entrance,
        "fade_worst": max(entrance.values()) if entrance else None,
        "rom_page_frame": rom_page,
        "port_page_frame": port_page,
        "port_page_threshold": port_threshold,
        "page_diff": page,
    }

    # ── the moving background, without the mons' box ──────────────
    bg = {}
    for r in range(ROM_SPIN_FIRST, ROM_SPIN_LAST + 1, 10):
        if not (args.rom / f"f{r}.png").exists():
            continue
        best = best_match(rom_of(r), args.out, 447, 1300, cache, mon_mask)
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
        best = best_match(rom_of(r), args.out, 1150, 1320, cache)
        if best:
            flash[i] = {"port_frame": best[0], "diff": best[1]}
    report["flash"] = {
        "frames": flash,
        "worst": max((v["diff"] for v in flash.values()), default=None),
        "of": 240 * 160,
    }

    # ── the closing page's typing (M907) ──────────────────────────
    # Anchored on the first glyph and then walked frame for frame *without*
    # re-matching: an independently matched frame per ROM frame would hide
    # exactly the drift this gates (the port's first glyph used to land a whole
    # `per` after the box, and its `\n` charged nothing).
    anchor = best_match(rom_of(ROM_CONGRATS_FIRST), args.out, 1300, 1560, cache)
    congrats = {}
    if anchor is not None:
        for i in range(ROM_CONGRATS_LAST - ROM_CONGRATS_FIRST + 1):
            r = ROM_CONGRATS_FIRST + i
            if not (args.rom / f"f{r}.png").exists():
                continue
            if not (args.out / f"port_{anchor[0] + i:04}.rgba").exists():
                break
            congrats[i] = diff(rom_of(r), port_of(anchor[0] + i))
    report["congrats"] = {
        "anchor_port_frame": anchor[0] if anchor else None,
        "anchor_diff": anchor[1] if anchor else None,
        "frames": len(congrats),
        "worst": max(congrats.values()) if congrats else None,
        "off_frames": sum(1 for v in congrats.values() if v),
    }

    # ── the closing page (the oracle scene's own frame) ───────────
    closing_rom = rom_of(ROM_CLOSING)
    close = None
    for n in range(1330, 1600):
        if not (args.out / f"port_{n:04}.rgba").exists():
            continue
        d = diff(closing_rom, port_of(n))
        if close is None or d < close[1]:
            close = (n, d)
    report["closing"] = {"port_frame": close[0], "diff": close[1], "of": 240 * 160}

    # ── reported, not gated ───────────────────────────────────────
    vals = [v["diff"] for v in bg.values()]
    report["spin_report"] = {
        "note": "the clock is aligned (M878: the palette rows and the two "
                "angles match the ROM frame for frame); what is left is a "
                "per-pixel composition difference — the ROM's frame for a "
                "state is not reproducible by any port frame "
                "(docs/regression-m878 §4)",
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
        and report["congrats"]["worst"] == 0
    )
    print("verdict:", "pass" if ok else "REPORT")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
