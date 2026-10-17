/* Original TELEPORT arrival Task1 and weather predicate. Controlled calls. */
#define main scalar_probe_main
#include "teleport_phase_cpu.c"
#undef main
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"teleport-initialization-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 const short ys[]={64,80,-64,32760,0,160,-32768,32767};
 const signed char corners[]={-16,-32,-8,-128,0,16,127,-1};
 const short offsets[]={0,-16,120,32767,-32768,-160,-1,16};
 fprintf(out,"weather,direction,mode,y,corner,offset,ready,y2,invisible,data\n");
 for(unsigned w=0;w<256;++w)for(unsigned dir=1;dir<=4;++dir)for(unsigned mode=0;mode<4;++mode)for(unsigned g=0;g<8;++g) {
  /* All 256 palette states are tested once; real four states cover all geometry. */
  if(w>=4&&(dir!=1||mode!=0||g!=0))continue;
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned object=OBJECTS+36*core->busRead8(core,AVATAR+5),sprite=0x0202063c+68*core->busRead8(core,AVATAR+4),task=0x03005090+15*40;
  for(unsigned j=0;j<40;++j)core->busWrite8(core,task+j,0);
  core->busWrite32(core,object,core->busRead32(core,object)|(1<<13));
  core->busWrite8(core,object+24,dir|(dir<<4));core->busWrite16(core,sprite+0x22,ys[g]);core->busWrite16(core,sprite+0x26,37);
  core->busWrite8(core,sprite+0x29,corners[g]);core->busWrite16(core,0x02021bca,offsets[g]);
  core->busWrite8(core,sprite+0x42,(core->busRead8(core,sprite+0x42)&63)|(mode<<6));
  core->busWrite8(core,0x02037f34+0x6c6,w);
  unsigned ready=call(0x0807aa70,0,0);call(0x08085e0c,task,0);
  fprintf(out,"%u,%u,%u,%d,%d,%d,%u,%d,%u,",w,dir,mode,ys[g],corners[g],offsets[g],ready,(short)core->busRead16(core,sprite+0x26),!!(core->busRead32(core,object)&(1<<13)));
  for(unsigned j=0;j<32;++j)fprintf(out,"%02x",core->busRead8(core,task+8+j));fprintf(out,"\n");
 }
 fclose(out);core->deinit(core);return 0;
}
