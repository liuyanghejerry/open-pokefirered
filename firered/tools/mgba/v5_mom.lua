local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- from the landing (11,3): west 2 cells, south 1 -> face Mom at (9,4)
hold(C.GBA_KEY.LEFT, 68); hold(C.GBA_KEY.DOWN, 34)
shot("/tmp/refprobe/v5_00_facing.png")
for i = 1, 8 do
  tap(C.GBA_KEY.A); frames(140)
  shot(string.format("/tmp/refprobe/v5_%02d.png", i))
end
print("done")
