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
-- if adjacent, face him and press A; battle should start
hold(C.GBA_KEY.A, 14); frames(250)
shot("/tmp/refprobe/wt02.png")
-- battle intro: mash A through
for i = 1, 60 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/wt03_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/wt04_saved.png")
print("walk to rival done")
