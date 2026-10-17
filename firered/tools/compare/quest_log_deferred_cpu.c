/* BPRE rev0 controlled CPU probe. No ROM opcode or source save writes.
 * Reload one read-only state per case, run original Thumb functions and dump
 * scripts plus native phase globals. This is not a natural battle playthrough. */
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
static const char *case_name;
static uint32_t script_base;
static void row(const char *phase) {
    uint32_t p = core->busRead32(core, RECORD_POINTER);
    fprintf(trace, "%s,%s,%08x,%d,%u,%u,%u,%u,%u\n", case_name, phase, p,
        p ? (int)(p-script_base) : -1, core->busRead16(core, ACTION_INDEX),
        core->busRead8(core, SCENE_CURSOR), core->busRead8(core, QL_STATE),
        core->busRead16(core, DEFERRED), core->busRead16(core, FLUSH_START));
}
static void call(uint32_t fn, uint32_t r0, uint32_t r1, int watch) {
    struct ARMCore *cpu = core->cpu;
    _ARMSetMode(cpu, MODE_THUMB);
    cpu->cpsr.i = 1;
    cpu->gprs[ARM_SP] = 0x03007d00;
    cpu->gprs[ARM_LR] = RETURN_PC | 1;
    cpu->gprs[0] = r0; cpu->gprs[1] = r1;
    cpu->gprs[ARM_PC] = fn; ThumbWritePC(cpu);
    for (unsigned step = 0; step < 200000; ++step) {
        uint32_t pc = cpu->gprs[ARM_PC] - (cpu->executionMode == MODE_THUMB ? 2 : 4);
        if (pc == RETURN_PC) return;
        if (watch) {
            if (pc == 0x081139f4) row("event_written");
            if (pc == 0x081139fa) row("wait_written");
            if (pc == 0x081139fe) row("deferred_cleared");
            if (pc == 0x08110e3c) row("before_scene_end");
            if (pc == 0x08113a02) row("finished");
        }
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
int main(int argc, char **argv) {
    if (argc != 4) { fprintf(stderr,"usage: probe isolated.gba input.ss1 output-dir\n"); return 2; }
    core = mCoreFind(argv[1]); if (!core || !core->init(core)) return 2;
    mCoreInitConfig(core,"quest-log-deferred-probe");
    if (!mCoreLoadFile(core,argv[1])) return 2;
    core->reset(core);
    char path[4096]; snprintf(path,sizeof(path),"%s/phases.csv",argv[3]);
    trace=fopen(path,"w"); if (!trace) return 2;
    fprintf(trace,"case,phase,pointer,offset,action_index,scene_cursor,quest_state,deferred_id,flush_start\n");
    const char *names[]={"gym","elite_four","champion","trainer","pending_input","stopped","overflow","full_actions","champion_padding"};
    const unsigned ids[]={30,32,33,34,34,34,34,34,33};
    for (unsigned k=0;k<9;++k) {
        case_name=names[k]; load(argv[2]);
        core->busWrite8(core,SCENE_CURSOR,0);
        call(START_RECORDING,ids[k],0,0);
        uint32_t sb=core->busRead32(core,0x03005008);
        script_base=sb+0x1300+0x568;
        if (core->busRead32(core,RECORD_POINTER)!=script_base+16 || core->busRead16(core,ACTION_INDEX)!=2) {
            fprintf(stderr,"unexpected native recording setup\n"); return 2;
        }
        uint32_t input=0x0203fe00;
        const unsigned char battle[]={0x34,0x12,150,0,6,0,2,88};
        for (unsigned i=0;i<8;++i) core->busWrite8(core,input+i,battle[i]);
        call(DEFER_TRAINER,ids[k],input,0);
        if (core->busRead16(core,DEFERRED)!=ids[k]) { fprintf(stderr,"defer failed\n"); return 2; }
        if (k==4 || k==7) {
            unsigned n=k==4?1:30;
            for (unsigned i=0;i<n;++i) {
                uint32_t a=ACTION_BUFFER+(i+2)*8;
                core->busWrite32(core,a,0x41); core->busWrite16(core,a+4,0);
                core->busWrite8(core,a+6,2); // QL_ACTION_INPUT
            }
            core->busWrite16(core,ACTION_INDEX,n+2);
        }
        if (k==5) {
            core->busWrite8(core,PLAYBACK_STATE,0);
            core->busWrite16(core,sb+0x1000+17*2,0x1234);
        }
        if (k==6) {
            for (unsigned i=16;i<250;i+=2) core->busWrite16(core,script_base+i,39);
            core->busWrite32(core,RECORD_POINTER,script_base+250);
        }
        if (k==8) core->busWrite8(core,script_base+16+9,0xab); // champion leaves high padding byte alone
        dump(argv[3],"before",script_base,256);
        row("before"); call(END_BATTLE,0,0,1); row("after");
        dump(argv[3],"script",script_base,256);
        dump(argv[3],"scene",sb+0x1300,0x668);
    }
    fclose(trace); core->deinit(core); return 0;
}
