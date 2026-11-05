#!/usr/bin/env python3
"""Extract Rare Candy strings and execute original stat-window layout functions."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_tm_field_context_original import function, COMMIT


def parent_oracle(r, o):
    src = (r / 'src/party_menu.c').read_text()
    assert src.encode() == subprocess.check_output(['git', 'show', f'{COMMIT}:src/party_menu.c'], cwd=r)
    names = ['Task_DisplayLevelUpStatsPg1', 'Task_DisplayLevelUpStatsPg2', 'Task_TryLearnNewMoves',
             'Task_TryLearningNextMove', 'Task_TryLearningNextMoveAfterText',
             'Task_DoLearnedMoveFanfareAfterText', 'Task_LearnNextMoveOrClosePartyMenu']
    d = o / 'parent'; d.mkdir(exist_ok=True)
    (d / 'original-functions.c').write_text('\n\n'.join(function(src, n) for n in names) + '\n')
    prototypes = '\n'.join('static void %s(u8);' % n for n in names)
    facade = r'''
#include <stdio.h>
#include <stdint.h>
typedef uint8_t u8;typedef uint16_t u16;
#define FALSE 0
#define TRUE 1
#define A_BUTTON 1
#define B_BUTTON 2
#define JOY_NEW(n) (gMain.newKeys&(n))
#define SE_SELECT 5
#define MUS_LEVEL_UP 258
#define MOVE_NONE 0
#define MON_HAS_MAX_MOVES 65535
#define MON_ALREADY_KNOWS_MOVE 65534
#define LEARN_VIA_LEVEL_UP 0
#define LEARN_VIA_TUTOR 1
typedef void (*TaskFunc)(u8);
struct Pokemon {int unused;};
static struct Pokemon gPlayerParty[6];
static struct {TaskFunc func;} gTasks[1];
static struct {int slotId,learnMoveMethod;} gPartyMenu;
static struct {int newKeys;} gMain;
static int busy,printer,learn,target,page,removed,tried,sound,fanfare,terminal;
static int gSpecialVar_Result;
static int WaitFanfare(int stop){return !busy;}
static int IsFanfareTaskInactive(void){return !busy;}
static int IsPartyMenuTextPrinterActive(void){return printer;}
static void PlaySE(int id){sound++;}
static void PlayFanfare(int id){fanfare++;}
static void DisplayLevelUpStatsPg1(u8 task){page=1;}
static void DisplayLevelUpStatsPg2(u8 task){page=2;}
static void RemoveLevelUpStatsWindow(void){removed=1;}
static u16 MonTryLearningNewMove(struct Pokemon *m,int first){tried=first?2:1;return learn;}
static void Task_ClosePartyMenu(u8 task){terminal=10;}
static void Task_ClosePartyMenuAfterText(u8 task){}
static void Task_ReplaceMoveYesNo(u8 task){}
static void PartyMenuTryEvolution(u8 task){if(target)terminal=9;else gTasks[task].func=Task_ClosePartyMenuAfterText;}
static void DisplayMonNeedsToReplaceMove(u8 task){gTasks[task].func=Task_ReplaceMoveYesNo;}
'''
    learned = 'static void DisplayMonLearnedMove(u8 task,u16 move){gTasks[task].func=Task_DoLearnedMoveFanfareAfterText;}\n'
    table = 'static TaskFunc funcs[]={' + ','.join(names + ['Task_ReplaceMoveYesNo', 'Task_ClosePartyMenuAfterText']) + '};\n'
    main = r'''
#include "original-functions.c"
TABLE
int main(void){int keys[]={0,1,2,3,64,128,65,130};int moves[]={0,65535,65534,10};int first=1;puts("[");
 for(int task=0;task<7;task++)for(busy=0;busy<2;busy++)for(printer=0;printer<2;printer++)for(int k=0;k<8;k++)for(int move=0;move<4;move++)for(target=0;target<2;target++){
  page=removed=tried=sound=fanfare=terminal=0;gPartyMenu.learnMoveMethod=0;gTasks[0].func=funcs[task];gMain.newKeys=keys[k];learn=moves[move];funcs[task](0);
  int next=terminal;if(!next)for(int i=0;i<9;i++)if(gTasks[0].func==funcs[i])next=i;
  printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d]",first?"":",\n",task,busy,printer,keys[k],move,target,next,page,removed,tried,sound,fanfare);first=0;
 }puts("\n]");}
'''.replace('TABLE', table)
    (d / 'oracle.c').write_text(facade + prototypes + '\n' + learned + main)
    with tempfile.TemporaryDirectory(prefix='rare-candy-parent-c-') as temp:
        exe = Path(temp) / 'oracle'
        subprocess.run(['cc', '-std=c99', '-O2', str(d / 'oracle.c'), '-o', str(exe)], check=True)
        cases = json.loads(subprocess.check_output([exe]))
    (d / 'cases.json').write_text(json.dumps(cases, separators=(',', ':')) + '\n')
    (d / 'manifest.json').write_text(json.dumps({'upstream_commit': COMMIT, 'source_sha256': hashlib.sha256(src.encode()).hexdigest(),
        'functions': names, 'cases': len(cases), 'scope': 'Seven original Party parent callbacks; printer/fanfare readiness, learning result and evolution availability are explicit service inputs. No timing or rendering equivalence implied.'}, indent=2) + '\n')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--decomp', type=Path, default=Path('/tmp/open-pokefirered-audit-reference'))
    p.add_argument('--out', type=Path, default=Path(__file__).resolve().parents[2] / 'assets/rare_candy_native')
    a = p.parse_args(); r = a.decomp; o = a.out; o.mkdir(parents=True, exist_ok=True)
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=r, text=True).strip() == COMMIT
    parent_oracle(r, o)
    paths = ['src/strings.c', 'src/pokemon_special_anim_scene.c', 'charmap.txt']
    source = {}
    for name in paths:
        b = (r / name).read_bytes()
        assert b == subprocess.check_output(['git', 'show', f'{COMMIT}:{name}'], cwd=r)
        source[name] = b.decode()
    cmap = source['charmap.txt']
    chars = {m[1]: bytes.fromhex(m[2]) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b", cmap, re.M)}
    controls = {m[1]: bytes.fromhex(m[2]) for m in re.finditer(r'^([A-Z_0-9]+)\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b', cmap, re.M)}
    def encode(name):
        s = re.search(r'const u8 gText_' + name + r'\[\] = _\("(.*?)"\);', source['src/strings.c'])[1]
        s = s.replace('\\n', '\n')
        return b''.join(controls[t[1:-1]] if t.startswith('{') else b'\xfe' if t == '\n' else chars[t]
                        for t in re.findall(r'\{[^}]+\}|.', s, re.S)) + b'\xff'
    names = ['MaxHP', 'Attack', 'Defense', 'SpAtk', 'SpDef', 'Speed', 'Plus', 'Minus']
    data = {n: encode('LevelUp_' + n) for n in names}
    data['elevated'] = encode('PkmnElevatedToLvVar2')
    for n, b in data.items(): (o / (n + '.bin')).write_bytes(b)
    d = o / 'window'; d.mkdir(exist_ok=True)
    functions = '\n\n'.join(function(source['src/pokemon_special_anim_scene.c'], n)
                              for n in ['DrawLevelUpWindowPg1', 'DrawLevelUpWindowPg2'])
    (d / 'original-functions.c').write_text(functions + '\n')
    definitions = '\n'.join('static const u8 gText_LevelUp_%s[]={%s};' % (n, ','.join(map(str, data[n]))) for n in names)
    facade = r'''
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16;
#define FONT_NORMAL 2
#define TEXT_SKIP_DRAW 255
#define CHAR_SPACE 0
#define STR_CONV_MODE_LEFT_ALIGN 0
#define PIXEL_FILL(n) (n)
static int call;
static void FillWindowPixelBuffer(int w,int c){}
static void StringCopy(u8 *to,const u8 *from){while((*to++=*from++)!=255);}
// Decimal conversion is an explicit service facade, not extracted text engine.
static void ConvertIntToDecimalStringN(u8 *to,unsigned n,int mode,int digits){
 char s[16];snprintf(s,sizeof(s),"%u",n);int i=0;for(;s[i];i++)to[i]=0xa1+s[i]-'0';to[i]=255;
}
static void AddTextPrinterParameterized3(int w,int font,int x,int y,const u8 *colors,int speed,const u8 *s){
 printf("%s[%d,%d,[",call++?",":"",x,y);int i=0;do{printf("%s%d",i?",":"",s[i]);}while(s[i++]!=255);printf("]]");
}
'''
    labels = 'static const u8 *const sLevelUpWindowStatNames[]={' + ','.join('gText_LevelUp_' + n for n in names[:6]) + '};\n'
    main_c = r'''
#include "original-functions.c"
int main(void){u16 before[6],after[6];int diffs[]={0,1,-1,9,-9,10,-10,99,-99};int first=1;puts("[");
 for(int page=1;page<=2;page++)for(int v=1;v<=999;v+=1){
  for(int i=0;i<6;i++){after[i]=(v+i*7)%999+1;before[i]=after[i]-diffs[(v+i)%9];}
  printf("%s[%d,[",first?"":",\n",page);first=0;
  for(int i=0;i<6;i++)printf("%s%u",i?",":"",before[i]);printf("],[");
  for(int i=0;i<6;i++)printf("%s%u",i?",":"",after[i]);printf("],[");call=0;
  if(page==1)DrawLevelUpWindowPg1(0,before,after,1,2,3);else DrawLevelUpWindowPg2(0,after,1,2,3);printf("]]");
 }puts("\n]");}
'''
    (d / 'oracle.c').write_text(facade + definitions + '\n' + labels + main_c)
    with tempfile.TemporaryDirectory(prefix='rare-candy-c-') as temp:
        exe = Path(temp) / 'oracle'
        subprocess.run(['cc', '-std=c99', '-O2', str(d / 'oracle.c'), '-o', str(exe)], check=True)
        cases = json.loads(subprocess.check_output([exe]))
    (d / 'cases.json').write_text(json.dumps(cases, separators=(',', ':')) + '\n')
    (o / 'manifest.json').write_text(json.dumps({'upstream_commit': COMMIT,
        'source_sha256': {n: hashlib.sha256(source[n].encode()).hexdigest() for n in paths},
        'files': {n + '.bin': hashlib.sha256(b).hexdigest() for n, b in data.items()},
        'window_cases': len(cases), 'scope': 'Original strings and stat draw-call positions/bytes. Decimal conversion and text/video services are facade boundaries.'}, indent=2) + '\n')
    print(len(cases), 'original C stat-window cases')


if __name__ == '__main__': main()
