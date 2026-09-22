"""M882: sweep `pre_frames` for the FISSURE scene's ROM drive and report which
value lands the shot on a shake frame (the anim only runs when the OHKO roll
succeeds)."""
import sys
from pathlib import Path
sys.path.insert(0, "/Users/liuyanghe02/develop/open-pokefirered/firered/scripts")
from frlg import ROOT
import visual_oracle as vo
from PIL import Image

WORK = Path("/tmp/m882/rom_sweep")
WORK.mkdir(parents=True, exist_ok=True)
mgba = vo.ensure_mgba()
state = vo.ensure_rom_state("battle_oaks_lab_rival.ss1", None, mgba, WORK / "states")
# the oracle keeps a rom copy in the work dir
import shutil
for name in ("rom.gba", "rom.sav"):
    src = Path("/tmp/m882/oracle_fissure2") / name
    dst = WORK / name
    if src.exists() and not dst.exists():
        shutil.copy(src, dst)

probe = {i: Image.open(f"/tmp/m882/rom_fissure3/f{i:04d}.png").convert("RGB").load()
         for i in range(110, 145)}


def diff(a, b):
    n = 0
    for y in range(160):
        for x in range(240):
            pa = a[x, y]
            pb = b[x, y]
            if abs(pa[0] - pb[0]) + abs(pa[1] - pb[1]) + abs(pa[2] - pb[2]) > 20:
                n += 1
    return n


for pre in [0, 1, 2, 3, 4, 5, 6, 7, 8]:
    png = WORK / f"shot_pre{pre}.png"
    lines = vo.rom_move_anim_fissure_scene_lines(state, png, 6, pre)
    vo.run_rom_script(WORK, lines, f"sweep_pre{pre}", mgba)
    ours = Image.open(png).convert("RGB").load()
    best = sorted((diff(ours, probe[i]), i) for i in range(110, 145))[:2]
    print(f"pre={pre}: best probe match " + ", ".join(f"{i} ({n}px)" for n, i in best),
          flush=True)
