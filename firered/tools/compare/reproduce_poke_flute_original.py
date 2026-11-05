#!/usr/bin/env python3
"""Original field Poke Flute tasks and status mask, with explicit host services.

The Awakening table has only ITEM3_SLEEP, so its out-of-battle item-effect
service calls the verbatim HealStatusConditions. Printers/windows/party storage
and music hardware are host services; this is not a complete GBA emulation.
"""
import argparse
import ast
import hashlib
import json
import random
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT, function

HOST = r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef uint8_t bool8; typedef uint16_t bool16;
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define SPECIES_NONE 0
#define MON_DATA_SPECIES 0
#define MON_DATA_STATUS 1
#define STATUS1_SLEEP 7
#define MAX_BATTLERS_COUNT 4
#define FONT_NORMAL 2
#define QL_EVENT_USED_ITEM 1
#define QL_STATE_PLAYBACK 2
#define MUS_DUMMY 0
struct Pokemon {u32 species,status;};
static struct Pokemon gPlayerParty[6];
static u8 gPlayerPartyCount,gQuestLogState;
static struct {bool8 inBattle;} gMain;
static struct {u32 status1;} gBattleMons[4];
static u16 gSpecialVar_ItemId=ITEM_POKE_FLUTE,sFanfareCounter;
static struct {void (*func)(u8);int data[16];} gTasks[1];
static void (*sMessageNextTask)(u8);
static u8 sMessageWindowId;
static int message,context,printer_left,printer_delay,prints,records,stops,starts,resumes,closed;
static const u8 gText_PlayedPokeFluteCatchy[]={0},gText_PlayedPokeFlute[]={1},gText_PokeFluteAwakenedMon[]={2};
static const struct {u16 songNum,duration;} sFanfares[12]={[FANFARE_POKE_FLUTE]={MUS_POKE_FLUTE,450}};
static int gMPlayInfo_BGM;
static void Task_ContinueTaskAfterMessagePrints(u8);
static void Task_PlayPokeFlute(u8);
static void Task_DisplayPokeFluteMessage(u8);
static bool8 HealStatusConditions(struct Pokemon*,u32,u32,u8);
static void Task_ReturnToBagFromContextMenu(u8 id){closed=1;gTasks[id].func=NULL;}
static void Task_ItemUse_CloseMessageBoxAndReturnToField(u8 id){closed=2;gTasks[id].func=NULL;}
static u32 GetMonData(struct Pokemon *m,int field,void *out){return field==MON_DATA_SPECIES?m->species:m->status;}
static void SetMonData(struct Pokemon *m,int field,const void *v){assert(field==MON_DATA_STATUS);m->status=*(const u32*)v;}
static bool8 ExecuteTableBasedItemEffect(struct Pokemon *m,u16 item,u8 index,u8 move){
    assert(item==ITEM_AWAKENING && !gMain.inBattle);
    return HealStatusConditions(m,index,STATUS1_SLEEP,MAX_BATTLERS_COUNT);
}
static void ItemUse_SetQuestLogEvent(int kind,void *mon,u16 item,u16 param){
    assert(kind==QL_EVENT_USED_ITEM && !mon && item==ITEM_POKE_FLUTE && param==65535);records++;
}
static void display(u8 id,u8 font,const u8 *text,void (*next)(u8),int field){
    assert(font==FONT_NORMAL);message=*text;context=field;printer_left=printer_delay;prints++;
    sMessageNextTask=next;sMessageWindowId=field?0:5;gTasks[id].func=Task_ContinueTaskAfterMessagePrints;
}
static void DisplayItemMessageInBag(u8 id,u8 font,const u8 *text,void (*next)(u8)){display(id,font,text,next,0);}
static void DisplayItemMessageOnField(u8 id,u8 font,const u8 *text,void (*next)(u8)){display(id,font,text,next,1);}
static bool16 RunTextPrinters_CheckActive(u8 window){if(printer_left)printer_left--;return printer_left!=0;}
static void m4aMPlayStop(void *p){stops++;}
static void m4aSongNumStart(u16 song){assert(song==MUS_POKE_FLUTE);starts++;}
static void m4aMPlayContinue(void *p){resumes++;}
#include "original-functions.c"
static uint64_t hash;
static void word(u32 n){for(int i=0;i<4;i++){hash^=(n>>(8*i))&255;hash*=UINT64_C(1099511628211);}}
static void snapshot(void){
    int phase=!gTasks[0].func?4:gTasks[0].func==Task_DisplayPokeFluteMessage?2:message==1?1:3;
    word(phase);word(message);word(context);word(printer_left);word(sFanfareCounter);
    word(prints);word(records);word(stops);word(starts);word(resumes);word(closed);word(gPlayerPartyCount);
    for(int i=0;i<6;i++)word(gPlayerParty[i].status);
}
int main(void){
    unsigned total;if(scanf("%u",&total)!=1)return 2;puts("[");
    for(unsigned row=0;row<total;row++){
        unsigned count,field,playback,delay;if(scanf("%u%u%u%u",&count,&field,&playback,&delay)!=4)return 3;
        memset(gTasks,0,sizeof(gTasks));memset(gPlayerParty,0,sizeof(gPlayerParty));
        for(int i=0;i<6;i++){unsigned status;if(scanf("%u",&status)!=1)return 4;gPlayerParty[i].status=status;gPlayerParty[i].species=i<count?1:0;}
        gTasks[0].data[3]=field;gQuestLogState=playback;printer_delay=delay;
        prints=records=stops=starts=resumes=closed=printer_left=sFanfareCounter=gPlayerPartyCount=0;
        hash=UINT64_C(14695981039346656037);FieldUseFunc_PokeFlute(0);snapshot();int frames=1;
        while(gTasks[0].func){gTasks[0].func(0);snapshot();frames++;assert(frames<2000);}
        printf("%s{\"frames\":%d,\"hash\":\"%016llx\",\"status\":[",row?",\n":"",frames,(unsigned long long)hash);
        for(int i=0;i<6;i++)printf("%s%u",i?",":"",gPlayerParty[i].status);
        printf("],\"records\":%d,\"prints\":%d,\"starts\":%d,\"resumes\":%d,\"closed\":%d}",records,prints,starts,resumes,closed);
    }
    puts("\n]");return 0;
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--decomp', type=Path, required=True)
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parents[2] / 'assets/poke_flute_native')
    a = parser.parse_args()
    names = {
        'src/pokemon.c': ['CalculatePlayerPartyCount', 'HealStatusConditions'],
        'src/sound.c': ['PlayFanfareByFanfareNum', 'WaitFanfare'],
        'src/item_use.c': ['FieldUseFunc_PokeFlute', 'Task_PlayPokeFlute', 'Task_DisplayPokeFluteMessage'],
        'src/menu_helpers.c': ['Task_ContinueTaskAfterMessagePrints'],
    }
    paths = list(names) + ['src/data/pokemon/item_effects.h', 'include/constants/items.h',
                         'include/constants/item_effects.h', 'include/constants/songs.h',
                         'include/constants/sound.h', 'src/strings.c', 'charmap.txt']
    sources = {p: (a.decomp/p).read_bytes() for p in paths}
    for p, raw in sources.items():
        assert raw == subprocess.check_output(['git', 'show', f'{COMMIT}:{p}'], cwd=a.decomp), p
    original = '\n\n'.join(function(sources[p].decode(), n) for p, funcs in names.items() for n in funcs)+'\n'
    effect = re.search(r'static const u8 sItemEffect_Awakening\[6\] = \{(.*?)\};', sources['src/data/pokemon/item_effects.h'].decode(), re.S)[1]
    assert effect.strip() == '[3] = ITEM3_SLEEP,'
    body = function(sources['src/pokemon.c'].decode(), 'PokemonUseItemEffects')
    assert '&& HealStatusConditions(mon, partyIndex, STATUS1_SLEEP, battleMonId) == 0)' in body
    constants = '\n'.join(re.search(r'^#define '+n+r'\s+\d+\b.*$', sources[p].decode(), re.M)[0] for p, ns in [
        ('include/constants/items.h', ['ITEM_AWAKENING', 'ITEM_POKE_FLUTE']),
        ('include/constants/songs.h', ['MUS_POKE_FLUTE']),
        ('include/constants/sound.h', ['FANFARE_POKE_FLUTE'])] for n in ns)+'\n'
    assert re.search(r'\[FANFARE_POKE_FLUTE\]\s*=\s*\{ MUS_POKE_FLUTE,\s+450 \}', sources['src/sound.c'].decode())
    a.out.mkdir(parents=True, exist_ok=True)
    (a.out/'original-functions.c').write_text(original)
    (a.out/'awakening-effect-source.c').write_text('static const u8 sItemEffect_Awakening[6] = {'+effect+'};\n\n'+body+'\n')
    (a.out/'host-oracle.c').write_text(constants+HOST)
    cases = []
    for count in range(7):
        for mask in range(1 << count):
            for field in [0, 1]:
                for playback in [0, 2]:
                    for delay in [0, 3]:
                        status = [(1+(i%7)) if mask & (1 << i) else [0,8,16,32,64,128][i] for i in range(6)]
                        cases.append(dict(count=count, field=field, playback=playback, delay=delay, status=status))
    rng = random.Random(338)
    # Raw status masks also check preservation of unrelated bits and unused slots.
    for _ in range(256):
        cases.append(dict(count=rng.randrange(7), field=rng.choice([0,1,2]), playback=rng.choice([0,2]), delay=rng.randrange(6), status=[rng.getrandbits(32) for _ in range(6)]))
    stream = [str(len(cases))]
    for c in cases:
        stream += list(map(str, [c['count'],c['field'],c['playback'],c['delay'],*c['status']]))
    results=[]
    with tempfile.TemporaryDirectory(prefix='firered-poke-flute-original-') as temp:
        for flags in [['-O0'], ['-O2'], ['-O1','-g','-fsanitize=address,undefined','-fno-omit-frame-pointer']]:
            executable = Path(temp)/str(len(results))
            subprocess.run(['cc','-std=c99',*flags,str(a.out/'host-oracle.c'),'-o',str(executable)],check=True)
            run=subprocess.run([str(executable)],input=(' '.join(stream)+'\n').encode(),capture_output=True,check=True)
            assert not run.stderr,run.stderr
            results.append(run.stdout)
    assert len(set(results)) == 1
    expected=json.loads(results[0])
    (a.out/'cases.json').write_text(json.dumps([dict(c,expected=e) for c,e in zip(cases,expected)],separators=(',',':'))+'\n')
    charmap=sources['charmap.txt'].decode()
    chars={m[1].replace(r"\'","'"):bytes.fromhex(m[2]) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b",charmap,re.M)}
    controls={m[1]:bytes.fromhex(m[2]) for m in re.finditer(r'^([A-Z_0-9]+)\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b',charmap,re.M)}
    for name,label in [('Catchy','gText_PlayedPokeFluteCatchy'),('Played','gText_PlayedPokeFlute'),('Awakened','gText_PokeFluteAwakenedMon')]:
        literal=re.search(r'const u8 '+label+r'\[\] = _\((".*?")\);',sources['src/strings.c'].decode())[1]
        text=ast.literal_eval(literal.replace(r'\p',r'\u00fb'))
        raw=b''.join(controls[c] if c else {'\n':b'\xfe','\xfb':b'\xfb'}.get(ch,chars.get(ch)) for c,ch in re.findall(r'\{([^}]+)\}|([^{}])',text))+b'\xff'
        (a.out/(name+'.bin')).write_bytes(raw)
    manifest=dict(commit=COMMIT,cases=len(cases),frames=sum(e['frames'] for e in expected),O0_O2_equal=True,ASan_UBSan_diagnostics=[],scope=__doc__,functions=names,
                  source_sha256={p:hashlib.sha256(b).hexdigest() for p,b in sources.items()},
                  sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(a.out.iterdir()) if p.name!='manifest.json'})
    (a.out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    print(json.dumps({k:manifest[k] for k in ['cases','frames','O0_O2_equal']}))


if __name__ == '__main__':
    main()
