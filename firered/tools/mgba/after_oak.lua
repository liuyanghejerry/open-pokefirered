-- after_oak.lua — from oak_done.ss1 (dialogue cleared): walk to the south
-- exit, out to Pallet, north to the grass; encounter -> battle anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/oak_done.ss1")
frames(60)
shot("/tmp/refprobe/ao00.png")
-- to the exit warp
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 68); frames(30)
frames(400)
shot("/tmp/refprobe/ao01_pallet.png")
-- pallet: hop down, east, north
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/ao02.png")
-- north into the grass
for i = 1, 24 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  if i % 6 == 0 then shot(string.format("/tmp/refprobe/ao_%02d.png", i)) end
end
shot("/tmp/refprobe/ao_end.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/ao_saved.png")
print("after oak done")
