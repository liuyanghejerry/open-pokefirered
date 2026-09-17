-- heal_state.lua — where the heal probe actually is (M649).
-- Reads gSaveBlock1Ptr, the player's position, the map, the party count and
-- the live OBJ palette entries as the drive walks to the Center's counter.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = assert(io.open("/tmp/refprobe/heal_state.txt", "w"))

local function s1ptr()
  for _, a in ipairs({0x0300500C, 0x03005008}) do
    local p = emu:read32(a)
    if p >= 0x02000000 and p < 0x02040000 then
      local g = emu:read8(p + 4) & 0xFF
      local n = emu:read8(p + 5) & 0xFF
      if g < 40 and n < 250 then return p, g, n end
    end
  end
  return nil
end
local function state(tag)
  local p, g, n = s1ptr()
  if not p then out:write(tag .. " no saveblock\n"); out:flush(); return end
  local x = emu:read16(p + 0)
  local y = emu:read16(p + 2)
  local cnt = emu:read8(p + 0x34)
  out:write(string.format("%s f=%d map=%d.%d pos=(%d,%d) tile=(%d,%d) party=%d\n",
    tag, emu:currentFrame(), g, n, x, y, x//16, y//16, cnt))
  for i = 1, 8 do
    out:write(string.format("    lvl%d=%d hp=%d", i, emu:read8(p+0x38+(i-1)*0x64+0x54), emu:read16(p+0x38+(i-1)*0x64+0x56)))
  end
  out:write("\n"); out:flush()
end

emu:loadStateFile("/tmp/vo-m637/states/viridian.ss1")
frames(30)
state("after-load")
hold(C.GBA_KEY.UP, 96); frames(30); state("up96")
hold(C.GBA_KEY.LEFT, 40); frames(30); state("left40")
hold(C.GBA_KEY.UP, 64); frames(30); state("up64")
hold(C.GBA_KEY.RIGHT, 400); frames(30); state("right400")
hold(C.GBA_KEY.LEFT, 240); frames(30); state("left240")
hold(C.GBA_KEY.B, 4); frames(30); state("b4")
hold(C.GBA_KEY.UP, 32); frames(60); state("up32-door")
hold(C.GBA_KEY.UP, 64); frames(20); state("up64-counter")
for i = 1, 12 do
  hold(C.GBA_KEY.A, 6); frames(40); state("A" .. i)
end
out:close()
print("state probe done")
