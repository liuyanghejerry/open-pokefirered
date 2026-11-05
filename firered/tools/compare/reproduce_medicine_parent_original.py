#!/usr/bin/env python3
"""Run original normal-item PSA parent callbacks and preserve its native strings."""
import argparse,hashlib,json,re,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import function,COMMIT
from reproduce_tm_learning_tasks_original import FACADE

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/medicine_native');a=p.parse_args();r=a.decomp;o=a.out;o.mkdir(parents=True,exist_ok=True)
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 src=(r/'src/pokemon_special_anim.c').read_text();names=['SetUseItemAnimCallback','Task_UseItem_Normal','Task_CleanUp'];functions='\n\n'.join(function(src,n) for n in names)+'\n'
 d=o/'parent';d.mkdir(exist_ok=True);(d/'original-functions.c').write_text(functions);(d/'original-constants.h').write_bytes((r/'include/constants/pokemon_special_anim.h').read_bytes())
 head=FACADE.split('#include "original-functions.c"')[0]
 head=head.replace('#define B_BUTTON 2','#define A_BUTTON 1\n#define B_BUTTON 2\n#define JOY_HELD(n) (held&(n))').replace('int cancelDisabled,field_00a4,itemId,animType;','int cancelDisabled,field_00a4,itemId,animType,closeness,species;').replace('sCancelDisabled,keys,bits','sCancelDisabled,keys,held,bits').replace('if(n!=3)','if(n!=0)').replace('{emit(1);}','{emit(end==16?6:1);}',1).replace('PSA_ShowMessageWindow(void){emit(2);}','PSA_ShowMessageWindow(void){emit(4);}').replace('PSA_PrintMessage(int id){emit(100+id);}','PSA_PrintMessage(int id){emit(5);}').replace('query(2);','query(5);',1).replace('emit(10);','emit(8);').replace('emit(work.cancelDisabled?13:12);','emit(9);')
 extra='''
static void Task_UseItem_Normal(u8);
static void PSA_SetUpZoomAnim(u8 n){emit(10+n);}
static int PSA_IsZoomTaskActive(void){return query(2);}
static int PSA_LevelUpVerticalSpritesTaskIsRunning(void){return query(3);}
static void PSA_SetUpItemUseOnMonAnim(int item,int close,int yes){emit(2);}
static int PSA_IsItemUseOnMonAnimActive(void){return query(4);}
static void PlayCry_Normal(int species,int pan){emit(3);}
static int CheckIfItemIsTMHMOrEvolutionStone(int item){return 0;}
static void PSA_UseItem_CleanUpForCancel(void){emit(7);}
#include "original-functions.c"
int main(void){TaskFunc funcs[]={Task_UseItem_Normal,Task_CleanUp};int states[]={15,2};int masks[]={0,1,2,4,8,16,32};int first=1;
 puts("[");for(int t=0;t<2;t++)for(int state=0;state<states[t];state++)for(int cancel=0;cancel<2;cancel++)for(keys=0;keys<4;keys++)for(held=0;held<4;held++)for(int c=0;c<4;c++)for(int m=0;m<7;m++){
 work.state=state;work.delayTimer=31;work.cancelDisabled=cancel;work.field_00a4=0;work.itemId=13;work.closeness=c;bits=masks[m];gPaletteFade.active=(bits>>1)&1;gTasks[0].func=funcs[t];logn=0;funcs[t](0);
 printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",first?"":",\\n",t,state,cancel,keys,held,c,bits,gTasks[0].func==Task_CleanUp,work.state,work.delayTimer,work.cancelDisabled);first=0;
 for(int i=0;i<logn;i++)printf("%s%d",i?",":"",logs[i]);printf("]]");}puts("\\n]");}
'''
 (d/'host-oracle.c').write_text(head+extra)
 with tempfile.TemporaryDirectory(prefix='firered-medicine-c-') as tmp:
  exe=Path(tmp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(d/'host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (d/'cases.json').write_text(json.dumps(cases,separators=(',',':'))+'\n')
 (d/'manifest.json').write_text(json.dumps({'upstream_commit':COMMIT,'functions':names,'cases':len(cases),'source_sha256':hashlib.sha256(src.encode()).hexdigest(),'scope':'Original normal-item PSA callback decisions and service call order. Init, allocator, graphics, audio and timers are facade inputs, not emulated proof.'},indent=2)+'\n')
 cmap=(r/'charmap.txt').read_text();chars={m[1]:int(m[2],16) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2})\b",cmap,re.M)}
 strings=(r/'src/strings.c').read_text()
 for name in ['WasUsedOn','Period']:
  raw=re.search(r'gText_'+name+r'\[\] = _\("(.*?)"\);',strings)[1];raw=raw.replace('\\n','\n');data=bytes(254 if c=='\n' else chars[c] for c in raw)+b'\xff';(o/(name+'.bin')).write_bytes(data)
 (o/'strings-manifest.json').write_text(json.dumps({'upstream_commit':COMMIT,'strings_c_sha256':hashlib.sha256(strings.encode()).hexdigest(),'files':{n:hashlib.sha256((o/n).read_bytes()).hexdigest() for n in ['WasUsedOn.bin','Period.bin']}},indent=2)+'\n')
 print(len(cases),'original C normal-item callback cases')
if __name__=='__main__':main()
