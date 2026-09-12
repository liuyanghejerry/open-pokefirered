local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
hold(C.GBA_KEY.LEFT, 68); hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 18)   -- turn to face Mom (east)
for i = 1, 10 do
  tap(C.GBA_KEY.A); frames(140)
  shot(string.format("/tmp/refprobe/v6_%02d.png", i))
end
print("done")
