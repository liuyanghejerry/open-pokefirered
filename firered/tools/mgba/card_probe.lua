-- card_probe.lua — the TRAINER CARD front, for the M661 comparison.
--
-- From the `pallet_outdoor.ss1` savestate: START, walk the cursor to the top of
-- the list (the UP presses saturate on POKéDEX), three DOWNs to the
-- player-name row, one A, then a screenshot per frame while the card slides in.
--
-- The savestate may already have a page open, so START is pressed first and
-- then B once to normalise, and `row_top.png` / `row_player.png` are captured
-- so the cursor's position is on the record (the help bar names the row:
-- "Check your money and other game data." is the card).
--
-- Writes /tmp/m661/rom/: row_top.png, row_player.png and card_001..090.png —
-- the last is the settled card front (docs/regression-m661).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end

emu:loadStateFile("/tmp/vo-m659/states/pallet_outdoor.ss1")
frames(30)
hold(C.GBA_KEY.START, 4); frames(40)
hold(C.GBA_KEY.B, 4); frames(30)
hold(C.GBA_KEY.START, 4); frames(40)
for _ = 1, 12 do hold(C.GBA_KEY.UP, 3); frames(14) end
shot("/tmp/m661/rom/row_top.png")
for _ = 1, 3 do hold(C.GBA_KEY.DOWN, 3); frames(16) end
shot("/tmp/m661/rom/row_player.png")
hold(C.GBA_KEY.A, 4)
for i = 1, 90 do shot(string.format("/tmp/m661/rom/card_%03d.png", i)) end
print("done")
