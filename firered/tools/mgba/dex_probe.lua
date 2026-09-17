-- dex_probe.lua — the Pokedex's entry ladder and its RIGHT/LEFT repeat (M653).
--
-- The savestates predate the Pokedex, so the flag is granted by hand: the
-- engine's flag array is `gSaveBlock1Ptr->flags` at +0xEE0 (one bit per flag),
-- and FLAG_SYS_POKEDEX_GET is SYS_FLAGS + 0x29 = 0x829
-- (include/constants/flags.h:1375).
--
-- A few Kanto species are marked seen so the list and its categories are not
-- empty. Every dex flag is read through `DexScreen_GetSetPokedexFlag`
-- (src/pokedex_screen.c:2222), which is anticheat-guarded: the bit must be set
-- in SaveBlock2's `pokedex.seen` (SaveBlock2 + 0x18 + 0x44) *and* in both of
-- SaveBlock1's shadow copies (`seen1` at +0x5F8, `seen2` at +0x3A18,
-- include/global.h:783/812). `caught` additionally needs the same bit in
-- SaveBlock2's `pokedex.owned` (SaveBlock2 + 0x18 + 0x10) and in both shadows.
--
-- START -> A opens the screen (`CB2_OpenPokedexFromStartMenu`), whose entry is
-- `BeginNormalPaletteFade(~0x8000, 0, 16, 0, RGB_WHITEALPHA)` — a fade in from
-- white on the BG palettes. Every frame after the first A gets a screenshot and
-- the whole PLTT; the RIGHT holds are captured frame by frame so the cursor's
-- first delay and repeat interval can be read off the screenshots.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/refprobe/m653"
local DIR = OUT .. "/dex"
os.execute("mkdir -p " .. DIR)
local nav = assert(io.open(DIR .. "/nav.txt", "w"))
local pal = assert(io.open(DIR .. "/pltt.txt", "w"))

local function sb2() return emu:read32(0x0300500C) end

emu:loadStateFile("/tmp/vo-m650/states/viridian.ss1")
frames(30)

-- FLAG_SYS_POKEDEX_GET
local sb1 = emu:read32(0x03005008)
local addr = sb1 + 0xEE0 + (0x829 // 8)
emu:write8(addr, emu:read8(addr) | (1 << (0x829 % 8)))
-- seen + caught bits for species 1, 2, 3, 10, 13, 16, 19, 21, 29, 32
do
  local names = { sb1 + 0x5F8, sb1 + 0x3A18, sb2() + 0x18 + 0x44, sb2() + 0x18 + 0x10 }
  for _, sp in ipairs({ 1, 2, 3, 10, 13, 16, 19, 21, 29, 32 }) do
    local n = sp - 1
    for _, base in ipairs(names) do
      local a = base + (n // 8)
      emu:write8(a, emu:read8(a) | (1 << (n % 8)))
    end
  end
  nav:write(string.format("seen1 @%08X seen2 @%08X seen @%08X owned @%08X\n",
    names[1], names[2], names[3], names[4]))
  nav:flush()
end
frames(20)

local field = {}
for k = 0, 255 do field[k + 1] = emu:read16(0x05000000 + k * 2) end

local i = 0
local function capture(tag)
  i = i + 1
  emu:screenshot(string.format("%s/dx_%04d.png", DIR, i))
  local n = 0
  pal:write(string.format("%d %d %s", i, emu:currentFrame(), tag))
  for k = 0, 255 do
    local v = emu:read16(0x05000000 + k * 2)
    if v ~= field[k + 1] then n = n + 1 end
    pal:write(string.format(" %04X", v))
  end
  pal:write(string.format(" %d", n))
  pal:write("\n")
  frames(1)
end
local function run(tag, n) for _ = 1, n do capture(tag) end end
local function key(tag, k, n)
  emu:addKey(k)
  for _ = 1, (n or 4) do capture(tag) end
  emu:clearKey(k)
end

key("START", C.GBA_KEY.START, 4)
run("startmenu", 60)
key("A1", C.GBA_KEY.A, 4)
run("dexentry", 200)
run("dexidle", 60)
-- The mode-select list first: its cursor is a plain highlight driven by
-- `ListMenu_ProcessInput` (JOY_REPT), so a held DOWN exposes the repeat
-- interval with nothing else moving on screen.
emu:addKey(C.GBA_KEY.DOWN)
run("listdown", 90)
emu:clearKey(C.GBA_KEY.DOWN)
run("listgap", 20)
-- Back to the top, then into the habitat submenu: the cursor starts on
-- NUMERICAL MODE, one DOWN lands on "Grassland POKeMON" (unlocked by the seen
-- bits) and A opens it. That submenu is the one place
-- `JOY_REPT(DPAD_LEFT/RIGHT)` is read (src/pokedex_screen.c:1628/1639).
emu:addKey(C.GBA_KEY.UP)
run("listup", 90)
emu:clearKey(C.GBA_KEY.UP)
run("settle", 20)
key("DOWN", C.GBA_KEY.DOWN, 4)
run("afterdown", 30)
key("A2", C.GBA_KEY.A, 4)
run("category", 200)
-- First RIGHT hold, captured frame by frame.
emu:addKey(C.GBA_KEY.RIGHT)
run("right1", 150)
emu:clearKey(C.GBA_KEY.RIGHT)
run("gap", 30)
emu:addKey(C.GBA_KEY.RIGHT)
run("right2", 120)
emu:clearKey(C.GBA_KEY.RIGHT)
run("tail", 30)

pal:close(); nav:close()
print("dex probe done, " .. i .. " frames dumped")
