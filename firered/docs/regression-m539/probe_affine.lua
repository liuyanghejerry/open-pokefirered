-- M539: both player mons are rot/scale OBJs (OAM attr0 bits 8-9 = 1). Read
-- their affine parameter index and 2x2 matrix, plus the healthbox sprites'
-- entries, to see whether the ROM's right-hand mon uses a different matrix.
local function r8(a) return emu:read8(a) & 0xFF end
local function r16(a) return emu:read16(a) & 0xFFFF end
local function s16(v) if v >= 0x8000 then return v - 0x10000 end return v end
local function run(n) for _ = 1, n do emu:runFrame() end end
local out = assert(io.open("/tmp/m539-affine.log", "w"))
local function log(s) out:write(s .. "\n"); out:flush(); print(s) end

emu:loadStateFile("/tmp/m539-work/states/double.ss1")
run(30)
local OAM = 0x07000000
for i = 0, 127 do
  local a0 = r16(OAM + i*8)
  local a1 = r16(OAM + i*8 + 2)
  local a2 = r16(OAM + i*8 + 4)
  local y, x = a0 & 0xFF, a1 & 0x1FF
  local affine = (a0 >> 8) & 1
  if affine == 1 and (a0 >> 9) & 1 == 0 then
    local idx = (a1 >> 9) & 0x1F
    local base = OAM + 6 + idx * 8 * 4
    local pa = s16(r16(base)); local pb = s16(r16(base + 8))
    local pc = s16(r16(base + 16)); local pd = s16(r16(base + 24))
    log(string.format("sprite %3d at (%3d,%3d) tile %4d pal %d: paramIdx %2d PA %5d PB %5d PC %5d PD %5d",
        i, x, y, a2 & 0x3FF, (a2 >> 12) & 0xF, idx, pa, pb, pc, pd))
  end
end
-- and the OAM+6 region raw for the record
local parts = {}
for k = 0, 31 do parts[#parts+1] = string.format("%04X", r16(OAM + 6 + k*2)) end
log("OAM[3..34] affine params: " .. table.concat(parts, " "))
out:close()
print("affine probe done")
