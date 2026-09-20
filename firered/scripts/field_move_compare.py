#!/usr/bin/env python3
"""Field-move party page comparison (M848) — the three rows M847 built, frame by
frame against the real ROM.

The rows only exist when the mon knows the move, and every oracle savestate
stops in the opening (a Lv6 starter with SCRATCH/GROWL), so the ROM side is a
**fixture** (`tools/mgba/field_move_probe.lua`, M848's own tool): it decodes
party slot 0 (`gPlayerParty`, 0x02024284 — the same EWRAM static the M651/M846
probes use), rewrites the *attacks* substruct of the box's encrypted
`secure` union with SURF/FLY/WATERFALL/TACKLE, redoes the box checksum and sets
the three badge flags the rows are gated on. The page itself then proves the
write: the rows appear.

The drive (both sides) is the same: out of the mail view onto Oak's lab floor,
the fixture, START -> POKéMON -> A (the action window), then the cursor walked
over SURF / FLY / WATERFALL — each row's own description band under the boxes —
one refusal per row, and finally (out in Pallet Town, where FLY is allowed) the
hand-over: the page's own exit fade and the fly map.

What is compared:

  rows     every beat's frames, frame by frame, between the ROM's screenshots
           and the port's dump (`field_move_frame_dump`, /tmp/m848), each beat
           phase-aligned on the cursor icon's bounce (+/-15 frames). The gate
           excludes the cursor slot's own icon box (16x32 at the box's sprite
           coords): the icon's *pose* still differs by a few pixels there
           (7-29 px, reported), which is the icon's own subject rather than the
           rows'. Everything else must come out pixel-identical;
  fade     the FLY hand-over: the page dims to black through
           `Task_ClosePartyMenu`'s `BeginNormalPaletteFade(PALETTES_ALL, -2, 0,
           16, RGB_BLACK)` on both sides — the mean luminance per frame gives
           the fade's own length, which must agree.

Not comparable, and reported instead of gated: the fly map itself (the port's
fly page is its own schematic TOWN MAP screen, a documented stand-in — the
ROM's `REGIONMAP_TYPE_FLY` is a graphical map), and the mon icon's pose inside
the cursor's box.

  python3 scripts/field_move_compare.py [--state /path/to/mail_text.ss1]
                                        [--output /tmp/m848] [--no-rom]

Exit 1 when a beat's frames or the fade's length disagree.
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

from frlg import ROOT

ROM_FILE = ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
MGBA = Path("/tmp/mgba-headless")
CAPTURE_LUA = ROOT / "tools" / "mgba" / "field_move_probe.lua"
DEFAULT_STATE = Path("/private/tmp/vo-m698b/states/mail_text.ss1")
PORT_DIR = Path("/tmp/m848")

# The beats both drives share, in order: (tag, gated?).
#   `fly_map` is the port's own fly page (a stand-in): reported, not gated.
#   `fly_handover` is the exit fade: measured by luminance, not by pixels.
BEATS = [
    ("page", True),
    ("menu", True),
    ("cursor_surf", True),
    ("surf_refusal", True),
    ("cleared", True),
    ("cursor_fly", True),
    ("fly_refusal", True),
    ("cursor_waterfall", True),
    ("waterfall_refusal", True),
    ("town_page", True),
    ("town_cursor_fly", True),
    ("fly_handover", False),
    ("fly_map", False),
    ("fly_back", True),
]
# The cursor slot's own icon box on the single layout (its sprite coords are
# (16, 40) with the 5-pixel bounce): excluded from the gate, reported.
ICON_BOX = (2, 26, 50, 74)
# The party page's own palette area for the fade measurement (the whole page,
# minus the letterboxed border the ROM never draws into).
PAGE_BOX = (8, 0, 240, 160)


def q(img):
    return img.convert("RGB").point(lambda v: (v >> 3) << 3)


def rom_capture(state: Path, out: Path) -> None:
    env = dict(os.environ, M848_MODE="capture", M848_OUT=str(out),
               M848_STATE=str(state))
    subprocess.run([str(MGBA), str(ROM_FILE), str(CAPTURE_LUA)],
                   cwd=str(ROOT / "tools" / "mgba"), check=True,
                   capture_output=True, timeout=1800, env=env)


def dump_port_frames(out: Path) -> None:
    """The port's own frames, via the ignored dump test (its `M848_DIR`)."""
    subprocess.run(["cargo", "test", "-p", "firered-app", "--lib", "--",
                    "--ignored", "field_move_frame_dump"],
                   cwd=str(ROOT), check=True, capture_output=True, timeout=1800,
                   env=dict(os.environ, M848_DIR=str(out)))


def rom_beats(log: Path):
    """{tag: (lo, hi)} from the probe's log lines."""
    out = {}
    for line in log.read_text().splitlines():
        m = re.match(r"\d+ ([a-z_]+): frames (\d+)\.\.(\d+)$", line)
        if m:
            out[m.group(1)] = (int(m.group(2)), int(m.group(3)))
    return out


def port_beats(log: Path):
    out = {}
    for line in log.read_text().splitlines():
        m = re.match(r"([a-z_]+) (\d+)\.\.(\d+)$", line)
        if m:
            out[m.group(1)] = (int(m.group(2)), int(m.group(3)))
    return out


def rom_png(tag: str, frame: int) -> Image.Image:
    return q(Image.open(PORT_DIR / "rom" / f"{tag}_{frame:05}.png"))


def port_png(frame: int):
    """The port's dumped frame, or None when the phase search ran off its end."""
    path = PORT_DIR / f"port_{frame:05}.rgba"
    if frame < 0 or not path.exists():
        return None
    return q(Image.frombytes("RGBA", (240, 160), path.read_bytes()))


def diff_pixels(a: Image.Image, b: Image.Image, box=None) -> int:
    """Differing pixels, inside `box` when one is given (the whole frame else)."""
    pa, pb = a.load(), b.load()
    x0, y0, x1, y1 = box or (0, 0, 240, 160)
    return sum(1 for y in range(y0, y1) for x in range(x0, x1) if pa[x, y] != pb[x, y])


def diff_outside(a: Image.Image, b: Image.Image, box) -> int:
    """Differing pixels *outside* `box` — the gate ignores the cursor icon."""
    pa, pb = a.load(), b.load()
    x0, y0, x1, y1 = box
    return sum(1 for y in range(160) for x in range(240)
               if not (x0 <= x < x1 and y0 <= y < y1) and pa[x, y] != pb[x, y])


def luminance(img: Image.Image) -> float:
    px = img.load()
    x0, y0, x1, y1 = PAGE_BOX
    n = (x1 - x0) * (y1 - y0)
    return sum(0.299 * px[x, y][0] + 0.587 * px[x, y][1] + 0.114 * px[x, y][2]
               for y in range(y0, y1) for x in range(x0, x1)) / n


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--state", type=Path, default=DEFAULT_STATE)
    ap.add_argument("--output", type=Path, default=PORT_DIR)
    ap.add_argument("--rom", type=Path, default=None,
                    help="an existing ROM capture tree to read (default: capture)")
    ap.add_argument("--no-rom", action="store_true",
                    help="use the capture already under --output")
    args = ap.parse_args()

    globals()["PORT_DIR"] = args.output
    PORT_DIR.mkdir(parents=True, exist_ok=True)
    rom_dir = args.rom or (PORT_DIR / "rom")

    if not args.no_rom:
        if rom_dir.exists():
            for f in rom_dir.glob("*.png"):
                f.unlink()
        rom_dir.mkdir(parents=True, exist_ok=True)
        print(f"ROM: capturing from {args.state} (tools/mgba/field_move_probe.lua)")
        rom_capture(args.state, rom_dir)
    print(f"port: dumping {PORT_DIR} frames (field_move_frame_dump)")
    dump_port_frames(PORT_DIR)

    rb = rom_beats(rom_dir / "field_move_capture.log")
    pb = port_beats(PORT_DIR / "port_frames.log")
    missing = [t for t, _ in BEATS if t not in rb or t not in pb]
    if missing:
        print(f"RESULT: the drives do not agree on the beats: missing {missing}")
        return 1

    # The phase search must compare the *same* frames at every offset, or a
    # negative offset wins by silently dropping the first ones.
    last_port = max(hi for _, hi in pb.values())
    failures = []
    print(f"\n{'beat':<20} {'frames':>6} {'phase':>6} {'diff':>7} {'worst':>6} {'icon':>6}")
    for tag, gated in BEATS:
        rlo, rhi = rb[tag]
        plo, phi = pb[tag]
        n = min(rhi - rlo, phi - plo)
        if tag == "fly_handover":
            # The exit fade: the frames until the page is black, both sides.
            rom_lum = [luminance(rom_png(tag, rlo + i)) for i in range(n)]
            port_lum = [luminance(port_png(plo + i)) for i in range(n)
                        if port_png(plo + i) is not None]
            black = 2.0
            r_first = next((i for i, l in enumerate(rom_lum) if l < black), n)
            p_first = next((i for i, l in enumerate(port_lum) if l < black), n)
            # The ROM's own fade runs `deltaY = 4` every other frame and then
            # holds `softwareFadeFinishing` a frame (src/palette.c:393-470);
            # the port's shared `PaletteFade` is the same model with its step
            # one frame earlier, so the lengths are allowed to differ by two.
            ok = abs(r_first - p_first) <= 2
            print(f"{tag:<20} {n:>6} {'':>6} {'fade':>7} rom={r_first:<4} port={p_first:<4}")
            print("    rom  luminance: " + " ".join(f"{l:5.0f}" for l in rom_lum[:12]))
            print("    port luminance: " + " ".join(f"{l:5.0f}" for l in port_lum[:12]))
            if not ok:
                failures.append(f"{tag}: fade ends at {r_first} (rom) vs {p_first} (port)")
            continue
        # Frames every offset can reach, so the totals are comparable.
        i0 = max(0, 15 - plo)
        i1 = min(n, last_port + 1 - plo - 15)
        if i1 <= i0:
            i0, i1 = 0, n
        best = None
        for off in range(-15, 16):
            total = 0
            for i in range(i0, i1):
                p = port_png(plo + i + off)
                if p is None:
                    continue
                total += diff_outside(rom_png(tag, rlo + i), p, ICON_BOX)
            if best is None or total < best[1]:
                best = (off, total)
        n = i1 - i0
        # …and the icon box, reported (not gated): the pose still differs.
        icon_total = 0
        worst = 0
        for i in range(i0, i1):
            p = port_png(plo + i + best[0])
            if p is None:
                continue
            r = rom_png(tag, rlo + i)
            pages = diff_outside(r, p, ICON_BOX)
            icon_total += diff_pixels(r, p, ICON_BOX)
            worst = max(worst, pages)
        n = i1 - i0
        print(f"{tag:<20} {n:>6} {best[0]:>+6} {best[1]:>7} {worst:>6} {icon_total:>6}"
              + ("" if gated else "   (not gated)"))
        if gated and (best[1] > 0 or worst > 0):
            failures.append(
                f"{tag}: {best[1]} px outside the icon box, worst frame {worst}")

    print("\nnot comparable (reported): the fly map itself — the port's fly page "
          "is its own schematic TOWN MAP screen (docs/regression-m848); the mon "
          "icon's pose inside the cursor's box.")
    if failures:
        for line in failures:
            print(f"  {line}")
        print(f"\nRESULT: {len(failures)} failure(s)")
        return 1
    print("\nRESULT: every compared frame is pixel-identical")
    return 0


if __name__ == "__main__":
    sys.exit(main())
