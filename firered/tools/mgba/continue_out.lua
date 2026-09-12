local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- finish the doorway dialogue
for i = 1, 20 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/co00.png")
-- out of the house: south past the doormat
hold(C.GBA_KEY.DOWN, 68); frames(100)
shot("/tmp/refprobe/co01.png")
-- Pallet: east to column 12, north to the Oak trigger
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(200)
shot("/tmp/refprobe/co02_oak.png")
-- Oak cutscene: mash through to the lab
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/co03_lab.png")
-- inside the lab: north to the balls, take the middle one
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
for i = 1, 12 do hold(C.GBA_KEY.A, 14); frames(130) end
shot("/tmp/refprobe/co04_starter.png")
-- YES confirm
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- nickname skip
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- rival cutscene into the battle
for i = 1, 100 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/co05_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/co06_saved.png")
print("continue out done")
