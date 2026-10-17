/* Original BPRE ground phase gates, caches and covering filters. */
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
 mCoreInitConfig(core,"ground-state-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 char path[4096];snprintf(path,sizeof(path),"%s/phases.csv",argv[3]);FILE *out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"phase,controls,pair,read_current,read_previous,object_flags,current_cache,previous_cache\n");
 const unsigned functions[]={0x080687f0,0x0806883c,0x08068890};
 const int coords[][4]={{7,7,7,7},{15,12,14,12},{20,12,19,12},{16,17,16,16}};
 const unsigned bits[]={2,3,4,5,18,19,20,21};
 for(unsigned phase=0;phase<3;++phase)for(unsigned controls=0;controls<256;++controls)for(unsigned pair=0;pair<4;++pair) {
  for(unsigned j=0;j<36;++j)core->busWrite8(core,OBJECT+j,0);
  unsigned flags=0x90002001;for(unsigned b=0;b<8;++b)flags|=((controls>>b)&1)<<bits[b];
  core->busWrite32(core,OBJECT,flags);core->busWrite8(core,OBJECT+4,60);core->busWrite8(core,OBJECT+5,16);core->busWrite8(core,OBJECT+8,127);
  core->busWrite16(core,OBJECT+0x10,coords[pair][0]);core->busWrite16(core,OBJECT+0x12,coords[pair][1]);
  core->busWrite16(core,OBJECT+0x14,coords[pair][2]);core->busWrite16(core,OBJECT+0x16,coords[pair][3]);
  call(0x08067c24,OBJECT,0);unsigned cur=core->busRead8(core,OBJECT+30),prev=core->busRead8(core,OBJECT+31);
  core->busWrite8(core,OBJECT+30,0x99);core->busWrite8(core,OBJECT+31,0x77);
  for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);core->busWrite8(core,SPRITE+0x3e,3);
  call(functions[phase],OBJECT,SPRITE);
  fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u\n",phase,controls,pair,cur,prev,core->busRead32(core,OBJECT),core->busRead8(core,OBJECT+30),core->busRead8(core,OBJECT+31));
 }
 fclose(out);snprintf(path,sizeof(path),"%s/filters.csv",argv[3]);out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"controls,filter,input_effects,object_flags,effects\n");
 for(unsigned controls=0;controls<256;++controls)for(unsigned filter=0;filter<2;++filter) {
  unsigned flags=0x90002001;for(unsigned b=0;b<8;++b)flags|=((controls>>b)&1)<<bits[b];
  core->busWrite32(core,OBJECT,flags);core->busWrite32(core,FLAGS_OUT,0xa555aaa0);
  call(filter?0x080687d4:0x0806879c,OBJECT,FLAGS_OUT);
  fprintf(out,"%u,%u,%u,%u,%u\n",controls,filter,0xa555aaa0,core->busRead32(core,OBJECT),core->busRead32(core,FLAGS_OUT));
 }
 fclose(out);snprintf(path,sizeof(path),"%s/covering.csv",argv[3]);out=fopen(path,"w");if(!out)return 2;
 fprintf(out,"current,previous,covering,object_flags,effects\n");
 const unsigned getters[]={0x08067d68,0x08067db8,0x08067e6c,0x08067ebc};
 for(unsigned cur=0;cur<256;++cur)for(unsigned mode=0;mode<5;++mode)for(unsigned covering=0;covering<16;++covering) {
  unsigned prev=mode==0?0:mode==1?0x17:mode==2?0x28:mode==3?255:cur;
  unsigned flags=0x90002001|(covering<<18);core->busWrite32(core,OBJECT,flags);
  core->busWrite8(core,OBJECT+30,cur);core->busWrite8(core,OBJECT+31,prev);core->busWrite32(core,FLAGS_OUT,0x804);
  for(unsigned i=0;i<4;++i)call(getters[i],OBJECT,FLAGS_OUT);
  fprintf(out,"%u,%u,%u,%u,%u\n",cur,prev,covering,core->busRead32(core,OBJECT),core->busRead32(core,FLAGS_OUT));
 }
 fclose(out);core->deinit(core);return 0;
}
