#!/usr/bin/env python3
"""Run unmodified FireRed Flash/task/scanline functions on a host C compiler.

Hardware leaves model a 16-bit WIN0H HBlank DMA transfer and CPU memory copies.
No port code is used to generate expected results. Supply the original checkout.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile


def function(source, name):
    match = re.search(r"^(?:static )?[\w *]+\b" + name + r"\([^;]*?\)\s*\{", source, re.M)
    if not match:
        raise ValueError(name)
    start = match.start()
    depth = 1
    end = match.end()
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end] + "\n"


SHIM = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32;
typedef uint8_t bool8; typedef uint32_t bool32;
typedef volatile uint16_t vu16; typedef volatile uint32_t vu32;
#define TRUE 1
#define FALSE 0
#define REVISION 0
#define NUM_TASKS 16
#define NUM_TASK_DATA 16
#define HEAD_SENTINEL 0xFE
#define TAIL_SENTINEL 0xFF
#define DISPLAY_WIDTH 240
#define DISPLAY_HEIGHT 160
#define SCANLINE_EFFECT_DMACNT_16BIT 1
typedef void (*TaskFunc)(u8);
struct Task { TaskFunc func; bool8 isActive; u8 prev,next,priority; s16 data[16]; };
struct Task gTasks[16];
static void InsertTask(u8);
static u8 FindFirstActiveTask();
void TaskDummy(u8);
struct ScanlineEffectParams { volatile void *dmaDest; u32 dmaControl; u8 initState,unused9; };
struct ScanlineEffect {
    void *dmaSrcBuffers[2]; volatile void *dmaDest; u32 dmaControl;
    void (*setFirstScanlineReg)(void); u8 srcBuffer,state,unused16,unused17,waveTaskId;
};
u16 gScanlineEffectRegBuffers[2][0x3C0];
struct ScanlineEffect gScanlineEffect;
static bool8 sShouldStopWaveTask;
static void CopyValue16Bit(void);
static void CopyValue32Bit(void);
static u16 win0h, visible[160];
static const u16 *dma;
static u16 *dma_dest;
static int dma_enabled, level, enabled, locked;
static void DmaStop(int channel) { (void)channel; dma_enabled=0; }
static void DmaSet(int channel,const void *src,volatile void *dest,u32 control) {
    (void)channel; (void)control; dma=src; dma_dest=(u16 *)dest; dma_enabled=1;
}
#define CpuFill16(value,dest,size) memset(dest,value,size)
#define CpuFastCopy(src,dest,size) memcpy(dest,src,size)
u8 Overworld_GetFlashLevel(void) { return level; }
void ScriptContext_Enable(void) { enabled++; }
void LockPlayerFieldControls(void) { locked++; }
static const u16 sFlashLevelToRadius[]={200,72,56,40,24};
'''

DRIVER = r'''
static void word(u32 value) {
    for(int b=0;b<4;b++) putchar((value>>(8*b))&255);
}
static void half(u16 value) { putchar(value&255); putchar(value>>8); }
static u32 hash(const u16 *words,int n) {
    u32 value=2166136261u;
    for(int i=0;i<n;i++) {
        value=(value^(words[i]&255))*16777619u;
        value=(value^(words[i]>>8))*16777619u;
    }
    return value;
}
static void vblank_and_scanout(void) {
    ScanlineEffect_InitHBlankDmaTransfer();
    for(int y=0;y<160;y++) {
        visible[y]=win0h;
        if(dma_enabled) *dma_dest=*dma++;
    }
}
static void snapshot(int frame) {
    u8 update=FindTaskIdByFunc(UpdateFlashLevelEffect);
    word(frame); word(gScanlineEffect.srcBuffer); word(gScanlineEffect.state);
    word(enabled); word(locked); word(update);
    word(update==255 ? 0 : (u32)(s32)gTasks[update].data[0]);
    word(update==255 ? 0 : (u32)(s32)gTasks[update].data[3]);
    word(FuncIsActiveTask(Task_WaitForFlashUpdate));
    word(hash(gScanlineEffectRegBuffers[0],960));
    word(hash(gScanlineEffectRegBuffers[1],960));
    word(hash(visible,160)); word(win0h);
}
int main(void) {
    fwrite("FLASH001",1,8,stdout);
    // Sentinel rows must survive wherever the circle writer did not touch.
    for(int radius=0;radius<=200;radius++) {
        u16 rows[161]; for(int y=0;y<=160;y++) rows[y]=0x1234;
        SetFlashScanlineEffectWindowBoundaries(rows,120,80,radius);
        for(int y=0;y<=160;y++) half(rows[y]);
    }
    for(int cur=0;cur<5;cur++) for(int target=0;target<5;target++) {
        ResetTasks(); ScanlineEffect_Clear(); DmaStop(0);
        win0h=0; memset(visible,0,sizeof(visible)); level=cur; enabled=locked=0;
        WriteFlashScanlineEffectBuffer(cur);
        if(cur) ScanlineEffect_SetParams((struct ScanlineEffectParams){&win0h,1,1,0});
        vblank_and_scanout(); AnimateFlash(target); snapshot(0);
        for(int frame=1;frame<=200;frame++) {
            RunTasks(); vblank_and_scanout(); snapshot(frame);
        }
    }
    return ferror(stdout) ? 1 : 0;
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", type=Path)
    parser.add_argument("--out", type=Path, default=Path(__file__).resolve().parents[2] / "assets/flash_native")
    args = parser.parse_args()
    names = ("src/task.c", "src/scanline_effect.c", "src/field_screen_effect.c")
    sources = {name: (args.original / name).read_text() for name in names}
    task = sources[names[0]]
    scan = sources[names[1]]
    flash = sources[names[2]]
    code = SHIM
    for name in ("ResetTasks", "CreateTask", "InsertTask", "DestroyTask", "RunTasks", "FindFirstActiveTask", "TaskDummy", "FuncIsActiveTask", "FindTaskIdByFunc"):
        code += function(task, name)
    for name in ("ScanlineEffect_Stop", "ScanlineEffect_Clear", "ScanlineEffect_SetParams", "ScanlineEffect_InitHBlankDmaTransfer", "CopyValue16Bit", "CopyValue32Bit"):
        code += function(scan, name)
    code += function(flash, "SetFlashScanlineEffectWindowBoundary")
    code += function(flash, "SetFlashScanlineEffectWindowBoundaries")
    # Include native task data macros, function bodies and undefinitions verbatim.
    code += flash[flash.index("#define tState"):flash.index("void Script_FadeOutMapMusic")]
    code += DRIVER
    args.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="firered-flash-original-") as tmp:
        cfile = Path(tmp) / "oracle.c"
        binary = Path(tmp) / "oracle"
        cfile.write_text(code)
        subprocess.run(["cc", "-std=c99", "-O2", str(cfile), "-o", str(binary)], check=True)
        result = subprocess.check_output([str(binary)])
    (args.out / "scanline.bin").write_bytes(result)
    manifest = {
        "original_commit": subprocess.check_output(["git", "-C", str(args.original), "rev-parse", "HEAD"], text=True).strip(),
        "source_sha256": {name: hashlib.sha256((args.original / name).read_bytes()).hexdigest() for name in names},
        "harness_sha256": hashlib.sha256(code.encode()).hexdigest(),
        "fixture_sha256": hashlib.sha256(result).hexdigest(),
        "circle_cases": 201, "level_pairs": 25, "snapshots_per_pair": 201,
        "snapshot_words": ["frame", "srcBuffer", "dmaState", "scriptEnableCount", "lockCount", "updateTaskId", "taskState", "radius", "waitTaskActive", "buffer0Hash", "buffer1Hash", "visibleRowsHash", "lastWIN0H"],
        "hardware_leaves": "CpuFill16/CpuFastCopy use host memory; DMA stops/starts and performs one 16-bit WIN0H write after each visible row, including row160; ScriptContext_Enable and LockPlayerFieldControls counted.",
        "scope": "Original circle writer, Flash update/wait tasks, real original task linked list, scanline buffer swaps/stop/clear. Does not verify Party return or ShowMon.",
    }
    (args.out / "provenance.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({"out": str(args.out), "bytes": len(result), "sha256": manifest["fixture_sha256"]}))


if __name__ == "__main__":
    main()
