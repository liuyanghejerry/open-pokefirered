-- dex_area_probe.lua — the POKéDEX's mon page's A: the area page (M669).
--
-- See docs/regression-m669/notes.md for what the captures pin down.
--
-- From the Pallet Town savestate: grants the dex and the ten species the dex
-- screens' fixtures use, START -> A (the contents) -> A (NUMERICAL MODE) ->
-- DOWN xN + A (a mon page) -> A (its area page). Three species are captured:
-- No001 BULBASAUR (no wild areas at all: the "AREA UNKNOWN" ellipse),
-- No003 VENUSAUR (a bigger silhouette) and No016 PIDGEY (the fixture's only
-- species that shows up in the Kanto wild tables, so its map carries the
-- area markers).
--
-- Also writes /tmp/m669/rom/area_bg.txt: BG0..BG3's control registers and
-- BG0..BG3's whole 32x32 tilemaps for PIDGEY's page.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) emu:screenshot(p) end
local D = "/tmp/m669/rom/"
emu:loadStateFile("/tmp/vo-m659/states/pallet_outdoor.ss1")
frames(30)
local sb1 = emu:read32(0x03005008)
local sb2 = emu:read32(0x0300500C)
local a = sb1 + 0xEE0 + (0x829 // 8)
emu:write8(a, emu:read8(a) | (1 << (0x829 % 8)))
for _, sp in ipairs({ 1, 2, 3, 10, 13, 16, 19, 21, 29, 32 }) do
  local bit = sp - 1
  for _, base in ipairs({ sb1 + 0x5F8, sb1 + 0x3A18, sb2 + 0x18 + 0x44, sb2 + 0x18 + 0x10 }) do
    local addr = base + (bit // 8)
    emu:write8(addr, emu:read8(addr) | (1 << (bit % 8)))
  end
end
frames(30)
hold(C.GBA_KEY.START, 4); frames(40)
hold(C.GBA_KEY.A, 4); frames(160)         -- the table of contents
hold(C.GBA_KEY.A, 4); frames(160)         -- the NUMERICAL MODE list

-- The list's ▶ is on No001. `to_top` saturates on row 0 (UP is a no-op
-- there), `down` walks to the row, A opens the mon page and its A the area
-- page; B twice comes back to the list.
local function to_top()
  for _ = 1, 40 do hold(C.GBA_KEY.UP, 3); frames(6) end
end
local function open(row)
  to_top()
  for _ = 1, row do hold(C.GBA_KEY.DOWN, 3); frames(10) end
  hold(C.GBA_KEY.A, 4); frames(140)       -- the mon page
  hold(C.GBA_KEY.A, 4)                    -- the area page
  for i = 1, 16 do
    frames(1)
    shot(string.format(D .. "area_in_%02d.png", i))
  end
  frames(120)
  shot(D .. "area_settled.png")
  hold(C.GBA_KEY.B, 4); frames(120)       -- back to the mon page
  shot(D .. "mon_back.png")
  hold(C.GBA_KEY.B, 4); frames(120)       -- back to the list
end

open(0)                                 -- BULBASAUR, no wild areas
open(2)                                 -- VENUSAUR, a bigger silhouette
open(15)                                -- No016 PIDGEY, the wild tables
-- Two A's from the list (the mon page, then its area page), then dump the BG
-- state + OAM on PIDGEY's area page.
hold(C.GBA_KEY.A, 4); frames(140)
hold(C.GBA_KEY.A, 4); frames(140)
shot(D .. "area_dump_frame.png")
local out = assert(io.open(D .. "area_bg.txt", "w"))
for bg = 0, 3 do
  local cnt = emu:read16(0x04000008 + bg * 2)
  out:write(string.format("BG%d cnt=%04X base=%d\n", bg, cnt, (cnt >> 8) & 0x1F))
end
for bg = 0, 3 do
  local cnt = emu:read16(0x04000008 + bg * 2)
  local base = (cnt >> 8) & 0x1F
  out:write(string.format("TILEMAP BG%d:\n", bg))
  for ty = 0, 31 do
    local line = {}
    for tx = 0, 31 do
      line[#line + 1] = string.format("%04X", emu:read16(0x06000000 + base * 0x800 + (ty * 32 + tx) * 2))
    end
    out:write(table.concat(line, " ") .. "\n")
  end
end
out:close()
-- OAM: the two silhouette sprites' own attributes (x, y, tile, size, matrix).
local oam = assert(io.open(D .. "oam.txt", "w"))
for i = 0, 63 do
  local base = 0x07000000 + i * 8
  local attr0 = emu:read16(base)
  local attr1 = emu:read16(base + 2)
  local attr2 = emu:read16(base + 4)
  if attr0 & 0x300 ~= 0x300 then
    oam:write(string.format("oam %2d: attr0=%04X attr1=%04X attr2=%04X\n", i, attr0, attr1, attr2))
  end
end
oam:close()
print("done")
