local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do hold(C.GBA_KEY.LEFT, 18) end
-- walk left onto (5,7) then down onto the door warp (5,8)
hold(C.GBA_KEY.LEFT, 68)
hold(C.GBA_KEY.DOWN, 34)
frames(300)
shot("/tmp/refprobe/t10_out.png")
frames(150)
shot("/tmp/refprobe/t11.png")
print("done")
