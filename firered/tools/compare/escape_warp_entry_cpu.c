/* UpdateEscapeWarp controlled with real source/destination map headers. */
#define ESCAPE_WARP_NO_MAIN
#include "escape_warp_cpu.c"
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"escape-entry-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 const unsigned groups[]={3,1,3,4,1},numbers[]={22,0,0,0,1};
 const char *names[]={"Route4","ViridianForest","PalletTown","PalletTown_PlayersHouse_1F","MtMoon_1F"};
 const short xs[]={7,127,128,134,32767,-32768,0,-1},ys[]={7,134,127,128,-32768,32767,-1,0};
 fprintf(out,"source,destination,direction,x,y,before,escape,dest_before,dest_after\n");
 for(unsigned s=0;s<5;++s)for(unsigned dest=0;dest<2;++dest)for(unsigned dir=0;dir<5;++dir)for(unsigned g=0;g<8;++g) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned sb=core->busRead32(core,0x03005008),h=sb+0x24,d=0x02031dbc,obj=OBJECTS+36*core->busRead8(core,AVATAR+5);
  core->busWrite8(core,sb+4,groups[s]);core->busWrite8(core,sb+5,numbers[s]);
  core->busWrite8(core,d,dest?4:3);core->busWrite8(core,d+1,dest?0:22);
  core->busWrite8(core,obj+24,dir|(dir<<4));
  for(unsigned i=0;i<8;++i)core->busWrite8(core,h+i,(s*67+g*11+i*29+131)&255);
  fprintf(out,"%s,%s,%u,%d,%d,",names[s],dest?"PalletTown_PlayersHouse_1F":"Route4",dir,xs[g],ys[g]);bytes(out,h);fprintf(out,",");
  unsigned before[8];for(unsigned i=0;i<8;++i)before[i]=core->busRead8(core,d+i);
  call(0x0805550c,(unsigned)(int)xs[g],(unsigned)(int)ys[g]);bytes(out,h);fprintf(out,",");
  for(unsigned i=0;i<8;++i)fprintf(out,"%02x",before[i]);fprintf(out,",");bytes(out,d);fprintf(out,"\n");
 }
 fclose(out);core->deinit(core);return 0;
}
