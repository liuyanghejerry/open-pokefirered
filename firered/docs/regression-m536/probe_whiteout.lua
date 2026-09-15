-- /tmp/m536_whiteout.lua — move the player onto Route 12 with the ROM's own
-- whiteout warp: poke the party to 1 HP + poison and the heal location onto
-- Route 12, then let the field poison tick faint the last POKéMON — the ROM
-- warps to the heal location, a warp path the game itself supports.
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT }
local function run(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); run(n); emu:clearKey(k) end
local function shot(p) run(1); emu:screenshot(p) end
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end

emu:loadStateFile("/tmp/m536-probe/battle.ss1")
run(30)
hold(KEYS.DOWN, 32); run(30)
hold(KEYS.LEFT, 64); run(30)
hold(KEYS.DOWN, 16); run(90)
for _ = 1, 39 do hold(KEYS.A, 4); run(84) end
for _ = 1, 90 do hold(KEYS.A, 4); run(70) end
run(60)
-- The party: slot 0 by content, slot 1 = a copy, both poisoned at 1 HP.
local slot0
for a = 0x02000000, 0x0203F000, 2 do
  local lvl, hp, maxhp = read8(a), read16(a + 2), read16(a + 4)
  if lvl >= 1 and lvl <= 100 and read8(a + 1) == 0xFF
     and hp > 0 and hp <= maxhp and maxhp <= 999 and read32(a - 0x54) ~= 0 then
    slot0 = a - 0x54
    break
  end
end
assert(slot0, "no party slot")
for i = 0, 0x63 do emu:write8(slot0 + 0x64 + i, read8(slot0 + i)) end
for _, slot in ipairs({ slot0, slot0 + 0x64 }) do
  emu:write16(slot + 0x56, 1)      -- hp = 1
  emu:write8(slot + 0x50, 0x08)    -- status = PSN (struct Pokemon: box, status, level…)
end
print(string.format("slot0=%08X poisoned at 1 HP; slot1 copied", slot0))
-- The heal location onto Route 12: every warp-ish slot of every block-shaped
-- structure in the save region.
local n = 0
for a = 0x02024000, 0x02028000, 4 do
  local x, y = read16(a), read16(a + 2)
  local g, num = read8(a + 4), read8(a + 5)
  local layout, count = read16(a + 0x32), read8(a + 0x34)
  if x < 8192 and y < 8192 and g > 0 and g < 45 and num < 200
     and layout > 0 and layout < 600 and count <= 6 then
    for _, off in ipairs({ 0x04, 0x0C, 0x14, 0x1C, 0x24 }) do
      emu:write8(a + off, 3)
      emu:write8(a + off + 1, 0x1E)
      emu:write8(a + off + 2, 0)
      emu:write16(a + off + 4, 19)
      emu:write16(a + off + 6, 65)
    end
    n = n + 1
  end
end
print("blocks poked:", n)
shot("/tmp/m536-probe/w-0-before.png")
-- Walk until the poison faints the party (every 4 steps) and the whiteout runs.
for i = 1, 40 do
  hold(KEYS.RIGHT, 8); run(20)
  hold(KEYS.LEFT, 8); run(20)
end
shot("/tmp/m536-probe/w-1-whiteout.png")
run(300)
shot("/tmp/m536-probe/w-2-after.png")
run(300)
shot("/tmp/m536-probe/w-3-settled.png")
print("done")
