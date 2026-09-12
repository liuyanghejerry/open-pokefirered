local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(600)                                  -- pure wait, no input
shot("/tmp/refprobe/u00_wait.png")
tap(C.GBA_KEY.A); frames(150)
shot("/tmp/refprobe/u01_a.png")
tap(C.GBA_KEY.B); frames(120)
shot("/tmp/refprobe/u02_b.png")
hold(C.GBA_KEY.B, 30); frames(120)
shot("/tmp/refprobe/u03_b30.png")
tap(C.GBA_KEY.START); frames(120)
shot("/tmp/refprobe/u04_start.png")
tap(C.GBA_KEY.SELECT); frames(120)
shot("/tmp/refprobe/u05_select.png")
hold(C.GBA_KEY.DOWN, 34); frames(60)
shot("/tmp/refprobe/u06_down.png")
tap(C.GBA_KEY.A); frames(150)
shot("/tmp/refprobe/u07_a2.png")
tap(C.GBA_KEY.B); frames(150)
shot("/tmp/refprobe/u08_b2.png")
print("unlock probes done")
