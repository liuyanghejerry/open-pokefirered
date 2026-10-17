/* BPRE rev0: controlled original movement wrappers, with original RAM state.
 * This measures NPC business Random calls, not the natural VBlank scheduler.
 * The supplied ROM and savestate are read only; no ROM instructions are patched.
 */
#include <mgba/core/core.h>
#include <mgba/core/serialize.h>
#include <mgba-util/vfs.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/arm/isa-inlines.h>
#include <stdio.h>
#include <stdlib.h>
#include <fcntl.h>

#define OBJECT (0x02036e38 + 3 * 36)
#define SPRITE (0x0202063c + 10 * 68)
#define RETURN_PC 0x0203ff00
#define RNG 0x03005000
#define RANDOM_PC 0x08044ec8
#define TYPE_TABLE 0x0839fbc8
static struct mCore *core;
static unsigned draws;

static void call(unsigned fn, unsigned r0) {
    struct ARMCore *cpu = core->cpu;
    _ARMSetMode(cpu, MODE_THUMB);
    cpu->cpsr.i = 1;
    cpu->gprs[ARM_SP] = 0x03007d00;
    cpu->gprs[ARM_LR] = RETURN_PC | 1;
    cpu->gprs[0] = r0;
    cpu->gprs[ARM_PC] = fn & ~1;
    ThumbWritePC(cpu);
    for (unsigned n = 0; n < 200000; ++n) {
        unsigned pc = cpu->gprs[ARM_PC] - (cpu->executionMode == MODE_THUMB ? 2 : 4);
        if (pc == RETURN_PC) return;
        if (pc == RANDOM_PC) ++draws;
        core->step(core);
    }
    fprintf(stderr, "CPU timeout fn=%08x pc=%08x\n", fn, (unsigned)cpu->gprs[ARM_PC]);
    exit(2);
}

static void row(FILE *out, unsigned type, unsigned seed, unsigned mode, unsigned frame) {
    fprintf(out, "%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n", type, seed, mode, frame,
        core->busRead32(core, RNG), draws, core->busRead16(core, SPRITE + 0x30),
        core->busRead16(core, SPRITE + 0x34),
        core->busRead8(core, OBJECT + 0x18) & 15, core->busRead32(core, OBJECT));
}

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    core = mCoreFind(argv[1]);
    if (!core || !core->init(core)) return 2;
    mCoreInitConfig(core, "npc-first-dock");
    mCoreConfigSetDefaultIntValue(&core->config, "logLevel", 0);
    if (!mCoreLoadFile(core, argv[1])) return 2;
    core->reset(core);
    FILE *out = fopen(argv[3], "w");
    if (!out) return 2;
    fprintf(out, "type,seed,mode,frame,rng,draws,step,delay,facing,flags\n");
    const unsigned types[] = {1, 2, 3, 5, 13, 15, 23, 8};
    const unsigned seeds[] = {0, 1, 0x1234, 0xffffffff};
    for (unsigned t = 0; t < 8; ++t) for (unsigned s = 0; s < 4; ++s)
        for (unsigned mode = 0; mode < 3; ++mode) {
            struct VFile *state = VFileOpen(argv[2], O_RDONLY);
            if (!state || !mCoreLoadStateNamed(core, state, 0)) return 2;
            state->close(state);
            /* Preserve original graphics/animation/map buffers; initialize
             * only the selected object's movement callback state. */
            core->busWrite32(core, OBJECT, 1 | (mode == 1 ? 256 : mode == 2 ? 192 : 0));
            core->busWrite8(core, OBJECT + 4, 10);
            core->busWrite8(core, OBJECT + 6, types[t]);
            core->busWrite8(core, OBJECT + 7, 0); /* not a sight trainer */
            core->busWrite8(core, OBJECT + 0x18, 0x11);
            core->busWrite8(core, OBJECT + 0x1c, 0); /* held FACE_DOWN */
            core->busWrite16(core, SPRITE + 0x2e, 3);
            for (unsigned i = 1; i < 8; ++i) core->busWrite16(core, SPRITE + 0x2e + i * 2, 0);
            if (mode == 2) core->busWrite16(core, SPRITE + 0x32, 1); /* held action completed */
            unsigned ql = core->busRead32(core, 0x080645f0);
            core->busWrite8(core, ql, 0);
            core->busWrite32(core, RNG, seeds[s]);
            draws = 0;
            unsigned wrapper = core->busRead32(core, TYPE_TABLE + types[t] * 4);
            row(out, types[t], seeds[s], mode, 0);
            for (unsigned frame = 1; frame <= 160; ++frame) {
                if (frame == 9 && mode) {
                    unsigned flags = core->busRead32(core, OBJECT);
                    core->busWrite32(core, OBJECT, flags & ~(256 | 64 | 128));
                    core->busWrite16(core, SPRITE + 0x32, 0);
                }
                call(wrapper, SPRITE);
                row(out, types[t], seeds[s], mode, frame);
            }
        }
    fclose(out);
    core->deinit(core);
    return 0;
}
