local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/gfs_24.ss1")
frames(30)
shot("/tmp/refprobe/cc00_here.png")
-- page through until "Which one will you choose" appears (free state)
for i = 1, 20 do hold(C.GBA_KEY.A, 14); frames(70) end
shot("/tmp/refprobe/cc01_which.png")
-- the player is free at this point: walk RIGHT 3 cells toward the balls
hold(C.GBA_KEY.RIGHT, 102); frames(20)
shot("/tmp/refprobe/cc02.png")
-- face up at the middle ball and press A
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(250)
shot("/tmp/refprobe/cc03_ask.png")
-- YES: top option
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(400)
shot("/tmp/refprobe/cc04_taken.png")
-- rival cutscene into the battle
for i = 1, 120 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/cc05_battle.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/cc06_saved.png")
print("choose continue done")
