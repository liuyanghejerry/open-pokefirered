local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                                   -- warp transition fully settled
hold(C.GBA_KEY.LEFT, 98); hold(C.GBA_KEY.DOWN, 82); hold(C.GBA_KEY.LEFT, 18)
shot("/tmp/refprobe/f00_atdoor.png")
frames(120)                                   -- warp out of the house
shot("/tmp/refprobe/f01_pallet.png")
frames(120); shot("/tmp/refprobe/f02.png")
frames(120); shot("/tmp/refprobe/f03.png")
print("done")
