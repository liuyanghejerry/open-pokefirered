-- rival_trigger_move.lua — the lab free state requires MOVEMENT to trigger
-- the rival cutscene (like the r01 'All boys leave home' auto-line): walk
-- down/left toward the lab exit with periodic A taps.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/rtm.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/rtm00.png")
-- walk down-left toward the lab exit with A taps interleaved
for i = 1, 8 do
  hold(C.GBA_KEY.DOWN, 68); frames(30)
  tap(C.GBA_KEY.A); frames(100)
  shot(string.format("/tmp/refprobe/rtm_%02d.png", i))
  hold(C.GBA_KEY.LEFT, 34); frames(20)
  tap(C.GBA_KEY.A); frames(100)
end
shot("/tmp/refprobe/rtm_end.png")
-- if the battle started, freeze at the menu
emu:saveStateFile("/tmp/refprobe/battle_anchor2.ss1")
shot("/tmp/refprobe/rtm_saved.png")
out:close()
print("move-trigger done")
