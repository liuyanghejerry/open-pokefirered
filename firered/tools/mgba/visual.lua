-- visual.lua — ROM-side screenshot driver for the visual oracle (M358).
--
-- The framebuffer-only cousin of trace.lua: the same line-command subset
-- (tap/press/release/hold/wait/shot) plus savestate `save`/`load`, and
-- ZERO memory reads — no save-block offsets, no snapshot schema. The
-- visual oracle treats the real ROM as a rendering oracle only; state
-- alignment is by savestate, not by memory observation.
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
    else
      error(string.format("visual.lua script line %d: unknown command %s", lineno, tostring(cmd)))
    end
  end
end
f:close()
out:close()
print("visual.lua: script finished -> " .. out_path)
