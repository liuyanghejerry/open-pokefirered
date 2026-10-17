/* Controlled BPRE FallWarpEffect_1/_2; no natural dispatcher or scheduler. */
#define main teleport_reference_main
#include "teleport_phase_cpu.c"
#undef main
#define TASK (0x03005090+15*40)
static unsigned obj,spr,camera,weather;
static void init(const char *state,unsigned phase,int index,unsigned dir,unsigned mode,unsigned table,unsigned priority,unsigned guard,unsigned palette){
 struct VFile *s=VFileOpen(state,O_RDONLY);if(!s||!mCoreLoadStateNamed(core,s,0))exit(2);s->close(s);
 obj=OBJECTS+36*core->busRead8(core,AVATAR+5);spr=0x0202063c+68*core->busRead8(core,AVATAR+4);
 camera=call(0x0805fa60,0,0);if(camera<0x0202063c||camera>=0x0202173c){fprintf(stderr,"no camera %08x\n",camera);exit(2);}
 weather=core->busRead32(core,0x0807aa84)+core->busRead32(core,0x0807aa88);
 for(unsigned j=0;j<16;j++)core->busWrite16(core,TASK+8+2*j,(short)(j*257-2000));
 core->busWrite16(core,TASK+8,index);core->busWrite32(core,obj,0xa1a18501|(guard&1?2:0)|(guard&2?64:0));
 core->busWrite8(core,obj+24,dir|(dir<<4));core->busWrite8(core,obj+28,0x55);
 core->busWrite8(core,spr+5,priority);core->busWrite8(core,spr+0x42,table|(mode<<6));core->busWrite16(core,spr+0x32,99);
 core->busWrite8(core,AVATAR+6,0xa5);core->busWrite16(core,camera+0x30,123);core->busWrite8(core,weather,palette);
}
static void row(FILE *out,unsigned id,unsigned phase,unsigned dir){
 fprintf(out,"%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,",id,phase,dir,core->busRead8(core,weather),core->busRead32(core,obj),core->busRead8(core,spr+5),core->busRead8(core,spr+0x42),core->busRead8(core,obj+28),core->busRead16(core,spr+0x32),core->busRead8(core,AVATAR+6));
 for(unsigned j=0;j<32;j++)fprintf(out,"%02x",core->busRead8(core,TASK+8+j));
 unsigned ret=call(phase==1?0x080844bc:0x08084564,TASK,0);
 fprintf(out,",%u,%u,%u,%u,%u,%u,%u,%u,",ret,core->busRead32(core,obj),core->busRead8(core,spr+5),core->busRead8(core,spr+0x42),core->busRead8(core,obj+28),core->busRead16(core,spr+0x32),core->busRead8(core,AVATAR+6),core->busRead16(core,camera+0x30));
 for(unsigned j=0;j<32;j++)fprintf(out,"%02x",core->busRead8(core,TASK+8+j));fputc('\n',out);
}
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;mCoreInitConfig(core,"fall-entry-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"case,phase,direction,palette,flags,priority,packed,action,sprite_data2,prevent_step,data,ret,out_flags,out_priority,out_packed,out_action,out_sprite_data2,out_prevent_step,out_camera_data1,out_data\n");unsigned id=0;
 for(unsigned dir=1;dir<=4;dir++)for(unsigned mode=0;mode<4;mode++)for(unsigned table=0;table<2;table++)for(unsigned priority=0;priority<256;priority++){
  init(argv[2],1,0,dir,mode,table?63:0,priority,0,1);row(out,id++,1,dir);
 }
 for(unsigned dir=1;dir<=4;dir++)for(unsigned guard=1;guard<4;guard++)for(unsigned mode=0;mode<4;mode++){
  init(argv[2],1,0,dir,mode,63,0xa5,guard,1);row(out,id++,1,dir);
 }
 int indices[]={-32768,1,32767,0};
 for(unsigned palette=0;palette<256;palette++)for(unsigned i=0;i<4;i++){
  init(argv[2],2,indices[i],1,3,63,0xa5,0,palette);row(out,id++,2,1);
 }
 fclose(out);core->deinit(core);return 0;
}
