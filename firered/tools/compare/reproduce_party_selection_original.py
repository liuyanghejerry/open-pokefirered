#!/usr/bin/env python3
"""Run original Cable Club party order/eligibility callbacks on host C.

Only I/O, windows, sound and task scheduling are stubbed. This oracle does not
claim to cover selection-screen pixels, input timing, or return-to-field flow.
"""
import argparse
import hashlib
import itertools
import json
from pathlib import Path
import random
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def function(source, name):
    match = re.search(r"^(?:static )?(?:void|bool8|u8) " + re.escape(name) + r"\([^\n]*\)\s*\{", source, re.M)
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
    parser.add_argument("--output", type=Path, default=ROOT / "assets/party_selection_native")
    args = parser.parse_args()
    source_path = args.reference / "src/party_menu.c"
    source = source_path.read_text()
    names = ["ClearSelectedPartyOrder", "HasPartySlotAlreadyBeenSelected", "GetBattleEntryEligibility",
             "GetPartySlotEntryStatus", "MoveCursorToConfirm", "CursorCB_Enter", "CursorCB_NoEntry",
             "CheckBattleEntriesAndGetMessage", "Task_ValidateChosenMonsForBattle",
             "Task_HandleCancelChooseMonYesNoInput"]
    bodies = [function(source, name) for name in names]
    stub = r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "constants/party_menu.h"
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define NELEMS(a) (sizeof(a)/sizeof((a)[0]))
#define MON_DATA_IS_EGG 0
#define MON_DATA_LEVEL 1
#define MON_DATA_HP 2
#define MON_DATA_SPECIES 3
#define MON_DATA_HELD_ITEM 4
#define ITEM_NONE 0
#define DRAW_MENU_BOX_AND_TEXT 1
#define SE_SELECT 5
#define SE_FAILURE 6
#define SLOT_CONFIRM 6
#define SLOT_CANCEL 7
#define MENU_B_PRESSED -1
typedef void (*TaskFunc)(u8);
struct Pokemon {unsigned data[5];} gPlayerParty[6];
unsigned GetMonData(struct Pokemon *p,unsigned field) {return p->data[field];}
struct {u8 chooseMonsBattleType; s8 slotId; TaskFunc task;} gPartyMenu;
struct {struct {u8 battleTowerLevelType;} battleTower;} save2,*gSaveBlock2Ptr=&save2;
struct {u8 windowId[2]; u16 data[16];} internal,*sPartyMenuInternal=&internal;
struct {TaskFunc func;} gTasks[1];
u8 gSelectedOrderFromParty[3],gPartyMenuUseExitCallback;
int sPartyMenuBoxes[6],menuResult,closed;
u16 gBattleTowerBannedSpecies[]={0xFFFF};
const u8 gText_NoMoreThanTwoMayEnter[]={0},gText_NoMoreThanThreeMayEnter[]={0};
void PartyMenuRemoveWindow(u8 *p) {(void)p;}
void PlaySE(unsigned x) {(void)x;}
void DisplayPartyPokemonDescriptionText(unsigned d,int *b,unsigned f) {(void)d;(void)b;(void)f;}
void DisplayPartyMenuStdMessage(unsigned x) {(void)x;}
void DisplayPartyMenuMessage(const u8 *s,bool8 b) {(void)s;(void)b;}
void AnimatePartySlot(s8 slot,unsigned x) {(void)slot;(void)x;}
void Task_HandleChooseMonInput(u8 t) {(void)t;}
void Task_ReturnToChooseMonAfterText(u8 t) {(void)t;}
void Task_ContinueChoosingMonsForBattle(u8 t) {(void)t;}
void Task_ClosePartyMenu(u8 t) {(void)t;closed=1;}
int Menu_ProcessInputNoWrapClearOnChoose(void) {return menuResult;}
'''
    harness = stub + "\n\n".join(bodies) + r'''
int main(void) {
    char op; unsigned slot,egg,hp,level,species,item;
    while (scanf(" %c", &op)==1) {
        if (op=='P') {
            if (scanf("%u %u %u %u %u %u",&slot,&egg,&hp,&level,&species,&item)!=6 || slot>=6) return 2;
            unsigned v[]={egg,level,hp,species,item};
            memcpy(gPlayerParty[slot].data,v,sizeof(v));
            continue;
        }
        if (scanf("%u",&slot)!=1 || slot>=6) return 3;
        gPartyMenu.slotId=slot;
        if (op=='X') ClearSelectedPartyOrder();
        else if (op=='E') {if (GetPartySlotEntryStatus(slot)==0) CursorCB_Enter(0);}
        else if (op=='D') CursorCB_NoEntry(0);
        else if (op=='Y'||op=='N'||op=='B') {
            menuResult=op=='Y'?0:op=='N'?1:MENU_B_PRESSED;
            Task_HandleCancelChooseMonYesNoInput(0);
        }
        else if (op!='C') return 4;
        closed=0;
        Task_ValidateChosenMonsForBattle(0);
        printf("%u %u %u %d",gSelectedOrderFromParty[0],gSelectedOrderFromParty[1],gSelectedOrderFromParty[2],closed);
        for (unsigned i=0;i<6;i++) printf(" %u",GetBattleEntryEligibility(&gPlayerParty[i]));
        putchar('\n');
    }
    return ferror(stdin)||ferror(stdout);
}
'''
    normal = [{"egg": False, "hp": 10, "level": 100, "species": 150, "item": 200} for _ in range(6)]
    restricted = [dict(mon, egg=(i == 1), hp=(0 if i == 2 else 10)) for i, mon in enumerate(normal)]
    scenarios = []
    for count in range(4):
        for order in itertools.permutations(range(6), count):
            steps = [("X", 0)] + [("E", slot) for slot in order] + [("C", 0), ("N", 0), ("B", 0)]
            extra = next(slot for slot in range(6) if slot not in order)
            steps += [("E", extra)]
            steps += [("D", slot) for slot in order] + [("C", 0), ("Y", 0)]
            scenarios.append({"party": normal, "steps": steps})
    rng = random.Random(20261022)
    for _ in range(16):
        steps = [("X", 0)] + [(rng.choice("EEEDDCNYB"), rng.randrange(6)) for _ in range(64)]
        scenarios.append({"party": restricted, "steps": steps})
    commands = []
    for case in scenarios:
        for slot, mon in enumerate(case["party"]):
            commands.append(f'P {slot} {int(mon["egg"])} {mon["hp"]} {mon["level"]} {mon["species"]} {mon["item"]}')
        commands.extend(f"{op} {slot}" for op, slot in case["steps"])
    with tempfile.TemporaryDirectory() as directory:
        c = Path(directory) / "oracle.c"
        binary = Path(directory) / "oracle"
        c.write_text(harness)
        subprocess.run(["cc", "-std=c11", "-O2", "-I", str(args.reference / "include"), str(c), "-o", str(binary)], check=True)
        output = subprocess.run([str(binary)], input="\n".join(commands) + "\n", text=True, capture_output=True, check=True).stdout.splitlines()
    cursor = 0
    for case in scenarios:
        steps = []
        for op, slot in case["steps"]:
            values = list(map(int, output[cursor].split()))
            cursor += 1
            steps.append({"op": op, "slot": slot, "order": values[:3], "can_confirm": bool(values[3]), "eligible": [bool(v) for v in values[4:]]})
        case["steps"] = steps
    assert cursor == len(output)
    args.output.mkdir(parents=True, exist_ok=True)
    fixture = (json.dumps(scenarios, separators=(",", ":")) + "\n").encode()
    (args.output / "cases.json").write_bytes(fixture)
    provenance = {"reference_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=args.reference, text=True).strip(),
                  "source": "src/party_menu.c", "source_sha256": hashlib.sha256(source_path.read_bytes()).hexdigest(),
                  "constants_sha256": hashlib.sha256((args.reference / "include/constants/party_menu.h").read_bytes()).hexdigest(),
                  "functions": {name: hashlib.sha256(body.encode()).hexdigest() for name, body in zip(names, bodies)},
                  "scenarios": len(scenarios), "callbacks": cursor, "fixture_sha256": hashlib.sha256(fixture).hexdigest(),
                  "scope": "Cable Club eligibility, selected order, removal, capacity, confirmation and cancel YES/NO/B; not menu rendering, input timing or field callback."}
    (args.output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(json.dumps(provenance))


if __name__ == "__main__":
    main()
