/* Original SpinObjectEvent decision without Sprite callbacks / QL playback. */
#define ROPE_MOTION_NO_MAIN
#include "rope_motion_cpu.c"
int main(int argc,char **argv) {
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"rope-spin-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"direction,delay,turns,single,held,finished,out_delay,out_turns,result,out_held,out_finished,action,out_direction,sprite_data1,sprite_data2\n");
 const short delays[]={0,1,2,6,-1,-32768};
 const short turns[]={0,1,2,3,11,12,31,32,255,-1,-32768,32767};
 for(unsigned dir=0;dir<=4;++dir)for(unsigned h=0;h<8;++h)for(unsigned d=0;d<6;++d)for(unsigned t=0;t<12;++t) {
  struct VFile *state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
  unsigned obj=OBJECTS+36*core->busRead8(core,AVATAR+5),spr=0x0202063c+68*core->busRead8(core,AVATAR+4);
  unsigned single=h&1,held=(h>>1)&1,finished=(h>>2)&1;
  core->busWrite8(core,0x03005e88,0);
  core->busWrite32(core,obj,(core->busRead32(core,obj)&~(2|64|128|256))|(single<<1)|(held<<6)|(finished<<7));
  core->busWrite8(core,obj+24,dir|(dir<<4));core->busWrite8(core,obj+28,29);
  core->busWrite16(core,spr+0x30,123);core->busWrite16(core,spr+0x32,456);
  core->busWrite16(core,DATA,delays[d]);core->busWrite16(core,DATA+2,turns[t]);
  unsigned result=call6(0x0808576c,obj),flags=core->busRead32(core,obj);
  fprintf(out,"%u,%d,%d,%u,%u,%u,%d,%d,%u,%u,%u,%u,%u,%d,%d\n",dir,delays[d],turns[t],single,held,finished,
   (short)core->busRead16(core,DATA),(short)core->busRead16(core,DATA+2),result,!!(flags&64),!!(flags&128),
   core->busRead8(core,obj+28),core->busRead8(core,obj+24)&15,(short)core->busRead16(core,spr+0x30),(short)core->busRead16(core,spr+0x32));
 }
 fclose(out);core->deinit(core);return 0;
}
