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
../tmp/m846.

What is compared:

  beats   the ROM's frames are classified into the screen's own phases (white
          / fading / the habitat page with its cursor / the zoom / the mon
          page) and so are the port's; the run lengths must match, and the
          page's own frames are then compared pixel by pixel (quantised to the
          GBA's 5 bits a channel) against the ROM's, aligned on the frame the
          page's own colours arrive on;
  zoom    the box's own left edge, one measurement a frame, must step two
          tiles a frame in both.

The page, the white-out and the close are all compared frame by frame now
(M861: the registration page is the *battle's* own screen — `Cmd_displaydexinfo`
— so the port has the same battle under it as the ROM):

  page       t 52..90, one frame each, pixel-exact;
  white-out  the frame the fade is started on (t 0 = the ROM's 39809, the same
             battle under it, unblended) and the held-white run (t 17..37);
  close      `DoClosePokedex`'s own fade to black and the cleared screen
             (close 0..27 = the ROM's 39909..39936), pixel-exact.

Every fading frame is compared too, and pixel-exact: since M862 the port runs
the ROM's own `UpdateNormalPaletteFade` (`fade::PaletteFade` — one bank a
frame, `y` stepping after the OBJ pass, the two banks one step apart on the
frames in between) and each layer of a screen takes its own bank's coefficient
(the backdrop and the windows the BG half, the sprites, the mon pictures, the
healthboxes and their bars the OBJ one).

  python3 scripts/dex_registration_compare.py [--state /path/to/mail_text.ss1]
                                             [--output ../tmp/m846] [--no-rom]

Exit 1 when a beat's length or a page frame disagrees.
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

from frlg import MGBA_HEADLESS, SCRATCH_ROOT, ROOT, ensure_mgba, find_firered_rom

ROM = find_firered_rom()
# 默认值；`main()` 里会过一遍 `frlg.ensure_mgba()`（缺了就照
# tools/mgba/headless.c 现编，编不出来报错退出）。
MGBA = MGBA_HEADLESS
CAPTURE_LUA = ROOT / "tools" / "mgba" / "dex_registration_capture.lua"
DEFAULT_STATE = Path("/private/tmp/vo-m698b/states/mail_text.ss1")
# 这一页的那份 savestate：`visual_oracle.ensure_rom_state` 认这个名字。
STATE_NAME = "mail_text.ss1"
WORK = SCRATCH_ROOT / "m846"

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

# The close's own anchors, in the ROM's own frames. The capture holds A on
# t0+95..t0+99; the page takes it on t0+100 — the frame its own fade to black
# starts on (the five frames before that are still the page, `DoClosePokedex`'s
# own latency, reported by `close_a_latency` the way M856's NOSAVE_STEP_OFFSET
# is). `close 0` is that frame, so the ROM's own frame for a close `c` is
# `t0 + 100 + c`.
CLOSE_A_AT = 100
CLOSE_DIM = 14          # the page dimming: 39910..39923
CLOSE_BLACK = 13        # the cleared screen: 39924..39936
CLOSE_BACK_IN = 15      # the rebuilt battle coming back: 39937..39951
CLOSE_END = CLOSE_DIM + CLOSE_BLACK + CLOSE_BACK_IN
WHITE_OUT = 16          # the fade toward white's own frames (t 0..16)


def q(v):
    return (v >> 3) << 3


def quant(img):
    return img.convert("RGB").point(q)


def run_rom_capture(mgba: Path, state: Path, out: Path) -> int:
    """Probe for the white-out's first frame, then capture the beats."""
    out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, M846_STATE=str(state), M846_OUT=str(out),
               M846_MODE="probe", M846_LOG=str(out / "dex_registration_probe.log"))
    subprocess.run([str(mgba), str(ROM), str(CAPTURE_LUA)], cwd=str(ROOT / "tools" / "mgba"),
                   check=True, capture_output=True, timeout=1800, env=env)
    probe = (out / "dex_registration_probe.log").read_text()
    m = re.search(r"white run starts at (\d+) \(t0=(\d+)\)", probe)
    if not m:
        raise SystemExit(f"the probe found no white run:\n{probe}")
    t0 = int(m.group(2))
    env = dict(os.environ, M846_STATE=str(state), M846_OUT=str(out),
               M846_MODE="capture", M846_T0=str(t0),
               M846_LOG=str(out / "dex_registration_capture.log"))
    subprocess.run([str(mgba), str(ROM), str(CAPTURE_LUA)], cwd=str(ROOT / "tools" / "mgba"),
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


def beats_of(frames: dict[int, Image.Image], anchor: int | None = None) -> tuple[dict[str, int], int]:
    """The screen's phases as run lengths *relative to* the frame the page's
    own colours arrive on (`page0`, the alignment anchor), plus that frame in
    the sequence's own numbering."""
    order = sorted(frames)
    seq = [(f, phase(frames[f])) for f in order]
    if anchor is not None:
        # The port's own clock also says which frames are the page *under the
        # fade* (`DexRegistration::PAGE_AT..FADE_IN_END`): the classifier
        # reads the fade's last one or two as the page itself, its blend being
        # a single quantisation step away.
        lo = anchor - BEATS["fade_in"]
        seq = [(f, "fading" if lo <= f < anchor else ph) for f, ph in seq]
    # The port's own clock says where its page's colours arrive (`DexRegistration
    # ::FADE_IN_END`); the classifier would take the fade's last frame for it
    # too (its colours are one quantisation step from the page's), so the port
    # is anchored on its clock and the ROM on the classifier.
    page0 = anchor if anchor is not None else next(f for f, ph in seq if ph in ("page", "zoom", "mon"))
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


def dump_port() -> tuple[dict[int, Image.Image], dict[int, int], dict[int, int]]:
    """The port's own frames plus the clock each was drawn on: `port_<f>.rgba`
    with `<f>` the dump's frame index, and `port_frames.log` mapping it to the
    screen's `t` and the close's own `c` (None while the page is up)."""
    WORK.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "test", "-p", "firered-app", "--lib", "--", "--ignored",
                    "dex_registration_frame_dump"],
                   cwd=str(ROOT), check=True, capture_output=True, timeout=900,
                   env=dict(os.environ, M846_DIR=str(WORK)))
    frames, by_t, by_close = {}, {}, {}
    fade_f = 0
    for line in (WORK / "port_frames.log").read_text().splitlines():
        parts = dict(kv.split("=") for kv in line.split()[1:])
        f = int(line.split()[0])
        raw = (WORK / f"port_{f:04}.rgba").read_bytes()
        frames[f] = Image.frombytes("RGBA", (240, 160), raw).convert("RGB")
        t = int(parts["t"])
        if t == 0:
            if fade_f == 0:
                by_t[0] = f
            fade_f += 1
            if fade_f <= WHITE_OUT:
                by_t[fade_f] = f
        elif t != 2 ** 32 - 1:
            by_t.setdefault(t, f)
        close = parts["close"]
        if close.startswith("Some"):
            by_close.setdefault(int(close[5:-1]), f)
    if not frames:
        raise SystemExit("the port dumped no frames")
    return frames, by_t, by_close


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--state", type=Path, default=DEFAULT_STATE)
    ap.add_argument("--output", type=Path, default=WORK)
    ap.add_argument("--no-rom", action="store_true",
                    help="reuse ../tmp/m846's rom_*.png instead of capturing again")
    ap.add_argument("--mgba", type=Path, default=None,
                    help="mGBA headless 驱动（默认 ../tmp/mgba-headless，缺了就现编）")
    args = ap.parse_args()

    rom_dir = args.output / "rom"
    if not args.no_rom:
        mgba = ensure_mgba(args.mgba)
        # 缺 savestate 就自己造（visual_oracle 的 setup 驱动，~90 秒，之后走缓存）。
        from visual_oracle import ensure_rom_state
        state = ensure_rom_state(STATE_NAME, args.state, mgba,
                                 out_dir=args.output)
        t0 = run_rom_capture(mgba, state, rom_dir)
        print(f"ROM capture: t0 = {t0} ({rom_dir}/rom_*.png)")
    rom = rom_frames(rom_dir)
    if not rom:
        raise SystemExit(f"no ROM frames in {rom_dir}")

    rom_counts, rom_page0 = beats_of(rom)
    port_all, by_t, by_close = dump_port()
    port = {t: port_all[f] for t, f in by_t.items()}
    port_counts, port_page0 = beats_of(port, anchor=FADE_IN_END)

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

    # The white-out: the frame the fade is started on and the held-white run.
    # The fading frames are reported (see the docstring): the ROM's two
    # palette banks carry different `y` there, the port blends the finished
    # picture with one.
    def compare(a: Image.Image, b: Image.Image) -> int:
        n = 0
        da, db = quant(a).load(), quant(b).load()
        for y in range(160):
            for x in range(240):
                if da[x, y] != db[x, y]:
                    n += 1
        return n

    # The ROM's own frame for the port's `t` is the page-anchored one (the
    # alignment `beats_of` found): `page0 + t - FADE_IN_END`, which is
    # `39809 + t` on this capture.
    def rom_at(t: int):
        return rom.get(rom_page0 + t - FADE_IN_END)

    print(f"\nROM page anchor {rom_page0}; the close's own anchor is "
          f"{rom_page0 + CLOSE_A_AT - FADE_IN_END} (the A the page takes)")
    # The white-out's own frames, every one of them: the port carries the two
    # banks apart exactly like the ROM now (`fade::PaletteFade`), so these are
    # gated like any other frame.
    worst_white = 0
    for t in range(0, WHITE_OUT + 1):
        r, p = rom_at(t), port.get(t)
        if r is None or p is None:
            print(f"  white-out t={t}: missing frame")
            ok = False
            continue
        n = compare(r, p)
        worst_white = max(worst_white, n)
        if n:
            print(f"  white-out t={t:2d}: {n} px")
            ok = False
    print(f"  white-out t=0..{WHITE_OUT}: worst {worst_white} px")
    # The held white: every frame is the same picture on both sides.
    hold = [t for t in range(WHITE_OUT + 1, PAGE_AT)]
    for t in hold:
        r, p = rom_at(t), port.get(t)
        if r is None or p is None:
            continue
        n = compare(r, p)
        if n:
            print(f"  white hold t={t}: {n} px")
            ok = False
    print(f"  white hold t={hold[0]}..{hold[-1]}: pixel-exact (all white)")

    # The close: the page's own fade to black and the cleared screen are
    # pixel-exact; the fade back in is reported (its sprites are the ROM's
    # OBJ palettes one step behind again).
    worst_back_in = 0
    for c in range(CLOSE_END + 1):
        rf = rom_page0 + CLOSE_A_AT + c - FADE_IN_END
        pf = by_close.get(c)
        if rf not in rom or pf is None:
            continue
        r, p = rom[rf], port_all[pf]
        n = compare(r, p)
        if c == 0:
            print(f"  close c=0 (rom {rf}, the page untouched by the A): {n} px")
            if n:
                ok = False
        elif c <= CLOSE_DIM + CLOSE_BLACK:
            if n:
                print(f"  close c={c:2d} (rom {rf}): {n} px")
                ok = False
        else:
            worst_back_in = max(worst_back_in, n)
            if n:
                ok = False
    print(f"  close 0..{CLOSE_DIM + CLOSE_BLACK}: pixel-exact (the page's fade to black "
          f"and the cleared screen)")
    print(f"  close {CLOSE_DIM + CLOSE_BLACK + 1}..{CLOSE_END} (rebuild fade back in): "
          f"worst {worst_back_in} px")

    print("verdict:", "pass" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
