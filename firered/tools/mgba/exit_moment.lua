local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(300)
hold(C.GBA_KEY.LEFT, 98); hold(C.GBA_KEY.DOWN, 82); hold(C.GBA_KEY.LEFT, 18)
shot("/tmp/refprobe/e00.png")
hold(C.GBA_KEY.DOWN, 18)
shot("/tmp/refprobe/e01.png")
frames(60);  shot("/tmp/refprobe/e02.png")
frames(60);  shot("/tmp/refprobe/e03.png")
frames(120); shot("/tmp/refprobe/e04.png")
frames(120); shot("/tmp/refprobe/e05.png")
frames(120); shot("/tmp/refprobe/e06.png")
print("done")
