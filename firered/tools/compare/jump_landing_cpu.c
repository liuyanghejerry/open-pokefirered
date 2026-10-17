/* Original BPRE landing selection and five impact animation programs. */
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
#define FLAGS_OUT 0x0203fd00
#define SPRITE (0x0202063c+60*68)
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
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"jump-landing-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 char path[4096];snprintf(path,sizeof(path),"%s/selection.csv",argv[3]);FILE *out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"behavior,landing,disabled,effects,object_flags\n");
 for(unsigned behavior=0;behavior<256;++behavior)for(unsigned landing=0;landing<2;++landing)for(unsigned disabled=0;disabled<2;++disabled) {
  unsigned flags=0x80000001|(landing<<5)|(disabled<<25);
  core->busWrite32(core,OBJECT,flags);core->busWrite8(core,OBJECT+30,behavior);core->busWrite32(core,FLAGS_OUT,0x804);
  call(0x08067f2c,OBJECT,FLAGS_OUT);
  fprintf(out,"%u,%u,%u,%u,%u\n",behavior,landing,disabled,core->busRead32(core,FLAGS_OUT),core->busRead32(core,OBJECT));
 }
 fclose(out);snprintf(path,sizeof(path),"%s/animations.csv",argv[3]);out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"kind,frame,command,delay,beginning,ended\n");
 const unsigned templates[]={0x083a5648,0x083a5698,0x083a583c,0x083a58e0,0x083a59a4};
 for(unsigned kind=0;kind<5;++kind) {
  for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);
  core->busWrite32(core,SPRITE+8,core->busRead32(core,templates[kind]+8));
  core->busWrite32(core,SPRITE+12,core->busRead32(core,templates[kind]+12));
  core->busWrite8(core,SPRITE+0x3e,1);core->busWrite8(core,SPRITE+0x3f,64|4);
  for(unsigned frame=0;frame<=80;++frame) {
   if(frame)call(0x08007824,SPRITE,0);
   unsigned f=core->busRead8(core,SPRITE+0x3f);
   fprintf(out,"%u,%u,%u,%u,%u,%u\n",kind,frame,core->busRead8(core,SPRITE+0x2b),core->busRead8(core,SPRITE+0x2c)&63,!!(f&4),!!(f&16));
  }
 }
 fclose(out);core->deinit(core);return 0;
}
