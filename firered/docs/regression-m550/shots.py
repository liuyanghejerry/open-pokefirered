#!/usr/bin/env python3
"""M550 evidence frames: the dialogue window's `\\l` scroll and the naming
keyboard's SYMBOLS page.

  1-sign      the Celadon Gym plaque, after one press — the box has printed
              the two lines up to the `\\l` and (with the scroll) parks on the
              down arrow
  2-scrolled  a few presses later: the window has scrolled one line, so ERIKA
              is in the first row and "The Nature-Loving Princess!" (the text
              the `\\l` guards) is printing in the second
  3-symbols   the naming screen's SYMBOLS page — the reference's own keys
              (`01234` / `56789` / `!?♂♀/-` / `…“”‘'`)
  4-typed     a press on the apostrophe key: the name row shows it

Run with `--out DIR` (default: this directory) so the same drive can be
replayed against a pre-fix binary into `before/`:

  python3 docs/regression-m550/shots.py
  python3 docs/regression-m550/shots.py --out docs/regression-m550/before
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game  # noqa: E402

OUT = Path(__file__).resolve().parent
ap = argparse.ArgumentParser()
ap.add_argument("--out", type=Path, default=OUT)
ap.add_argument("--only", default="")
args = ap.parse_args()
OUT = args.out
OUT.mkdir(parents=True, exist_ok=True)
want = set(filter(None, args.only.split(",")))

g = Game()


def shot(label):
    g.cmd(cmd="capture_frame", path=str(OUT / f"{label}.png"))
    print(f"captured {label}", flush=True)


try:
    # ── 1/2. the plaque's `\l` scroll ─────────────────────────────────────
    if not want or {"1-sign", "2-scrolled"} & want:
        # The Celadon Gym plaque at (16,31); stand below it and read it.
        g.cmd(cmd="warp", map="CeladonCity", x=16, y=32)
        g.step(30)
        g.face("up")
        g.tap("a")
        g.step(30)
        st = g.st()
        assert st["mode"] == "dialog", f"the plaque never opened ({st['mode']})"
        g.tap("a", gap=6)          # print the segment up to the `\l`
        g.step(20)
        st = g.st()
        print(f"parked: {st.get('dscroll')} dtext={st.get('dtext')!r}", flush=True)
        shot("1-sign")

        # Press on: the parked `\l` takes the press, the window starts moving
        # and the princess line prints in the second row.
        for _ in range(14):
            st = g.st()
            if st["mode"] != "dialog":
                break
            scroll = st.get("dscroll") or {}
            if (scroll.get("px") or 0) >= 6 or scroll.get("running") and scroll.get("px"):
                shot("2-scrolling")
                break
            g.tap("a", gap=2)
        for _ in range(14):
            st = g.st()
            if st["mode"] != "dialog":
                break
            if st.get("dready") and (st.get("dscroll") or {}).get("done"):
                break
            g.tap("a", gap=2)
        g.step(20)
        st = g.st()
        print(f"after the presses: mode={st['mode']} dscroll={st.get('dscroll')}",
              flush=True)
        shot("2-scrolled")

    # ── 3/4. the naming screen's SYMBOLS page ────────────────────────────
    if not want or {"3-symbols", "4-typed"} & want:
        g = Game()
        g.cmd(cmd="newgame")
        for _ in range(200):
            st = g.st()
            if (st.get("intro") or {}).get("naming"):
                break
            g.tap("a")
            g.step(3)
        require_naming = (g.st().get("intro") or {}).get("naming")
        assert require_naming, "the naming screen never opened"
        g.step(30)
        # The cursor starts at (0,0): down to the PAGE/DEL/END row, then PAGE
        # twice (UPPER -> LOWER -> SYMBOLS).
        for _ in range(4):
            g.tap("down")
        g.tap("a")
        g.step(10)
        g.tap("a")
        g.step(20)
        shot("3-symbols")
        # Up to the keyboard's last row, right to the apostrophe, press it.
        g.tap("up")
        g.step(4)
        for _ in range(4):
            g.tap("right")
        g.tap("a")
        g.step(10)
        shot("4-typed")
    g.close()
finally:
    pass
