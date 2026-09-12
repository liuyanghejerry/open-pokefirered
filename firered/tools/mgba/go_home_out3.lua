local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/gh.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- clear all Oak dialogue first (modal lock)
for i = 1, 40 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/gh00b_cleared.png")
-- lab exit: south to the bottom wall, west to the door column, south out
hold(C.GBA_KEY.DOWN, 238)
frames(20)
hold(C.GBA_KEY.LEFT, 170)
frames(20)
hold(C.GBA_KEY.DOWN, 136)
frames(20)
hold(C.GBA_KEY.RIGHT, 34)
frames(400)
shot("/tmp/refprobe/gh00_pallet.png")
-- pallet: back home is the west house; enter it
hold(C.GBA_KEY.UP, 34); frames(30)
hold(C.GBA_KEY.LEFT, 170); frames(30)
hold(C.GBA_KEY.UP, 68); frames(30)
-- find the player-house door: from pallet center walk west/up until the mat
hold(C.GBA_KEY.LEFT, 136); frames(30)
hold(C.GBA_KEY.UP, 102); frames(30)
shot("/tmp/refprobe/gh01_front.png")
-- enter the house: up through the door
hold(C.GBA_KEY.UP, 102); frames(400)
shot("/tmp/refprobe/gh02_inside.png")
print("phase A done")
out:close()
