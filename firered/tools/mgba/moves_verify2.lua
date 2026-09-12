-- moves_verify2.lua — patch each TACKLE->EMBER(52), open the FIGHT menu,
-- screenshot; the candidate whose first move changed is the player's
-- gBattleMons[0].moves.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local cands = {0x020233D4, 0x02023BF0}
emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
frames(30)
tap(C.GBA_KEY.A); frames(150)          -- open FIGHT menu
shot("/tmp/refprobe/mv2_menu.png")
hold(C.GBA_KEY.B, 10); frames(150)     -- back
emu:write8(0x020233D4, 52); frames(10) -- candidate 1: TACKLE -> EMBER
tap(C.GBA_KEY.A); frames(150)
shot("/tmp/refprobe/mv2_after1.png")
hold(C.GBA_KEY.B, 10); frames(150)
hold(C.GBA_KEY.B, 10); frames(150)
emu:write8(0x02023BF0, 52); frames(10) -- candidate 2
tap(C.GBA_KEY.A); frames(150)
shot("/tmp/refprobe/mv2_after2.png")
print("verify2 done")
