local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
for i = 1, 14 do hold(C.GBA_KEY.A, 14); frames(100) end
hold(C.GBA_KEY.UP, 238)
frames(20)
hold(C.GBA_KEY.RIGHT, 102)
frames(20)
hold(C.GBA_KEY.DOWN, 34)
-- now below the ball row: try A at each position stepping LEFT
for i = 1, 6 do
  shot(string.format("/tmp/refprobe/bp_%02d.png", i))
  hold(C.GBA_KEY.A, 14); frames(150)
  hold(C.GBA_KEY.LEFT, 34)
  frames(60)
end
shot("/tmp/refprobe/bp_end.png")
print("done")
