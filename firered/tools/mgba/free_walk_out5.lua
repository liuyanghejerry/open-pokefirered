-- free_walk_out.lua — from lab_free2.ss1 (free in the lab at ~(6,4)):
-- east 2, south 8 along the right side, west 1, south onto the warp ->
-- Pallet -> north -> grass entry.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/lab_free2.ss1")
frames(60)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
hold(C.GBA_KEY.DOWN, 272); frames(20)
shot("/tmp/refprobe/fw00.png")
-- the exit attempt triggers Oak's chase dialogue: clear it (long-A x60)
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fw00b_oakcleared.png")
-- clear ALL pending dialogue at the claim spot first (pixel-gated)
for round = 1, 20 do
  for i = 1, 10 do hold(C.GBA_KEY.A, 14); frames(90) end
  local im_test = nil
end
shot("/tmp/refprobe/fw00c_cleared.png")
-- NOW the exit: interleave walk+mash until the green-pixel gate passes
for attempt = 1, 10 do
  hold(C.GBA_KEY.DOWN, 136); frames(20)
  hold(C.GBA_KEY.LEFT, 68); frames(20)
  hold(C.GBA_KEY.DOWN, 102); frames(30)
  frames(200)
  for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(80) end
  shot(string.format("/tmp/refprobe/fwA_%02d.png", attempt))
end
-- final: step down onto the door tile (player is right above it)
hold(C.GBA_KEY.DOWN, 34); frames(30)
frames(500)
shot("/tmp/refprobe/fw01_pallet.png")
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/fw02.png")
for i = 1, 24 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  if i % 6 == 0 then shot(string.format("/tmp/refprobe/fw_%02d.png", i)) end
end
shot("/tmp/refprobe/fw_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/fw_saved.png")
print("free walk out done")
