-- Poke every (mapGroup, mapNum) = (4,3) (the lab) pair in the save-block region
-- to Route 12 and set the position that precedes it, then SAVE. Whichever pair
-- the save block really carries then makes CONTINUE land on Route 12.
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT }
local function run(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); run(n); emu:clearKey(k) end
local function shot(p) run(1); emu:screenshot(p) end
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end
local function find_slot0()
  for a = 0x02000000, 0x0203F000, 2 do
    local lvl, hp, maxhp = read8(a), read16(a + 2), read16(a + 4)
    if lvl >= 1 and lvl <= 100 and read8(a + 1) == 0xFF
       and hp > 0 and hp <= maxhp and maxhp <= 999 and read32(a - 0x54) ~= 0 then
      return a - 0x54
    end
  end
  error("no party slot found")
end
emu:loadStateFile("/tmp/m536-probe/battle.ss1")
run(30)
hold(KEYS.DOWN, 32); run(30)
hold(KEYS.LEFT, 64); run(30)
hold(KEYS.DOWN, 16); run(90)
for _ = 1, 39 do hold(KEYS.A, 4); run(84) end
for _ = 1, 90 do hold(KEYS.A, 4); run(70) end
run(60)
local slot0 = find_slot0()
local mon = {}
for i = 0, 0x63 do mon[i] = read8(slot0 + i) end
print(string.format("slot0=%08X -> copied", slot0))
-- Fill the party (two members) and the Route 12 warp into *every* block-shaped
-- structure in the save region: the live SaveBlock1's address differs between
-- savestates, so the poke covers all the candidates rather than guessing.
local blocks = {}
for a = 0x02024000, 0x02028000, 4 do
  local x, y = read16(a), read16(a + 2)
  local g, num = read8(a + 4), read8(a + 5)
  local layout, count = read16(a + 0x32), read8(a + 0x34)
  if x < 8192 and y < 8192 and g > 0 and g < 45 and num < 200
     and layout > 0 and layout < 600 and count <= 6 then
    blocks[#blocks + 1] = a
  end
end
for _, base in ipairs(blocks) do
  for i = 0, 0x63 do
    emu:write8(base + 0x38 + i, mon[i])
    emu:write8(base + 0x38 + 0x64 + i, mon[i])
  end
  emu:write8(base + 0x34, 2)
  emu:write16(base + 0x00, 19)
  emu:write16(base + 0x02, 65)
  for _, off in ipairs({ 0x04, 0x0C, 0x14, 0x1C, 0x24 }) do
    emu:write8(base + off, 3)
    emu:write8(base + off + 1, 0x1E)
    emu:write8(base + off + 2, 0)
    emu:write16(base + off + 4, 19)
    emu:write16(base + off + 6, 65)
  end
  emu:write16(base + 0x32, 99)
  print(string.format("  poked block @%08X", base))
end
print("blocks:", #blocks)
-- Every (4,3) pair in the save region: rewrite to Route 12 (3, 0x1E) with the
-- position (19,65) in pixels just before it.
local n = 0
for a = 0x02024000, 0x02028000, 2 do
  if read8(a) == 4 and read8(a + 1) == 3 then
    -- Every warp-ish field of the block the location pair belongs to: `pos`
    -- (in tiles, the harness's trace reads the Pallet Town save as pos=(6,8)
    -- for tile (6,8)), the location's own x/y, and the continue-game / dynamic /
    -- last-heal / escape warps (all WarpData: group, num, warpId, s16 x, s16 y).
    local base = a - 4
    emu:write16(base + 0x00, 19)
    emu:write16(base + 0x02, 65)
    for _, off in ipairs({ 0x04, 0x0C, 0x14, 0x1C, 0x24 }) do
      emu:write8(base + off, 3)
      emu:write8(base + off + 1, 0x1E)
      emu:write8(base + off + 2, 0)
      emu:write16(base + off + 4, 19)
      emu:write16(base + off + 6, 65)
    end
    print(string.format("  block @%08X: pos/location/continue/dynamic/lastheal/escape = Route 12", base))
    print(string.format("  loc pair @%08X -> Route 12 (pos=pixels)", a))
    n = n + 1
  end
end
print("pairs poked:", n)
-- SAVE (several A presses: the prompt's confirm is a fresh edge).
hold(KEYS.START, 4); run(120)
for _ = 1, 7 do hold(KEYS.UP, 4); run(20) end
for _ = 1, 4 do hold(KEYS.DOWN, 4); run(20) end
hold(KEYS.A, 4); run(150)
shot("/tmp/m536-probe/l2-prompt.png")
for _ = 1, 4 do
  hold(KEYS.A, 4); run(120)
end
run(600)
shot("/tmp/m536-probe/l2-saved.png")
print("done")
