#!/usr/bin/env python3
"""Run verbatim Repel callbacks; extract item parameters and native text."""
import argparse,hashlib,json,re,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT,function

FACADE=r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;
#define FONT_NORMAL 2
#define VAR_REPEL_STEP_COUNT 0
#define SE_REPEL 1
#define QL_EVENT_USED_ITEM 4
static struct{void(*func)(u8);}gTasks[1];static u16 gSpecialVar_ItemId,steps,effect_steps;static int busy,effects[32],n;
static u8 gStringVar4[64],gStringVar2[64],gText_PlayerUsedVar2[1],gText_RepelEffectsLingered[1];
static void Task_UseRepel(u8);static void RemoveUsedItem(void);static void Message(u8 t){}
static void Task_ReturnToBagFromContextMenu(u8 t){}
static int VarGet(int var){return steps;}static void VarSet(int v,int value){steps=value;effects[n++]=2;}
static void PlaySE(int id){effects[n++]=0;}static int IsSEPlaying(void){return busy;}
static void ItemUse_SetQuestLogEvent(int a,void*b,int c,int d){effects[n++]=1;}
static void RemoveBagItem(int a,int b){effects[n++]=3;}static int ItemId_GetPocket(int a){return 1;}
static int ItemId_GetHoldEffectParam(int a){return effect_steps;}
static void Pocket_CalculateNItemsAndMaxShowed(int a){effects[n++]=4;}
static void PocketCalculateInitialCursorPosAndItemsAbove(int a){effects[n++]=5;}
static void CopyItemName(int a,void*b){effects[n++]=6;}
static void StringExpandPlaceholders(void*a,void*b){effects[n++]=7;}
static void DisplayItemMessageInBag(int a,int b,void*text,void(*cb)(u8)){effects[n++]=text==gStringVar4?8:9;gTasks[0].func=Message;}
#include "original-functions.c"
int main(void){int first=1;int counts[]={0,1,99,65535};int durations[]={100,200,250};puts("[");
for(int a=0;a<4;a++)for(int b=0;b<3;b++)for(int mask=0;mask<64;mask++){
 steps=counts[a];effect_steps=durations[b];gTasks[0].func=FieldUseFunc_Repel;
 printf("%s{\"steps_in\":%d,\"effect_steps\":%d,\"busy\":[",first?"":",\n",steps,effect_steps);first=0;
 for(int i=0;i<7;i++)printf("%s%s",i?",":"",(mask>>(i%6))&1?"true":"false");printf("],\"trace\":[");
 for(int i=0;i<7;i++){busy=(mask>>(i%6))&1;n=0;gTasks[0].func(0);printf("%s{\"task\":%d,\"steps\":%d,\"effects\":[",i?",":"",gTasks[0].func==Task_UseRepel?1:gTasks[0].func==Message?2:0,steps);for(int j=0;j<n;j++)printf("%s%d",j?",":"",effects[j]);printf("]}");}printf("]}");}
puts("]");}
'''

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/field_repel_native');a=p.parse_args();r=a.decomp;o=a.out
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 inputs={}
 def read(name):
  b=(r/name).read_bytes();inputs[name]=hashlib.sha256(b).hexdigest();return b.decode()
 src=read('src/item_use.c');names=['FieldUseFunc_Repel','Task_UseRepel','RemoveUsedItem'];original='\n\n'.join(function(src,n)for n in names)+'\n'
 upstream=json.loads(read('src/data/items.json'))['items'];items=[{'name':x['itemId'][5:],'steps':x['holdEffectParam']} for x in upstream if x['fieldUseFunc']=='FieldUseFunc_Repel']
 assert len(items)==3
 songs=read('include/constants/songs.h');sound=int(re.search(r'^#define SE_REPEL\s+(\d+)',songs,re.M)[1])
 chars={m[1]:int(m[2],16)for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2})\b",read('charmap.txt'),re.M)};strings=read('src/strings.c')
 def text(name):
  s=re.search(r'gText_'+name+r'\[\] = _\("(.*?)"\);',strings)[1];result=[];at=0
  tokens={'{PLAYER}':[253,1],'{STR_VAR_2}':[253,3],'{PAUSE_UNTIL_PRESS}':[252,9],r'\n':[254]}
  while at<len(s):
   for token,raw in tokens.items():
    if s.startswith(token,at):result+=raw;at+=len(token);break
   else:result.append(chars[s[at]]);at+=1
  return result+[255]
 o.mkdir(parents=True,exist_ok=True);native={'items':items,'sound':sound,'used_text':text('PlayerUsedVar2'),'linger_text':text('RepelEffectsLingered')};(o/'data.json').write_text(json.dumps(native,indent=2)+'\n')
 d=o/'original';d.mkdir(exist_ok=True);(d/'original-functions.c').write_text(original);(d/'host-oracle.c').write_text(FACADE)
 with tempfile.TemporaryDirectory(prefix='firered-repel-')as temp:
  exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(d/'host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (d/'cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n');(o/'manifest.json').write_text(json.dumps({'commit':COMMIT,'functions':names,'cases':len(cases),'callback_rows':sum(len(c['trace'])for c in cases),'source_sha256':inputs,'scope':'Original task branch/effect ordering under explicit SE-playing inputs; original text bytes and item parameters. No mixer duration, GPU or full item subsystem claim.'},indent=2)+'\n');print(len(cases),'cases;',sum(len(c['trace'])for c in cases),'callbacks')
if __name__=='__main__':main()
