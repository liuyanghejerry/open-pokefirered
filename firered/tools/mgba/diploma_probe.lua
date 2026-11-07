-- BPRE rev0 diploma oracle. Declared initial fixture: isolated ROM/state,
-- chosen name and caught/seen bits, then the retail CB2_ShowDiploma. No
-- ordinary-save progress claim; no saveState/saveFile and no audio device.
local state=assert(os.getenv('DIPLOMA_STATE'))
local out=assert(os.getenv('DIPLOMA_OUT'))
local national=os.getenv('DIPLOMA_NATIONAL')=='1'
local CB2=0x030030F4
local DIPLOMA=0x0203AB48
assert(emu:read32(0x080000AC)==0x45525042 and emu:read8(0x080000BC)==0)
assert(emu:read32(0x0815FD60+264*4)==0x080CA619,'ShowDiploma special')
assert(emu:read32(0x080CA62C)==0x080F4C11,'ShowDiploma callback literal')
assert(emu:loadStateFile(state))
emu:clearKeys(0x3ff)
for _=1,60 do emu:runFrame() end
local sb1,sb2=emu:read32(0x03005008),emu:read32(0x0300500C)
assert(sb1>=0x02000000 and sb1<0x02040000 and sb2>=0x02000000 and sb2<0x02040000)
local name=national and {0xC6,0xBF,0xBB,0xC0,0xFF} or {0xCC,0xBF,0xBE,0xFF}
if os.getenv('DIPLOMA_NAME_HEX') then
 name={};for byte in os.getenv('DIPLOMA_NAME_HEX'):gmatch('%x%x') do name[#name+1]=tonumber(byte,16) end
 name[#name+1]=255
end
for i=0,7 do emu:write8(sb2+i,name[i+1] or 0xFF) end
for _,base in ipairs({sb2+0x28,sb2+0x5C,sb1+0x5F8,sb1+0x3A18}) do
 for i=0,51 do emu:write8(base+i,0) end
 for number=1,(national and 386 or 150) do
  local i=number-1; local a=base+i//8
  emu:write8(a,emu:read8(a)|(1<<(i%8)))
 end
end
-- The pointer literal is checked above; no replacement scene or text code.
emu:write32(CB2,0x080F4C11)
local trace=assert(io.open(out..'/trace.csv','w'))
trace:write('frame,callback,main,gfx,init,palette0,palette_text_ink\n')
for frame=0,500 do
 emu:clearKeys(0x3ff)
 -- A remains held through initialization, fanfare and ready. It must not
 -- count as a fresh input after the fanfare. B/START also cannot dismiss.
 if frame<=420 then emu:addKey(C.GBA_KEY.A)
 elseif frame==423 then emu:addKey(C.GBA_KEY.B)
 elseif frame==425 then emu:addKey(C.GBA_KEY.START)
 elseif frame==431 then emu:addKey(C.GBA_KEY.A) end
 emu:runFrame()
 local p=emu:read32(DIPLOMA)
 if p~=0 then
  assert(p>=0x02000000 and p<0x02040000)
  trace:write(string.format('%d,%u,%d,%d,%d,%d,%d\n',frame,emu:read32(CB2),
   emu:read8(p),emu:read8(p+1),emu:read8(p+2),emu:read16(0x05000000),
   emu:read16(0x050001E4)))
  if frame==430 then
   assert(emu:read8(p)==1,'B/START/held A must leave input ready')
   emu:screenshot(out..'/ready.png')
   local file=assert(io.open(out..'/palette.bin','wb'))
   for i=0,511 do file:write(string.char(emu:read8(0x05000000+i))) end
   file:close()
  end
 elseif frame>431 then
  trace:close();print('Diploma teardown frame '..frame);return
 end
end
trace:close();error('diploma never tore down')
