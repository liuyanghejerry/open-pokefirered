"""M887: the port's storage page with one mon in box 0 slot 0, cursor on slot 1."""
import sys
from pathlib import Path
sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import Game
import visual_oracle as vo
WORK = Path("/tmp/m887/port"); WORK.mkdir(parents=True, exist_ok=True)
g = Game()
try:
    vo.m01_boot(g)
    print("box_mon:", g.cmd(cmd="box_mon", box=0, pos=0, species="CHARMANDER", level=5).get("data"))
    print("party len:", len(g.st().get("party", [])))
    g.cmd(cmd="warp", map="Route4_PokemonCenter_1F", x=11, y=2)
    g.step(20)
    g.face("up")
    g.step(6)
    g.tap("a")
    for _ in range(60):
        if g.st().get("mode") == "pc":
            break
        g.tap("a")
    g.step(70)
    g.tap("a")
    for _ in range(200):
        if g.st().get("pc_page") == 1:
            break
        g.step(2)
    print("page", g.st().get("pc_page"))
    g.step(20)
    g.tap("right")
    g.step(60)
    for i in range(4):
        g.cmd(cmd="capture_frame", path=str(WORK / f"mon{i}.png"))
        g.step(15)
finally:
    g.close()
