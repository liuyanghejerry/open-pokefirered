/* Execute original AddSpriteToOamBuffer, including OFF and IGNORE_PRIORITY. */
#define main unused_ground_probe
#include "object_ground_cpu.c"
#undef main
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;
 mCoreInitConfig(core,"subsprite-mode");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 struct VFile *v=VFileOpen(argv[2],O_RDONLY);if(!v||!mCoreLoadStateNamed(core,v,0))return 2;v->close(v);
 unsigned limit=core->busRead32(core,0x08008a78),main=core->busRead32(core,0x08008aac),dest=main+0x38;
 core->busWrite8(core,limit,128);FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"graphics,mode,table,parent,flips,index,count,attr0,attr1,attr2\n");
 for(unsigned gfx=0;gfx<152;++gfx){unsigned info=call(0x0805f2c8,gfx,0),base=core->busRead32(core,info+0x10),tables=core->busRead32(core,info+0x14);
  for(unsigned mode=0;mode<4;++mode)for(unsigned table=0;table<3;++table)for(unsigned priority=0;priority<4;++priority)for(unsigned flips=0;flips<4;++flips){
   for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);
   core->busWrite16(core,SPRITE,(core->busRead16(core,base)&0xff00)|60);
   core->busWrite16(core,SPRITE+2,(core->busRead16(core,base+2)&0xc000)|50|((flips&1)<<12)|((flips>>1)<<13));
   core->busWrite16(core,SPRITE+4,123|(priority<<10)|(7<<12));
   core->busWrite32(core,SPRITE+0x18,tables);
   core->busWrite8(core,SPRITE+0x28,-(int)(core->busRead16(core,info+8)/2));
   core->busWrite8(core,SPRITE+0x29,-(int)(core->busRead16(core,info+10)/2));
   core->busWrite8(core,SPRITE+0x42,table|(mode<<6));core->busWrite8(core,FLAGS_OUT,0);
   if(call(0x08008a64,SPRITE,FLAGS_OUT))return 3;unsigned count=core->busRead8(core,FLAGS_OUT);if(count<1||count>4)return 4;
   for(unsigned i=0;i<count;++i)fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",gfx,mode,table,priority,flips,i,count,core->busRead16(core,dest+i*8),core->busRead16(core,dest+i*8+2),core->busRead16(core,dest+i*8+4));
  }
 }
 fclose(out);core->deinit(core);return 0;
}
