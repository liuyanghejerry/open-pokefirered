/* Controlled original BPRE FallWarpEffect_3/4/5/6 scalar callbacks. */
#define main teleport_reference_main
#include "teleport_phase_cpu.c"
#undef main
#define TASK (0x03005090+15*40)
#define PAN_X 0x03000e98
#define PAN_Y 0x03000e9a
#define PAN_CALLBACK 0x03000ea0
static unsigned obj,spr,offset_y;
static void init_case(const char *state_path,unsigned phase,int y,int corner,int camera,int y2,int speed,int count,int guard,int saved,int mode,int table){
 struct VFile *s=VFileOpen(state_path,O_RDONLY);if(!s||!mCoreLoadStateNamed(core,s,0))exit(2);s->close(s);
 obj=OBJECTS+36*core->busRead8(core,AVATAR+5);spr=0x0202063c+68*core->busRead8(core,AVATAR+4);
 offset_y=core->busRead32(core,0x080845ec);
 for(unsigned i=0;i<16;i++)core->busWrite16(core,TASK+8+2*i,(short)(i*257-2000));
 core->busWrite16(core,TASK+8,phase-1);core->busWrite16(core,TASK+10,speed);core->busWrite16(core,TASK+12,count);core->busWrite16(core,TASK+14,guard);core->busWrite16(core,TASK+16,saved);
 core->busWrite32(core,obj,0xa5a5a5a5);core->busWrite16(core,spr+0x22,y);core->busWrite8(core,spr+0x29,corner);core->busWrite16(core,spr+0x26,y2);core->busWrite8(core,spr+5,0xa5);core->busWrite8(core,spr+0x42,table|(mode<<6));core->busWrite16(core,offset_y,camera);
 core->busWrite16(core,PAN_X,0x5555);core->busWrite16(core,PAN_Y,0xaaaa);core->busWrite32(core,PAN_CALLBACK,0x08000001);
}
static void row(FILE *out,unsigned id,unsigned phase){
 static const unsigned fn[]={0x08084580,0x080845f4,0x080846ac,0x080846c8};
 fprintf(out,"%u,%u,%d,%d,%d,%d,%u,%u,%u,",id,phase,(short)core->busRead16(core,spr+0x22),(signed char)core->busRead8(core,spr+0x29),(short)core->busRead16(core,offset_y),(short)core->busRead16(core,spr+0x26),core->busRead32(core,obj),core->busRead8(core,spr+5),core->busRead8(core,spr+0x42));
 for(unsigned j=0;j<32;j++)fprintf(out,"%02x",core->busRead8(core,TASK+8+j));
 unsigned ret=call(fn[phase-3],TASK,0);
 fprintf(out,",%u,%d,%u,%u,%u,%u,%u,%u,",ret,(short)core->busRead16(core,spr+0x26),core->busRead32(core,obj),core->busRead8(core,spr+5),core->busRead8(core,spr+0x42),core->busRead16(core,PAN_X),core->busRead16(core,PAN_Y),core->busRead32(core,PAN_CALLBACK));
 for(unsigned j=0;j<32;j++)fprintf(out,"%02x",core->busRead8(core,TASK+8+j));fputc('\n',out);
}
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;mCoreInitConfig(core,"fall-phase-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"case,phase,y,corner,camera,y2,flags,priority_byte,packed,data,ret,out_y2,out_flags,out_priority_byte,out_packed,pan_x,pan_y,pan_callback,out_data\n");unsigned id=0;
 int ys[]={-32768,-128,0,64,127,32767},corners[]={-32,-16,0,16},cams[]={-160,0,160};
 for(unsigned y=0;y<6;y++)for(unsigned c=0;c<4;c++)for(unsigned k=0;k<3;k++)for(unsigned mode=0;mode<4;mode++)for(unsigned table=0;table<2;table++){
  init_case(argv[2],3,ys[y],corners[c],cams[k],-123,9,15,0,1,mode,table?63:0);row(out,id++,3);
 }
 int y2s[]={-32768,-40,-17,-16,-1,0,32760,32767},speeds[]={1,2,4,8,-1},counts[]={0,15,16};
 for(unsigned y=0;y<8;y++)for(unsigned speed=0;speed<5;speed++)for(unsigned count=0;count<3;count++)for(unsigned guard=0;guard<2;guard++)for(unsigned saved=0;saved<4;saved++)for(unsigned mode=0;mode<4;mode++)for(unsigned table=0;table<2;table++){
  init_case(argv[2],4,64,-16,0,y2s[y],speeds[speed],counts[count],guard,saved,mode,table?63:0);row(out,id++,4);
 }
 for(unsigned mode=0;mode<4;mode++){init_case(argv[2],5,64,-16,0,0,-3,32767,1,mode,2,63);row(out,id++,5);}
 int shakes[]={-32768,-4,-2,-1,0,1,2,4,32767},times[]={-32768,0,3,4,32767};
 for(unsigned a=0;a<9;a++)for(unsigned t=0;t<5;t++){init_case(argv[2],6,64,-16,0,0,shakes[a],times[t],1,1,2,63);row(out,id++,6);}
 fclose(out);core->deinit(core);return 0;
}
