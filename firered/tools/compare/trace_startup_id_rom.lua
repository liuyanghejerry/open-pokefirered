-- Private BPRE ROM, existing OK-ready state copies. Snapshot before runFrame.
-- START moves the naming cursor to OK; A accepts naming/dialogue choices.
local states=assert(os.getenv('STARTUP_ID_STATES'))
local out=assert(io.open(assert(os.getenv('STARTUP_ID_OUT')),'w'))
assert(emu:read32(0x080000AC)==0x45525042,'BPRE required')
out:write('case,frame,rng,timer,control,generated_lower,trainer_id,a,start\n')
-- ID is a byte array at unaligned SB2+0xA. A GBA bus read32 there rotates
-- an aligned word; read the four stored bytes instead.
local function trainerId(sb2)
 return emu:read8(sb2+10)+emu:read8(sb2+11)*256+
   emu:read8(sb2+12)*65536+emu:read8(sb2+13)*16777216
end
for _,name in ipairs({'boy','girl','rival'}) do
 assert(emu:loadStateFile(states..'/'..name..'-ready.ss1'))
 for i=0,2499 do
  local phase=i%24
  if phase==0 then emu:addKey(C.GBA_KEY.START) end
  if phase==1 then emu:clearKey(C.GBA_KEY.START) end
  if phase==2 then emu:addKey(C.GBA_KEY.A) end
  if phase==6 then emu:clearKey(C.GBA_KEY.A) end
  local sb2=emu:read32(0x0300500c)
  out:write(string.format('%s,%d,%u,%u,%u,%u,%u,%u,%u\n',name,i,
    emu:read32(0x03005000),emu:read16(0x04000104),emu:read16(0x04000106),
    emu:read16(0x02020000),trainerId(sb2),
    phase>=2 and phase<6 and 1 or 0,phase==0 and 1 or 0))
  emu:runFrame()
 end
 emu:screenshot(assert(os.getenv('STARTUP_ID_SHOTS'))..'/'..name..'-final.png')
end
out:close()
