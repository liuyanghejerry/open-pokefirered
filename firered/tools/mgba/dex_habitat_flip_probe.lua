-- dex_habitat_flip_probe.lua — the habitat page's page-flip animation, M672.
--
-- See docs/regression-m672/notes.md for what the captures pin down.
--
-- Opens GRASSLAND POKéMON's first page (one DOWN + A from the table of
-- contents) and presses RIGHT: the page fades to the dex palette's own slot 7,
-- shuffles its columns through `sDexScreenPageTurnColumns` and fades back in.
-- Forty consecutive frames plus the settled page.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) emu:screenshot(p) end
local D = "/tmp/m670/rom/flip/"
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
hold(C.GBA_KEY.A, 4); frames(160)
-- FOREST POKéMON: the fixture's own species unlock pages 1 (CATERPIE),
-- 2 (WEEDLE) and 5 (PIDGEY), so a RIGHT flip lands on a page that *has*
-- something — the column shuffle is visible there (GRASSLAND's own next page
-- is empty).
hold(C.GBA_KEY.DOWN, 3); frames(10)
hold(C.GBA_KEY.DOWN, 3); frames(10)
hold(C.GBA_KEY.A, 4); frames(160)
shot(D .. "before.png")
hold(C.GBA_KEY.RIGHT, 4)
for i = 1, 40 do
  frames(1)
  shot(string.format(D .. "flip_%02d.png", i))
end
frames(60)
shot(D .. "after.png")
print("done")
