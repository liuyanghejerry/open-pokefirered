/* Original BPRE movement-type callbacks and AnimateSprite in isolated RAM.
 * No natural scheduler, map initialization, freeze or field-task acceptance. */
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/arm/isa-inlines.h>
#include <stdio.h>
#include <fcntl.h>
#define OBJECT 0x0203fa80
#define SPRITE 0x0203fb00
#define TABLE 0x0203fd00
#define RETURN_PC 0x0203ff00
static struct mCore *core;
static unsigned call(unsigned fn,unsigned r0,unsigned r1) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);cpu->cpsr.i=1;
 cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=r0;cpu->gprs[1]=r1;cpu->gprs[ARM_PC]=fn;ThumbWritePC(cpu);
 for(unsigned n=0;n<200000;++n){
  unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
  if(pc==RETURN_PC)return cpu->gprs[0];core->step(core);
 }
 fprintf(stderr,"CPU timeout %08x\n",fn);return 0xffffffff;
}
static void row(FILE *out,unsigned kind,unsigned frame){
 unsigned f=core->busRead8(core,SPRITE+0x3f),d=core->busRead8(core,SPRITE+0x2c);
 fprintf(out,"%u,%u,%u,%u,%u,%d,%d,%d,%d,%d,%d,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",kind,frame,
 core->busRead16(core,SPRITE+0x30),core->busRead16(core,SPRITE+0x32),core->busRead8(core,OBJECT+0x1c),
 (short)core->busRead16(core,SPRITE+0x36),(short)core->busRead16(core,SPRITE+0x38),
 (short)core->busRead16(core,SPRITE+0x3a),(short)core->busRead16(core,SPRITE+0x3c),
 (short)core->busRead16(core,SPRITE+0x24),(short)core->busRead16(core,SPRITE+0x26),
 !!(core->busRead8(core,OBJECT)&2),!!(core->busRead8(core,OBJECT+1)&4),
 core->busRead8(core,SPRITE+0x2a),core->busRead8(core,SPRITE+0x2b),d&63,
 core->busRead8(core,SPRITE+0x2d),!!(f&4),!!(f&16),!!(d&64),core->busRead16(core,SPRITE+4)&1023);
}
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"trainer-idle-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"kind,frame,movement_step,action_step,action,timer,jumps,angle,phase,x2,y2,single_active,disable_anim,number,command,delay,loop,beginning,ended,paused,image\n");
 unsigned callbacks[3]={0x08063304,0x08063324,0x08063344};
 for(unsigned kind=0;kind<3;++kind){
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  for(unsigned j=0;j<36;++j)core->busWrite8(core,OBJECT+j,0);
  core->busWrite8(core,OBJECT,1);core->busWrite8(core,OBJECT+1,4);core->busWrite8(core,OBJECT+0x1c,255);
  for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);
  for(unsigned j=0;j<64;++j)core->busWrite32(core,TABLE+j*4,0x083a2964);
  core->busWrite32(core,TABLE+20*4,0x083a2c24);core->busWrite32(core,SPRITE+8,TABLE);
  core->busWrite8(core,SPRITE+0x3f,64|4);core->busWrite8(core,0x02021ccc,1);
  /* Original quest-log mode is deliberately disabled in isolated fixture. */
  unsigned ql=core->busRead32(core,0x080645f0);core->busWrite8(core,ql,0);
  row(out,kind,0);
  for(unsigned frame=1;frame<=300;++frame){
   unsigned chain=0,r;
   do {r=call(callbacks[kind],OBJECT,SPRITE);if(r==0xffffffff||++chain>16)return 2;}while(r);
   if(call(0x08007824,SPRITE,0)==0xffffffff)return 2;row(out,kind,frame);
  }
 }
 fclose(out);core->deinit(core);return 0;
}
