import sys
from pathlib import Path
sys.path.insert(0, "scripts")
import visual_oracle as vo
import frlg
from frlg import Game

out = Path("/tmp/m906/bt_anchor2"); out.mkdir(parents=True, exist_ok=True)
shots = out / "shots"; shots.mkdir(exist_ok=True)
rom_shots = Path("/tmp/m906/oracle10d/shots")

g = Game()
try:
    frlg.m01_boot(g)
    vo.rust_walk_into_rival_battle(g)
    g.step(100)
    caps = {}
    for i in range(100, 201):
        p = shots / f"cap_{i:03d}.png"
        g.cmd(cmd="capture_frame", path=str(p))
        caps[i] = p
        g.step(1)
finally:
    g.close()

excl = vo.SCENE_EXCLUDE.get("battle_typing")
roms = [vo.load(rom_shots / f"rom_battle_typing_f{i:02d}.png")
        for i in range(vo.SCENE_BATTLE_TYPING_FRAMES)]
ours = {i: vo.load(p) for i, p in caps.items()}
best = None
for anchor in range(110, 145):
    if anchor + vo.SCENE_BATTLE_TYPING_FRAMES - 1 > 200:
        break
    tot = 0
    off = []
    for i, rom in enumerate(roms):
        st = vo.diff_stats(rom, ours[anchor + i], exclude=excl)
        tot += st["diff_pixels"]
        if st["diff_pixels"]:
            off.append((i, st["diff_pixels"]))
    print(f"anchor {anchor}: total {tot}px, non-zero frames {len(off)}/{len(roms)} {off[:6]}")
    if best is None or tot < best[1]:
        best = (anchor, tot)
print("BEST:", best)
