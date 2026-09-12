-- to_grass.lua — clear the Oak warning, walk into the tall grass on Route 1
-- until a wild encounter fires, then save the battle anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/tg.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(400)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(300)
shot("/tmp/refprobe/tg00.png")
-- Oak warning dialogue: clear it with long-A
for i = 1, 8 do hold(C.GBA_KEY.A, 14); frames(120) end
shot("/tmp/refprobe/tg01.png")
-- now walk NORTH into the tall grass on Route 1
for i = 1, 20 do
  hold(C.GBA_KEY.UP, 68)
  frames(30)
  if i % 3 == 0 then shot(string.format("/tmp/refprobe/tg_%02d.png", i)) end
end
shot("/tmp/refprobe/tg_end.png")
print("grass walk done")
