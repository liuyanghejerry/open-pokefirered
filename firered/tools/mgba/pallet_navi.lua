-- pallet_navi.lua — counter-feedback navigation across Pallet Town to the
-- Oak trigger at grid (12,1) == counters (x'=26, y'=8), then the cutscene,
-- the lab, the starter choice and the rival battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function px() return emu:read8(0x0200140C) end
local function py() return emu:read8(0x0202169B) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/pn.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
emit(string.format("start x'=%d y'=%d", px(), py()))

-- EAST 5 cells: x' 21 -> 26
for i = 1, 12 do
  hold(C.GBA_KEY.RIGHT, 34)
  emit(string.format("E x'=%d", px()))
  if px() >= 26 then break end
end
-- SOUTH 7 cells: y' 1 -> 8
for i = 1, 12 do
  hold(C.GBA_KEY.DOWN, 34)
  emit(string.format("S y'=%d", py()))
  if py() >= 8 then break end
end
frames(60)
shot("/tmp/refprobe/pn00_at_row.png")
-- NORTH 7 cells back up to the trigger row (grid y=1)
for i = 1, 12 do
  hold(C.GBA_KEY.UP, 34)
  emit(string.format("N y'=%d", py()))
  if py() <= 1 then break end
end
frames(90)
shot("/tmp/refprobe/pn01_trigger.png")
-- Oak cutscene -> scripted walk to the lab -> dialogue: mash A
for i = 1, 40 do
  tap(C.GBA_KEY.A); frames(140)
end
shot("/tmp/refprobe/pn02_lab.png")
-- lab: door at south (6,12); balls at (8..10,4)
hold(C.GBA_KEY.UP, 238)      -- 7 cells north
hold(C.GBA_KEY.RIGHT, 102)   -- 3 cells east -> face the middle ball
hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 6); frames(140) end
shot("/tmp/refprobe/pn03_starter.png")
-- rival cutscene/battle follows: keep mashing and watch
for i = 1, 40 do
  tap(C.GBA_KEY.A); frames(130)
  if i % 10 == 0 then shot(string.format("/tmp/refprobe/pn4_%02d.png", i)) end
end
shot("/tmp/refprobe/pn05_end.png")
emit("done")
out:close()
print("pallet navi done")
