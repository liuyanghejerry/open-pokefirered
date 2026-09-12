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
-- claim CHARMANDER: A, YES
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rf00_nickname.png")
-- skip the nickname: NO
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rf01_named.png")
-- rival cutscene -> the first battle: long-A through
for i = 1, 80 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/rf02_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/rf03_saved.png")
print("rival final done")
