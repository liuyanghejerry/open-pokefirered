-- exit_v2.lua — from grid (4,4): south 8 cells to (4,12)? No — warp at
-- (6,12)/(7,12). From (4,4): south 8, east 3, south 1 onto the warp.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor2.ss1")
frames(60)
-- south 8 cells (avoid the table at row 4-5 x4-6: walk around)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.RIGHT, 48); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.RIGHT, 48); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(30)
shot("/tmp/refprobe/ev00.png")
frames(400)
shot("/tmp/refprobe/ev01.png")
-- outside now (hopefully): pallet walk
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(200)
shot("/tmp/refprobe/ev02.png")
print("exit v2 done")
