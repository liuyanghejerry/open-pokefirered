-- storage_probe.lua — the PC storage system's entry and exit sequences (M653).
--
-- Route: the Viridian savestate (24,36) -> the PokeCenter door (M647's legs,
-- every one obstacle-terminated) -> inside at (7,8). The counter blocks row 3
-- from x=4..10, so the walk up stops at (7,4); the PC itself is the MB_PC
-- metatile at (11,1) (`field_control_avatar.c:519` -> EventScript_PC), so the
-- player walks right along row 4 and up to (11,2), where the PC's own
-- collision does the alignment and walking up leaves the player facing it.
--
-- Every frame after the A press is captured — screenshot plus the whole
-- 512-byte PLTT (0x05000000..0x050003FF) — with the key presses inside the
-- capture loop, so the frame table has no gaps. The field palette is captured
-- before the A press: each later frame's blend coefficient y is the unique
-- 0..16 whose BlendPalettes(...) of that palette reproduces the frame, and the
-- count of changed entries says when the palette stopped being the field's
-- (the storage screen's own, or the first frame of a fade).
--
-- A is mashed at a 48-frame cadence (the script chain is boot text -> "which
-- PC should be accessed?" -> "accessed" -> "storage system opened" -> the
-- root menu, each of which eats one A) until the palette says the storage
-- screen is up; mashing stops there so the box screen and the close-box
-- prompt are captured untouched. Exit: B is INPUT_PRESSED_B, whose yes/no
-- prompt reads YES = keep going, so DOWN + A picks NO ("turn off").
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/refprobe/m653"
os.execute("mkdir -p " .. OUT)
local nav = assert(io.open(OUT .. "/nav.txt", "w"))
local pal = assert(io.open(OUT .. "/pltt.txt", "w"))

local function sb() return emu:read32(0x03005008) end
local function note(tag)
  local s = sb()
  nav:write(string.format("%s f=%d map=%d.%d pos=(%d,%d)\n", tag, emu:currentFrame(),
    emu:read8(s + 4), emu:read8(s + 5), emu:read16(s), emu:read16(s + 2)))
  nav:flush()
end

emu:loadStateFile("/tmp/vo-m650/states/viridian.ss1")
frames(30)
note("start")

-- M647's outdoor legs.
hold(C.GBA_KEY.UP, 96); frames(30); note("up96")
hold(C.GBA_KEY.LEFT, 40); frames(30); note("left40")
hold(C.GBA_KEY.UP, 64); frames(30); note("up64")
hold(C.GBA_KEY.RIGHT, 400); frames(30); note("right400")
hold(C.GBA_KEY.LEFT, 240); frames(30); note("left240")
hold(C.GBA_KEY.B, 4); frames(30)
hold(C.GBA_KEY.UP, 64); frames(120); note("door")
hold(C.GBA_KEY.UP, 96); frames(20); note("at-counter")

-- Inside: right along row 4 to the PC's column, then up to (11,2).
hold(C.GBA_KEY.RIGHT, 64); frames(20); note("pc-col")
hold(C.GBA_KEY.UP, 96); frames(20); note("pc-front")

local field = {}
for k = 0, 255 do field[k + 1] = emu:read16(0x05000000 + k * 2) end
local p = {}
local function delta()
  for k = 0, 255 do p[k + 1] = emu:read16(0x05000000 + k * 2) end
  local n = 0
  for k = 1, 256 do
    if p[k] ~= field[k] then n = n + 1 end
  end
  return n
end

local i = 0
local function capture(tag)
  i = i + 1
  emu:screenshot(string.format("%s/pc_%04d.png", OUT, i))
  local d = delta()
  pal:write(string.format("%d %d %s %d", i, emu:currentFrame(), tag, d))
  for k = 1, 256 do pal:write(string.format(" %04X", p[k])) end
  pal:write("\n")
  frames(1)
  return d
end
local function run(tag, n)
  local d = 0
  for _ = 1, n do d = capture(tag) end
  return d
end
local function key(tag, k, n)
  emu:addKey(k)
  local d = 0
  for _ = 1, (n or 4) do d = capture(tag) end
  emu:clearKey(k)
  return d
end

-- EventScript_PC: AnimatePcTurnOn (the desk's screen flickers) + "{PLAYER}
-- booted up the PC." -> "Which PC should be accessed?" + the PC menu ->
-- "Accessed Someone's PC." -> the storage system's own root menu -> WITHDRAW
-- (the option the cursor starts on).
key("A1", C.GBA_KEY.A, 4)
note("A1")
local entered, n = false, 0
while not entered and n < 2400 do
  local d = capture("mash")
  n = n + 1
  if n % 48 == 0 then key("A+", C.GBA_KEY.A, 4); n = n + 4 end
  if d > 32 then
    entered = true
    nav:write(string.format("palette left the field at f=%d cap=%d delta=%d\n",
      emu:currentFrame(), i, d))
    nav:flush()
  end
end
note("in-box")
run("pkbox", 240)

-- Exit: B (INPUT_PRESSED_B) -> "Continue BOX?" -> DOWN (NO) -> A.
key("B1", C.GBA_KEY.B, 4)
note("B1")
run("continuebox", 60)
key("B2", C.GBA_KEY.DOWN, 4)
run("pick-no", 30)
key("B3", C.GBA_KEY.A, 4)
note("B3")
run("exit", 420)

pal:close(); nav:close()
print("storage probe done, " .. i .. " frames dumped")
