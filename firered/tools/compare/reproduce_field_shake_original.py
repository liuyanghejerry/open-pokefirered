#!/usr/bin/env python3
"""Compile original camera/elevator tasks and retain compact callback trace hashes.

No port implementation supplies expected data. Hardware leaves record camera,
map-grid and sound writes. The only source substitution is signed remainder's
zero-divisor leaf: agbcc libgcc/lib1thumb.asm __modsi3/Ldiv0 returns zero, while
the host C division would trap. All signed task counters remain original s16.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

from reproduce_flash_original import function

REVISION = "037335f4c725d7c9aecdac87066f2002b4bd7e14"
SHIM = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32; typedef uint8_t bool8;
#define TRUE 1
#define FALSE 0
#define REVISION 0
#define NUM_TASKS 16
#define HEAD_SENTINEL 0xfe
#define TAIL_SENTINEL 0xff
#define MAP_OFFSET 7
#define MAPGRID_COLLISION_MASK 0xc00
typedef void (*TaskFunc)(u8);
struct Task { TaskFunc func; bool8 isActive; u8 prev,next,priority; s16 data[16]; };
struct Task gTasks[16];
static void InsertTask(u8); static u8 FindFirstActiveTask(); void TaskDummy(u8);
static void Task_ShakeScreen(u8); static void Task_EndScreenShake(u8);
static void Task_ElevatorShake(u8); static void Task_AnimateElevatorWindowView(u8);
static void AnimateElevatorWindowView(u16,u8);
static u16 gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_0x8006,gSpecialVar_0x8007;
static s16 pan_x,pan_y; static u32 enables,sounds,last_sound,redraws;
static u16 grid[3][3];
static void SetCameraPanningCallback(void *p) {(void)p;}
static void SetCameraPanning(s16 x,s16 y) {pan_x=x;pan_y=y;}
static void InstallCameraPanAheadCallback(void) {pan_x=pan_y=0;}
static void ScriptContext_Enable(void) {enables++;}
static void PlaySE(u16 sound) {sounds++;last_sound=sound;}
static void DrawWholeMapView(void) {redraws++;}
static void MapGridSetMetatileIdAt(s32 x,s32 y,u16 tile) {
    u16 *cell=&grid[y-MAP_OFFSET][x-MAP_OFFSET-1];
    *cell=(*cell&0xf000)|(tile&0xfff);
}
static s32 agbcc_mod(s32 a,s32 b) {return b ? a%b : 0;}
'''
DRIVER = r'''
static uint64_t trace;
static void word(u32 v) {
    for(int b=0;b<4;b++) {trace^=(v>>(8*b))&255;trace*=1099511628211ULL;}
}
static void snapshot(void) {
    word(pan_x);word(pan_y);word(enables);word(sounds);word(last_sound);word(redraws);
    for(int y=0;y<3;y++) for(int x=0;x<3;x++) word(grid[y][x]);
    for(int i=0;i<16;i++) {
        struct Task *t=&gTasks[i];
        word(t->isActive);word(t->func==Task_ShakeScreen?1:t->func==Task_ElevatorShake?2:t->func==Task_AnimateElevatorWindowView?3:0);
        word(t->priority);word(t->prev);word(t->next);
        for(int j=0;j<16;j++) word(t->data[j]);
    }
}
static void start(int kind,u16 a,u16 b,u16 c,u16 d) {
    gSpecialVar_0x8004=a;gSpecialVar_0x8005=b;gSpecialVar_0x8006=c;gSpecialVar_0x8007=d;
    if(kind) AnimateElevator(); else ShakeScreen();
}
static void run(int kind,u16 a,u16 b,u16 c,u16 d,int frames,int repeat) {
    ResetTasks();pan_x=pan_y=0;enables=sounds=last_sound=redraws=0;
    for(int y=0;y<3;y++) for(int x=0;x<3;x++) grid[y][x]=((y*3+x+1)<<12)|0x123;
    trace=14695981039346656037ULL;
    start(kind,a,b,c,d);snapshot();
    for(int i=1;i<=frames;i++) {
        if(i==repeat) start(kind,a,c,b,d);
        RunTasks();snapshot();
    }
    printf("{\"kind\":%d,\"vars\":[%u,%u,%u,%u],\"frames\":%d,\"repeat\":%d,\"hash\":\"%016llx\",\"enables\":%u,\"redraws\":%u}\n",
        kind,a,b,c,d,frames,repeat,(unsigned long long)trace,enables,redraws);
}
int main(void) {
    const u16 shakes[][4]={{0,3,4,2},{1,1,8,3},{2,2,10,3},{3,3,12,2},{3,0,12,3},{1,1,8,5},
        {32768,65535,4,65535},{2,3,4,0},{1,1,0,1},{1,1,65535,1},{1,1,1,32768}};
    for(unsigned i=0;i<sizeof(shakes)/sizeof(shakes[0]);i++)
        run(0,shakes[i][0],shakes[i][1],shakes[i][2],shakes[i][3],i>=8?65537:64,0);
    for(int floors=0;floors<=10;floors++) {
        run(1,0,4,4+floors,0,200,0);
        run(1,0,4+floors,4,0,200,0);
    }
    run(1,0,4,12,0,220,10); /* second lift preserves the active window task */
    run(0,3,1,4,2,64,3); /* overlapping priority9 tasks share camera panning */
    return 0;
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    sources = {}

    def read(path):
        raw = subprocess.check_output(["git", "-C", str(args.source), "show", f"{REVISION}:{path}"])
        sources[path] = hashlib.sha256(raw).hexdigest()
        return raw.decode()

    field, task = read("src/field_specials.c"), read("src/task.c")
    labels, songs = read("include/constants/metatile_labels.h"), read("include/constants/songs.h")
    defines = "\n".join(line for line in (labels+"\n"+songs).splitlines() if
        re.match(r"#define (?:METATILE_SilphCo_ElevatorWindow_\w+|SE_DING_DONG\s|SE_ELEVATOR\s|SE_M_STRENGTH\s)", line))
    task_names = ["ResetTasks", "CreateTask", "InsertTask", "DestroyTask", "RunTasks", "FindFirstActiveTask", "TaskDummy", "FuncIsActiveTask"]
    tables = "\n".join(re.search(r"static const [^\n]+\b"+name+r"\[.*?\n};", field, re.S).group() for name in
        ["sElevatorWindowMetatilesGoingUp", "sElevatorWindowMetatilesGoingDown", "sElevatorAnimationDuration", "sElevatorWindowAnimDuration"])
    shake = field[field.index("#define tXtrans"):field.index("#undef tXtrans")+len("#undef tXtrans")]
    shake = shake.replace("tTimer % tDuration", "agbcc_mod(tTimer, tDuration)")
    elevator = "\n".join(function(field, name) for name in
        ["AnimateElevator", "Task_ElevatorShake", "AnimateElevatorWindowView", "Task_AnimateElevatorWindowView"])
    code = SHIM+defines+"\n"+"\n".join(function(task,n) for n in task_names)+tables+"\n"+shake+"\n"+elevator+DRIVER
    with tempfile.TemporaryDirectory(prefix="firered-camera-original-") as temp:
        src, exe = Path(temp)/"original.c", Path(temp)/"original"
        src.write_text(code)
        subprocess.run(["cc", "-std=c99", "-O2", "-fwrapv", str(src), "-o", str(exe)], check=True)
        cases = [json.loads(row) for row in subprocess.check_output([str(exe)], text=True).splitlines()]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    fixture = {"revision":REVISION, "sources":sources,
        "remainder_source":"https://github.com/pret/agbcc/blob/0dfd357a5116b3d76fbaa9bcdd16902c28f60d2b/libgcc/lib1thumb.asm",
        "trace":"FNV1a64, little-endian u32: pan x/y, enable/sound counts, last sound, redraw count, 3x3 grid; 16 slots active/function/priority/prev/next/data[16]; initial plus every RunTasks",
        "cases":cases}
    args.output.write_text(json.dumps(fixture, indent=2)+"\n")
    print(f"{len(cases)} original-C traces -> {args.output}")


if __name__ == "__main__":
    main()
