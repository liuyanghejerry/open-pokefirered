-- door_step.lua — pixel-precise approach to the door tile: from the 1F
-- landing walk to the mat's west edge, then step DOWN onto (5,8).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- dense cell-by-cell: south 7 (to the bottom wall), then west one cell
-- at a time; after each west cell step DOWN once and screenshot to catch
-- the warp the moment the door tile is entered.
for i = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for i = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
  shot(string.format("/tmp/refprobe/ds_%02d.png", i))
end
frames(300)
shot("/tmp/refprobe/ds_final.png")
print("done")
