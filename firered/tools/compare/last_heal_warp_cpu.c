/* SetLastHealLocationWarp and the whole WarpData copy, including padding. */
#define main scalar_probe_main
#include "teleport_phase_cpu.c"
#undef main
static void bytes(FILE *out, unsigned address) {
 for(unsigned i=0;i<8;++i)fprintf(out,"%02x",core->busRead8(core,address+i));
}
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"last-heal-warp-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"kind,id,seed,before,last_heal,destination\n");
 for(unsigned kind=0;kind<2;++kind)for(unsigned seed=0;seed<(kind?64:4);++seed)
 for(unsigned id=0;id<(kind?1:256);++id) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned h=core->busRead32(core,0x03005008)+0x1c,d=0x02031dbc;
  for(unsigned i=0;i<8;++i) {
   core->busWrite8(core,h+i,(seed*67+i*29+131)&255);
   core->busWrite8(core,d+i,0x5a);
  }
  fprintf(out,"%u,%u,%u,",kind,id,seed);bytes(out,h);
  if(!kind)call(0x080554cc,id,0);
  fprintf(out,",");bytes(out,h);
  call(0x080554a4,0,0);fprintf(out,",");bytes(out,d);fprintf(out,"\n");
 }
 fclose(out);core->deinit(core);return 0;
}
