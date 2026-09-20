-- stinger_probe.lua — M857: the Poison Sting needle, read straight out of the
-- ROM's own memory (a probe, not an oracle — the same exception
-- field_move_probe.lua / M855's ember_probe.lua take).
--
-- Two questions, both answered from one run:
--
--   1. When does the move animation start after the move-select press?  The
--      scene drives `hold A 4` and then `wait N`, so the ROM's own
--      `gAnimScriptActive` (EWRAM 0x02037EE1, the flag M583 measured) per frame
--      gives the offset the Poison Sting scene has to use — SCRATCH's is 115
--      (the scene's 110 + the `shot`'s own frame).
--   2. What does the needle itself do?  `gSprites` (M855: 0x02020284, 64
--      entries of 0x44) carries every battle-anim sprite: x/y (+0x20/+0x22),
--      x2/y2 (+0x24/+0x26), `data[0..7]` (+0x2E), and the template pointer
--      (+0x14) whose `tileTag` says which tag it is.  M857_TAG picks the
--      tag (10161 = ANIM_TAG_NEEDLE, 10155 = ANIM_TAG_SMALL_BUBBLES for Water
--      Gun's projectile); `data[0]` is the flight's own speed counter,
--      so the dump aligns the ROM and the port frame for frame by that number
--      alone, and x2/y2 is the trajectory the port's LinearFlight reproduces.
--
-- The party patch (the ROM has no Poison Sting in Oak's lab): slot 0's
-- attacks substruct is decrypted with `personality ^ otId`, found through
-- `GetSubstruct`'s own 24-row shuffle table (src/pokemon.c:2863-2894),
-- rewritten and re-encrypted, checksum included.
--
--   M857_MODE=dump M857_STATE=/tmp/vo-m593/states/battle_oaks_lab_rival.ss1 \
--     M857_FROM=<frame of the press> M857_FRAMES=140 \
--     M857_MOVE=40 M857_TAG=10161 M857_OUT=/tmp/m857/rom_sting.tsv \
--     /tmp/mgba-headless <rom.gba> tools/mgba/stinger_probe.lua
--
-- M857_MODE=party dumps the patched slot's decoded substructs instead of
-- driving (the decrypt/checksum self-check).  M857_MOVE/M857_PP/M857_TAG pick
-- the fixture: 40/35/10161 is Poison Sting's needle, 61/25/10155 Water Gun's
-- bubbles (gWaterGunProjectileSpriteTemplate, also ANIM_TAG_SMALL_BUBBLES).
--
-- M857_SHOT=<dir> additionally writes `f%04d.png` for every dumped frame.
-- cwd must be tools/mgba.

local MODE = os.getenv("M857_MODE") or "dump"
local STATE = os.getenv("M857_STATE") or ""
local FROM = tonumber(os.getenv("M857_FROM") or "0")
local FRAMES = tonumber(os.getenv("M857_FRAMES") or "140")
local OUT = os.getenv("M857_OUT") or "/tmp/m857/rom_sting.tsv"
local SHOT = os.getenv("M857_SHOT") or ""

local GSPRITES = 0x02020284
local SPRITE_SIZE = 0x44
local ANIM_ACTIVE = 0x02037EE1
local PARTY_SLOT0 = 0x02024284
local MON_SIZE = 0x64
-- The move the fixture patches in and the tag its sprites carry:
-- Poison Sting (40) throws ANIM_TAG_NEEDLE (10161), Water Gun (61) the
-- bubbles (10155).
local MOVE = tonumber(os.getenv("M857_MOVE") or "40")
local PP = tonumber(os.getenv("M857_PP") or "35")
local TAG = tonumber(os.getenv("M857_TAG") or "10161")

-- GetSubstruct's own order (src/pokemon.c:2869-2893): the row for
-- `personality % 24` lists, per substruct *type*, which of the four 12-byte
-- slots holds it — `SUBSTRUCT_CASE(17,3,2,0,1)` reads "growth in slot 3,
-- attacks in slot 2, EVs in slot 0, misc in slot 1" (the macro indexes its
-- arguments by type: `substructs<type>[v<type>]`).
local SUBSTRUCT_ORDER = {
  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}

local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end

-- Rewrite party slot `slot`'s move 1 to `move` with `pp` PP, decrypting and
-- re-encrypting the secure block (the ROM's own layout: personality/otId at
-- +0/+4, the 12 words at +0x20, the checksum at +0x1C).
local function set_move(slot, move, pp)
  local base = PARTY_SLOT0 + slot * MON_SIZE
  local key = read32(base) ~ read32(base + 4)
  local words = {}
  for i = 0, 11 do
    words[i] = read32(base + 0x20 + i * 4) ~ key
  end
  local order = SUBSTRUCT_ORDER[(read32(base) % 24) + 1]
  local at = order[2] * 3
  local function get_byte(off)
    local w = words[at + off // 4]
    local shift = (off % 4) * 8
    return (w >> shift) & 0xFF
  end
  local function set_byte(off, v)
    local i = at + off // 4
    local shift = (off % 4) * 8
    local mask = 0xFF << shift
    words[i] = (words[i] & ~mask) | ((v & 0xFF) << shift)
  end
  local before = get_byte(0) | (get_byte(1) << 8)
  set_byte(0, move & 0xFF)
  set_byte(1, (move >> 8) & 0xFF)
  set_byte(8, pp & 0xFF)
  for i = 0, 11 do
    emu:write32(base + 0x20 + i * 4, words[i] ~ key)
  end
  local sum = 0
  for i = 0, 11 do
    local w = words[i]
    sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
  end
  emu:write16(base + 0x1C, sum)
  return before, sum
end

-- The live sprites carrying M857_TAG (the template struct's first halfword is
-- its tileTag).
local function needle()
  local out = {}
  for i = 0, 63 do
    local s = GSPRITES + i * SPRITE_SIZE
    local in_use = read16(s + 0x3E) & 1
    if in_use == 1 then
      local tpl = read32(s + 0x14)
      if tpl >= 0x08000000 and tpl < 0x0A000000 and read16(tpl) == TAG then
        out[#out + 1] = string.format(
          "slot=%d x=%d y=%d x2=%d y2=%d d0=%d d1=%d d2=%d d3=%d d4=%d d5=%d d6=%d d7=%d mtx=%d",
          i, s16(read16(s + 0x20)), s16(read16(s + 0x22)),
          s16(read16(s + 0x24)), s16(read16(s + 0x26)),
          s16(read16(s + 0x2E)), s16(read16(s + 0x30)), s16(read16(s + 0x32)),
          s16(read16(s + 0x34)), s16(read16(s + 0x36)), s16(read16(s + 0x38)),
          s16(read16(s + 0x3A)), s16(read16(s + 0x3C)),
          (read32(s + 4) >> 16) & 0x1F)
      end
    end
  end
  return out
end

local out = assert(io.open(OUT, "w"))

local function emit(msg)
  out:write(string.format("f=%d %s\n", emu:currentFrame(), msg))
  out:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end

local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, UP = C.GBA_KEY.UP,
               DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT }

-- The scenes' own move-list drive (rom_move_anim_sting_scene_lines): the walk
-- to the rival, the 39 paging taps, the FIGHT press, the 90-frame move-list
-- gap, then the press that picks the first entry — which is where the dump's
-- frame 0 sits.  It has to match visual_oracle's drive frame for frame: the
-- message typing runs alongside, so a different phase moves the animation's
-- own start.
local function drive_to_move_press()
  for _, d in ipairs({ { "DOWN", 32, 30 }, { "LEFT", 64, 30 }, { "DOWN", 16, 90 } }) do
    emu:addKey(KEYS[d[1]])
    frames(d[2])
    emu:clearKey(KEYS[d[1]])
    frames(d[3])
  end
  for _ = 1, 39 do
    emu:addKey(KEYS.A)
    frames(4)
    emu:clearKey(KEYS.A)
    frames(84)
  end
  -- FIGHT -> the move list (the ROM's own 90-frame gap), then the A that
  -- picks entry 1.
  emu:addKey(KEYS.A); frames(4); emu:clearKey(KEYS.A)
  frames(90)
  emu:addKey(KEYS.A)
  frames(4)
  emu:clearKey(KEYS.A)
end

if STATE ~= "" then
  emu:loadStateFile(STATE)
  frames(2)
  if MODE == "party" then
    local base = PARTY_SLOT0
    local pid, otid = read32(base), read32(base + 4)
    local key = pid ~ otid
    local order = SUBSTRUCT_ORDER[(pid % 24) + 1]
    emit(string.format(
      "pid=%08X otid=%08X key=%08X order=%d,%d,%d,%d lv=%d hp=%d/%d checksum=%04X",
      pid, otid, key, order[1], order[2], order[3], order[4],
      read8(base + 0x54), read16(base + 0x56), read16(base + 0x58), read16(base + 0x1C)))
    for i = 0, 11 do
      emit(string.format("  raw[%d]=%08X dec=%08X", i,
                         read32(base + 0x20 + i * 4), read32(base + 0x20 + i * 4) ~ key))
    end
    local sum = 0
    for i = 0, 11 do
      local w = read32(base + 0x20 + i * 4) ~ key
      sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
    end
    emit(string.format("  decoded checksum %04X", sum))
    for slot = 0, 1 do
      local b = PARTY_SLOT0 + slot * MON_SIZE
      local k = read32(b) ~ read32(b + 4)
      local o = SUBSTRUCT_ORDER[(read32(b) % 24) + 1]
      local at = o[2] * 3
      local function gb(off)
        local w = read32(b + 0x20 + (at + off // 4) * 4) ~ k
        return (w >> ((off % 4) * 8)) & 0xFF
      end
      emit(string.format("slot %d attacks@word %d move1=%d move2=%d pp1=%d lv=%d",
                         slot, at, gb(0) | (gb(1) << 8), gb(2) | (gb(3) << 8), gb(8),
                         read8(b + 0x54)))
    end
    out:close()
    print("stinger_probe: party dump written")
    return
  end
  local before, sum = set_move(0, MOVE, PP)
  emit(string.format("set_move slot0 move %d -> %d (PP %d, checksum %04X)",
                     before, MOVE, PP, sum))
end

drive_to_move_press()
if FROM > 0 then frames(FROM) end

local active_from = -1
for i = 0, FRAMES - 1 do
  local f = emu:currentFrame()
  local active = read8(ANIM_ACTIVE)
  if active ~= 0 and active_from < 0 then
    active_from = i
  end
  local line = string.format("anim=%d needles=[%s]", active, table.concat(needle(), "; "))
  emit(line)
  if SHOT ~= "" then
    emu:screenshot(string.format("%s/f%04d.png", SHOT, i))
  end
  emu:runFrame()
end
emit(string.format("first anim-active dump index %d", active_from))
out:close()
print("stinger_probe: wrote " .. OUT)
