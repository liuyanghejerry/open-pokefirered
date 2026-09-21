-- party_probe.lua — M859: the party page's bouncing icon, read out of the ROM's
-- own sprite array (a probe, not an oracle — same exception as M855's
-- ember_probe.lua / M857's stinger_probe.lua).
--
-- The question: `field_party` / `field_party_menu` are 276 px red, and the diff
-- box (6,32)-(27,54) is the bouncing icon's own rectangle.  The port models the
-- bounce with `party_age` (zeroed when the party page's state comes up, then one
-- a frame) and the 7/8-frame cycle M848 measured; the ROM's icon is a sprite
-- whose `SpriteCB_BouncePartyMonIcon` reads `UpdateMonIconFrame` and sets
-- `y2 = -3` on an odd `animCmdIndex` and `+1` on an even one.  What is missing
-- is the *anchor*: which frame the icon's own clock starts on relative to the
-- page coming up.
--
-- The probe dumps every in-use sprite per frame for a window of the field-party
-- drive — index, callback, x/y, x2/y2, animNum/animCmdIndex/animDelayCounter,
-- data[0..3] and the template's tileTag — so the icon (the sprite whose y2
-- alternates -3/+1) and its phase can be picked out offline.
--
-- What it found (M859): the icon's lattice is rock-steady — the flips run
-- 30797 / 30805 / 30812 / … (an 8-7 pattern, the raised windows starting on
-- 30790 + 15k, no frame ever lost) — so the page drive's own shot (frame 30990)
-- sits 5 frames into a raised hold, which is exactly where the port's
-- `party_age` 200 sits.  The *action window's* press is what moves: with
-- M859_MENU_A=240 the lattice at frame 31084 is 31080 + 15k (4 frames into the
-- hold), where the free-running clock would put the same frame 9 frames in —
-- the lowered hold.  The stall is 5 frames, and both scenes' captures sit
-- inside the 7-frame raised hold either way.
--
--   M859_STATE=/tmp/vo-m593/states/battle_oaks_lab_rival.ss1 \
--     M859_FROM=30650 M859_FRAMES=380 M859_OUT=/tmp/m859/rom_party.tsv \
--     /tmp/mgba-headless <rom.gba> tools/mgba/party_probe.lua
--
--   # the action-window drive: A held again 240 frames after the first press
--   M859_STATE=… M859_MENU_A=240 M859_FROM=90 M859_FRAMES=60 \
--     M859_OUT=/tmp/m859/rom_party_menu.tsv /tmp/mgba-headless <rom.gba> …
--
-- cwd must be tools/mgba.

local STATE = os.getenv("M859_STATE") or ""
local FROM = tonumber(os.getenv("M859_FROM") or "0")
local FRAMES = tonumber(os.getenv("M859_FRAMES") or "380")
local OUT = os.getenv("M859_OUT") or "/tmp/m859/rom_party.tsv"
-- The action-window drive (`rom_field_party_menu_scene_lines`) holds A a second
-- time 240 frames after the first press; with this set the probe replays that
-- press too, so the window's own frames can be read (0 = the page drive only).
local MENU_A = tonumber(os.getenv("M859_MENU_A") or "0")

local GSPRITES = 0x02020284
local SPRITE_SIZE = 0x44
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, UP = C.GBA_KEY.UP,
               DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
               START = C.GBA_KEY.START }

local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end
local function frames(n) for _ = 1, n do emu:runFrame() end end

local out = assert(io.open(OUT, "w"))
local function emit(msg)
  out:write(string.format("f=%d %s\n", emu:currentFrame(), msg))
  out:flush()
end

local function dump_slots()
  local parts = {}
  for i = 0, 63 do
    local s = GSPRITES + i * SPRITE_SIZE
    local flags = read16(s + 0x3E)
    if flags & 1 == 1 then
      local tpl = read32(s + 0x14)
      local tag = 0
      if tpl >= 0x08000000 and tpl < 0x0A000000 then tag = read16(tpl) end
      parts[#parts + 1] = string.format(
        "%d:%08X|%d,%d|%d,%d|an%d,%d,dc%d|%d,%d,%d,%d|tg%d",
        i, read32(s + 0x1C),
        s16(read16(s + 0x20)), s16(read16(s + 0x22)),
        s16(read16(s + 0x24)), s16(read16(s + 0x26)),
        read8(s + 0x2A), read8(s + 0x2B), read8(s + 0x2C) & 0x3F,
        s16(read16(s + 0x2E)), s16(read16(s + 0x30)),
        s16(read16(s + 0x32)), s16(read16(s + 0x34)), tag)
    end
  end
  return table.concat(parts, " ")
end

-- The field-party scene's own drive (rom_field_party_scene_lines): the walk to
-- the rival, the 39 paging taps, FIGHT + the first move, the battle paged out,
-- then START -> the POKéMON row.
if STATE ~= "" then
  emu:loadStateFile(STATE)
  frames(30)
  for _, d in ipairs({ { "DOWN", 32, 30 }, { "LEFT", 64, 30 }, { "DOWN", 16, 90 } }) do
    emu:addKey(KEYS[d[1]]); frames(d[2]); emu:clearKey(KEYS[d[1]]); frames(d[3])
  end
  for _ = 1, 39 do
    emu:addKey(KEYS.A); frames(4); emu:clearKey(KEYS.A); frames(84)
  end
  for _ = 1, 90 do
    emu:addKey(KEYS.A); frames(4); emu:clearKey(KEYS.A); frames(70)
  end
  frames(60)
  emu:addKey(KEYS.START); frames(4); emu:clearKey(KEYS.START)
  frames(90)
  emu:addKey(KEYS.A); frames(4); emu:clearKey(KEYS.A)

-- The menu drive's own second press, then the frames the caller asked for.
if MENU_A > 0 then
  frames(MENU_A)
  emu:addKey(KEYS.A); frames(4); emu:clearKey(KEYS.A)
end
end

if FROM > 0 then frames(FROM) end
for _ = 1, FRAMES do
  emit(dump_slots())
  emu:runFrame()
end
out:close()
print("party_probe: wrote " .. OUT)
