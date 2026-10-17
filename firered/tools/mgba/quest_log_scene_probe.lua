-- Read-only native Quest Log snapshot. Run only on an isolated BPRE ROM.
local state=assert(os.getenv("QL_STATE"))
local out=assert(os.getenv("QL_OUT"))
assert(emu:read32(0x080000AC)==0x45525042,"BPRE required")
emu:loadStateFile(state)
local sb=emu:read32(0x03005008)
assert(sb>=0x02000000 and sb+0x2CA0<0x02040000,"SaveBlock1 pointer")
local file=assert(io.open(out.."/scenes.bin","wb"))
for i=0,4*0x668-1 do file:write(string.char(emu:read8(sb+0x1300+i))) end
file:close()
-- Live SaveBlock1 flags/vars supply an independent boundary check. These
-- may change after a scene starts; the verifier reports differences instead
-- of assuming every live variable still equals the scene snapshot.
local live=assert(io.open(out.."/live-flags-vars.bin","wb"))
for i=0,0x120-1 do live:write(string.char(emu:read8(sb+0xEE0+i))) end
for i=0,0x200-1 do live:write(string.char(emu:read8(sb+0x1000+i))) end
live:close()
local backups=assert(io.open(out.."/live-scene-backups.bin","wb"))
for i=0,1 do backups:write(string.char(emu:read8(sb+0x32+i))) end
for i=0,99 do backups:write(string.char(emu:read8(sb+0x63A+i))) end
backups:close()
for i=0,3 do
 local p=sb+0x1300+i*0x668
 print(string.format("QL scene=%d start=%d map=%d.%d warp=%d x=%d y=%d",i,
  emu:read8(p),emu:read8(p+1),emu:read8(p+2),emu:read8(p+3),emu:read16(p+4),emu:read16(p+6)))
end
