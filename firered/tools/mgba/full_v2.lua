-- full_v2.lua — Mom dialogue calibration + exit + Oak + starter + rival battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/full2.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end
local function shot(p) frames(1); emu:screenshot(p); emit("shot " .. p) end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(300)                                   -- warp to 1F
shot("/tmp/refprobe/f00_1f.png")
-- face Mom (8,4) from the stairs: west 3 cells, south 1
hold(C.GBA_KEY.LEFT, 50); hold(C.GBA_KEY.DOWN, 18)
shot("/tmp/refprobe/f01_facing_mom.png")
-- page through her dialogue with dense shots
for i = 1, 24 do
  shot(string.format("/tmp/refprobe/mom_%02d.png", i))
  tap(C.GBA_KEY.A)
  frames(130)
end
shot("/tmp/refprobe/f02_after_mom.png")
io.open("/tmp/refprobe/PHASE", "w"):write("mom done")
out:close()
print("full_v2 phase 1 done")
