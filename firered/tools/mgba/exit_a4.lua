-- exit_a4.lua — from grid (3,4): east 3 (around the table's left edge at
-- row 4? row 4 x3 is wall...). Actually from the map: row 4 = '###.....'
-- so x3 is WALL at row 4. Player at (3,4) must go back north 1 to row 3
-- (open), east past the table, then south to the exit.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/oak_done.ss1")
frames(60)
-- north 1 to row 3 (open), east 6 past the table, south 9 to the exit row
hold(C.GBA_KEY.UP, 34); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 272); frames(20)
shot("/tmp/refprobe/e4_00.png")
-- now at the exit row: west 1 to the warp (6,12), south onto it
hold(C.GBA_KEY.LEFT, 18); frames(20)
hold(C.GBA_KEY.DOWN, 34); frames(30)
frames(400)
shot("/tmp/refprobe/e4_01_pallet.png")
-- pallet walk + north grass
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/e4_02.png")
for i = 1, 24 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  if i % 6 == 0 then shot(string.format("/tmp/refprobe/e4_%02d.png", i)) end
end
shot("/tmp/refprobe/e4_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
print("exit a4 done")
