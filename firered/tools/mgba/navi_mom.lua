local function frames(n) for _ = 1, n do emu:runFrame() end end
local function px() return emu:read8(0x0200140C) end
local function py() return emu:read8(0x0202169B) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/navmom.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
emit(string.format("start x'=%d y'=%d", px(), py()))
-- east 1 cell: get off the doormat (x' 20 -> 22 means grid 8; step one at a time)
for i = 1, 3 do
  hold(C.GBA_KEY.RIGHT, 34)
  emit(string.format("E x'=%d", px()))
  if px() >= 22 then break end
end
-- north 3 cells toward Mom's row
for i = 1, 4 do
  hold(C.GBA_KEY.UP, 34)
  emit(string.format("N y'=%d", py()))
  if py() >= 5 then break end
end
shot("/tmp/refprobe/nm00_facing.png")
-- talk to Mom: face up A, page through with dense shots
for i = 1, 10 do
  hold(C.GBA_KEY.A, 6); frames(130)
  shot(string.format("/tmp/refprobe/nm_%02d.png", i))
end
-- now try the door: south row, west, out
hold(C.GBA_KEY.DOWN, 136)
hold(C.GBA_KEY.LEFT, 238)
frames(400)
shot("/tmp/refprobe/nm_out.png")
frames(300)
shot("/tmp/refprobe/nm_out2.png")
emit("done")
out:close()
print("done")
