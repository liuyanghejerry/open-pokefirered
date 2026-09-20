#!/usr/bin/env python3
"""Pokédex registration screen comparison (M846) — the ROM's own beats, frame
by frame against the port.

The screen only exists behind a successful catch of a species the dex has
never seen (`Cmd_displaydexinfo` → `DexScreen_RegisterMonToPokedex`), so the
ROM side is a whole drive: `tools/mgba/dex_registration_capture.lua` leaves
the lab with a stamped warp, walks into Route 1's grass, catches a Lv4 PIDGEY
with the eighth ball and captures the registration screen's frames (probe
pass finds the white-out, capture pass replays the identical drive — the ROM
is deterministic from a savestate).

The port's side is the `dex_registration_frame_dump` test: the same screen
with PIDGEY as the dex's only seen species, one frame an `.rgba` file in
/tmp/m846.

What is compared:

  beats   the ROM's frames are classified into the screen's own phases (white
          / fading / the habitat page with its cursor / the zoom / the mon
          page) and so are the port's; the run lengths must match, and the
          page's own frames are then compared pixel by pixel (quantised to the
          GBA's 5 bits a channel) against the ROM's, aligned on the frame the
          page's own colours arrive on;
  zoom    the box's own left edge, one measurement a frame, must step two
          tiles a frame in both.

The *white run's* own length is reported but not gated: the ROM's very first
white frame still carries 6952 off-white pixels where the dex screen has
already written its window (the ROM blends palettes under a screen that is
being set up), so its run reads one frame shorter than the port's, whose
blend is over a finished picture. What is gated is the white run's *end*
relative to the page's own colours (`white_to_page`, the frame the page is at
its own colours minus the last white one) — fifteen on both sides.

The white-out and fade frames themselves are *not* compared pixel by pixel:
the ROM has the battle under them and the port the field the catch left
behind. The port's blend curve is pinned by its own unit test, and the frames
where the page covers the screen are the ones this script checks.

  python3 scripts/dex_registration_compare.py [--state /path/to/mail_text.ss1]
                                             [--output /tmp/m846] [--no-rom]

Exit 1 when a beat's length or a page frame disagrees.
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

from frlg import ROOT

ROM = ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
MGBA = Path("/tmp/mgba-headless")
CAPTURE_LUA = ROOT / "tools" / "mgba" / "dex_registration_capture.lua"
DEFAULT_STATE = Path("/private/tmp/vo-m698b/states/mail_text.ss1")
WORK = Path("/tmp/m846")

# The screen's own beats, in the ROM's own frames (`DexRegistration`), from
# `t = 0` = the frame the fade toward white is started on.
BEATS = {
    "white_out": 16,
    "white_hold": 21,
    "fade_in": 14,
    "cursor": 17,
    "mon_page_gap": 13,  # the cursor's outline leaves 69, `case 8` draws at 82
    "zoom": 6,
}
PAGE_AT = BEATS["white_out"] + BEATS["white_hold"] + 1          # 38
FADE_IN_END = PAGE_AT + BEATS["fade_in"]                        # 52
CURSOR_END = FADE_IN_END + BEATS["cursor"]                      # 69
MON_PAGE_AT = 82
ZOOM_AT = MON_PAGE_AT + 2                                       # 84
CRY_AT = ZOOM_AT + BEATS["zoom"]                                # 90

BAND = (198, 181, 140)  # the header/control bands' own colour
FIELD = (231, 222, 198)  # the habitat page's cream field


def q(v):
    return (v >> 3) << 3


def quant(img):
    return img.convert("RGB").point(q)


def run_rom_capture(state: Path, out: Path) -> int:
    """Probe for the white-out's first frame, then capture the beats."""
    out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, M846_STATE=str(state), M846_OUT=str(out),
               M846_MODE="probe", M846_LOG=str(out / "dex_registration_probe.log"))
    subprocess.run([str(MGBA), str(ROM), str(CAPTURE_LUA)], cwd=str(ROOT / "tools" / "mgba"),
                   check=True, capture_output=True, timeout=1800, env=env)
    probe = (out / "dex_registration_probe.log").read_text()
    m = re.search(r"white run starts at (\d+) \(t0=(\d+)\)", probe)
    if not m:
        raise SystemExit(f"the probe found no white run:\n{probe}")
    t0 = int(m.group(2))
    env = dict(os.environ, M846_STATE=str(state), M846_OUT=str(out),
               M846_MODE="capture", M846_T0=str(t0),
               M846_LOG=str(out / "dex_registration_capture.log"))
    subprocess.run([str(MGBA), str(ROM), str(CAPTURE_LUA)], cwd=str(ROOT / "tools" / "mgba"),
                   check=True, capture_output=True, timeout=1800, env=env)
    return t0


def rom_frames(out: Path) -> dict[int, Image.Image]:
    frames = {}
    for p in out.glob("rom_*.png"):
        if p.name == "rom_self.png":
            continue
        frames[int(p.stem.split("_")[1])] = Image.open(p).convert("RGB")
    return frames


def phase(img: Image.Image) -> str:
    """Classify one frame of the screen by what it shows."""
    px = img.load()
    if all(c == (255, 255, 255) for c in img.getdata()):
        return "white"
    if px[4, 4] != BAND or px[4, 20] != FIELD:
        return "fading" if px[4, 4] != BAND else "mon"
    # The page's own colours: the box (the zoom) is a run of pixels that are
    # not the field on the divider row, left of the name plate.
    div = [px[x, 14 * 8 + 4] for x in range(0, 88)]
    return "zoom" if any(c != FIELD for c in div) else "page"


def beats_of(frames: dict[int, Image.Image]) -> tuple[dict[str, int], int]:
    """The screen's phases as run lengths *relative to* the frame the page's
    own colours arrive on (`page0`, the alignment anchor), plus that frame in
    the sequence's own numbering."""
    order = sorted(frames)
    seq = [(f, phase(frames[f])) for f in order]
    page0 = next(f for f, ph in seq if ph in ("page", "zoom", "mon"))
    white0 = next(f for f, ph in seq if ph == "white")
    counts = {"white_run": 0, "fade_in": 0}
    for f, ph in seq:
        if f < white0:
            continue
        if ph == "white":
            counts["white_run"] += 1
        elif ph == "fading":
            counts["fade_in"] += 1
        else:
            break
    rel = {f - page0: ph for f, ph in seq}
    counts["cursor"] = sum(1 for k, ph in rel.items() if ph == "page" and 0 <= k < CURSOR_END - FADE_IN_END)
    counts["page_to_zoom"] = min(k for k, ph in rel.items() if ph == "zoom")
    counts["zoom"] = sum(1 for ph in rel.values() if ph == "zoom")
    # The white run's own tail: how far its last frame sits before the page's
    # own colours (a fixed 15 in both — the ROM's very first white frame can be
    # one early: the dex screen has already written into the window there).
    last_white = max(f for f, ph in seq if ph == "white")
    counts["white_to_page"] = page0 - last_white
    return counts, page0


def zoom_lefts(frames: dict[int, Image.Image], page0: int, zoom_at: int) -> list[int]:
    """The box's own left edge (in tiles) on each zoom frame, measured off the
    divider row: the first pixel that is not the page's cream field."""
    lefts = []
    for i in range(BEATS["zoom"]):
        img = frames[page0 + zoom_at + i]
        px = img.load()
        row = 14 * 8 + 4
        left = next((x for x in range(240) if px[x, row] != FIELD), None)
        lefts.append(left // 8 if left is not None else -1)
    return lefts


def dump_port() -> dict[int, Image.Image]:
    subprocess.run(["cargo", "test", "-p", "firered-app", "--lib", "--", "--ignored",
                    "dex_registration_frame_dump"],
                   cwd=str(ROOT), check=True, capture_output=True, timeout=900)
    frames = {}
    for p in sorted(WORK.glob("port_*.rgba")):
        t = int(p.stem.split("_")[1])
        raw = p.read_bytes()
        frames[t] = Image.frombytes("RGBA", (240, 160), raw).convert("RGB")
    if not frames:
        raise SystemExit("the port dumped no frames")
    return frames


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--state", type=Path, default=DEFAULT_STATE)
    ap.add_argument("--output", type=Path, default=WORK)
    ap.add_argument("--no-rom", action="store_true",
                    help="reuse /tmp/m846's rom_*.png instead of capturing again")
    args = ap.parse_args()

    rom_dir = args.output / "rom"
    if not args.no_rom:
        if not args.state.exists():
            raise SystemExit(f"the savestate is missing: {args.state}")
        t0 = run_rom_capture(args.state, rom_dir)
        print(f"ROM capture: t0 = {t0} ({rom_dir}/rom_*.png)")
    rom = rom_frames(rom_dir)
    if not rom:
        raise SystemExit(f"no ROM frames in {rom_dir}")

    rom_counts, rom_page0 = beats_of(rom)
    port = dump_port()
    port_counts, port_page0 = beats_of(port)

    print(f"ROM page anchor {rom_page0}; port anchor {port_page0}")
    print(f"{'beat':16s} {'ROM':>5s} {'port':>5s}   {'port is':>8s}")
    ok = True
    for name in ("white_to_page", "fade_in", "cursor", "page_to_zoom", "zoom"):
        r, p = rom_counts[name], port_counts[name]
        if r != p:
            ok = False
        print(f"{name:16s} {r:5d} {p:5d}   {'ok' if r == p else 'DIFFERS':>8s}")
    print(f"{'white_run':16s} {rom_counts['white_run']:5d} {port_counts['white_run']:5d}   "
          f"{'(not gated)':>8s}")

    # The box's own left edge, one measurement a frame.
    rom_lefts = zoom_lefts(rom, rom_page0, ZOOM_AT - FADE_IN_END)
    port_lefts = zoom_lefts(port, port_page0, ZOOM_AT - FADE_IN_END)
    print(f"zoom left edge (tiles)  ROM {rom_lefts}  port {port_lefts}")
    if rom_lefts != port_lefts:
        ok = False

    # Pixel-exact frames: everything the page itself covers, from the frame its
    # own colours arrive on to the mon page's last captured frame.
    worst = 0
    rows = []
    for t in range(FADE_IN_END, CRY_AT + 1):
        r, p = rom.get(rom_page0 + t - FADE_IN_END), port.get(t)
        if r is None or p is None:
            continue
        diff = Image.new("L", (240, 160))
        dr = quant(r).load()
        dp = quant(p).load()
        n = 0
        for y in range(160):
            for x in range(240):
                if dr[x, y] != dp[x, y]:
                    n += 1
        worst = max(worst, n)
        rows.append((t, n))
    bad = [row for row in rows if row[1]]
    print(f"page frames {FADE_IN_END}..{CRY_AT}: {len(rows)} compared, "
          f"{len(bad)} differ, worst {worst} px")
    for t, n in bad[:12]:
        print(f"  t={t}: {n} px")
    if bad:
        ok = False

    print("verdict:", "pass" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
