local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
hold(C.GBA_KEY.DOWN, 34)    -- hop off the porch
hold(C.GBA_KEY.DOWN, 34)    -- one more cell south
hold(C.GBA_KEY.RIGHT, 170)  -- 5 cells east to column 12
hold(C.GBA_KEY.UP, 306)     -- 9 cells north to the Oak trigger row
frames(180)
shot("/tmp/refprobe/z00_oak.png")
for i = 1, 44 do tap(C.GBA_KEY.A); frames(150) end
shot("/tmp/refprobe/z01_lab.png")
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 6); frames(140) end
shot("/tmp/refprobe/z02_starter.png")
for i = 1, 46 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/z03_rival.png")
print("done")
