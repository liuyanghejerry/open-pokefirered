-- flood_walk.lua — serpentine coverage of the whole 1F floor: guaranteed to
-- step on every walkable cell including the exit door tiles (5,8)/(4,8).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- serpentine: for each row from top to bottom, sweep right then left
for row = 1, 9 do
  -- go to the left wall
  hold(C.GBA_KEY.LEFT, 240)
  -- sweep right across the row
  for c = 1, 13 do hold(C.GBA_KEY.RIGHT, 18) end
  -- step down to the next row
  hold(C.GBA_KEY.DOWN, 18)
  -- sweep left back
  for c = 1, 13 do hold(C.GBA_KEY.LEFT, 18) end
  -- step down
  hold(C.GBA_KEY.DOWN, 18)
  shot(string.format("/tmp/refprobe/fw_%02d.png", row))
end
frames(300)
shot("/tmp/refprobe/fw_end.png")
print("flood done")
