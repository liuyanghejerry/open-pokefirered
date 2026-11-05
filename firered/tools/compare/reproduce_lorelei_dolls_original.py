#!/usr/bin/env python3
"""Run original Lorelei doll flag logic against every eight-flag input mask."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PIN = '037335f4c725d7c9aecdac87066f2002b4bd7e14'

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('reference', type=Path)
    p.add_argument('--output', type=Path, default=ROOT / 'assets/lorelei_dolls_native')
    args = p.parse_args()
    assert subprocess.check_output(['git','rev-parse','HEAD'], cwd=args.reference).decode().strip() == PIN
    source = (args.reference / 'src/field_specials.c').read_text()
    begin = source.index('void UpdateLoreleiDollCollection(void)')
    brace = source.index('{', begin)
    depth = 0
    for end in range(brace, len(source)):
        depth += (source[end] == '{') - (source[end] == '}')
        if depth == 0:
            body = source[begin:end + 1]
            break
    flags = re.findall(r'FlagClear\((FLAG_\w+)\)', body)
    assert len(flags) == 8
    headers = '\n'.join((args.reference / ('include/constants/' + n + '.h')).read_text() for n in ['flags','game_stat'])
    defines = []
    for name in ['GAME_STAT_ENTERED_HOF'] + flags:
        m = re.search(r'^#define\s+' + name + r'\s+(0x[0-9A-Fa-f]+|[0-9]+)\b', headers, re.M)
        assert m, name
        defines.append('#define ' + name + ' ' + m[1])
    harness = '#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\ntypedef uint32_t u32;\n' + '\n'.join(defines)
    harness += '\nstatic u32 count; static unsigned mask, calls;\nstatic const unsigned ids[8]={' + ','.join(flags) + '};\n'
    harness += '''static u32 GetGameStat(unsigned id) { if(id!=GAME_STAT_ENTERED_HOF) abort(); return count; }
static void FlagClear(unsigned id) { unsigned i; for(i=0;i<8;i++) if(ids[i]==id) {mask&=~(1u<<i);calls|=1u<<i;return;} abort(); }
'''
    harness += body + '''
int main(void) { unsigned char in[5]; while(fread(in,1,5,stdin)==5) {
count=(u32)in[0]|((u32)in[1]<<8)|((u32)in[2]<<16)|((u32)in[3]<<24);mask=in[4];calls=0;
UpdateLoreleiDollCollection();putchar(mask);putchar(calls);
} return ferror(stdin)||ferror(stdout); }
'''
    counts = list(range(226)) + [999999,1000000,0xffffffff]
    inputs = b''.join(struct.pack('<IB', count, mask) for count in counts for mask in range(256))
    with tempfile.TemporaryDirectory(prefix='lorelei-original-') as temp:
        c = Path(temp) / 'original.c'; exe = Path(temp) / 'original'; c.write_text(harness)
        subprocess.run(['cc','-std=c99','-O2','-Wall','-Wextra','-Werror',str(c),'-o',str(exe)], check=True)
        output = subprocess.check_output([str(exe)], input=inputs)
    assert len(output) == len(inputs) // 5 * 2
    cases = b''.join(inputs[i*5:i*5+5] + output[i*2:i*2+2] for i in range(len(output)//2))
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output/'cases.bin.gz').write_bytes(gzip.compress(cases, mtime=0))
    provenance = {'reference_commit':PIN,'function':'UpdateLoreleiDollCollection','source':'src/field_specials.c','function_sha256':hashlib.sha256(body.encode()).hexdigest(),'cases':len(output)//2,'record_bytes':7,'layout':'u32 little-endian clears, u8 initial hidden mask, u8 final hidden mask, u8 original FlagClear call mask','flags':flags,'counts':counts,'cases_sha256':hashlib.sha256(cases).hexdigest(),'adapters':['GetGameStat returns declared counter','FlagClear updates an eight-flag mask and records calls'],'scope':'Original complete C function executed on host; not ARM, full game, map loader or renderer execution.'}
    (args.output/'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
    print(json.dumps({'cases':provenance['cases'],'sha256':provenance['cases_sha256']}))

if __name__ == '__main__':
    main()
