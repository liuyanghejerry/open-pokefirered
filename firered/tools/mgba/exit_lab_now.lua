-- exit_lab_now.lua — from the rtm_end state (at the lab exit): walk down
-- through the door warp, then into Pallet toward the Oak trigger.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor2.ss1")
frames(60)
shot("/tmp/refprobe/el00.png")
-- step down through the door warp
hold(C.GBA_KEY.DOWN, 68); frames(30)
frames(300)
shot("/tmp/refprobe/el01_pallet.png")
-- Pallet: hop down, east to column 12, north to the Oak trigger
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(200)
shot("/tmp/refprobe/el02_oak.png")
-- rival battle cutscene: long-A mash
for i = 1, 120 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/el03.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/el04_saved.png")
print("exit lab done")
