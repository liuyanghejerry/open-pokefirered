-- evolution_probe.lua — M863: the evolution cutscene, read out of the ROM's own
-- sprite array (a probe, not an oracle — same exception as M855's
-- ember_probe.lua / M859's party_probe.lua / M857's stinger_probe.lua).
--
-- The question: what does the ROM's evolution scene put on screen, frame by
-- frame, and which of those frames can the port's own cutscene (game.rs's
-- `draw_evolution`: a white wash, a blinking white silhouette and the message
-- box) reproduce?  The scene is reached with the field BAG: a RARE CANDY
-- (item id 0x44, src/data/items.h) applied to a party mon one level below an
-- evolution — the fixture rewrites slot 0's exp (growth substruct, decrypt →
-- write → re-encrypt → re-checksum, the same dance visual.lua's `set_move`
-- does) and its level byte (+0x54) so one candy takes it over the line
-- (CHARMELEON at 16).
--
-- The probe walks the ROM's own chain — START → BAG → the item's action menu →
-- USE → the party chooser → the level-up pages — and then dumps the window the
-- caller asks for: every in-use sprite per frame (index, callback, x/y, x2/y2,
-- animNum/animCmdIndex, data[0..7], tileTag), the party slot's level/hp, and a
-- PNG of every frame (`M863_SHOT_EVERY`).
--
--   M863_STATE=/tmp/…/states/battle_oaks_lab_rival.ss1 \
--     M863_DIR=/tmp/m863-rom M863_OUT=/tmp/m863-rom/rom.tsv \
--     M863_FRAMES=900 M863_SHOT_EVERY=2 M863_POST_A=8 \
--     /tmp/mgba-headless /tmp/m863-rom.gba evolution_probe.lua
--
-- `M863_POST_A=n` presses A n more times after the item lands (the two
-- levelled-up stat pages and the scene's own confirm — 8 lands on the closing
-- page). `M863_DUMP=1` prints the page's BG registers, the terrain palettes
-- and BG3's tilemap once the window is up, and `M863_CHARS=1` writes the whole
-- VRAM (0x06000000..0x06018000) and the 16 BG palettes into
-- /tmp/m864-dump/: that dump is what showed the page's terrain sitting on the
-- map's *second* screen block, which is now the port's
-- `battle_terrain/plain_evolution.bin`.
--
-- cwd must be tools/mgba.

local STATE = os.getenv("M863_STATE") or ""
local DIR = os.getenv("M863_DIR") or ""
local OUT = os.getenv("M863_OUT") or "/tmp/m863-rom/rom.tsv"
local FROM = tonumber(os.getenv("M863_FROM") or "0")
local FRAMES = tonumber(os.getenv("M863_FRAMES") or "600")
local SHOT_EVERY = tonumber(os.getenv("M863_SHOT_EVERY") or "1")
-- M871: the shot window.  `SHOT_FROM`/`SHOT_TO` bound *which* frames get a PNG
-- (0 = unbounded).  The comparison only reads the cutscene's own frames
-- (22141 onward), and the menu walk before them costs thousands of
-- screenshots — a self-capture with `M863_SHOT_FROM=22139` takes ~30 seconds
-- instead of the old ~15 minutes, with the same frames (the emulation is
-- unchanged; only the PNGs are skipped).
local SHOT_FROM = tonumber(os.getenv("M863_SHOT_FROM") or "0")
local SHOT_TO = tonumber(os.getenv("M863_SHOT_TO") or "0")
local DRIVE = os.getenv("M863_DRIVE") or "candy"
local LEVEL = tonumber(os.getenv("M863_LEVEL") or "15")
local EXP = tonumber(os.getenv("M863_EXP") or "2035")
local POST_A = tonumber(os.getenv("M863_POST_A") or "0")
-- M878: dump the scene's own clock too.  `gTasks` is COMMON_DATA in IWRAM
-- (src/task.c:7) — sixteen 0x28-byte records whose first word is a ROM
-- callback and whose fifth byte is a 0/1 flag (the signature scan
-- cry_probe.lua uses).  `Task_EvolutionScene`'s `data[1]` is the EVOSTATE_*
-- number, so a per-frame dump of every active task's (index, func, data[0..3])
-- is what measures each audio gate's real length.
local STATES = os.getenv("M863_STATES") or "0"
-- M878: the moving background's own clock, once a frame — BG palette 10's 16
-- colours (what `Task_UpdateBgPalette` walks), the two layers' scroll
-- registers (what `Task_AnimateBg` writes) and the two silhouette OAM
-- matrices 30/31 (`SetOamMatrix`, i.e. `0x10000 / tPreEvoScale`).  This is
-- what lines the port's `MovingBg` / `Silhouette` clocks up with the ROM's.
local BG_TRACE = os.getenv("M863_BG_TRACE") or "0"

local PARTY_SLOT0 = 0x02024284
local GSPRITES = 0x02020284
local SPRITE_SIZE = 0x44
local RARE_CANDY = 0x44
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, UP = C.GBA_KEY.UP,
               DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
               START = C.GBA_KEY.START }

local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end

-- Every SHOT_EVERYth frame of the whole run lands in DIR as a PNG (the drive
-- included), so an exploratory pass can trace where the menu walk went.
-- `M863_SHOT_FROM`/`M863_SHOT_TO` (M871) bound the window; the frames in
-- between still run, they just are not written out.
local shots = 0
local function take_shot()
  local f = emu:currentFrame()
  if DIR ~= "" and shots % SHOT_EVERY == 0
     and f >= SHOT_FROM and (SHOT_TO == 0 or f <= SHOT_TO) then
    emu:screenshot(string.format("%s/f%05d.png", DIR, f))
  end
  shots = shots + 1
end

local function frames(n)
  for _ = 1, n do
    take_shot()
    emu:runFrame()
  end
end

local out = assert(io.open(OUT, "w"))
local function emit(msg)
  out:write(string.format("f=%d %s\n", emu:currentFrame(), msg))
  out:flush()
end

-- The four substruct slots, per GetSubstruct's order (src/pokemon.c) — the
-- copy visual.lua's `set_move` carries.
local SUBSTRUCT_ORDER = {
  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}

-- `set_level <slot> <level> <exp>`: rewrite the growth substruct's exp and the
-- party block's level byte so the mon is one level-up short of its evolution.
local function set_level(slot, level, exp)
  local base = PARTY_SLOT0 + slot * 0x64
  local key = read32(base) ~ read32(base + 4)
  local words = {}
  for i = 0, 11 do
    words[i] = read32(base + 0x20 + i * 4) ~ key
  end
  local at = SUBSTRUCT_ORDER[(read32(base) % 24) + 1][1] * 3  -- growth
  local function get_byte(off)
    return (words[at + off // 4] >> ((off % 4) * 8)) & 0xFF
  end
  local function set_byte(off, v)
    local i = at + off // 4
    local shift = (off % 4) * 8
    local mask = 0xFF << shift
    words[i] = (words[i] & ~mask) | ((v & 0xFF) << shift)
  end
  local before_species = get_byte(0) | (get_byte(1) << 8)
  local before_exp = get_byte(4) | (get_byte(5) << 8)
    | (get_byte(6) << 16) | (get_byte(7) << 24)
  for i = 0, 3 do
    -- struct PokemonSubstruct0: species(2), heldItem(2), experience(4) —
    -- the exp starts at byte 4 of the growth substruct (include/pokemon.h).
    set_byte(4 + i, (exp >> (i * 8)) & 0xFF)
  end
  local after_species = get_byte(0) | (get_byte(1) << 8)
  local after_exp = get_byte(4) | (get_byte(5) << 8)
    | (get_byte(6) << 16) | (get_byte(7) << 24)
  for i = 0, 11 do
    emu:write32(base + 0x20 + i * 4, words[i] ~ key)
  end
  local sum = 0
  for i = 0, 11 do
    local w = words[i]
    sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
  end
  emu:write16(base + 0x1C, sum)
  emu:write8(base + 0x54, level)
  emit(string.format(
    "set_level slot %d lv %d exp %d -> %d (species %d stays %d, substruct %d, checksum %04X)",
    slot, level, before_exp, after_exp, before_species, after_species, at / 3, sum))
end

local function save_block1()
  for _, slot in ipairs({ 0x03005008, 0x0300500C, 0x03005D8C }) do
    local p = read32(slot)
    if p >= 0x02000000 and p < 0x02040000 then
      local layout, count = read16(p + 0x32), read8(p + 0x34)
      if layout > 0 and layout < 600 and count <= 6 then return p end
    end
  end
  error("evolution_probe: no plausible gSaveBlock1Ptr")
end

local function bag_item(item, qty)
  local base = save_block1() + 0x310
  for i = 0, 29 do
    emu:write16(base + i * 4, 0)
    emu:write16(base + i * 4 + 2, 0)
  end
  emu:write16(base, item)
  emu:write16(base + 2, qty)
  emit(string.format("bag_item %d x%d at %08X", item, qty, base))
end

local function hold(name, n, gap)
  local k = KEYS[name]
  emu:addKey(k)
  frames(n)
  emu:clearKey(k)
  frames(gap or 0)
  emit(string.format("hold %s %d +%d -> %s",
                     name, n, gap or 0,
                     string.format("lv=%d hp=%d/%d", read8(PARTY_SLOT0 + 0x54),
                                   read16(PARTY_SLOT0 + 0x56),
                                   read16(PARTY_SLOT0 + 0x58))))
end

local function find_tasks()
  for o = 0, 0x8000 - 0x28 * 16, 4 do
    local ok = true
    for i = 0, 15 do
      local a = 0x03000000 + o + i * 0x28
      local f = read32(a)
      if not (f >= 0x08000000 and f < 0x0A000000) then ok = false break end
      local act = read8(a + 4)
      if act ~= 0 and act ~= 1 then ok = false break end
    end
    if ok then return 0x03000000 + o end
  end
  return nil
end

local function dump_tasks(base)
  local parts = {}
  for i = 0, 15 do
    local a = base + i * 0x28
    if read8(a + 4) == 1 then
      parts[#parts + 1] = string.format(
        "%d:%08X|%d,%d,%d,%d", i, read32(a),
        s16(read16(a + 0x08)), s16(read16(a + 0x0A)),
        s16(read16(a + 0x0C)), s16(read16(a + 0x0E)))
    end
  end
  return table.concat(parts, " ")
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
        "%d:%08X|%d,%d|%d,%d|in%d|pn%d|an%d,%d|%d,%d,%d,%d,%d,%d,%d,%d|tg%d",
        i, read32(s + 0x1C),
        s16(read16(s + 0x20)), s16(read16(s + 0x22)),
        s16(read16(s + 0x24)), s16(read16(s + 0x26)),
        read8(s + 0x2B) & 1, read8(s + 0x2D) & 0xF,
        read8(s + 0x2A), read8(s + 0x2B),
        s16(read16(s + 0x2E)), s16(read16(s + 0x30)),
        s16(read16(s + 0x32)), s16(read16(s + 0x34)),
        s16(read16(s + 0x36)), s16(read16(s + 0x38)),
        s16(read16(s + 0x3A)), s16(read16(s + 0x3C)), tag)
    end
  end
  return table.concat(parts, " ")
end

local function status()
  local line = string.format(
    "lv=%d hp=%d/%d | sprites: %s",
    read8(PARTY_SLOT0 + 0x54), read16(PARTY_SLOT0 + 0x56),
    read16(PARTY_SLOT0 + 0x58), dump_slots())
  if BG_TRACE == "1" then
    local cols = {}
    for i = 0, 15 do
      cols[#cols + 1] = string.format("%04X", read16(0x05000000 + 10 * 32 + i * 2))
    end
    -- mGBA's read16 on the I/O block returns the high byte only (measured,
    -- see `M863_CHARS`), so the scroll registers come in as two 8-bit reads.
    local function reg(a) return read8(a) | (read8(a + 1) << 8) end
    -- OAM's affine area: 0x07000400 + matrix * 32, PA at +0 and PD at +6.
    local function mat(n) return read8(0x07000400 + n * 32) | (read8(0x07000401 + n * 32) << 8) end
    line = line .. string.format(
      " | pal10=%s bg1=%d,%d bg2=%d,%d m30=%d m31=%d",
      table.concat(cols, ""), reg(0x04000014), reg(0x04000016),
      reg(0x04000018), reg(0x0400001A), mat(30), mat(31))
  end
  return line
end

-- The page's own hardware state: the BG registers, the terrain's palette and
-- the BG3 tilemap `LoadBattleTerrainGfx` leaves at `BG_SCREEN_ADDR(26)`
-- (src/battle_bg.c:644-652).  `M863_DUMP=1` prints it once the window is up,
-- which is what tells the port *which* terrain screen the scene's page really
-- shows (M863: the composed battle asset has the opponent's platform where the
-- scene's page has flat field).
local function dump_vram()
  local regs = { DISPCNT = 0x00, BG0CNT = 0x08, BG1CNT = 0x0A, BG2CNT = 0x0C,
                 BG3CNT = 0x0E, BG0HOFS = 0x10, BG0VOFS = 0x12, BG1HOFS = 0x14,
                 BG1VOFS = 0x16, BG2HOFS = 0x18, BG2VOFS = 0x1A, BG3HOFS = 0x1C,
                 BG3VOFS = 0x1E, BLDCNT = 0x50, BLDALPHA = 0x52, BLDY = 0x54 }
  local parts = {}
  for name, off in pairs(regs) do
    parts[#parts + 1] = string.format("%s=%04X", name, read16(0x04000000 + off))
  end
  table.sort(parts)
  emit("regs " .. table.concat(parts, " "))
  -- BG_PLTT_ID(2) = 0x05000000 + 2 * 32 bytes, three banks (48 colours).
  local cols = {}
  for i = 0, 47 do
    cols[#cols + 1] = string.format("%04X", read16(0x05000000 + 0x40 + i * 2))
  end
  emit("pal2-4 " .. table.concat(cols, " "))
  -- BG3's screen block (BG_SCREEN_ADDR(26) = 0x0600D000), 32x32 entries.
  local map = {}
  for i = 0, 1023 do
    map[#map + 1] = string.format("%04X", read16(0x0600D000 + i * 2))
  end
  emit("bg3map " .. table.concat(map, " "))
end

if STATE ~= "" then
  emu:loadStateFile(STATE)
  frames(30)
  set_level(0, LEVEL, EXP)
  bag_item(RARE_CANDY, 1)
  frames(4)
  if DRIVE == "candy" then
    hold("START", 4, 90)      -- the START menu (cursor on POKéMON)
    hold("DOWN", 4, 30)       -- POKéMON -> BAG
    hold("A", 4, 120)         -- the bag page, ITEMS pocket, row 0 = RARE CANDY
    hold("A", 4, 90)          -- USE -> the party chooser
    hold("A", 4, 300)         -- slot 0: "grew to LV. 16!" + fanfare
    for _ = 1, POST_A do
      -- M878: the gap between the presses.  The default 240 lets each page
      -- play out; a small one burns through them so the dump can start before
      -- the cutscene itself (the scene's own states are timed, not A-gated).
      hold("A", 4, tonumber(os.getenv("M863_POST_GAP") or "240"))
    end
  end
  if os.getenv("M863_DUMP") == "1" then
    frames(600)
    dump_vram()
  end
  if os.getenv("M863_CHARS") == "1" then
    local wait = tonumber(os.getenv("M863_CHARS_WAIT") or "600")
    if wait > 0 then frames(wait) end
    local f = assert(io.open("/tmp/m864-dump/vram.bin", "wb"))
    f:write(emu:readRange(0x06000000, 0x18000))
    f:close()
    local g = assert(io.open("/tmp/m864-dump/pal.bin", "wb"))
    g:write(emu:readRange(0x05000000, 0x200))
    g:close()
    -- The scroll registers, byte by byte: mGBA's read16 on the I/O block
    -- returns the high byte only (measured), so the pair is read as two 8-bit
    -- reads.
    local regs = {}
    for i, name in ipairs({ "BG0HOFS", "BG0VOFS", "BG1HOFS", "BG1VOFS",
                            "BG2HOFS", "BG2VOFS", "BG3HOFS", "BG3VOFS" }) do
      local a = 0x04000010 + (i - 1) * 2
      regs[#regs + 1] = string.format("%s=%d", name,
                                      read8(a) | (read8(a + 1) << 8))
    end
    emit("scroll " .. table.concat(regs, " "))
    emit(string.format("counters bg0cnt %04X bg1cnt %04X bg2cnt %04X bg3cnt %04X bldcnt %04X bldalpha %04X dispcnt %04X",
                       read16(0x04000008), read16(0x0400000A), read16(0x0400000C),
                       read16(0x0400000E), read16(0x04000050), read16(0x04000052),
                       read16(0x04000000)))
  end
  -- The moving background's own palette, once a frame: BG_PLTT_ID(10)'s 16
  -- colours, which is what Task_UpdateBgPalette cycles (M864's port side has
  -- to reproduce this timeline frame for frame).
  local TRACE = tonumber(os.getenv("M863_PAL_TRACE") or "0")
  if TRACE > 0 then
    for _ = 1, TRACE do
      local cols = {}
      for i = 0, 15 do
        cols[#cols + 1] = string.format("%04X", read16(0x05000000 + 10 * 32 + i * 2))
      end
      out:write(string.format("f=%d pal10 %s\n", emu:currentFrame(),
                              table.concat(cols, " ")))
      out:flush()
      emu:runFrame()
    end
  end
end

if FROM > 0 then frames(FROM) end
local TASKS = nil
if STATES == "1" then
  TASKS = find_tasks()
  emit(string.format("gTasks %08X", TASKS or 0))
end
for i = 1, FRAMES do
  local line = status()
  if TASKS then line = line .. " | tasks: " .. dump_tasks(TASKS) end
  emit(line)
  take_shot()
  emu:runFrame()
end
out:close()
print("evolution_probe: wrote " .. OUT)
