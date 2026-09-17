-- pond_probe.lua — Pallet Town's pond, for the water-animation comparison.
--
-- From the `pallet_outdoor.ss1` savestate (outside the player's house at
-- (6,8)) the player walks west to x=4, south to the bottom row and two tiles
-- back east — the spot where the pond fills the screen's right half, and the
-- map's own cells and the Route 21 North connection rows are both visible.
--
-- Writes:
--   pondA.png / pondB.png   two screenshots 16 frames apart (a tile-anim step:
--                           the water's period is 16 and the sand edge's 8, so
--                           this steps the water exactly one frame)
--   pos                     printed, so the comparison spot is on the record
--   bg.txt                  BG0..BG3 control registers, the 13 BG palette
--                           banks, and BG1/BG3's whole 32x32 tilemaps
--
-- The ROM's metatile entries ARE BG tilemap entries (src/field_camera.c
-- DrawMetatile copies them straight into the buffers), so bg.txt is what the
-- hardware draws for every visible cell — the port's per-cell data can be
-- compared against it without a camera model.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end

local OUT = "/tmp/m660/rom"
os.execute("mkdir -p " .. OUT)

emu:loadStateFile("/tmp/vo-m659/states/pallet_outdoor.ss1")
frames(30)
hold(C.GBA_KEY.LEFT, 34); frames(10)             -- (6,8) -> (4,8)
for _ = 1, 11 do hold(C.GBA_KEY.DOWN, 18) end    -- -> (4,19)
frames(20)
hold(C.GBA_KEY.RIGHT, 34); frames(30)            -- -> (6,19), facing the pond
shot(OUT .. "/pondA.png")
frames(16)
shot(OUT .. "/pondB.png")

local sb1 = emu:read32(0x03005008)
local out = assert(io.open(OUT .. "/bg.txt", "w"))
-- The landing spot is part of the evidence: every capture below is only
-- comparable to the port's `--spawn` when this prints the same cell.
out:write(string.format("pos %d %d\n", emu:read16(sb1), emu:read16(sb1 + 2)))
print(string.format("pos %d %d", emu:read16(sb1), emu:read16(sb1 + 2)))
for bg = 0, 3 do
  local cnt = emu:read16(0x04000008 + bg * 2)
  out:write(string.format("BG%d cnt=%04X base=%d\n", bg, cnt, (cnt >> 8) & 0x1F))
end
out:write("PAL:\n")
for bank = 0, 12 do
  local line = {}
  for i = 0, 15 do
    line[#line + 1] = string.format("%04X", emu:read16(0x05000000 + (bank * 16 + i) * 2))
  end
  out:write(string.format("%2d %s\n", bank, table.concat(line, " ")))
end
for _, bg in ipairs({ 1, 3 }) do
  local cnt = emu:read16(0x04000008 + bg * 2)
  local base = (cnt >> 8) & 0x1F
  out:write(string.format("TILEMAP BG%d (screen base %d):\n", bg, base))
  for ty = 0, 31 do
    local line = {}
    for tx = 0, 31 do
      line[#line + 1] = string.format("%04X",
        emu:read16(0x06000000 + base * 0x800 + (ty * 32 + tx) * 2))
    end
    out:write(table.concat(line, " ") .. "\n")
  end
end
out:close()
print("done")
