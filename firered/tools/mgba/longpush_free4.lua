-- longpush_free2.lua — from lab_free2.ss1: LONG A-mash (1000 taps with
-- periodic shots) to exhaust the whole Oak explanation + rival entrance +
-- rival dialogue until the battle starts; freeze at the menu and anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/lp.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/lab_free2.ss1")
frames(60)
shot("/tmp/refprobe/lp000.png")
for i = 1, 1000 do
  tap(C.GBA_KEY.A); frames(110)
  if i % 40 == 0 then
    shot(string.format("/tmp/refprobe/lp_%04d.png", i))
    emit("tap " .. i)
  end
end
shot("/tmp/refprobe/lp_end.png")
-- the question page: player is free — walk UP 1 + RIGHT 4 to the middle
-- ball column (verified claim path from walk_to_rival2.lua), face up, A
hold(C.GBA_KEY.UP, 34); frames(30)
hold(C.GBA_KEY.RIGHT, 136); frames(30)
hold(C.GBA_KEY.A, 20); frames(250)
shot("/tmp/refprobe/lp01_confirm.png")
-- YES (top option)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/lp02_taken.png")
-- nickname NO
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/lp03_named.png")
-- rival cutscene AUTOMATICALLY rolls into the first battle: long-A
for i = 1, 250 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/lp04_battle.png")
-- freeze at the battle menu as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/lp05_saved.png")
out:close()
print("long push done")
