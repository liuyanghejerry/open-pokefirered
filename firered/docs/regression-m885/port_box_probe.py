"""M885: the port's storage page, captured for comparison with the ROM frame."""
import sys
from pathlib import Path
sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game
import visual_oracle as vo
WORK = Path("/tmp/m885/port"); WORK.mkdir(parents=True, exist_ok=True)
g = Game()
try:
    vo.m01_boot(g)
    g.cmd(cmd="warp", map="Route4_PokemonCenter_1F", x=11, y=2)
    g.step(20)
    g.face("up")
    g.step(6)
    g.tap("a")
    for _ in range(60):
        if g.st().get("mode") == "pc":
            break
        g.tap("a")
    print("mode", g.st().get("mode"))
    g.step(70)
    g.tap("a")            # page 0 row 0 = POKéMON STORAGE
    for _ in range(200):
        if g.st().get("pc_page") == 1:
            break
        g.step(2)
    print("page", g.st().get("pc_page"))
    g.step(20)
    g.cmd(cmd="capture_frame", path=str(WORK/"box.png"))
finally:
    g.close()
