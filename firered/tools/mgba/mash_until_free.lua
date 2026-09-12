-- mash_until_free.lua — mash A in long rounds, testing single-cell movement
-- after each batch; movement restored = event released. Then walk out.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/muf.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
for i = 1, 14 do hold(C.GBA_KEY.A, 14); frames(100) end
-- the starter-claim sequence
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/muf00.png")

-- mash batches: 60 taps per batch, then movement test
for batch = 1, 10 do
  for i = 1, 60 do tap(C.GBA_KEY.A); frames(100) end
  -- movement test: try RIGHT 1 cell, shot, LEFT 1 cell back
  local x_before = 0
  hold(C.GBA_KEY.RIGHT, 18); frames(30)
  local p = string.format("/tmp/refprobe/muf_t%02d.png", batch)
  shot(p)
  hold(C.GBA_KEY.LEFT, 18); frames(30)
  emit("batch " .. batch .. " tested")
end
shot("/tmp/refprobe/muf_end.png")
out:close()
print("mash until free done")
