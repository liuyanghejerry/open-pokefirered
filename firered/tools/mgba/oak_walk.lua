local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
-- continue from the door-step script's end state (redo its walk first)
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(200)
shot("/tmp/refprobe/ow00_out.png")
-- save the clean outdoor anchor
emu:saveStateFile("/tmp/refprobe/pallet_out.ss1")
emit_ok = true
-- Pallet: hop down, east 6 cells to column 12, north 7 to the Oak row
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
frames(150)
shot("/tmp/refprobe/ow01_oak.png")
-- Oak cutscene -> scripted walk into the lab: mash A
for i = 1, 44 do tap(C.GBA_KEY.A); frames(150) end
shot("/tmp/refprobe/ow02_lab.png")
print("oak walk done")
