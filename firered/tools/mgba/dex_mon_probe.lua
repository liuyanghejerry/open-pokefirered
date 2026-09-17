-- dex_mon_probe.lua — the POKéDEX's mon page (the detail page), for M668.
--
-- See docs/regression-m668/notes.md for what the captures pin down.
--
-- From the Pallet Town savestate: grants the dex and the same ten species the
-- dex screens' fixtures use, START -> A (the table of contents) -> A
-- (NUMERICAL MODE) -> A on No001 (BULBASAUR, caught): a screenshot per frame
-- for 30 frames (the fade in from white and the cry) and a settled one, then
-- A again for the area page, B back, DOWN for the next mon, and the list's
-- own refusal on an unseen row (No004 CHARMANDER).
--
-- Also writes /tmp/m668/rom/mon_bg.txt: BG0..BG3's control registers and
-- BG0..BG3's whole 32x32 tilemaps, for the settled mon page.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) emu:screenshot(p) end
local D = "/tmp/m668/rom/"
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
hold(C.GBA_KEY.START, 4); frames(40)      -- start menu opens
hold(C.GBA_KEY.A, 4); frames(160)         -- POKeDEX -> the table of contents
hold(C.GBA_KEY.A, 4); frames(160)         -- NUMERICAL MODE -> the list
-- A on No004 (CHARMANDER, unseen): the list must stay put.
hold(C.GBA_KEY.DOWN, 3); frames(10)
hold(C.GBA_KEY.DOWN, 3); frames(10)
hold(C.GBA_KEY.DOWN, 3); frames(10)
hold(C.GBA_KEY.A, 4); frames(60)
shot(D .. "list_unseen_a.png")
-- Back up to No001 and open its page.
hold(C.GBA_KEY.UP, 3); frames(10)
hold(C.GBA_KEY.UP, 3); frames(10)
hold(C.GBA_KEY.UP, 3); frames(10)
hold(C.GBA_KEY.A, 4)
for i = 1, 30 do
  frames(1)
  shot(string.format(D .. "mon_%02d.png", i))
end
frames(90)
shot(D .. "mon_settled.png")
local out = assert(io.open(D .. "mon_bg.txt", "w"))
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
-- The area page (A on the mon page).
hold(C.GBA_KEY.A, 4)
for i = 1, 20 do
  frames(1)
  shot(string.format(D .. "area_%02d.png", i))
end
frames(90)
shot(D .. "area_settled.png")
hold(C.GBA_KEY.B, 4); frames(90)          -- back to the mon page
shot(D .. "mon_back.png")
-- DOWN scrolls to the next mon (IVYSAUR, No002).
hold(C.GBA_KEY.DOWN, 4); frames(120)
shot(D .. "mon_next.png")
-- START plays the cry again; capture a few frames of the cry's own churn.
hold(C.GBA_KEY.START, 4)
for i = 1, 6 do
  frames(4)
  shot(string.format(D .. "cry_%02d.png", i))
end
-- UP twice goes back to No001.
hold(C.GBA_KEY.UP, 4); frames(90)
hold(C.GBA_KEY.UP, 4); frames(90)
shot(D .. "mon_first_again.png")

-- B leaves the page back to the list.
hold(C.GBA_KEY.B, 4); frames(120)
shot(D .. "list_back.png")

print("done")
