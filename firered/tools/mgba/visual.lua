-- visual.lua — ROM-side screenshot driver for the visual oracle (M358).
--
-- The framebuffer-only cousin of trace.lua: the same line-command subset
-- (tap/press/release/hold/wait/shot) plus savestate `save`/`load`, and no
-- memory *reads* for state — no snapshot schema, no save-block offsets read
-- to observe the game. The visual oracle treats the real ROM as a rendering
-- oracle only; state alignment is by savestate.
--
-- One command does write (setup drives only): `bag_item <itemId> <qty>`
-- puts an item in the BAG's ITEMS pocket, so a scene can open something the
-- ROM's own new game never hands out (the MAIL scene — the ROM has no mail
-- in Pallet Town). It is the ROM-side twin of the debug server's
-- `give_item`, it writes one pocket slot, and every scene still starts from
-- a savestate that already carries the fixture.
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

local function key_of(lineno, name)
  return KEYS[name:upper()] or error(string.format(
    "visual.lua script line %d: unknown button %s", lineno, tostring(name)))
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
    else
      error(string.format("visual.lua script line %d: unknown command %s", lineno, tostring(cmd)))
    end
  end
end
f:close()
out:close()
print("visual.lua: script finished -> " .. out_path)
