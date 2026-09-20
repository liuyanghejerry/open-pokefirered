-- field_move_probe.lua — M848: the "field-move fixture" the M847 notes left
-- open. The ROM's party page only offers a field-move row when the mon knows
-- that move (`SetPartyMonFieldSelectionActions`, src/party_menu.c:2963-2988),
-- and every oracle savestate stops in the opening (a Lv5/6 starter with
-- SCRATCH/GROWL), so the row has never appeared on the real hardware.
--
-- This probe writes the moves into the *live* party (`gPlayerParty`,
-- 0x02024284 — the same EWRAM static `tools/mgba/heal_probe.lua` copies slots
-- between) and lets the page itself prove the write: the row that appears is
-- the verification.
--
-- One party slot is `struct Pokemon` (include/pokemon.h): a `struct BoxPokemon`
-- (0x50 — personality, otId, nickname, checksum at 0x1C) followed by status,
-- level, hp and maxHP in the clear (0x50..0x64). The moves live inside the
-- box's `secure` union (48 bytes at slot + 0x20), which the game keeps
-- **encrypted**: every u32 is XOR'd with `personality ^ otId`
-- (`EncryptBoxMon`/`DecryptBoxMon`, src/pokemon.c) and the box checksum at
-- 0x1C is the sum of the 24 u16 of the *decrypted* bytes
-- (`CalculateBoxMonChecksum`).
--
-- The 48 bytes hold four 12-byte substructs whose order depends on
-- `personality % 24` (`GetSubstruct`, src/pokemon.c:2863-2895 — the table is
-- copied into SUB_V below). `type1` is the attacks substruct (moves u16[4]
-- then pp u8[4]); SUB_V[n] names the four *types* in slot order, so the
-- attacks substruct of a mon with `personality % 24 == n` sits at slot
-- `ATTACKS[n]`.
--
-- Commands/modes:
--   M848_MODE=info     decode party slot 0 and print it (no writes at all)
--   M848_MODE=capture  five B's onto Oak's lab floor, inject the fixture
--                      (moves + badge flags), then drive the party page:
--                      START -> POKéMON -> A (the action window) -> the
--                      field-move rows, one refusal and the FLY hand-off,
--                      screenshotting the frames around every press.
--
-- `M848_MOVES` is the four slot values written (move names resolved through
-- MOVE_ID below), `M848_FLAGS` the save-block flags set (default the three
-- badges the three rows need: FLAG_BADGE03_GET / 05 / 07).
--
--   M848_MODE=info M848_STATE=/private/tmp/vo-m698b/states/mail_text.ss1 \
--     /tmp/mgba-headless <rom.gba> tools/mgba/field_move_probe.lua
--
-- cwd must be tools/mgba (this file's own dir).

local MODE = os.getenv("M848_MODE") or "info"
local STATE = os.getenv("M848_STATE") or "/private/tmp/vo-m698b/states/mail_text.ss1"
local OUT = os.getenv("M848_OUT") or "/tmp/m848/rom"
local SPAN = tonumber(os.getenv("M848_SPAN") or "40")
os.execute("mkdir -p " .. OUT)
local log = assert(io.open(OUT .. "/field_move_" .. MODE .. ".log", "w"))

local function emit(s)
  log:write(string.format("%d %s\n", emu:currentFrame(), s))
  log:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k); frames(4) end
local function r8(a) return emu:read8(a) & 0xFF end
local function r16(a) return emu:read16(a) & 0xFFFF end
local function r32(a) return emu:read32(a) end

local P = 0x02024284 -- gPlayerParty (field_player_avatar.c's EWRAM static, slot 0)

-- `GetSubstruct`'s table (src/pokemon.c:2869-2892): SUB_V[n] is the tuple
-- `SUBSTRUCT_CASE(n, v1, v2, v3, v4)`, and the macro maps *type t to slot
-- v[t+1]* (`case 0: &substructs[v1]` …), i.e. v1 holds the growth substruct
-- (species/exp), v2 the attacks one (moves/pp), v3 the EVs and v4 the misc
-- one. Party slot 0 of the oracle savestate (personality % 24 == 17) reads
-- back exactly that way: slot 2 has SCRATCH/GROWL with pp 35/40, slot 3 has
-- species 4 (CHARMANDER) and exp 205.
local SUB_V = {
  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}

-- The attacks substruct's slot (`v2`) and the growth one's (`v1`).
local function attacks_slot(n) return SUB_V[n + 1][2] end
local function growth_slot(n) return SUB_V[n + 1][1] end
-- …and the inverse, for printing: which type lives in slot `s`.
local function slot_type(n, s)
  for i = 1, 4 do
    if SUB_V[n + 1][i] == s then return i - 1 end
  end
  return -1
end

local MOVE_ID = { SURF = 57, FLY = 19, WATERFALL = 127, TACKLE = 33, SCRATCH = 10,
                  GROWL = 45, CUT = 15, STRENGTH = 70, FLASH = 148 }
local MOVE_PP = { SURF = 15, FLY = 15, WATERFALL = 15, TACKLE = 35, SCRATCH = 35,
                  GROWL = 40, CUT = 30, STRENGTH = 15, FLASH = 20 }

local function moves_wanted()
  local out = {}
  for name in (os.getenv("M848_MOVES") or "SURF,FLY,WATERFALL,TACKLE"):gmatch("[^,]+") do
    local n = name:gsub("%s", "")
    out[#out + 1] = { name = n, id = assert(MOVE_ID[n], "unknown move " .. n),
                      pp = assert(MOVE_PP[n], "no pp for " .. n) }
  end
  assert(#out <= 4, "at most four moves")
  return out
end

-- The save block (the validation visual.lua's `bag_item` uses): mapLayoutId
-- and playerPartyCount have to look sane.
local function save_block1()
  for _, slot in ipairs({ 0x03005008, 0x0300500C, 0x03005D8C }) do
    local p = r32(slot)
    if p >= 0x02000000 and p < 0x02040000 then
      local layout, count = r16(p + 0x32), r8(p + 0x34)
      if layout > 0 and layout < 600 and count <= 6 then return p end
    end
  end
  error("no plausible gSaveBlock1Ptr")
end

-- One party slot's decoded view: the four substructs after the XOR, with the
-- attacks substruct's moves and the growth substruct's species spelled out.
local function decode_slot(base)
  local personality, ot_id = r32(base), r32(base + 4)
  local key = (personality ~ ot_id) & 0xFFFFFFFF
  local raw = {}
  for i = 0, 47 do raw[i] = r8(base + 0x20 + i) end
  local dec, words = {}, {}
  for i = 0, 11 do
    local w = 0
    for b = 0, 3 do w = w | (raw[i * 4 + b] << (8 * b)) end
    words[i] = (w ~ key) & 0xFFFFFFFF
  end
  for i = 0, 11 do
    for b = 0, 3 do dec[i * 4 + b] = (words[i] >> (8 * b)) & 0xFF end
  end
  -- The checksum the box stores over those 24 u16 (`CalculateBoxMonChecksum`).
  local sum = 0
  for i = 0, 23 do
    sum = (sum + (dec[i * 2] | (dec[i * 2 + 1] << 8))) & 0xFFFF
  end
  local slots = {}
  for s = 0, 3 do
    local o = s * 12
    local u16 = function(k) return dec[o + k * 2] | (dec[o + k * 2 + 1] << 8) end
    slots[s] = {
      head = string.format("%04X %04X %04X %04X", u16(0), u16(1), u16(2), u16(3)),
      tail = string.format("%02X %02X %02X %02X", dec[o + 8], dec[o + 9], dec[o + 10], dec[o + 11]),
    }
  end
  return {
    personality = personality, ot_id = ot_id, key = key, dec = dec, slots = slots,
    checksum = r16(base + 0x1C), sum = sum,
    level = r8(base + 0x54), hp = r16(base + 0x56), max_hp = r16(base + 0x58),
  }
end

local function describe(tag, d)
  local n = d.personality % 24
  local attacks, growth = attacks_slot(n), growth_slot(n)
  emit(string.format(
    "%s personality=%08X otId=%08X key=%08X lv=%d hp=%d/%d checksum=%04X computed=%04X pmod24=%d",
    tag, d.personality, d.ot_id, d.key, d.level, d.hp, d.max_hp, d.checksum, d.sum, n))
  for s = 0, 3 do
    emit(string.format("  slot %d (type %d): %s | %s", s, slot_type(n, s),
                       d.slots[s].head, d.slots[s].tail))
  end
  local species = d.dec[growth * 12] | (d.dec[growth * 12 + 1] << 8)
  local mv = {}
  for k = 0, 3 do
    mv[#mv + 1] = string.format("%d/%d",
      d.dec[attacks * 12 + k * 2] | (d.dec[attacks * 12 + k * 2 + 1] << 8),
      d.dec[attacks * 12 + 8 + k])
  end
  emit(string.format("%s growth slot %d species=%d; attacks slot %d moves/pp: %s",
                     tag, growth, species, attacks, table.concat(mv, " ")))
  return attacks, growth, species
end

-- The write: patch the attacks substruct, redo the checksum, re-encrypt.
local function inject_moves(base, wanted)
  local personality, ot_id = r32(base), r32(base + 4)
  local key = (personality ~ ot_id) & 0xFFFFFFFF
  local words = {}
  for i = 0, 11 do
    local w = 0
    for b = 0, 3 do w = w | (r8(base + 0x20 + i * 4 + b) << (8 * b)) end
    words[i] = (w ~ key) & 0xFFFFFFFF
  end
  local n = personality % 24
  local attacks = attacks_slot(n)
  local function patch(off, value)
    local w = math.floor(off / 4)
    local shift = (off % 4) * 8
    words[w] = ((words[w] & ~(0xFF << shift)) | ((value & 0xFF) << shift)) & 0xFFFFFFFF
  end
  for k = 0, 3 do
    local off = attacks * 12 + k * 2
    local m = wanted[k + 1]
    patch(off, m and m.id % 256 or 0)
    patch(off + 1, m and math.floor(m.id / 256) or 0)
  end
  for k = 0, 3 do
    patch(attacks * 12 + 8 + k, wanted[k + 1] and wanted[k + 1].pp or 0)
  end
  -- The re-encrypted bytes and their checksum (`CalculateBoxMonChecksum`).
  local enc, dec = {}, {}
  for i = 0, 11 do
    local w = words[i]
    for b = 0, 3 do
      enc[i * 4 + b] = ((w ~ key) >> (8 * b)) & 0xFF
      dec[i * 4 + b] = (w >> (8 * b)) & 0xFF
    end
  end
  local sum = 0
  for i = 0, 23 do
    sum = (sum + (dec[i * 2] | (dec[i * 2 + 1] << 8))) & 0xFFFF
  end
  for i = 0, 47 do emu:write8(base + 0x20 + i, enc[i]) end
  emu:write8(base + 0x1C, sum % 256)
  emu:write8(base + 0x1D, math.floor(sum / 256))
  return sum
end

-- sWarpDestination (the M536/M846 trick): written every frame while a walk
-- holds a direction, so the warp tile the player crosses consumes *this*
-- record instead of the map's own.
local WARP_DESTINATION = 0x02031DBC
local function stamp(k, n, g, m, x, y)
  emu:addKey(k)
  for _ = 1, n do
    emu:runFrame()
    emu:write8(WARP_DESTINATION, g)
    emu:write8(WARP_DESTINATION + 1, m)
    emu:write8(WARP_DESTINATION + 2, 0xFF)
    emu:write8(WARP_DESTINATION + 3, 0)
    emu:write16(WARP_DESTINATION + 4, x)
    emu:write16(WARP_DESTINATION + 6, y)
  end
  emu:clearKey(k)
end

-- The overworld camera: BG2's scroll (`REG_BG2HOFS/BG2VOFS`) follows the
-- avatar one pixel per pixel, and the player's own tile is a fixed point of
-- that scroll — so a drive can measure *how far* it has walked instead of
-- guessing frames. (`gSaveBlock1Ptr->pos` is the warp record, not the live
-- position: a stamped warp leaves it stale.)
local function cam()
  return r16(0x04000018) & 0x1FF, r16(0x0400001A) & 0x1FF
end

local function delta(a, b)
  local d = (a - b) & 0x1FF
  if d > 256 then d = d - 512 end
  return d
end

-- Hold `key` until the camera has moved `tiles` tiles along `axis` (or `limit`
-- frames pass), then let the avatar settle.
local function walk_tiles(key, axis, tiles, limit)
  local x0, y0 = cam()
  emu:addKey(key)
  for _ = 1, (limit or 400) do
    emu:runFrame()
    local x, y = cam()
    local d = (axis == "x") and delta(x, x0) or delta(y, y0)
    local fwd = (key == C.GBA_KEY.RIGHT or key == C.GBA_KEY.DOWN)
    if (fwd and d >= tiles * 16) or (not fwd and d <= -tiles * 16) then break end
  end
  emu:clearKey(key)
  frames(12)
end

local function set_flags(sb1, ids)
  for _, id in ipairs(ids) do
    local a = sb1 + 0xEE0 + math.floor(id / 8)
    emu:write8(a, r8(a) | (1 << (id % 8)))
  end
end

local FLAGS_DEFAULT = { 0x822, 0x824, 0x826 } -- FLAG_BADGE03/05/07_GET (0x800 + 0x22/24/26)

local function flag_ids()
  local out = {}
  for v in (os.getenv("M848_FLAGS") or ""):gmatch("[^,]+") do
    out[#out + 1] = tonumber(v) or tonumber(v:gsub("0x", ""), 16)
  end
  if #out == 0 then return FLAGS_DEFAULT end
  return out
end

-- The drive's own shot helper: one PNG per frame in [lo, hi].
local function shoot(tag, span)
  local lo = emu:currentFrame()
  for i = 0, span do
    emu:screenshot(string.format("%s/%s_%05d.png", OUT, tag, lo + i))
    frames(1)
  end
  emit(string.format("%s: frames %d..%d", tag, lo, lo + span))
end

local function info_pass()
  emu:loadStateFile(STATE)
  frames(60)
  local sb1 = save_block1()
  emit(string.format("state=%s sb1=%08X partyCount=%d layout=%d map=%d/%d",
                     STATE, sb1, r8(sb1 + 0x34), r16(sb1 + 0x32), r8(sb1 + 4), r8(sb1 + 5)))
  local d = decode_slot(P)
  describe("slot0", d)
  for i = 1, 5 do hold(C.GBA_KEY.B, 4); frames(60) end
  emit(string.format("after 5 B: layout=%d map=%d/%d partyCount=%d",
                     r16(sb1 + 0x32), r8(sb1 + 4), r8(sb1 + 5), r8(sb1 + 0x34)))
  describe("slot0-after", decode_slot(P))
end

local function capture_pass()
  emu:loadStateFile(STATE)
  frames(60)
  -- 1. out of the mail view / START menu onto Oak's lab floor (the M846 drive)
  for _ = 1, 5 do hold(C.GBA_KEY.B, 4); frames(60) end
  local sb1 = save_block1()
  emit(string.format("floor: layout=%d map=%d/%d count=%d", r16(sb1 + 0x32),
                     r8(sb1 + 4), r8(sb1 + 5), r8(sb1 + 0x34)))
  -- 2. the fixture: the moves and the badges
  local wanted = moves_wanted()
  local d0 = decode_slot(P)
  local n0 = d0.personality % 24
  emit(string.format("fixture: %s into the attacks substruct (slot %d)",
                     os.getenv("M848_MOVES") or "SURF,FLY,WATERFALL,TACKLE",
                     attacks_slot(n0)))
  local sum = inject_moves(P, wanted)
  set_flags(sb1, flag_ids())
  describe("after-inject", decode_slot(P))
  emit(string.format("checksum written %04X", sum))
  frames(30)
  -- The page proves it: START → POKéMON (this save has no dex yet, so the
  -- menu's cursor opens on POKéMON — the visual oracle's own field_party
  -- drive presses exactly these two keys)
  hold(C.GBA_KEY.START, 4); frames(30)
  emit("start menu")
  hold(C.GBA_KEY.A, 4); frames(60)
  emit("party page")
  shoot("page", SPAN)
  -- A opens the action window: SUMMARY + the three rows + MAIL + CANCEL
  hold(C.GBA_KEY.A, 4); frames(30)
  emit("action window")
  shoot("menu", SPAN)
  -- The cursor walks the rows: each field-move row shows that move's own line
  -- in the description band, and picking it refuses (this map is indoors, so
  -- SURF/TELEPORT/... all fail their own way).
  local cursor = 1 -- 1 = SURF
  hold(C.GBA_KEY.DOWN, 4); frames(30)
  emit("cursor on SURF")
  shoot("cursor_surf", SPAN)
  hold(C.GBA_KEY.A, 4); frames(30)
  emit("SURF refusal")
  shoot("surf_refusal", SPAN)
  hold(C.GBA_KEY.B, 4); frames(30)
  emit("refusal cleared")
  shoot("cleared", SPAN)
  -- …and again, walking on to FLY (row 3)
  hold(C.GBA_KEY.A, 4); frames(30)
  emit("action window again")
  hold(C.GBA_KEY.DOWN, 4); frames(10)
  hold(C.GBA_KEY.DOWN, 4); frames(30)
  emit("cursor on FLY")
  shoot("cursor_fly", SPAN)
  hold(C.GBA_KEY.A, 4); frames(30)
  emit("FLY refusal")
  shoot("fly_refusal", SPAN)
  hold(C.GBA_KEY.B, 4); frames(30)
  emit("cleared again")
  -- …and once more onto WATERFALL (row 4)
  hold(C.GBA_KEY.A, 4); frames(30)
  hold(C.GBA_KEY.DOWN, 4); frames(10)
  for _ = 1, 2 do hold(C.GBA_KEY.DOWN, 4); frames(10) end
  frames(20)
  emit("cursor on WATERFALL")
  shoot("cursor_waterfall", SPAN)
  hold(C.GBA_KEY.A, 4); frames(30)
  emit("WATERFALL refusal")
  shoot("waterfall_refusal", SPAN)

  -- 3. The FLY hand-over needs a map that allows it: out of the page and the
  -- menu, then out of the lab into Pallet Town (the exit mat at (5..7, 12)
  -- warps to the door at (16, 13) — stamped so the drive's own record names
  -- Pallet Town's map, group 3 num 0, landing at (16, 14)).
  -- The party page's own exit is `CB2_ReturnToFieldWithOpenMenu`: B on the
  -- refusal clears it, the next B folds the page away and the field comes
  -- back **with the START menu open**, so one more B is needed to walk.
  for _ = 1, 4 do hold(C.GBA_KEY.B, 4); frames(30) end
  emit("three B presses done")
  shoot("after_b", 12)
  -- The walk's own progress is read off the *frames*, not the save block: the
  -- stamped warp fires on the lab's exit mat and the shot below shows where
  -- the player ended up.
  for _ = 1, 10 do stamp(C.GBA_KEY.DOWN, 20, 3, 0, 16, 14) end
  frames(120)
  emit("walked out of the lab")
  shoot("outdoors", 4)
  hold(C.GBA_KEY.START, 4); frames(30)
  hold(C.GBA_KEY.A, 4); frames(60)
  emit("party page in town")
  shoot("town_page", SPAN)
  hold(C.GBA_KEY.A, 4); frames(30)
  hold(C.GBA_KEY.DOWN, 4); frames(10)
  hold(C.GBA_KEY.DOWN, 4); frames(30)
  emit("cursor on FLY in town")
  shoot("town_cursor_fly", SPAN)
  -- A takes the row: `Task_ClosePartyMenu`'s own fade, then the fly map.
  -- One frame of A, then straight into the shot: the exit fade's own first
  -- frames are what the comparison measures.
  emu:addKey(C.GBA_KEY.A); frames(1); emu:clearKey(C.GBA_KEY.A)
  emit("FLY hand-over")
  shoot("fly_handover", 30)
  -- The map's own open animation owns the input for a while
  -- (`InitMapOpenAnim`), so the settle wait is long.
  frames(120)
  emit("fly map")
  shoot("fly_map", 20)
  -- B comes back to the party page (`CB2_ReturnToPartyMenuFromFlyMap`).
  hold(C.GBA_KEY.B, 4); frames(120)
  emit("back from the fly map")
  shoot("fly_back", SPAN)

  -- 4. `FLDEFF_USE_SURF`（M849）：先走回海边。Pallet Town 的水在南边
  -- y=17 那一排，岸上 (7,16) 正对 (7,17)（elevation 3 -> 1）。
  for _ = 1, 4 do hold(C.GBA_KEY.B, 4); frames(30) end
  hold(C.GBA_KEY.A, 4); frames(30)       -- 收掉可能开着的路牌框
  -- 走一格踩上门垫、同时把 warp 记录改写成同图的岸边 (7,16)：Pallet Town
  -- 的水在南边 y=17，(7,16) 正对 (7,17)。
  for _ = 1, 6 do
    stamp(C.GBA_KEY.UP, 20, 3, 0, 7, 16)
    frames(20)
  end
  frames(180)
  emit("warped to the shore")
  shoot("shore", 4)
  -- 队伍页 -> SURF 那一行 -> A：整段效果
  hold(C.GBA_KEY.START, 4); frames(30)
  hold(C.GBA_KEY.A, 4); frames(60)
  emit("party page at the shore")
  shoot("shore_page", SPAN)
  hold(C.GBA_KEY.A, 4); frames(30)
  hold(C.GBA_KEY.DOWN, 4); frames(30)
  emit("cursor on SURF at the shore")
  shoot("shore_cursor_surf", SPAN)
  -- 一帧的 A，然后一路拍：投掷姿势 -> 放宠 -> 换冲浪精灵 -> 跳上水面 -> 水花
  emu:addKey(C.GBA_KEY.A); frames(1); emu:clearKey(C.GBA_KEY.A)
  emit("SURF effect starts")
  shoot("surf_a", 60)
  shoot("surf_b", 60)
  shoot("surf_c", 60)
  shoot("surf_d", 60)
  emit("surf effect done")

  -- 5. `CreateStopSurfingTask`（M850）：从水上跳回岸上那一下。玩家此刻骑在
  -- (7,17)（水），岸在 (7,16)——按住上，把整段跳拍下来。
  emit("walk back onto the shore")
  emu:addKey(C.GBA_KEY.UP)
  shoot("stop_surf_a", 44)
  emu:clearKey(C.GBA_KEY.UP)
  shoot("stop_surf_b", 24)
  emit("stop surfing done")
end

-- `M850_MODE=cave`：`FLDEFF_USE_WATERFALL` 的爬升。冰瀑洞入口
-- （FourIsland_IcefallCave_Entrance，group 1 num 0x6E）的水池在 y=21..25，
-- 瀑布柱在 x=15..19 / y=14..20，柱脚的水面 (15..19,21) 正对柱子。
-- 驱动器：从研究所门垫 stamp 到洞里海滩 (10,23) -> 走到水边 -> 队伍页
-- SURF 行 -> 游到柱子脚下 -> 按 A（`EventScript_Waterfall` 的 YES/NO +
-- "<mon> used WATERFALL."）-> 整段爬升。
local function cave_pass()
  emu:loadStateFile(STATE)
  frames(60)
  for _ = 1, 5 do hold(C.GBA_KEY.B, 4); frames(60) end
  local sb1 = save_block1()
  local wanted = moves_wanted()
  local d0 = decode_slot(P)
  inject_moves(P, wanted)
  set_flags(sb1, flag_ids())
  -- 洞外的草地与水面都有野生遭遇（GOLBAT Lv45 逮住过这条驱动）：
  -- `VAR_REPEL_STEP_COUNT`（0x4020）非零 + 队首等级压过野怪就不会遇敌
  -- （`IsWildLevelAllowedByRepel`，src/wild_encounter.c:601-621）。
  emu:write16(sb1 + 0x1000 + 0x4020 * 2, 999)
  emu:write8(P + 0x54, 100)
  emu:write16(P + 0x56, 400)
  emu:write16(P + 0x58, 400)
  emit("cave fixture: moves + badges + repel (lead lv100)")
  frames(30)
  -- 出门：门口的门垫 (16,13) 是 warp 砖，边走边把 warp 记录改写成洞里的
  -- 海滩 (10,23)。
  for _ = 1, 10 do stamp(C.GBA_KEY.DOWN, 20, 3, 0, 16, 14) end
  frames(120)
  emit("out of the lab")
  shoot("cave_out", 4)
  -- 直接落在池子西边的海滩 (12,22)：正东 (13,22) 就是水，冲浪一步就上水面。
  stamp(C.GBA_KEY.UP, 24, 1, 0x6E, 12, 22)
  frames(150)
  emit("at the icefall cave beach")
  shoot("cave_landing", 8)
  local cx, cy = cam()
  emit(string.format("at the water's edge (cam %d,%d)", cx, cy))
  shoot("cave_shore", 10)
  -- 野外的 A 就是 `EventScript_UseSurf`："The water is dyed a deep blue…
  -- Would you like to SURF?"（YES/NO，默认 YES）——比队伍页那条路更直接。
  emu:addKey(C.GBA_KEY.A); frames(1); emu:clearKey(C.GBA_KEY.A)
  emit("cave surf ask")
  shoot("cave_surf_ask", 70)
  hold(C.GBA_KEY.A, 4); frames(30)          -- YES -> "<mon> used SURF."
  hold(C.GBA_KEY.A, 4); frames(20)          -- 收掉那条 used 文本
  emit("cave surf effect")
  shoot("cave_surf_a", 60)
  shoot("cave_surf_b", 60)
  shoot("cave_surf_c", 60)
  -- 游到柱脚 + 按 A。整段每帧都拍、每帧都记相机，格子就是相机位移算出来的
  -- （`walk_tiles` 那种按帧数猜的走法在这张图上会走错）。
  -- 从 (13,22) 冲浪东 3 格到 (16,22)，再北 1 格到 (16,21)：柱子 (16,20)
  -- 就在眼前。冲浪是 `PlayerWalkFast`（8 帧/格）。
  emit("navigate")
  hold(C.GBA_KEY.RIGHT, 26); frames(16)     -- 东 3 格
  hold(C.GBA_KEY.UP, 10); frames(16)        -- 北 1 格
  -- A #1 开问句，A #2 = YES，A #3 收掉 "<mon> used WATERFALL."。
  emu:addKey(C.GBA_KEY.A); frames(1); emu:clearKey(C.GBA_KEY.A)
  frames(40)
  hold(C.GBA_KEY.A, 4); frames(30)
  hold(C.GBA_KEY.A, 4); frames(20)
  emit("waterfall ask answered")
  shoot("cave_nav", 20)
  emit("at the waterfall's foot")
  shoot("waterfall_ask", 40)
  -- 整段爬升（8 格 × 32 帧）。
  emit("waterfall crawl")
  shoot("waterfall_a", 90)
  shoot("waterfall_b", 90)
  shoot("waterfall_c", 90)
  shoot("waterfall_d", 90)
  -- 整段爬升（~7 格 × 32 帧）：每 8 帧记一次位置，帧数就是节拍。
  emit("waterfall crawl")
  local c0x, c0y = cam()
  for i = 0, 44 do
    cx, cy = cam()
    emit(string.format("  crawl +%d cam-y %d (dy %d)", i * 8, cy, -delta(cy, c0y)))
    shoot("waterfall_f", 8)
  end
  emit("waterfall done")
  shoot("waterfall_top", 20)
end

if MODE == "info" then
  info_pass()
elseif MODE == "cave" then
  cave_pass()
else
  capture_pass()
end
emit("done")
log:close()
