-- BPRE rev0 hatch graphics probe. Run only with the no-audio headless driver
-- and an isolated ROM copy. The supplied checkpoint is loaded, never saved.
-- HATCH_STATE=<field ss1> HATCH_OUT=<directory> HATCH_SPECIES=25 HATCH_SEED=1
-- Bulk probes may set HATCH_PROBE_OPTIONS={species=<id>,capture=false} to
-- reuse this same original hatch path without exporting its screenshots.
local state = assert(os.getenv("HATCH_STATE"))
local out = assert(os.getenv("HATCH_OUT"))
local options = HATCH_PROBE_OPTIONS or {}
local species = tonumber(options.species or os.getenv("HATCH_SPECIES") or "25")
local seed = tonumber(os.getenv("HATCH_SEED") or "1")
local CB2, SCRATCH = 0x030030F4, 0x0203F000
local PARTY, SPRITES, HATCH = 0x02024284, 0x0202063C, 0x03000E74
local EGG_HATCH, ANIMATE = 0x08046FD5, 0x08047339
local function s16(a) local n=emu:read16(a); return n<32768 and n or n-65536 end
assert(emu:read32(0x080000AC) == 0x45525042, "BPRE required")
assert(emu:read8(0x080000BC) == 0, "revision 0 required")
-- Verify the retail special table and the loader's callback/pointer literals.
local function literal(address)
 local op=emu:read16(address);assert(op&0xF800==0x4800,"expected Thumb literal load")
 return emu:read32(((address+4)&~3)+(op&255)*4)
end
assert(emu:read32(0x0815FD60 + 194*4) == EGG_HATCH, "EggHatch special differs")
assert(literal(0x0804726C)==ANIMATE and literal(0x08047098)==HATCH,"loader differs")
assert(literal(0x08047426)==SPRITES and literal(0x0804748A)==PARTY,"scene arrays differ")
assert(emu:loadStateFile(state), "cannot load field checkpoint")
emu:clearKeys(0x3FF)

-- Preserve the checkpoint mon's identity/IVs/moves, prepare its encrypted
-- species and egg bit, then let the original AddHatchedMonToParty rebuild it.
local order = {
 {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
 {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
 {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
 {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}
local pid=emu:read32(PARTY); local key=pid~emu:read32(PARTY+4)
local words={}; for i=0,11 do words[i]=emu:read32(PARTY+32+i*4)~key end
local slots=order[pid%24+1]
assert((words[slots[1]*3]&0xFFFF)>0, "checkpoint needs a party mon")
words[slots[1]*3]=(words[slots[1]*3]&0xFFFF0000)|species
words[slots[4]*3+1]=words[slots[4]*3+1]|0x40000000
local checksum=0
for i=0,11 do
 local w=words[i]; checksum=(checksum+(w&0xFFFF)+(w>>16))&0xFFFF
 emu:write32(PARTY+32+i*4,w~key)
end
emu:write16(PARTY+28,checksum)
emu:write8(PARTY+19,(emu:read8(PARTY+19)&~1)|6)
emu:write16(0x020370C0,0) -- gSpecialVar_0x8004: party slot

-- One temporary Thumb callback calls the retail special, then restores and
-- runs the ordinary field callback. No replacement hatch implementation.
for i=0,255 do assert(emu:read8(SCRATCH+i)==0,"scratch is in use") end
local original=emu:read32(CB2)
assert(original>=0x08000001 and original<0x09000000 and original%2==1,"field callback")
local code,loads={},{}
local function emit(op) code[#code+1]=op end
local function load(reg,value) loads[#loads+1]={index=#code,value=value,reg=reg};emit(0) end
local function call() emit(0x467A);emit(0x3205);emit(0x4696);emit(0x4718) end
emit(0xB510);load(3,EGG_HATCH);call()
load(0,CB2);load(1,original);emit(0x6001);load(3,original);call()
emit(0xBC10);emit(0xBC01);emit(0x4700)
if #code%2~=0 then emit(0x46C0) end
local pool=SCRATCH+#code*2
for i,l in ipairs(loads) do
 local address=pool+(i-1)*4;local pc=(SCRATCH+l.index*2+4)&~3
 local offset=(address-pc)//4;assert(offset>=0 and offset<256)
 code[l.index+1]=0x4800+l.reg*256+offset;emu:write32(address,l.value)
end
for i,op in ipairs(code) do emu:write16(SCRATCH+(i-1)*2,op) end
emu:write32(CB2,SCRATCH|1)
for i=1,200 do
 if emu:read32(CB2)==ANIMATE then break end
 emu:runFrame()
end
assert(emu:read32(CB2)==ANIMATE,"hatch loader did not finish")
local h=emu:read32(HATCH)
assert(h>=0x02000000 and h<0x02040000 and emu:read8(h+2)==0,"animation entry")
assert(emu:read16(h+12)==species,"rebuilt species")
emu:write32(0x03005000,seed)
local file=assert(io.open(out.."/trace.csv","w"))
file:write("frame,phase,counter,egg_callback,egg_data0,egg_x2,mon_y,mon_y2,mon_visible,matrix,rng\n")
local ready=0
for frame=1,1200 do
 emu:runFrame()
 local egg=SPRITES+emu:read8(h)*0x44
 local mon=SPRITES+emu:read8(h+1)*0x44
 local matrix=(emu:read16(mon+2)>>9)&31
 file:write(string.format("%d,%d,%d,%u,%d,%d,%d,%d,%d,%d,%u\n",frame,
  emu:read8(h+2),emu:read8(h+3),emu:read32(egg+28),s16(egg+46),s16(egg+36),
  s16(mon+34),s16(mon+38),(emu:read8(mon+62)&4)==0 and 1 or 0,
  s16(0x07000006+matrix*32),emu:read32(0x03005000)))
 if options.capture~=false then emu:screenshot(string.format("%s/rom-%04d.png",out,frame)) end
 if emu:read8(h+2)==10 then ready=ready+1 end
 if ready==3 then file:close();print("hatch reached nickname menu: "..frame);return end
end
file:close();error("hatch never reached nickname menu")
