-- navi_oak.lua — closed-loop walk from the pallet2 anchor to the Oak
-- trigger row using the two scanned position counters as relative
-- encoders (no absolute grid semantics needed).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function px() return emu:read8(0x0200140C) end
local function py() return emu:read8(0x0202169B) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/navi.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
local x0, y0 = px(), py()
emit(string.format("start x=%d y=%d", x0, y0))

-- EAST: 6 cells -> stop when (px - x0) reaches 6 (cap 16 cells)
local got = 0
for _ = 1, 16 do
  hold(C.GBA_KEY.RIGHT, 18)
  local x = px()
  got = x - x0
  emit(string.format("E x=%d (dx=%d)", x, got))
  if got >= 6 then break end
end
-- NORTH: 7 cells -> (py - y0) reaches -7
got = 0
for _ = 1, 16 do
  hold(C.GBA_KEY.UP, 18)
  local y = py()
  got = y - y0
  emit(string.format("N y=%d (dy=%d)", y, got))
  if got <= -7 then break end
end
frames(60)
emu:screenshot("/tmp/refprobe/navi_trigger.png")
emit("trigger row reached; mashing A")
for _ = 1, 24 do tap(C.GBA_KEY.A); frames(150) end
emu:screenshot("/tmp/refprobe/navi_after.png")
emit("done")
out:close()
print("navi done")
