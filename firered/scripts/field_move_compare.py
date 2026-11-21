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
           and the port's dump (`field_move_frame_dump`, ../tmp/m848), each beat
           phase-aligned on the cursor icon's bounce (+/-15 frames). The gate
           excludes the cursor slot's own icon box (16x32 at the box's sprite
           coords): the icon's *pose* still differs by a few pixels there
           (7-29 px, reported), which is the icon's own subject rather than the
           rows'. Everything else must come out pixel-identical;
  fade     the FLY hand-over: the page dims to black through
           `Task_ClosePartyMenu`'s `BeginNormalPaletteFade(PALETTES_ALL, -2, 0,
           16, RGB_BLACK)` on both sides — the mean luminance per frame gives
           the fade's own length, which must agree.
  surf     the shore, where the SURF row's own effect runs (`shore_page` /
           `shore_cursor_surf` are the page again, gated like the rest;
           `surf_a..d` are the effect's own 244 frames). Those four are
           reported rather than gated, docked on the count of differing pixels
           *outside* `SHORE_EXCLUDE` (see below), with the worst single frame
           printed next to the total: the shore's own pond animates and the NPC
           beside it walks on both sides' RNG, so they are docked like
           `visual_oracle`'s `pallet_outdoor` does. Those exclusions cover the
           pond, and the surfer rides *inside* it — so each of the four beats
           also gets a *positive* line (`SURF_SUBJECTS`): the riding pictures
           are matched against the frame pixel by pixel, which is what says
           the sprite itself is right.

Not comparable, and reported instead of gated: the fly map itself (the port's
fly page is its own schematic TOWN MAP screen, a documented stand-in — the
ROM's `REGIONMAP_TYPE_FLY` is a graphical map), and the mon icon's pose inside
the cursor's box.

  python3 scripts/field_move_compare.py [--state /path/to/mail_text.ss1]
                                        [--output ../tmp/m848] [--no-rom]

Exit 1 when a beat's frames or the fade's length disagree.
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ROOT, ensure_mgba

ROM_FILE = ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
# 默认值；`main()` 里会过一遍 `frlg.ensure_mgba()`（缺了就照
# tools/mgba/headless.c 现编，编不出来报错退出）。
MGBA = MGBA_HEADLESS
CAPTURE_LUA = ROOT / "tools" / "mgba" / "field_move_probe.lua"
DEFAULT_STATE = Path("/private/tmp/vo-m698b/states/mail_text.ss1")
# 这一页的那份 savestate：`visual_oracle.ensure_rom_state` 认这个名字。
STATE_NAME = "mail_text.ss1"
PORT_DIR = SCRATCH_ROOT / "m848"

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
    # M849: the shore, where the SURF row's own effect runs
    # (`FLDEFF_USE_SURF`: the toss, the show-mon beat, the jump and the blob).
    # The first two are the party page again (gated); the effect's own beats
    # are reported rather than gated — see SHORE_EXCLUDE and the notes.
    ("shore_page", True),
    ("shore_cursor_surf", True),
    ("surf_a", False),
    ("surf_b", False),
    ("surf_c", False),
    ("surf_d", False),
    # M850: the hop back onto land (`CreateStopSurfingTask`) — the ROM's drive
    # holds Up from the ride, the port's dump does the same.
    ("stop_surf_a", False),
    ("stop_surf_b", False),
]
# The shore scene's own exclusions (M849): the pond's tiles animate (the
# port's tileset-animation phase is its own subject — visual_oracle docks it
# the same way for `pallet_outdoor`) and the NPC right of the pond walks on
# both sides' RNG.
SHORE_EXCLUDE = [(80, 0, 176, 160), (176, 32, 240, 120)]
# The effect's own beats (`surf_a..d`), the ones the shore's exclusions are
# for. `surf_refusal` — the row's own refusal, back indoors — is *not* one:
# it stays gated like the rest of the page (`tag.startswith("surf_")` would
# have swallowed it).
SURF_EFFECT_BEATS = ("surf_a", "surf_b", "surf_c", "surf_d",
                     "stop_surf_a", "stop_surf_b")
# The effect's own subjects (M849), checked *positively* — the shore's
# exclusions cover the pond, and the surfer rides inside it, so the beats
# above cannot see the sprite at all. Each entry matches the asset's pictures
# against the frame wherever they sit (`sheet width, frame w, frame h,
# frames, search box`). The ROM's side of the ride is `red_surf_run.png`'s
# pictures 0,1,2 (`sPicTable_RedSurf`, which is also where
# `ANIM_GET_ON_OFF_POKEMON_*`'s 9/10/11 land) and the six blob pictures.
# The blob's own check is the same test minus the surfer: the player is drawn
# over it, so its best match is 46 pixels off on *both* sides (exactly the
# overlap), which is a report of the overlap rather than of the picture — the
# notes carry that number instead.
SURF_SUBJECTS = [
    ("surfer", ROOT / "assets/sprites/player_surf.bin", 48, 16, 32, 3,
     ("surf_d",), (96, 40, 140, 100), 112),
]
# The cursor slot's own icon box on the single layout (its sprite coords are
# (16, 40) with the 5-pixel bounce): excluded from the gate, reported.
ICON_BOX = (2, 26, 50, 74)
# The party page's own palette area for the fade measurement (the whole page,
# minus the letterboxed border the ROM never draws into).
PAGE_BOX = (8, 0, 240, 160)


def q(img):
    return img.convert("RGB").point(lambda v: (v >> 3) << 3)


def rom_capture(mgba: Path, state: Path, out: Path) -> None:
    env = dict(os.environ, M848_MODE="capture", M848_OUT=str(out),
               M848_STATE=str(state))
    subprocess.run([str(mgba), str(ROM_FILE), str(CAPTURE_LUA)],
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


def sheet_frames(path: Path, width: int, fw: int, fh: int, frames: int):
    """(picture, pixel access, opaque pixels) of a row-major RGBA sheet —
    the same layout `SpriteSheet::from_rgba` reads (`pixel(frame, x, y)` is
    `y * width + frame * fw + x`) — quantized like the captures."""
    raw = path.read_bytes()
    out = []
    for k in range(frames):
        pixels = {}
        opaque = []
        for y in range(fh):
            for x in range(fw):
                o = (y * width + k * fw + x) * 4
                rgba = (raw[o], raw[o + 1], raw[o + 2], raw[o + 3])
                if rgba[3] != 0:
                    opaque.append((x, y))
                pixels[(x, y)] = tuple((c >> 3) << 3 for c in rgba[:3])
        out.append((k, pixels, opaque))
    return out


def subject_match(img, sheet, box):
    """The best (picture, x, y, differing pixels) of `sheet` inside `box`."""
    px = img.load()
    x0, y0, x1, y1 = box
    best = None
    for k, pixels, opaque in sheet:
        for y in range(y0, y1):
            for x in range(x0, x1):
                n = sum(1 for (sx, sy) in opaque if px[x + sx, y + sy] != pixels[(sx, sy)])
                if best is None or n < best[3]:
                    best = (k, x, y, n)
    return best


def diff_kept(a: Image.Image, b: Image.Image) -> int:
    """Differing pixels outside *all* of `SHORE_EXCLUDE` — one count, unioned.

    The surf beats are the only ones with more than one exclusion (the pond
    that animates and the NPC that walks), and summing `diff_outside` per box
    would count the same pixel once per box and could exceed the frame.
    """
    pa, pb = a.load(), b.load()
    return sum(1 for y in range(160) for x in range(240)
               if not any(x0 <= x < x1 and y0 <= y < y1
                          for x0, y0, x1, y1 in SHORE_EXCLUDE)
               and pa[x, y] != pb[x, y])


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
    ap.add_argument("--mgba", type=Path, default=None,
                    help="mGBA headless 驱动（默认 ../tmp/mgba-headless，缺了就现编）")
    args = ap.parse_args()

    globals()["PORT_DIR"] = args.output
    PORT_DIR.mkdir(parents=True, exist_ok=True)
    rom_dir = args.rom or (PORT_DIR / "rom")

    if not args.no_rom:
        if rom_dir.exists():
            for f in rom_dir.glob("*.png"):
                f.unlink()
        rom_dir.mkdir(parents=True, exist_ok=True)
        mgba = ensure_mgba(args.mgba)
        # 缺 savestate 就自己造（visual_oracle 的 setup 驱动，~90 秒，之后走缓存）。
        from visual_oracle import ensure_rom_state
        state = ensure_rom_state(STATE_NAME, args.state, mgba,
                                 out_dir=args.output)
        print(f"ROM: capturing from {state} (tools/mgba/field_move_probe.lua)")
        rom_capture(mgba, state, rom_dir)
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
        if tag in SURF_EFFECT_BEATS:
            # The effect's own beats: reported, phase-docked, with the shore's
            # two animated/RNG strips left out (they are not the effect). The
            # window is wider than the page beats' — the effect's hand-over
            # (the exit fade, the field's own fade-in) is where the two sides
            # come apart, so the dock can sit further out.
            best = None
            for off in range(-20, 41):
                total = 0
                complete = True
                for i in range(0, n):
                    p = port_png(plo + i + off)
                    if p is None:
                        # The port's dump has to cover the whole beat at this
                        # offset, or the "difference" is an empty sum.
                        complete = False
                        break
                    total += diff_kept(rom_png(tag, rlo + i), p)
                if not complete:
                    continue
                if best is None or total < best[1]:
                    best = (off, total)
            if best is None:
                print(f"{tag:<20} {n:>6} {'':>6} {'no phase':>7} {'':>6} {'':>6}"
                      "   (not gated: the dump is too short)")
                continue
            worst = 0
            for i in range(0, n):
                p = port_png(plo + i + best[0])
                if p is None:
                    continue
                worst = max(worst, diff_kept(rom_png(tag, rlo + i), p))
            print(f"{tag:<20} {n:>6} {best[0]:>+6} {best[1]:>7} {worst:>6} {'':>6}"
                  "   (not gated)")
            # …and the effect's own subjects, matched positively: the shore
            # exclusions cover the pond, and the surfer rides *inside* it, so
            # the numbers above cannot see the sprite at all. Reported, not
            # gated (the sprite's own y rides the jump's arc and the blob's
            # bob).
            for name, path, width, fw, fh, frames, beats, box, x_guess in SURF_SUBJECTS:
                if tag not in beats:
                    continue
                if not path.exists():
                    print(f"    {name:<6} asset missing: {path}")
                    continue
                sheet = sheet_frames(path, width, fw, fh, frames)
                get = {
                    "rom": lambda i: rom_png(tag, rlo + i),
                    "port": lambda i: port_png(plo + i + best[0]),
                }
                for side in ("rom", "port"):
                    # The sprite's column never moves in these beats (the
                    # camera is still), so the search runs over y only — the
                    # bob and the jump's arc are all the movement there is.
                    # Frames that find nothing (the hand-over's fade, mostly)
                    # re-anchor with the whole box.
                    probe = subject_match(get[side](n // 2), sheet,
                                          (x_guess - 2, box[1], x_guess + 3, box[3]))
                    x0, y0 = probe[1], probe[2]
                    worst_m, exact, seen = None, 0, 0
                    for i in range(0, n):
                        img = get[side](i)
                        if img is None:
                            continue
                        m = subject_match(img, sheet, (x0, y0 - 4, x0 + 1, y0 + 4))
                        if m[3] > 60:
                            m = subject_match(img, sheet, (x0, box[1], x0 + 1, box[3]))
                        x0, y0 = m[1], m[2]
                        seen += 1
                        exact += m[3] == 0
                        if worst_m is None or m[3] > worst_m[3]:
                            worst_m = m
                    if worst_m is None:
                        print(f"    {name:<6} {side:<4} no frames")
                        continue
                    print(f"    {name:<6} {side:<4} worst {worst_m[3]:4d}px "
                          f"(picture {worst_m[0]} at {worst_m[1]},{worst_m[2]}), "
                          f"exact frames {exact}/{seen}")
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
