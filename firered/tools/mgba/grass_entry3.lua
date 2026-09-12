-- grass_entry.lua — replay the whole verified chain to Route 1's edge, then
-- walk NORTH into the tall grass (the gap between the tree walls) until a
-- wild encounter fires; freeze it as the battle anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/ge.log", "w")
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
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- mash until movement restores (gate: verify by stepping RIGHT/LEFT and
-- checking the pixel position changed)
for batch = 1, 15 do
  for i = 1, 60 do tap(C.GBA_KEY.A); frames(100) end
  -- movement test: RIGHT 2 cells then shot; if blocked we stay
  local a = emu:read8(0x02000CA7)
  hold(C.GBA_KEY.RIGHT, 68); frames(30)
  local b = emu:read8(0x02000CA7)
  shot(string.format("/tmp/refprobe/ge_m%02d.png", batch))
  if b ~= a then
    emit("movement restored at batch " .. batch)
    break
  end
end
emu:saveStateFile("/tmp/refprobe/lab_moved.ss1")
shot("/tmp/refprobe/lab_moved.png")
-- exit the lab
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.LEFT, 68); frames(20)
hold(C.GBA_KEY.DOWN, 18); frames(30)
frames(400)
-- pallet: hop down, east, north
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/ge00_route1.png")
-- walk NORTH into the grass gap (the entry between the trees)
for i = 1, 24 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  if i % 4 == 0 then shot(string.format("/tmp/refprobe/ge_%02d.png", i)) end
end
shot("/tmp/refprobe/ge_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/ge_saved.png")
out:close()
print("grass entry done")
