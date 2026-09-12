-- rival_finish.lua — the dialogue loop is NOT stalled: pages kept cycling
-- (60 unique hashes over 60 taps = alive). Continue mashing far longer to
-- exhaust the whole rival cutscene into the battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/rf.log", "w")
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
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rfx00_entrance.png")
-- LONG mash: 400 taps with periodic shots
for i = 1, 400 do
  tap(C.GBA_KEY.A); frames(140)
  if i % 25 == 0 then shot(string.format("/tmp/refprobe/rfx_%03d.png", i)) end
end
shot("/tmp/refprobe/rfx_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/rfx_saved.png")
out:close()
print("rival finish done")
