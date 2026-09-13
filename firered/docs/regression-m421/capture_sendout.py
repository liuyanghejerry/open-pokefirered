"""Smoke-capture our send-out frames through the debug server (M421)."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path("scripts").resolve()))
import visual_oracle as vo

work = Path("/tmp/m421-smoke")
work.mkdir(parents=True, exist_ok=True)
shots = work / "shots"
shots.mkdir(exist_ok=True)

g = vo.Game(save_path=work / "ours.json")
try:
    g.cmd(cmd="set_name", who="rival", value="AAAAAAA")
    g.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=5, y=5)
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=5, ivs=[31]*6)
    g.cmd(cmd="set_flag", name="starter_chosen", value=True)
    g.face("up")
    g.d.press("a")
    g.wait("battle", 300)
    g.step(30)
    g.tap("a")
    g.step(10)
    g.tap("a")
    g.step(10)
    g.tap("a")          # -> the send-out starts
    # shoot the timeline: 0..150 in the ROM's frame-table's interesting spots
    for t in (0, 8, 20, 33, 45, 55, 62, 70, 80, 84, 88, 92, 95, 100, 110, 120, 130, 145):
        cur = g.st()["battle"].get("sendout")
        while cur is None or cur < t:
            g.step(1)
            cur = g.st()["battle"].get("sendout")
        g.cmd(cmd="capture_frame", path=str(shots / f"t{t:03d}.png"))
    print("captured", len(list(shots.glob("*.png"))), "frames")
finally:
    g.close()
