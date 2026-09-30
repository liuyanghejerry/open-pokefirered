-- visual.lua — ROM-side screenshot driver for the visual oracle (M358).
--
-- The framebuffer-only cousin of trace.lua: the same line-command subset
-- (tap/press/release/hold/wait/shot) plus savestate `save`/`load`, and no
-- memory *reads* for state — no snapshot schema, no save-block offsets read
-- to observe the game. The visual oracle treats the real ROM as a rendering
-- oracle only; state alignment is by savestate.
--
-- Five commands write (setup drives only): `bag_item <itemId> <qty>`
-- puts an item in the BAG's ITEMS pocket, so a scene can open something the
-- ROM's own new game never hands out (the MAIL scene — the ROM has no mail
-- in Pallet Town). It is the ROM-side twin of the debug server's
-- `give_item`, it writes one pocket slot, and every scene still starts from
-- a savestate that already carries the fixture.
--
-- `party_copy` duplicates party slot 0 into slot 1 (the DOUBLE BATTLE scene's
-- fixture: `trainerbattle_double` refuses a one-mon party, and Pallet Town
-- hands out exactly one starter). A raw 0x64-byte copy is a valid mon —
-- encrypted substructs and checksum included — and the party count is
-- re-derived by CalculatePlayerPartyCount() from the array itself.
--
-- `grab_box_mon <partySlot>` / `put_box_mon <boxId> <pos>` carry a party
-- mon's *BoxPokemon* (the party struct's own first 0x50 bytes, encrypted
-- substructs and checksum included) into a storage box slot — the POKéMON
-- STORAGE scene's fixture (M887: a screen whose box is empty never shows the
-- box icons at all).  One BoxPokemon is 0x50 bytes, and the boxes are located
-- by the *box-name* array (see `boxes_base` below): this ROM keeps its
-- PokemonStorage somewhere `gSaveBlock1Ptr + 0x3D68` does not reach, so the
-- pointer-derived formula `save_layout.lua` uses is not good enough here.  Two
-- commands because the mon and the destination live in different savestates:
-- the Viridian drive comes from the house chain and has no party, while the
-- lab battle's does.  As with every other writer here they belong in a
-- *setup* drive, never in a scene run.
--
-- `set_dex <species...>` grants the Pokédex and marks those national dex
-- numbers seen and caught (four bit arrays, see the function), so the
-- POKéDEX scenes can open a dex the new-game drive never fills.
--
-- `stamp_warp <button> <frames> <group> <num> <x> <y>` holds a button for N
-- frames while writing a warp record into `sWarpDestination` every frame, so
-- the door warp the ROM is walking into carries the record *we* name instead
-- of the map's own. That is how the DOUBLE BATTLE scene reaches Route 12
-- without a hundred hours of driving: Pallet Town's house door is one tile
-- from the outdoor savestate, and the warp it fires is rewritten in flight.
--
-- `set_move <slot> <moveId> <pp> [moveIndex]` rewrites one of a party mon's
-- move slots (the first unless `moveIndex` says otherwise)
-- (decrypting and re-checksumming the secure block, see the function), which
-- is how a scene gets a move the new-game drive never hands out: Poison
-- Sting on the lab battle's Lv5 CHARMANDER.
--
-- `set_level <slot> <level> <exp>` parks a party mon one level-up short of an
-- evolution (the same decrypt/re-encrypt dance; the EVOLUTION scene's own
-- fixture, M863).
--
-- `set_hp <slot> <hp>` writes a party mon's *current* HP (the unencrypted
-- half of the party struct, +0x56; `gPlayerParty` = 0x02024284).  The ITEM
-- scene's fixture (M868): the lab battle never hurts CHARMANDER (the
-- tutorial's own guards), so a healing item would have nothing to heal.
--
-- `waitanim <maxFrames>` / `animshots <count> <pathStem>` bound a move
-- animation by the ROM's own `gAnimScriptActive` (M1015's sweep; see the
-- functions below).  They are driver commands like `wait`/`shot` — no state
-- is written — and they exist so a *sweep* over many moves does not need a
-- measured press offset per move.
--
-- `monsprites <count> <path>` (M1017) walks the same frames as `animshots`
-- but dumps the two battler sprites' `x2`/`y2` (and their neighbours in
-- `struct Sprite`) as a TSV instead of writing PNGs — the shake the move
-- scripts ask for is a *number* the port has to match, and a screenshot
-- cannot say which of the two sides moved.
--
-- `endgates <count> <stem> [addr…]` (M1023) walks the same frames as
-- `monsprites` but dumps the four gates `Cmd_end` (src/battle_anim.c:466-513)
-- waits on before it clears `gAnimScriptActive`, plus enough raw memory to
-- *find* the addresses those gates live at instead of trusting a guess:
--
--   * `<stem>.gates.tsv`  — per frame: `gAnimScriptActive` (0x02037EE1, the
--     address every earlier probe uses), the two counters that live next to it
--     (`gAnimVisualTaskCount`/`gAnimSoundTaskCount`, 0x02037EE2/0x02037EE3 —
--     *candidates*, confirmed by the delta file and by the port's own model),
--     and the value at every extra `addr` the script line names.
--   * `<stem>.tasks.tsv`  — per frame every *active* `gTasks` entry: `func`,
--     priority and `data[0..7]`, so "which frame builds the task, which frame
--     destroys it" is a reading (`Task_InitUpdateMonBg` / `Task_ClearMonBg`).
--   * `<stem>.delta.tsv`  — every byte that *changed* between two frames, over
--     all of IWRAM (the m4a player structs are COMMON_DATA there) and a window
--     around `gAnimScriptActive` in EWRAM (battle_anim.c's own `.ewram`
--     block: `sMonAnimTaskIdArray`, `sBattleAnimScriptPtr`, …).  `old` is the
--     real previous byte, so the first row an address appears in carries its
--     actual prior value even though there is no baseline dump.
--
-- `gTasks` is the same signature scan `cry_probe.lua` uses (sixteen 0x28-byte
-- records with a ROM callback at +0 and a 0/1 byte at +4) — it is
-- COMMON_DATA in IWRAM, not EWRAM.
--
-- HOW TO RUN (headless, see tools/mgba/headless.c):
--   /tmp/mgba-headless <rom.gba> tools/mgba/visual.lua   (cwd = tools/mgba)
-- Sidecar `visual_script.txt` (cwd): line 1 = scenario script path,
-- line 2 = output log path (plain per-command lines, frame-stamped).

local script_dir = (debug and debug.getinfo and debug.getinfo(1).source:match("@?(.*)/") or ".")

local script_path = script_dir .. "/../examples/walk_smoke_rom.txt"
local out_path = script_dir .. "/rom_visual.log"
local override = io.open("visual_script.txt", "r")
if override then
  local l1 = override:read("*l") or ""
  local l2 = override:read("*l") or ""
  override:close()
  l1 = l1:match("^%s*(.-)%s*$")
  l2 = l2:match("^%s*(.-)%s*$")
  if l1 ~= "" then script_path = l1 end
  if l2 ~= "" then out_path = l2 end
end

local KEYS = {
  A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  SELECT = C.GBA_KEY.SELECT, UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN,
  LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
}

local out = assert(io.open(out_path, "w"))

local function emit(msg)
  out:write(string.format("f=%d %s\n", emu:currentFrame(), msg))
  out:flush()
end

local function run_frames(n)
  for _ = 1, n do emu:runFrame() end
end

-- Scenario fixture injection (the one command here that touches memory, and
-- the ROM-side twin of the debug server's `give_item`): put an item in the
-- BAG's ITEMS pocket so a scene has something to open. The pocket's first
-- slot is SaveBlock1 + 0x310 (include/global.h:778: 30 four-byte ItemSlots),
-- and the live gSaveBlock1Ptr comes from the slots tools/mgba/trace.lua
-- validates (docs/DEBUG_PROTOCOL.md: 0300500C holds it pre-load, 03005008
-- once a save is loaded — both are probed and sanity-checked here so a wrong
-- candidate fails loudly instead of poking EWRAM noise). Like every other
-- fixture it belongs in the *setup* drive, never in a scene run: a scene
-- loads an mGBA savestate that already carries the item.
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end

local function save_block1()
  for _, slot in ipairs({ 0x03005008, 0x0300500C, 0x03005D8C }) do
    local p = read32(slot)
    if p >= 0x02000000 and p < 0x02040000 then
      local layout, count = read16(p + 0x32), read8(p + 0x34)
      if layout > 0 and layout < 600 and count <= 6 then return p end
    end
  end
  error("bag_item: no plausible gSaveBlock1Ptr (see visual_oracle.py's ROM setup)")
end

local function set_hp(slot, hp)
  local s = tonumber(slot) or error("set_hp: slot required")
  local v = tonumber(hp) or error("set_hp: hp required")
  local base = 0x02024284 + s * 0x64
  local max = read16(base + 0x58)
  if v > max then v = max end
  local before = read16(base + 0x56)
  emu:write16(base + 0x56, v)
  emit(string.format("set_hp slot %d %d -> %d (max %d)", s, before, v, max))
end

local function bag_item(spec, qty)
  local item = tonumber(spec) or error("bag_item: item id required")
  local n = tonumber(qty) or 1
  local base = save_block1() + 0x310
  for i = 0, 29 do
    emu:write16(base + i * 4, 0)
    emu:write16(base + i * 4 + 2, 0)
  end
  emu:write16(base, item)
  emu:write16(base + 2, n)
  emit(string.format("bag_item %d x%d at %08X", item, n, base))
end

-- `set_dex <species...>` grants the Pokédex and marks the listed national
-- dex numbers seen *and* caught. The flag lives in `gSaveBlock1Ptr->flags`
-- (+0xEE0, one bit per flag; FLAG_SYS_POKEDEX_GET = 0x829), and every dex bit
-- has to be written four times — SaveBlock2's `pokedex.seen` (+0x18 + 0x44)
-- and `owned` (+0x18 + 0x10) plus SaveBlock1's two shadow copies (+0x5F8,
-- +0x3A18) — because `DexScreen_GetSetPokedexFlag` (src/pokedex_screen.c:2222)
-- checks all of them. This is `tools/mgba/dex_probe.lua`'s own recipe; with
-- no species listed it only grants the flag.
local function set_dex(species)
  local sb1 = save_block1()
  local sb2 = read32(0x0300500C)
  local a = sb1 + 0xEE0 + (0x829 // 8)
  emu:write8(a, read8(a) | (1 << (0x829 % 8)))
  local bases = { sb1 + 0x5F8, sb1 + 0x3A18, sb2 + 0x18 + 0x44, sb2 + 0x18 + 0x10 }
  local n = 0
  for _, sp in ipairs(species) do
    local num = tonumber(sp)
    if num and num >= 1 then
      local bit = num - 1
      for _, base in ipairs(bases) do
        local addr = base + (bit // 8)
        emu:write8(addr, read8(addr) | (1 << (bit % 8)))
      end
      n = n + 1
    end
  end
  emit(string.format("set_dex: flag 0x829 and %d species", n))
end

local function key_of(lineno, name)
  return KEYS[name:upper()] or error(string.format(
    "visual.lua script line %d: unknown button %s", lineno, tostring(name)))
end

-- The live party's slot 0 address: `gPlayerParty` is a plain EWRAM static in
-- field_player_avatar.c (EWRAM_DATA struct Pokemon gPlayerParty[PARTY_SIZE]),
-- NOT the save block's copy — that one is only written when the game saves
-- (its playerPartyCount still reads 0 after a battle). 0x02024284 is where
-- the ROM's slot 0 sits; the level byte at +0x54 was verified in M536 by
-- writing it and watching the party page print the new level.
local PARTY_SLOT0 = 0x02024284
-- sWarpDestination (overworld.c:97, EWRAM_DATA struct WarpData). Found by
-- scanning EWRAM for the record the last warp left behind (Pallet Town, warp
-- 0) and confirmed by writing Route 12's record into it and watching the
-- door warp land at (19,65) — the field's own ApplyCurrentWarp() copies this
-- struct into gSaveBlock1Ptr->location.
local WARP_DESTINATION = 0x02031DBC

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

-- `set_move <slot> <moveId> <pp>` rewrites a party mon's first move.  A
-- Gen-3 mon's moves live in the *encrypted* secure block: four 12-byte
-- substructs shuffled by `personality % 24`, XORed with `personality ^ otId`,
-- and covered by the checksum at +0x1C — so the fixture has to decrypt,
-- rewrite the attacks substruct, re-encrypt and re-checksum, all of which
-- src/pokemon.c's GetSubstruct/DecryptBoxMon spell out.  The ROM-side twin of
-- the debug server's `give_pokemon … moves`: the scenes that need a move the
-- new-game drive never hands out (Poison Sting on a Lv5 CHARMANDER) patch one
-- in and let the game's own battle copy pick it up.
local function set_move(slot, move_spec, pp_spec, which_spec)
  local slot_i = tonumber(slot) or error("set_move: slot required")
  local move = tonumber(move_spec) or error("set_move: move id required")
  local pp = tonumber(pp_spec) or 0
  -- Which of the mon's four moves to rewrite (default 0, the first one).
  -- Scene fixtures that must not disturb the battle the drive plays out patch
  -- a later slot: the ROM's own battle leads with move 1.
  local which = tonumber(which_spec) or 0
  if which < 0 or which > 3 then error("set_move: move index out of range") end
  local base = PARTY_SLOT0 + slot_i * 0x64
  local key = read32(base) ~ read32(base + 4)
  local words = {}
  for i = 0, 11 do
    words[i] = read32(base + 0x20 + i * 4) ~ key
  end
  local at = SUBSTRUCT_ORDER[(read32(base) % 24) + 1][2] * 3
  local function get_byte(off)
    return (words[at + off // 4] >> ((off % 4) * 8)) & 0xFF
  end
  local function set_byte(off, v)
    local i = at + off // 4
    local shift = (off % 4) * 8
    local mask = 0xFF << shift
    words[i] = (words[i] & ~mask) | ((v & 0xFF) << shift)
  end
  local before = get_byte(which * 2) | (get_byte(which * 2 + 1) << 8)
  set_byte(which * 2, move & 0xFF)
  set_byte(which * 2 + 1, (move >> 8) & 0xFF)
  set_byte(8 + which, pp & 0xFF)
  for i = 0, 11 do
    emu:write32(base + 0x20 + i * 4, words[i] ~ key)
  end
  local sum = 0
  for i = 0, 11 do
    local w = words[i]
    sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
  end
  emu:write16(base + 0x1C, sum)
  emit(string.format("set_move slot %d move#%d %d -> %d (PP %d, checksum %04X)",
                     slot_i, which + 1, before, move, pp, sum))
end

-- `set_level <slot> <level> <exp>` parks a party mon one level below an
-- evolution: the exp lives in the growth substruct's `experience` field (its
-- first four bytes are species and held item, include/pokemon.h's
-- `struct PokemonSubstruct0`), so the same decrypt/rewrite/re-encrypt dance as
-- `set_move` runs, and the party block's level byte (+0x54) is written to
-- match. The scene that needs it (M863's EVOLUTION) starts from a mon the
-- new-game drive hands out at level 5 and needs it at 15.
local function set_level(slot, level_spec, exp_spec)
  local slot_i = tonumber(slot) or error("set_level: slot required")
  local level = tonumber(level_spec) or error("set_level: level required")
  local exp = tonumber(exp_spec) or error("set_level: exp required")
  local base = PARTY_SLOT0 + slot_i * 0x64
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
  local species = get_byte(0) | (get_byte(1) << 8)
  local before = get_byte(4) | (get_byte(5) << 8) | (get_byte(6) << 16) | (get_byte(7) << 24)
  for i = 0, 3 do
    set_byte(4 + i, (exp >> (i * 8)) & 0xFF)
  end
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
    "set_level slot %d species %d lv %d exp %d -> %d (substruct %d, checksum %04X)",
    slot_i, species, level, before, exp, at / 3, sum))
end

local function party_copy()
  local lv = read8(PARTY_SLOT0 + 0x54)
  local hp = read16(PARTY_SLOT0 + 0x56)
  local maxhp = read16(PARTY_SLOT0 + 0x58)
  if lv < 1 or lv > 100 or hp < 1 or maxhp < hp then
    error(string.format(
      "party_copy: slot 0 does not look like a mon (lv=%d hp=%d/%d)", lv, hp, maxhp))
  end
  for i = 0, 0x64 - 1 do
    emu:write8(PARTY_SLOT0 + 0x64 + i, read8(PARTY_SLOT0 + i))
  end
  emit(string.format("party_copy: slot0 lv=%d hp=%d/%d pid=%08X -> slot1",
                     lv, hp, maxhp, read32(PARTY_SLOT0)))
end

-- One `struct BoxPokemon` (0x50 bytes, `include/pokemon.h`).
local BOX_MON_SIZE = 0x50

-- The party hangs off SaveBlock1 (`playerParty` at +0x38, 0x64 bytes a slot).
-- Two bases are probed: the block `save_block1()` scans out of the pointer
-- slots, and the fixed `gPlayerParty` (0x02024284) the other writers use —
-- the battle savestates' party answers there (the item scene's `set_hp`
-- proves it), while other states' block pointer answers elsewhere.
local function party_mon_addr(slot)
  local sb1 = save_block1()
  local candidates = { sb1 + 0x38 + slot * 0x64, PARTY_SLOT0 + slot * 0x64 }
  for _, p in ipairs(candidates) do
    local lv = read8(p + 0x54)
    local hp = read16(p + 0x56)
    local maxhp = read16(p + 0x58)
    if lv >= 1 and lv <= 100 and hp >= 1 and maxhp >= hp then return p end
  end
  return candidates[1]
end

-- `grab_party_mon <slot>` / `put_party_mon <slot>` carry a whole party *slot*
-- (0x64 bytes: the BoxPokemon plus the unencrypted status/level/hp tail)
-- between savestates, which is `grab_box_mon`'s and `put_box_mon`'s trick one
-- level up: the transposition of a mon onto a state that has an empty party.
-- M1012's Route 1 walk needs exactly that — `route1_grass.ss1` (the tall-grass
-- state every wild-encounter scene replays from) comes off the Viridian house
-- chain and has no party at all, so every wild mon there would take the
-- transition table's level rule's *second* row whatever its level; the wild
-- NORMAL row's first body (`B_TRANSITION_SLICE`, the one normal play walks) is
-- only reachable with a lead above the wild mon's level.  Both halves are
-- setup-only writers, exactly like `bag_item`: the scene itself only loads the
-- savestate they produced.
--
-- `grab_box_mon <partySlot>` stashes a party mon's BoxPokemon (the party
-- struct's first 0x50 bytes) in the interpreter, and `put_box_mon <box> <pos>`
-- writes it into a storage box slot.  The pair exists because the fixture a
-- scene needs lives in a *different* state than the mon that carries it: the
-- drive in Viridian comes from the house chain, which never takes the starter,
-- so its party is empty — while `battle_oaks_lab_rival.ss1` (the lab, starter
-- in hand) has one.  Both halves are setup-only writers, exactly like
-- `bag_item`: the scene itself only loads the savestate they produced.
local carried_box_mon = nil

local function grab_box_mon(slot_spec)
  local slot = tonumber(slot_spec) or 0
  local src = party_mon_addr(slot)
  local lv = read8(src + 0x54)
  local hp = read16(src + 0x56)
  local maxhp = read16(src + 0x58)
  emit(string.format("grab_box_mon: sb1=%08X party slot %d at %08X",
                     save_block1(), slot, src))
  if lv < 1 or lv > 100 or hp < 1 or maxhp < hp then
    error(string.format(
      "grab_box_mon: party slot %d does not look like a mon (lv=%d hp=%d/%d)",
      slot, lv, hp, maxhp))
  end
  -- The species: the growth substruct's first u16, decrypted with the same
  -- `personality ^ otId` key the game's GetBoxMonDataAt uses (the substruct's
  -- index comes from SUBSTRUCT_ORDER[personality % 24], the table
  -- `set_move`/`set_level` read).
  local key = read32(src) ~ read32(src + 4)
  local growth = SUBSTRUCT_ORDER[(read32(src) % 24) + 1][1] * 3
  local species = (read32(src + 0x20 + growth * 4) ~ key) & 0xFFFF
  carried_box_mon = {}
  for i = 0, BOX_MON_SIZE - 1 do
    carried_box_mon[i] = read8(src + i)
  end
  emit(string.format("grab_box_mon: slot %d species %d lv=%d pid=%08X hp=%d/%d",
                     slot, species, lv, read32(src), hp, maxhp))
end

-- The box-name array is what pins the storage's boxes: their distance is
-- fixed by `struct PokemonStorage` (14 boxes x 30 mons x 80 bytes = 0x8340,
-- `include/pokemon_storage_system.h`), whatever the struct's own base and
-- alignment turn out to be.  Names are charmap text ("BOX1".."BOX14",
-- 'B'='BC' etc. per charmap.txt, 0xFF terminated, 9 bytes apart) — the
-- address of "BOX1" minus 0x8340 is the first box slot, which is all a fixture
-- needs.  This is how the M887 scene's box mon is placed: the derived
-- `gSaveBlock1Ptr + 0x3D68` `save_layout.lua` computes lands short on this ROM
-- (verified by writing a box name at each candidate and reading the screen
-- back, docs/regression-m887).
local function boxes_base()
  -- Two "BOX1..BOX14" arrays live in EWRAM on this ROM (the live storage and
  -- its flash-staging copy): the storage's own is the one whose box slots are
  -- empty, which is also the only state this fixture may write.
  local fallback = nil
  for p = 0x02000000, 0x02040000, 1 do
    if read8(p) == 0xBC and read8(p + 1) == 0xC9 and read8(p + 2) == 0xD2
       and read8(p + 3) == 0xA2 and read8(p + 9) == 0xBC
       and read8(p + 10) == 0xC9 and read8(p + 11) == 0xD2 and read8(p + 12) == 0xA3 then
      local base = p - 0x8340
      if read32(base) == 0 and read32(base + BOX_MON_SIZE) == 0 then
        emit(string.format("boxes_base: storage boxes at %08X (names %08X)", base, p))
        return base
      end
      fallback = fallback or base
    end
  end
  error(string.format(
    "boxes_base: no empty storage box array in EWRAM (candidates: %s)",
    fallback and string.format("%08X", fallback) or "none"))
end

local function put_box_mon(box_spec, pos_spec)
  if carried_box_mon == nil then
    error("put_box_mon: nothing carried (run grab_box_mon first)")
  end
  local box = tonumber(box_spec) or error("put_box_mon: box id required")
  local pos = tonumber(pos_spec) or error("put_box_mon: position required")
  if box < 0 or box > 13 then error("put_box_mon: box id out of range") end
  if pos < 0 or pos > 29 then error("put_box_mon: position out of range") end
  local dst = boxes_base() + (box * 30 + pos) * BOX_MON_SIZE
  if read32(dst) ~= 0 then
    error(string.format("put_box_mon: box %d position %d is not empty (pid=%08X)",
                        box, pos, read32(dst)))
  end
  for i = 0, BOX_MON_SIZE - 1 do
    emu:write8(dst + i, carried_box_mon[i])
  end
  emit(string.format("put_box_mon: box %d pos %d pid=%08X at %08X",
                     box, pos, read32(dst), dst))
end

-- One `struct Pokemon` (the party slot: 0x64 bytes, `include/pokemon.h`).
local PARTY_MON_SIZE = 0x64

local carried_party_mon = nil

-- `grab_party_mon <slot>`: the whole slot, unencrypted tail included, so the
-- mon's level (`MON_DATA_LEVEL` reads the plaintext 0x54 byte,
-- src/pokemon.c:2911) and HP (`MON_DATA_HP`, 0x56) travel with it — the level
-- rule the transition table's row is picked by reads exactly those two.
local function grab_party_mon(slot_spec)
  local slot = tonumber(slot_spec) or 0
  local src = party_mon_addr(slot)
  local lv = read8(src + 0x54)
  local hp = read16(src + 0x56)
  local maxhp = read16(src + 0x58)
  if lv < 1 or lv > 100 or hp < 1 or maxhp < hp then
    error(string.format(
      "grab_party_mon: party slot %d does not look like a mon (lv=%d hp=%d/%d)",
      slot, lv, hp, maxhp))
  end
  local key = read32(src) ~ read32(src + 4)
  local growth = SUBSTRUCT_ORDER[(read32(src) % 24) + 1][1] * 3
  local species = (read32(src + 0x20 + growth * 4) ~ key) & 0xFFFF
  carried_party_mon = {}
  for i = 0, PARTY_MON_SIZE - 1 do
    carried_party_mon[i] = read8(src + i)
  end
  emit(string.format("grab_party_mon: slot %d species %d lv=%d pid=%08X hp=%d/%d",
                     slot, species, lv, read32(src), hp, maxhp))
end

local function put_party_mon(slot_spec)
  if carried_party_mon == nil then
    error("put_party_mon: nothing carried (run grab_party_mon first)")
  end
  local slot = tonumber(slot_spec) or 0
  if slot < 0 or slot > 5 then error("put_party_mon: slot out of range") end
  local dst = PARTY_SLOT0 + slot * PARTY_MON_SIZE
  if read32(dst) ~= 0 then
    error(string.format("put_party_mon: slot %d is not empty (pid=%08X)",
                        slot, read32(dst)))
  end
  for i = 0, PARTY_MON_SIZE - 1 do
    emu:write8(dst + i, carried_party_mon[i])
  end
  emit(string.format("put_party_mon: slot %d pid=%08X lv=%d hp=%d/%d at %08X",
                     slot, read32(dst), read8(dst + 0x54), read16(dst + 0x56),
                     read16(dst + 0x58), dst))
end

local function stamp_warp(lineno, kname, frames, group, num, x, y)
  local k = key_of(lineno, kname)
  local n = tonumber(frames) or error("stamp_warp: frame count required")
  local g = tonumber(group) or error("stamp_warp: group required")
  local m = tonumber(num) or error("stamp_warp: num required")
  local wx = tonumber(x) or error("stamp_warp: x required")
  local wy = tonumber(y) or error("stamp_warp: y required")
  local before = string.format("%d/%d", read8(WARP_DESTINATION + 2), read8(WARP_DESTINATION))
  emu:addKey(k)
  for _ = 1, n do
    emu:runFrame()
    emu:write8(WARP_DESTINATION, g)
    emu:write8(WARP_DESTINATION + 1, m)
    emu:write8(WARP_DESTINATION + 2, 0xFF)   -- warpId -1: use the x/y below
    emu:write8(WARP_DESTINATION + 3, 0)
    emu:write16(WARP_DESTINATION + 4, wx)
    emu:write16(WARP_DESTINATION + 6, wy)
  end
  emu:clearKey(k)
  emit(string.format("stamp_warp %s x%d %d/%d->%d/%d at (%d,%d) prior warpId %s",
                     kname, n, g, m, wx, wy, wx, wy, before))
end

-- `waitanim <maxFrames>` / `animshots <count> <pathStem>`: where a move
-- animation *starts* and *stops* (M1015).  Every move scene before this one
-- spelled the start out as a per-move constant measured with a dev probe
-- (`stinger_probe.lua`'s `gAnimScriptActive` dump + a hand-run of the same
-- drive), which does not scale to a sweep over the whole early-game move list:
-- the offset moves with the move's *name* (the "used MOVE!" line types at four
-- frames a character) and with the move's own first commands.  The two
-- commands read exactly one global — `gAnimScriptActive` (EWRAM 0x02037EE1,
-- the flag M583 measured and `stinger_probe.lua` reads) — and otherwise only
-- run frames, so the frames still come from the savestate and real inputs.
--
-- `waitanim` advances frames until that flag is non-zero (stopping *on* the
-- animation's first active frame) and reports how many it took; when the cap
-- runs out it says so and the following `animshots` captures nothing, so one
-- run can cover a whole list of moves and a move that never animates (a miss,
-- a failed OHKO roll) is a logged row rather than a dead run.
--
-- `animshots` then writes one PNG per frame while the flag stays up — the
-- animation's own frame 0 at <stem>000.png — and stops on the frame the flag
-- drops, so the series is exactly the frames the animation was alive for and
-- the two sides' frame *counts* are comparable, not just their pixels.
local ANIM_SCRIPT_ACTIVE = 0x02037EE1
local anim_ready = false

local function waitanim(max_spec)
  local max = tonumber(max_spec) or error("waitanim: frame cap required")
  anim_ready = false
  for i = 1, max do
    emu:runFrame()
    if read8(ANIM_SCRIPT_ACTIVE) ~= 0 then
      anim_ready = true
      emit(string.format("waitanim: gAnimScriptActive up after %d frames", i))
      return
    end
  end
  emit(string.format("waitanim: TIMEOUT, gAnimScriptActive still 0 after %d frames",
                     max))
end

local function animshots(count_spec, stem)
  local count = tonumber(count_spec) or error("animshots: frame count required")
  local n = 0
  if not anim_ready then
    emit("animshots: skipped (no animation)")
    return
  end
  for k = 0, count - 1 do
    -- The frame just emulated is the one the buffer holds: `waitanim` stopped
    -- on the animation's first active frame, so PNG 0 is that frame.
    emu:screenshot(string.format("%s%03d.png", stem, k))
    n = k + 1
    emu:runFrame()
    if read8(ANIM_SCRIPT_ACTIVE) == 0 then break end
  end
  emit(string.format("animshots: %d frames to %s", n, stem))
end

-- `monsprites <count> <path>`: the same frames as `animshots` (it stops on the
-- frame `gAnimScriptActive` drops) but instead of a PNG it appends one TSV row
-- per *live* sprite per frame — `struct Sprite`'s x/y (+0x20/+0x22), x2/y2
-- (+0x24/+0x26, the field `AnimTask_ShakeMon`/`ShakeMon2` write),
-- `animCmdIndex` (+0x2B), `data[0..7]` (+0x2E, the whole `s16 data[8]` union
-- member M1032 reads `AnimSlidingKick`'s sine fields out of) and the
-- `inUse`/`invisible` bits (+0x3E).  M1017 needs it because the battler sprites' rows are the one
-- thing a screenshot cannot tell apart from a moved effect sprite: the ROM
-- writes the shake into `gSprites[..].x2` and the port renders its own
-- approximation, so the two sides' *numbers*, not just their pixels, have to
-- meet.
--
-- Two candidate bases are dumped: M855/M857 located the array at 0x02020284
-- (the tags of the sprites they followed), M997/M998 used 0x0202063C for the
-- field sprites.  The one that is really `gSprites` is the one whose rows
-- carry ROM pointers in their `anims`/`template` fields and whose rows *move*
-- with the shake; the other one is noise, and both are written out so the
-- choice is evidence and not a guess.
--
-- Row: `frame base slot x y x2 y2 inuse invisible animCmdIndex d0 d1 d2 d3
-- anims affine matrixNum pa pb pc pd d4 d5 d6 d7 subpriority oamPriority`
-- (`base` is the literal address, so one file can carry both; `anims` is the
-- sprite's animation-pointer field, which is a ROM address for the array that
-- really is `gSprites` and noise for the other one).  The last two columns are
-- the keys `SortSprites` ranks by (M1040): `subpriority` (+0x43) and
-- `oam.priority` (bits 10..11 of the halfword at +0x04).
--
-- The `affine` + `matrixNum` + `pa`..`pd` six columns are the sprite's own
-- OAM rotate/scale state (M1029):
-- `affine` is `oam.affineMode` (+0x00 bits 8..9 — 3 is `ST_OAM_AFFINE_DOUBLE`,
-- which is what `PrepareBattlerSpriteForRotScale` sets on a battler) and
-- `matrixNum` (+0x00 bits 25..29) the matrix the BIOS wrote for it, then that
-- matrix's own four 8.8 entries read out of the OAM's parameter area
-- (`CopyMatricesToOamBuffer`, src/sprite.c:462-472: matrix n's PA..PD sit in
-- the 4th halfword of OAM entries 4n..4n+3, i.e. OAM 0x07000000 + 32n + 6 +
-- 8k).  Those four numbers are the hardware's own rotation/scale — the one
-- thing a `SetSpriteRotScale` call leaves behind — so a port that claims to
-- draw a tilt can be held to them, and they read as zeros while the sprite
-- carries no matrix at all.
local OAM_BASE = 0x07000000
local SPRITE_BASES = { 0x02020284, 0x0202063C }
local SPRITE_SIZE = 0x44
local monsprites_files = {}

local function monprobe_emit(f, frame, base)
  for slot = 0, 63 do
    local s = base + slot * SPRITE_SIZE
    local flags = read16(s + 0x3E)
    if (flags & 1) == 1 then
      -- The OAM rotate/scale half (see the header comment): the mode and the
      -- matrix the BIOS left, read where the game itself copies them.
      local oam0 = read32(s + 0x00)
      local affine = (oam0 >> 8) & 3
      local mnum = (oam0 >> 25) & 0x1F
      local pa, pb, pc, pd = 0, 0, 0, 0
      if affine ~= 0 then
        local o = OAM_BASE + mnum * 0x20
        pa = s16(read16(o + 6))
        pb = s16(read16(o + 14))
        pc = s16(read16(o + 22))
        pd = s16(read16(o + 30))
      end
      f:write(string.format(
        "%d\t%08X\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%08X" ..
        "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n",
        frame, base, slot, s16(read16(s + 0x20)), s16(read16(s + 0x22)),
        s16(read16(s + 0x24)), s16(read16(s + 0x26)), flags & 1,
        (flags >> 2) & 1, read8(s + 0x2B), s16(read16(s + 0x2E)),
        s16(read16(s + 0x30)), s16(read16(s + 0x32)), s16(read16(s + 0x34)),
        read32(s + 0x08), affine, mnum, pa, pb, pc, pd,
        s16(read16(s + 0x36)), s16(read16(s + 0x38)), s16(read16(s + 0x3A)),
        s16(read16(s + 0x3C)),
        -- M1040: the two fields `SortSprites` ranks the object layer by —
        -- `subpriority` (+0x43) and `oam.priority` (bits 10..11 of the OAM's
        -- own tile/priority halfword at +0x04).
        read8(s + 0x43), (read16(s + 0x04) >> 10) & 3))
    end
  end
end

local function monsprites(count_spec, path)
  local count = tonumber(count_spec) or error("monsprites: frame count required")
  if not anim_ready then
    emit("monsprites: skipped (no animation)")
    return
  end
  local h = monsprites_files[path]
  if h == nil then
    h = assert(io.open(path, "w"))
    h:write("# frame\tbase\tslot\tx\ty\tx2\ty2\tinuse\tinvisible" ..
            "\tanimCmdIndex\td0\td1\td2\td3\tanims" ..
            "\taffine\tmatrixNum\tpa\tpb\tpc\tpd\td4\td5\td6\td7" ..
            "\tsubpriority\toamPriority\n")
    monsprites_files[path] = h
  end
  local n = 0
  for k = 0, count - 1 do
    for _, base in ipairs(SPRITE_BASES) do
      monprobe_emit(h, k, base)
    end
    h:flush()
    n = k + 1
    emu:runFrame()
    if read8(ANIM_SCRIPT_ACTIVE) == 0 then break end
  end
  emit(string.format("monsprites: %d frames to %s", n, path))
end

-- `endgates`: Cmd_end's four gates, frame by frame (M1023).  See the header
-- comment; the counters next to `gAnimScriptActive` are the *candidates* the
-- delta file and the port's own model confirm.
local GATE_ACTIVE = 0x02037EE1
local GATE_VTC = 0x02037EE2
local GATE_STC = 0x02037EE3
local GATE_EWRAM_BASE, GATE_EWRAM_LEN = 0x02037E00, 0x200
local GATE_IWRAM_BASE, GATE_IWRAM_LEN = 0x03000000, 0x8000
local GATE_TASK_SIZE, GATE_NUM_TASKS = 0x28, 16

-- Sixteen 0x28-byte records: a ROM callback at +0 and a 0/1 byte at +4.
local function find_tasks()
  for o = 0, GATE_IWRAM_LEN - GATE_TASK_SIZE * GATE_NUM_TASKS, 4 do
    local ok = true
    for i = 0, GATE_NUM_TASKS - 1 do
      local p = GATE_IWRAM_BASE + o + i * GATE_TASK_SIZE
      local fn = read32(p)
      local act = read8(p + 4)
      if not ((fn >= 0x08000000 and fn < 0x0A000000) and (act == 0 or act == 1)) then
        ok = false
        break
      end
    end
    if ok then return GATE_IWRAM_BASE + o end
  end
  return nil
end

-- Every `struct MusicPlayerInfo` carries `ident` (m4a.c sets it to
-- ID_NUMBER = 0x68736D53 while it is idle; m4a_internal.h:8).  Scanning IWRAM
-- for that word *finds* the four `gMPlayTable` players (and m4a's own
-- `gSoundInfo.ident` / cry players) instead of trusting a link-time guess:
-- `status` — what `IsSEPlaying()` reads — sits at a fixed offset from it.
local function find_players()
  local out = {}
  for a = GATE_IWRAM_BASE, GATE_IWRAM_BASE + GATE_IWRAM_LEN - 4, 4 do
    if read32(a) == 0x68736D53 then out[#out + 1] = a end
  end
  return out
end

local function snap(base, len)
  local t = {}
  for i = 0, len // 4 - 1 do t[i] = read32(base + i * 4) end
  return t
end

local function delta_emit(h, frame, tag, base, old, new)
  for i, v in pairs(new) do
    local o = old[i]
    if v ~= o then
      for b = 0, 3 do
        local ob = (o >> (b * 8)) & 0xFF
        local nb = (v >> (b * 8)) & 0xFF
        if ob ~= nb then
          h:write(string.format("%d\t%s\t%08X\t%02X\t%02X\n",
                                frame, tag, base + i * 4 + b, ob, nb))
        end
      end
    end
  end
end

local function endgates(count_spec, stem, watches)
  local count = tonumber(count_spec) or error("endgates: frame count required")
  if not anim_ready then
    emit("endgates: skipped (no animation)")
    return
  end
  local watch = {}
  for i = 1, #(watches or {}) do
    watch[i] = tonumber(watches[i]:gsub("^0[xX]", ""), 16)
      or error("endgates: bad watch address " .. tostring(watches[i]))
  end
  local gh = assert(io.open(stem .. ".gates.tsv", "w"))
  local header = { "frame", "active", "vtc", "stc" }
  for i = 1, #watch do header[#header + 1] = string.format("%08X", watch[i]) end
  gh:write("# " .. table.concat(header, "\t") .. "\n")
  local th = assert(io.open(stem .. ".tasks.tsv", "w"))
  th:write("# frame\tslot\tfunc\tprio\td0\td1\td2\td3\td4\td5\td6\td7\n")
  local dh = assert(io.open(stem .. ".delta.tsv", "w"))
  dh:write("# frame\twindow\taddr\told\tnew\n")
  local tasks = find_tasks()
  emit(string.format("endgates: gTasks = %s", tasks and string.format("%08X", tasks) or "NOT FOUND"))
  local idents = find_players()
  local names = {}
  for i = 1, #idents do names[i] = string.format("%08X", idents[i]) end
  emit("endgates: ident(ID_NUMBER) at " .. table.concat(names, " "))
  local prev_e = snap(GATE_EWRAM_BASE, GATE_EWRAM_LEN)
  local prev_i = snap(GATE_IWRAM_BASE, GATE_IWRAM_LEN)
  local n = 0
  for k = 0, count - 1 do
    local row = { k, read8(GATE_ACTIVE), read8(GATE_VTC), read8(GATE_STC) }
    for i = 1, #watch do row[#row + 1] = string.format("%08X", read32(watch[i])) end
    gh:write(table.concat(row, "\t") .. "\n")
    if tasks then
      for slot = 0, GATE_NUM_TASKS - 1 do
        local p = tasks + slot * GATE_TASK_SIZE
        if read8(p + 4) == 1 then
          local d = {}
          for j = 0, 7 do d[j] = s16(read16(p + 8 + j * 2)) end
          th:write(string.format("%d\t%d\t%08X\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n",
                                 k, slot, read32(p), read8(p + 7),
                                 d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]))
        end
      end
    end
    local cur_e = snap(GATE_EWRAM_BASE, GATE_EWRAM_LEN)
    local cur_i = snap(GATE_IWRAM_BASE, GATE_IWRAM_LEN)
    delta_emit(dh, k, "ewram", GATE_EWRAM_BASE, prev_e, cur_e)
    delta_emit(dh, k, "iwram", GATE_IWRAM_BASE, prev_i, cur_i)
    prev_e, prev_i = cur_e, cur_i
    gh:flush(); th:flush(); dh:flush()
    n = k + 1
    emu:runFrame()
    if read8(ANIM_SCRIPT_ACTIVE) == 0 then break end
  end
  gh:close(); th:close(); dh:close()
  emit(string.format("endgates: %d frames to %s", n, stem))
end

-- `bgscroll <count> <path>` (M1034): the same frames as `animshots`/
-- `monsprites`, one TSV row per frame of the battle's BG3 scroll globals —
-- `gBattle_BG3_X`/`_Y`, the pair `VBlankCB_Battle` copies into
-- `REG_BG3HOFS`/`REG_BG3VOFS` every VBlank (battle_main.c:1658-1659; both are
-- `EWRAM_DATA u16` at :117-118).  The *terrain* shake
-- (`AnimTask_ShakeBattleTerrain`) moves no sprite at all: its whole effect is
-- these two registers, and a screenshot alone cannot say which axis moved or
-- by how much.
--
-- The registers themselves are **write-only**: reading 0x0400001C/0x0400001E
-- through mGBA returns open-bus noise (measured — both halves come back
-- identical and random), so the two globals are read instead.  Their address
-- was found by dumping EWRAM once per frame and keeping the only adjacent
-- `u16` pair that holds `-2` on exactly the frames the field is visibly
-- shifted (`±2` on the horizontal group's): 0x02022980 / 0x02022982.  The
-- first one's `-2/+2` alternation over frames 7-24 is the 18 frames the sweep
-- measures at 0 px, which is what pins the pair.
--
-- Row: `frame bg3_x bg3_y` — the globals as signed 16-bit values, i.e. the
-- numbers the port's `terrain_x()`/`terrain_y()` compare against.  A negative
-- scroll is the map wrapping *up*: `gBattle_BG3_Y = -2` on a 32-tile (256-px)
-- map shows the map's own row 254 at the top of the screen.
local BG3_X_ADDR = 0x02022980
local BG3_Y_ADDR = 0x02022982
local function bgscroll(count_spec, path)
  local count = tonumber(count_spec) or error("bgscroll: frame count required")
  if not anim_ready then
    emit("bgscroll: skipped (no animation)")
    return
  end
  local function u16(a) return read8(a) | (read8(a + 1) << 8) end
  local h = assert(io.open(path, "w"))
  h:write("# frame\tbg3_x\tbg3_y\n")
  local n = 0
  for k = 0, count - 1 do
    h:write(string.format("%d\t%d\t%d\n", k, s16(u16(BG3_X_ADDR)),
                          s16(u16(BG3_Y_ADDR))))
    h:flush()
    n = k + 1
    emu:runFrame()
    if read8(ANIM_SCRIPT_ACTIVE) == 0 then break end
  end
  h:close()
  emit(string.format("bgscroll: %d frames to %s", n, path))
end

local f = assert(io.open(script_path, "r"))
local lineno = 0
for line in f:lines() do
  lineno = lineno + 1
  local trimmed = line:match("^%s*(.-)%s*$")
  if trimmed ~= "" and not trimmed:find("^#") then
    local parts = {}
    for w in trimmed:gmatch("%S+") do parts[#parts + 1] = w end
    local cmd, a, b = parts[1]:lower(), parts[2], parts[3]
    if cmd == "tap" then
      local k = key_of(lineno, a)
      emu:addKey(k); emu:runFrame()
      emu:clearKey(k); emu:runFrame()
      emit(trimmed)
    elseif cmd == "press" then
      emu:addKey(key_of(lineno, a))
      emit(trimmed)
    elseif cmd == "release" then
      emu:clearKey(key_of(lineno, a))
      emit(trimmed)
    elseif cmd == "hold" then
      local k = key_of(lineno, a)
      emu:addKey(k)
      run_frames(tonumber(b) or error("hold N missing"))
      emu:clearKey(k)
      emit(trimmed)
    elseif cmd == "wait" then
      run_frames(tonumber(a) or error("wait N missing"))
      emit(trimmed)
    elseif cmd == "shot" then
      run_frames(1)
      -- mGBA 0.10 emu:screenshot returns a truthy-falsy value that is not
      -- reliably true even on success; the file landing is the real check
      -- and the Python side verifies it.
      emu:screenshot(a)
      emit(trimmed)
    elseif cmd == "save" then
      emu:saveStateFile(a)
      emit(trimmed)
    elseif cmd == "load" then
      emu:loadStateFile(a)
      emit(trimmed)
    elseif cmd == "bag_item" then
      bag_item(a, b)
    elseif cmd == "set_hp" then
      set_hp(a, b)
    elseif cmd == "party_copy" then
      party_copy()
    elseif cmd == "grab_box_mon" then
      grab_box_mon(a)
    elseif cmd == "put_box_mon" then
      put_box_mon(a, b)
    elseif cmd == "grab_party_mon" then
      grab_party_mon(a)
    elseif cmd == "put_party_mon" then
      put_party_mon(a)
    elseif cmd == "set_move" then
      set_move(a, b, parts[4], parts[5])
    elseif cmd == "set_level" then
      set_level(a, b, parts[4])
    elseif cmd == "set_dex" then
      set_dex({ table.unpack(parts, 2) })
    elseif cmd == "stamp_warp" then
      stamp_warp(lineno, a, b, parts[4], parts[5], parts[6], parts[7])
    elseif cmd == "waitanim" then
      waitanim(a)
    elseif cmd == "animshots" then
      animshots(a, b)
    elseif cmd == "monsprites" then
      monsprites(a, b)
    elseif cmd == "endgates" then
      endgates(a, b, { table.unpack(parts, 4) })
    elseif cmd == "bgscroll" then
      bgscroll(a, b)
    else
      error(string.format("visual.lua script line %d: unknown command %s", lineno, tostring(cmd)))
    end
  end
end
f:close()
out:close()
print("visual.lua: script finished -> " .. out_path)
