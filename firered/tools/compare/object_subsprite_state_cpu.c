/* Original Sprite table writes, preserved mode bits and FireRed long-grass stub. */
#define main unused_ground_probe
#include "object_ground_cpu.c"
#undef main
int main(int argc,char **argv) {
 if(argc!=6)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"subsprite-state");if(!mCoreLoadFile(core,argv[1]))return 2;
 core->reset(core);struct VFile *state=VFileOpen(argv[2],O_RDONLY);
 if(!state||!mCoreLoadStateNamed(core,state,0))return 2;state->close(state);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"operation,pair,fixed,previous,table_byte,oam_byte,current_tile,previous_tile,result_elevations,result_table_byte,result_oam_byte\n");
 const int coords[][4]={{7,7,7,7},{15,12,14,12},{20,12,19,12},{16,17,16,16}};
 for(unsigned pair=0;pair<4;++pair)for(unsigned fixed=0;fixed<2;++fixed)for(unsigned previous=0;previous<16;++previous)for(unsigned table=0;table<256;++table)for(unsigned oam=0;oam<2;++oam) {
  for(unsigned j=0;j<36;++j)core->busWrite8(core,OBJECT+j,0);
  for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);
  core->busWrite32(core,OBJECT,1|(fixed<<26));
  core->busWrite8(core,OBJECT+11,(previous<<4)|((previous+5)&15));
  core->busWrite16(core,OBJECT+16,coords[pair][0]);core->busWrite16(core,OBJECT+18,coords[pair][1]);
  core->busWrite16(core,OBJECT+20,coords[pair][2]);core->busWrite16(core,OBJECT+22,coords[pair][3]);
  unsigned cur=call(0x08058d44,coords[pair][0],coords[pair][1]);unsigned prev=call(0x08058d44,coords[pair][2],coords[pair][3]);
  unsigned ob=oam?0xff:0xa1;
  core->busWrite8(core,SPRITE+0x42,table);core->busWrite8(core,SPRITE+5,ob);
  call(0x080681ec,OBJECT,SPRITE);
  fprintf(out,"0,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",pair,fixed,previous,table,ob,cur,prev,core->busRead8(core,OBJECT+11),core->busRead8(core,SPRITE+0x42),core->busRead8(core,SPRITE+5));
 }
 for(unsigned behavior=0;behavior<256;++behavior)for(unsigned disable=0;disable<2;++disable) {
  core->busWrite32(core,OBJECT,1|(disable<<4));core->busWrite8(core,OBJECT+30,behavior);core->busWrite8(core,OBJECT+31,behavior);
  core->busWrite8(core,SPRITE+0x42,0xc5);core->busWrite8(core,SPRITE+5,0xa9);core->busWrite8(core,OBJECT+11,0x43);
  unsigned result=call(0x08059f4c,behavior,0);if(result)return 3;
  call(0x08068154,OBJECT,SPRITE);
  fprintf(out,"1,%u,%u,4,197,169,%u,%u,%u,%u,%u\n",behavior,disable,behavior,behavior,core->busRead8(core,OBJECT+11),core->busRead8(core,SPRITE+0x42),core->busRead8(core,SPRITE+5));
 }
 fclose(out);out=fopen(argv[4],"w");if(!out)return 2;
 fprintf(out,"graphics,width,height\n");
 unsigned dimensions[3][4][2]={{{8,8},{16,16},{32,32},{64,64}},{{16,8},{32,8},{32,16},{64,32}},{{8,16},{8,32},{16,32},{32,64}}};
 for(unsigned gfx=0;gfx<152;++gfx){unsigned info=call(0x0805f2c8,gfx,0),oam=core->busRead32(core,info+0x10);
  unsigned shape=core->busRead8(core,oam+1)>>6,size=core->busRead8(core,oam+3)>>6;if(shape>=3)return 4;
  fprintf(out,"%u,%u,%u\n",gfx,dimensions[shape][size][0],dimensions[shape][size][1]);
 }
 fclose(out);out=fopen(argv[5],"wb");if(!out)return 2;
 const unsigned pictures[]={93,108},sizes[]={256,2048};
 for(unsigned i=0;i<2;++i){unsigned info=call(0x0805f2c8,pictures[i],0),images=core->busRead32(core,info+0x1c),tiles=core->busRead32(core,images);
  if(core->busRead16(core,images+4)!=sizes[i])return 5;
  for(unsigned j=0;j<sizes[i];++j)fputc(core->busRead8(core,tiles+j),out);
 }
 fclose(out);core->deinit(core);return 0;
}
