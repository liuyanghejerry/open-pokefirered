local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- re-free: hold A 60 x2 to reach the free state (verified in last_try)
hold(C.GBA_KEY.A, 60); frames(200)
hold(C.GBA_KEY.A, 60); frames(200)
hold(C.GBA_KEY.B, 60); frames(100)
shot("/tmp/refprobe/c000_free.png")
for i = 1, 6 do
  hold(C.GBA_KEY.RIGHT, 34)
  shot(string.format("/tmp/refprobe/c0_%02d.png", i))
end
print("done")
