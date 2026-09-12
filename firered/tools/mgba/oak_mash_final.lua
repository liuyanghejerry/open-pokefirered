-- oak_mash_final.lua — from lab_free.ss1: massive A-mashing through the
-- post-starter Oak dialogue, then exit the lab south.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
shot("/tmp/refprobe/om00_start.png")
-- massive mash through ALL post-starter dialogue
for i = 1, 140 do
  hold(C.GBA_KEY.A, 20); frames(110)
  if i % 20 == 0 then shot(string.format("/tmp/refprobe/om_%02d.png", i)) end
end
shot("/tmp/refprobe/om_end.png")
-- now walk south to the lab exit: down to the bottom wall, west to the door
hold(C.GBA_KEY.DOWN, 204); frames(30)
hold(C.GBA_KEY.LEFT, 136); frames(30)
hold(C.GBA_KEY.DOWN, 68); frames(30)
frames(400)
shot("/tmp/refprobe/om01_out.png")
-- pallet: hop down, east, north
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(300)
shot("/tmp/refprobe/om02.png")
print("done")
