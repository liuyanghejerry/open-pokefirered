#!/usr/bin/env python3
"""Compile original Fame save-bank updates; exhaust all native u16 words."""
import argparse,hashlib,json,re,subprocess,tempfile
from pathlib import Path
from reproduce_tm_field_context_original import COMMIT,function

FACADE=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef uint64_t u64;
#define NUM_FAMECHECKER_PERSONS 16
#define FCPICKSTATE_NO_DRAW 0
#define FCPICKSTATE_SILHOUETTE 1
#define FCPICKSTATE_COLORED 2
#define FAMECHECKER_OAK 0
#include "original-bank-struct.h"
static struct {struct FameCheckerSaveData fameChecker[16];}save;
#define gSaveBlock1Ptr (&save)
static u16 gSpecialVar_0x8004,gSpecialVar_0x8005;
void UpdatePickStateFromSpecialVar8005(void);
#include "original-bank-functions.c"
static u64 add(u64 hash,u8 byte){return(hash^byte)*UINT64_C(0x100000001b3);}
int main(void){if(sizeof(struct FameCheckerSaveData)!=2)return 1;ResetFameChecker();printf("{\"reset\":[");
 for(int p=0;p<16;p++){u16 raw;memcpy(&raw,&save.fameChecker[p],2);printf("%s%u",p?",":"",raw);}puts("],");
 int persons[]={0,15,16,65535};int values[2][4]={{0,1,2,3},{0,5,6,65535}};
 for(int grant=0;grant<2;grant++){u64 hash=UINT64_C(0xcbf29ce484222325);
  for(u32 raw=0;raw<65536;raw++)for(int p=0;p<4;p++)for(int v=0;v<4;v++){
   ResetFameChecker();u16 input=raw;gSpecialVar_0x8004=persons[p];gSpecialVar_0x8005=values[grant][v];
   if(persons[p]<16)memcpy(&save.fameChecker[persons[p]],&input,2);
   if(grant)SetFlavorTextFlagFromSpecialVars();else UpdatePickStateFromSpecialVar8005();
   for(int n=0;n<16;n++){u16 value;memcpy(&value,&save.fameChecker[n],2);hash=add(hash,value&255);hash=add(hash,value>>8);}
   hash=add(hash,gSpecialVar_0x8005&255);hash=add(hash,gSpecialVar_0x8005>>8);
  }
  printf("\"%s_digest\":\"%016llx\",\"%s_cases\":1048576%s\n",grant?"grant":"pick",(unsigned long long)hash,grant?"grant":"pick",grant?"}":",");
 }
}
'''
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--decomp',type=Path,default=Path('/tmp/open-pokefirered-audit-reference'));p.add_argument('--out',type=Path,default=Path(__file__).resolve().parents[2]/'assets/fame_checker_native/original');a=p.parse_args();r=a.decomp;o=a.out
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=r,text=True).strip()==COMMIT
 source=(r/'src/fame_checker.c').read_text();header=(r/'include/global.h').read_text();names=['ResetFameChecker','SetFlavorTextFlagFromSpecialVars','UpdatePickStateFromSpecialVar8005']
 o.mkdir(parents=True,exist_ok=True);(o/'original-bank-functions.c').write_text('\n\n'.join(function(source,n)for n in names)+'\n');(o/'original-bank-struct.h').write_text(re.search(r'struct FameCheckerSaveData\s*\{.*?\n\};',header,re.S)[0]+'\n');(o/'bank-host-oracle.c').write_text(FACADE)
 with tempfile.TemporaryDirectory(prefix='fame-bank-oracle-')as temp:
  exe=Path(temp)/'oracle';subprocess.run(['cc','-std=c99','-O2',str(o/'bank-host-oracle.c'),'-o',str(exe)],check=True);cases=json.loads(subprocess.check_output([str(exe)],text=True))
 (o/'bank-cases.json').write_text(json.dumps(cases,indent=2)+'\n');(o/'bank-manifest.json').write_text(json.dumps({'commit':COMMIT,'functions':names,'source_sha256':{'src/fame_checker.c':hashlib.sha256(source.encode()).hexdigest(),'include/global.h':hashlib.sha256(header.encode()).hexdigest()},'scope':'Native 16-word reset and exhaustive word updates with valid/invalid person/state/page bounds and VAR8005 side effect. No UI/render/resource claim.'},indent=2)+'\n');print(json.dumps(cases))
if __name__=='__main__':main()
