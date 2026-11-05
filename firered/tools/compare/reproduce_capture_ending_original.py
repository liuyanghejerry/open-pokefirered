"""Run the original capture outcome/outer-runner/finish-battle functions in C.

This checks command ordering, including the read of actionsByTurnOrder[2].
Party delivery, controller execution, palette/audio implementation and the field
callback are service boundaries, not a complete ROM timing comparison. All C
sources and executables are temporary; no per-run capture artifacts are kept.
"""
import argparse
import re
import subprocess
import tempfile
from pathlib import Path

from reproduce_forced_switch_original import PIN


def function(source, name):
    # Keep the original definition comment as well as the body. These source
    # definitions use a column-zero closing brace, unlike their inner blocks.
    match = re.search(r'^(?:static )?void ' + name + r'\([^;\n]*\)[^\n]*\n\{.*?^\}',
                      source, re.M | re.S)
    assert match, name
    return match[0]


HARNESS = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
enum { MOVE_NONE=0, SPECIES_NONE=0, B_SIDE_PLAYER=0,
       MOVE_EFFECT_BYTE=3, ACTIONS_CONFIRMED_COUNT=4, FALSE=0 };
static u8 gBattleOutcome, gCurrentActionFuncId, gCurrentTurnActionNumber;
static u8 gActionsByTurnOrder[4], gBattlersCount=2, gActiveBattler, gBattlerAttacker;
static u8 gChosenActionByBattler[4], gBattlerByTurnOrder[4];
static u8 gBattleCommunication[8], gMoveResultFlags, gLastHitByType[4];
static u16 gCurrentMove, gLastLandedMoves[4], gDynamicBasePower;
static u32 gBattleControllerExecFlags, gBattleTypeFlags, gHitMarker, gBattleMoveDamage;
static struct { u8 savedTurnActionNumber, dynamicMoveType, focusPunchBattlerId; } storage, *gBattleStruct=&storage;
static struct { u8 animTurn, animTargetsHit, moveendState, multihitMoveEffect; } gBattleScripting;
static struct { u8 size; } stack;
static struct { void *unused; typeof(stack) *battleScriptsStack; } resources={0,&stack}, *gBattleResources=&resources;
static struct { unsigned species; char nickname[12]; } gBattleMons[2];
static struct { unsigned playerMon1Species, playerMon2Species; char playerMon1Name[12], playerMon2Name[12]; } gBattleResults;
static void (*gBattleMainFunc)(void), (*gCB2_AfterEvolution)(void);
static const u8 script[]={0x2e,0,0,0,0,7,0xf7};
static const u8 *gBattlescriptCurrInstr;
static unsigned cleanups, fades, music, finishes;
#define T2_READ_PTR(p) (&gBattleOutcome)
static void SpecialStatusesClear(void) { cleanups++; }
static void StringCopy(char *d,const char *s) { strcpy(d,s); }
static unsigned GetBattlerSide(unsigned b) { return b&1; }
static void TrySetQuestLogBattleEvent(void) {}
static void ClearRematchStateByTrainerId(void) {}
static void BeginFastPaletteFade(unsigned n) { assert(n==3); fades++; }
static void FadeOutMapMusic(unsigned n) { assert(n==5); music++; }
static void FreeResetData_ReturnToOvOrDoEvolutions(void) {}
static void BattleMainCB2(void) {}
static void CheckFocusPunch_ClearVarsBeforeTurnStarts(void) {}
static unsigned GetWhoStrikesFirst(unsigned a,unsigned b,unsigned ignore) {
 (void)a; (void)b; (void)ignore; return 0;
}
#define SWAP(a,b,tmp) do { (tmp)=(a); (a)=(b); (b)=(tmp); } while(0)
static void HandleEndTurn_FinishBattle(void);
static void RunTurnActionsFunctions(void);
static void HandleAction_ActionFinished(void);
static void HandleAction_RunBattleScript(void);
static void Cmd_setbyte(void);
static void Cmd_finishturn(void);
static void Finish(void) { finishes++; Cmd_finishturn(); }
static void (*gBattleScriptingCommandsTable[256])(void)={[0x2e]=Cmd_setbyte,[0xf7]=Finish};
static void (*sTurnActionsFuncsTable[13])(void)={[B_ACTION_EXEC_SCRIPT]=HandleAction_RunBattleScript,[B_ACTION_FINISHED]=HandleAction_ActionFinished};
static void (*sEndTurnFuncsTable[9])(void)={[7]=HandleEndTurn_FinishBattle};
/* ORIGINAL_FUNCTIONS */
int main(void) {
 // Real source writes all four slots, cancelallactions marks them FINISHED,
 // then a single battle's ordering overwrites only its two active entries.
 gBattlersCount=4;
 SetActionsAndBattlersTurnOrder();
 gBattlescriptCurrInstr=script;
 Cmd_cancelallactions();
 gBattlersCount=2;
 gChosenActionByBattler[0]=B_ACTION_USE_ITEM;
 SetActionsAndBattlersTurnOrder();
 assert(gActionsByTurnOrder[0]==B_ACTION_USE_ITEM && gActionsByTurnOrder[1]==B_ACTION_USE_MOVE);
 assert(gActionsByTurnOrder[2]==B_ACTION_FINISHED && gActionsByTurnOrder[3]==B_ACTION_FINISHED);
 for (unsigned safari=0;safari<2;safari++) for(unsigned unused=0;unused<=B_ACTION_NOTHING_FAINTED;unused++) for(unsigned held=0;held<2;held++) {
  unsigned unused_action=unused;
  cleanups=fades=music=finishes=0;
  gBattleOutcome=gCurrentTurnActionNumber=gBattleControllerExecFlags=0;
  gBattleTypeFlags=safari?BATTLE_TYPE_SAFARI:0;
  gCurrentActionFuncId=B_ACTION_EXEC_SCRIPT;
  gActionsByTurnOrder[0]=1; gActionsByTurnOrder[1]=0; gActionsByTurnOrder[2]=unused_action;
  gBattlescriptCurrInstr=script; gBattleMainFunc=RunTurnActionsFunctions;
  for(unsigned frame=0;frame<10;frame++) {
   gBattleMainFunc();
   printf("%u,%u,%u,%u,%u,%u,%u,%u,%u,%u\n",safari,unused_action,held,frame,gBattleOutcome,gCurrentTurnActionNumber,cleanups,finishes,fades,music);
   // ActionFinished does not wait for controllers; finishturn does.
   gBattleControllerExecFlags=held && frame<3 ? 3 : 0;
   if(fades) break;
  }
  assert(cleanups==2 && fades==1 && music==1);
  assert(finishes==(unused_action!=B_ACTION_TRY_FINISH && unused_action!=B_ACTION_FINISHED));
  assert(gBattleMainFunc==FreeResetData_ReturnToOvOrDoEvolutions);
 }
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    args = parser.parse_args()
    assert subprocess.check_output(
        ['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True
    ).strip() == PIN
    def source(path):
        return subprocess.check_output(
            ['git', '-C', str(args.reference), 'show', f'{PIN}:{path}'], text=True
        )
    groups = {
        'src/battle_script_commands.c': ['Cmd_setbyte', 'Cmd_finishturn', 'Cmd_cancelallactions'],
        'src/battle_util.c': ['HandleAction_RunBattleScript'],
        'src/battle_main.c': ['SwapTurnOrder', 'SetActionsAndBattlersTurnOrder', 'RunTurnActionsFunctions', 'HandleAction_ActionFinished', 'HandleEndTurn_FinishBattle'],
    }
    bodies = '\n\n'.join(
        function(source(path), name)
        for path, names in groups.items() for name in names
    )
    tail = source('data/battle_scripts_2.s').split('BattleScript_CaughtPokemonDone::\n')[1].split('\n\n')[0]
    assert [line.strip() for line in tail.splitlines()] == [
        'setbyte gBattleOutcome, B_OUTCOME_CAUGHT', 'finishturn'
    ]
    constants = '\n'.join(source(path) for path in
                          ['include/battle.h', 'include/constants/battle.h'])
    names = set(re.findall(r'\b(?:B_ACTION_|BATTLE_TYPE_|HITMARKER_)\w+', bodies + HARNESS))
    definitions = []
    for name in sorted(names):
        match = re.search(r'^#define\s+' + name + r'\s+[^\n]+', constants, re.M)
        assert match, name
        definitions.append(match[0])
    with tempfile.TemporaryDirectory(prefix='firered-capture-ending-') as directory:
        path = Path(directory)
        (path / 'oracle.c').write_text('\n'.join(definitions) + '\n' +
                                     HARNESS.replace('/* ORIGINAL_FUNCTIONS */', bodies))
        subprocess.run(['cc', '-std=gnu11', '-O2', '-Wall', '-Wextra', '-Werror',
                        str(path / 'oracle.c'), '-o', str(path / 'oracle')], check=True)
        rows = subprocess.check_output([str(path / 'oracle')], text=True).splitlines()
    # The normal freshly initialized single-battle array has unused slot2=0.
    normal = [tuple(map(int, row.split(',')))[3:] for row in rows if row.startswith('0,0,0,')]
    assert normal == [(0,7,0,0,0,0,0), (1,7,1,1,0,0,0), (2,7,2,2,0,0,0),
                      (3,7,2,2,1,0,0), (4,7,2,2,1,1,1)], normal
    print(f'PASS: {len(rows)} original C callbacks; setbyte -> two ActionFinished -> finishturn -> fade')
    print('Original four-to-two ordering retains unused slots; action11/12 skips finishturn. Full controllers and sorting RNG remain service boundaries.')


if __name__ == '__main__':
    main()
