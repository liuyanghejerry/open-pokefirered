#include <mgba/flags.h>
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba/core/timing.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/gba/gba.h>
#include <mgba-util/vfs.h>
#include <stdio.h>
#include <stdlib.h>
#include <fcntl.h>
#include <string.h>
// Private BPRE rev0 only. ROM and savestate are loaded read-only.
// Args: ROM STATE OUTPUT.csv FRAMES CASE [pulse|female|frameonly].
// This is original instruction timing evidence, not a native phase model.
int main(int argc,char**argv) {
 if(argc<6||argc>7)return 2;
 struct mCore*core=mCoreFind(argv[1]);if(!core||!core->init(core))return 3;
 mCoreInitConfig(core,NULL);mCoreConfigSetDefaultIntValue(&core->config,"logLevel",0);
 color_t*video=calloc(240*160,sizeof(color_t));core->setVideoBuffer(core,video,240);
 if(!mCoreLoadFile(core,argv[1]))return 4;core->reset(core);
 if(core->busRead32(core,0x080000ac)!=0x45525042||core->busRead8(core,0x080000bc)!=0)return 11;
 struct VFile*state=VFileOpen(argv[2],O_RDONLY);if(!state||!mCoreLoadStateNamed(core,state,SAVESTATE_ALL))return 5;state->close(state);
 FILE*out=fopen(argv[3],"w");if(!out)return 6;
 struct ARMCore*cpu=core->cpu;struct GBA*gba=core->board;
 fprintf(out,"frame,event,pc,before_cycles,after_cycles,r4,timer_register,control,rng,generated_lower,before_r4,before_control,before_lower,current_time,last_event,reload\n");
 unsigned frames=strtoul(argv[4],NULL,10);
 char snapshots[4096];snprintf(snapshots,sizeof(snapshots),"%s.frames.csv",argv[3]);
 FILE*snaps=fopen(snapshots,"w");if(!snaps)return 7;
 fprintf(snaps,"case,frame,rng,timer,control,generated_lower,trainer_id\n");
 for(unsigned frame=0;frame<frames;frame++) {
  if(argc==7 && strcmp(argv[6],"frameonly")) {
   unsigned phase=frame%24;
   if(phase==0)core->addKeys(core,8);if(phase==1)core->clearKeys(core,8);
   if(phase==2)core->addKeys(core,1);if(phase==6)core->clearKeys(core,1);
   if(!strcmp(argv[6],"female")&&frame==0)core->addKeys(core,128);
   if(!strcmp(argv[6],"female")&&frame==1)core->clearKeys(core,128);
  }else {if(frame==15)core->addKeys(core,1);if(frame==16)core->clearKeys(core,1);}
  uint64_t time=mTimingGlobalTime(&gba->timing);
  unsigned rng=core->busRead32(core,0x03005000);
  unsigned timer=core->busRead16(core,0x04000104);
  unsigned control=core->busRead16(core,0x04000106);
  unsigned lower=core->busRead16(core,0x02020000);
  unsigned sb2=core->busRead32(core,0x0300500c);
  unsigned id=core->busRead8(core,sb2+10)|(core->busRead8(core,sb2+11)<<8)|(core->busRead8(core,sb2+12)<<16)|(core->busRead8(core,sb2+13)<<24);
  if(time!=mTimingGlobalTime(&gba->timing))return 8;
  fprintf(snaps,"%s,%u,%u,%u,%u,%u,%u\n",argv[5],frame,rng,timer,control,lower,id);
  if(argc==7 && !strcmp(argv[6],"frameonly")){core->runFrame(core);continue;}
  unsigned next=core->frameCounter(core)+1;
  while(core->frameCounter(core)!=next) {
   unsigned pc=(unsigned)cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
   const char*event=pc==0x0800055c?"start":pc==0x08000568?"read":pc==0x08000574?"stop":pc==0x08000578?"store_lower":NULL;
   uint64_t before=event?mTimingGlobalTime(&gba->timing):0;
   unsigned before_r4=event?(unsigned)cpu->gprs[4]:0;
   unsigned before_control=event?gba->memory.io[0x106/2]:0;
   unsigned before_lower=event?core->rawRead16(core,0x02020000,-1):0;
   core->step(core);
   if(event)fprintf(out,"%u,%s,%u,%llu,%llu,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",frame,event,pc,
    (unsigned long long)before,(unsigned long long)mTimingGlobalTime(&gba->timing),(unsigned)cpu->gprs[4],
    gba->memory.io[0x104/2],gba->memory.io[0x106/2],core->rawRead32(core,0x03005000,-1),core->rawRead16(core,0x02020000,-1),before_r4,before_control,before_lower,(unsigned)mTimingCurrentTime(&gba->timing),(unsigned)gba->timers[1].lastEvent,gba->timers[1].reload);
  }
 }
 char shot[4096];snprintf(shot,sizeof(shot),"%s.final.png",argv[3]);
 struct VFile*image=VFileOpen(shot,O_WRONLY|O_CREAT|O_TRUNC);if(!image||!mCoreTakeScreenshotVF(core,image))return 9;image->close(image);
 char meta[4096];snprintf(meta,sizeof(meta),"%s.meta.json",argv[3]);FILE*metadata=fopen(meta,"w");
 unsigned sb2final=core->rawRead32(core,0x0300500c,-1);
 fprintf(metadata,"{\"gender\":%u,\"frames\":%u,\"case\":\"%s\"}\n",core->rawRead8(core,sb2final+8,-1),frames,argv[5]);fclose(metadata);
 fclose(out);fclose(snaps);core->deinit(core);free(video);return 0;
}
