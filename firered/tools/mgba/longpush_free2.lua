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
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/lp_saved.png")
out:close()
print("long push done")
