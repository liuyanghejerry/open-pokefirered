local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- try each direction: step one cell, then A x4
local dirs = { {C.GBA_KEY.RIGHT, "r"}, {C.GBA_KEY.DOWN, "d"}, {C.GBA_KEY.LEFT, "l"}, {C.GBA_KEY.UP, "u"} }
for _, d in ipairs(dirs) do
  local key, tag = d[1], d[2]
  hold(key, 34)
  for i = 1, 4 do
    tap(C.GBA_KEY.A); frames(120)
    shot(string.format("/tmp/refprobe/tm_%s_%d.png", tag, i))
  end
  frames(60)
end
print("talk matrix done")
