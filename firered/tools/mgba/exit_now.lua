local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- close the BAG if open, then walk: south 3, west 3 to the door (5,8)
hold(C.GBA_KEY.B, 10); frames(60)
hold(C.GBA_KEY.DOWN, 102)
hold(C.GBA_KEY.LEFT, 102)
frames(400)
shot("/tmp/refprobe/en00_pallet.png")
-- Pallet: hop down, east 6 cells, north 9 to the Oak trigger
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(300)
shot("/tmp/refprobe/en01_oak.png")
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/en02_lab.png")
emu:saveStateFile("/tmp/refprobe/lab_free.ss1")
print("exit now done")
