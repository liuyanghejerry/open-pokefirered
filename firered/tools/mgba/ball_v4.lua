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
-- page the lab dialogue to the "Which one" prompt
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/bv00_prompt.png")
-- walk to the ball column WITHOUT stepping past it: north 7, east 3
-- from the landing (8,4): south 1 to (8,5), east 1 to (9,5) below the ball
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 34)
hold(C.GBA_KEY.UP, 18)
frames(10)
shot("/tmp/refprobe/bv01_facing.png")
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/bv02_ask.png")
-- YES is the top option: up + A
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(400)
shot("/tmp/refprobe/bv03_taken.png")
-- rival cutscene into the battle: long-A through
for i = 1, 70 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/bv04_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/bv05_saved.png")
print("done")
