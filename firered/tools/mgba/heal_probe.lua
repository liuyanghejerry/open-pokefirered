-- heal_probe.lua — the Center heal's own frames and OBJ palette (M649).
--
-- The oracle's Viridian savestate is built *before* the starter is picked, so
-- its party is empty and the nurse's `CalculatePlayerPartyCount` is 0. This
-- probe lifts a live party slot out of the lab savestate that has one
-- (`battle_oaks_lab_rival.ss1`, lv 5 — raw 0x64 bytes, exactly the fixture
-- trick `party_copy` uses) and writes it into the Viridian state's own
-- `gPlayerParty` (0x02024284, field_player_avatar.c's EWRAM static). Then
-- M647's route to the counter, and A-mashing while dumping, every frame: the
-- whole OBJ palette half of PLTT (0x05000200..0x050003FF) and a screenshot.
-- The flash writes `gPlttBufferFaded` (src/field_effect.c:937-985), which
-- lands in that RAM, so the ball's slot and its phase sequence come out with
-- no symbol table, and any frame can be measured offline.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/refprobe"
os.execute("mkdir -p " .. OUT)
local pal = assert(io.open(OUT .. "/heal_pltt.txt", "w"))
local st = assert(io.open(OUT .. "/heal_pos.txt", "w"))
local P = 0x02024284

local function note(tag)
  local sb = 0
  for _, a in ipairs({0x03005008, 0x0300500C}) do
    local q = emu:read32(a)
    if q >= 0x02000000 and q < 0x02040000 then sb = q break end
  end
  local g, n, x, y = 0, 0, 0, 0
  if sb ~= 0 then
    g = emu:read8(sb + 4) & 0xFF ; n = emu:read8(sb + 5) & 0xFF
    x = emu:read16(sb) ; y = emu:read16(sb + 2)
  end
  st:write(string.format("%s f=%d map=%d.%d pos=(%d,%d) tile=(%d,%d) slot0 lv=%d hp=%d/%d\n", tag,
    emu:currentFrame(), g, n, x, y, x//16, y//16,
    emu:read8(P + 0x54), emu:read16(P + 0x56), emu:read16(P + 0x58)))
  st:flush()
end

-- The fixture: read the lab state's live party slot 0, write it into the
-- Viridian state's own party array.
local mon = {}
emu:loadStateFile("/tmp/vo-m648b/states/battle_oaks_lab_rival.ss1")
frames(5)
for i = 0, 0x63 do mon[i] = emu:read8(P + i) end
st:write(string.format("fixture: slot0 lv=%d hp=%d/%d pid=%08X\n",
  mon[0x54], mon[0x56] | (mon[0x57] << 8), mon[0x58] | (mon[0x59] << 8),
  mon[0] | (mon[1] << 8) | (mon[2] << 16) | (mon[3] << 24)))
st:flush()

emu:loadStateFile("/tmp/vo-m648b/states/viridian.ss1")
frames(5)
for i = 0, 0x63 do emu:write8(P + i, mon[i]) end
frames(5)
note("fitted")

-- M647's route: ledge stops row 31, wall stops col 22, the map's east edge
-- stops col 41, then back west to the Center's door column.
hold(C.GBA_KEY.UP, 96); frames(30); note("up96")
hold(C.GBA_KEY.LEFT, 40); frames(30); note("left40")
hold(C.GBA_KEY.UP, 64); frames(30); note("up64")
hold(C.GBA_KEY.RIGHT, 400); frames(30); note("right400")
hold(C.GBA_KEY.LEFT, 240); frames(30); note("left240")
hold(C.GBA_KEY.B, 4); frames(30)
hold(C.GBA_KEY.UP, 64); frames(120); note("door")
hold(C.GBA_KEY.UP, 96); frames(20); note("at-counter")

-- Wait for the heal to start (the ball's own palette appearing in an OBJ
-- slot is the sprite being created: `gSpritePalette_PokeballGlow`, tag 4103),
-- mashing A until then; from there nothing else is pressed and every frame is
-- dumped, so the whole sequence has 1-frame resolution.
local function ball_palette_slot()
  for slot = 0, 15 do
    local base = 0x05000200 + slot * 32
    if emu:read16(base + 2 * 2) == 0x56D3 and emu:read16(base + 6 * 2) == 0x001F
       and emu:read16(base + 8 * 2) == 0x7FFF then
      return slot
    end
  end
  return nil
end

local started, startf = false, 0
local i = 0
while i < 900 do
  i = i + 1
  emu:screenshot(string.format("%s/hp_%03d.png", OUT, i))
  local f = emu:currentFrame()
  pal:write(string.format("%d %d %d", i, f, started and (f - startf) or -1))
  for a = 0x05000200, 0x050003FE, 2 do
    pal:write(string.format(" %04X", emu:read16(a)))
  end
  pal:write("\n")
  if not started then
    local slot = ball_palette_slot()
    if slot then
      started = true
      startf = f
      st:write(string.format("effect palette in OBJ slot %d at f=%d\n", slot, f))
      st:flush()
    end
  end
  if started and f - startf >= 230 then break end
  if not started and i % 20 == 10 then hold(C.GBA_KEY.A, 6) else frames(1) end
end
note("capture-end")
pal:close()
st:close()
print("heal probe done")
