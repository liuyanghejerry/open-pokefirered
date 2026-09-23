-- rom_scan.lua (M896): per-frame dump of the ROM around the A press on the
-- 1F TV — EWRAM + BG VRAM + a screenshot per frame — so the box's arrival can
-- be read off *both* channels (memory: when the draw ran; pixels: when it hit
-- the screen) instead of trusting one.
--
-- Drive = the field_dialogue / field_typing scene's (house_1f.ss1 -> walk to
-- the TV tile -> one frame of A), text speed left at the savestate's default.
--
-- Frames are named by their distance from the press frame P:
--   P-1 (the frame before), P (the frame A was held on), P+1 .. P+12.
--
-- Usage (cwd = firered/tools/mgba):
--   /tmp/mgba-headless /tmp/vo-states/rom.gba /tmp/m896/rom_scan.lua

local OUT = io.open("/tmp/m896/rom_scan.log", "w")
local function emit(s)
  OUT:write(string.format("f=%d %s\n", emu:currentFrame(), s))
  OUT:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local function dump(tag)
  local ew = io.open(string.format("/tmp/m896/ewram/ew_%s.bin", tag), "wb")
  ew:write(emu:readRange(0x02000000, 0x40000))
  ew:close()
  local vr = io.open(string.format("/tmp/m896/vram/vr_%s.bin", tag), "wb")
  vr:write(emu:readRange(0x06000000, 0x8000))
  vr:close()
  emu:screenshot(string.format("/tmp/m896/rom/rom_%s.png", tag))
  emit(tag .. " dumped")
end

emu:loadStateFile("/tmp/vo-states/states/house_1f.ss1")
frames(30)

-- The field_dialogue scene's walk to the TV, then settle.
hold(C.GBA_KEY.UP, 32); frames(20)
hold(C.GBA_KEY.LEFT, 64); frames(20)
hold(C.GBA_KEY.UP, 16); frames(20)

emu:runFrame()
dump("P-1")

-- The press: A held for exactly one frame.
emu:addKey(C.GBA_KEY.A)
emu:runFrame()
emu:clearKey(C.GBA_KEY.A)
dump("P")

for k = 1, 12 do
  emu:runFrame()
  dump(string.format("P+%d", k))
end

OUT:close()
print("rom_scan done")
