/* Controlled original BPRE TELEPORT task scalar phases. ROM unchanged. */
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
 mCoreInitConfig(core,"teleport-phase-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"case,initial_direction,mode,frame,phase,direction,y,y2,priority,subsprite,ground_move,active,data\n");
 for(unsigned c=0;c<2;++c)for(unsigned dir=1;dir<=4;++dir)for(unsigned mode=0;mode<4;++mode) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned object=OBJECTS+36*core->busRead8(core,AVATAR+5),sprite=0x0202063c+68*core->busRead8(core,AVATAR+4),task=0x03005090+15*40;
  for(unsigned j=0;j<40;++j)core->busWrite8(core,task+j,0);
  core->busWrite32(core,task,0x08085ddd);core->busWrite8(core,task+4,1);core->busWrite8(core,task+5,255);core->busWrite8(core,task+6,255);
  core->busWrite32(core,object,core->busRead32(core,object)&~((1<<9)|(1<<2)));
  core->busWrite8(core,object+24,dir|(dir<<4));core->busWrite16(core,sprite+0x22,64);core->busWrite16(core,sprite+0x26,c?-160:0);
  core->busWrite8(core,sprite+5,(core->busRead8(core,sprite+5)&~12)|8);
  core->busWrite8(core,sprite+0x42,(core->busRead8(core,sprite+0x42)&63)|(mode<<6));
  core->busWrite16(core,task+8,1);core->busWrite16(core,task+8+30,dir);
  if(c){core->busWrite16(core,task+10,8);core->busWrite16(core,task+12,1);core->busWrite16(core,task+36,mode);}
  for(unsigned frame=1;frame<=180;++frame){
   unsigned phase=core->busRead16(core,task+8),fn=c?(phase==1?0x08085e98:0x08085f9c):(phase==1?0x08085bd0:0x08085c60);
   call(fn,task,0);
   fprintf(out,"%u,%u,%u,%u,%u,%u,%d,%d,%u,%u,%u,%u,",c,dir,mode,frame,phase,core->busRead8(core,object+24)&15,(short)core->busRead16(core,sprite+0x22),(short)core->busRead16(core,sprite+0x26),(core->busRead8(core,sprite+5)>>2)&3,core->busRead8(core,sprite+0x42)>>6,!!(core->busRead32(core,object)&4),core->busRead8(core,task+4));
   for(unsigned j=0;j<32;++j)fprintf(out,"%02x",core->busRead8(core,task+8+j));fprintf(out,"\n");
   if((!c && core->busRead16(core,task+8)==3)||(c && !core->busRead8(core,task+4)))break;
  }
 }
 fclose(out);core->deinit(core);return 0;
}
