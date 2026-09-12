local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/rn00.png")
-- advance one page: the naming screen appears after this A
tap(C.GBA_KEY.A); frames(200)
shot("/tmp/refprobe/rn01_naming.png")
-- GBA START = default name on the naming screen
hold(C.GBA_KEY.START, 10); frames(150)
shot("/tmp/refprobe/rn02_default.png")
-- A to confirm
tap(C.GBA_KEY.A); frames(200)
shot("/tmp/refprobe/rn03_confirmed.png")
frames(200)
shot("/tmp/refprobe/rn04.png")
print("done")
