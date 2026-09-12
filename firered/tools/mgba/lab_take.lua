local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
shot("/tmp/refprobe/lt00_free.png")
-- clear the remaining Oak dialogue
for i = 1, 14 do hold(C.GBA_KEY.A, 14); frames(100) end
shot("/tmp/refprobe/lt01.png")
-- walk north 7 cells, east 3 cells: face the middle ball (9,4) from (9,5)
hold(C.GBA_KEY.UP, 238)
frames(20)
hold(C.GBA_KEY.RIGHT, 102)
frames(20)
hold(C.GBA_KEY.UP, 18)
shot("/tmp/refprobe/lt02_facing_ball.png")
-- take it: A, then YES (top option)
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/lt03_ask.png")
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(400)
shot("/tmp/refprobe/lt04_taken.png")
-- rival cutscene into the battle: long-A through everything
for i = 1, 100 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/lt05_battle.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/lt06_saved.png")
print("lab take done")
