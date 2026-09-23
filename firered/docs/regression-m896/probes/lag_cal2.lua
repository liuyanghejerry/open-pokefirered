-- lag_cal2.lua (M896): the VRAM variant of the screenshot-lag calibration.
-- The palette write of lag_cal.lua was wiped every frame (the field's VBlank
-- callback DMAs the game's own palette buffer back), so this writes *tile
-- data* instead — the field only loads tiles on a map load.
--
-- Between two frames every byte of BG tile data is set to 0xFF, i.e. every
-- pixel becomes palette index 15 of whatever palette each tilemap entry
-- selects: the next frame *rendered* is a solid block of that colour. The
-- first screenshot that carries it names the lag.
--
-- Usage (cwd = firered/tools/mgba):
--   /tmp/mgba-headless /tmp/vo-states/rom.gba /tmp/m896/lag_cal2.lua

local OUT = io.open("/tmp/m896/lag_cal2.log", "w")
local function emit(s)
  OUT:write(string.format("f=%d %s\n", emu:currentFrame(), s))
  OUT:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end

emu:loadStateFile("/tmp/vo-states/states/house_1f.ss1")
frames(30)

for i = 1, 4 do
  emu:runFrame()
  emu:screenshot(string.format("/tmp/m896/vlag_A%d.png", i))
end
emit("baseline done")

-- 32 KiB of BG tile data (charblocks 0..1), written between frames.
for a = 0x06000000, 0x06008000 - 4, 4 do
  emu:write32(a, 0xFFFFFFFF)
end
emit(string.format("vram written, read back %08X", emu:read32(0x06000000)))

for i = 1, 4 do
  emu:runFrame()
  emu:screenshot(string.format("/tmp/m896/vlag_B%d.png", i))
  emit(string.format("vlag_B%d read back %08X", i, emu:read32(0x06000000)))
end

OUT:close()
print("lag_cal2 done")
