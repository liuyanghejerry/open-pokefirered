-- rival_battle_now.lua — replay to the starter confirm dialog, YES, then
-- through the rival cutscene into the first battle; freeze at the menu.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/rbn.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(400)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
-- 44 long-A to "Which one will you choose"
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/rbn00.png")
-- walk to the middle ball: up 1, east 2 (claiming spot from ball_pos)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.RIGHT, 68); frames(40)
hold(C.GBA_KEY.A, 20); frames(300)
shot("/tmp/refprobe/rbn01_confirm.png")
-- YES: up + A
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rbn02_taken.png")
-- nickname: down + A (NO)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rbn03_noname.png")
-- rival cutscene into the battle: long-A mash through
for i = 1, 150 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/rbn04_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/rbn05_saved.png")
out:close()
print("rival battle now done")
