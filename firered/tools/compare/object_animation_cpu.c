/* Controlled BPRE rev0 CPU animation calls, read-only ROM/state.
 * Fake usingSheet sprite and AnimCmd programs live only in isolated RAM.
 * This verifies sprite.c clocks, not physical scheduling or Game rendering. */
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/arm/isa-inlines.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <fcntl.h>
#define SPRITE 0x0203fb00
#define PROGRAM 0x0203fc00
#define TABLE 0x0203fd00
#define RETURN_PC 0x0203ff00
#define ANIMATE 0x08007824
#define START 0x0800838c
#define SEEK 0x080083c0
static struct mCore *core;
static FILE *input, *output;
static char name[33];
static uint32_t word(void) {
    unsigned char b[4]; if (fread(b,1,4,input)!=4) exit(2);
    return b[0]|b[1]<<8|b[2]<<16|(uint32_t)b[3]<<24;
}
static void call(uint32_t fn, uint32_t arg) {
    struct ARMCore *cpu=core->cpu; _ARMSetMode(cpu,MODE_THUMB);
    cpu->cpsr.i=1; cpu->gprs[ARM_SP]=0x03007d00;
    cpu->gprs[ARM_LR]=RETURN_PC|1; cpu->gprs[0]=SPRITE; cpu->gprs[1]=arg;
    cpu->gprs[ARM_PC]=fn; ThumbWritePC(cpu);
    for (unsigned i=0;i<200000;++i) {
        uint32_t pc=cpu->gprs[ARM_PC]-(cpu->executionMode==MODE_THUMB?2:4);
        if (pc==RETURN_PC) return;
        core->step(core);
    }
    fprintf(stderr,"CPU timeout %s %08x\n",name,fn); exit(2);
}
static void row(unsigned phase) {
    unsigned flags=core->busRead8(core,SPRITE+0x3f),delay=core->busRead8(core,SPRITE+0x2c);
    unsigned attr1=core->busRead16(core,SPRITE+2);
    fprintf(output,"%s,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",name,phase,
        core->busRead8(core,SPRITE+0x2a),core->busRead8(core,SPRITE+0x2b),delay&63,
        core->busRead8(core,SPRITE+0x2d),!!(flags&4),!!(flags&16),!!(delay&64),
        core->busRead16(core,SPRITE+4)&1023,!!(attr1&4096),!!(attr1&8192));
}
int main(int argc,char **argv) {
    if(argc!=5) {fprintf(stderr,"usage: probe isolated.gba readonly.ss1 cases.bin trace.csv\n");return 2;}
    core=mCoreFind(argv[1]); if(!core||!core->init(core))return 2;
    mCoreInitConfig(core,"object-animation-probe"); if(!mCoreLoadFile(core,argv[1]))return 2;
    core->reset(core); input=fopen(argv[3],"rb"); output=fopen(argv[4],"w"); if(!input||!output)return 2;
    if(word()!=0x3130414f)return 2; unsigned cases=word();
    fprintf(output,"case,phase,number,command,delay,loop,beginning,ended,paused,image,h_flip,v_flip\n");
    for(unsigned k=0;k<cases;++k) {
        struct VFile *state=VFileOpen(argv[2],O_RDONLY);
        if(!state||!mCoreLoadStateNamed(core,state,0))return 2; state->close(state);
        if(fread(name,1,32,input)!=32)return 2;name[32]=0;
        for(unsigned j=0;j<68;++j)core->busWrite8(core,SPRITE+j,0);
        unsigned length=word(); if(length>64)return 2;
        for(unsigned j=0;j<length;++j)core->busWrite32(core,PROGRAM+j*4,word());
        for(unsigned j=0;j<64;++j)core->busWrite32(core,TABLE+j*4,PROGRAM);
        core->busWrite32(core,SPRITE+8,TABLE);
        unsigned v[13];for(unsigned j=0;j<13;++j)v[j]=word();
        core->busWrite8(core,SPRITE+0x2a,v[0]);core->busWrite8(core,SPRITE+0x2b,v[1]);
        core->busWrite8(core,SPRITE+0x2c,(v[2]&63)|(v[6]?64:0));core->busWrite8(core,SPRITE+0x2d,v[3]);
        core->busWrite8(core,SPRITE+0x3f,64|(v[4]?4:0)|(v[5]?16:0)|(v[10]?1:0)|(v[11]?2:0));
        core->busWrite16(core,SPRITE+4,v[7]&1023);
        core->busWrite16(core,SPRITE+2,(v[8]?4096:0)|(v[9]?8192:0));
        core->busWrite16(core,SPRITE,v[12]?256:0);
        core->busWrite8(core,0x02021ccc,1); /* gAffineAnimsDisabled */
        row(0);unsigned ops=word();
        for(unsigned j=0;j<ops;++j) {
            unsigned op=word(),value=word();
            if(op==0)call(ANIMATE,0);
            else if(op==1)call(SEEK,value);
            else if(op==2)call(START,value);
            else if(op==3){unsigned b=core->busRead8(core,SPRITE+0x2c);core->busWrite8(core,SPRITE+0x2c,(b&~64)|(value?64:0));}
            else if(op==4){unsigned b=core->busRead8(core,SPRITE+0x3f);core->busWrite8(core,SPRITE+0x3f,(b&~3)|(value&3));}
            else if(op==5)core->busWrite16(core,SPRITE,value?256:0);
            else return 2;
            row(j+1);
        }
    }
    if(fgetc(input)!=EOF)return 2;fclose(input);fclose(output);core->deinit(core);return 0;
}
