-- Sample real hatch-to-naming loading for every native species. Reuse the
-- original hatch probe, including cry/fanfare/text; a naming-entry save-state
-- omits those incoming CPU phases and gives different boundary crossings.
-- No audio device or caller-owned save is opened/written by the headless host.
local out=assert(os.getenv("HATCH_OUT"))
local probe=assert(os.getenv("HATCH_PROBE"))
local file=assert(io.open(out.."/loading.csv","w"))
file:write("species,gender,ready,pause_count,fade_start,loader_ready\n")
for species=1,411 do
 if species<252 or species>276 then -- unused Gen-II Unown placeholders
  HATCH_PROBE_OPTIONS={species=species,capture=false}
  dofile(probe)
  emu:addKey(C.GBA_KEY.A)
  emu:runFrame()
  local n=emu:read32(0x0203998C)
  assert(emu:read32(0x030030F4)==0x0809D9E1,"naming loader entry")
  local previous=emu:read16(0x03003122)
  local pauses,fade,loader=0,-1,-1
  for frame=2,60 do
   emu:runFrame()
   local counter=emu:read16(0x03003122)
   if counter==previous then pauses=pauses+1 end
   previous=counter
   local phase=emu:read8(n+0x1E10)
   if loader==-1 and emu:read32(0x030030F4)==0x0809FB71 then loader=frame end
   if fade==-1 and phase==1 then fade=frame end
   if phase==2 then
    file:write(string.format("%d,%d,%d,%d,%d,%d\n",species,
     emu:read16(n+0x1E36),frame,pauses,fade,loader))
    break
   end
   assert(frame<60,"naming did not finish loading")
  end
 end
 if species%20==0 then file:flush() end
end
HATCH_PROBE_OPTIONS=nil
file:close()
print("386 original hatch-to-naming loader profiles complete")
