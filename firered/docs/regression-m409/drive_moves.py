import sys
sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from pathlib import Path
from frlg import Game
work = Path(sys.argv[1]); work.mkdir(parents=True, exist_ok=True)
shots = Path(sys.argv[2]); shots.mkdir(parents=True, exist_ok=True)
g = Game(save_path=work / "ours.json")
try:
    g.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=5, y=5)
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=5, ivs=[31] * 6)
    g.cmd(cmd="set_flag", name="starter_chosen", value=True)
    g.face("up")
    g.d.press("a")
    g.wait("battle", 300)
    g.step(40)
    g.tap("a")          # intro -> menu
    g.step(40)
    g.tap("a")          # FIGHT -> move list
    g.step(90)
    st = g.st()
    print("phase", st["battle"]["phase"])
    g.cmd(cmd="capture_frame", path=str(shots / "ours_moves.png"))
finally:
    g.close()
