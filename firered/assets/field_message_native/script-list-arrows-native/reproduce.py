#!/usr/bin/env python3
"""Reproduce literal original scroll-arrow motion/visibility callbacks."""
import argparse,hashlib,json,re,subprocess
from pathlib import Path
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
def sha(b):return hashlib.sha256(b).hexdigest()
def build(reference):
 assert subprocess.check_output(['git','-C',str(reference),'rev-parse','HEAD'],text=True).strip()==PIN
 text=(reference/'src/menu_indicators.c').read_text();records=[]
 def keep(name,body,file):
  records.append(dict(symbol=name,file=file,sha256=sha(body.encode()),literal=body));return body
 def function(name):
  m=re.search(r'^static void '+name+r'\([^;\n]*\)\n\{',text,re.M);assert m,name
  a=text.index('{',m.start());depth=0
  for b in range(a,len(text)):
   if text[b]=='{':depth+=1
   elif text[b]=='}':
    depth-=1
    if depth==0:break
  return keep(name,text[m.start():b+1],'src/menu_indicators.c')
 def literal(name,pattern):
  m=re.search(pattern,text,re.M|re.S);assert m,name
  return keep(name,m.group(),'src/menu_indicators.c')
 pair=literal('ScrollIndicatorPair',r'^struct ScrollIndicatorPair\n\{.*?^\};')
 template=literal('ScrollIndicatorTemplate',r'^struct ScrollIndicatorTemplate\n\{.*?^\};')
 parameters=literal('sScrollIndicatorTemplates',r'^static const struct ScrollIndicatorTemplate sScrollIndicatorTemplates\[\] =\n\{.*?^\};')
 sine=re.search(r'^const s16 gSineTable\[\] =\n\{.*?^\};',(reference/'src/trig.c').read_text(),re.M|re.S).group()
 keep('gSineTable',sine,'src/trig.c')
 q=next(l for l in(reference/'include/global.h').read_text().splitlines()if l.startswith('#define Q_8_8(n)'))
 keep('Q_8_8',q,'include/global.h')
 macros='\n'.join(next(l for l in text.splitlines()if l.startswith('#define '+n+' '))for n in ['tState','tAnimNum','tBounceDir','tMultiplier','tFrequency','tSinePos'])
 keep('sprite callback aliases',macros,'src/menu_indicators.c')
 sprite=function('SpriteCallback_ScrollIndicatorArrow');task=function('Task_ScrollIndicatorArrowPair')
 pre='''#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint16_t u16;typedef int16_t s16;typedef int32_t s32;
#define TRUE 1
#define FALSE 0
struct Sprite {s16 data[8];s16 x2,y2;int invisible;u8 anim;};
struct Task {_Alignas(max_align_t) s16 data[64];};
static struct Sprite gSprites[2];static struct Task gTasks[1];
static void StartSpriteAnim(struct Sprite *s,u8 anim){s->anim=anim;assert(anim==2||anim==3);}
'''
 harness='''
int main(void){u16 scroll=0;struct ScrollIndicatorPair *pair=(void*)gTasks[0].data;
puts("frame,reset,scroll,fully_down,up_phase,down_phase,up_y2,down_y2,up_visible,down_visible");
for(int frame=0;frame<8200;frame++){
 int reset=frame==0||frame==97||frame==4098;scroll=(frame/17)%6;
 if(reset){memset(gSprites,0,sizeof(gSprites));memset(gTasks,0,sizeof(gTasks));
  pair->scrollOffset=&scroll;pair->fullyUpThreshold=0;pair->fullyDownThreshold=5;pair->topSpriteId=0;pair->bottomSpriteId=1;
  for(int i=0;i<2;i++){const struct ScrollIndicatorTemplate *p=&sScrollIndicatorTemplates[2+i];
   gSprites[i].invisible=TRUE;gSprites[i].tAnimNum=p->animNum;gSprites[i].tBounceDir=p->bounceDir;
   gSprites[i].tMultiplier=p->multiplier;gSprites[i].tFrequency=p->frequency;
   SpriteCallback_ScrollIndicatorArrow(&gSprites[i]);}
 }else{Task_ScrollIndicatorArrowPair(0);SpriteCallback_ScrollIndicatorArrow(&gSprites[0]);SpriteCallback_ScrollIndicatorArrow(&gSprites[1]);}
 printf("%d,%d,%u,5,%d,%d,%d,%d,%d,%d\\n",frame,reset,scroll,gSprites[0].tSinePos,gSprites[1].tSinePos,gSprites[0].y2,gSprites[1].y2,!gSprites[0].invisible,!gSprites[1].invisible);
}return 0;}
'''
 return '\n'.join([pre,q,sine,pair,template,parameters,macros,sprite,task,harness]),records
def main():
 p=argparse.ArgumentParser();p.add_argument('--reference',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(exist_ok=False)
 source,records=build(a.reference);c=a.output/'original.c';c.write_text(source);outputs=[]
 for level in ['0','2']:
  binary=a.output/('oracle-O'+level);subprocess.run(['cc','-std=c11','-O'+level,'-fwrapv',str(c),'-o',str(binary)],check=True);outputs.append(subprocess.check_output([str(binary)]))
 assert outputs[0]==outputs[1],'optimization changed callback rows'
 expected=Path(__file__).with_name('trace.csv')
 if expected.exists():assert expected.read_bytes()==outputs[0],'original fixture changed'
 (a.output/'trace.csv').write_bytes(outputs[0]);(a.output/'source.json').write_text(json.dumps(dict(commit=PIN,records=records),indent=2))
 report=dict(status='pass',rows=len(outputs[0].splitlines())-1,sha256=sha(outputs[0]),optimization_identical=True,compiled_complete_callback_bodies=2,scope='Motion and visibility only; host Sprite/Task structs are typed leaf harnesses, not native ABI, allocation, palette/tag, GPU or whole ScriptList Task8 proof.')
 (a.output/'report.json').write_text(json.dumps(report,indent=2));print(report)
if __name__=='__main__':main()
