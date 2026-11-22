/* Optional BPRE v1.0 observation of BG0VOFS writes and the first visible
 * scanline. Read the PPU at display time: BG0VOFS is write-only on the bus. */
#if __has_include(<mgba/internal/gba/gba.h>)
#include <mgba/flags.h>
#include <mgba/internal/arm/arm.h>
#include <mgba/internal/gba/gba.h>

static FILE* rasterOutput;
static struct GBA* rasterBoard;
static uint16_t rasterScroll;
static uint16_t rasterWin0v;
static int16_t rasterRequested;
static uint32_t rasterCaller;
static uint32_t (*rasterLoad16)(struct ARMCore*, uint32_t, int*);
static uint16_t (*rasterWrite)(struct GBAVideoRenderer*, uint32_t, uint16_t);
static void (*rasterScanline)(struct GBAVideoRenderer*, int);

static void rasterRow(const char* event, int scanline) {
    fprintf(rasterOutput, "%s\t%u\t%d\t%d\t%08X\t%04X\t%04X\t%d\t%08X\t%04X\n", event,
            rasterBoard->memory.iwram[0x3114 / 4], scanline,
            (int16_t) rasterScroll, (unsigned) rasterBoard->cpu->gprs[15],
            rasterBoard->video.palette[13 * 16 + 1], rasterWin0v, (int) rasterRequested,
            rasterCaller, rasterBoard->memory.io[0]);
}

/* BPRE v1.0 SetGpuReg reads VCOUNT at 08000A4E after writing the shadow at
 * 03000000 + regOffset. Thumb R15 is four bytes ahead. Observing that read
 * also catches writes that are queued, coalesced or interrupted by VBlank. */
static uint32_t traceVCount(struct ARMCore* cpu, uint32_t address, int* cycles) {
    uint32_t value = rasterLoad16(cpu, address, cycles);
    if (address == 0x04000006 && cpu->gprs[15] == 0x08000A52 && cpu->gprs[4] == 0x12) {
        rasterRequested = (int16_t) (rasterBoard->memory.iwram[0x10 / 4] >> 16);
        rasterCaller = (uint32_t) cpu->gprs[14];
        rasterRow("request", (int) (value & 0xFF));
    } else if (address == 0x04000006 && cpu->gprs[15] == 0x0800077A) {
        // VBlankIntr reads VCOUNT on either side of m4aSoundMain.
        rasterRow("sound_start", (int) value);
    } else if (address == 0x04000006 && cpu->gprs[15] == 0x08000784) {
        rasterRow("sound_end", (int) value);
    } else if (address == 0x04000130 && cpu->gprs[15] == 0x080005F0) {
        // ReadKeys samples KEYINPUT before running the field callbacks.
        rasterRow("read_keys", rasterBoard->video.vcount);
    }
    return value;
}

static uint16_t traceScroll(struct GBAVideoRenderer* renderer, uint32_t address, uint16_t value) {
    if (address == 0x12) {
        rasterScroll = value;
        rasterRow("write", rasterBoard->video.vcount);
    } else if (address == 0x44) {
        rasterWin0v = value;
        rasterRow("win0v", rasterBoard->video.vcount);
    }
    return rasterWrite(renderer, address, value);
}

static void traceScanline(struct GBAVideoRenderer* renderer, int y) {
    if (y == 0) rasterRow("display", y);
    rasterScanline(renderer, y);
}

static bool startFieldRaster(struct mCore* core, const char* path) {
    if (!path) return true;
    if (core->platform(core) != mPLATFORM_GBA || core->busRead32(core, 0x080000AC) != 0x45525042 ||
            core->busRead8(core, 0x080000BC) != 0) return false;
    rasterOutput = fopen(path, "w");
    if (!rasterOutput) return false;
    fputs("event\tvblank\tscanline\tbg0vofs\tpc\twindow_white\twin0v\trequested\tcaller\tdispcnt\n", rasterOutput);
    rasterBoard = core->board;
    rasterLoad16 = rasterBoard->cpu->memory.load16;
    rasterBoard->cpu->memory.load16 = traceVCount;
    struct GBAVideoRenderer* renderer = rasterBoard->video.renderer;
    rasterWrite = renderer->writeVideoRegister;
    rasterScanline = renderer->drawScanline;
    renderer->writeVideoRegister = traceScroll;
    renderer->drawScanline = traceScanline;
    return true;
}

static void endFieldRaster(void) {
    if (!rasterOutput) return;
    rasterBoard->video.renderer->writeVideoRegister = rasterWrite;
    rasterBoard->video.renderer->drawScanline = rasterScanline;
    rasterBoard->cpu->memory.load16 = rasterLoad16;
    fclose(rasterOutput);
}
#else
static bool startFieldRaster(struct mCore* core, const char* path) { (void) core; return !path; }
static void endFieldRaster(void) {}
#endif
