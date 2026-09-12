-- moves_verify.lua — write EMBER (52) over SCRATCH at each candidate, then
-- open the FIGHT menu and screenshot: the candidate whose menu shows the
-- changed move name is gBattleMons[0].moves.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local cands = {0x02022878, 0x02022DC8, 0x020235D2, 0x020235D4, 0x02023C46, 0x02023C48}
emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
frames(30)
-- open FIGHT menu: A on the menu
tap(C.GBA_KEY.A); frames(120)
shot("/tmp/refprobe/mv_menu.png")
-- patch candidate 1 and re-open the menu
emu:write8(0x02022878, 52)
emu:write8(0x02022879, 0)
hold(C.GBA_KEY.B, 10); frames(120)   -- back to the menu
tap(C.GBA_KEY.A); frames(120)
shot("/tmp/refprobe/mv_after1.png")
print("verify done")
