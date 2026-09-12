-- walk_to_rival.lua — from the free lab state (rfx_end), walk toward the
-- rival standing by the ball table; contact triggers the battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/wt00_free.png")
-- rival stands near the ball table (upper right); walk up + right toward him
hold(C.GBA_KEY.UP, 68); frames(30)
hold(C.GBA_KEY.RIGHT, 68); frames(30)
shot("/tmp/refprobe/wt01.png")
-- YES: confirm BULBASAUR (top option)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/wt02_yes.png")
-- nickname: NO
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/wt03_noname.png")
-- rival cutscene into the battle: LONG mash
for i = 1, 250 do
  tap(C.GBA_KEY.A); frames(110)
  if i % 30 == 0 then shot(string.format("/tmp/refprobe/wt4_%03d.png", i)) end
end
shot("/tmp/refprobe/wt05_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/wt06_saved.png")
print("walk to rival done")
