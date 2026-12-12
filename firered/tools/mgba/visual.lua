-- visual.lua — ROM-side screenshot driver for the visual oracle (M358).
--
-- Drives input and captures the original framebuffer from a named savestate.
-- Optional BPRE v1.0 probes also read display clocks, task records and sprite
-- tables to locate timing and rendering differences.
--
-- Setup command `bag_item <itemId> <qty>`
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
-- `set_status <slot> <bits>` sets its major status. `check_party <slot> <hp>
-- <bits>` verifies both values without advancing a frame. `set_var <id> <value>`
-- sets a saved field script variable, such as the Viridian clerk's Parcel state.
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

-- AgbMain advances this clock after CB1/CB2, independently of VBlankIntr.
local function play_ticks()
  local sb2 = read32(0x0300500C)
  if sb2 < 0x02000000 or sb2 >= 0x02040000 - 0x13 then return -1 end
  return ((read16(sb2 + 0xE) * 60 + read8(sb2 + 0x10)) * 60
          + read8(sb2 + 0x11)) * 60 + read8(sb2 + 0x12)
end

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
-- struct Pokemon.status follows the 0x50-byte BoxPokemon in the live party.
local function set_status(slot, value)
  local s, bits = tonumber(slot), tonumber(value)
  assert(s and s >= 0 and s < 6 and bits and bits >= 0 and bits <= 255, "invalid party status")
  local address = PARTY_SLOT0 + s * 0x64 + 0x50
  emu:write32(address, bits)
  assert(read32(address) == bits, "party status readback failed")
end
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
local function friendship_field(slot)
  local base = PARTY_SLOT0 + slot * 0x64
  local personality = read32(base)
  local growth = SUBSTRUCT_ORDER[personality % 24 + 1][1]
  local address = base + 0x20 + growth * 12 + 9
  local key = ((personality ~ read32(base + 4)) >> 8) & 0xFF
  return read8(address) ~ key, address, key, base + 0x1C
end

local function set_friendship(slot, value)
  local before, address, key, checksum = friendship_field(assert(tonumber(slot)))
  local v = assert(tonumber(value))
  assert(v >= 0 and v <= 255)
  emu:write8(address, v ~ key)
  -- Friendship is the high byte of the ppBonuses/friendship checksum halfword.
  emu:write16(checksum, (read16(checksum) + ((v - before) << 8)) & 0xFFFF)
end

local function party_species(slot)
  local base = PARTY_SLOT0 + slot * 0x64
  local personality = read32(base)
  local address = base + 0x20 + SUBSTRUCT_ORDER[personality % 24 + 1][1] * 12
  local key = (personality ~ read32(base + 4)) & 0xFFFF
  return read16(address) ~ key, address, key, base
end

local function party_held_item(slot)
  local _, growth, _, base = party_species(slot)
  local key = ((read32(base) ~ read32(base + 4)) >> 16) & 0xFFFF
  return read16(growth + 2) ~ key, growth + 2, key, base + 0x1C
end

-- The setup drive keeps the starter's personality and supplies the trader's
-- requested species. The saved scene then runs the ordinary in-game exchange.
local function set_trade_offer(species, nickname)
  local before, address, key, base = party_species(0)
  assert(before == 4 and species > 0 and species <= 151, "expected lab starter for trade fixture")
  local name, gender = nickname:match("^([A-Z]+)_([MF])$")
  name = name or nickname
  assert(name:match("^[A-Z]+$") and #name + (gender and 1 or 0) <= 10)
  emu:write16(address, species ~ key)
  emu:write16(base + 0x1C, (read16(base + 0x1C) + species - before) & 0xFFFF)
  for i = 1, 10 do
    local letter = name:byte(i)
    local char = letter and (0xBB + letter - 65) or 0xFF
    if gender and i == #name + 1 then char = gender == "M" and 0xB5 or 0xB6 end
    emu:write8(base + 7 + i, char)
  end
  assert(party_species(0) == species)
end

local function capture_trade(offered, received, dir, opening_frames, confirm_wait, post_return_frames)
  post_return_frames = post_return_frames or 0
  assert(party_species(0) == offered)
  local field_cb2 = read32(0x030030F4)
  local personality = read32(PARTY_SLOT0)
  local file = assert(io.open(dir .. "/trade.tsv", "w"))
  file:write("vblank\tstate\ttimer\tspecies\tinput\tcallback2\tcable\tmon_x\tmon_y\tplay_ticks\n")
  local sounds = assert(io.open(dir .. "/sound.tsv", "w"))
  sounds:write("frame\tplayer\tsong\n")
  local se_headers, last_player = {}, {}
  for id = 1, 346 do
    local entry = 0x084A32CC + 8 * id -- BPRE gSongTable
    if read16(entry + 4) ~= 0 then se_headers[read32(entry)] = id end
  end
  local function capture_sound(frame)
    for index, player in ipairs({0x03007340, 0x03007380, 0x030073D0}) do
      local header, status, clock = read32(player), read32(player+4), read32(player+12)
      local prior = last_player[index]
      -- MPlayStart installs the header and zeroes clock/status immediately.
      -- Waiting for TRACK status would report the next SoundMain instead.
      if frame > 0 and se_headers[header] and prior and (header ~= prior[1] or clock < prior[2]) then
        sounds:write(string.format("%d\t%d\t%d\n", frame, index, se_headers[header]))
      end
      last_player[index] = {header, clock, status}
    end
  end
  local video = assert(io.open(dir .. "/video.tsv", "w"))
  video:write("frame\tplay_ticks\tstate\tdispcnt\tbg1y\tbg2x\tbg2y\tzoom\tbg2pa\tbg2pc\tbg2refx\tbg2refy\tbldcnt\tbldalpha\tbg2cnt\tbg2texX\tbg2srcX\tbg2texY\tbg2srcY\tpal0\tpal33\tpal37\tpal48\twin0h")
  for _, name in ipairs({"outgoing", "incoming", "release", "bounce", "link1", "link2"}) do
    for _, field in ipairs({"slot", "callback", "x", "y", "matrix", "invisible", "d0", "d1", "d2", "tile", "palette", "pa", "pd", "color1", "color4"}) do
      video:write("\t", name, "_", field)
    end
  end
  video:write("\n")
  local owner, previous, confirming, first, committed, scene_cb2
  for i = 0, 5999 + confirm_wait do
    local key = "-"
    if not owner and i % 32 < 2 then key = "A" end
    if confirming then
      local age = i - confirming
      if age == 2 then key = "B" elseif age == 5 + confirm_wait then key = "A" end
    end
    emu:clearKey(KEYS.A)
    emu:clearKey(KEYS.B)
    if key ~= "-" then emu:addKey(KEYS[key]) end
    emu:runFrame()
    if not owner then
      -- BPRE v1.0 sTradeAnim. Validate the initialized heap object before following it.
      local at = read32(0x02031DAC)
      if at >= 0x02000000 and at < 0x0203FEF0 and read32(at + 0x68) == personality
          and read16(at + 0xF0) == offered and read16(at + 0xF2) == received
          and read16(at + 0xD4) == 64 and read16(at + 0xD6) == 64
          and read8(at + 0xEE) == 0 and read16(at + 0x94) == 0 then
        owner = at
      end
    end
    if owner then
      local cb = read32(0x030030F4)
      if committed and cb ~= scene_cb2 then
        -- The cleanup callback frees the heap object during field reload.
        file:write(string.format("%u\t-1\t0\t%u\t%s\t%08X\t-1\t0\t0\t%d\n",
          read32(0x03003114), party_species(0), key, cb, play_ticks()))
        if cb == field_cb2 then
          if post_return_frames > 0 then
            local post = assert(io.open(dir .. "/post_return.tsv", "w"))
            post:write("post\tvblank\tplay_ticks\tnew_keys\trng\n")
            emu:screenshot(string.format("%s/post_%04d.png", dir, 0))
            post:write(string.format("0\t%u\t%d\t%u\t%u\n", read32(0x03003114), play_ticks(), read16(0x0300311E), read32(0x03005000)))
            for k = 1, post_return_frames - 1 do
              emu:clearKey(KEYS.A)
              emu:clearKey(KEYS.B)
              if k == 110 then emu:addKey(KEYS.A) end
              emu:runFrame()
              emu:screenshot(string.format("%s/post_%04d.png", dir, k))
              post:write(string.format("%d\t%u\t%d\t%u\t%u\n", k, read32(0x03003114), play_ticks(), read16(0x0300311E), read32(0x03005000)))
            end
            emu:clearKey(KEYS.A)
            post:close()
          end
          sounds:close(); video:close(); file:close(); return
        end
      else
        local state = read16(owner + 0x94)
        if state == 1 and not first then first, scene_cb2 = i, cb end
        if first then
          capture_sound(i-first)
          local species = party_species(0)
          if species == received then committed = true end
          local sprite = 0x0202063C + read8(owner + 0x8E) * 0x44
          local mx = read16(sprite + 0x20) + read16(sprite + 0x24)
          local my = read16(sprite + 0x22) + read16(sprite + 0x26)
          file:write(string.format("%u\t%u\t%u\t%u\t%s\t%08X\t%u\t%d\t%d\t%d\n",
            read32(0x03003114), state, read32(owner + 0x64), species, key, cb,
            read8(owner + 0x108), ((mx + 0x8000) & 0xFFFF) - 0x8000,
            ((my + 0x8000) & 0xFFFF) - 0x8000, play_ticks()))
          video:write(table.concat({i-first, play_ticks(), state, read16(0x04000000), s16(read16(owner+0xE0)),
            s16(read16(owner+0xE6)), s16(read16(owner+0xE4)), read16(owner+0xEA), s16(read16(0x03000020)),
            s16(read16(0x03000024)), read32(0x03000028), read32(0x0300002C), read16(0x03000050), read16(0x03000052),
            read16(0x0300000C), read16(owner+0xD4), read16(owner+0xDC), read16(owner+0xD6), read16(owner+0xDE),
            read16(0x05000000), read16(0x05000042), read16(0x0500004A), read16(0x05000060), read16(0x03000040)}, "\t"))
          for _, offset in ipairs({0x8E, 0x8F, 0xD2, 0xD3, 0x90, 0x91}) do
            local slot = read8(owner + offset)
            local s = 0x0202063C + slot * 0x44
            local attr2 = read16(s + 4)
            local matrix = 0x02021BCC + 8*((read16(s + 2)>>9)&31)
            local pal = 0x05000200 + (attr2>>12)*32
            video:write("\t", table.concat({slot, string.format("%08X", read32(s+0x1C)), s16((read16(s+0x20)+read16(s+0x24))&0xFFFF),
              s16((read16(s+0x22)+read16(s+0x26))&0xFFFF), (read16(s+2)>>9)&31, (read8(s+0x3E)>>2)&1,
              s16(read16(s+0x2E)), s16(read16(s+0x30)), s16(read16(s+0x32)), attr2&1023, attr2>>12, s16(read16(matrix)), s16(read16(matrix+6)), read16(pal+2), read16(pal+8)}, "\t"))
          end
          video:write("\n")
          if state == 71 and not confirming then confirming = i end
          if (state ~= previous and not committed) or i - first < opening_frames then
            emu:screenshot(string.format("%s/%04d.png", dir, i-first))
          end
          previous = state
        end
      end
    end
  end
  file:close()
  video:close()
  sounds:close()
  error("NPC trade did not reach confirmation, swap, and field return")
end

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

local function check_lab_reserve(move, pp)
  local species, _, _, base = party_species(1)
  assert(read8(0x02024029) == 2 and species == 4 and read8(base + 0x54) == 5 and read16(base + 0x56) == 20,
    "expected a healthy level 5 Charmander in party slot 1")
  local pid = read32(base)
  local attacks = base + 0x20 + SUBSTRUCT_ORDER[pid % 24 + 1][2] * 12
  local key = pid ~ read32(base + 4)
  assert((read32(attacks) ~ key) == move and (read32(attacks + 4) ~ key) == 0
    and (read32(attacks + 8) ~ key) == pp, "reserve moves or PP differ at move selection")
end

local function set_lab_starter_female()
  assert(party_species(0) == 4)
  local old, ot = read32(PARTY_SLOT0), read32(PARTY_SLOT0 + 4)
  local function shiny(pid)
    local key = pid ~ ot
    return ((key ~ (key >> 16)) & 0xFFFF) < 8
  end
  -- A multiple of 600 preserves nature, ability slot and BoxMon substruct order.
  local step = old > 0xFFFF0000 and -600 or 600
  for i = 0, 63 do
    local pid = old + step * i
    if (pid & 0xFF) < 31 and shiny(pid) == shiny(old) then
      for offset = 0x20, 0x4C, 4 do
        local address = PARTY_SLOT0 + offset
        emu:write32(address, read32(address) ~ old ~ pid)
      end
      emu:write32(PARTY_SLOT0, pid)
      return
    end
  end
  error("could not preserve starter attributes for the female fixture")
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

local last_warp_field_cb2 = nil

local function stamp_warp(lineno, kname, frames, group, num, x, y)
  local k = key_of(lineno, kname)
  local n = tonumber(frames) or error("stamp_warp: frame count required")
  local g = tonumber(group) or error("stamp_warp: group required")
  local m = tonumber(num) or error("stamp_warp: num required")
  local wx = tonumber(x) or error("stamp_warp: x required")
  local wy = tonumber(y) or error("stamp_warp: y required")
  last_warp_field_cb2 = read32(0x030030F4)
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

local function wait_warp_settle(group_spec, num_spec)
  local g = assert(tonumber(group_spec), "wait_warp_settle: group required")
  local m = assert(tonumber(num_spec), "wait_warp_settle: num required")
  local field_cb2 = assert(last_warp_field_cb2, "wait_warp_settle: run stamp_warp first")
  for step = 1, 300 do
    emu:runFrame()
    local sb1 = read32(0x03005008)
    if sb1 >= 0x02000000 and sb1 < 0x02040000
        and read8(sb1 + 4) == g and read8(sb1 + 5) == m
        and read32(0x030030F4) == field_cb2
        and (read8(0x02037AB8 + 7) & 0x80) == 0 then
      -- Advance 2 frames so Task_ExitNonDoor state 3 unlocks field controls.
      emu:runFrame()
      emu:runFrame()
      emit(string.format("wait_warp_settle: settled %d/%d in %d frames", g, m, step + 2))
      return
    end
  end
  error(string.format("wait_warp_settle: warp to %d/%d did not settle within 300 frames", g, m))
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

-- Retail BPRE v1.0 sAnimMoveIndex and gBattleAnimAttacker. General/status
-- animations may also raise the active flag while the chosen move is waiting.
local ANIM_MOVE, ANIM_ATTACKER = 0x02037F18, 0x02037F1A
local capture_move, capture_attacker
local setup_enemy_move

-- Play an entire first turn using slot 2, then leave the next FIGHT menu on slot 1.
-- The input handlers are native Thumb pointers in gBattlerControllerFuncs[0].
local function prepare_battle_turn(move, prefix, watch_items)
  local controller, action, moves = 0x03004FE0, 0x080E763D, 0x080E7989
  local mon, cursor = 0x02023BE4, 0x02023FFC
  local function press(key)
    emu:addKey(KEYS[key]); emu:runFrame(); emu:clearKey(KEYS[key]); emu:runFrame()
  end
  local function wait_for(handler)
    for i=1,180 do
      if read32(controller) == handler then return end
      emu:runFrame()
    end
    error(string.format("expected input handler %08X, found %08X",handler,read32(controller)))
  end
  wait_for(moves)
  assert(read8(cursor)==0 and read16(mon+0x0E)==move, "setup move must be in slot 2")
  local previous_pp = read8(mon+0x25)
  press("RIGHT"); assert(read8(cursor)==1, "failed to select the setup move")
  press("A")
  local used, enemy = false, 0
  for i=1,3200 do
    if read8(ANIM_SCRIPT_ACTIVE)~=0 then
      if read8(ANIM_ATTACKER)==0 and read16(ANIM_MOVE)==move then used = true end
      if read8(ANIM_ATTACKER)==1 then enemy = read16(ANIM_MOVE) end
    end
    if used and read32(controller)==action then break end
    if i%24==1 then emu:addKey(KEYS.A) else emu:clearKey(KEYS.A) end
    emu:runFrame()
  end
  emu:clearKey(KEYS.A); emu:runFrame()
  assert(used and read32(controller)==action and read8(0x02023FF8)==0, "setup turn failed to reach FIGHT")
  press("A"); wait_for(moves)
  assert(read8(cursor)==1 and read8(mon+0x25)==previous_pp-1, "setup PP or menu cursor mismatch")
  press("LEFT"); assert(read8(cursor)==0, "failed to select the measured move")
  local f = assert(io.open(prefix .. read16(mon+0x0C) .. ".turn.tsv","w"))
  f:write("move\tsetup_move\tsetup_pp_before\tsetup_pp_after\tplayer_hp\tenemy_hp\tenemy_animation\tstockpile\tplayer_status\tenemy_status")
  local values = {read16(mon+0x0C),move,previous_pp,read8(mon+0x25),read16(mon+0x28),
    read16(mon+0x58+0x28),enemy,read8(0x02023E0C+9),read32(mon+0x4C),read32(mon+0x58+0x4C)}
  if watch_items then
    f:write("\tplayer_item\tenemy_item")
    values[#values+1] = read16(mon+0x2E)
    values[#values+1] = read16(mon+0x58+0x2E)
  end
  f:write("\n", table.concat(values, "\t"), "\n")
  f:close()
  setup_enemy_move = enemy
end
local function same_animation()
  return anim_ready and read8(ANIM_SCRIPT_ACTIVE) ~= 0 and
         read16(ANIM_MOVE) == capture_move and read8(ANIM_ATTACKER) == capture_attacker
end

local function record_capture(path, n)
  local status = not anim_ready and "missing" or (same_animation() and "capped" or "complete")
  local file = assert(io.open(path, "w"))
  file:write("move_id\tattacker\tframes\tstatus\n",
             string.format("%d\t%d\t%d\t%s\n", capture_move or -1, capture_attacker or -1, n, status))
  file:close()
  return status
end

local held_snapshot
local function waitanim(max_spec, move_spec, retaliation_path)
  local max = assert(tonumber(max_spec))
  local held_path = held_snapshot
  held_snapshot = nil
  local expected = tonumber(move_spec)
  if move_spec == "lastfoe" then
    assert(setup_enemy_move and setup_enemy_move > 0, "Mirror Move requires an observed opposing move")
    expected = setup_enemy_move
  end
  anim_ready, capture_move, capture_attacker = false, nil, nil
  local hp_before = retaliation_path and read16(0x02023BE4 + 0x28)
  local enemy_move = 0
  for i = 1, max do
    emu:runFrame()
    if retaliation_path and read8(ANIM_SCRIPT_ACTIVE) ~= 0 and read8(ANIM_ATTACKER) == 1 then
      enemy_move = read16(ANIM_MOVE)
    end
    if read8(ANIM_SCRIPT_ACTIVE) ~= 0 and
       (not expected or (read16(ANIM_MOVE) == expected and read8(ANIM_ATTACKER) == 0)) then
      anim_ready = true
      capture_move, capture_attacker = read16(ANIM_MOVE), read8(ANIM_ATTACKER)
      if retaliation_path then
        local reply = assert(io.open(retaliation_path, "w"))
        reply:write("player_hp_before\tplayer_hp\tenemy_hp\tenemy_move\n", hp_before, "\t",
          read16(0x02023BE4 + 0x28), "\t", read16(0x02023BE4 + 0x58 + 0x28), "\t", enemy_move, "\n")
        reply:close()
      end
      if held_path then
        local file = assert(io.open(held_path, "w"))
        file:write("player_item\tenemy_item\n", read16(0x02023BE4+0x2E), "\t", read16(0x02023BE4+0x58+0x2E), "\n")
        file:close()
      end
      emit(string.format("waitanim: move %d attacker %d after %d frames",
                         read16(ANIM_MOVE), read8(ANIM_ATTACKER), i))
      return
    end
  end
  emit(string.format("waitanim: TIMEOUT move %s after %d frames", tostring(expected), max))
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
    record_capture(path .. ".capture.tsv", 0)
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
    if not same_animation() then break end
  end
  record_capture(path .. ".capture.tsv", n)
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

-- Task_MapNamePopup is priority 90. Identify its callback in the known
-- held-window state before observing it at the map connection.
local popup_tasks, popup_callback
local function identify_popup()
  popup_tasks = assert(find_tasks(), "gTasks not found")
  popup_callback = nil
  for slot = 0, GATE_NUM_TASKS - 1 do
    local p = popup_tasks + slot * GATE_TASK_SIZE
    if read8(p + 4) == 1 and read8(p + 7) == 90 then
      assert(not popup_callback, "multiple priority-90 tasks")
      popup_callback = read32(p)
    end
  end
  assert(popup_callback, "load the held map_banner state before identifying the popup")
end

local function active_popup()
  for slot = 0, GATE_NUM_TASKS - 1 do
    local p = popup_tasks + slot * GATE_TASK_SIZE
    if read8(p + 4) == 1 and read32(p) == popup_callback then return p end
  end
end

local function capture_popup(mode, dir)
  assert(popup_callback and (mode == "natural" or mode == "start" or mode == "reverse" or mode == "door" or mode == "continue"))
  local key = mode == "continue" and KEYS.A or KEYS.DOWN
  local entry
  if mode == "continue" then
    entry = assert(io.open(dir .. "/entry.tsv", "w"))
    entry:write("vblank\tcallback2\tstate\tkeys\n")
  end
  emu:addKey(key)
  for i = 1, 91 do
    if entry then
      entry:write(string.format("%d\t%08X\t%d\t%d\n", read32(0x03003114),
        read32(0x030030F4), read8(0x03003528), read16(0x0300311E)))
    end
    if active_popup() then break end
    if i == 91 then break end
    if mode == "continue" and i == 3 then emu:clearKey(key) end
    emu:runFrame()
  end
  if entry then entry:close() end
  emu:clearKey(key)
  assert(active_popup(), "no popup after the field input")
  local file = assert(io.open(dir .. "/task.tsv", "w"))
  file:write("frame\tphase\thold\tposition\treshow\tvblank\n")
  for frame = 0, 300 do
    local p = active_popup()
    file:write(string.format("%d\t%d\t%d\t%d\t%d\t%d\n", frame,
      p and read16(p + 8) or -1, p and read16(p + 10) or 0,
      p and s16(read16(p + 12)) or 0, p and read16(p + 14) or 0,
      read32(0x03003114))) -- gMain.vblankCounter2, BPRE v1.0
    emu:screenshot(string.format("%s/%03d.png", dir, frame))
    if not p then file:close(); return end
    if mode == "start" and frame == 36 then emu:addKey(KEYS.START) end
    if mode == "start" and frame == 37 then emu:clearKey(KEYS.START) end
    if mode == "reverse" and frame == 36 then emu:addKey(KEYS.UP) end
    if mode == "reverse" and frame == 72 then emu:clearKey(KEYS.UP) end
    emu:runFrame()
  end
  file:close()
  error("map-name popup did not finish")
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

-- The frame, task counters and VBlank stamp must describe one emu:runFrame.
local function open_counts(path, watch, with_rng)
  local gh = assert(io.open(path, "w"))
  local header = { "frame", "active", "vtc", "stc" }
  for i = 1, #watch do header[#header + 1] = string.format("%08X", watch[i]) end
  header[#header + 1] = "vblank"
  header[#header + 1] = "play_ticks"
  if with_rng then header[#header + 1] = "rng_state" end
  gh:write("# " .. table.concat(header, "\t") .. "\n")
  local function write_counts(frame)
    local row = { frame, read8(GATE_ACTIVE), read8(GATE_VTC), read8(GATE_STC) }
    for i = 1, #watch do row[#row + 1] = string.format("%08X", read32(watch[i])) end
    row[#row + 1] = read32(0x03003114)
    row[#row + 1] = play_ticks()
    if with_rng then row[#row + 1] = read32(0x03005000) end
    gh:write(table.concat(row, "\t") .. "\n")
  end
  return gh, write_counts
end

local function animshots(count_spec, stem)
  local count = assert(tonumber(count_spec))
  local gates, write_counts = open_counts(stem .. "gates.tsv", {}, true)
  local n = 0
  while same_animation() and n < count do
    write_counts(n)
    emu:screenshot(string.format("%s%03d.png", stem, n))
    n = n + 1
    emu:runFrame()
  end
  gates:close()
  local status = record_capture(stem .. "capture.tsv", n)
  emit(string.format("animshots: %d frames to %s (%s)", n, stem, status))
end

local function endgates(count_spec, stem, watches, compact)
  local count = tonumber(count_spec) or error("endgates: frame count required")
  if not anim_ready then
    record_capture(stem .. ".capture.tsv", 0)
    emit("endgates: skipped (no animation)")
    return
  end
  local watch = {}
  for i = 1, #(watches or {}) do
    watch[i] = tonumber(watches[i]:gsub("^0[xX]", ""), 16)
      or error("endgates: bad watch address " .. tostring(watches[i]))
  end
  local gh, write_counts = open_counts(stem .. ".gates.tsv", watch)
  if compact then
    local n = 0
    while same_animation() and n < count do
      write_counts(n)
      n = n + 1
      emu:runFrame()
    end
    gh:close()
    record_capture(stem .. ".capture.tsv", n)
    return
  end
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
    write_counts(k)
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
    if not same_animation() then break end
  end
  gh:close(); th:close(); dh:close()
  record_capture(stem .. ".capture.tsv", n)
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
    elseif cmd == "menuframe" then
      emu:runFrame()
      if a ~= "-" then emu:screenshot(a) end
      local trace = assert(io.open(b, "a"))
      if trace:seek("end") == 0 then
        trace:write("vblank\tplay_ticks\tcb2\tvblank_cb\tstate\tnew_keys\tmoney\n")
      end
      -- SaveBlock1.money and SaveBlock2.encryptionKey in BPRE v1.0.
      local money = (read32(read32(0x03005008) + 0x290) ~ read32(read32(0x0300500C) + 0xF20)) & 0xFFFFFFFF
      trace:write(string.format("%d\t%d\t%08X\t%08X\t%d\t%d\t%d\n",
        read32(0x03003114), play_ticks(), read32(0x030030F4), read32(0x030030FC),
        read8(0x03003528), read16(0x0300311E), money))
      trace:close()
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
    elseif cmd == "set_status" then
      set_status(a, b)
    elseif cmd == "set_friendship" then
      set_friendship(a, b)
    elseif cmd == "set_held_item" then
      local old, addr, key, checksum = party_held_item(assert(tonumber(a)))
      local id = assert(tonumber(b))
      emu:write16(addr, id ~ key)
      emu:write16(checksum, (read16(checksum) + id - old) & 0xFFFF)
      assert(party_held_item(tonumber(a)) == id)
    elseif cmd == "check_held_item" then
      assert(party_held_item(assert(tonumber(a))) == tonumber(b) and read16(0x02023BE4 + 0x2E) == tonumber(b),
        "held item differs in the party or on the active battler")
      held_snapshot = assert(parts[4]) .. read16(0x02023BE4 + 0x0C) .. ".items.tsv"
    elseif cmd == "set_trade_offer" then
      set_trade_offer(assert(tonumber(a)), b)
    elseif cmd == "capturetrade" then
      capture_trade(assert(tonumber(a)), assert(tonumber(b)), assert(parts[4]), assert(tonumber(parts[5])), tonumber(parts[6]) or 0, tonumber(parts[7]) or 0)
    elseif cmd == "check_party" then
      local base = PARTY_SLOT0 + assert(tonumber(a)) * 0x64
      local hp, status = read16(base + 0x56), read32(base + 0x50)
      assert(hp == tonumber(b) and status == tonumber(parts[4]),
        string.format("party slot %s has HP %d and status %d; expected %s/%s", a, hp, status, b, parts[4]))
      if parts[5] then assert(friendship_field(tonumber(a)) == tonumber(parts[5]), "move-menu friendship mismatch") end
      emit(string.format("checked party slot %s: HP %d, status %d", a, hp, status))
    elseif cmd == "party_copy" then
      party_copy()
    elseif cmd == "set_lab_reserve" then
      assert(read8(0x02024029) == 1 and party_species(0) == 4 and party_species(1) == 0,
        "expected the single lab starter before adding a reserve")
      party_copy()
      for slot = 0, 3 do set_move(1, slot == 0 and a or 0, slot == 0 and b or 0, slot) end
      emu:write8(0x02024029, 2)
    elseif cmd == "check_lab_reserve" then
      check_lab_reserve(assert(tonumber(a)), assert(tonumber(b)))
    elseif cmd == "set_lab_starter_female" then
      set_lab_starter_female()
    elseif cmd == "set_ghost_user" then
      -- Only the current BattlePokemon's two type fields. Keep the
      -- starter's graphics, HP, species and saved party unchanged.
      local types = 0x02023BE4 + 0x21
      assert(read8(types) == 10 and read8(types + 1) == 10, "expected the Fire starter")
      emu:write8(types, 7)
      emu:write8(types + 1, 7)
      assert(read8(types) == 7 and read8(types + 1) == 7, "Ghost type assignment failed")
    elseif cmd == "set_enemy_reserve" then
      local e0, e1 = 0x0202402C, 0x0202402C + 0x64
      assert(read8(e0 + 0x54) == 5 and read16(e0 + 0x56) > 0, "expected active Squirtle in enemy slot 0")
      for i = 0, 0x64 - 1 do emu:write8(e1 + i, read8(e0 + i)) end
      emu:write8(0x0202402A, 2)
    elseif cmd == "set_enemy_move" then
      local foe = 0x02023BE4 + 0x58
      local id, pp = assert(tonumber(a)), assert(tonumber(b))
      emu:write16(foe + 0x0C, id); emu:write16(foe + 0x0E, 0); emu:write16(foe + 0x10, 0); emu:write16(foe + 0x12, 0)
      emu:write8(foe + 0x24, pp); emu:write8(foe + 0x25, 0); emu:write8(foe + 0x26, 0); emu:write8(foe + 0x27, 0)
    elseif cmd == "wild_move_menu" then
      emu:write8(0x02024029, 1)
      run_frames(30)
      emu:addKey(KEYS.RIGHT); run_frames(80); emu:clearKey(KEYS.RIGHT)
      local reached = false
      for i = 1, 900 do
        if i > 150 and i % 24 == 1 then emu:addKey(KEYS.A) else emu:clearKey(KEYS.A) end
        emu:runFrame()
        if read32(0x03004FE0) == 0x0802E439 then reached = true; break end
      end
      emu:clearKey(KEYS.A); emu:runFrame()
      assert(reached, "wild battle did not reach HandleInputChooseAction")
      emu:addKey(KEYS.A); run_frames(4); emu:clearKey(KEYS.A); run_frames(30)
    elseif cmd == "double_select_first" then
      local id, pp = assert(tonumber(a)), assert(tonumber(b))
      local m0 = 0x02023BE4
      emu:write16(m0 + 0x0C, id); emu:write8(m0 + 0x24, pp)
      assert(read32(0x03004FE0) == 0x0802E439, "double.ss1 not at slot 0 action menu")
      emu:addKey(KEYS.A); run_frames(4); emu:clearKey(KEYS.A); run_frames(24)
      emu:addKey(KEYS.A); run_frames(4); emu:clearKey(KEYS.A)
      local partner_ready = false
      for _ = 1, 120 do
        emu:runFrame()
        if read32(0x03004FE8) == 0x0802E439 then partner_ready = true; break end
      end
      assert(partner_ready, "double battle did not reach partner HandleInputChooseAction")
      emu:addKey(KEYS.A); run_frames(4); emu:clearKey(KEYS.A); run_frames(24)
      emu:addKey(KEYS.A); run_frames(4); emu:clearKey(KEYS.A); run_frames(24)
    elseif cmd == "check_lab_genders" then
      local player, foe = 0x02023BE4, 0x02023BE4 + 0x58
      assert(read16(player) == 4 and read16(foe) == 7 and read8(player + 0x48) < 31
        and read8(foe + 0x48) >= 31, "expected female Charmander and male Squirtle at FIGHT")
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
    elseif cmd == "wait_warp_settle" then
      wait_warp_settle(a, b)
    elseif cmd == "set_var" then
      local id, value = tonumber(a), tonumber(b)
      assert(id and id >= 0x4000 and id < 0x4100 and value and value >= 0 and value <= 0xffff, "invalid saved map variable")
      -- FireRed SaveBlock1.vars, used by VarGet/VarSet on permanent variables.
      local address = save_block1() + 0x1000 + (id - 0x4000) * 2
      emu:write16(address, value)
      assert(read16(address) == value, "saved map variable readback failed")
    elseif cmd == "emptyquestlog" then
      -- BPRE v1.0 SaveBlock1.questLog[4].startType. The subsequent
      -- ordinary SAVE computes all checksums. This selects direct Continue.
      local base = save_block1()
      for slot = 0, 3 do emu:write8(base + 0x1300 + slot * 0x668, 0) end
    elseif cmd == "identifypopup" then
      identify_popup()
    elseif cmd == "capturepopup" then
      capture_popup(a, b)
    elseif cmd == "waitanim" then
      waitanim(a, b, parts[4])
    elseif cmd == "prepareturn" then
      prepare_battle_turn(assert(tonumber(a)), b, parts[4] == "items")
    elseif cmd == "animshots" then
      animshots(a, b)
    elseif cmd == "monsprites" then
      monsprites(a, b)
    elseif cmd == "endgates" or cmd == "animcounts" then
      endgates(a, b, { table.unpack(parts, 4) }, cmd == "animcounts")
    elseif cmd == "bgscroll" then
      bgscroll(a, b)
    elseif cmd == "soundprobe" then
      local rest = { table.unpack(parts, 4) }
      local frames = assert(tonumber(b))
      local song_by_header = {}
      for id = 1, 346 do
        local entry = 0x084A32CC + 8 * id
        local hdr = read32(entry)
        if hdr ~= 0 and not song_by_header[hdr] then
          song_by_header[hdr] = id
        end
      end
      local schedule = {}
      local idx = 1
      while idx + 2 <= #rest do
        local k = assert(KEYS[rest[idx]], "unknown key " .. tostring(rest[idx]))
        local at = assert(tonumber(rest[idx + 1]))
        local hold = assert(tonumber(rest[idx + 2]))
        schedule[#schedule + 1] = { key = k, start_f = at, end_f = at + hold }
        idx = idx + 3
      end
      local fh = assert(io.open(a, "w"))
      fh:write("frame\tbgm_song\tbgm_paused\tbgm_volx\tse1_song\tse1_clock\tse2_song\tse2_clock\tse3_song\tse3_clock\tcry_duck_counter\n")
      for f_idx = 0, frames - 1 do
        for _, item in ipairs(schedule) do emu:clearKey(item.key) end
        for _, item in ipairs(schedule) do
          if f_idx >= item.start_f and f_idx < item.end_f then emu:addKey(item.key) end
        end
        emu:runFrame()
        local bgm_hdr, bgm_st = read32(0x03007300), read32(0x03007304)
        local bgm_tracks = read32(0x03007300 + 0x2C)
        local bgm_volx = (bgm_tracks >= 0x02000000 and bgm_tracks < 0x03008000) and read8(bgm_tracks + 0x13) or 64
        local bgm_paused = ((bgm_st & 0x80000000) ~= 0) and 1 or 0
        local se1_hdr, se1_clk = read32(0x03007340), read32(0x03007340 + 0x0C)
        local se2_hdr, se2_clk = read32(0x03007380), read32(0x03007380 + 0x0C)
        local se3_hdr, se3_clk = read32(0x030073D0), read32(0x030073D0 + 0x0C)
        local cry_cnt = read8(0x02037ED0)
        fh:write(string.format("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n",
          f_idx, song_by_header[bgm_hdr] or 0, bgm_paused, bgm_volx,
          song_by_header[se1_hdr] or 0, se1_clk,
          song_by_header[se2_hdr] or 0, se2_clk,
          song_by_header[se3_hdr] or 0, se3_clk, cry_cnt))
      end
      for _, item in ipairs(schedule) do emu:clearKey(item.key) end
      fh:close()
    else
      error(string.format("visual.lua script line %d: unknown command %s", lineno, tostring(cmd)))
    end
  end
end
f:close()
out:close()
print("visual.lua: script finished -> " .. out_path)
