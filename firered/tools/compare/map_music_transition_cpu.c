/* Unmodified BPRE MapMusic control setters and one Main poll. */
#define main unused_scalar_main
#include "teleport_phase_cpu.c"
#undef main
#define CURRENT 0x03000fc0
#define NEXT 0x03000fc2
#define STATE 0x03000fc4
#define FADE_IN 0x03000fc5
#define BGM 0x03007300
#define TASKS 0x03005090
static unsigned call3(unsigned fn,unsigned a,unsigned b,unsigned c) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);cpu->cpsr.i=1;
 cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=a;cpu->gprs[1]=b;cpu->gprs[2]=c;cpu->gprs[3]=0;
 cpu->gprs[ARM_PC]=fn;ThumbWritePC(cpu);
 for(unsigned i=0;i<200000;++i){unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);if(pc==RETURN_PC)return cpu->gprs[0];core->step(core);}
 fprintf(stderr,"timeout %08x\n",fn);exit(2);
}
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"map-music-transition");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 unsigned states[]={0,1,2,3,4,5,6,7,8,255},songs[]={0,293,65535},speeds[]={0,4,255};
 unsigned functions[]={0x0807194c,0x08071a44,0x08071a74,0x08071a94,0x08071ab4,0x08071aec,0x08071b20};
 fprintf(out,"op,initial_state,active,fanfare,song,speed,current,next,state,fade_in,ready,fade_interval\n");
 for(unsigned op=0;op<7;++op)for(unsigned i=0;i<10;++i)for(unsigned active=0;active<2;++active)for(unsigned fan=0;fan<2;++fan)for(unsigned song=0;song<3;++song)for(unsigned speed=0;speed<3;++speed){
  struct VFile *v=VFileOpen(argv[2],O_RDONLY);if(!v||!mCoreLoadStateNamed(core,v,0))return 2;v->close(v);
  for(unsigned j=0;j<16*40;++j)core->busWrite8(core,TASKS+j,0);
  if(fan){core->busWrite32(core,TASKS+15*40,0x08071cbd);core->busWrite8(core,TASKS+15*40+4,1);}
  core->busWrite16(core,CURRENT,301);core->busWrite16(core,NEXT,songs[song]);core->busWrite8(core,STATE,states[i]);core->busWrite8(core,FADE_IN,speeds[speed]);
  core->busWrite8(core,BGM+8,0);core->busWrite32(core,BGM+4,active);core->busWrite16(core,BGM+0x24,9);core->busWrite16(core,BGM+0x26,7);core->busWrite16(core,BGM+0x28,128);
  if(op==4)call(functions[op],speeds[speed],0);
  else call3(functions[op],songs[song],speeds[speed],speeds[speed]);
  fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",op,states[i],active,fan,songs[song],speeds[speed],core->busRead16(core,CURRENT),core->busRead16(core,NEXT),core->busRead8(core,STATE),core->busRead8(core,FADE_IN),call(0x08071ba0,0,0),core->busRead16(core,BGM+0x24));
 }
 fclose(out);core->deinit(core);return 0;
}
