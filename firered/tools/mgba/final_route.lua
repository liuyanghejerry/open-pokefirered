local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                                   -- warp to 1F, land (7,4)
-- right 2 cells around the table corner, then south 4 cells to the door row
hold(C.GBA_KEY.RIGHT, 68); hold(C.GBA_KEY.DOWN, 136)
-- west 4 cells onto the door tile (5,8) -> warp outside
hold(C.GBA_KEY.LEFT, 136)
frames(400)
shot("/tmp/refprobe/w00_pallet.png")
-- Pallet: hop down, east 6 cells to column 12, north 7 to the Oak row
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
frames(150)
shot("/tmp/refprobe/w01_oak.png")
-- Oak cutscene -> scripted walk into the lab: mash A
for i = 1, 44 do tap(C.GBA_KEY.A); frames(150) end
shot("/tmp/refprobe/w02_lab.png")
-- lab: north 7, east 3, face the middle ball, take it
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 6); frames(140) end
shot("/tmp/refprobe/w03_starter.png")
for i = 1, 34 do tap(C.GBA_KEY.A); frames(140) end
shot("/tmp/refprobe/w04_rival.png")
for i = 1, 30 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/w05_battle.png")
print("done")
