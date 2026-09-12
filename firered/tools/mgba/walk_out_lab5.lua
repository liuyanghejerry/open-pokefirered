-- walk_out_lab.lua — event released (movement works). Walk: south 8 along
-- the right side, west 2, south 1 onto the exit warp.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
for i = 1, 14 do hold(C.GBA_KEY.A, 14); frames(100) end
-- claim starter
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- mash batches until movement restores (60 taps x up to 10 batches)
for batch = 1, 10 do
  for i = 1, 60 do tap(C.GBA_KEY.A); frames(100) end
  hold(C.GBA_KEY.RIGHT, 18); frames(30)
  hold(C.GBA_KEY.LEFT, 18); frames(30)
end
-- movement restored: walk the exit route (south along the right side)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.LEFT, 68); frames(20)
hold(C.GBA_KEY.DOWN, 18); frames(30)
frames(400)
shot("/tmp/refprobe/wol00_out.png")
-- pallet: hop down, east, north to Oak
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(200)
shot("/tmp/refprobe/wol01_oak.png")
-- rival cutscene into the battle: LONG A-mash (500 taps)
for i = 1, 500 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/wol02.png")
for i = 1, 200 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/wol02b.png")
-- walk down through the lab exit door with the rival following
hold(C.GBA_KEY.DOWN, 136); frames(30)
hold(C.GBA_KEY.DOWN, 136); frames(30)
frames(300)
shot("/tmp/refprobe/wol02c.png")
-- continue mashing through the doorway dialogue
for i = 1, 300 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/wol02d.png")
-- outside: walk to the north Oak trigger
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/wol02e.png")
-- rival battle cutscene: massive mash
for i = 1, 400 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/wol02f.png")
-- walk around the tall grass to trigger a wild encounter
for i = 1, 30 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  hold(C.GBA_KEY.LEFT, 34); frames(20)
  hold(C.GBA_KEY.RIGHT, 34); frames(20)
  if i % 4 == 0 then shot(string.format("/tmp/refprobe/wg_%02d.png", i)) end
end
shot("/tmp/refprobe/wg_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/wg_saved.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/wol03_saved.png")
print("walk out lab done")
