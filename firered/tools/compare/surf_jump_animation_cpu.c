/* Controlled original get-on/off-surf held callbacks + AnimateSprite. ROM unchanged.
 * Live field sprite/object are from read-only Pallet state. Only RAM action,
 * usingSheet diagnostic mode and animation table are controlled. */
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/arm/isa-inlines.h>
#include <stdio.h>
#include <stdlib.h>
#include <fcntl.h>
#define OBJECTS 0x02036e38
#define SPRITES 0x0202063c
#define TABLE 0x0203fc00
#define RETURN_PC 0x0203ff00
#define ANIMATE 0x08007824
static struct mCore *core;
static unsigned sprite,object;
static void call(unsigned fn) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);
 cpu->cpsr.i=1;cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=sprite;cpu->gprs[ARM_PC]=fn&~1;ThumbWritePC(cpu);
 for(unsigned i=0;i<200000;++i){unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
  if(pc==RETURN_PC)return;core->step(core);}
 fprintf(stderr,"timeout %08x\n",fn);exit(2);
}
int main(int argc,char **argv) {
 if(argc!=5)return 2;
 core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"surf-jump-animation-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[4],"w");if(!out)return 2;
 fprintf(out,"case,frame,number,command,delay,loop,beginning,ended,paused,image,h_flip,v_flip,finished,step,x_offset,y_offset,jump_z\n");
 FILE *in=fopen(argv[3],"r");if(!in)return 2;
 unsigned programs[4];for(unsigned i=0;i<4;++i)if(fscanf(in,"%x",&programs[i])!=1)return 2;
 for(unsigned c=0;c<8;++c){unsigned program=programs[c%4];
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned slot;for(slot=1;slot<16;++slot){object=OBJECTS+36*slot;if(core->busRead32(core,object)&1)break;}
  if(slot==16)return 2;
  sprite=SPRITES+68*core->busRead8(core,object+4);unsigned callback=core->busRead32(core,sprite+28);
  if(callback<0x08000000||callback>=0x0a000000)return 2;
  fprintf(stderr,"case=%u object=%08x sprite=%08x callback=%08x program=%08x\n",c,object,sprite,callback,program);
  core->busWrite32(core,object,1|64);core->busWrite8(core,object+28,(c<4?0x46:0xa6)+c%4);
  for(unsigned j=0;j<8;++j)core->busWrite16(core,sprite+46+2*j,0);
  core->busWrite16(core,sprite+46,slot);for(unsigned i=0;i<24;++i)core->busWrite32(core,TABLE+4*i,programs[i%4]);
  core->busWrite32(core,sprite+8,TABLE);core->busWrite16(core,sprite+64,0);
  core->busWrite8(core,sprite+42,0);core->busWrite8(core,sprite+43,0);
  core->busWrite8(core,sprite+44,64);core->busWrite8(core,sprite+45,0);
  core->busWrite8(core,sprite+63,64|4);core->busWrite16(core,sprite,core->busRead16(core,sprite)&~0x300);
  core->busWrite8(core,0x02021ccc,1);
  int start_x=(short)core->busRead16(core,sprite+32),start_y=(short)core->busRead16(core,sprite+34);
  core->busWrite16(core,sprite+36,0);core->busWrite16(core,sprite+38,0);
  for(unsigned f=1;f<=40;++f){call(callback);call(ANIMATE);
   unsigned flags=core->busRead32(core,object),anim=core->busRead8(core,sprite+63),delay=core->busRead8(core,sprite+44),flip=core->busRead16(core,sprite+2);
   fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%d,%d,%d\n",c,f,
    core->busRead8(core,sprite+42),core->busRead8(core,sprite+43),delay&63,core->busRead8(core,sprite+45),
    !!(anim&4),!!(anim&16),!!(delay&64),core->busRead16(core,sprite+4)&1023,!!(flip&4096),!!(flip&8192),
    !!(flags&128),core->busRead16(core,sprite+50),
    (short)core->busRead16(core,sprite+32)-start_x,(short)core->busRead16(core,sprite+34)-start_y,
    (short)core->busRead16(core,sprite+38));
  }
 }
 fclose(in);fclose(out);core->deinit(core);return 0;
}
