import sys
from pathlib import Path
sys.path.insert(0, "firered/scripts")
from frlg import Game

OUT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/docs/regression-m525")
OUT.mkdir(parents=True, exist_ok=True)
g = Game()


def shot(label):
    st = g.st()
    print("captured", label, st.get("mode"), "coins", st.get("coins"), flush=True)
    g.cmd(cmd="capture_frame", path=str(OUT / f"slots-{label}.png"))


try:
    g.cmd(cmd="set_name", who="player", value="RED")
    g.cmd(cmd="warp", map="CeladonCity_GameCorner", x=4, y=6)
    g.step(20)
    g.cmd(cmd="give_item", item="COIN_CASE", qty=1)
    g.cmd(cmd="set_coins", amount=60)
    g.step(4)
    # Face the machine at (5,6) and read its sign.
    g.tap("right"); g.step(8)
    g.tap("a"); g.step(30)          # "A slot machine! Want to play?"
    # Finish the typing and confirm YES (the cursor starts on YES).
    for _ in range(6):
        if g.mode() == "slots":
            break
        g.tap("a"); g.step(20)
    print("mode after YES:", g.mode(), flush=True)
    assert g.mode() == "slots", "the machine never opened"
    shot("1-betting")
    # Wager three coins (SELECT is the port's R) and spin.
    g.tap("select"); g.step(6)
    print("coins after the wager:", g.st().get("coins"), flush=True)
    shot("2-spinning")
    # Stop the three reels: 40 frames apart so the strips are clearly rolling.
    for _ in range(3):
        g.step(40)
        g.tap("a"); g.step(6)
    print("mode after the third stop:", g.mode(), flush=True)
    g.step(60)
    shot("3-settle")
    # Let the win (or the 60-frame "darn") play out.
    g.step(500)
    print("mode after the payout:", g.mode(), "coins", g.st().get("coins"), flush=True)
    # The COMBOS window is the wager phase's own RIGHT press.
    g.step(20)
    g.tap("right"); g.step(10)
    shot("4-combos")
finally:
    g.close()
