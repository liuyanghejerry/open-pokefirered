#!/usr/bin/env python3
"""Replay original CHOOSE_MULTIPLE ready-task input, including blocked callbacks.

Selection and cancel dispatches are recorded at the task boundary. This does
not substitute for testing the subsequent action, text, Summary or field tasks.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def function(source, name):
    pattern = r"^(?:static )?(?:void|u16|s8 \*)\s*" + re.escape(name) + r"\([^\n]*\)\s*\{"
    match = re.search(pattern, source, re.M)
    if not match:
        raise ValueError(name)
    begin = source.index("{", match.start())
    depth = 0
    for pos in range(begin, len(source)):
        depth += (source[pos] == "{") - (source[pos] == "}")
        if not depth:
            return source[match.start():pos + 1]
    raise ValueError(name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "assets/party_choose_input_native")
    args = parser.parse_args()
    source_path = args.reference / "src/party_menu.c"
    source = source_path.read_text()
    names = ["Task_HandleChooseMonInput", "GetCurrentPartySlotPtr", "PartyMenuButtonHandler",
             "UpdateCurrentPartySelection", "UpdatePartySelectionSingleLayout", "MoveCursorToConfirm"]
    bodies = [function(source, name) for name in names]
    stub = r'''
#include <stdint.h>
#include <stdio.h>
#include "constants/party_menu.h"
#include "constants/songs.h"
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16;
#define TRUE 1
#define SLOT_CONFIRM 6
#define SLOT_CANCEL 7
#define A_BUTTON 1
#define B_BUTTON 2
#define START_BUTTON 8
#define DPAD_RIGHT 0x10
#define DPAD_LEFT 0x20
#define DPAD_UP 0x40
#define DPAD_DOWN 0x80
#define MENU_DIR_UP -1
#define MENU_DIR_DOWN 1
#define MENU_DIR_LEFT -2
#define MENU_DIR_RIGHT 2
#define MENU_L_PRESSED 1
#define MENU_R_PRESSED 2
#define JOY_NEW(mask) (gMain.newKeys & (mask))
struct {u16 newKeys, newAndRepeatedKeys;} gMain;
struct {u8 active;} gPaletteFade;
struct {u8 action, layout; s8 slotId, slotId2;} gPartyMenu;
struct {u8 chooseMultiple, lastSelectedSlot;} internal, *sPartyMenuInternal=&internal;
u8 gPlayerPartyCount, buttonMode, linkWait, action, animations, animateFrom, animateTo;
u16 sound;
static s8 *GetCurrentPartySlotPtr(void);
static u16 PartyMenuButtonHandler(s8 *slotPtr);
static void UpdateCurrentPartySelection(s8 *slotPtr,s8 dir);
static void UpdatePartySelectionSingleLayout(s8 *slotPtr,s8 dir);
static void MoveCursorToConfirm(void);
u8 MenuHelpers_ShouldWaitForLinkRecv(void) {return linkWait;}
u8 GetLRKeysPressedAndHeld(void) {
    if (buttonMode!=1) return 0;
    if (gMain.newAndRepeatedKeys&0x200) return 1;
    if (gMain.newAndRepeatedKeys&0x100) return 2;
    return 0;
}
void PlaySE(u16 s) {sound=s;}
void AnimatePartySlot(s8 slot,u8 selected) {
    ++animations;
    if (selected) animateTo=slot; else animateFrom=slot;
}
// Only the Single layout is under test. Trap any accidental layout change.
void UpdatePartySelectionDoubleLayout(s8 *p,s8 d) {(void)p;(void)d; __builtin_trap();}
// The task boundary is the observable output: actual downstream task code is
// covered separately, rather than replacing it with this input oracle.
void HandleChooseMonSelection(u8 id,s8 *slot) {
    (void)id; action=*slot==SLOT_CONFIRM?3:2;
    if (action==2) PlaySE(SE_SELECT);
}
void HandleChooseMonCancel(u8 id,s8 *slot) {
    (void)id;(void)slot; action=4; PlaySE(SE_SELECT);
}
'''
    harness = stub + "\n\n".join(bodies) + r'''
void byte(unsigned v) {putchar(v&255);}
void word(unsigned v) {byte(v);byte(v>>8);}
int main(void) {
    static const u16 keys[]={0,1,2,3,8,9,10,11,0x40,0x41,0x80,0x81,0x18,0x88,0x100,0x200};
    static const u16 repeats[]={0,1,2,8,0x40,0x80,0x20,0x10,0x41,0x81,0xc0,0x30,0x200,0x100,0x300};
    fwrite("PCI1",1,4,stdout);word(383040);word(383040>>16);
    for (unsigned n=1;n<=6;++n) for(unsigned pos=0;pos<n+2;++pos)
    for (unsigned last=0;last<n;++last) for(unsigned k=0;k<16;++k)
    for(unsigned r=0;r<15;++r) for(unsigned mode=0;mode<3;++mode)
    for(unsigned gates=0;gates<4;++gates) {
        u8 oldSlot=pos<n?pos:pos==n?SLOT_CONFIRM:SLOT_CANCEL;
        gPlayerPartyCount=n;gPartyMenu.slotId=oldSlot;
        gPartyMenu.layout=PARTY_LAYOUT_SINGLE;gPartyMenu.action=PARTY_ACTION_CHOOSE_MON;
        internal.chooseMultiple=1;internal.lastSelectedSlot=last;
        gMain.newKeys=keys[k];gMain.newAndRepeatedKeys=repeats[r];buttonMode=mode;
        gPaletteFade.active=gates&1;linkWait=(gates>>1)&1;
        action=0;animations=0;animateFrom=animateTo=255;sound=65535;
        Task_HandleChooseMonInput(0);
        if (animations) action=(keys[k]&START_BUTTON)?5:1;
        byte(n);byte(oldSlot);byte(last);word(keys[k]);word(repeats[r]);byte(mode);byte(gates);
        byte(action);byte(gPartyMenu.slotId);byte(internal.lastSelectedSlot);word(sound);
        byte(animations);byte(animateFrom);byte(animateTo);
    }
    return ferror(stdout);
}
'''
    with tempfile.TemporaryDirectory() as directory:
        c = Path(directory) / "oracle.c"
        binary = Path(directory) / "oracle"
        c.write_text(harness)
        subprocess.run(["cc", "-std=c11", "-O2", "-I", str(args.reference / "include"),
                        str(c), "-o", str(binary)], check=True)
        raw = subprocess.check_output([str(binary)])
    count = int.from_bytes(raw[4:8], "little")
    assert count == 383040 and len(raw) == 8 + count * 17
    compressed = gzip.compress(raw, mtime=0)
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "cases.bin.gz").write_bytes(compressed)
    provenance = {
        "reference_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=args.reference, text=True).strip(),
        "source": "src/party_menu.c", "source_sha256": hashlib.sha256(source_path.read_bytes()).hexdigest(),
        "functions": {name: hashlib.sha256(body.encode()).hexdigest() for name, body in zip(names, bodies)},
        "constants_sha256": {name: hashlib.sha256((args.reference / "include/constants" / name).read_bytes()).hexdigest()
                            for name in ("party_menu.h", "songs.h")},
        "callbacks": count, "raw_bytes": len(raw), "compressed_bytes": len(compressed),
        "raw_sha256": hashlib.sha256(raw).hexdigest(),
        "compressed_sha256": hashlib.sha256(compressed).hexdigest(),
        "scope": "Original ready input task, button handler, Single cursor, START and fade/link gates. Selection/validation/cancel dispatched at task boundary; no downstream action, printer, Summary, rendering or field-return claim.",
    }
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(json.dumps(provenance))


if __name__ == "__main__":
    main()
