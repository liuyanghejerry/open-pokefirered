-- initial_moveset_paths_probe.lua — M1013: the *other* `CreateMon` derivations of
-- `GiveBoxMonInitialMoveset` (src/pokemon.c:2265), read out of the live party
-- structures the way `initial_moveset_probe.lua` (M1011) does.
--
-- M1011 measured the trainer and wild paths.  Three more paths hand mons to the
-- player and all three end in `CreateMon` → `CreateBoxMon` (:1861) →
-- `GiveBoxMonInitialMoveset`:
--
--   * gift (`givemon`) — `ScriptGiveMon` (src/script_pokemon_util.c:48-50) is a
--     bare `CreateMon(mon, species, level, 32, 0, 0, OT_ID_PLAYER_ID, 0)`.  The
--     drive talks to the EEVEE ball on the Celadon Condominiums' roof
--     (`CeladonCity_Condominiums_RoofRoom_EventScript_EeveeBall`'s
--     `givemon SPECIES_EEVEE, 25`) and reads the mon the ROM just built: a
--     learnset whose L25 prefix is TACKLE/TAIL WHIP/HELPING HAND/SAND ATTACK/
--     GROWL/QUICK ATTACK has to come out HELPING HAND/SAND ATTACK/GROWL/
--     QUICK ATTACK — the last four *distinct* rows, not the first four.
--
--   * in-game trade — `CreateInGameTradePokemonInternal` (src/trade_scene.c:2456)
--     opens with `CreateMon(tradeMon, species, level, USE_RANDOM_IVS, TRUE,
--     personality, TRUE, otId)` and never writes a move, so the traded mon's
--     slots are `GiveBoxMonInitialMoveset`'s too.  Reaching a trader needs the
--     mon it asks for, so the drive plants one: the offered party slot's
--     *species* is repointed (growth substruct's first u16, re-encrypted, with
--     the checksum re-summed) at ABRA and its exp at L20's, which is the only
--     thing the trade reads (`GetMonData(…, MON_DATA_LEVEL)` and
--     `GetTradeSpecies`).  Everything else — the personality, IVs, HP the party
--     page shows — stays the starter's.  The trader itself is Route 2 House's
--     REYLEY (`setvar VAR_0x8008, INGAME_TRADE_MR_MIME` → ABRA for MR_MIME),
--     and the mon the ROM creates lands in `gEnemyParty[0]` before the trade
--     scene plays.
--
--   * roamer — `CreateRoamerMonInstance` (src/roamer.c:206-209) calls
--     `CreateMonWithIVsPersonality`, i.e. `CreateMon` again.  Not driven here:
--     `InitRoamer` only runs at the post-game Network Machine scene
--     (OneIsland_PokemonCenter_1F's `special InitRoamer`,
--     data/maps/OneIsland_PokemonCenter_1F/scripts.inc:280).  See the M1013
--     notes for the source-level argument that replaces a live read.
--
-- A map group/num is the group's own index in `data/maps/map_groups.json`'s
-- `group_order` array (`group_order[i]` is group `i`); the num is the map's
-- index inside that group's list.  Verified against content, not just the
-- tables: 1/0 is Viridian Forest (BUG CATCHER DOUG), 1/121 Pattern Bush,
-- 1/30 UndergroundPath_NorthEntrance, 3/35 Route 17, 7/2 CeruleanCity_House3,
-- 10/11 CeladonCity_Condominiums_RoofRoom, 12/2 CinnabarIsland_PokemonLab_
-- Lounge, 15/1 Route2_House.  A wrong pair does not error out: it lands in
-- whatever map the group table holds there (`walk` + `dump_objects` show it —
-- e.g. an off-by-one pair put the player in a Lavender house with no trader
-- and no door warp, which is how this line was learned).
--
-- HOW TO RUN (cwd = tools/mgba, ROM + .sav next to the states):
--   M1013_STATE=/tmp/m1013/states/viridian.ss1 M1013_DRIVE=gift \
--     M1013_OUT=/tmp/m1013/probe/gift.tsv \
--     /tmp/mgba-headless /tmp/m1013/rom.gba initial_moveset_paths_probe.lua
--
--   M1013_DRIVE=trade  (same, with the trader's own map/level: defaults run the
--   ABRA-for-MR-MIME trade at L20; `M1013_DEST`, `M1013_ABRA_SPECIES`,
--   `M1013_ABRA_LEVEL`, `M1013_ABRA_EXP`, `M1013_BUMP` change it)

local STATE = os.getenv("M1013_STATE") or ""
local OUT = os.getenv("M1013_OUT") or "/tmp/m1013/initial_moveset_paths.tsv"
local DRIVE = os.getenv("M1013_DRIVE") or "gift"
local POST = tonumber(os.getenv("M1013_POST") or "420")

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

local function tap(name)
  local k = KEYS[name] or error("unknown key " .. tostring(name))
  emu:addKey(k); emu:runFrame()
  emu:clearKey(k); emu:runFrame()
end

local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end

local PARTY_PLAYER = 0x02024284
local PARTY_ENEMY = 0x0202402C
local SLOT_SIZE = 0x64
local WARP_DESTINATION = 0x02031DBC

-- GetSubstruct's own order (src/pokemon.c:2869-2893), {growth, attacks, evs,
-- misc} per personality % 24 (initial_moveset_probe.lua's table).
local SUBSTRUCT_ORDER = {
  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}

local SPECIES = {
  [1]="BULBASAUR", [4]="CHARMANDER", [7]="SQUIRTLE", [10]="CATERPIE",
  [11]="METAPOD", [13]="WEEDLE", [14]="KAKUNA", [16]="PIDGEY",
  [19]="RATTATA", [20]="RATICATE", [22]="FEAROW", [26]="RAICHU", [29]="NIDORAN_F",
  [43]="ODDISH", [61]="POLIWHIRL", [63]="ABRA", [101]="ELECTRODE", [122]="MR_MIME",
  [124]="JYNX", [133]="EEVEE",
}
local MOVES = {
  [1]="POUND", [3]="DOUBLE_SLAP", [10]="SCRATCH", [33]="TACKLE", [39]="TAIL_WHIP",
  [40]="POISON_STING", [45]="GROWL", [81]="STRING_SHOT", [98]="QUICK_ATTACK",
  [106]="HARDEN", [158]="HYPER_FANG", [184]="SCARY_FACE", [64]="PECK", [43]="LEER",
  [31]="FURY_ATTACK", [71]="ABSORB", [93]="CONFUSION", [270]="HELPING_HAND",
  [28]="SAND_ATTACK", [96]="MEDITATE", [113]="LIGHT_SCREEN", [115]="REFLECT",
  [112]="BARRIER", [164]="SUBSTITUTE", [345]="MAGICAL_LEAF", [227]="ENCORE",
  [60]="PSYBEAM", [122]="LICK", [142]="LOVELY_KISS", [181]="POWDER_SNOW",
  [24]="DOUBLE_KICK", [44]="BITE", [49]="SONIC_BOOM", [103]="SCREECH", [209]="SPARK",
}

local function name_of(tbl, id)
  return tbl[id] and string.format("%s(%d)", tbl[id], id) or ("#" .. tostring(id))
end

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

local function where(tag)
  local sb1 = save_block1()
  if not sb1 then emit(tag .. " no plausible gSaveBlock1Ptr") return end
  emit(string.format("%s sb1=%08X pos=(%d,%d) map=%d/%d layoutId=%d party=%d warpId=%d warpDest=(%d,%d)",
    tag, sb1, read16(sb1), read16(sb1 + 2), read8(sb1 + 4), read8(sb1 + 5),
    read16(sb1 + 0x32), read8(sb1 + 0x34),
    read8(sb1 + 6), read16(sb1 + 8), read16(sb1 + 10)))
end

-- The current map's own object list, straight out of the save block
-- (include/global.h:789): the map's `objectEventTemplates[64]` at +0x8E0
-- (0x18 bytes each — localId@0, graphicsId@1, kind@2, x@4, y@6, elevation@8,
-- movementType@9, script@0x10, flagId@0x14).  A landed map that shows no NPC
-- where its map.json lists one is diagnosed here: no templates at all (the map
-- has none), or templates at other tiles (it is another map than the one the
-- group/num was meant to name).  The *live* events are `gObjectEvents`
-- (include/global.fieldmap.h:394, an EWRAM global with no address here), so
-- this dump deliberately stops at what the map itself declares.
local function dump_objects(tag)
  local sb1 = save_block1()
  if not sb1 then emit(tag .. " no sb1") return end
  local templates = sb1 + 0x8E0
  local n = 0
  for i = 0, 63 do
    local t = templates + i * 0x18
    local localId = read8(t)
    local x, y = read16(t + 4), read16(t + 6)
    -- The array holds the last maps' lists too (it is not cleared), so the
    -- count is only "how much is filled", not "how many the map has".
    if localId == 0 and x == 0 and y == 0 then break end
    if x > 200 or y > 200 then break end
    emit(string.format(
      "%s tpl[%d] localId=%d gfx=%d (%d,%d) elev=%d mv=%d flag=%d script=%08X",
      tag, i, localId, read8(t + 1), x, y, read8(t + 8), read8(t + 9),
      read16(t + 0x14), read32(t + 0x10)))
    n = n + 1
  end
  emit(string.format("%s %d object templates filled", tag, n))
end

-- The pending warp record rewritten every frame while a direction is held
-- (visual.lua's `stamp_warp`): the door the player walks onto consumes *our*
-- destination instead of the map's own (M536/M848/M1011).
local function stamp_warp(key, n, group, num, x, y)
  local k = KEYS[key:upper()] or error("stamp_warp: unknown key " .. tostring(key))
  local before = string.format("%d/%d at (%d,%d)", read8(WARP_DESTINATION),
    read8(WARP_DESTINATION + 1), read16(WARP_DESTINATION + 4), read16(WARP_DESTINATION + 6))
  emu:addKey(k)
  for _ = 1, n do
    emu:runFrame()
    emu:write8(WARP_DESTINATION, group)
    emu:write8(WARP_DESTINATION + 1, num)
    emu:write8(WARP_DESTINATION + 2, 0xFF)
    emu:write8(WARP_DESTINATION + 3, 0)
    emu:write16(WARP_DESTINATION + 4, x)
    emu:write16(WARP_DESTINATION + 6, y)
  end
  emu:clearKey(k)
  emit(string.format("stamp_warp %s %d frames -> map %d/%d (%d,%d); the record was %s",
    key, n, group, num, x, y, before))
end

-- The M634/M635 walk from `viridian.ss1` (24,36) to the Viridian Mart's door
-- (36,19), every leg wall-stopped (initial_moveset_probe.lua's own drive).
local function walk_to_the_mart()
  hold("UP", 96); frames(30)
  hold("LEFT", 40); frames(30)
  hold("UP", 176); frames(30)
  hold("RIGHT", 400); frames(30)
  hold("LEFT", 80); frames(30)
  hold("B", 4); frames(30)
  where("at mart street")
end

-- One party slot repointed at another species at another level: the growth
-- substruct's first u16 (species) and its experience field are rewritten in the
-- decrypted block, the block is re-encrypted with the same `personality ^ otId`
-- key and the 24 decrypted u16 are re-summed into the stored checksum — the
-- same dance `visual.lua`'s `set_move`/`set_level` fixtures run.  Nothing else
-- about the mon changes (the trade reads the species and the level, and the
-- party page shows the rest).
local function retarget_slot(slot_i, species, level, exp)
  local base = PARTY_PLAYER + slot_i * SLOT_SIZE
  local pid, otid = read32(base), read32(base + 4)
  local key = pid ~ otid
  local words = {}
  for i = 0, 11 do words[i] = read32(base + 0x20 + i * 4) ~ key end
  local at = SUBSTRUCT_ORDER[(pid % 24) + 1][1] * 3
  local function set_byte(off, v)
    local i = at + off // 4
    local shift = (off % 4) * 8
    local mask = 0xFF << shift
    words[i] = (words[i] & ~mask) | ((v & 0xFF) << shift)
  end
  local function get_byte(off)
    return (words[at + off // 4] >> ((off % 4) * 8)) & 0xFF
  end
  local was_species = get_byte(0) | (get_byte(1) << 8)
  local was_exp = get_byte(4) | (get_byte(5) << 8) | (get_byte(6) << 16) | (get_byte(7) << 24)
  set_byte(0, species & 0xFF)
  set_byte(1, (species >> 8) & 0xFF)
  for i = 0, 3 do set_byte(4 + i, (exp >> (i * 8)) & 0xFF) end
  for i = 0, 11 do emu:write32(base + 0x20 + i * 4, words[i] ~ key) end
  local sum = 0
  for i = 0, 11 do
    local w = words[i]
    sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
  end
  emu:write16(base + 0x1C, sum)
  emu:write8(base + 0x54, level)
  emit(string.format(
    "retarget slot %d %s(%d) lv%d exp%d -> %s(%d) lv%d exp%d (checksum %04X)",
    slot_i, name_of(SPECIES, was_species), was_species,
    read8(base + 0x54), was_exp, name_of(SPECIES, species), species, level, exp, sum))
end

if STATE ~= "" then
  emu:loadStateFile(STATE)
  frames(30)
  emit("loaded state " .. STATE)
  where("start")
  dump_party("player", PARTY_PLAYER, 6)
end

-- `walk` — a raw movement probe for a stamped destination: `M1013_SEQ` is a
-- comma-separated `KEY:frames` list (e.g. "DOWN:64,RIGHT:32") run one leg at a
-- time, dumping the player's tile after each.  Used to identify a landed map
-- (its walls and its door's own destination) when a drive needs certainty about
-- which map the warp record really chose.
if DRIVE == "walk" then
  walk_to_the_mart()
  local dest = os.getenv("M1013_DEST")
  if dest then
    local dg, dn, dx, dy = dest:match("(%d+),(%d+),(%d+),(%d+)")
    stamp_warp("up", 48, tonumber(dg), tonumber(dn), tonumber(dx), tonumber(dy))
    frames(300)
    where("landed")
    dump_objects("landed")
  end
  for leg in (os.getenv("M1013_SEQ") or ""):gmatch("[^,]+") do
    local key, n = leg:match("(%a+):(%d+)")
    hold(key, tonumber(n))
    frames(40)
    where("after " .. leg)
  end
  frames(POST)
  where("end")
end

-- `gift` — the EEVEE ball: land on the roof room's floor at (7,5), step up to
-- the ball's own column and press A.  `CeladonCity_Condominiums_RoofRoom` is
-- map 10/11 (gMapGroup_IndoorCeladon[11], data/maps/map_groups.json) and the
-- ball sits at (7,3) (`LOCALID_EEVEE_POKEBALL`), the black belt at (3,5).
if DRIVE == "gift" then
  walk_to_the_mart()
  local pre = tonumber(os.getenv("M1013_PRE_WAIT") or "0")
  if pre > 0 then frames(pre) end
  local dest = os.getenv("M1013_DEST") or "10,11,7,5"
  local dg, dn, dx, dy = dest:match("(%d+),(%d+),(%d+),(%d+)")
  stamp_warp("up", 48, tonumber(dg), tonumber(dn), tonumber(dx), tonumber(dy))
  frames(300)
  where("in the roof room")
  -- (7,5) -> (7,4), then a bump into the ball at (7,3): facing up, one tile
  -- between the player and the ball.
  hold("UP", 16); frames(30)
  where("after one step up")
  hold("UP", 16); frames(30)
  where("after the bump")
  for i = 1, 8 do
    hold("A", 4)
    frames(80)
    local m = mon_at(PARTY_PLAYER + SLOT_SIZE)
    emit(string.format("A %d party[1] %s", i, mon_line(m)))
    -- The nickname prompt ("Give a nickname to EEVEE?") is the last thing
    -- between the gift and the flag; B answers NO.
    if i >= 3 and m then hold("B", 4) end
    frames(20)
  end
  frames(POST)
  where("after the gift")
  dump_party("player", PARTY_PLAYER, 6)

-- `trade` — REYLEY's ABRA-for-MR-MIME trade: land in the Route 2 House at
-- (7,3) (map 15/1 = gMapGroup_IndoorRoute2[1]; the trader sits at (7,2) facing
-- down), plant the ABRA the trade asks for in slot 0, then talk: A through the
-- ask, A on YES, A on the party page's slot 0.  `CreateInGameTradePokemon` runs
-- when the page closes, so `gEnemyParty[0]` carries the fresh MR_MIME while the
-- trade scene is still animating.  `M1013_DEST` / `M1013_ABRA_SPECIES` move the
-- run to another trader (CeruleanCity_House3's POLIWHIRL-for-JYNX is map 8/2,
-- trader at (2,2), player tile (2,3)) to measure a different species/level.
elseif DRIVE == "trade" then
  walk_to_the_mart()
  local dest = os.getenv("M1013_DEST") or "15,1,7,3"
  local dg, dn, dx, dy = dest:match("(%d+),(%d+),(%d+),(%d+)")
  stamp_warp("up", 48, tonumber(dg), tonumber(dn), tonumber(dx), tonumber(dy))
  frames(300)
  where("at the trader")
  dump_objects("at the trader")
  -- ABRA (species 63) at level 20 needs the medium-slow table's exp; the
  -- caller passes it (M1013_ABRA_EXP, default 20^3-shaped 5460 =
  -- `Growth::exp_for_level("ABRA", 20)`).
  local species = tonumber(os.getenv("M1013_ABRA_SPECIES") or "63")
  local level = tonumber(os.getenv("M1013_ABRA_LEVEL") or "20")
  local exp = tonumber(os.getenv("M1013_ABRA_EXP") or "5460")
  retarget_slot(tonumber(os.getenv("M1013_ABRA_SLOT") or "0"), species, level, exp)
  dump_party("planted", PARTY_PLAYER, 6)
  -- Up into the trader (one bump: (7,3) -> the object at (7,2)), then A.
  -- `M1013_BUMP` picks the direction when the trader stands on another side
  -- (`M1013_TAPS` = how many A pages to push through).
  hold(os.getenv("M1013_BUMP") or "UP", 16); frames(30)
  where("after the bump")
  local taps = tonumber(os.getenv("M1013_TAPS") or "8")
  for i = 1, taps do
    hold("A", 4)
    frames(80)
    emit(string.format("A %d enemy[0] %s", i, mon_line(mon_at(PARTY_ENEMY))))
    emit(string.format("A %d party[0] %s", i, mon_line(mon_at(PARTY_PLAYER))))
  end
  frames(POST)
  emit(string.format("final enemy[0] %s", mon_line(mon_at(PARTY_ENEMY))))
  where("after the trade")
  dump_party("player", PARTY_PLAYER, 6)
end

out:close()
print("initial_moveset_paths_probe: wrote " .. OUT)
