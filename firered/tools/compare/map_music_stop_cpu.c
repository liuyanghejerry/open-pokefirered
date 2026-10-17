/* Original FadeOutMapMusic/MapMusicMain/FadeOutBody controlled ordering. */
#define main scalar_probe_main
#include "teleport_phase_cpu.c"
#undef main
#define BGM 0x03007300
#define MUSIC_STATE 0x03000fc4
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"map-music-stop-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 unsigned speeds[]={0,1,2,4,8};
 fprintf(out,"active,speed,frame,state,ready,interval,counter,volume,tracks\n");
 for(unsigned active=0;active<2;++active)for(unsigned c=0;c<5;++c) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  /* trackCount zero isolates fade arithmetic; TRACK status models active BGM. */
  core->busWrite8(core,BGM+8,0);core->busWrite32(core,BGM+4,active);core->busWrite8(core,MUSIC_STATE,2);
  call(0x08071ab4,speeds[c],0);
  for(unsigned f=0;f<=16*speeds[c]+2;++f) {
   if(f){call(0x0807194c,0,0);call(0x081dd97c,BGM,0);}
   fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,%u\n",active,speeds[c],f,core->busRead8(core,MUSIC_STATE),call(0x08071ba0,0,0),core->busRead16(core,BGM+0x24),core->busRead16(core,BGM+0x26),core->busRead16(core,BGM+0x28)>>2,!!(core->busRead32(core,BGM+4)&65535));
  }
 }
 fclose(out);core->deinit(core);return 0;
}
