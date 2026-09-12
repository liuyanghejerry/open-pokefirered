local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- page through the Oak intro (6 pages of long-A)
for i = 1, 10 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fp00_choose.png")
-- walk to the middle ball: north 7 cells, east 3, face up
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
shot("/tmp/refprobe/fp01_atball.png")
-- take it: A, then YES (up) + A
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/fp02_confirm.png")
hold(C.GBA_KEY.UP, 18); frames(50)
hold(C.GBA_KEY.A, 14); frames(400)
shot("/tmp/refprobe/fp03_taken.png")
-- rival cutscene rolls: long-A through it into the battle
for i = 1, 70 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fp04_battle.png")
for i = 1, 40 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fp05.png")
-- freeze the battle as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
print("final push done")
