#!/usr/bin/env python3
"""M897 probe v2 (port side): one capture per frame, exact frame indices.

`press_sequence(["a"])` + `wait_until <never-true> max_frames=1` runs exactly
one frame and consumes the queued press *without* `debug_step`'s trailing
release flush (debug_srv.rs:197-206), and `step_frames(1)` right after it runs
that release frame — so a one-frame A costs exactly two frames and every
capture is one frame apart.  Frame 0 = the box press.

Drive: fresh boot -> warp to the TV tile (6,2) -> face up -> A (frame 0) ->
N1 frames -> A (the `\\l` press) -> N2 frames -> A (the `\\p` release) -> TAIL.
"""
import json
import sys
from pathlib import Path

ROOT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered")
sys.path.insert(0, str(ROOT / "scripts"))
from frlg import Game, m01_boot  # noqa: E402

OUT = Path("/tmp/m897/port2")
OUT.mkdir(parents=True, exist_ok=True)

N1 = int(sys.argv[1]) if len(sys.argv) > 1 else 260
N2 = int(sys.argv[2]) if len(sys.argv) > 2 else 80
TAIL = int(sys.argv[3]) if len(sys.argv) > 3 else 30

recs = []
at = [0]
g = Game()
try:
    m01_boot(g)
    g.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
    g.step(30)
    g.face("up")
    g.step(4)

    def cap():
        png = OUT / f"p_{at[0]:04d}.png"
        g.cmd(cmd="capture_frame", path=str(png))
        s = g.st()
        recs.append({"frame": at[0], "png": str(png),
                     "dlg": s.get("dlg"), "mode": s.get("mode")})

    def press_a():
        """One frame of A (a rising edge) + its release frame, both captured."""
        g.d.press_sequence(["a"])
        g.cmd(cmd="wait_until", condition="battle", max_frames=1)  # stays false
        cap()                            # the press frame itself
        at[0] += 1
        g.d.step(1)                      # the release frame debug_step owes
        cap()

    def advance(n):
        for _ in range(n):
            at[0] += 1
            g.d.step(1)
            cap()

    for f in (-2, -1):
        at[0] = f
        cap()
    at[0] = 0
    press_a()            # frame 0: the box press
    advance(N1 - 1)      # frames 1..N1-1
    press_a()            # frame N1: the `\l` press
    advance(N2 - 1)
    press_a()            # frame N1+N2: the page-turn press
    advance(TAIL)
finally:
    g.close()

(OUT / "recs.json").write_text(json.dumps(recs, indent=1))
prev = None
for r in recs:
    d = r.get("dlg") or {}
    key = (d.get("page"), d.get("shown"))
    if key != prev:
        print(f"frame {r['frame']:>4}  page={d.get('page')} shown={d.get('shown')}")
        prev = key
print(f"frames captured: {len(recs)}")
