#!/usr/bin/env python3
"""Execute the original single-player fan decay special and its C callees."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile

PIN = '037335f4c725d7c9aecdac87066f2002b4bd7e14'
ROOT = Path(__file__).resolve().parents[2]


def function(source, signature):
    start = source.index(signature + '\n{')
    brace = source.index('{', start)
    depth = 0
    for end in range(brace, len(source)):
        depth += (source[end] == '{') - (source[end] == '}')
        if depth == 0:
            return source[start:end + 1]
    raise ValueError(signature)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference', type=Path)
    parser.add_argument('--output', type=Path, default=ROOT / 'assets/fan_club_decay_native')
    args = parser.parse_args()
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=args.reference).decode().strip() == PIN
    source = (args.reference / 'src/trainer_fan_club.c').read_text()
    signatures = [
        'static u16 GetNumFansOfPlayerInTrainerFanClub(struct TrainerFanClub *fanClub)',
        'static u8 PlayerLoseRandomTrainerFan(struct TrainerFanClub *fanClub)',
        'static void TryLoseFansFromPlayTime(struct TrainerFanClub *fanClub)',
        'void Script_TryLoseFansFromPlayTime(void)',
    ]
    bodies = {name: function(source, name) for name in signatures}
    random_body = function((args.reference / 'src/random.c').read_text(), 'u16 Random(void)')
    random_header = (args.reference / 'include/random.h').read_text()
    random_macros = '\n'.join(line for line in random_header.splitlines()
                             if line.startswith(('#define RAND_MULT ', '#define ISO_RANDOMIZE1(')))
    var_header = (args.reference / 'include/constants/vars.h').read_text()
    var_macros = '\n'.join(re.search(r'^#define\s+' + name + r'\s+[^\n]+', var_header, re.M)[0]
                           for name in ['VAR_FANCLUB_FAN_COUNTER', 'VAR_FANCLUB_LOSE_FAN_TIMER'])
    layout = source[source.index('struct TrainerFanClub\n'):source.index('static void TryLoseFansFromPlayTimeAfterLinkBattle')]
    harness = '''#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
''' + (args.reference / 'include/constants/trainer_fan_club.h').read_text()
    harness += '\n' + var_macros + '\n' + layout + '\n' + random_macros + '''
static u32 gRngValue, draws;
#define Random OriginalRandom
''' + random_body + '''
#undef Random
static u16 Random(void) { draws++; return OriginalRandom(); }
static struct TrainerFanClub fan;
static u16 loseTimer;
static struct {u16 playTimeHours;} saveBlock;
#define gSaveBlock2Ptr (&saveBlock)
static void *GetVarPointer(u16 id) {if(id!=VAR_FANCLUB_FAN_COUNTER) abort();return &fan;}
static u16 VarGet(u16 id) {if(id!=VAR_FANCLUB_LOSE_FAN_TIMER) abort();return loseTimer;}
static void VarSet(u16 id,u16 value) {if(id!=VAR_FANCLUB_LOSE_FAN_TIMER) abort();loseTimer=value;}
''' + '\n\n'.join(bodies.values()) + '''
static u16 read16(const u8 *p) {return p[0]|((u16)p[1]<<8);}
static u32 read32(const u8 *p) {return read16(p)|((u32)read16(p+2)<<16);}
static void write16(u16 n) {putchar(n&255);putchar(n>>8);}
static void write32(u32 n) {write16(n&65535);write16(n>>16);}
int main(void) {
    if(sizeof(fan)!=2) abort();
    u8 in[10];
    while(fread(in,1,sizeof(in),stdin)==sizeof(in)) {
        fan.timer=in[0]&127;fan.gotInitialFans=in[0]>>7;fan.fanFlags=in[1];
        saveBlock.playTimeHours=read16(in+2);loseTimer=read16(in+4);gRngValue=read32(in+6);draws=0;
        Script_TryLoseFansFromPlayTime();
        write16(fan.timer|((u16)fan.gotInitialFans<<7)|((u16)fan.fanFlags<<8));
        write16(loseTimer);write32(gRngValue);write32(draws);
    }
    return ferror(stdin)||ferror(stdout);
}
'''
    times = [(0, 0), (11, 0), (12, 0), (13, 0), (24, 0), (25, 0), (48, 0),
             (998, 0), (999, 0), (1000, 0), (12, 1), (12, 13), (998, 999), (0, 65535)]
    seeds = [0, 1, 2, 3, 0x12345678, 0x80000000, 0xFFFFFFFE, 0xFFFFFFFF]
    inputs = b''.join(struct.pack('<HHHI', (mask << 8) | low, hours, timer, seed)
                      for mask in range(256) for low in [0, 127, 128, 255]
                      for hours, timer in times for seed in seeds)
    with tempfile.TemporaryDirectory(prefix='fan-club-original-') as temp:
        c = Path(temp) / 'original.c'
        exe = Path(temp) / 'original'
        c.write_text(harness)
        subprocess.run(['cc', '-std=c99', '-O2', '-Wall', '-Wextra', '-Werror', str(c), '-o', str(exe)], check=True)
        output = subprocess.check_output([str(exe)], input=inputs)
    count = len(inputs) // 10
    assert len(output) == count * 12
    cases = b''.join(inputs[i*10:i*10+10] + output[i*12:i*12+12] for i in range(count))
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / 'cases.bin.gz').write_bytes(gzip.compress(cases, mtime=0))
    provenance = dict(reference_commit=PIN, source='src/trainer_fan_club.c', cases=count,
                      record_bytes=22, layout='LE: input u16 counter, hours, timer; u32 seed; output u16 counter, timer; u32 seed, RNG draws',
                      functions={name: hashlib.sha256(body.encode()).hexdigest() for name, body in bodies.items()},
                      random_function_sha256=hashlib.sha256(random_body.encode()).hexdigest(),
                      cases_sha256=hashlib.sha256(cases).hexdigest(), times=times, seeds=seeds,
                      adapters=['Var pointer exposes original two-byte bitfield', 'VarGet/Set expose declared lose-fan timer',
                                'SaveBlock exposes declared playTimeHours', 'Random symbol alias wraps unchanged original Random to count calls'],
                      scope='Complete original C special, decay, count, random-loss and Random functions executed on host; not ARM, map loader, renderer or full game.')
    (args.output / 'provenance.json').write_text(json.dumps(provenance, indent=2) + '\n')
    print(json.dumps(dict(cases=count, sha256=provenance['cases_sha256'])))


if __name__ == '__main__':
    main()
