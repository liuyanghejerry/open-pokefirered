local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/gfs_24.ss1")
frames(30)
shot("/tmp/refprobe/pb00.png")
-- A to ask for the middle ball (Squirtle)
hold(C.GBA_KEY.A, 20); frames(250)
shot("/tmp/refprobe/pb01_ask.png")
-- YES is the top option
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/pb02_taken.png")
-- rival cutscene -> rival battle: mash A through everything
for i = 1, 120 do
  hold(C.GBA_KEY.A, 14); frames(70)
  if i % 10 == 0 then shot(string.format("/tmp/refprobe/pb_%02d.png", i)) end
end
shot("/tmp/refprobe/pb_end.png")
-- freeze whatever battle/menu state we reached
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
print("pick and battle done")
