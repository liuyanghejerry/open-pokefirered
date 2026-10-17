/* Original last-heal TELEPORT warp versus whiteout interior warp. */
#define main scalar_probe_main
#include "teleport_phase_cpu.c"
#undef main
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"heal-warp-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"id,group,num,warp,x,y,whiteout_group,whiteout_num,whiteout_warp,whiteout_x,whiteout_y\n");
 for(unsigned id=1;id<=20;++id) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  call(0x080554cc,id,0);call(0x080554a4,0,0);
  unsigned d=0x02031dbc;
  fprintf(out,"%u,%u,%u,%d,%d,%d,",id,core->busRead8(core,d),core->busRead8(core,d+1),(signed char)core->busRead8(core,d+2),(short)core->busRead16(core,d+4),(short)core->busRead16(core,d+6));
  call(0x080554bc,0,0);
  fprintf(out,"%u,%u,%d,%d,%d\n",core->busRead8(core,d),core->busRead8(core,d+1),(signed char)core->busRead8(core,d+2),(short)core->busRead16(core,d+4),(short)core->busRead16(core,d+6));
 }
 fclose(out);core->deinit(core);return 0;
}
