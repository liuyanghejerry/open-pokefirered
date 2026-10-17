#!/usr/bin/env python3
"""Run original PokeballsTrail_Main; intercept FieldEffectStart to record arguments.

Original memcpy, Random and Main instructions execute unchanged. The effect
renderer is not executed; this oracle covers draw count and five spawn records.
No VBlank or full task scheduler is emulated.
"""
import argparse,csv,hashlib,io,json,struct
from pathlib import Path
from unicorn import Uc,UC_ARCH_ARM,UC_MODE_THUMB,UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0,UC_ARM_REG_SP,UC_ARM_REG_LR,UC_ARM_REG_PC
ROM_SHA1='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
def sample(rom):
 c=Uc(UC_ARCH_ARM,UC_MODE_THUMB)
 for addr,n in [(0x08000000,0x2000000),(0x02000000,0x40000),(0x03000000,0x10000)]:c.mem_map(addr,n)
 c.mem_write(0x08000000,rom)
 args=struct.unpack_from('<I',rom,0xd14d4)[0];draws=[0];spawns=[]
 def hook(cpu,addr,size,data):
  if addr==0x08044ec8:draws[0]+=1
  if addr==0x08083444:
   assert cpu.reg_read(UC_ARM_REG_R0)==45
   spawns.append(struct.unpack('<4i',cpu.mem_read(args,16)))
   cpu.reg_write(UC_ARM_REG_R0,0);cpu.reg_write(UC_ARM_REG_PC,cpu.reg_read(UC_ARM_REG_LR))
 c.hook_add(UC_HOOK_CODE,hook)
 out=io.StringIO();w=csv.writer(out,lineterminator='\n');w.writerow(['seed','rng','draws','ball','x','y','side','delay'])
 for seed in list(range(256))+[0x1234,0x12345678,0x80000000,0xffffffff]:
  c.mem_write(0x03005000,struct.pack('<I',seed));c.mem_write(0x0203f000,b'\0'*40)
  for reg,val in [(UC_ARM_REG_R0,0x0203f000),(UC_ARM_REG_SP,0x03007d00),(UC_ARM_REG_LR,0x08000001)]:c.reg_write(reg,val)
  draws[0]=0;spawns.clear();c.emu_start(0x080d144d,0x08000000,count=10000)
  assert c.reg_read(UC_ARM_REG_PC)==0x08000000
  rng=struct.unpack('<I',c.mem_read(0x03005000,4))[0];expected=(seed*0x41c64e6d+0x6073)&0xffffffff
  assert (rng,draws[0],len(spawns))==(expected,1,5)
  assert struct.unpack('<H',c.mem_read(0x0203f008,2))[0]==1
  for i,record in enumerate(spawns):
   side=((rng>>16)&1)^(i&1)
   assert record==([-16,256][side],i*32+16,side,[0,16,32,8,24][i])
   w.writerow([seed,rng,draws[0],i,*record])
 return out.getvalue().encode()
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--rom',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
 rom=a.rom.read_bytes();assert hashlib.sha1(rom).hexdigest()==ROM_SHA1
 trace=sample(rom);assert trace==sample(rom)
 fixture=Path(__file__).resolve().parents[2]/'docs/regression-trail-random-rom/trace.csv'
 if fixture.exists():assert trace==fixture.read_bytes()
 a.output.mkdir(parents=True,exist_ok=True);(a.output/'trace.csv').write_bytes(trace)
 r=dict(rom_sha1=ROM_SHA1,cases=260,rows=1300,repeated_identically=True,trace_sha256=hashlib.sha256(trace).hexdigest(),source_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),scope=__doc__.strip())
 (a.output/'verification.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r))
if __name__=='__main__':main()
