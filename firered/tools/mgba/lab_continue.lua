local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
-- reproduce the walk to the lab, then continue: talk to Oak, take a ball,
-- watch the rival cutscene, and hold at the rival battle.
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
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/ls00_lab.png")
-- lab interior: north to the ball table, face up, take the middle ball
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.RIGHT, 102)
hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 6); frames(140) end
shot("/tmp/refprobe/ls01_starter.png")
-- walk to the middle ball and face up at it
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
shot("/tmp/refprobe/ls01b_atball.png")
for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/ls02_rival_cutscene.png")
for i = 1, 40 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/ls03_battle.png")
for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/ls03b.png")
for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/ls03c.png")
-- if a naming screen is up, GBA START accepts the default name
hold(C.GBA_KEY.START, 8)
frames(120)
shot("/tmp/refprobe/ls05_naming.png")
for i = 1, 12 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/ls06.png")
hold(C.GBA_KEY.START, 8)
frames(120)
for i = 1, 12 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/ls07.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/ls08_saved.png")
-- if the rival battle started, freeze it as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/ls04_saved.png")
-- take the middle ball: A on it, YES on the confirm, then the rival
-- cutscene rolls straight into the first battle
for i = 1, 10 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/lc00_confirm.png")
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/lc01_taken.png")
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(70) end
shot("/tmp/refprobe/lc02_rivalcut.png")
for i = 1, 40 do hold(C.GBA_KEY.A, 14); frames(70) end
shot("/tmp/refprobe/lc03_battle.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/lc04_saved.png")
print("done")
print("lab sequence done")
