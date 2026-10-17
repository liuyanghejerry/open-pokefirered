-- Private BPRE ROM only. Requires mGBA Lua and existing OK-ready savestates.
-- Run: RNG_TRACE_STATES=/path/to/states RNG_TRACE_OUT=/path/to/trace.csv
--      mgba-headless /path/to/rom.gba trace_naming_rng_rom.lua
-- Snapshots precede runFrame, as in the naming-return visual comparisons.
local states=assert(os.getenv('RNG_TRACE_STATES'))
local output=assert(io.open(assert(os.getenv('RNG_TRACE_OUT')),'w'))
assert(emu:read32(0x080000AC)==0x45525042,'BPRE required')
output:write('case,frame,rng,timer,control,generated_lower,trainer_id\n')
-- SaveBlock2 stores ID bytes at unaligned +0xA. Avoid GBA read32 rotation.
local function trainerId(sb2)
 return emu:read8(sb2+10)+emu:read8(sb2+11)*256+
   emu:read8(sb2+12)*65536+emu:read8(sb2+13)*16777216
end
for _,name in ipairs({'boy','girl','rival'}) do
 assert(emu:loadStateFile(states..'/'..name..'-ready.ss1'))
 for i=0,399 do
  if i==15 then emu:addKey(C.GBA_KEY.A) end
  if i==16 then emu:clearKey(C.GBA_KEY.A) end
  local sb2=emu:read32(0x0300500c)
  output:write(string.format('%s,%d,%u,%u,%u,%u,%u\n',name,i,
    emu:read32(0x03005000),emu:read16(0x04000104),emu:read16(0x04000106),
    emu:read16(0x02020000),trainerId(sb2)))
  emu:runFrame()
 end
end
output:close()
