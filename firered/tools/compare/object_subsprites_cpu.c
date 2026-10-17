/* Read actual BPRE graphics-info and all six native subsprite tables. */
#define main unused_scalar_probe
#include "teleport_phase_cpu.c"
#undef main
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"object-subsprites");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 struct VFile *v=VFileOpen(argv[2],O_RDONLY);if(!v||!mCoreLoadStateNamed(core,v,0))return 2;v->close(v);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 unsigned dims[3][4][2]={{{8,8},{16,16},{32,32},{64,64}},{{16,8},{32,8},{32,16},{64,32}},{{8,16},{8,32},{16,32},{32,64}}};
 fprintf(out,"graphics,table,part,count,x,y,width,height,tile_offset,priority\n");
 for(unsigned gfx=0;gfx<152;++gfx){unsigned info=call(0x0805f2c8,gfx,0),tables=core->busRead32(core,info+0x14);
  for(unsigned t=0;t<6;++t){unsigned count=tables?core->busRead8(core,tables+t*8):0,parts=tables?core->busRead32(core,tables+t*8+4):0;
   if(!count){fprintf(out,"%u,%u,-1,0,0,0,0,0,0,0\n",gfx,t);continue;}
   if(count>32||!parts)return 2;
   for(unsigned p=0;p<count;++p){unsigned at=parts+p*4,bits=core->busRead16(core,at+2),shape=bits&3,size=(bits>>2)&3;if(shape>=3)return 2;
    fprintf(out,"%u,%u,%u,%u,%d,%d,%u,%u,%u,%u\n",gfx,t,p,count,(signed char)core->busRead8(core,at),(signed char)core->busRead8(core,at+1),dims[shape][size][0],dims[shape][size][1],(bits>>4)&1023,bits>>14);
   }
  }
 }
 fclose(out);core->deinit(core);return 0;
}
