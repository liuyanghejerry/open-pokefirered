-- initial_moveset_probe.lua — M1011: what the ROM's own `GiveBoxMonInitialMoveset`
-- (src/pokemon.c:2265-2286, reachable from `CreateBoxMon` :1861) puts in a fresh
-- mon's four slots, read straight out of the live party structures.
--
-- The party slot is `struct Pokemon` (include/pokemon.h): a 0x50-byte
-- `struct BoxPokemon` (personality@0, otId@4, checksum@0x1C, four 12-byte
-- substructs at 0x20 shuffled by `personality % 24`) plus the plaintext
-- status/level/hp/maxHP (0x50..0x64).  Moves live in the *encrypted* secure
-- block, so the probe decrypts with the same `personality ^ otId` key
-- `visual.lua`'s `set_move` writes with, and re-sums the decrypted 24 u16
-- against the stored checksum — a mismatch would mean the read (or the
-- substruct order) is wrong, and is reported per slot.
--
-- gPlayerParty = 0x02024284 (visual.lua's PARTY_SLOT0) and gEnemyParty is
-- probed at 0x02024578 (the caller's address; the probe doubles as its
-- verification — the lab battle's enemy slot 0 must read SQUIRTLE L5).
--
-- Drives (M1011_DRIVE):
--   lab      — `battle_oaks_lab_rival.ss1` sits at the first trainer battle's
--              transition: dump both parties after a settle.
--   grass    — `route1_grass.ss1`: walk east one 16-frame step at a time until
--              gEnemyParty[0] is no longer empty (the wild encounter the ROM
--              generates itself), then dump.
--   forest   — `viridian.ss1`: walk the M634 path to the Viridian Mart's door
--              and stamp the pending warp (`sWarpDestination`, 0x02031DBC, the
--              `stamp_warp` trick M536/M848 use) with Viridian Forest's own
--              map record (MAP_VIRIDIAN_FOREST = 0 | (1 << 8),
--              include/constants/map_groups.h), landing next to BUG CATCHER
--              DOUG (47,29): one step west, one bump into him to face west, A
--              to talk, then the battle's own enemy party
--              (`CreateNPCTrainerParty` → `CreateMon`) is read.
--
-- HOW TO RUN (cwd = tools/mgba, ROM + .sav copied next to the states):
--   M1011_STATE=/tmp/m1011/states/viridian.ss1 M1011_DRIVE=forest \
--     M1011_OUT=/tmp/m1011/forest.tsv \
--     /tmp/mgba-headless /tmp/m1011/rom.gba initial_moveset_probe.lua

local STATE = os.getenv("M1011_STATE") or ""
local OUT = os.getenv("M1011_OUT") or "/tmp/m1011/initial_moveset.tsv"
local DRIVE = os.getenv("M1011_DRIVE") or "lab"
local STEPS = tonumber(os.getenv("M1011_STEPS") or "60")
local POST = tonumber(os.getenv("M1011_POST") or "420")
local TAPS = tonumber(os.getenv("M1011_TAPS") or "39")

local out = assert(io.open(OUT, "w"))

local function emit(msg)
  out:write(string.format("f=%d %s\n", emu:currentFrame(), msg))
  out:flush()
end

local function frames(n)
  for _ = 1, n do emu:runFrame() end
end

local KEYS = {
  A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  SELECT = C.GBA_KEY.SELECT, UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN,
  LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
}

local function hold(name, n)
  local k = KEYS[name] or error("unknown key " .. tostring(name))
  emu:addKey(k)
  frames(n)
  emu:clearKey(k)
end

-- `tap`: one frame down, one frame up (the pair visual.lua's `tap` uses).
local function tap(name)
  local k = KEYS[name] or error("unknown key " .. tostring(name))
  emu:addKey(k); emu:runFrame()
  emu:clearKey(k); emu:runFrame()
end

local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end

local PARTY_PLAYER = 0x02024284
-- `src/pokemon.c:61-62` declares the two arrays back to back in one file —
-- `EWRAM_DATA struct Pokemon gEnemyParty[PARTY_SIZE]` first, `gPlayerParty`
-- second — so the enemy's six 0x64-byte slots sit immediately *below* the
-- player's: 0x02024284 - 6 * 0x64 = 0x0202402C.  (The caller's candidate,
-- 0x02024578, reads as empty in every state; it is also re-checked at the end
-- of this file's log with the scan.)
local PARTY_ENEMY = tonumber(os.getenv("M1011_ENEMY") or "") or 0x0202402C
local SLOT_SIZE = 0x64
local WARP_DESTINATION = 0x02031DBC

-- GetSubstruct's own order (src/pokemon.c:2869-2893), the table visual.lua
-- carries: row `personality % 24` lists, per substruct type, which 12-byte
-- slot holds it — {growth, attacks, evs, misc}.
local SUBSTRUCT_ORDER = {
  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}

local SPECIES = {
  [1]="BULBASAUR", [4]="CHARMANDER", [7]="SQUIRTLE", [10]="CATERPIE",
  [11]="METAPOD", [13]="WEEDLE", [14]="KAKUNA", [16]="PIDGEY",
  [19]="RATTATA", [20]="RATICATE", [22]="FEAROW", [43]="ODDISH",
  [69]="BELLSPROUT",
}
local MOVES = {
  [10]="SCRATCH", [33]="TACKLE", [39]="TAIL_WHIP", [40]="POISON_STING",
  [45]="GROWL", [81]="STRING_SHOT", [98]="QUICK_ATTACK", [106]="HARDEN",
  [158]="HYPER_FANG", [184]="SCARY_FACE", [64]="PECK", [43]="LEER",
  [31]="FURY_ATTACK", [71]="ABSORB", [93]="CONFUSION",
}

local function name_of(tbl, id)
  return tbl[id] and string.format("%s(%d)", tbl[id], id) or ("#" .. tostring(id))
end

-- One party slot, decrypted.  Returns nil for an empty slot (species 0).
local function mon_at(base)
  local pid, otid = read32(base), read32(base + 4)
  local key = pid ~ otid
  local words = {}
  for i = 0, 11 do words[i] = read32(base + 0x20 + i * 4) ~ key end
  local order = SUBSTRUCT_ORDER[(pid % 24) + 1]
  local function u16_at(slot, off)
    local w = words[slot * 3 + (off // 4)]
    if (off // 2) % 2 == 0 then return w & 0xFFFF else return (w >> 16) & 0xFFFF end
  end
  local function u8_at(slot, off)
    return (words[slot * 3 + (off // 4)] >> ((off % 4) * 8)) & 0xFF
  end
  local species = u16_at(order[1], 0)
  if species == 0 then return nil end
  local exp = u16_at(order[1], 4) | (u16_at(order[1], 6) << 16)
  local moves, pps = {}, {}
  for i = 0, 3 do
    moves[i + 1] = u16_at(order[2], i * 2)
    pps[i + 1] = u8_at(order[2], 8 + i)
  end
  local sum = 0
  for i = 0, 11 do
    local w = words[i]
    sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
  end
  return {
    pid = pid, otid = otid, species = species, exp = exp, moves = moves, pps = pps,
    level = read8(base + 0x54), hp = read16(base + 0x56), maxhp = read16(base + 0x58),
    sum = sum, stored = read16(base + 0x1C), base = base, order = order,
  }
end

local function mon_line(m)
  if not m then return "empty" end
  local mv = {}
  for i = 1, 4 do
    if m.moves[i] ~= 0 then
      mv[#mv + 1] = string.format("%s pp=%d slot=%d", name_of(MOVES, m.moves[i]), m.pps[i], i)
    end
  end
  local ok = (m.sum == m.stored) and "ok" or string.format("MISMATCH %04X/%04X", m.sum, m.stored)
  return string.format("species=%s lv=%d hp=%d/%d exp=%d pid=%08X ot=%08X sub=%d csum=%s | %s",
    name_of(SPECIES, m.species), m.level, m.hp, m.maxhp, m.exp, m.pid, m.otid,
    (m.pid % 24), ok, table.concat(mv, ", "))
end

-- The caller's `gEnemyParty` candidate is dumped alongside the address the
-- decomp's own declaration implies, so the log carries the verification: the
-- lab battle's SQUIRTLE L5 has to answer at 0x0202402C (and read empty at
-- 0x02024578).
local ENEMY_CANDIDATES = { PARTY_ENEMY, 0x02024578 }

local function dump_enemy(tag)
  for _, base in ipairs(ENEMY_CANDIDATES) do
    for i = 0, 5 do
      emit(string.format("%s %08X [%d] %s", tag, base, i, mon_line(mon_at(base + i * SLOT_SIZE))))
    end
  end
end

local function dump_party(tag, base, count)
  for i = 0, count - 1 do
    emit(string.format("%s[%d] %s", tag, i, mon_line(mon_at(base + i * SLOT_SIZE))))
  end
end

local function save_block1()
  for _, slot in ipairs({ 0x03005008, 0x0300500C, 0x03005D8C }) do
    local p = read32(slot)
    if p >= 0x02000000 and p < 0x02040000 then
      local layout, count = read16(p + 0x32), read8(p + 0x34)
      if layout > 0 and layout < 600 and count <= 6 then return p end
    end
  end
  return nil
end

-- `struct SaveBlock1 { struct Coords16 pos; struct WarpData location; ... }`
-- (include/global.h:759-762), so the player's tile is sb1+0 and the loaded
-- map record is sb1+4.
local function where(tag)
  local sb1 = save_block1()
  if not sb1 then emit(tag .. " no plausible gSaveBlock1Ptr") return end
  emit(string.format("%s sb1=%08X pos=(%d,%d) map=%d/%d warpId=%d warpDest=(%d,%d)",
    tag, sb1, read16(sb1), read16(sb1 + 2), read8(sb1 + 4), read8(sb1 + 5),
    read8(sb1 + 6), read16(sb1 + 8), read16(sb1 + 10)))
end

local function enemy_lead()
  return mon_at(PARTY_ENEMY)
end

-- A signature scan for party-slot-looking structures anywhere in EWRAM: the
-- party block's plaintext half (level@+0x54, hp/maxHP@+0x56/+0x58) plus the
-- decrypted growth substruct's species.  This is how an unknown address (the
-- caller's `gEnemyParty` candidate, before it is verified) is located.
local function scan_party_like(tag, limit)
  local found = 0
  for a = 0x02000000, 0x02040000 - 0x64, 4 do
    local lv = read8(a + 0x54)
    if lv >= 1 and lv <= 100 then
      local hp, maxhp = read16(a + 0x56), read16(a + 0x58)
      if maxhp > 0 and hp <= maxhp and maxhp <= 999 then
        local pid, otid = read32(a), read32(a + 4)
        if pid ~= 0 and otid ~= 0 then
          local key = pid ~ otid
          local order = SUBSTRUCT_ORDER[(pid % 24) + 1]
          local species = (read32(a + 0x20 + (order[1] - 1) * 12) ~ key) & 0xFFFF
          if species >= 1 and species <= 386 then
            local m = mon_at(a)
            -- The checksum has to agree: it is what separates a real party
            -- slot from the decompressed-graphics noise a level/HP heuristic
            -- alone happily matches.
            if m and m.sum == m.stored then
              emit(string.format("%s %08X %s", tag, a, mon_line(m)))
              found = found + 1
              if found >= limit then return found end
            end
          end
        end
      end
    end
  end
  emit(string.format("%s scan found %d candidate slots", tag, found))
  return found
end

-- The pending warp record, rewritten every frame while a direction is held
-- (visual.lua's `stamp_warp`): the door the player is walking onto consumes
-- *our* destination instead of the map's own.
local function stamp_warp(key, n, group, num, x, y)
  local k = KEYS[key:upper()] or error("stamp_warp: unknown key " .. tostring(key))
  local before = string.format("%d/%d at (%d,%d)", read8(WARP_DESTINATION),
    read8(WARP_DESTINATION + 1), read16(WARP_DESTINATION + 4), read16(WARP_DESTINATION + 6))
  emu:addKey(k)
  for _ = 1, n do
    emu:runFrame()
    emu:write8(WARP_DESTINATION, group)
    emu:write8(WARP_DESTINATION + 1, num)
    emu:write8(WARP_DESTINATION + 2, 0xFF)   -- warpId -1: use x/y below
    emu:write8(WARP_DESTINATION + 3, 0)
    emu:write16(WARP_DESTINATION + 4, x)
    emu:write16(WARP_DESTINATION + 6, y)
  end
  emu:clearKey(k)
  emit(string.format("stamp_warp %s %d frames -> map %d/%d (%d,%d); the record was %s",
    key, n, group, num, x, y, before))
end

if STATE ~= "" then
  emu:loadStateFile(STATE)
  frames(30)
  emit("loaded state " .. STATE)
  where("start")
  dump_party("player", PARTY_PLAYER, 6)
  dump_enemy("enemy")
end

if DRIVE == "lab" then
  -- `battle_oaks_lab_rival.ss1` is saved *before* the trigger: the M381 drive
  -- walks down 2 / left 4 / down 1 into the rival's trigger tile and pages the
  -- cut-scene with 39 A taps (88 frames apart) until the action menu is up —
  -- by then `CreateNPCTrainerParty` (battle_main.c:707) has filled
  -- `gEnemyParty`.
  hold("DOWN", 32); frames(30)
  hold("LEFT", 64); frames(30)
  hold("DOWN", 16); frames(90)
  for tap_i = 1, TAPS do
    hold("A", 4)
    frames(84)
    if tap_i % 5 == 0 then
      emit(string.format("tap %d enemy[0] %s", tap_i, mon_line(enemy_lead())))
    end
  end
  frames(POST)
  where("after")
  dump_party("player", PARTY_PLAYER, 6)
  dump_enemy("enemy")

elseif DRIVE == "lab_dump" then
  frames(POST)
  where("after")
  dump_party("player", PARTY_PLAYER, 6)
  dump_enemy("enemy")

elseif DRIVE == "grass" then
  -- `route1_grass.ss1`: the player is on Route 1's grass canyon; walk east one
  -- 16-frame step per frame block until the ROM's own encounter fill
  -- gEnemyParty[0] (M1006 measured the battle starting four steps in).
  for step = 1, STEPS do
    hold("RIGHT", 16)
    frames(2)
    local m = enemy_lead()
    emit(string.format("step %d enemy[0] %s", step, mon_line(m)))
    if m then break end
  end
  frames(POST)
  where("after")
  dump_party("player", PARTY_PLAYER, 6)
  dump_enemy("enemy")

elseif DRIVE == "forest" or DRIVE == "warp" then
  -- The M634/M635 walk from `viridian.ss1` (24,36) to the Viridian Mart's door
  -- (36,19), each leg wall-stopped, then the door stamped for the destination
  -- `M1011_DEST` (`group,num,x,y`; default = Viridian Forest (49,29), a step
  -- off BUG CATCHER DOUG).  `M1011_SETVAR="0x4024:8"` writes a save-block var
  -- right after the warp — the Altering Cave's own table selector
  -- (`VAR_ALTERING_CAVE_WILD_SET`, wild_encounter.c:190-196, vars at
  -- SaveBlock1+0x1000 with `VARS_START` = 0x4000).  `M1011_TALK=1` walks west
  -- and talks to the NPC there (the forest's Doug); otherwise the drive walks
  -- `M1011_WALK` one 16-frame step at a time until an encounter fills
  -- gEnemyParty[0].
  hold("UP", 96); frames(30)
  hold("LEFT", 40); frames(30)
  hold("UP", 176); frames(30)
  hold("RIGHT", 400); frames(30)
  hold("LEFT", 80); frames(30)
  hold("B", 4); frames(30)
  where("at mart street")
  local pre = tonumber(os.getenv("M1011_PRE_WAIT") or "0")
  if pre > 0 then frames(pre) end
  local dest = os.getenv("M1011_DEST") or "1,0,49,29"
  local dg, dn, dx, dy = dest:match("(%d+),(%d+),(%d+),(%d+)")
  stamp_warp("up", 48, tonumber(dg), tonumber(dn), tonumber(dx), tonumber(dy))
  frames(300)
  where("after stamp")
  local setvar = os.getenv("M1011_SETVAR")
  if setvar then
    local var, val = setvar:match("(0x%x+):(%d+)")
    local sb1 = save_block1()
    local addr = sb1 + 0x1000 + (tonumber(var) - 0x4000) * 2
    emit(string.format("setvar %s = %s at %08X (was %d)", var, val, addr, read16(addr)))
    emu:write16(addr, tonumber(val))
  end
  if os.getenv("M1011_TALK") == "1" then
    -- Walk one tile west (49,29) -> (48,29), then bump into Doug at (47,29) to
    -- face him, then talk.
    hold("LEFT", 16); frames(30)
    where("after step west")
    hold("LEFT", 16); frames(30)
    where("after bump")
    for _ = 1, 6 do
      hold("A", 4)
      frames(90)
    end
    frames(POST)
  else
    local walk = os.getenv("M1011_WALK") or "RIGHT"
    local opposite = { RIGHT = "LEFT", LEFT = "RIGHT", UP = "DOWN", DOWN = "UP" }
    for step = 1, STEPS do
      -- A plain direction walks out of a narrow grass patch and out of the
      -- encounter tables with it; `PENDULUM` walks one tile and back, which
      -- rolls the rate test on every step while staying inside the patch.
      hold(walk == "PENDULUM" and (step % 2 == 1 and "RIGHT" or "LEFT") or walk, 16)
      frames(2)
      local m = enemy_lead()
      emit(string.format("step %d enemy[0] %s", step, mon_line(m)))
      if m then break end
    end
    frames(POST)
  end
  where("after")
  dump_party("player", PARTY_PLAYER, 6)
  dump_enemy("enemy")

elseif DRIVE == "talk" then
  -- A stamp already saved into a state: step west, bump, talk, then dump.
  frames(60)
  where("start")
  hold("LEFT", 16); frames(30)
  hold("LEFT", 16); frames(30)
  where("after bump")
  for _ = 1, 6 do
    hold("A", 4)
    frames(90)
  end
  frames(POST)
  where("after talk")
  dump_party("player", PARTY_PLAYER, 6)
  dump_enemy("enemy")
end

if os.getenv("M1011_SCAN") == "1" then
  scan_party_like("scan", tonumber(os.getenv("M1011_SCAN_LIMIT") or "20"))
end

out:close()
print("initial_moveset_probe: wrote " .. OUT)
