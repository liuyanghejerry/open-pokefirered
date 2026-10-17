#!/usr/bin/env python3
"""BPRE rev0 startup arithmetic oracle (Python unicorn required).

Usage: python verify_startup_rng_rom.py ROM.gba output.json
Runs retail SeedRngAndSetTrainerId, InitPlayerTrainerId and GetDefaultName.
The virtual IO timer is supplied explicitly; this is NOT a live timing oracle.
The input ROM is read-only. Fixtures use rows [timer, final_rng, trainer_id].
"""
from pathlib import Path
import hashlib,json,struct,sys
from unicorn import Uc,UC_ARCH_ARM,UC_MODE_THUMB,UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0,UC_ARM_REG_R1,UC_ARM_REG_SP,UC_ARM_REG_LR,UC_ARM_REG_PC
rom=Path(sys.argv[1]).read_bytes();assert hashlib.sha1(rom).hexdigest()=='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
cpu=Uc(UC_ARCH_ARM,UC_MODE_THUMB)
for base,size in [(0x08000000,0x1000000),(0x02000000,0x40000),(0x03000000,0x10000),(0x04000000,0x1000)]:cpu.mem_map(base,size)
cpu.mem_write(0x08000000,rom);cpu.reg_write(UC_ARM_REG_SP,0x03008000)
rng=struct.unpack_from('<I',rom,0x44edc)[0];lower=struct.unpack_from('<I',rom,0x588)[0];sb2=0x02010000
cpu.mem_write(0x0300500c,struct.pack('<I',sb2));cpu.mem_write(0x03005008,struct.pack('<I',0x02014000))
def call(address,a=0,b=0):
 cpu.reg_write(UC_ARM_REG_R0,a);cpu.reg_write(UC_ARM_REG_R1,b);cpu.reg_write(UC_ARM_REG_LR,0x08000001)
 cpu.emu_start(address|1,0x08000000,count=10000);assert cpu.reg_read(UC_ARM_REG_PC)==0x08000000
 return cpu.reg_read(UC_ARM_REG_R0)
def u32(address):return struct.unpack('<I',cpu.mem_read(address,4))[0]
def u16(address):return struct.unpack('<H',cpu.mem_read(address,2))[0]
samples=[]
for seed in range(65536):
 cpu.mem_write(0x04000104,struct.pack('<HH',seed,0x80));cpu.mem_write(rng,struct.pack('<I',0xdeadbeef))
 call(0x08000564);assert u32(rng)==seed and u16(lower)==seed and u16(0x04000106)==0
 call(0x08054928)
 samples.append([seed,u32(rng),u32(sb2+10)])
 if seed%16384==0:print('seed',seed,flush=True)
# Force each Random()%19 result by choosing the predecessor state. Execute
# the actual default-name routine, including its sole Random and string copy.
names=[];mult=pow(0x41c64e6d,-1,1<<32)
for gender in [0,1]:
 for index in range(19):
  target=index<<16;initial=((target-0x6073)*mult)&0xffffffff
  cpu.mem_write(rng,struct.pack('<I',initial));cpu.mem_write(sb2+8,bytes([gender]));call(0x08131754)
  assert u32(rng)==target
  raw=bytes(cpu.mem_read(sb2,8)).split(b'\xff')[0]
  name=''.join(chr(b-0xbb+65) for b in raw)
  names.append({'gender':gender,'index':index,'name':name,'initial_rng':initial,'final_rng':target})
Path(sys.argv[2]).write_text(json.dumps({'rom_sha1':hashlib.sha1(rom).hexdigest(),'addresses':{'rng':rng,'generated_lower':lower,'seed_routine':0x08000564,'init_id':0x08054928,'get_default_name':0x08131754},'scope':'Retail CPU routine arithmetic and control flow; IO timer read explicitly supplied. No real timer/vblank timeline proof.','samples':samples,'names':names},separators=(',',':'))+'\n')
print('65536 seeds and trainer IDs;38 default names',flush=True)
