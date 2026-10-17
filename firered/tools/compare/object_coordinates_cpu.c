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
#define CAMERA 0x2036e18
#define AVATAR 0x02037078
#define OBJECT (OBJECTS+3*36)
#define SPRITE (0x0202063c+10*68)
#define RETURN_PC 0x0203ff00
static struct mCore *core;
static unsigned call(unsigned fn,unsigned a,unsigned b,unsigned c) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);cpu->cpsr.i=1;
 cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=a;cpu->gprs[1]=b;cpu->gprs[2]=c;cpu->gprs[3]=0;
 cpu->gprs[ARM_PC]=fn;ThumbWritePC(cpu);
 for(unsigned step=0;step<200000;++step) {
  unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
  if(pc==RETURN_PC)return cpu->gprs[0];core->step(core);
 }
 fprintf(stderr,"timeout fn=%08x pc=%08x\n",fn,(unsigned)cpu->gprs[ARM_PC]);exit(2);
}
static const short values[]={-32768,-32767,-8,-7,0,7,32760,32767};
static void seed(unsigned object,unsigned ix,unsigned iy,unsigned active) {
 for(unsigned b=0;b<36;++b)core->busWrite8(core,object+b,(b*13+ix*7+iy*3)&255);
 unsigned flags=core->busRead32(core,object);core->busWrite32(core,object,(flags&~1)|active);
 core->busWrite16(core,object+12,3210);core->busWrite16(core,object+14,(unsigned short)-6543);
 core->busWrite16(core,object+16,(unsigned short)values[ix]);core->busWrite16(core,object+18,(unsigned short)values[iy]);
 core->busWrite16(core,object+20,(unsigned short)-17);core->busWrite16(core,object+22,23);
}
static void record(FILE*out,unsigned mode,unsigned ix,unsigned iy,unsigned tx,unsigned ty,unsigned slot,unsigned active,unsigned camera) {
 unsigned base=OBJECTS+slot*36;
 fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,",mode,ix,iy,tx,ty,slot,active,camera);
 for(unsigned b=0;b<36;++b)fprintf(out,"%02x",core->busRead8(core,base+b));fprintf(out,"\n");
}
int main(int argc,char **argv) {
 if(argc!=4)return 2;
 core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"object-coordinates");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 FILE*out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"mode,ix,iy,tx,ty,slot,active,camera,bytes\n");
 for(unsigned mode=0;mode<3;++mode)for(unsigned ix=0;ix<8;++ix)for(unsigned iy=0;iy<8;++iy)
  for(unsigned tx=0;tx<(mode==2?1:8);++tx)for(unsigned ty=0;ty<(mode==2?1:8);++ty) {
   seed(OBJECTS+3*36,ix,iy,1);
   call(mode==0?0x0805f700:mode==1?0x0805f710:0x0805f818,OBJECTS+3*36,(unsigned short)values[tx],(unsigned short)values[ty]);
   record(out,mode,ix,iy,tx,ty,3,1,0);
  }
 for(unsigned camera=0;camera<2;++camera)for(unsigned pattern=0;pattern<2;++pattern)
  for(unsigned dx=0;dx<8;++dx)for(unsigned dy=0;dy<8;++dy) {
   for(unsigned slot=0;slot<16;++slot)seed(OBJECTS+slot*36,slot%8,(slot*3)%8,(slot+pattern)%2);
   core->busWrite8(core,CAMERA,camera);core->busWrite16(core,CAMERA+4,(unsigned short)values[dx]);core->busWrite16(core,CAMERA+8,(unsigned short)values[dy]);
   call(0x0805f82c,0,0,0);
   for(unsigned slot=0;slot<16;++slot)record(out,3,slot%8,(slot*3)%8,dx,dy,slot,(slot+pattern)%2,camera);
  }
 fclose(out);core->deinit(core);return 0;
}
