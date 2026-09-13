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
    prev = 0
    for target in range(230, 248):
        g.step(target - prev)
        prev = target
        g.cmd(cmd="capture_frame", path=str(shots / f"s{target:03d}.png"))
finally:
    g.close()
