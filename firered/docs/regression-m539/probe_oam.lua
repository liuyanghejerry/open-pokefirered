-- M539: read the OAM at the double battle's action-menu frame and print every
-- sprite whose position matches a battler mon (64x64 sprites sit at
-- centre-32: player-left (0,48), player-right (58,56)), plus the two healthbox
-- pieces, so the ROM's own hflip/affine/tile/palette choices are on the record.
local function r8(a) return emu:read8(a) & 0xFF end
local function r16(a) return emu:read16(a) & 0xFFFF end
local function run(n) for _ = 1, n do emu:runFrame() end end
local out = assert(io.open("/tmp/m539-oam.log", "w"))
local function log(s) out:write(s .. "\n"); out:flush(); print(s) end

emu:loadStateFile("/tmp/m539-work/states/double.ss1")
run(30)

local OAM = 0x07000000
log("idx  y    x    shape size  tile pal prio a0flaga1flip")
for i = 0, 127 do
  local a0 = r16(OAM + i*8)
  local a1 = r16(OAM + i*8 + 2)
  local a2 = r16(OAM + i*8 + 4)
  local y = a0 & 0xFF
  local rot = (a0 >> 8) & 3
  local dis = (a0 >> 9) & 1
  local x = a1 & 0x1FF
  local hf = (a1 >> 12) & 1
  local vf = (a1 >> 13) & 1
  local shape = (a0 >> 14) & 3
  local size = (a1 >> 14) & 3
  local tile = a2 & 0x3FF
  local pal = (a2 >> 12) & 0xF
  local prio = (a2 >> 10) & 3
  if dis == 0 and x < 240 and y < 160 and size >= 2 then
    -- only the big sprites (32x32 and up)
    log(string.format("%3d %4d %4d  %d %d  %4d %2d %d  %d %d,%d",
        i, y, x, shape, size, tile, pal, prio, rot, hf, vf))
  end
end
out:close()
print("oam probe done")
