local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
-- to Mom (8,4): from (7,7) -> right 1 -> up 2-3 -> face her and talk
hold(C.GBA_KEY.RIGHT, 34)
hold(C.GBA_KEY.UP, 98)
shot("/tmp/refprobe/mt00_facing.png")
for i = 1, 16 do
  hold(C.GBA_KEY.A, 6); frames(150)
  shot(string.format("/tmp/refprobe/mt_%02d.png", i))
end
shot("/tmp/refprobe/mt_end.png")
print("done")
