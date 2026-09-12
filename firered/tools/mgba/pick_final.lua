local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/pf00.png")
-- walk right 2 cells so the middle ball is directly above
hold(C.GBA_KEY.RIGHT, 68); frames(30)
shot("/tmp/refprobe/pf01.png")
-- face up at the ball and take it
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 20); frames(250)
shot("/tmp/refprobe/pf02_ask.png")
-- YES (top)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 20); frames(400)
shot("/tmp/refprobe/pf03_taken.png")
-- rival cutscene into the battle
for i = 1, 120 do
  hold(C.GBA_KEY.A, 14); frames(70)
  if i % 15 == 0 then shot(string.format("/tmp/refprobe/pf_%02d.png", i)) end
end
shot("/tmp/refprobe/pf_end.png")
-- freeze whatever battle/menu state we reached
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
print("pick final done")
