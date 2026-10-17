/* Controlled BPRE DIG/Escape Rope vertical helpers; no ROM modifications. */
#define main teleport_probe_main
#include "teleport_phase_cpu.c"
#undef main
#define DATA 0x0203fc00
static unsigned call6(unsigned fn,unsigned obj) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);cpu->cpsr.i=1;
 cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=obj;cpu->gprs[1]=DATA;cpu->gprs[2]=DATA+2;cpu->gprs[3]=DATA+4;
 core->busWrite32(core,0x03007d00,DATA+6);core->busWrite32(core,0x03007d04,DATA+8);
 cpu->gprs[ARM_PC]=fn;ThumbWritePC(cpu);
 for(unsigned step=0;step<200000;++step) {
  unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
  if(pc==RETURN_PC)return cpu->gprs[0];core->step(core);
 }
 fprintf(stderr,"timeout fn=%08x\n",fn);exit(2);
}
static void snapshot(FILE *out,unsigned obj,unsigned spr,unsigned result) {
 fprintf(out,"%d,%u,%u,%u,%u,%u,",(short)core->busRead16(core,spr+0x26),
 (core->busRead8(core,spr+5)>>2)&3,core->busRead8(core,spr+0x43),
 core->busRead8(core,spr+0x42)>>6,!!(core->busRead32(core,obj)&(1u<<26)),result);
 for(unsigned j=0;j<32;++j)fprintf(out,"%02x",core->busRead8(core,DATA+j));
}

#ifndef ROPE_MOTION_NO_MAIN
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"rope-motion-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"kind,y2,priority,subpriority,mode,fixed,unused,data,out_y2,out_priority,out_subpriority,out_mode,out_fixed,moving,out_data\n");
 const short offsets[]={0,-8,-16,-84,-88,-4,32767,-32768};
 const short ys[]={0,37,-16,32767,-32768,160,-88,255};
 for(unsigned kind=0;kind<2;++kind)for(unsigned state_id=0;state_id<5;++state_id)
 for(unsigned mode=0;mode<4;++mode)for(unsigned priority=0;priority<4;++priority)
 for(unsigned fixed=0;fixed<2;++fixed)for(unsigned g=0;g<8;++g) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned obj=OBJECTS+36*core->busRead8(core,AVATAR+5),spr=0x0202063c+68*core->busRead8(core,AVATAR+4);
  for(unsigned j=0;j<16;++j)core->busWrite16(core,DATA+2*j,0xa5f0+j);
  core->busWrite16(core,DATA,state_id);core->busWrite16(core,DATA+2,offsets[g]);
  core->busWrite16(core,spr+0x26,ys[g]);
  core->busWrite32(core,obj,(core->busRead32(core,obj)&~(1u<<26))|(fixed<<26));
  core->busWrite8(core,spr+5,(core->busRead8(core,spr+5)&~12)|(priority<<2));
  core->busWrite8(core,spr+0x43,(g%3==0?0:g%3==1?127:255));
  core->busWrite8(core,spr+0x42,(core->busRead8(core,spr+0x42)&63)|(mode<<6));
  for(unsigned frame=0;frame<3;++frame) {
   fprintf(out,"%u,",kind);snapshot(out,obj,spr,0);fprintf(out,",");
   unsigned result=call6(kind?0x080858a4:0x080857f0,obj);snapshot(out,obj,spr,result);fprintf(out,"\n");
  }
 }
 fclose(out);core->deinit(core);return 0;
}

#endif
