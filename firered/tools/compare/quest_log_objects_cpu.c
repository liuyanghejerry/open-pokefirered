/* Original BPRE QL_RecordObjects controlled calls; no natural recording claim. */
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
#define SCENE 0x0203e000
#define RECORD_OBJECTS 0x0815a008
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
 mCoreInitConfig(core,"quest-log-objects-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 unsigned char original[576];for(unsigned j=0;j<576;++j)original[j]=core->busRead8(core,OBJECTS+j);
 FILE *out=fopen(argv[3],"wb");if(!out)return 2;
 for(unsigned mode=0;mode<35;++mode) {
  for(unsigned slot=0;slot<16;++slot) {
   unsigned addr=OBJECTS+slot*36;
   for(unsigned j=0;j<36;++j)core->busWrite8(core,addr+j,mode==0?original[slot*36+j]:(slot*37+j*19+mode*11)&255);
   if(mode)core->busWrite32(core,addr,mode<=32?1u<<(mode-1):mode==33?0xffffffffu:(slot%2?0xaaaaaaaa:0x55555555));
  }
  for(unsigned j=0;j<0x668;++j)core->busWrite8(core,SCENE+j,(j>=8&&j<0x148)?0:0xcc);
  call(RECORD_OBJECTS,SCENE,0);
  for(unsigned j=0;j<0x668;++j)if((j<8||j>=0x148)&&core->busRead8(core,SCENE+j)!=0xcc)return 3;
  for(unsigned j=0;j<576;++j)fputc(core->busRead8(core,OBJECTS+j),out);
  for(unsigned j=0;j<320;++j)fputc(core->busRead8(core,SCENE+8+j),out);
 }
 fclose(out);fprintf(stderr,"35 arrays, 560 records; scene boundaries unchanged\n");
 core->deinit(core);return 0;
}
