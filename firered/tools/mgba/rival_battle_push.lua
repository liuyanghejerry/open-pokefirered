-- rival_battle_push.lua — from the BULBASAUR-confirmed anchor: LONG A-mash
-- through the rival cutscene; save the anchor the moment a battle/menu
-- state appears (dark-frame heuristic via periodic shots).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/rbp.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/rbp000.png")
for i = 1, 500 do
  tap(C.GBA_KEY.A); frames(130)
  if i % 20 == 0 then
    local p = string.format("/tmp/refprobe/rbpg_%03d.png", i)
    shot(p)
    emit("tap " .. i)
  end
end
shot("/tmp/refprobe/rbp_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor2.ss1")
shot("/tmp/refprobe/rbp_saved.png")
out:close()
print("rival battle push done")
