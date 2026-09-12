local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 146); hold(C.GBA_KEY.UP, 146); hold(C.GBA_KEY.LEFT, 34)
frames(500)                                    -- settle after the warp
-- (10,3) -> door (5,8): west 5 cells, south 5 cells at ~34 frames/cell
hold(C.GBA_KEY.LEFT, 176); hold(C.GBA_KEY.DOWN, 176)
shot("/tmp/refprobe/g00_atdoor.png")
frames(150)                                    -- warp outside
shot("/tmp/refprobe/g01_pallet.png")
-- Pallet: spawn (6,8) -> east 6 cells -> north 7 cells to the Oak row
hold(C.GBA_KEY.RIGHT, 204); hold(C.GBA_KEY.UP, 238)
frames(150)
shot("/tmp/refprobe/g02_oakrow.png")
-- Oak cutscene: mash through, the script walks into the lab
for i = 1, 26 do hold(C.GBA_KEY.A, 4); frames(160) end
shot("/tmp/refprobe/g03_lab.png")
print("done")
