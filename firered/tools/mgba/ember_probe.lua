-- ember_probe.lua — M855: the title screen's ember field, read straight out
-- of the ROM's own memory. A *probe*, not an oracle: it may read memory
-- (tools/mgba/visual.lua is the no-reads driver; this file is the exception
-- the M855 brief allows, same as field_move_probe.lua).
--
-- What it finds, once, and what it then dumps:
--
--   * `gMain` — the ROM's own frame clock. `struct Main` (include/main.h) is
--     in IWRAM and holds the key state at +0x28..+0x36 and
--     `vblankCounter2` at +0x24; a probe can press A for a few frames and
--     watch which IWRAM words change. `vblankCounter2` counts the game's own
--     VBlanks, so (scan frames) vs (this counter) *is* the capture drift.
--   * `gSprites` — the 64-entry sprite array (`struct Sprite`, 0x44 bytes,
--     include/sprite.h), in EWRAM. Two consecutive title-screen frames differ
--     only in the fields the flame callback writes (`x`/`y` at +0x20/+0x22,
--     `data[0..3]` at +0x2E), so the changed bytes' offsets repeat with a
--     0x44 stride and the base falls out of the residue.
--   * the flames themselves — `SpriteCallback_TitleScreenFlame` sets
--     `data[0..3]` to `sPosX/sSpeedX/sPosY/sSpeedY` and `data[5]` to
--     `(xspeed * yspeed) % 16`, `data[6]` to createFlame, and mirrors the
--     integer position into `x`/`y`: that is the signature the dump keys on.
--
-- What the search found (FireRed 1.0 US, the Squirrels ROM — use these and
-- skip the searching modes):
--
--   gMain   = 0x030030F0  (vblankCounter2 at +0x24; key fields +0x28..+0x36)
--   gSprites = 0x02020284 (0x1100 bytes, 64 * 0x44)
--   slot 14 = the blank sprite `CreateBlankSprite` parks at (24,144)
--   slot 15 = the slash `CreateSlashSprite`
--   slots 16..63 = every ember the ROM makes (48 alive in the steady state)
--
-- Modes (env):
--   M855_MODE=keys   run to the copyright screen, tap A, dump the IWRAM words
--                    that moved (the key fields) -> gMain base
--   M855_MODE=find   run to the title, diff two consecutive EWRAM snapshots,
--                    print the 0x44-stride residue and the candidate base
--   M855_MODE=score  score every 0x44-aligned candidate base by how many slots
--                    hold ROM callbacks (the flame block stands out)
--   M855_MODE=slots  print the 64 slots of M855_GSPRITES
--   M855_MODE=check  count the flames at M855_GSPRITES (one frame)
--   M855_MODE=dump   run to M855_FROM, then M855_FRAMES frames dumping each
--                    scan frame's `currentFrame` + `vblankCounter2` + flames
--                    to M855_OUT (TSV)
--
--   M855_MODE=dump M855_FROM=2200 M855_FRAMES=200 M855_GMAIN=0x030030F0 \
--     M855_GSPRITES=0x02020284 M855_OUT=/tmp/m855/rom_flames.tsv \
--     /tmp/mgba-headless <rom.gba> tools/mgba/ember_probe.lua
--
-- cwd must be tools/mgba (the same convention as the other probes).

local MODE = os.getenv("M855_MODE") or "find"
local FROM = tonumber(os.getenv("M855_FROM") or "2200")
local FRAMES = tonumber(os.getenv("M855_FRAMES") or "200")
local OUT = os.getenv("M855_OUT") or "/tmp/m855/rom_dump.tsv"
local GMAIN = tonumber(os.getenv("M855_GMAIN") or "0x0") or 0
local GSPRITES = tonumber(os.getenv("M855_GSPRITES") or "0x0") or 0

local EWRAM = 0x02000000
local EWRAM_SIZE = 0x40000
local IWRAM = 0x03000000
local IWRAM_SIZE = 0x8000

local SPRITE_SIZE = 0x44
local MAX_SPRITES = 64
-- struct Main: vblankCounter2 at +0x24, the key fields at +0x28..+0x36.
local MAIN_VBLANK2 = 0x24
local MAIN_HELD_KEYS = 0x2C
local MAIN_NEW_KEYS = 0x2E

local function frames(n) for _ = 1, n do emu:runFrame() end end

local function s16(v)
  if v >= 0x8000 then return v - 0x10000 end
  return v
end

local function u16(addr) return emu:read16(addr) end
local function s16at(addr) return s16(emu:read16(addr)) end

-- The flame signature (`SpriteCallback_TitleScreenFlame`):
--   data[0] == x << 4, data[2] == y << 4, data[1] in [-2, 1],
--   data[3] in [-16, -9], data[5] == C's (data[1] * data[3]) % 16,
--   data[6] in {0, 1}.
local function cmod16(a)
  local r = a % 16            -- Lua's % is floored; C truncates toward zero
  if r ~= 0 and ((a < 0) ~= (16 < 0)) then r = r - 16 end
  return r
end

local function flame_at(base)
  local in_use = emu:read16(base + 0x3E) & 1
  if in_use == 0 then return nil end
  local x = s16at(base + 0x20)
  local y = s16at(base + 0x22)
  local p0 = s16at(base + 0x2E)
  local p1 = s16at(base + 0x30)
  local p2 = s16at(base + 0x32)
  local p3 = s16at(base + 0x34)
  local p5 = s16at(base + 0x38)
  local p6 = s16at(base + 0x3A)
  if p1 < -2 or p1 > 1 then return nil end
  if p3 < -16 or p3 > -9 then return nil end
  -- The callback keeps `sprite->x == sPosX >> 4` (an arithmetic shift).
  if math.floor(p0 / 16) ~= x or math.floor(p2 / 16) ~= y then return nil end
  if p5 ~= cmod16(p1 * p3) then return nil end
  if p6 < 0 or p6 > 1 then return nil end
  return {
    x = x, y = y,
    vx = p1, vy = p3,
    blank = (p6 == 0),
    tile = emu:read16(base + 0x04) & 0x3FF,
    invis = (emu:read16(base + 0x3E) >> 2) & 1,
    anim_ended = (emu:read16(base + 0x3F) >> 4) & 1,
    anim = emu:read8(base + 0x2A),
    delay = s16at(base + 0x3C), -- data[7]: the blank flames' reveal countdown
  }
end

local function find_keys()
  local before = emu:readRange(IWRAM, IWRAM_SIZE)
  emu:addKey(C.GBA_KEY.A)
  frames(3)
  local after = emu:readRange(IWRAM, IWRAM_SIZE)
  emu:clearKey(C.GBA_KEY.A)
  frames(2)
  local hits = {}
  for i = 1, IWRAM_SIZE - 1, 2 do
    local a = before:byte(i) | (before:byte(i + 1) << 8)
    local b = after:byte(i) | (after:byte(i + 1) << 8)
    if a ~= b then
      hits[#hits + 1] = string.format("0x%08X: %04X -> %04X", IWRAM + i - 1, a, b)
    end
  end
  print("keys: " .. #hits .. " IWRAM words moved with A held")
  for _, h in ipairs(hits) do print("  " .. h) end
end

local function find_sprites()
  local a = emu:readRange(EWRAM, EWRAM_SIZE)
  frames(1)
  local b = emu:readRange(EWRAM, EWRAM_SIZE)
  local residue = {}
  local changed = 0
  for i = 1, EWRAM_SIZE do
    if a:byte(i) ~= b:byte(i) then
      changed = changed + 1
      local r = (i - 1) % SPRITE_SIZE
      residue[r] = (residue[r] or 0) + 1
    end
  end
  print(string.format("sprites: %d EWRAM bytes changed in one title frame", changed))
  local top = {}
  for r, n in pairs(residue) do top[#top + 1] = { r = r, n = n } end
  table.sort(top, function(p, q) return p.n > q.n end)
  for i = 1, math.min(10, #top) do
    print(string.format("  residue +0x%02X: %d", top[i].r, top[i].n))
  end
  -- The flames' signature pins the array itself: a candidate base B makes the
  -- slots B + 0x44*i read as flames; a base shifted into the middle of a
  -- sprite fails the `data[0] == x << 4` mirror. Scan every 2-byte-aligned
  -- base and keep the ones with the most hits.
  local best, best_o = 0, 0
  for o = 0, EWRAM_SIZE - 0x1100, 2 do
    local hits, idx = 0, {}
    for i = 0, MAX_SPRITES - 1 do
      if flame_at(EWRAM + o + i * SPRITE_SIZE) then
        hits = hits + 1
        idx[#idx + 1] = i
      end
    end
    if hits > best then
      best, best_o = hits, o
      print(string.format("  base candidate 0x%08X: %d flames at %s",
        EWRAM + o, hits, table.concat(idx, ",")))
    end
  end
  print(string.format("sprites: best base 0x%08X with %d flames", EWRAM + best_o, best))
end

local function dump()
  if GMAIN == 0 or GSPRITES == 0 then
    print("dump needs M855_GMAIN and M855_GSPRITES")
    return
  end
  local f = assert(io.open(OUT, "w"))
  f:write("scan\tvblank\tcount\tsprites\n")
  frames(FROM)
  for i = 0, FRAMES - 1 do
    local scan = emu:currentFrame()
    local vbl = emu:read32(GMAIN + MAIN_VBLANK2)
    local list = {}
    for k = 0, MAX_SPRITES - 1 do
      local fl = flame_at(GSPRITES + k * SPRITE_SIZE)
      if fl then
        list[#list + 1] = string.format(
          "%d:%d:%d:%d:%d:%d:%d:%d:%d:%d",
          k, fl.x, fl.y, fl.vx, fl.vy, fl.blank and 1 or 0,
          fl.tile, fl.invis, fl.anim, fl.delay)
      end
    end
    f:write(string.format("%d\t%d\t%d\t%s\n", scan, vbl, #list, table.concat(list, ",")))
    emu:runFrame()
  end
  f:close()
  print("dump written: " .. OUT)
end

-- Score every 0x44-aligned candidate base over a window: a slot is
-- "plausible" when its inUse bitfield is 0/1 and its callback is either zero
-- or a ROM pointer. A base that is really the array reads 64 plausible slots;
-- one shifted into the middle of a sprite reads garbage.
local function score()
  local lo = tonumber(os.getenv("M855_LO") or "0x0201F000") or 0x0201F000
  local hi = tonumber(os.getenv("M855_HI") or "0x02021800") or 0x02021800
  -- The array's own alignment is unknown (it is a plain EWRAM static), so
  -- try every 4-byte phase; a wrong phase reads garbage and scores zero.
  for phase = 0, SPRITE_SIZE - 1, 4 do
  for b = lo + phase, hi, SPRITE_SIZE do
    local ok, rom_cb = 0, 0
    for i = 0, MAX_SPRITES - 1 do
      local a = b + i * SPRITE_SIZE
      local in_use = emu:read16(a + 0x3E)
      local cb = emu:read32(a + 0x1C)
      local good = (in_use <= 1) and (cb == 0 or (cb >= 0x08000000 and cb < 0x09000000))
      if good then ok = ok + 1 end
      if cb >= 0x08000000 and cb < 0x09000000 then rom_cb = rom_cb + 1 end
    end
    if rom_cb >= 10 then
      local flames = 0
      for i = 0, MAX_SPRITES - 1 do
        if flame_at(b + i * SPRITE_SIZE) then flames = flames + 1 end
      end
      print(string.format(
        "base 0x%08X: %d/64 plausible, %d in use with a ROM callback, %d flames",
        b, ok, rom_cb, flames))
    end
  end
  end
end

-- Print the 64 slots of a candidate array: inUse, x/y, the callback pointer
-- and whether the flame signature matches. The flames all share one callback,
-- so the run of equal callbacks *is* the array's flame block, and the slot
-- after the last in-use entry is the array's own end.
local function slots()
  local base = GSPRITES
  for i = 0, MAX_SPRITES - 1 do
    local a = base + i * SPRITE_SIZE
    local cb = emu:read32(a + 0x1C)
    local in_use = emu:read16(a + 0x3E) & 1
    local x = s16at(a + 0x20)
    local y = s16at(a + 0x22)
    local fl = flame_at(a)
    print(string.format(
      "slot %2d @0x%08X inUse=%d x=%4d y=%4d cb=%08X flame=%s",
      i, a, in_use, x, y, cb, fl and "yes" or "-"))
  end
end

if MODE == "check" then
  frames(FROM)
  local b = GSPRITES
  local n, rom = 0, 0
  for i = 0, MAX_SPRITES - 1 do
    if flame_at(b + i * SPRITE_SIZE) then n = n + 1 end
    local cb = emu:read32(b + i * SPRITE_SIZE + 0x1C)
    if cb >= 0x08000000 and cb < 0x09000000 then rom = rom + 1 end
  end
  print(string.format("check 0x%08X: %d flames, %d with a ROM callback (frame %d)",
    b, n, rom, emu:currentFrame()))
elseif MODE == "score" then
  frames(FROM)
  score()
elseif MODE == "slots" then
  frames(FROM)
  slots()
elseif MODE == "keys" then
  frames(120)
  find_keys()
elseif MODE == "find" then
  frames(FROM)
  find_sprites()
elseif MODE == "dump" then
  dump()
else
  print("unknown M855_MODE " .. MODE)
end
