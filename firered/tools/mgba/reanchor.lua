-- reanchor.lua — the battle is running at ptb_025. Re-push and freeze
-- exactly at the battle MENU (FIGHT/BAG/POKéMON/RUN visible).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- replay the exact tap count to reach the battle intro
for i = 1, 18 do tap(C.GBA_KEY.A); frames(110) end
shot("/tmp/refprobe/ra00_intro.png")
-- continue until the battle MENU (FIGHT/POKéMON/BAG/RUN) appears
for i = 1, 20 do
  tap(C.GBA_KEY.A); frames(110)
  shot(string.format("/tmp/refprobe/ra_%02d.png", i))
end
emu:saveStateFile("/tmp/refprobe/battle_menu.ss1")
shot("/tmp/refprobe/ra_saved.png")
print("reanchor done")
