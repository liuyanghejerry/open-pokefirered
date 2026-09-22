"""M884: drive the ROM's Pokémon-Center PC (11,1) and shoot the chain."""
import sys
from pathlib import Path
sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
import visual_oracle as vo
import shutil

WORK = Path("/tmp/m884/rom_box"); WORK.mkdir(parents=True, exist_ok=True)
mgba = vo.ensure_mgba()
state = vo.ensure_rom_state("viridian.ss1", None, mgba, WORK / "states")
for name in ("rom.gba", "rom.sav"):
    for src in (Path("/tmp/m883/oracle5"), Path("/tmp/m883/battery/oracle"), Path("/tmp/m882/oracle_fissure3")):
        if (src / name).exists():
            dst = WORK / name
            if not dst.exists():
                shutil.copy(src / name, dst)
            break

lines = [
    "load " + str(state),
    f"wait {vo.SETTLE_FRAMES}",
    "hold UP 96", "wait 30",
    "hold LEFT 40", "wait 30",
    "hold UP 64", "wait 30",
    "hold RIGHT 400", "wait 30",
    "hold LEFT 240", "wait 30",
    "hold B 4", "wait 30",
    "hold UP 32", "wait 240",
    "wait 60",
    "hold UP 64", "wait 60",     # the counter, (7,4)
    "hold RIGHT 64", "wait 20",  # -> (11,4)
    "hold UP 32", "wait 20",     # -> (11,2)
    "hold UP 8", "wait 20",      # face the terminal (blocked above)
    f"shot {WORK}/at_pc.png",
]
for i in range(1, 8):
    lines += [f"shot {WORK}/p{i}a.png", "hold A 4", "wait 40",
              f"shot {WORK}/p{i}b.png", "wait 160"]
lines += [f"shot {WORK}/p8a.png", "wait 90", f"shot {WORK}/p9a.png"]
vo.run_rom_script(WORK, lines, "rom_box_probe", mgba)
print("done")
