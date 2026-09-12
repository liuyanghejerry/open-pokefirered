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
frames(200)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
-- through the lab dialogue with long-A
for i = 1, 44 do hold(C.GBA_KEY.A, 40); frames(300) end
shot("/tmp/refprobe/sf00.png")
-- walk to the middle ball: north 7, east 3, face up
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
shot("/tmp/refprobe/sf01_atball.png")
-- take it: A, then YES on the confirm dialog
hold(C.GBA_KEY.A, 20); frames(200)
shot("/tmp/refprobe/sf02_confirm.png")
hold(C.GBA_KEY.UP, 18); frames(60)
hold(C.GBA_KEY.A, 20); frames(300)
shot("/tmp/refprobe/sf03_taken.png")
-- mash through the rival cutscene into the battle
for i = 1, 50 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/sf04.png")
for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/sf05.png")
-- freeze whatever state we reached as the next round's anchor
emu:saveStateFile("/tmp/refprobe/lab_end.ss1")
print("done")
