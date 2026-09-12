local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(200)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
frames(150)
-- 44 long-A pushes to the "Now, AAAA" naming-intro page
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/bf00.png")
-- keep paging through the intro up to the ball question
for i = 1, 20 do hold(C.GBA_KEY.A, 14); frames(70) end
shot("/tmp/refprobe/bf01_question.png")
-- walk EAST 3 cells toward the balls, face up at the ball, press A
hold(C.GBA_KEY.RIGHT, 102)
hold(C.GBA_KEY.UP, 34)
shot("/tmp/refprobe/bf02_atball.png")
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/bf03_ask.png")
-- YES (top option): up + A
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/bf04_taken.png")
-- rival cutscene into the battle: long-A through everything
for i = 1, 100 do hold(C.GBA_KEY.A, 14); frames(70) end
shot("/tmp/refprobe/bf05_battle.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/bf06_saved.png")
print("done")
