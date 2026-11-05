-- Continue the isolated, silent hatch probe through nickname entry/return.
-- HATCH_PROBE is the absolute path to egg_hatch_probe.lua; other variables
-- are shared with that probe. Cases: cursor, swap (default), pages, held, pulse.
-- HATCH_NAMING_TEMPLATE optionally selects another native naming template
-- before its Init callback, for the shared keyboard service timing check.
-- No supplied ROM/checkpoint/save is written.
dofile(assert(os.getenv("HATCH_PROBE")))
local out=assert(os.getenv("HATCH_OUT"))
local case=os.getenv("HATCH_NAMING_CASE") or "swap"
assert(case=="swap" or case=="cursor" or case=="pages" or case=="held" or case=="pulse","unknown naming case")
local template=tonumber(os.getenv("HATCH_NAMING_TEMPLATE") or "3")
assert(template>=0 and template<=4,"native naming template")
local expected=(case=="held" or case=="pulse") and "d5" or "bb"
local NAMING,CB2=0x0203998C,0x030030F4
local SET_NICKNAME=0x080472A1 -- CB2_EggHatchSetMonNickname, BPRE rev0
local schedules={
 swap={[55]=C.GBA_KEY.A,[60]=C.GBA_KEY.SELECT,[105]=C.GBA_KEY.A,
       [110]=C.GBA_KEY.B,[115]=C.GBA_KEY.START,[120]=C.GBA_KEY.A},
 cursor={[55]=C.GBA_KEY.A,[95]=C.GBA_KEY.B,[105]=C.GBA_KEY.A,
         [115]=C.GBA_KEY.START,[120]=C.GBA_KEY.A},
 pages={[55]=C.GBA_KEY.A,[60]=C.GBA_KEY.SELECT,[110]=C.GBA_KEY.SELECT,
        [160]=C.GBA_KEY.SELECT,[205]=C.GBA_KEY.START,[210]=C.GBA_KEY.A},
 held={[60]=C.GBA_KEY.SELECT,[115]=C.GBA_KEY.START,[120]=C.GBA_KEY.A},
 pulse={[60]=C.GBA_KEY.SELECT,[95]=C.GBA_KEY.A,[105]=C.GBA_KEY.A,
        [115]=C.GBA_KEY.START,[120]=C.GBA_KEY.A},
}
local function bytes(address,count)
 local result={}
 for i=0,count-1 do
  local b=emu:read8(address+i)
  if b==255 then break end
  result[#result+1]=string.format("%02x",b)
 end
 return table.concat(result)
end
local original=bytes(0x0202428C,10)
local saw_ready,saw_saved,saw_callback=false,false,false
local file=assert(io.open(out.."/naming-trace.csv","w"))
file:write("frame,callback,loader,phase,text,destination,nickname,rng,arrow_delay,arrow_phase,key_counter\n")
for frame=0,300 do
 local n=emu:read32(NAMING)
 local valid=n>=0x02000000 and n<0x02040000
 if frame==1 then
  assert(valid and emu:read8(n+0x1E2C)==3,"hatch requested nickname template")
  if template~=3 then emu:write8(n+0x1E2C,template) end
 end
 local phase=valid and emu:read8(n+0x1E10) or -1
 if phase==2 and frame<45 then
  saw_ready=true
  assert(bytes(n+0x1800,10)=="","holding YES must not type through fade-in")
 end
 if phase==6 then
  assert(bytes(0x02021D04,10)==original,"OK only schedules SaveInputText")
 end
 if phase==8 then
  saw_saved=true
  assert(bytes(0x02021D04,10)==expected,"SaveInputText writes the entered destination")
  assert(bytes(0x0202428C,10)==original,"party nickname must wait for callback")
 end
 if emu:read32(CB2)==SET_NICKNAME then
  saw_callback=true
  assert(n==0,"MainState_Exit frees naming before scheduling return")
  assert(bytes(0x0202428C,10)==original,"scheduled return has not committed yet")
 end
 if frame==104 and (case=="held" or case=="pulse") then
  assert(bytes(n+0x1800,10)==(case=="held" and "d5" or ""),
         "only a held key survives the callback's unsampled interval")
 end
 local arrow_delay,arrow_phase=-1,-1
 if valid and emu:read32(CB2)==0x0809FB71 then
  -- Track a real sprite callback clock independently of naming's state.
  -- DrawKeyboardPageOnDeck can still be executing after it writes state 2.
  local x=emu:read16(n+0x1E16)-5
  for slot=0,63 do
   local s=0x0202063C+slot*0x44
   if (emu:read8(s+62)&1)~=0 and emu:read16(s+32)==x and emu:read16(s+34)==56 then
    arrow_delay=emu:read16(s+46);arrow_phase=emu:read16(s+48);break
   end
  end
 end
 file:write(string.format("%d,%u,%d,%d,%s,%s,%s,%u,%d,%d,%d\n",frame,
  emu:read32(CB2),emu:read8(0x03003528),valid and emu:read8(n+0x1E10) or -1,
  valid and bytes(n+0x1800,10) or "",bytes(0x02021D04,10),bytes(0x0202428C,10),
  emu:read32(0x03005000),arrow_delay,arrow_phase,emu:read16(0x03003122)))
 emu:screenshot(string.format("%s/naming-%04d.png",out,frame))
 emu:clearKeys(0x3FF)
 -- Hold the YES press through loading/fade-in; only fresh presses after
 -- release may type. Each case exercises its keyboard path then confirms A.
 if frame<45 then emu:addKey(C.GBA_KEY.A)
 elseif case=="held" and frame>=95 and frame<=99 then emu:addKey(C.GBA_KEY.A)
 elseif schedules[case][frame] then emu:addKey(schedules[case][frame]) end
 emu:runFrame()
end
file:close()
assert(bytes(0x0202428C,10)==expected,"nickname callback must commit the entered name")
assert(emu:read32(NAMING)==0,"naming owner must be freed")
assert(saw_ready and saw_saved and saw_callback,"all naming ownership boundaries must run")
print("hatch nickname committed and naming owner freed")
