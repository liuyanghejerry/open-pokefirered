local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/rb.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- Oak explains / gives the Pokedex; rival enters and challenges: long-A mash
for i = 1, 70 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/rbgo_00.png")
for i = 1, 70 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/rbgo_01.png")
-- battle menu should be up: FIGHT is the first option (left), A picks it
hold(C.GBA_KEY.A, 14); frames(250)
shot("/tmp/refprobe/rbgo_02_moves.png")
-- first move (top option): A
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rbgo_03_attack.png")
-- the battle should now be running (rival's POKéMON out)
for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/rbgo_04_inbattle.png")
emu:saveStateFile("/tmp/refprobe/rival_battle.ss1")
shot("/tmp/refprobe/rbgo_05_saved.png")
out:close()
print("rival battle push done")
