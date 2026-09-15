-- /tmp/m536_save3.lua — build the double-battle save: take a real party member
-- out of the Oak-lab battle savestate, drop it (twice) into the *Pallet Town*
-- (outdoor) savestate's live save block, move that block onto Route 12 and SAVE
-- in-game — the ROM's own load path is then the warp into the double battle.
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT }
local function run(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); run(n); emu:clearKey(k) end
local function shot(p) run(1); emu:screenshot(p) end
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end

-- 1. A real party member: play the Oak-lab battle out and copy slot 0 out.
emu:loadStateFile("/tmp/m536-probe/battle.ss1")
run(30)
hold(KEYS.DOWN, 32); run(30)
hold(KEYS.LEFT, 64); run(30)
hold(KEYS.DOWN, 16); run(90)
for _ = 1, 39 do hold(KEYS.A, 4); run(84) end
for _ = 1, 90 do hold(KEYS.A, 4); run(70) end
run(60)
local slot0
for a = 0x02000000, 0x0203F000, 2 do
  local lvl, hp, maxhp = read8(a), read16(a + 2), read16(a + 4)
  if lvl >= 1 and lvl <= 100 and read8(a + 1) == 0xFF
     and hp > 0 and hp <= maxhp and maxhp <= 999 and read32(a - 0x54) ~= 0 then
    slot0 = a - 0x54
    break
  end
end
assert(slot0, "no party slot found")
local mon = {}
for i = 0, 0x63 do mon[i] = read8(slot0 + i) end
print(string.format("took the party mon from %08X (lvl %d, hp %d/%d)", slot0,
  read8(slot0 + 0x54), read16(slot0 + 0x56), read16(slot0 + 0x58)))

-- 2. Into the Pallet Town (outdoor) savestate's own live block.
emu:loadStateFile("/tmp/m536-probe/pallet_outdoor.ss1")
run(60)
local sb1
for _, slot in ipairs({ 0x03005008, 0x0300500C }) do
  local p = read32(slot)
  local g, num = read8(p + 4), read8(p + 5)
  if g == 3 and num == 0 then sb1 = p end   -- MAP_PALLET_TOWN = 0x0300
  print(string.format("slot %08X -> %08X loc=(%d,%d) pos=(%d,%d)", slot, p, g, num,
    read16(p), read16(p + 2)))
end
assert(sb1, "no Pallet Town block")
print(string.format("SB1=%08X (Pallet Town)", sb1))
for i = 0, 0x63 do
  emu:write8(sb1 + 0x38 + i, mon[i])
  emu:write8(sb1 + 0x38 + 0x64 + i, mon[i])
end
emu:write8(sb1 + 0x34, 2)
emu:write16(sb1 + 0x00, 19)
emu:write16(sb1 + 0x02, 65)
for _, off in ipairs({ 0x04, 0x0C, 0x14, 0x1C, 0x24 }) do
  emu:write8(sb1 + off, 3)
  emu:write8(sb1 + off + 1, 0x1E)
  emu:write8(sb1 + off + 2, 0)
  emu:write16(sb1 + off + 4, 19)
  emu:write16(sb1 + off + 6, 65)
end
emu:write16(sb1 + 0x32, 99)          -- mapLayoutId = LAYOUT_ROUTE12 (index 99)
print(string.format("poked: count=%d pos=(%d,%d) loc=(%d,%d) layout=%d",
  read8(sb1 + 0x34), read16(sb1), read16(sb1 + 2), read8(sb1 + 4), read8(sb1 + 5),
  read16(sb1 + 0x32)))

-- 3. SAVE in-game.
hold(KEYS.START, 4); run(120)
for _ = 1, 7 do hold(KEYS.UP, 4); run(20) end
for _ = 1, 4 do hold(KEYS.DOWN, 4); run(20) end
hold(KEYS.A, 4); run(150)
shot("/tmp/m536-probe/s3-prompt.png")
for _ = 1, 4 do hold(KEYS.A, 4); run(120) end
run(600)
shot("/tmp/m536-probe/s3-saved.png")
print("done")
