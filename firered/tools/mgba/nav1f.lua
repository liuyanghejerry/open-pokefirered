-- nav1f.lua — closed-loop walk inside the player's house 1F, stepping one
-- cell at a time with position-counter feedback, to pin the door warp.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function px() return emu:read8(0x0200140C) end
local function py() return emu:read8(0x0202169B) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/nav1f.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(300)
emit(string.format("1F start: x=%d y=%d", px(), py()))
local x0, y0 = px(), py()

-- south until y stalls two steps (wall) -> we hug the bottom row
local last, stall = py(), 0
for i = 1, 10 do
  hold(C.GBA_KEY.DOWN, 18)
  local y = py()
  emit(string.format("S%d y=%d", i, y))
  if y == last then stall = stall + 1 else stall = 0 end
  last = y
  if stall >= 2 then emit("south wall"); break end
end
-- west until x stalls two steps (wall) -> crosses the door tiles
last, stall = px(), 0
for i = 1, 12 do
  hold(C.GBA_KEY.LEFT, 18)
  local x = px()
  emit(string.format("W%d x=%d", i, x))
  if x == last then stall = stall + 1 else stall = 0 end
  last = x
  if stall >= 2 then emit("west wall"); break end
end
frames(200)
emu:screenshot("/tmp/refprobe/nav1f_end.png")
emit(string.format("end: x=%d y=%d", px(), py()))
out:close()
print("nav1f done")
