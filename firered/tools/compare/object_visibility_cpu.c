/* Original BPRE object visibility and graphics-info dimensions. */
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
 mCoreInitConfig(core,"object-visibility-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 char path[4096];snprintf(path,sizeof(path),"%s/dimensions.csv",argv[3]);FILE *out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"graphics,width,height\n");
 for(unsigned id=0;id<152;++id) {
  unsigned info=call(0x0805f2c8,id,0);
  fprintf(out,"%u,%u,%u\n",id,core->busRead16(core,info+8),core->busRead16(core,info+10));
 }
 fclose(out);snprintf(path,sizeof(path),"%s/visibility.csv",argv[3]);out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"graphics,x,y,coord_offset,ss_anne,invisible,old_offscreen,object_flags,sprite_flags\n");
 const unsigned graphics[]={0,1,16,93,108,151};
 const int xs[]={-32768,-32000,-160,-145,-144,-129,-128,-97,-96,-81,-80,-65,-64,-49,-48,-33,-32,-17,-16,-1,0,239,240,255,256,32767};
 const int ys[]={-32768,-97,-96,-81,-80,-65,-64,-49,-48,-33,-32,-17,-16,-1,0,159,160,175,176,32767};
 unsigned save=core->busRead32(core,0x03005008);
 for(unsigned g=0;g<6;++g)for(unsigned ix=0;ix<sizeof(xs)/sizeof(*xs);++ix)for(unsigned iy=0;iy<sizeof(ys)/sizeof(*ys);++iy)
 for(unsigned coord=0;coord<2;++coord)for(unsigned ship=0;ship<2;++ship)for(unsigned invisible=0;invisible<2;++invisible) {
  unsigned old=(ix+iy+g)&1,flags=0xa5000001|(invisible<<13)|(old<<14);
  core->busWrite32(core,OBJECT,flags);core->busWrite8(core,OBJECT+5,graphics[g]);core->busWrite8(core,OBJECT+8,1);
  core->busWrite16(core,save+4,ship?0x0401:0x0300);
  for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);
  core->busWrite16(core,SPRITE+0x20,xs[ix]);core->busWrite16(core,SPRITE+0x22,ys[iy]);
  core->busWrite16(core,SPRITE+0x24,31);core->busWrite16(core,SPRITE+0x26,-23);
  core->busWrite8(core,SPRITE+0x28,-8);core->busWrite8(core,SPRITE+0x29,-16);
  core->busWrite16(core,0x02021bc8,87);core->busWrite16(core,0x02021bca,-63);
  core->busWrite8(core,SPRITE+0x3e,0xa5|(coord<<1));
  call(0x080679f8,OBJECT,SPRITE);
  fprintf(out,"%u,%d,%d,%u,%u,%u,%u,%u,%u\n",graphics[g],xs[ix],ys[iy],coord,ship,invisible,old,
    core->busRead32(core,OBJECT),core->busRead8(core,SPRITE+0x3e));
 }
 fclose(out);core->deinit(core);return 0;
}
