/* BPRE rev0 controlled CPU action recording probe. Original Thumb routines,
 * controlled isolated RAM and one state import; no ROM opcode patches.
 * Dumps 15 action-buffer phases, not natural gameplay or recap UI. */
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/arm/isa-inlines.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <fcntl.h>

#define RETURN_PC 0x0203ff00
#define START_RECORDING 0x08110aec
#define DEFER_TRAINER 0x08113954
#define END_BATTLE 0x081139bc
#define RECORD_POINTER 0x0203ae08
#define ACTION_INDEX 0x0203af98
#define ACTION_BUFFER 0x0203ae98
#define SCENE_CURSOR 0x0203adf8
#define QL_STATE 0x0203adfa
#define PLAYBACK_STATE 0x03005e88
#define DEFERRED 0x0203b024
#define FLUSH_START 0x0203adfc

static struct mCore *core;
static FILE *trace;
static const char *case_name="actions";
static void call(uint32_t fn, uint32_t r0, uint32_t r1, uint32_t r2, uint32_t r3) {
    struct ARMCore *cpu = core->cpu;
    _ARMSetMode(cpu, MODE_THUMB);
    cpu->cpsr.i = 1;
    cpu->gprs[ARM_SP] = 0x03007d00;
    cpu->gprs[ARM_LR] = RETURN_PC | 1;
    cpu->gprs[0] = r0; cpu->gprs[1] = r1; cpu->gprs[2]=r2; cpu->gprs[3]=r3;
    cpu->gprs[ARM_PC] = fn; ThumbWritePC(cpu);
    for (unsigned step = 0; step < 200000; ++step) {
        uint32_t pc = cpu->gprs[ARM_PC] - (cpu->executionMode == MODE_THUMB ? 2 : 4);
        if (pc == RETURN_PC) return;
        core->step(core);
    }
    fprintf(stderr, "CPU call timed out: %s fn=%08x pc=%08x\n", case_name, fn, (unsigned)cpu->gprs[ARM_PC]);
    exit(2);
}
static void load(const char *state) {
    struct VFile *file = VFileOpen(state, O_RDONLY);
    if (!file || !mCoreLoadStateNamed(core, file, 0)) { fprintf(stderr,"state load failed\n"); exit(2); }
    file->close(file);
}
static void dump(const char *out, const char *suffix, uint32_t address, unsigned count) {
    char path[4096]; snprintf(path,sizeof(path),"%s/%s-%s.bin",out,case_name,suffix);
    FILE *file = fopen(path,"wb"); if (!file) exit(2);
    for (unsigned i=0;i<count;++i) fputc(core->busRead8(core,address+i),file);
    fclose(file);
}

#define DELAY 0x0203b01a
#define LOCK 0x03000f9c
static unsigned phase;
static void sample(const char *label,const char *out) {
    fprintf(trace,"%u,%s,%u,%u,%u\n",phase,label,core->busRead16(core,ACTION_INDEX),core->busRead16(core,DELAY),core->busRead8(core,PLAYBACK_STATE));
    char name[32];snprintf(name,sizeof(name),"%02u",phase++);case_name=name;dump(out,"actions",ACTION_BUFFER,256);
}
int main(int argc,char **argv) {
    if(argc!=4)return 2;
    core=mCoreFind(argv[1]);if(!core || !core->init(core))return 2;
    mCoreInitConfig(core,"quest-log-actions-probe");if(!mCoreLoadFile(core,argv[1]))return 2;
    core->reset(core);load(argv[2]);core->busWrite8(core,SCENE_CURSOR,0);core->busWrite8(core,LOCK,0);
    call(START_RECORDING,35,0,0,0);
    if(core->busRead16(core,ACTION_INDEX)!=2 || core->busRead8(core,ACTION_BUFFER+3)!=0)return 3;
    char path[4096];snprintf(path,sizeof(path),"%s/phases.csv",argv[3]);trace=fopen(path,"w");if(!trace)return 2;
    fprintf(trace,"phase,label,index,delay,state\n");sample("initial",argv[3]);
    for(int i=0;i<3;i++)call(0x08112b3c,0,0,0,0);sample("tick3",argv[3]);
    call(0x08112628,0,0,0,0);sample("dedup_face",argv[3]);
    call(0x08112628,2,0,0,0);sample("face_up",argv[3]);
    core->busWrite8(core,LOCK,1);call(0x08112b3c,0,0,0,0);sample("locked_tick",argv[3]);
    call(0x08112628,3,0,0,0);sample("locked_player",argv[3]);
    call(0x081124ec,1,0,3,16);sample("locked_npc",argv[3]);
    core->busWrite32(core,0x0203fe00,0xffffffff);call(0x081127f8,0x0203fe00,0,0,0);sample("locked_input",argv[3]);
    call(0x081126ac,0,7,0,0);sample("duration_player",argv[3]);
    call(0x08112720,2,0,0,0);sample("locked_graphics",argv[3]);
    core->busWrite8(core,LOCK,0);call(0x08112b3c,0,0,0,0);sample("unlocked_tick",argv[3]);
    call(0x081124ec,1,0,3,16);sample("npc",argv[3]);
    call(0x08112628,16,0,0,0);call(0x08112628,16,0,0,0);sample("repeated_walk",argv[3]);
    while(core->busRead16(core,ACTION_INDEX)<32)call(0x081127f8,0x0203fe00,0,0,0);
    sample("full_before_tick",argv[3]);call(0x08112b3c,0,0,0,0);sample("full_stopped",argv[3]);
    fclose(trace);core->deinit(core);return 0;
}
