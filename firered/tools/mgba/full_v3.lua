-- full_v3.lua — awake -> Mom dialogue -> out of the house -> Pallet ->
-- Oak trigger -> lab -> starter -> rival battle. Dense-A page advancing.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/fv3.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                                   -- warp to 1F, settle
-- to Mom and page through her dialogue
hold(C.GBA_KEY.LEFT, 50); hold(C.GBA_KEY.DOWN, 18)
for i = 1, 16 do
  tap(C.GBA_KEY.A); frames(150)
end
shot("/tmp/refprobe/v300_mom_done.png")
-- to the door: west/south hug, exit at (5,8)/(4,8)
hold(C.GBA_KEY.LEFT, 106); hold(C.GBA_KEY.DOWN, 106)
frames(400)
shot("/tmp/refprobe/v301_pallet.png")
-- Pallet: hop down, east along the south row, north at column 12
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
shot("/tmp/refprobe/v302_oak.png")
for i = 1, 40 do tap(C.GBA_KEY.A); frames(150) end
shot("/tmp/refprobe/v303_lab.png")
-- lab: north to the balls, take the middle one (Squirtle)
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 6); frames(140) end
shot("/tmp/refprobe/v304_starter.png")
for i = 1, 30 do tap(C.GBA_KEY.A); frames(140) end
shot("/tmp/refprobe/v305_rival.png")
for i = 1, 26 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/v306_battle.png")
emit("done")
out:close()
print("full_v3 done")
