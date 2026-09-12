local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
-- to Mom: right 3, up 6-7 (this is the walk that triggered her line before)
hold(C.GBA_KEY.RIGHT, 98)
hold(C.GBA_KEY.UP, 200)
shot("/tmp/refprobe/mf00_facing.png")
-- page through ALL of Mom's dialogue
for i = 1, 14 do
  hold(C.GBA_KEY.A, 6); frames(140)
  shot(string.format("/tmp/refprobe/mf_%02d.png", i))
end
-- then leave: south row -> west -> out the door
hold(C.GBA_KEY.DOWN, 114)
hold(C.GBA_KEY.LEFT, 114)
frames(400)
shot("/tmp/refprobe/mf_out.png")
frames(300)
shot("/tmp/refprobe/mf_out2.png")
print("done")
