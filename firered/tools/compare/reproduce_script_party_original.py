#!/usr/bin/env python3
"""Original script Party entry tasks and CHOOSE_AND_CLOSE selection callbacks.

Task allocation, palette, loader and relearnable-move counting are explicit
service stubs. Observations prove callback gates/arguments/writes, not full ROM
graphics timing or the move-count algorithm.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_daycare_menu_original import function

ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = {
    "src/party_menu_specials.c": ["ChoosePartyMon", "ChooseMonForMoveRelearner", "Task_ChoosePartyMon"],
    "src/party_menu.c": ["ChoosePartyMonByMenuType", "HandleChooseMonSelection", "HandleChooseMonCancel", "Task_ClosePartyMenu"],
}

STUB = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef int16_t s16;
typedef uint16_t u16; typedef uint32_t u32; typedef u8 bool8;
#include "constants/party_menu.h"
#include "constants/songs.h"
#define TRUE 1
#define FALSE 0
#define SLOT_CONFIRM 6
#define SLOT_CANCEL 7
#define PALETTES_ALL 0xFFFFFFFF
#define RGB_BLACK 0
typedef void (*TaskFunc)(u8);
typedef void (*Callback)(void);
struct {u8 menuType, action; s8 slotId; TaskFunc task;} gPartyMenu;
struct {Callback exitCallback;} internal, *sPartyMenuInternal = &internal;
struct {TaskFunc func; s16 data[16];} gTasks[1];
struct {bool8 active, bufferTransferDisabled;} gPaletteFade;
struct Pokemon {u8 count;} gPlayerParty[6];
bool8 (*gFieldCallback2)(void);
bool8 gPartyMenuUseExitCallback;
u16 gSpecialVar_0x8004, gSpecialVar_0x8005;
int init[8], fade[4], locked, created, destroyed, priority, sounds, count_calls;
static void Task_ChoosePartyMon(u8);
static void Task_ClosePartyMenu(u8);
void ChoosePartyMonByMenuType(u8);
void Task_HandleChooseMonInput(u8 id) {}
void Task_ClosePartyMenuAndSetCB2(u8 id) {}
void Task_ClosePartyMenuAfterText(u8 id) {assert(0);}
void CB2_ReturnToField(void) {}
void CB2_SetUpExitToBattleScreen(void) {assert(0);}
bool8 CB2_FadeFromPartyMenu(void) {assert(0);return 0;}
bool8 IsSelectedMonNotEgg(u8 *slot) {assert(0);return 0;}
bool8 MenuHelpers_IsLinkActive(void) {return 0;}
#define UNUSED_TASK(name) void name(u8 id) {assert(0);}
UNUSED_TASK(Task_TryUseSoftboiledOnPartyMon)
UNUSED_TASK(TryTutorSelectedMon)
UNUSED_TASK(TryGiveMailToSelectedMon)
UNUSED_TASK(TryGiveItemOrMailToSelectedMon)
UNUSED_TASK(SwitchSelectedMons)
UNUSED_TASK(Task_TryCreateSelectionWindow)
UNUSED_TASK(FinishTwoMonAction)
UNUSED_TASK(CancelParticipationPrompt)
UNUSED_TASK(DisplayCancelChooseMonYesNo)
void TryEnterMonForMinigame(u8 task, u8 slot) {assert(0);}
void (*gItemUseCB)(u8, TaskFunc);
void LockPlayerFieldControls(void) {locked=1;}
u8 CreateTask(TaskFunc fn, u8 p) {assert(fn==Task_ChoosePartyMon);created=1;priority=p;gTasks[0].func=fn;return 0;}
void DestroyTask(u8 id) {assert(id==0 && init[0]);created=0;destroyed++;}
void PlaySE(u16 id) {assert(id==SE_SELECT);sounds++;}
u8 GetNumberOfRelearnableMoves(struct Pokemon *mon) {count_calls++;return mon->count;}
void BeginNormalPaletteFade(u32 mask, s8 delay, u8 start, u8 end, u16 rgb) {
    assert(mask==PALETTES_ALL && rgb==RGB_BLACK);
    fade[0]=1;fade[1]=delay;fade[2]=start;fade[3]=end;gPaletteFade.active=1;
}
void InitPartyMenu(u8 type, u8 layout, u8 action, bool8 keep, u8 message, TaskFunc task, Callback cb) {
    init[0]=1;init[1]=type;init[2]=layout;init[3]=action;init[4]=keep;init[5]=message;
    init[6]=task==Task_HandleChooseMonInput;init[7]=cb==CB2_ReturnToField;
}
void reset(int type, int slot, int count) {
    memset(&gTasks,0,sizeof(gTasks));memset(&gPaletteFade,0,sizeof(gPaletteFade));
    memset(init,0,sizeof(init));memset(fade,0,sizeof(fade));
    gPartyMenu.menuType=type;gPartyMenu.action=PARTY_ACTION_CHOOSE_AND_CLOSE;gPartyMenu.slotId=slot;
    gPartyMenuUseExitCallback=1;gFieldCallback2=NULL;
    gSpecialVar_0x8004=0xBEEF;gSpecialVar_0x8005=0xCAFE;gPlayerParty[slot].count=count;
    locked=created=destroyed=priority=sounds=count_calls=0;
}
void output(const char *op, int type, int slot, int count) {
    printf("{\"operation\":\"%s\",\"type\":%d,\"slot\":%d,\"count\":%d,\"result\":[%u,%u],\"locked\":%d,\"task\":[%d,%d,%d,%d],\"transfer_disabled\":%d,\"sounds\":%d,\"count_calls\":%d,\"close\":%d,\"field_callback\":%d,\"init\":[",
        op,type,slot,count,gSpecialVar_0x8004,gSpecialVar_0x8005,locked,
        created,destroyed,priority,gTasks[0].data[0],gPaletteFade.bufferTransferDisabled,sounds,count_calls,
        gTasks[0].func==Task_ClosePartyMenuAndSetCB2,gFieldCallback2==CB2_FadeFromPartyMenu);
    for(int i=0;i<8;i++)printf("%s%d",i?",":"",init[i]);
    printf("],\"fade\":[%d,%d,%d,%d]}\n",fade[0],fade[1],fade[2],fade[3]);
}
'''


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("reference", type=Path)
    ap.add_argument("--output", type=Path, default=ROOT / "crates/firered-app/tests/fixtures/script_party")
    args = ap.parse_args()
    body = STUB + "\n" + "\n".join(function((args.reference / path).read_text(), name)
                                    for path, names in FUNCTIONS.items() for name in names)
    body += r'''
int main(void) {
    int types[]={PARTY_MENU_TYPE_CHOOSE_SINGLE_MON, PARTY_MENU_TYPE_MOVE_RELEARNER};
    int counts[]={0,1,3};
    for(int t=0;t<2;t++) {
        for(int state=0;state<3;state++) {
            reset(types[t],0,0);
            if(t)ChooseMonForMoveRelearner();else ChoosePartyMon();
            if(state==1)Task_ChoosePartyMon(0);
            if(state==2){gPaletteFade.active=0;Task_ChoosePartyMon(0);}
            output(state==0?"begin":state==1?"wait":"ready",types[t],0,0);
        }
        for(int slot=0;slot<6;slot++) {
            for(int c=0;c<3;c++) {
                reset(types[t],slot,counts[c]);HandleChooseMonSelection(0,&gPartyMenu.slotId);
                output("choose",types[t],slot,counts[c]);
            }
            reset(types[t],slot,0);HandleChooseMonCancel(0,&gPartyMenu.slotId);
            output("cancel",types[t],slot,0);
        }
    }
}
'''
    with tempfile.TemporaryDirectory(prefix="firered-script-party-original-") as tmp:
        c, exe = Path(tmp)/"probe.c", Path(tmp)/"probe"
        c.write_text(body)
        subprocess.run(["cc", "-std=c99", "-O0", "-I", str(args.reference/"include"), str(c), "-o", str(exe)], check=True)
        rows = [json.loads(line) for line in subprocess.check_output([str(exe)], text=True).splitlines()]
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output/"callbacks.json").write_text(json.dumps(rows, indent=2)+"\n")
    paths = [*FUNCTIONS, "include/constants/party_menu.h", "include/constants/songs.h"]
    (args.output/"provenance.json").write_text(json.dumps({
        "reference_commit": subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip(),
        "sources": {p: hashlib.sha256((args.reference/p).read_bytes()).hexdigest() for p in paths},
        "functions": FUNCTIONS, "boundary": __doc__,
    }, indent=2)+"\n")
    print(f"Script Party: {len(rows)} original callback observations")


if __name__ == "__main__":
    main()
