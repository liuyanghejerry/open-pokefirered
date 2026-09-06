-- bridge.lua — mGBA socket bridge over the debug protocol (M281, v2 async).
--
-- Same command set as trace.lua (tap/press/release/hold/wait/step/state/
-- shot/load/note) served over TCP. v2: runFrame() from a scripting callback
-- deadlocks the GUI — frame-advancing commands (tap/hold/wait/step) are
-- executed via the "frame" callback instead, one queued job at a time.
-- Extras: dump ADDR LEN (hex), save PATH, reset, status, ver, quit.
--
-- HOW TO RUN (mGBA >= 0.10, one manual step):
--   Tools -> Scripting... -> Load Script (this file; reload after edits)
--   Console shows "bridge: listening on 127.0.0.1:8890".
-- Driver: python3 tools/compare/mgba_client.py --script FILE [--exec CMD]
--
-- Protocol: one JSON response line per command line (sent when the command
-- completes; frame-advancing commands take real-time seconds):
--   {"ok":true,"rec":{...}}   emitted a record (also appended to out)
--   {"ok":true,"frames":N}    frame-advancing command finished
--   {"ok":true,"hex":".."}    dump
--   {"ok":false,"err":".."}   failure (queue keeps running)

local script_dir = (debug and debug.getinfo and debug.getinfo(1).source:match("@?(.*)/") or ".")

local CONFIG = {
  port = 8890,
  out  = script_dir .. "/rom_trace.jsonl",
  save1_ptr = nil,
  candidates = { 0x0300500C, 0x03005D8C }, -- FRLG / RSE fallbacks
}

local SUB_T0 = {0,0,0,0,0,0,1,1,2,3,2,3,1,1,2,3,2,3,1,1,2,3,2,3}
local map_table = dofile(script_dir .. "/map_table.lua")
local species_table = dofile(script_dir .. "/species_table.lua")

local function band32(v) return v & 0xFFFFFFFF end
local function read32(a) return band32(emu:read32(a)) end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read8(a) return emu:read8(a) & 0xFF end

local function fnv1a(bytes)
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
      console:log(string.format("bridge: gSaveBlock1Ptr @ %08X -> %08X (via %08X)",
        cand, p, cand))
      return p
    end
  end
  error("no valid gSaveBlock1Ptr — fill CONFIG.save1_ptr from a .sym build")
end

-- ---- party / snapshot --------------------------------------------------------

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

local function snapshot()
  local sb1 = save1()
  local group, num = read8(sb1 + 0x04), read8(sb1 + 0x05)
  local numeric = group * 256 + num
  local name = map_table.BY_NUMERIC[numeric] or ("MAP_%02X_%02X"):format(group, num)
  local px, py = read16(sb1), read16(sb1 + 2)
  local st = {
    map = name,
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
    -- M317-sync keys (same offsets as trace.lua):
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

-- ---- records ------------------------------------------------------------------

local out = assert(io.open(CONFIG.out, "a"))
local rec_i = 0

local function emit(ev, st)
  local rec = { i = rec_i, f = emu:currentFrame(), ev = ev }
  if st then rec.st = st end
  out:write(jenc(rec), "\n")
  out:flush()
  rec_i = rec_i + 1
  return rec
end

-- ---- instantaneous command execution ------------------------------------------

local KEYS = {
  A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  SELECT = C.GBA_KEY.SELECT, UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN,
  LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
}

local function tohex(s)
  local t = {}
  for i = 1, #s do t[i] = string.format("%02x", string.byte(s, i)) end
  return table.concat(t)
end

-- returns response table; raise via error() for {"ok":false}
local function exec(line)
  local parts = {}
  for w in line:gmatch("%S+") do parts[#parts + 1] = w end
  local cmd, a, b = parts[1]:lower(), parts[2], parts[3]
  if cmd == "state" then
    return { ok = true, rec = emit(line, snapshot()) }
  elseif cmd == "shot" then
    emu:screenshot(a)
    return { ok = true }
  elseif cmd == "load" then
    emu:loadStateFile(a)
    save1_cache = nil
    return { ok = true }
  elseif cmd == "save" then
    emu:saveStateFile(a, 31)
    return { ok = true }
  elseif cmd == "reset" then
    save1_cache = nil
    emu:reset()
    return { ok = true, frames = 0 }
  elseif cmd == "note" then
    return { ok = true, rec = emit(line, nil) }
  elseif cmd == "dump" then
    local addr = tonumber(a) or error("dump needs ADDR")
    local len = tonumber(b) or error("dump needs LEN")
    return { ok = true, hex = tohex(emu:readRange(addr, len)) }
  elseif cmd == "status" then
    return { ok = true, frame = emu:currentFrame(),
             save1 = save1_cache, rom = emu:getGameTitle() }
  elseif cmd == "ver" then
    return { ok = true, ver = "bridge v2 (M281, async frames)" }
  elseif cmd == "press" then
    emu:addKey(KEYS[a:upper()] or error("unknown button " .. tostring(a)))
    return { ok = true }
  elseif cmd == "release" then
    emu:clearKey(KEYS[a:upper()] or error("unknown button " .. tostring(a)))
    return { ok = true }
  else
    return nil -- not instantaneous; caller may queue it
  end
end

-- ---- frame-advancing queue -----------------------------------------------------

-- job = { left=N, per_frame=bool, ev=line, key=nil|KEY, first=bool }
local job = nil
local pending = {} -- FIFO of raw lines

local conn = nil -- { sock = .., buf = .. }

local function conn_close(why)
  if conn then
    console:log("bridge: connection closed (" .. (why or "eof") .. ")")
    pcall(function() conn.sock:close() end)
    conn = nil
  end
end

local function conn_send(tbl)
  if not conn then return end
  local ok, err = conn.sock:send(jenc(tbl) .. "\n")
  if not ok and err ~= socket.ERRORS.AGAIN then
    conn_close(err)
  end
end

local function parse_error(line, msg)
  return { ok = false, err = msg, ev = line }
end

-- execute one pending line instantly, or turn it into the active job.
-- returns true if the line is fully handled (respond included).
local function handle_line(line)
  if line:lower() == "quit" then
    conn_send({ ok = true, bye = true })
    conn_close("quit")
    return true
  end
  local parts = {}
  for w in line:gmatch("%S+") do parts[#parts + 1] = w end
  local cmd, a, b = parts[1] and parts[1]:lower() or "", parts[2], parts[3]
  if cmd == "tap" then
    local k = KEYS[a:upper()]
    if not k then conn_send(parse_error(line, "unknown button " .. tostring(a))) return true end
    job = { left = 1, n = 1, per_frame = true, ev = line, key = k, first = true }
    emu:addKey(k)
    return false -- handled by frame callbacks
  elseif cmd == "hold" then
    local k = KEYS[a:upper()]
    local n = tonumber(b)
    if not k or not n then conn_send(parse_error(line, "hold needs BTN N")) return true end
    job = { left = n, n = n, per_frame = true, ev = line, key = k, first = true }
    emu:addKey(k)
    return false
  elseif cmd == "wait" then
    local n = tonumber(a)
    if not n then conn_send(parse_error(line, "wait needs N")) return true end
    job = { left = n, n = n, per_frame = false, ev = line }
    return false
  elseif cmd == "step" then
    local n = tonumber(a)
    if not n then conn_send(parse_error(line, "step needs N")) return true end
    job = { left = n, n = n, per_frame = true, ev = line }
    return false
  end
  -- instantaneous
  local ok, res = pcall(exec, line)
  if ok then
    conn_send(res)
  else
    conn_send({ ok = false, err = tostring(res), ev = line })
  end
  return true
end

local function try_process()
  while conn and not job and #pending > 0 do
    local line = table.remove(pending, 1)
    handle_line(line)
  end
end

callbacks:add("frame", function()
  if not job then return end
  if job.first then
    job.first = false -- key was set when the job became active; frame just ran with it
  end
  if job.per_frame then emit(job.ev, snapshot()) end
  job.left = job.left - 1
  if job.left <= 0 then
    if job.key then emu:clearKey(job.key) end
    conn_send({ ok = true, frames = job.n, ev = job.ev, done = true })
    job = nil
    try_process()
  end
end)

-- ---- socket server (mGBA socketserver.lua pattern) -----------------------------

local server = nil

local function conn_received()
  if not conn then return end
  while true do
    local p, err = conn.sock:receive(4096)
    if p then
      conn.buf = conn.buf .. p
      while true do
        local nl = conn.buf:find("\n")
        if not nl then break end
        local line = conn.buf:sub(1, nl - 1)
        conn.buf = conn.buf:sub(nl + 1)
        line = line:match("^%s*(.-)%s*$")
        if line ~= "" and line:sub(1, 1) ~= "#" then
          table.insert(pending, line)
        end
      end
      try_process()
    else
      if err ~= socket.ERRORS.AGAIN then
        conn_close(err)
      end
      return
    end
  end
end

local function accept()
  local sock, err = server:accept()
  if err then
    console:error("bridge: accept failed: " .. tostring(err))
    return
  end
  if conn then pcall(function() conn.sock:close() end) end
  conn = { sock = sock, buf = "" }
  sock:add("received", conn_received)
  sock:add("error", function() conn_close("error") end)
  console:log("bridge: client connected")
  sock:send("bridge ready\n")
  try_process()
end

local port = CONFIG.port
while not server do
  local err
  server, err = socket.bind(nil, port)
  if err then
    if err == socket.ERRORS.ADDRESS_IN_USE then
      port = port + 1
    else
      console:error("bridge: bind failed: " .. tostring(err))
      return
    end
  else
    local ok
    ok, err = server:listen()
    if err then
      server:close()
      server = nil
      console:error("bridge: listen failed: " .. tostring(err))
      return
    end
    server:add("received", accept)
    console:log("bridge: listening on 127.0.0.1:" .. port)
  end
end

console:log("bridge: ready — waiting for client on 127.0.0.1:" .. port)
