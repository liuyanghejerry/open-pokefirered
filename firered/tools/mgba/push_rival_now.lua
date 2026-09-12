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
for i = 1, 600 do
  tap(C.GBA_KEY.A); frames(110)
  if i % 50 == 0 then
    shot(string.format("/tmp/refprobe/prn_%03d.png", i))
    emit("tap " .. i)
  end
end
shot("/tmp/refprobe/prn_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/prn_saved.png")
out:close()
print("rival push done")
