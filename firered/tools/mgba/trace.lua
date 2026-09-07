-- trace.lua — mGBA-side adapter of the debug protocol (M265).
--
-- Runs the SAME line-command script as `firered-app --script` against the
-- REAL FireRed ROM and emits the same JSONL record shape, so
-- `firered-app --diff ours.jsonl rom.jsonl` pinpoints the first
-- behavioral divergence between this engine and the original game.
--
-- HOW TO RUN (mGBA >= 0.10):
--   1. Tools -> Scripting... -> Load Script (this file)
--   2. Edit CONFIG below (script path + trace output path) and reload.
--
-- The gSaveBlock1Ptr address: fill SAVE1_PTR from your built ROM's symbol
-- file (best), e.g. `grep gSaveBlock1Ptr pokefirered.sym`. Otherwise the
-- adapter probes the CANDIDATES list and validates each hit — a wrong
-- candidate fails the sanity checks with a clear console error.
--
-- SaveBlock1 offsets verified against the reference decomp
-- (include/global.h struct SaveBlock1; include/pokemon.h struct Pokemon;
-- src/pokemon.c DecryptBoxMon/GetSubstruct):
--   +0x000 pos.x/pos.y (u16 pixels)   +0x004 location.mapGroup/mapNum (s8)
--   +0x032 mapLayoutId (u16)           +0x034 playerPartyCount (u8)
--   +0x038 playerParty[6] stride 0x64 (personality@0 otId@4 secure@0x20
--           level@0x54 hp@0x56 maxHP@0x58)
--   +0x290 money (u32)  +0x294 coins (u16)
--   +0x05F8 seen1[0x34]  +0x3A18 seen2[0x34]  +0x0EE0 flags[0x120]
--   +0x1000 vars[0x200]

local script_dir = (debug and debug.getinfo and debug.getinfo(1).source:match("@?(.*)/") or ".")

local CONFIG = {
  script = script_dir .. "/../examples/walk_smoke.txt", -- line commands
  out    = script_dir .. "/rom_trace.jsonl",               -- JSONL trace
  -- gSaveBlock1Ptr (IWRAM). Verified at runtime via tools/mgba/bridge.lua:
  --   gSaveBlock1Ptr @ 0300500C -> 02024588 (bridge probe log, M281)
  save1_ptr = 0x0300500C,
  -- FRLG: 0300500C holds gSaveBlock1Ptr pre-load; 03005008 validates once
  -- a save is LOADED (the intro zeroes/relocates it — both probed, first
  -- valid wins). 03005D8C is the RSE fallback.
  candidates = { 0x0300500C, 0x03005008, 0x03005D8C },
}

-- species substruct slot for type 0 (growth) by personality % 24
-- (src/pokemon.c GetSubstruct table, verbatim).
local SUB_T0 = {0,0,0,0,0,0,1,1,2,3,2,3,1,1,2,3,2,3,1,1,2,3,2,3}
-- full rows (only growth slot is needed; kept complete for clarity):
--  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
--  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
--  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
--  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0}

local map_table = dofile(script_dir .. "/map_table.lua")
local species_table = dofile(script_dir .. "/species_table.lua")
local save_layout = dofile(script_dir .. "/save_layout.lua")

-- `console` only exists in the GUI Scripting view; headless runs
-- (tools/mgba/headless.c) have no text buffer, so fall back to print.
local function logf(msg)
  if console then console:log(msg) else print(msg) end
end

local function band32(v) return v & 0xFFFFFFFF end
local function read32(a) return band32(emu:read32(a)) end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read8(a) return emu:read8(a) & 0xFF end

local function fnv1a(bytes)
  -- 64-bit FNV-1a truncated to 32 bits (ROM-vs-ROM comparison only —
  -- ours emits flag *names*, so this digest never diff-matches cross-engine)
  local h = 0xcbf29ce484222325
  for _, b in ipairs(bytes) do
    h = (h ~ b) * 0x100000001b3
  end
  return string.format("%08x", h & 0xFFFFFFFF)
end

local function read_bytes(addr, len)
  local s = emu:readRange(addr, len)
  local t = {}
  for i = 1, len do t[i] = string.byte(s, i) end
  return t
end

local function popcount(bytes)
  local n = 0
  for _, b in ipairs(bytes) do
    while b > 0 do n = n + (b & 1); b = b >> 1 end
  end
  return n
end

-- ---- SaveBlock1 pointer with validation ----------------------------------

local save1_cache = nil

local function block_looks_like_save1(p)
  if p < 0x02000000 or p >= 0x02040000 then return false end
  local count = read8(p + 0x34)
  local group = read8(p + 0x04)
  local num = read8(p + 0x05)
  local layout = read16(p + 0x32)
  local x, y = read16(p), read16(p + 2)
  return count <= 6 and group < 45 and num < 200 and layout < 600
      and x < 8192 and y < 8192
end

local function save1()
  if save1_cache then return save1_cache end
  local cands = {}
  if CONFIG.save1_ptr then table.insert(cands, CONFIG.save1_ptr) end
  for _, c in ipairs(CONFIG.candidates) do table.insert(cands, c) end
  for _, cand in ipairs(cands) do
    local p = read32(cand)
    if block_looks_like_save1(p) then
      save1_cache = p
      logf(string.format("trace.lua: gSaveBlock1Ptr @ %08X -> %08X (via %08X)",
        cand, p, cand))
      return p
    end
  end
  error("trace.lua: no valid gSaveBlock1Ptr found — fill CONFIG.save1_ptr " ..
        "from your pokefirered.sym (grep gSaveBlock1Ptr)")
end

-- ---- party ----------------------------------------------------------------

-- species sits in the encrypted growth substruct: secure u32[i] ^= otId ^
-- personality (DecryptBoxMon), growth slot by personality % 24 (GetSubstruct)
local function party_snapshot(sb1)
  local t = {}
  local n = read8(sb1 + 0x34)
  for i = 0, n - 1 do
    local mon = sb1 + 0x38 + i * 0x64
    local personality, otid = read32(mon), read32(mon + 4)
    local slot = SUB_T0[(personality % 24) + 1]
    local id = (read32(mon + 0x20 + slot * 12) ~ band32(personality ~ otid)) & 0xFFFF
    t[i + 1] = {
      sp = species_table.NAME_OF[id] or ("SPECIES_" .. id),
      id = id,
      lv = read8(mon + 0x54),
      hp = read16(mon + 0x56),
      max = read16(mon + 0x58),
    }
  end
  return t
end

-- ---- state snapshot ---------------------------------------------------------

local function snapshot()
  local sb1 = save1()
  local group, num = read8(sb1 + 0x04), read8(sb1 + 0x05)
  local numeric = group * 256 + num
  local name = map_table.BY_NUMERIC[numeric] or ("MAP_%02X_%02X"):format(group, num)
  local px, py = read16(sb1), read16(sb1 + 2)
  local st = {
    map = name,           -- ROM side uses the MAP_* name (ours is st.mid)
    mid = name,
    x = px >> 4, y = py >> 4,
    px = px, py = py,
    money = read32(sb1 + 0x290),
    coins = read16(sb1 + 0x294),
    party = party_snapshot(sb1),
    flags = fnv1a(read_bytes(sb1 + 0x0EE0, 0x120)),
    vars  = fnv1a(read_bytes(sb1 + 0x1000, 0x200)),
    dex   = { popcount(read_bytes(sb1 + 0x5F8, 0x34)),
              popcount(read_bytes(sb1 + 0x3A18, 0x34)) },
    -- M317-sync keys (offsets: include/global.h SaveBlock1; constants/
    -- flags.h FLAG_SYS_FLASH_ACTIVE = SYS_FLAGS+6 = 0x806; constants/
    -- vars.h VAR_REPEL_STEP_COUNT = 0x4020; vs_seeker.c:670 the rematch
    -- step counter's low byte caps at 100):
    flash = (read8(sb1 + 0x0EE0 + (0x806 >> 3)) >> (0x806 & 7)) & 1,
    repel = read16(sb1 + 0x1000 + (0x4020 - 0x4000) * 2),
    vss   = read8(sb1 + 0x0638),
    roamer = (function()
        -- struct Roamer @ sb1+0x30D0: species u16 @8, hp u16 @0xA,
        -- level u8 @0xC, active bool @0x13.
        local rb = sb1 + 0x30D0
        return { sp = read16(rb + 8), lv = read8(rb + 0xC),
                 hp = read16(rb + 0xA), on = read8(rb + 0x13) ~= 0 }
    end)(),
  }
  -- M351: keys unwired at M317, offsets via save_layout.lua. gSaveBlock2
  -- sits immediately before SaveBlock1 in EWRAM (same ASLR offset).
  for k, v in pairs(save_layout.extra_keys(read32, read16, read8, sb1, sb1 - save_layout.SB2_SIZE)) do
    st[k] = v
  end
  return st
end

-- ---- JSON -------------------------------------------------------------------

local function jenc(v)
  if type(v) == "table" then
    local is_arr = #v > 0
    local parts = {}
    if is_arr then
      for _, x in ipairs(v) do parts[#parts + 1] = jenc(x) end
      return "[" .. table.concat(parts, ",") .. "]"
    end
    for k, x in pairs(v) do
      parts[#parts + 1] = '"' .. k .. '":' .. jenc(x)
    end
    table.sort(parts)
    return "{" .. table.concat(parts, ",") .. "}"
  elseif type(v) == "string" then
    local s = v:gsub('[%c"\\]', function(c)
      return string.format("\\u%04x", string.byte(c))
    end)
    return '"' .. s .. '"'
  elseif v == nil then
    return "null"
  end
  return tostring(v)
end

-- ---- script runner -----------------------------------------------------------

local KEYS = {
  A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  SELECT = C.GBA_KEY.SELECT, UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN,
  LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
}

local out = assert(io.open(CONFIG.out, "w"))
local rec_i = 0

local function emit(ev, st)
  local rec = { i = rec_i, f = emu:currentFrame(), ev = ev }
  if st then rec.st = st end
  out:write(jenc(rec), "\n")
  rec_i = rec_i + 1
end

local function run_frames(n, with_records, ev)
  for _ = 1, n do
    emu:runFrame()
    if with_records then emit(ev, snapshot()) end
  end
end

local function parse_error(lineno, msg)
  error(string.format("trace.lua script line %d: %s", lineno, msg))
end

local function run_command(lineno, line)
  local parts = {}
  for w in line:gmatch("%S+") do parts[#parts + 1] = w end
  local cmd, a, b = parts[1]:lower(), parts[2], parts[3]
  if cmd == "tap" then
    local k = KEYS[a:upper()] or parse_error(lineno, "unknown button " .. tostring(a))
    emu:addKey(k); emu:runFrame()
    emu:clearKey(k); emu:runFrame()
    emit(line, snapshot())
  elseif cmd == "press" then
    emu:addKey(KEYS[a:upper()] or parse_error(lineno, "unknown button " .. tostring(a)))
  elseif cmd == "release" then
    emu:clearKey(KEYS[a:upper()] or parse_error(lineno, "unknown button " .. tostring(a)))
  elseif cmd == "hold" then
    local k = KEYS[a:upper()] or parse_error(lineno, "unknown button " .. tostring(a))
    emu:addKey(k)
    run_frames(tonumber(b) or parse_error(lineno, "hold N"), true, line)
    emu:clearKey(k)
  elseif cmd == "wait" then
    run_frames(tonumber(a) or parse_error(lineno, "wait N"), false)
  elseif cmd == "step" then
    run_frames(tonumber(a) or parse_error(lineno, "step N"), true, line)
  elseif cmd == "state" then
    emit(line, snapshot())
  elseif cmd == "shot" then
    emu:screenshot(a)
  elseif cmd == "load" then
    emu:loadStateFile(a) -- ROM side: load a savestate
  elseif cmd == "note" then
    emit(line, nil)
  elseif cmd == "teleport" or cmd == "seed" or cmd == "newgame" then
    parse_error(lineno, cmd .. " is engine-only (no ROM equivalent)")
  else
    parse_error(lineno, "unknown command " .. tostring(cmd))
  end
end

local function main()
  -- Optional cwd sidecar: first non-empty line replaces CONFIG.script, so
  -- ROM-side scenarios (e.g. a boot-settle wait) don't touch this file.
  local script_path = CONFIG.script
  local override = io.open("trace_script.txt", "r")
  if override then
    local line = override:read("*l") or ""
    override:close()
    line = line:match("^%s*(.-)%s*$")
    if line ~= "" then script_path = line end
  end
  local f = assert(io.open(script_path, "r"))
  local lineno = 0
  for line in f:lines() do
    lineno = lineno + 1
    local trimmed = line:match("^%s*(.-)%s*$")
    if trimmed ~= "" and not trimmed:find("^#") then run_command(lineno, trimmed) end
  end
  f:close()
  out:close()
  -- `console` only exists in the GUI Scripting view; the headless harness
  -- (headless.c) has no text buffer, so fall back to print.
  logf(string.format("trace.lua: %d records -> %s (script %s)", rec_i, CONFIG.out, script_path))
end

main()
