local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
hold(C.GBA_KEY.START, 6)
frames(90)
shot("/tmp/refprobe/sp00.png")
hold(C.GBA_KEY.B, 6)
frames(60)
hold(C.GBA_KEY.DOWN, 68)
frames(60)
shot("/tmp/refprobe/sp01.png")
hold(C.GBA_KEY.START, 6)
frames(90)
shot("/tmp/refprobe/sp02.png")
print("done")
