local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
-- continue from lab_end.ss1 (starter taken, free in the lab)
emu:loadStateFile("/tmp/refprobe/lab_end.ss1")
frames(30)
hold(C.GBA_KEY.DOWN, 102)   -- 3 cells south onto RivalBattleTriggerMid
frames(400)
shot("/tmp/refprobe/rt00_rival.png")
-- rival dialogue + battle intro: mash A
for i = 1, 50 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/rt01_battle.png")
-- battle menu: FIGHT is the left option; A picks the first move
hold(C.GBA_KEY.A, 10); frames(300)
shot("/tmp/refprobe/rt02_move.png")
-- freeze the battle for the per-move capture round
emu:saveStateFile("/tmp/refprobe/rival_battle.ss1")
shot("/tmp/refprobe/rt03_saved.png")
print("rival trigger done")
