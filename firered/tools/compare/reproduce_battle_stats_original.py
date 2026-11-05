#!/usr/bin/env python3
"""Execute original statistic increment and field battle setup functions."""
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


def extract(source, signature):
    start = source.index(signature + '\n{')
    brace = source.index('{', start)
    depth = 0
    for end in range(brace, len(source)):
        depth += (source[end] == '{') - (source[end] == '}')
        if not depth:
            return source[start:end+1]
    raise ValueError(signature)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('reference', type=Path)
    p.add_argument('--output', type=Path, default=ROOT / 'assets/battle_stats_native')
    args = p.parse_args()
    ref = args.reference
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ref).decode().strip() == PIN
    source = (ref / 'src/battle_setup.c').read_text()
    signatures = ['static void DoStandardWildBattle(void)', 'static void DoSafariBattle(void)',
                  'static void DoGhostBattle(void)', 'static void DoTrainerBattle(void)',
                  'void StartRoamerBattle(void)', 'void StartOldManTutorialBattle(void)',
                  'void StartScriptedWildBattle(void)', 'void StartMarowakBattle(void)',
                  'void StartLegendaryBattle(void)', 'void StartWildBattle(void)']
    bodies = {s: extract(source, s) for s in signatures}
    bodies['static void DoTrainerTowerBattle(void)'] = extract(
        (ref / 'src/trainer_tower.c').read_text(), 'static void DoTrainerTowerBattle(void)')
    bodies['void IncrementGameStat(u8 statId)'] = extract(
        (ref / 'src/overworld.c').read_text(), 'void IncrementGameStat(u8 statId)')
    definitions = {}
    for header in sorted((ref / 'include').rglob('*.h')):
        for match in re.finditer(r'^#define\s+([A-Z][A-Z0-9_]*)[ \t]+([^\n]+)', header.read_text(), re.M):
            definitions[match[1]] = match[2]
    needed = set()
    def need(name):
        if name in needed or name not in definitions:
            return
        needed.add(name)
        for dep in re.findall(r'\b[A-Z][A-Z0-9_]+\b', definitions[name]):
            need(dep)
    for name in re.findall(r'\b(?:BATTLE_TYPE_|B_TRANSITION_|MUS_|SPECIES_|MON_|NATURE_|ITEM_|CHALLENGE_TYPE_|GAME_STAT_)[A-Z0-9_]+\b|\bNUM_USED_GAME_STATS\b', '\n'.join(bodies.values())):
        need(name)
    constants = '\n'.join('#define ' + name + ' ' + definitions[name] for name in sorted(needed))
    transition_header = (ref / 'include/battle_transition.h').read_text()
    start = transition_header.index('enum {\n    B_TRANSITION_BLUR,')
    constants += '\n' + transition_header[start:transition_header.index('};', start)+2]
    stats_header = (ref / 'include/constants/game_stat.h').read_text()
    names = [name for name, _ in sorted(re.findall(r'^#define\s+(GAME_STAT_\w+)\s+(\d+)\s*$', stats_header, re.M), key=lambda p: int(p[1]))]
    assert len(names) == 52
    prefix = '''#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
''' + constants + '''
static u32 stats[256]; static u8 reads,writes,ids[2];
static u32 GetGameStat(u8 id) {reads++;return stats[id];}
static void SetGameStat(u8 id,u32 value) {if(writes>=2)abort();ids[writes++]=id;stats[id]=value;}
''' + bodies.pop('void IncrementGameStat(u8 statId)') + '''
static struct {void (*savedCallback)(void);} gMain;
static struct {struct {u8 mapGroup,mapNum;} location;} saveBlock;
#define gSaveBlock1Ptr (&saveBlock)
static struct {u8 challengeType;} floorData;
#define CURR_FLOOR floorData
static u32 gBattleTypeFlags; static u16 gTrainerBattleOpponent_A;
static struct {u8 bytes[100];} gEnemyParty[6];
static const u8 gText_Ghost[]={0};
static u8 safari,ghost,scope;
static void LockPlayerFieldControls(void) {}
static void FreezeObjectEvents(void) {}
static void StopPlayerAvatar(void) {}
static u8 GetWildBattleTransition(void) {return 0;}
static u8 GetTrainerBattleTransition(void) {return 0;}
static void CreateBattleStartTask(u8 transition,u16 music) {(void)transition;(void)music;}
static void CB2_EndWildBattle(void) {}
static void CB2_EndSafariBattle(void) {}
static void CB2_ReturnToFieldContinueScriptPlayMapMusic(void) {}
static void CB2_EndScriptedWildBattle(void) {}
static void CB2_EndMarowakBattle(void) {}
static void SetMonData(void *p,u32 id,const void *v) {(void)p;(void)id;(void)v;}
static u32 GetMonData(const void *p,u32 id) {(void)p;(void)id;return SPECIES_HO_OH;}
static void CreateMaleMon(void *p,u16 species,u8 level) {(void)p;(void)species;(void)level;}
static void CreateMonWithGenderNatureLetter(void *p,...) {(void)p;}
static u8 CheckBagHasItem(u16 item,u16 count) {(void)item;(void)count;return scope;}
static u8 GetSafariZoneFlag(void) {return safari;}
static u8 CheckSilphScopeInPokemonTower(u8 group,u8 num) {(void)group;(void)num;return ghost;}
static void BuildEnemyParty(void) {}
static void Task_DoTrainerTowerBattle(u8 id) {(void)id;}
static void CreateTask(void (*fn)(u8),u8 priority) {(void)fn;(void)priority;}
static void PlayMapChosenOrBattleBGM(u16 music) {(void)music;}
static void BattleTransition_StartOnField(u8 transition) {(void)transition;}
static u8 BattleSetup_GetBattleTowerBattleTransition(void) {return 0;}
'''
    increment_body = extract((ref / 'src/overworld.c').read_text(), 'void IncrementGameStat(u8 statId)')
    harness = prefix + '\n\n'.join(bodies.values()) + '''
static u32 read32(const u8 *p) {return p[0]|((u32)p[1]<<8)|((u32)p[2]<<16)|((u32)p[3]<<24);}
static void write32(u32 n) {for(unsigned i=0;i<4;i++)putchar((n>>(8*i))&255);}
int main(void) {
    u8 in[6];
    while(fread(in,1,6,stdin)==6) {
        for(unsigned i=0;i<256;i++)stats[i]=read32(in+2);
        reads=writes=0;ids[0]=ids[1]=255;safari=ghost=scope=0;
        if(in[0]==0) {
            IncrementGameStat(in[1]);write32(stats[in[1]]);putchar(reads);putchar(writes);
        } else {
            switch(in[1]) {
            case 0: StartWildBattle();break;
            case 1: ghost=1;StartWildBattle();break;
            case 2: safari=ghost=1;StartWildBattle();break;
            case 3: StartRoamerBattle();break;
            case 4: StartOldManTutorialBattle();break;
            case 5: StartScriptedWildBattle();break;
            case 6: StartMarowakBattle();break;
            case 7: scope=1;StartMarowakBattle();break;
            case 8: StartLegendaryBattle();break;
            case 9: DoTrainerBattle();break;
            case 10: floorData.challengeType=0;DoTrainerTowerBattle();break;
            case 11: floorData.challengeType=CHALLENGE_TYPE_DOUBLE;DoTrainerTowerBattle();break;
            default: abort();
            }
            putchar(writes);putchar(ids[0]);putchar(ids[1]);
            for(unsigned i=0;i<NUM_USED_GAME_STATS;i++)write32(stats[i]);
        }
    }
    return ferror(stdin)||ferror(stdout);
}
'''
    values = [0, 1, 999998, 999999, 1000000, 0xFFFFFE, 0xFFFFFF, 0x1000000, 0xFFFFFFFF]
    inc_input = b''.join(struct.pack('<BBI', 0, index, value) for index in range(256) for value in values)
    starts_input = b''.join(struct.pack('<BBI', 1, kind, value) for kind in range(12) for value in values)
    with tempfile.TemporaryDirectory(prefix='battle-stats-original-') as temp:
        c = Path(temp) / 'original.c'; exe = Path(temp) / 'original'; c.write_text(harness)
        subprocess.run(['cc', '-std=c99', '-O2', '-Wall', '-Wextra', '-Werror', str(c), '-o', str(exe)], check=True)
        inc_output = subprocess.check_output([str(exe)], input=inc_input)
        starts_output = subprocess.check_output([str(exe)], input=starts_input)
    assert len(inc_output) == 256 * len(values) * 6
    cases = b''.join(inc_input[i*6+1:i*6+6] + inc_output[i*6:i*6+6] for i in range(256*len(values)))
    kinds = ['wild', 'ghost', 'safari', 'roamer', 'old_man', 'scripted', 'marowak_hidden', 'marowak_scope', 'legendary', 'trainer', 'tower_single', 'tower_double']
    assert len(starts_output) == 12 * len(values) * 211
    starts = []
    for i, chunk in enumerate(starts_output[n:n+211] for n in range(0,len(starts_output),211)):
        starts.append(dict(kind=kinds[i//len(values)], before=values[i%len(values)],
                           calls=list(chunk[1:1+chunk[0]]), counts=list(struct.unpack('<52I', chunk[3:]))))
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / 'increments.bin.gz').write_bytes(gzip.compress(cases, mtime=0))
    (args.output / 'starts.json').write_text(json.dumps(dict(names=names, cases=starts), indent=2)+'\n')
    provenance = dict(reference_commit=PIN, increment_cases=256*len(values), increment_record_bytes=11,
                      increment_layout='u8 id; LE u32 before, after; u8 GetGameStat calls, SetGameStat calls',
                      start_cases=len(starts), values=values, names=names,
                      functions={name: hashlib.sha256(body.encode()).hexdigest() for name, body in bodies.items()},
                      increment_function_sha256=hashlib.sha256(increment_body.encode()).hexdigest(),
                      increments_sha256=hashlib.sha256(cases).hexdigest(),
                      adapters=['Get/SetGameStat expose declared decrypted statistic bank and record accesses',
                                'Field locks, tasks, music and mon creation use no-op facades',
                                'Safari, ghost/scope checks and tower challenge type use declared inputs',
                                'GetMonData supplies HO_OH; all constants resolved from original headers'],
                      scope='Complete original C statistic increment and field setup bodies executed on host. Counter writes and call IDs only; field tasks, rendering, battle flags/music/mon creation and ARM execution are outside the oracle scope.')
    (args.output / 'provenance.json').write_text(json.dumps(provenance, indent=2)+'\n')
    print(json.dumps(dict(increment_cases=provenance['increment_cases'], start_cases=len(starts))))


if __name__ == '__main__':
    main()
