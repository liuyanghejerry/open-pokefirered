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
-- claim CHARMANDER
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- skip nickname
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rm00_claimed.png")
-- walk toward Oak/NPC to trigger the rival cutscene
hold(C.GBA_KEY.UP, 68); frames(20)
hold(C.GBA_KEY.LEFT, 68); frames(20)
hold(C.GBA_KEY.LEFT, 34)
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/rm01_rival.png")
-- rival battle should start: freeze at the battle menu
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/rm02_saved.png")
print("rival meet done")
