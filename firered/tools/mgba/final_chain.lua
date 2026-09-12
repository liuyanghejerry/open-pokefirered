-- final_chain.lua — full replay to the rival battle via the verified
-- ball-interaction (A + LEFT stepping) and the rival cutscene.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/fc.log", "w")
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
shot("/tmp/refprobe/fc00_lab.png")
-- 44 long-A to the "Which one will you choose" prompt
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/fc01_prompt.png")
-- ball interaction: A, then step LEFT and A again (verified: the confirm
-- box appears on the 4th A after LEFT stepping)
for i = 1, 6 do
  hold(C.GBA_KEY.A, 14); frames(140)
  shot(string.format("/tmp/refprobe/fc1_%02d.png", i))
  hold(C.GBA_KEY.LEFT, 34); frames(60)
end
shot("/tmp/refprobe/fc02_after_ball.png")
-- YES: top option
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/fc03_taken.png")
-- nickname skip
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- rival cutscene into the first battle: long-A through everything
for i = 1, 120 do hold(C.GBA_KEY.A, 14); frames(70) end
shot("/tmp/refprobe/fc04_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/fc05_saved.png")
emit_done = true
out:close()
print("final chain done")
