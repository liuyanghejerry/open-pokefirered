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
frames(400)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
frames(150)
-- page the lab dialogue until the "Which one" prompt (44 holds verified)
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/bt00_prompt.png")
-- stand below the middle ball (9,5) facing up at (9,4)
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.DOWN, 34)
shot("/tmp/refprobe/bt01_atball.png")
-- interact: page the choose-question, then YES on the confirm dialog
for j = 1, 6 do
  hold(C.GBA_KEY.A, 14); frames(140)
  shot(string.format("/tmp/refprobe/bt2_%02d.png", j))
  hold(C.GBA_KEY.UP, 18); frames(50)
  hold(C.GBA_KEY.A, 14); frames(140)
end
shot("/tmp/refprobe/bt30_after.png")
frames(200)
shot("/tmp/refprobe/bt31.png")
-- rival cutscene/battle: long-A through, dense shots
for i = 1, 50 do
  hold(C.GBA_KEY.A, 14); frames(80)
  if i % 5 == 0 then shot(string.format("/tmp/refprobe/bt4_%02d.png", i)) end
end
shot("/tmp/refprobe/bt40.png")
-- freeze the battle as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/bt41_saved.png")
print("ball take done")
