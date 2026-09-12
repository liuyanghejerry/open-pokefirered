-- exit_from_moved.lua — from lab_moved.ss1 (player ~grid (3,2), movement
-- restored): walk around the table and out the south exit, then Pallet ->
-- north -> grass.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_moved.ss1")
frames(60)
-- clear the pending Oak dialogue FIRST (it modal-blocks the exit)
for i = 1, 80 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/em00b_oak_done.png")
-- from (3,2): the table is at rows 4-5 x4-8; go around its left edge:
-- south 2 to (3,4)... row 4 x3 is '#'. Go south to row 3 (open), east past
-- the table (x9+), south to row 6, then to the exit (6,12).
hold(C.GBA_KEY.DOWN, 34); frames(20)      -- (3,3)
hold(C.GBA_KEY.RIGHT, 170); frames(20)    -- east to (9,3)
hold(C.GBA_KEY.DOWN, 170); frames(20)     -- south to (9,5)... open rows 5
hold(C.GBA_KEY.DOWN, 136); frames(20)     -- more south
hold(C.GBA_KEY.LEFT, 102); frames(20)     -- west to (6,~11)
hold(C.GBA_KEY.DOWN, 68); frames(30)      -- onto the warp
frames(400)
shot("/tmp/refprobe/em00.png")
-- pallet walk + north grass
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/em01.png")
for i = 1, 24 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  if i % 6 == 0 then shot(string.format("/tmp/refprobe/em_%02d.png", i)) end
end
shot("/tmp/refprobe/em_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/em_saved.png")
print("exit from moved done")
