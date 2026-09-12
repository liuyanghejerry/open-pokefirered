-- push_rival_now.lua — from battle_anchor.ss1 (post-claim, rival nearby):
-- massive A-mash through the entire rival cutscene into the battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/prn.log", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
for i = 1, 100 do
  tap(C.GBA_KEY.A); frames(110)
end
-- now WALK toward the lab exit: down 8, west 1 — the rival follows and
-- the battle triggers at the exit
hold(C.GBA_KEY.DOWN, 272); frames(30)
hold(C.GBA_KEY.LEFT, 18); frames(20)
hold(C.GBA_KEY.DOWN, 34); frames(30)
frames(400)
shot("/tmp/refprobe/prn_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/prn_saved.png")
out:close()
print("rival push done")
