local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- long south walk: 3 rounds of 100 frames
for i = 1, 3 do
  hold(C.GBA_KEY.DOWN, 100); frames(20)
  shot(string.format("/tmp/refprobe/sw_%02d.png", i))
end
frames(300)
shot("/tmp/refprobe/sw_end.png")
print("done")
