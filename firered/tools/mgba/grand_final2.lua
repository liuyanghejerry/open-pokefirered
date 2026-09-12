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
frames(400)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
-- long push: 80 rounds, snapshot every 8
for i = 1, 80 do
  hold(C.GBA_KEY.A, 14); frames(60)
  if i % 8 == 0 then
    emu:saveStateFile(string.format("/tmp/refprobe/gfs_%02d.ss1", i))
    shot(string.format("/tmp/refprobe/gfs_%02d.png", i))
  end
end
shot("/tmp/refprobe/gf_end.png")
print("grand final2 done")
