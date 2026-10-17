-- Controlled BPRE rev0 ROM function probe. An isolated ROM/savestate is
-- required. A temporary Thumb callback executes the retail function then
-- restores and runs the normal callback2; no ROM or battery data is patched.
-- CRY_STATE=<field ss1> CRY_OUT=<existing directory> CRY_MODE=0..12
-- /tmp/mgba-headless <isolated rom.gba> cry_timing_probe.lua
local state=assert(os.getenv("CRY_STATE")); local out=assert(os.getenv("CRY_OUT"))
local mode=tonumber(os.getenv("CRY_MODE") or "2")
local species=tonumber(os.getenv("CRY_SPECIES") or "1")
assert(emu:read32(0x080000AC)==0x45525042,"BPRE required")
local CB2=0x030030F4; local SCRATCH=0x0203F000; local RESULT=SCRATCH+0x100
local PLAY=0x08071F25; local FINISHED=0x080721A1; local DUCK=0x08072235
local COUNTER=0x02037ED0; local PLAYER=0x02037ECC; local SONGS=0x03006F00
local function valid_ram(p) return p>=0x02000000 and p<0x03008000 end
local function task_active()
 for p=0x03000000,0x03007FC0,4 do
  if emu:read32(p)==DUCK and emu:read8(p+4)==1 then return true end
 end
 return false
end
local function song_bytes()
 local n=0;for i=0,103 do if emu:read8(SONGS+i)~=0 then n=n+1 end end;return n
end
local saved_channel=0
local older_player=0
local file=assert(io.open(out.."/trace-"..species.."-"..mode..".tsv","w"))
file:write("frame\tkind\tspecies\tmode\tcounter\ttask\tplayer\tclock\tflags\tlinked\tenvelope\tsong_bytes\tpoll\tfrequency\twave_frequency\tcount\ttail_status\ttail_envelope\tsamples_per_vblank\tdiv_frequency\tolder_flags\tolder_linked\tchorus_linked\tchorus_frequency\n")
local function record(f,kind)
 local player=emu:read32(PLAYER); local track=valid_ram(player) and emu:read32(player+0x2C) or 0
 local channel=valid_ram(track) and emu:read32(track+0x20) or 0
 local linked=valid_ram(channel) and emu:read32(channel+0x2C)==track
 local env=linked and emu:read8(channel+9) or -1
 local chorus_track=valid_ram(track) and track+0x50 or 0
 local chorus_channel=valid_ram(chorus_track) and emu:read32(chorus_track+0x20) or 0
 local chorus_linked=valid_ram(chorus_channel) and emu:read32(chorus_channel+0x2C)==chorus_track
 if linked then saved_channel=channel end
 local sound=emu:read32(0x03007FF0)
 local older_track=valid_ram(older_player) and emu:read32(older_player+0x2C) or 0
 local older_channel=valid_ram(older_track) and emu:read32(older_track+0x20) or 0
 local older_linked=valid_ram(older_channel) and emu:read32(older_channel+0x2C)==older_track
 file:write(string.format("%d\t%s\t%d\t%d\t%d\t%d\t%08X\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d",f,kind,species,mode,
  emu:read8(COUNTER),task_active() and 1 or 0,player,valid_ram(player) and emu:read32(player+12) or 0,
  valid_ram(track) and emu:read8(track) or 0,linked and 1 or 0,env,song_bytes(),emu:read32(RESULT),linked and emu:read32(channel+32) or 0,
  linked and emu:read32(emu:read32(channel+36)+4) or 0,linked and emu:read32(channel+24) or 0,
  valid_ram(saved_channel) and emu:read8(saved_channel) or 0,
  valid_ram(saved_channel) and emu:read8(saved_channel+9) or -1,
  valid_ram(sound) and emu:read32(sound+16) or 0,valid_ram(sound) and emu:read32(sound+24) or 0,
  valid_ram(older_track) and emu:read8(older_track) or 0,older_linked and 1 or 0))
 file:write(string.format("\t%d\t%d\n",chorus_linked and 1 or 0,chorus_linked and emu:read32(chorus_channel+32) or 0))
 file:flush()
end
-- Literal loads are emitted with their actual aligned Thumb PC base.
local function callback(fn,r0,r1)
 local original=emu:read32(CB2);assert(original>=0x08000000 and original<0x09000000 and original%2==1,"callback2")
 local code={};local loads={}
 local function emit(op) code[#code+1]=op end
 local function load(reg,value) loads[#loads+1]={index=#code,value=value,reg=reg};emit(0) end
 local function call() emit(0x467A);emit(0x3205);emit(0x4696);emit(0x4718) end -- Thumb LR = return | 1
 emit(0xB510);load(0,r0);load(1,r1);load(3,fn);call();load(4,RESULT);emit(0x6020)
 load(0,CB2);load(1,original);emit(0x6001);load(3,original);call()
 emit(0xBC10);emit(0xBC01);emit(0x4700)
 if #code%2~=0 then emit(0x46C0) end
 local pool=SCRATCH+#code*2
 for i,l in ipairs(loads) do
  local address=pool+(i-1)*4; local pc=(SCRATCH+l.index*2+4)&~3
  local offset=(address-pc)//4;assert(offset>=0 and offset<256)
  code[l.index+1]=0x4800+l.reg*256+offset;emu:write32(address,l.value)
 end
 for i,op in ipairs(code) do emu:write16(SCRATCH+(i-1)*2,op) end
 emu:write32(RESULT,0xFFFFFFFF);emu:write32(CB2,SCRATCH|1);emu:runFrame()
 assert(emu:read32(CB2)==original,"callback did not restore")
end
emu:loadStateFile(state)
for i=0,0x103 do assert(emu:read8(SCRATCH+i)==0,"scratch is not unused") end
if os.getenv("CRY_OVERLAP")=="1" then
 callback(PLAY,1,0);older_player=emu:read32(PLAYER)
 for _=1,5 do emu:runFrame() end
end
callback(PLAY,species,mode);record(0,"play")
local done=nil
for f=1,200 do
 callback(FINISHED,0,0);record(f,"poll")
 if emu:read32(RESULT)==1 then done=f;break end
end
assert(done,"cry did not finish")
assert(song_bytes()==0,"IsCryFinished must clear both song records")
-- Follow the cleared tracks to see their actual post-clear lifetime.
for f=done+1,done+8 do emu:runFrame();record(f,"after") end
file:close();print(string.format("CRY species=%d mode=%d finished=%d",species,mode,done))
