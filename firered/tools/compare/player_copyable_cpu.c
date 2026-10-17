/* Original BPRE PlayerSetAnimId wrapper/override gates and copyable byte.
 * Controlled calls on an imported field state, not a natural input schedule. */
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/arm/isa-inlines.h>
#include <stdio.h>
#include <stdlib.h>
#include <fcntl.h>
#define OBJECTS 0x02036e38
#define AVATAR 0x02037078
#define OBJECT (OBJECTS+3*36)
#define RETURN_PC 0x0203ff00
static struct mCore *core;
static unsigned call(unsigned fn,unsigned a,unsigned b) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);cpu->cpsr.i=1;
 cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=a;cpu->gprs[1]=b;cpu->gprs[2]=0;cpu->gprs[3]=0;
 cpu->gprs[ARM_PC]=fn;ThumbWritePC(cpu);
 for(unsigned step=0;step<200000;++step) {
  unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
  if(pc==RETURN_PC)return cpu->gprs[0];core->step(core);
 }
 fprintf(stderr,"timeout fn=%08x pc=%08x\n",fn,(unsigned)cpu->gprs[ARM_PC]);exit(2);
}
int main(int argc,char **argv) {
 if(argc!=4)return 2;
 core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"copyable-movement-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 unsigned char base[36];for(unsigned j=0;j<36;++j)base[j]=core->busRead8(core,OBJECTS+j);
 core->busWrite8(core,AVATAR+5,3);core->busWrite8(core,0x0203adfa,0);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"wrapper,direction,override,copyable,action,held,finished,frozen,getter\n");
 const unsigned wrappers[]={0x0805c0d4,0x0805c0ec,0x0805c104,0x0805c11c,0x0805c134,
  0x0805c14c,0x0805c164,0x0805c17c,0x0805c194,0x0805c1ac,0x0805c1d0,
  0x0805c1f4,0x0805c20c,0x0805c224,0x0805c23c,0x0805c260,0x0805c2b4};
 const unsigned flags[]={0x00010001,0x00010003,0x00010041,0x000100c1,0x00010101};
 for(unsigned w=0;w<17;++w)for(unsigned direction=1;direction<=4;++direction)for(unsigned mode=0;mode<5;++mode) {
  for(unsigned j=0;j<36;++j)core->busWrite8(core,OBJECT+j,base[j]);
  core->busWrite32(core,OBJECT,flags[mode]);core->busWrite8(core,OBJECT+34,90);
  core->busWrite8(core,OBJECT+28,255);
  call(wrappers[w],direction,0);
  unsigned f=core->busRead32(core,OBJECT),copy=core->busRead8(core,OBJECT+34);
  unsigned getter=call(0x0805bfe0,0,0);
  fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,%u\n",w,direction,mode,copy,
   core->busRead8(core,OBJECT+28),!!(f&64),!!(f&128),!!(f&256),getter);
 }
 /* Direct held actions and clearing are not PlayerSetAnimId. */
 for(unsigned j=0;j<36;++j)core->busWrite8(core,OBJECT+j,base[j]);
 core->busWrite32(core,OBJECT,0x00010001);core->busWrite8(core,OBJECT+34,90);
 call(0x08063ca4,OBJECT,0);if(core->busRead8(core,OBJECT+34)!=90)return 3;
 call(0x08063d34,OBJECT,0);if(core->busRead8(core,OBJECT+34)!=90)return 4;
 fprintf(stderr,"direct held/clear preserve copyable90; 340 wrapper samples\n");
 fclose(out);core->deinit(core);return 0;
}
