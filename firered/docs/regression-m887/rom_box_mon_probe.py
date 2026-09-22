"""M887: one mon in box 0 slot 0, cursor moved off it (slot 1) so the PKMN DATA
panel stays in the 'no display mon' state."""
import sys
from pathlib import Path
sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
import visual_oracle as vo
WORK = Path("/tmp/m887/rom"); WORK.mkdir(parents=True, exist_ok=True)
mgba = vo.ensure_mgba()
lab = vo.ensure_rom_state("battle_oaks_lab_rival.ss1", None, mgba, WORK / "states")
vir = vo.ensure_rom_state("viridian.ss1", None, mgba, WORK / "states")
base = [
    "load " + str(lab),
    "grab_box_mon 0",
    "load " + str(vir),
    "put_box_mon 0 0",
    f"wait {vo.SETTLE_FRAMES}",
    "hold UP 96", "wait 30",
    "hold LEFT 40", "wait 30",
    "hold UP 64", "wait 30",
    "hold RIGHT 400", "wait 30",
    "hold LEFT 240", "wait 30",
    "hold B 4", "wait 30",
    "hold UP 32", "wait 240",
    "wait 60",
    "hold UP 64", "wait 60",
    "hold RIGHT 64", "wait 20",
    "hold UP 32", "wait 20",
    "hold UP 8", "wait 20",
]
lines = list(base)
for i in range(6):
    lines += ["hold A 4", "wait 200"]
lines += [f"shot {WORK}/box6.png", "wait 60",
          "hold RIGHT 4", "wait 120", f"shot {WORK}/box6_right.png",
          "wait 120", f"shot {WORK}/box6_right2.png"]
vo.run_rom_script(WORK, lines, "rom_box_mon_probe2", mgba)
print("done")
