-- newgame_v4.lua — clean NEW GAME rerun with dense observation.
-- Phase A: warp down to 1F, watch for the auto dialogue WITHOUT pressing
-- anything (it may have been eaten by the old walk keys).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                       -- warp to 1F, no keys during settling
for i = 1, 12 do
  frames(45)
  shot(string.format("/tmp/refprobe/v4_idle_%02d.png", i))
end
print("phase A done")
