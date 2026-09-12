-- oak_chase_final.lua — from lab_free2.ss1: walk to the exit door (triggers
-- the Oak chase), then LONG tap rounds at 150-frame spacing until the box
-- disappears; then walk out and verify outdoors with the green-pixel gate.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/ocf.log", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/lab_free2.ss1")
frames(60)
-- walk to the door: RIGHT 2 (past the table), south 8, west 1
hold(C.GBA_KEY.RIGHT, 34); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.DOWN, 136); frames(20)
hold(C.GBA_KEY.LEFT, 18); frames(20)
shot("/tmp/refprobe/ocf00_door.png")
-- walk down onto the mat to trigger the chase, then tap rounds
hold(C.GBA_KEY.DOWN, 18); frames(30)
hold(C.GBA_KEY.DOWN, 34); frames(30)
for i = 1, 100 do
  tap(C.GBA_KEY.A); frames(150)
  if i % 10 == 0 then shot(string.format("/tmp/refprobe/ocf_%02d.png", i)) end
end
shot("/tmp/refprobe/ocf_end.png")
-- walk out: down 2 onto the warp
hold(C.GBA_KEY.DOWN, 34); frames(30)
frames(400)
shot("/tmp/refprobe/ocf_out.png")
-- pallet: hop down, east, north to the grass
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(250)
shot("/tmp/refprobe/ocf_route.png")
for i = 1, 24 do
  hold(C.GBA_KEY.UP, 68); frames(30)
  if i % 6 == 0 then shot(string.format("/tmp/refprobe/ocf_g%02d.png", i)) end
end
shot("/tmp/refprobe/ocf_gend.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/ocf_saved.png")
out:close()
print("oak chase final done")
