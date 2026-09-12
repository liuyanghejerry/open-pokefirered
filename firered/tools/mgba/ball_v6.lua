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
-- page to the "Which one" prompt (verified: 44 long-A)
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/b5_00_prompt.png")
-- walk east toward the balls; stop when blocked by the table, then A
hold(C.GBA_KEY.RIGHT, 102)
frames(20)
shot("/tmp/refprobe/b5_01_facing.png")
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/b5_02_ask.png")
-- YES confirm: up + A, then dense shots through the taking/cutscene
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(150)
shot("/tmp/refprobe/b5_03_yes.png")
for i = 1, 60 do
  hold(C.GBA_KEY.A, 14); frames(90)
  if i % 4 == 0 then shot(string.format("/tmp/refprobe/b5d_%02d.png", i)) end
end
shot("/tmp/refprobe/b5_04_battle.png")
for i = 1, 40 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/b5_05_saved.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/b5_06_saved.png")
print("done")
