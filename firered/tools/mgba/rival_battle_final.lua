-- rival_battle_final.lua — replay to the ball, claim CHARMANDER (A at the
-- sweet spot), YES, then hold at the rival battle menu.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
for i = 1, 14 do hold(C.GBA_KEY.A, 14); frames(100) end
hold(C.GBA_KEY.UP, 238)
frames(20)
hold(C.GBA_KEY.RIGHT, 102)
frames(20)
hold(C.GBA_KEY.DOWN, 34)
-- the sweet spot: A, then LEFT+A twice (bp_04 showed the confirm at step 4)
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/rb00_confirm.png")
-- YES: top option
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rb01_yes.png")
-- nickname: skip with DOWN+A
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rb02_named.png")
-- rival cutscene into the first battle: long-A through everything
for i = 1, 90 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/rb03_battle.png")
-- freeze at the battle menu as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/rb04_saved.png")
print("rival battle chain done")
