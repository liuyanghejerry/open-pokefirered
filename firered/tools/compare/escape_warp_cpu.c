/* SetEscapeWarp and SetWarpDestinationToEscapeWarp, original BPRE code. */
#define main teleport_probe_main
#include "teleport_phase_cpu.c"
#undef main
static unsigned set_escape(unsigned group,unsigned number,unsigned id,int x,int y) {
 struct ARMCore *cpu=core->cpu;_ARMSetMode(cpu,MODE_THUMB);cpu->cpsr.i=1;
 cpu->gprs[ARM_SP]=0x03007d00;cpu->gprs[ARM_LR]=RETURN_PC|1;
 cpu->gprs[0]=group;cpu->gprs[1]=number;cpu->gprs[2]=id;cpu->gprs[3]=x;
 core->busWrite32(core,0x03007d00,y);cpu->gprs[ARM_PC]=0x080555a0;ThumbWritePC(cpu);
 for(unsigned step=0;step<200000;++step) {
  unsigned pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
  if(pc==RETURN_PC)return cpu->gprs[0];core->step(core);
 }
 exit(2);
}
static void bytes(FILE *out,unsigned address) {
 for(unsigned i=0;i<8;++i)fprintf(out,"%02x",core->busRead8(core,address+i));
}
#ifndef ESCAPE_WARP_NO_MAIN
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"escape-warp-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"kind,seed,group,number,id,x,y,before,escape,destination\n");
 const int boundary[]={0,127,128,255,256,-129,-32768,32767};
 for(unsigned kind=0;kind<2;++kind)for(unsigned seed=0;seed<(kind?64:8);++seed)
 for(unsigned v=0;v<(kind?1:256);++v) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned h=core->busRead32(core,0x03005008)+0x24,d=0x02031dbc;
  unsigned group=v,number=(v*17+seed)&255,id=(v*29+seed*7)&255;
  int x=boundary[seed%8]+(int)v,y=boundary[(seed+3)%8]-(int)v;
  for(unsigned i=0;i<8;++i){core->busWrite8(core,h+i,(seed*67+i*29+131)&255);core->busWrite8(core,d+i,0x5a);}
  fprintf(out,"%u,%u,%u,%u,%u,%d,%d,",kind,seed,group,number,id,x,y);bytes(out,h);
  if(!kind)set_escape(group,number,id,x,y);
  fprintf(out,",");bytes(out,h);call(0x080555e0,0,0);fprintf(out,",");bytes(out,d);fprintf(out,"\n");
 }
 fclose(out);core->deinit(core);return 0;
}

#endif
