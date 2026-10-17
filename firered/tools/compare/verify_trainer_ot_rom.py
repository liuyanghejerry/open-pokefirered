#!/usr/bin/env python3
"""Execute full original BPRE CreateMon with fixed PID/IV and OT policies.

Controlled Unicorn RAM, no field scheduler/VBlank or patched instructions.
Includes deliberately shiny first candidates and a two-rejection sequence.
"""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import struct
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3, UC_ARM_REG_SP, UC_ARM_REG_LR, UC_ARM_REG_PC

ROM_SHA1='41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'

def step(s): return (s*0x41c64e6d+0x6073)&0xffffffff
def candidate(s):
    a=step(s); b=step(a)
    return b, (a>>16)|((b>>16)<<16)
def shiny(ot,pid):
    x=ot^pid
    return (x>>16)^(x&65535)

def sample(rom):
    c=Uc(UC_ARCH_ARM,UC_MODE_THUMB)
    for a,n in [(0x08000000,0x1000000),(0x02000000,0x40000),(0x03000000,0x10000),(0x04000000,0x1000)]:c.mem_map(a,n)
    c.mem_write(0x08000000,rom)
    c.mem_write(0x03005008,struct.pack('<I',0x02014000))
    c.mem_write(0x0300500c,struct.pack('<I',0x02010000))
    c.mem_write(0x02010000,b'\xbb\xff')
    c.mem_write(0x0201000a,struct.pack('<I',0x12345678))
    count=[0]
    def hook(_cpu,address,_size,_data):
        if address==0x08044ec8:count[0]+=1
    c.hook_add(UC_HOOK_CODE,hook)
    inputs=[(s,p,t) for s in (0,1,0x1234,0xffffffff)
            for p in (0,0x88,0xabcd1234,0xffffffff) for t in (0,2)]
    _,first=candidate(1)
    inputs += [(1,first^delta,2) for delta in range(8)]
    for s in range(65536):
        after,a=candidate(s);_,b=candidate(after)
        if shiny(a,b)<8:
            inputs.append((s,a,2));break
    else:raise AssertionError('missing two-rejection seed')
    out=io.StringIO();w=csv.writer(out,lineterminator='\n')
    w.writerow(['seed','personality','ot_type','ot','rng','draws'])
    for seed,pid,ot_type in inputs:
        c.mem_write(0x03005000,struct.pack('<I',seed))
        c.mem_write(0x03007d00,struct.pack('<IIII',1,pid,ot_type,0))
        for reg,value in [(UC_ARM_REG_R0,0x0203f000),(UC_ARM_REG_R1,19),
            (UC_ARM_REG_R2,5),(UC_ARM_REG_R3,0 if ot_type==0 else 31),
            (UC_ARM_REG_SP,0x03007d00),(UC_ARM_REG_LR,0x08000001)]:c.reg_write(reg,value)
        count[0]=0;c.emu_start(0x0803da55,0x08000000,count=1000000)
        assert c.reg_read(UC_ARM_REG_PC)==0x08000000,(seed,pid,ot_type,hex(c.reg_read(UC_ARM_REG_PC)),count[0])
        personality,ot=struct.unpack('<II',c.mem_read(0x0203f000,8))
        rng=struct.unpack('<I',c.mem_read(0x03005000,4))[0]
        assert personality==pid
        if ot_type==0:assert (ot,rng,count[0])==(0x12345678,seed,0)
        else:
            expected=seed;draws=0
            while True:
                expected,want=candidate(expected);draws+=2
                if shiny(want,pid)>=8:break
            assert (ot,rng,count[0])==(want,expected,draws)
        w.writerow([seed,pid,ot_type,ot,rng,count[0]])
    assert count[0]>=6,'last case rejects two shiny candidates'
    return out.getvalue().encode()

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--rom',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
    rom=a.rom.read_bytes();assert hashlib.sha1(rom).hexdigest()==ROM_SHA1
    trace=sample(rom);assert trace==sample(rom)
    fixture=Path(__file__).resolve().parents[2]/'docs/regression-trainer-ot-rom/trace.csv'
    if fixture.exists():assert trace==fixture.read_bytes(),'do not overwrite fixed fixture'
    a.output.mkdir(parents=True,exist_ok=True);(a.output/'trace.csv').write_bytes(trace)
    report=dict(rom_sha1=ROM_SHA1,rows=41,trace_sha256=hashlib.sha256(trace).hexdigest(),repeated_identically=True,
        source_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),scope=__doc__.strip())
    (a.output/'verification.json').write_text(json.dumps(report,indent=2)+'\n')
    assert hashlib.sha1(a.rom.read_bytes()).hexdigest()==ROM_SHA1
    print(json.dumps(report))

if __name__=='__main__':main()
