-- dex_registration_capture.lua — M846: the ROM's own Pokédex registration
-- screen, frame by frame.
--
-- The screen only exists inside `Cmd_displaydexinfo` (src/battle_script_
-- commands.c:9662-9700), i.e. behind a *successful catch* of a species the
-- dex has never seen, so the drive has to get the ROM into a wild battle
-- first. The savestate (`M846_STATE`, default the visual oracle's
-- `mail_text.ss1`) is the mail view inside Oak's lab with one Lv6 mon — the
-- one state the oracle's setup leaves that carries a party:
--
--   1. five B presses leave the mail view / party page / START menu for the
--      lab's own floor;
--   2. the bag is fixtured the ROM-side way (`set_dex` + a POKé BALL stack in
--      the POKé BALLS pocket at SaveBlock1 + 0x430 — quantities are stored
--      XOR'd with `gSaveBlock2Ptr->encryptionKey`, src/load_save.c:274);
--   3. a `stamp_warp` (sWarpDestination rewritten every frame, M536) makes
--      the lab's exit mat land on Route 1 at (18,12), one tile above the
--      grass that starts at (18,13);
--   4. stepping in and out of the grass until the palette jumps starts the
--      wild battle (a PIDGEY, Lv4);
--   5. the battle's own menus: two A's page the intro out, RIGHT + A opens
--      the BAG, three RIGHTs reach the POKé BALLS pocket (the bag remembers
--      BERRY POUCH for this save) and two A's throw;
--   6. throwing until one catches — on this drive the eighth ball is the one.
--
-- The registration screen itself begins with the battle's white-out, and the
-- only thing that distinguishes those frames from the rest of the battle is
-- that *every* palette entry goes white and stays there (the dex screen's own
-- resource load: 21 frames). Pass 1 (`M846_MODE=probe`) drives the whole
-- thing watching for that run and prints the frame it starts on; pass 2
-- (`M846_MODE=capture`) replays the identical drive — the ROM is
-- deterministic from a savestate — and screenshots every frame of
-- `[t0, t0 + M846_SPAN]`, where t0 is the white-out's first frame.
--
--   M846_STATE=/tmp/vo-082/states/mail_text.ss1 M846_MODE=probe \
--     M846_OUT=/tmp/m846/rom /tmp/mgba-headless <rom.gba> dex_registration_capture.lua
--
-- cwd must be tools/mgba (this file's own dir).

local MODE = os.getenv("M846_MODE") or "probe"
local OUT = os.getenv("M846_OUT") or "/tmp/m846/rom"
local STATE = os.getenv("M846_STATE") or "/private/tmp/vo-m698b/states/mail_text.ss1"
local SPAN = tonumber(os.getenv("M846_SPAN") or "110")
local LOG = os.getenv("M846_LOG") or (OUT .. "/dex_registration_" .. MODE .. ".log")
os.execute("mkdir -p " .. OUT)
local log = assert(io.open(LOG, "w"))
local function emit(s)
  log:write(string.format("%d %s\n", emu:currentFrame(), s))
  log:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k); frames(4) end
local function r8(a) return emu:read8(a) & 0xFF end
local function r16(a) return emu:read16(a) & 0xFFFF end
local function r32(a) return emu:read32(a) end

-- The live gSaveBlock1Ptr (the validation visual.lua's `bag_item` uses).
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

-- sWarpDestination (M536): written every frame while the walk holds a
-- direction, so the warp tile the player crosses consumes *this* record.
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

-- The palette as a whole, for the white-out detector: the dex screen's own
-- white hold leaves every one of the 256 entries at 0x7FFF.
local function palette_all_white()
  local s = emu:readRange(0x05000000, 512)
  for i = 1, 512, 2 do
    if string.byte(s, i) ~= 0xFF or string.byte(s, i + 1) ~= 0x7F then
      return false
    end
  end
  return true
end

local function palette_hash()
  local s = emu:readRange(0x05000000, 512)
  local h = 5381
  for i = 1, #s do h = (h * 33 + string.byte(s, i)) % 4294967296 end
  return h
end

-- The drive: identical input frames in both passes, with `hook(frame)` run
-- after every frame so pass 1 can watch and pass 2 can screenshot.
local function drive(hook)
  emu:loadStateFile(STATE)
  frames(40)
  -- 1. out of the mail view / party page / START menu onto the lab floor
  for _ = 1, 5 do hold(C.GBA_KEY.B, 4); frames(60) end
  -- 2. fixtures: the dex flag and a stack of POKé BALLs
  local sb1 = save_block1()
  local sb2 = r32(0x0300500C)
  local key = r32(sb2 + 0xF20) & 0xFFFF
  local a = sb1 + 0xEE0 + (0x829 // 8)
  emu:write8(a, r8(a) | (1 << (0x829 % 8)))
  local ball = sb1 + 0x430
  for i = 0, 12 do
    emu:write16(ball + i * 4, 0)
    emu:write16(ball + i * 4 + 2, 0)
  end
  emu:write16(ball, 4)                      -- ITEM_POKE_BALL
  emu:write16(ball + 2, 99 ~ key)
  emit(string.format("fixtures: sb1=%08X key=%04X ball=%d x%d", sb1, key,
                     r16(ball), r16(ball + 2) ~ key))
  -- 3. the lab's exit mat, stamped to Route 1 (18,12)
  for i = 1, 12 do
    stamp(C.GBA_KEY.DOWN, 40, 3, 19, 18, 12)
    if r8(sb1 + 4) == 3 and r8(sb1 + 5) == 19 then break end
  end
  frames(180)
  emit(string.format("warped: location %d/%d", r8(sb1 + 4), r8(sb1 + 5)))
  -- 4. step in and out of the grass until the encounter fires
  local base = palette_hash()
  local fired = false
  for _ = 1, 60 do
    emu:addKey(C.GBA_KEY.DOWN); frames(20); emu:clearKey(C.GBA_KEY.DOWN); frames(6)
    if palette_hash() ~= base then fired = true; break end
    emu:addKey(C.GBA_KEY.UP); frames(20); emu:clearKey(C.GBA_KEY.UP); frames(6)
  end
  emit(fired and "wild battle started" or "no encounter")
  frames(60)
  -- 5. the battle's own menus
  frames(300)
  hold(C.GBA_KEY.A, 4); frames(170)
  hold(C.GBA_KEY.A, 4); frames(170)
  hold(C.GBA_KEY.RIGHT, 4); frames(40)
  hold(C.GBA_KEY.A, 4); frames(240)
  for _ = 1, 3 do hold(C.GBA_KEY.RIGHT, 4); frames(70) end
  hold(C.GBA_KEY.A, 4); frames(80)
  -- 6. throw balls until one catches
  local stop = false
  for attempt = 1, 12 do
    hold(C.GBA_KEY.A, 4)
    emit(string.format("throw %d (balls %d)", attempt, r16(ball + 2) ~ key))
    for f = 1, 560 do
      emu:runFrame()
      hook(f)
      if stop then return end
    end
    if r16(ball + 2) ~ key < 1 then
      emit("out of balls")
      return
    end
  end
  emit("no catch in twelve throws")
end

if MODE == "probe" then
  local white_run, first_white, start = 0, nil, nil
  drive(function()
    local fr = emu:currentFrame()
    if palette_all_white() then
      if white_run == 0 then start = fr end
      white_run = white_run + 1
      if white_run == 3 and not first_white then
        first_white = start
        emit(string.format("white run starts at %d (t0=%d)", first_white, first_white - 15))
        -- The white-out itself is the sixteen frames before the run: t0 is
        -- the frame whose blend is 1/16, i.e. fifteen frames before the first
        -- all-white one.
      end
    else
      if white_run >= 15 and first_white then
        emit(string.format("white run ended (%d frames) — the dex screen is up", white_run))
      end
      white_run = 0
      start = nil
    end
  end)
  emit("probe done")
else
  local t0 = tonumber((assert(os.getenv("M846_T0"), "M846_T0 is required for capture")))
  local lo, hi = t0 - 2, t0 + SPAN
  local n = 0
  drive(function()
    local fr = emu:currentFrame()
    if fr >= lo and fr <= hi then
      emu:screenshot(string.format("%s/rom_%05d.png", OUT, fr))
      n = n + 1
      if n % 10 == 0 then
        emit(string.format("captured %d (frame %d)", n, fr))
      end
    end
    -- A on the page once it is up: the ROM's `case 11` closes the whole
    -- screen and the battle (and the naming ask) comes back — the hand-back
    -- frames ride the same capture window.
    if fr >= t0 + 95 and fr <= t0 + 99 then emu:addKey(C.GBA_KEY.A) end
    if fr > t0 + 100 then emu:clearKey(C.GBA_KEY.A) end
  end)
  emit(string.format("capture done: %d frames in [%d, %d]", n, lo, hi))
end
log:close()
