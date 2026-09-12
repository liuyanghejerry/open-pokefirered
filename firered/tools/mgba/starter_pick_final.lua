local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/sp00.png")
-- Oak explanation: long-A mash
for i = 1, 40 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/sp01.png")
-- walk to the middle ball: up to the table row, east to the middle ball
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34); frames(20)
shot("/tmp/refprobe/sp02.png")
-- claim it: A -> YES
hold(C.GBA_KEY.A, 20); frames(250)
shot("/tmp/refprobe/sp03.png")
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/sp04_taken.png")
-- nickname: NO
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- rival cutscene into the battle: long-A through
for i = 1, 150 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/sp05_battle.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/sp06_saved.png")
print("starter pick done")
