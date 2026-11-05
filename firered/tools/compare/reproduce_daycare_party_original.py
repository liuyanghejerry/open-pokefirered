#!/usr/bin/env python3
"""Original Day-Care Party callbacks: init arguments, result writes and fade handoff.

The loader, windows, audio and field services are explicit stubs. This records
unchanged C callbacks, not complete ROM loading/sprite/DMA timing.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
from reproduce_daycare_menu_original import function

ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = ["ChooseMonForDaycare", "CursorCB_Store", "CursorCB_Summary",
             "CursorCB_Cancel1", "HandleChooseMonCancel",
             "CB2_ReturnToPartyMenuFromSummaryScreen", "Task_ClosePartyMenu",
             "CB2_FadeFromPartyMenu", "Task_PartyMenuWaitForFade"]

STUB = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef int8_t s8;typedef uint16_t u16;typedef uint32_t u32;typedef u8 bool8;
#include "constants/party_menu.h"
#include "constants/songs.h"
#define TRUE 1
#define FALSE 0
#define SLOT_CANCEL 7
#define PALETTES_ALL 0xFFFFFFFF
#define RGB_BLACK 0
typedef void (*TaskFunc)(u8);
typedef void (*Callback)(void);
struct {u8 menuType,layout,action;s8 slotId;TaskFunc task;Callback exitCallback;}gPartyMenu;
struct {u8 windowId[3];Callback exitCallback;}internal,*sPartyMenuInternal=&internal;
struct {TaskFunc func;}gTasks[1];
struct {bool8 active,bufferTransferDisabled;}gPaletteFade;
bool8(*gFieldCallback2)(void);
bool8 gPartyMenuUseExitCallback;
u16 gSpecialVar_0x8004;
int init[8],fade[4],sounds,removed,message,unlocked,enabled,weather,viewed,created,priority;
void Task_HandleChooseMonInput(u8 id){}
void Task_TryCreateSelectionWindow(u8 id){}
void Task_ClosePartyMenuAndSetCB2(u8 id){}
void CB2_ReturnToField(void){}
static void CB2_ShowPokemonSummaryScreen(void){}
static bool8 CB2_FadeFromPartyMenu(void);
static void Task_PartyMenuWaitForFade(u8);
static void Task_ClosePartyMenu(u8);
void PlaySE(u16 id){assert(id==5);sounds++;}
void PartyMenuRemoveWindow(u8*p){removed|=1<<*p;*p=255;}
void DisplayPartyMenuStdMessage(u8 m){message=m;}
void BeginNormalPaletteFade(u32 mask,s8 delay,u8 start,u8 end,u16 rgb){assert(mask==0xFFFFFFFF&&rgb==0);fade[0]=1;fade[1]=delay;fade[2]=start;fade[3]=end;}
void InitPartyMenu(u8 type,u8 layout,u8 action,bool8 keep,u8 msg,TaskFunc task,Callback cb){init[0]=1;init[1]=type;init[2]=layout;init[3]=action;init[4]=keep;init[5]=msg;init[6]=task==Task_HandleChooseMonInput?1:task==Task_TryCreateSelectionWindow?2:-1;init[7]=cb==CB2_ReturnToField?1:-1;}
bool8 MenuHelpers_IsLinkActive(void){return 0;}
void FinishTwoMonAction(u8 id){assert(0);}
void CancelParticipationPrompt(u8 id){assert(0);}
void DisplayCancelChooseMonYesNo(u8 id){assert(0);}
u8 GetLastViewedMonIndex(void){return viewed;}
void FadeInFromBlack(void){fade[0]=1;fade[1]=0;fade[2]=16;fade[3]=0;}
u8 CreateTask(TaskFunc f,u8 p){assert(f==Task_PartyMenuWaitForFade);created=1;priority=p;return 0;}
void DestroyTask(u8 id){created=0;}
bool8 IsWeatherNotFadingIn(void){return !weather;}
void UnlockPlayerFieldControls(void){unlocked=1;}
void ScriptContext_Enable(void){enabled=1;}
void reset(int slot){memset(&gPartyMenu,0,sizeof(gPartyMenu));gPartyMenu.menuType=PARTY_MENU_TYPE_DAYCARE;gPartyMenu.action=PARTY_ACTION_CHOOSE_MON;gPartyMenu.slotId=slot;gPartyMenu.exitCallback=CB2_ReturnToField;memset(&internal,0,sizeof(internal));for(int i=0;i<3;i++)internal.windowId[i]=i;gTasks[0].func=Task_HandleChooseMonInput;gSpecialVar_0x8004=0xBEEF;gPartyMenuUseExitCallback=1;gPaletteFade.bufferTransferDisabled=0;gFieldCallback2=NULL;memset(init,0,sizeof(init));memset(fade,0,sizeof(fade));sounds=removed=unlocked=enabled=weather=created=priority=0;message=-1;viewed=slot;}
void output(const char*op,int slot){printf("{\"operation\":\"%s\",\"input_slot\":%d,\"slot\":%d,\"result\":%u,\"sounds\":%d,\"removed\":%d,\"message\":%d,\"task\":%d,\"summary\":%d,\"transfer_disabled\":%d,\"field_callback\":%d,\"init\":[",op,slot,gPartyMenu.slotId,gSpecialVar_0x8004,sounds,removed,message,gTasks[0].func==Task_ClosePartyMenuAndSetCB2?3:gTasks[0].func==Task_HandleChooseMonInput?1:0,internal.exitCallback==CB2_ShowPokemonSummaryScreen,gPaletteFade.bufferTransferDisabled,gFieldCallback2==CB2_FadeFromPartyMenu);for(int i=0;i<8;i++)printf("%s%d",i?",":"",init[i]);printf("],\"fade\":[%d,%d,%d,%d],\"field\":[%d,%d,%d,%d]}\n",fade[0],fade[1],fade[2],fade[3],created,priority,unlocked,enabled);}
'''


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("reference", type=Path)
    ap.add_argument("--output", type=Path, default=ROOT / "crates/firered-app/tests/fixtures/daycare_party")
    args = ap.parse_args()
    source = (args.reference / "src/party_menu.c").read_text()
    body = STUB + "\n" + "\n".join(function(source, name) for name in FUNCTIONS)
    body += '\nint main(void){for(int slot=0;slot<6;slot++){\n'
    for name, call in [
        ("choose", "ChooseMonForDaycare();"),
        ("store", "CursorCB_Store(0);"),
        ("summary", "CursorCB_Summary(0);"),
        ("cancel_actions", "CursorCB_Cancel1(0);"),
        ("cancel", "HandleChooseMonCancel(0,&gPartyMenu.slotId);"),
        ("summary_return", "CB2_ReturnToPartyMenuFromSummaryScreen();"),
        ("field_fade", "CB2_FadeFromPartyMenu();"),
        ("field_wait", "CB2_FadeFromPartyMenu();weather=1;Task_PartyMenuWaitForFade(0);"),
        ("field_resume", "CB2_FadeFromPartyMenu();Task_PartyMenuWaitForFade(0);"),
    ]:
        body += f'reset(slot);{call}output("{name}",slot);\n'
    body += '}}\n'
    with tempfile.TemporaryDirectory(prefix="firered-daycare-party-original-") as tmp:
        c, exe = Path(tmp)/"probe.c", Path(tmp)/"probe"
        c.write_text(body)
        subprocess.run(["cc", "-std=c99", "-O0", "-I", str(args.reference/"include"), str(c), "-o", str(exe)], check=True)
        cases = [json.loads(row) for row in subprocess.check_output([str(exe)], text=True).splitlines()]
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output/"callbacks.json").write_text(json.dumps(cases, indent=2)+"\n")
    files = ["src/party_menu.c", "include/constants/party_menu.h", "include/constants/songs.h"]
    (args.output/"provenance.json").write_text(json.dumps({
        "reference_commit": subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip(),
        "sources": {p: hashlib.sha256((args.reference/p).read_bytes()).hexdigest() for p in files},
        "functions": FUNCTIONS,
        "boundary": __doc__,
    }, indent=2)+"\n")
    print(f"Day-Care Party: {len(cases)} original callback observations")


if __name__ == "__main__":
    main()
