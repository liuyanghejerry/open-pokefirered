/* Controlled original BPRE FallWarpEffect_7 branches on an unchanged grid. */
#define main teleport_reference_main
#include "teleport_phase_cpu.c"
#undef main
#define TASK (0x03005090+15*40)
#define PAN_X 0x03000e98
#define PAN_Y 0x03000e9a
#define PAN_CALLBACK 0x03000ea0
static void load(const char *state){struct VFile *s=VFileOpen(state,O_RDONLY);if(!s||!mCoreLoadStateNamed(core,s,0))exit(2);s->close(s);}
int main(int argc,char **argv){
 if(argc!=4)return 2;core=mCoreFind(argv[1]);if(!core||!core->init(core))return 2;mCoreInitConfig(core,"fall-finish-probe");if(!mCoreLoadFile(core,argv[1]))return 2;core->reset(core);
 load(argv[2]);unsigned sb=core->busRead32(core,0x03005008);core->busWrite8(core,sb+4,1);core->busWrite8(core,sb+5,86);
 int coords[2][2]={{-1,-1},{-1,-1}};unsigned behaviors[2]={0,0};
 for(int y=7;y<40;y++)for(int x=7;x<32;x++){
  unsigned behavior=call(0x08058f78,x,y),kind=call(0x08055b38,behavior,0)?1:0;
  if(coords[kind][0]<0){coords[kind][0]=x;coords[kind][1]=y;behaviors[kind]=behavior;}
 }
 if(coords[0][0]<0||coords[1][0]<0){fprintf(stderr,"no grid examples\n");return 2;}
 fprintf(stderr,"land %d,%d behavior=%u water %d,%d behavior=%u\n",coords[0][0],coords[0][1],behaviors[0],coords[1][0],coords[1][1],behaviors[1]);
 FILE *out=fopen(argv[3],"w");if(!out)return 2;
 fprintf(out,"case,group,map,water,x,y,behavior,already_surfing,var_initial,avatar_flags,field_effect_id,sprites_in_use,data,ret,var_out,out_avatar_flags,out_transition_flags,out_field_effect_id,out_prevent_step,out_controls_lock,out_camera_data1,out_pan_x,out_pan_y,out_pan_callback,out_help,out_task_active,out_data\n");
 unsigned groups[]={3,1,1,1},maps[]={0,86,87,85},id=0;
 for(unsigned m=0;m<4;m++)for(unsigned water=0;water<2;water++)for(unsigned surf=0;surf<2;surf++)for(unsigned var=0;var<2;var++){
  load(argv[2]);sb=core->busRead32(core,0x03005008);core->busWrite8(core,sb+4,groups[m]);core->busWrite8(core,sb+5,maps[m]);
  unsigned obj=OBJECTS+36*core->busRead8(core,AVATAR+5),camera=call(0x0805fa60,0,0);
  core->busWrite16(core,obj+16,coords[water][0]);core->busWrite16(core,obj+18,coords[water][1]);
  core->busWrite8(core,AVATAR,surf?0x28:0x21);core->busWrite8(core,AVATAR+1,0);core->busWrite8(core,AVATAR+6,1);core->busWrite8(core,obj+26,0x55);
  core->busWrite32(core,TASK,0x08084485);core->busWrite8(core,TASK+4,1);core->busWrite8(core,TASK+5,254);core->busWrite8(core,TASK+6,255);
  for(unsigned j=0;j<16;j++)core->busWrite16(core,TASK+8+2*j,(short)(j*257-2000));core->busWrite16(core,TASK+8,6);
  unsigned varptr=call(0x0806e454,0x4001,0),lock=core->busRead32(core,0x08069954),help=core->busRead32(core,0x0812b21c);
  core->busWrite16(core,varptr,var?9:0);core->busWrite8(core,lock,1);core->busWrite16(core,help,0);core->busWrite16(core,camera+0x30,2);
  core->busWrite16(core,PAN_X,0x5555);core->busWrite16(core,PAN_Y,0xaaaa);core->busWrite32(core,PAN_CALLBACK,0x08000001);
  fprintf(out,"%u,%u,%u,%u,%d,%d,%u,%u,%u,%u,%u,",id++,groups[m],maps[m],water,coords[water][0],coords[water][1],behaviors[water],surf,var?9:0,core->busRead8(core,AVATAR),core->busRead8(core,obj+26));
  unsigned long long inuse=0;for(unsigned j=0;j<64;j++)if(core->busRead8(core,0x0202063c+68*j+0x3e)&1)inuse|=1ULL<<j;fprintf(out,"%016llx,",inuse);
  for(unsigned j=0;j<32;j++)fprintf(out,"%02x",core->busRead8(core,TASK+8+j));
  unsigned ret=call(0x08084708,TASK,0);
  fprintf(out,",%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,",ret,core->busRead16(core,varptr),core->busRead8(core,AVATAR),core->busRead8(core,AVATAR+1),core->busRead8(core,obj+26),core->busRead8(core,AVATAR+6),core->busRead8(core,lock),core->busRead16(core,camera+0x30),core->busRead16(core,PAN_X),core->busRead16(core,PAN_Y),core->busRead32(core,PAN_CALLBACK),core->busRead16(core,help),core->busRead8(core,TASK+4));
  for(unsigned j=0;j<32;j++)fprintf(out,"%02x",core->busRead8(core,TASK+8+j));fputc('\n',out);
 }
 fclose(out);core->deinit(core);return 0;
}
