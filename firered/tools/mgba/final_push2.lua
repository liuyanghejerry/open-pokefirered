-- final_push.lua — replay to the starter prompt, then the verified
-- claim sequence: A -> (LEFT, A) x3 -> YES -> nickname NO -> rival battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/fp2.log", "w")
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
-- 44 long-A pushes to the starter prompt (verified: reaches
-- "Which one will you choose for yourself?")
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/fp00.png")
-- the verified claim sequence from ball_pos.lua bp_04:
-- A, LEFT+A, LEFT+A, LEFT+A -> the CHARMANDER confirm box appears
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/fp01_confirm.png")
-- YES (top option): up + A
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/fp02_taken.png")
-- nickname skip: down + A (NO)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/fp03_named.png")
-- rival cutscene: EXTENDED long-A mash (the rival takes a ball, Oak talks,
-- then the battle starts)
for i = 1, 300 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fp04_battle.png")
for i = 1, 150 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fp04b.png")
-- freeze at the battle menu as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/fp05_saved.png")
out:close()
print("final push done")
