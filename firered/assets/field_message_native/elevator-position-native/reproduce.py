#!/usr/bin/env python3
import argparse,hashlib,json,re,subprocess
from pathlib import Path
P=Path(__file__).resolve().parent
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args();assert not a.output.exists();a.output.mkdir()
 assert subprocess.check_output(['git','-C',str(a.reference),'rev-parse','HEAD'],text=True).strip()==PIN
 src=(a.reference/'src/field_specials.c').read_text();start=src.index('u16 InitElevatorFloorSelectMenuPos(void)\n{');end=src.index('\nvoid AnimateElevator',start);fn=src[start:end].rstrip()
 groups=json.loads((a.reference/'data/maps/map_groups.json').read_text());maps=[];defines=[]
 for gi,g in enumerate(groups['group_order']):
  for ni,n in enumerate(groups[g]):
   mid=json.loads((a.reference/'data/maps'/n/'map.json').read_text())['id'];defines.append(f'#define {mid} {(gi<<8)|ni}');maps.append((n,gi,ni))
 c='''#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;
#define MAP_GROUP(m) ((m)>>8)
#define MAP_NUM(m) ((m)&255)
struct Warp {u8 mapGroup,mapNum;};struct Save {struct Warp dynamicWarp;} save,*gSaveBlock1Ptr=&save;
static u16 sElevatorScroll,sElevatorCursorPos;
'''+ '\n'.join(defines)+'\n'+fn+'\nint main(void){puts("map,scroll,row,result");\n'
 for name,g,n in maps+[('Unknown',255,255),('Dynamic',127,127)]:
  c+=f'save.dynamicWarp=(struct Warp){{{g},{n}}};sElevatorScroll=9;sElevatorCursorPos=9;'
  c+=f'{{u16 result=InitElevatorFloorSelectMenuPos();printf("{name},%u,%u,%u\\n",sElevatorScroll,sElevatorCursorPos,result);}}\n'
 c+='return 0;}\n';(a.output/'original.c').write_text(c);outputs=[]
 for opt in ['O0','O2']:
  exe=a.output/opt;subprocess.run(['cc','-std=c11','-'+opt,str(a.output/'original.c'),'-o',str(exe)],check=True);outputs.append(subprocess.check_output([str(exe)]))
 assert outputs[0]==outputs[1];raw=outputs[0];(a.output/'trace.csv').write_bytes(raw)
 if(P/'trace.csv').exists():assert raw==(P/'trace.csv').read_bytes()
 report={'status':'pass','pin':PIN,'cases':len(maps)+2,'O0_O2_identical':True,'function_sha256':hashlib.sha256(fn.encode()).hexdigest(),'trace_sha256':hashlib.sha256(raw).hexdigest(),'scope':'Literal original InitElevatorFloorSelectMenuPos with original JSON map IDs, seeded prior globals9. Host Save/warp leaf is typed, not native ABI or Task8/allocation/timing proof.'};(a.output/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
