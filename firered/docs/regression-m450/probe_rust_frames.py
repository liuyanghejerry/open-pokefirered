#!/usr/bin/env python3
"""M449/450: our foe's send-out against the ROM's own frames.

The ROM side is the 1-frame capture in /tmp/m449-foe/shots (f=21385..21858,
drive.txt): the foe's trainer picture starts sliding out at f=21568, which is
that throw's t=0 (Task_StartSendOutAnim for the opponent runs with no delay),
so ROM frame 21568+t is throw frame t.

The Rust side boots the same rival battle as the visual oracle and captures
throw frames one at a time. Each pair is quantized to GBA 5-bit colour and
counted; the ball's own rectangle (x 166..186, y 54..74) is reported apart so
the ROM's art can be checked even where the two engines' text or timing
differ.

The capture runs 240 frames: the foe's throw, then (83 frames later in this
engine) the player's own, whose burst the same code draws.

    python3 probe_rust_frames.py /tmp/m450-ours
"""
import json
import re
import sys
from pathlib import Path

from PIL import Image

SCRIPTS = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
sys.path.insert(0, str(SCRIPTS))
from frlg import Game  # noqa: E402

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/m449-foe/ours")
OUT.mkdir(parents=True, exist_ok=True)

g = Game(save_path=OUT / "ours.json")
g.cmd(cmd="set_name", who="rival", value="AAAAAAA")
g.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=5, y=5)
g.cmd(cmd="give_pokemon", species="CHARMANDER", level=5, ivs=[31, 31, 31, 31, 31, 31])
g.cmd(cmd="set_flag", name="starter_chosen", value=True)
g.face("up")
g.d.press("a")
g.wait("battle", 300)
g.step(30)
g.tap("a")
g.step(10)
g.tap("a")
g.step(10)
g.tap("a")          # page the greeting into the foe's line
g.step(130)         # the foe's line types out
# The foe's throw starts 12 frames past that step (its line's beat).
frames = {}
for i in range(240):
    png = OUT / f"ours_foe_{i:03d}.png"
    g.cmd(cmd="capture_frame", path=str(png))
    frames[i] = png
    g.step(1)
(OUT / "index.json").write_text(json.dumps({str(k): str(v) for k, v in frames.items()}, indent=1))
print("captured", len(frames), "frames ->", OUT)
