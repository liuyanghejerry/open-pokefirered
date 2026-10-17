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
 mCoreInitConfig(core,"object-freeze-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"mode,pause,backup,stage,result,flags,sprite_byte\n");
 const unsigned modes[]={1,65,257,3,0,64,256,2};
 for(unsigned m=0;m<8;++m)for(unsigned pause=0;pause<4;++pause)for(unsigned backup=0;backup<4;++backup) {
  core->busWrite32(core,OBJECT,0x80004000|modes[m]|((backup&1)<<23)|((backup>>1)<<24));
  core->busWrite8(core,OBJECT+4,10);
  core->busWrite8(core,SPRITE+0x2c,0x25|((pause&1)<<6)|((pause>>1)<<7));
  for(unsigned stage=0;stage<4;++stage) {
   unsigned result=0;
   if(stage<2)result=call(0x080688e4,OBJECT,0);
   else call(0x080689f4,OBJECT,0);
   fprintf(out,"%u,%u,%u,%u,%u,%u,%u\n",m,pause,backup,stage,result,
    core->busRead32(core,OBJECT),core->busRead8(core,SPRITE+0x2c));
  }
 }
 fclose(out);fprintf(stderr,"128 inputs, 512 freeze/repeat/unfreeze/repeat records\n");core->deinit(core);return 0;
}
