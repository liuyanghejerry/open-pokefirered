/* Original BPRE FreezeObjectEvent / UnfreezeObjectEvent controlled calls. */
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
#define SPRITE (0x0202063c+10*68)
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
 mCoreInitConfig(core,"object-animation-control");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"mode,control,sprite_before,flags_after,sprite_after\n");
 for(unsigned mode=0;mode<4;++mode)for(unsigned control=0;control<4;++control)for(unsigned byte=0;byte<256;++byte) {
  core->busWrite32(core,OBJECT,0x96a5b135|((control&1)<<10)|((control>>1)<<11));
  core->busWrite8(core,SPRITE+0x2c,byte);
  if(mode==0)call(0x080679ac,OBJECT,SPRITE);
  if(mode==1)call(0x080679c8,OBJECT,SPRITE);
  if(mode==2){call(0x080679c8,OBJECT,SPRITE);call(0x080679ac,OBJECT,SPRITE);}
  if(mode==3){call(0x080679ac,OBJECT,SPRITE);call(0x080679c8,OBJECT,SPRITE);}
  fprintf(out,"%u,%u,%u,%u,%u\n",mode,control,byte,core->busRead32(core,OBJECT),core->busRead8(core,SPRITE+0x2c));
 }
 fclose(out);core->deinit(core);return 0;
}
