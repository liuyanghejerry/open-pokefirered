#!/usr/bin/env python3
from pathlib import Path
import re,json,hashlib,subprocess,runpy
HERE=Path(__file__).resolve().parent
ns=runpy.run_path(str(HERE/'extract_called.py'))
OUT=ns['OUT']
REF=ns['REF'];function=ns['function'];sha=ns['sha']
base=(OUT/'called_selection.c').read_text();base=base[:base.index('static void setup_call')]
base=base.replace('u16 hp,maxHP;u8 ability;', 'u16 hp,maxHP,item,species;u8 ability,type1,type2,ppBonuses,statStages[8];u32 status1;')
base=base.replace('u8 noValidMoves,notFirstStrike;', 'u8 noValidMoves,notFirstStrike,protected,bounceMove,stealMove,chargingTurn,flinchImmobility,usedDisabledMove,usedTauntedMove,usedImprisonedMove,confusionSelfDmg,prlzImmobility,loveImmobility;u16 physicalDmg,specialDmg;')
base=base.replace('u8 lightningRodRedirected,ppNotAffectedByPressure;', 'u8 lightningRodRedirected,ppNotAffectedByPressure,restoredBattlerSprite;u16 specialDmg,physicalDmg;')
base=base.replace('u8 absentBattlerFlags,atkCancellerTracker,chosenMovePositions[4],moveTarget[4];', 'u8 absentBattlerFlags,atkCancellerTracker,chosenMovePositions[4],moveTarget[4],monToSwitchIntoId[4],selectionScriptFinished[4],stateIdAfterSelScript[4],battlerPartyOrders[4][3],battlerPartyIndexes[4],lastTakenMove[8],lastTakenMoveFrom[32],dynamicMoveType;u16 choicedMove[4],changedItems[4];')
base=base.replace('static u8 scripts[256][1]', 'static u8 scripts[256][64]').replace('selection_script[8]','selection_script[64]')
base=base.replace('u8 dmgMultiplier;', 'u8 dmgMultiplier,battler,moveendState,animTurn; s32 bideDmg;')
newfuncs=[('src/battle_controller_player.c','HandleInputChooseMove'),('src/battle_controller_player.c','HandleInputChooseTarget'),('src/battle_controller_player.c','PreviewDeterminativeMoveTargets'),('src/battle_controllers.c','BtlController_EmitTwoReturnValues'),('src/battle_util.c','GetImprisonedMovesCount'),('src/battle_util.c','TrySetCantSelectMoveBattleScript'),('src/battle_main.c','HandleTurnActionSelectionState'),('src/battle_util.c','CancelMultiTurnMoves'),('src/battle_util.c','UproarWakeUpCheck'),('src/battle_util.c','AtkCanceller_UnableToUseMove'),('src/battle_util.c','GetBattlerForBattleScript'),('src/battle_script_commands.c','UproarWakeUpCheck'),('src/battle_script_commands.c','IsTwoTurnsMove'),('src/battle_script_commands.c','Cmd_attackcanceler'),('src/battle_script_commands.c','Cmd_attackstring'),('src/battle_script_commands.c','Cmd_recoverbasedonsunlight'),('src/battle_script_commands.c','Cmd_jumpifstatus'),('src/battle_script_commands.c','Cmd_jumpifcantmakeasleep'),('src/battle_script_commands.c','Cmd_trysetrest'),('src/battle_script_commands.c','Cmd_stockpile'),('src/battle_script_commands.c','Cmd_stockpiletohpheal'),('src/battle_script_commands.c','Cmd_healpartystatus'),('src/battle_script_commands.c','Cmd_trywish'),('src/battle_script_commands.c','Cmd_trysetroots'),('src/battle_util.c','BattleScriptPush'),('src/battle_util.c','BattleScriptPushCursor'),('src/battle_util.c','BattleScriptPop'),('src/battle_script_commands.c','Cmd_return'),('src/battle_script_commands.c','Cmd_moveend'),('src/battle_script_commands.c','Cmd_copymovepermanently'),('src/pokemon.c','GetAbilityBySpecies')]
newfuncs=[(p,n) for p,n in newfuncs if not(p=='src/battle_util.c' and n=='UproarWakeUpCheck')]
functions=[function(p,n,False) for p,n in newfuncs]
prototypes='\n'.join(s[:s.index('{')].rstrip()+';' for s in functions)+'\n'
# Every original referenced script is a distinct host pointer. Graphics and
# controller scripts are terminal observation boundaries, never synthesized.
symbols=sorted(set(re.findall(r'\bBattleScript_[A-Za-z0-9_]+\b','\n'.join(functions))))
symbols.append('BattleScript_SoundproofProtected')
scripts='\n'.join('static const u8 '+n+'[1]={0};' for n in symbols)+'\n'
raw=(REF/'src/battle_controller_player.c').read_text();m=re.search(r'static const u8 sTargetIdentities\[\].*?;',raw,re.S);targetids=m[0]
raw=(REF/'src/battle_util.c').read_text();a=raw.index('static const u16 sSoundMovesTable[]');b=raw.index('};',a)+2;sounds=raw[a:b]
# Native ability dispatcher fragments: original prologue, required complete
# case bodies, original final recording/return. Other cases abort explicitly.
ab=next(s for s in [(OUT/'source/AbilityBattleEffects.c').read_text()] if s)
a=ab.index('        switch (caseID)');prelude=ab[:a]
leaves=[]
for name in ['ABILITYEFFECT_MOVES_BLOCK','ABILITYEFFECT_COUNT_OTHER_SIDE','ABILITYEFFECT_COUNT_ON_FIELD','ABILITYEFFECT_CHECK_ON_FIELD']:
 a=ab.index('        case '+name+':');b=ab.index('\n            break;',a)+len('\n            break;');leaves.append(ab[a:b])
post=ab[ab.index('        if (effect && caseID < ABILITYEFFECT_CHECK_OTHER_SIDE'):]
ability=prelude+'        ability_calls++;\n        switch (caseID)\n        {\n'+'\n'.join(leaves)+'\n        default: abort();\n        }\n\n'+post
start=base.index('static u8 AbilityBattleEffects(');end=base.index('#define GetMoveTarget Original_GetMoveTarget',start)
base=base[:start]+ability+base[end:]
# Host globals expose only field semantics; no GBA layout or encrypted Mon
# representation is claimed. The native commands emit real controller bytes.
raw=(REF/'include/battle_controllers.h').read_text();a=raw.index('struct ChooseMoveStruct\n');b=raw.index('};',a)+2;choose_struct=raw[a:b];a=raw.index('struct MovePpInfo\n');b=raw.index('};',a)+2;choose_struct+=';\n'+raw[a:b]
globals=choose_struct+';\n'+r'''
static s32 gBattleMoveDamage;
static u16 gBattleWeather,gLastUsedItem,gLastPrintedMoves[4],gLastResultingMoves[4],gLastLandedMoves[4];
static u8 gLastHitBy[4],gLastHitByType[4],gBattlerPartyIndexes[4],gChosenActionByBattler[4],gPotentialItemEffectBattler,gBattlerFainted,gEffectBattler,gBattleOutcome;
static u32 gStatuses3[4],gTakenDmg[4];static u8 gTakenDmgByBattler[4];
static struct {u8 holdEffect;}gEnigmaBerries[4];
static struct {u16 newKeys;}gMain;
static u8 gMoveSelectionCursor[4],gMultiUsePlayerCursor,gNumberOfMovesToChoose,gBattlerSpriteIds[4];
static struct Sprite {void (*callback)(struct Sprite *);}gSprites[4];
static void (*gBattlerControllerFuncs[4])(void),(*gBattleMainFunc)(void);
static const u8 *gSelectionBattleScripts[4];static void(*gBattleScriptingCommandsTable[256])(void);
static const u8 gText_BattleSwitchWhich[]={0};
static struct {u8 wishCounter[4],wishMonId[4];}gWishFutureKnock;
static u8 gBattleTextBuff1[32];
#undef T2_READ_PTR
#define T2_READ_PTR(ptr) (fail_script)
struct Pokemon {u16 species,moves[4];u8 abilityNum;u32 personality,status;};
static struct Pokemon gPlayerParty[6],gEnemyParty[6];
static const struct {u8 abilities[2];}gSpeciesInfo[512]={
 [SPECIES_WHISMUR]={.abilities={ABILITY_SOUNDPROOF,ABILITY_NONE}},
 [SPECIES_PIKACHU]={.abilities={ABILITY_STATIC,ABILITY_NONE}},
};
static struct {u8 size;const u8 *ptr[32];}stack_storage;
static struct {typeof(stack_storage)*battleScriptsStack;}resources_storage={&stack_storage},*gBattleResources=&resources_storage;
static void unexpected(const char *name){fprintf(stderr,"unexpected out-of-scope helper: %s\n",name);abort();}
static u32 GetMonData(struct Pokemon *mon,s32 field,...){switch(field){case MON_DATA_SPECIES:case MON_DATA_SPECIES_OR_EGG:return mon->species;case MON_DATA_ABILITY_NUM:return mon->abilityNum;case MON_DATA_PERSONALITY:return mon->personality;case MON_DATA_MOVE1:case MON_DATA_MOVE2:case MON_DATA_MOVE3:case MON_DATA_MOVE4:return mon->moves[field-MON_DATA_MOVE1];default:unexpected("GetMonData field");}return 0;}
static u8 ItemId_GetHoldEffect(u16 item){if(item!=ITEM_NONE)unexpected("held item lookup outside ITEM_NONE");return HOLD_EFFECT_NONE;}
static void PrepareStringBattle(u16 stringId,u8 battler){(void)stringId;(void)battler;}
static void ResetPaletteFadeControl(void){}
static void BeginNormalPaletteFade(u32 mask,s32 delay,u8 start,u8 end,u16 rgb){(void)mask;(void)delay;(void)start;(void)end;(void)rgb;}
static void PlaySE(u16 se){(void)se;}
static void MoveSelectionDestroyCursorAt(u8 cursor){(void)cursor;}
static void MoveSelectionCreateCursorAt(u8 cursor,u8 param){(void)cursor;(void)param;}
static void MoveSelectionDisplayPpNumber(void){}
static void MoveSelectionDisplayMoveType(void){}
static void BattlePutTextOnWindow(const u8 *text,u8 win){(void)text;(void)win;}
static void PlayerBufferExecCompleted(void){gBattleControllerExecFlags&=~gBitTable[gActiveBattler];}
static void HandleMoveSwitching(void){unexpected("move switching UI");}
static void SpriteCB_ShowAsMoveTarget(struct Sprite *s){(void)s;}
static void SpriteCB_HideAsMoveTarget(struct Sprite *s){(void)s;}
static void DoBounceEffect(u8 b,u8 type,u8 a,u8 c){(void)b;(void)type;(void)a;(void)c;}
static void EndBounceEffect(u8 b,u8 type){(void)b;(void)type;}
static u8 CountAliveMonsInBattle(u8 mode){(void)mode;u8 count=0;for(u8 i=0;i<gBattlersCount;i++)if(i!=gActiveBattler&&gBattleMons[i].hp)count++;return count;}
static u8 GetDefaultMoveTarget(u8 b){(void)b;unexpected("default target fallback");return 0;}
static u8 CalculatePPWithBonus(u16 m,u8 pp,u8 p){(void)m;(void)pp;(void)p;unexpected("max PP selection packet");return 0;}
static u8 AreAllMovesUnusable(void){unexpected("prior action-selection stage");return 0;}
static void SetActionsAndBattlersTurnOrder(void){unexpected("new turn ordering");}
static u8 IsPlayerPartyAndPokemonStorageFull(void){unexpected("storage capacity branch");return 0;}
static u8 IsRunningFromBattleImpossible(void){unexpected("RUN selection");return 0;}
static void BattleScriptExecute(const u8*p){(void)p;unexpected("script callback scheduling");}
static void BtlController_EmitChooseAction(int a,...){(void)a;unexpected("choose action");}
static void BtlController_EmitChooseMove(int a,...){(void)a;unexpected("choose move packet");}
static void BtlController_EmitChooseItem(int a,...){(void)a;unexpected("choose item");}
static void BtlController_EmitChoosePokemon(int a,...){(void)a;unexpected("choose pokemon");}
static void BtlController_EmitEndBounceEffect(int a,...){(void)a;unexpected("end bounce packet");}
static void BtlController_EmitLinkStandbyMsg(int a,...){(void)a;unexpected("link standby");}
static u8 IsMonDisobedient(void){unexpected("obedience outside admitted prefix");return 0;}
static void PressurePPLose(u8 a,u8 b,u16 m){(void)a;(void)b;(void)m;unexpected("Coat/Snatch PP adapter");}
static s32 CalculateBaseDamage(void *a,...){(void)a;unexpected("confusion damage");return 0;}
static u8 CountTrailingZeroBits(u32 x){(void)x;unexpected("infatuation");return 0;}
static u8 ItemBattleEffects(u8 a,u8 b,bool8 c){(void)a;(void)b;(void)c;unexpected("other moveend item phases");return 0;}
static void BtlController_EmitSpriteInvisibility(u8 a,bool8 b){(void)a;(void)b;unexpected("moveend sprite phase");}
static bool8 WasUnableToUseMove(u8 a){(void)a;unexpected("moveend visibility");return 0;}
static void MoveValuesCleanUp(void){unexpected("spread replay");}
'''
# Native enums, macro bodies, tables remain verbatim. Only selected original
# enum blocks are included, rather than assigning replacement numeric IDs.
enums=[]
for path,marker in [('src/battle_main.c','STATE_BEFORE_ACTION_CHOSEN'),('src/battle_util.c','CANCELLER_FLAGS')]:
 raw=(REF/path).read_text();enums.append(next(m[0] for m in re.finditer(r'enum(?:\s+\w+)?\s*\{.*?\};',raw,re.S) if marker in m[0]))
existing=set(re.findall(r'(?m)^#define\s+(\w+)',base));defs=ns['defs'];need=[]
def require(name):
 if name in existing or name not in defs:return
 existing.add(name)
 for dep in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',defs[name].split(None,2)[2]):require(dep)
 need.append(defs[name])
# Source parser creates an audit of exact original healing/metronome prefixes.
script=(REF/'data/battle_scripts_1.s').read_text();labels=['BattleScript_EffectMetronome','BattleScript_EffectMeanLook','BattleScript_EffectMorningSun','BattleScript_EffectSynthesis','BattleScript_EffectMoonlight','BattleScript_EffectRest','BattleScript_EffectSwallow','BattleScript_EffectStockpile','BattleScript_EffectHealBell','BattleScript_EffectWish','BattleScript_EffectIngrain','BattleScript_AlreadyAtFullHp','BattleScript_ButItFailed']
script_blocks=[]
for label in labels:
 m=re.search(r'(?m)^'+label+r'::?\n',script)
 if m:
  end=re.search(r'(?m)^\S[^\n]*::?\n',script[m.end():]);end=m.end()+end.start() if end else len(script);body=script[m.start():end]
  script_blocks.append(dict(label=label,start_line=script.count('\n',0,m.start())+1,sha256=sha(body),source=body))
(OUT/'script-prefixes.json').write_text(json.dumps(script_blocks,indent=2)+'\n')
# The harness calls native commands at explicit command/context boundaries;
# it is not an assembler, full script VM, or a fake full turn.
cases=r'''
static const char *script_name(const u8*p){
 if(p==fail_script)return "fail-pointer";
 if(p==BattleScript_MoveUsedIsAsleep)return "asleep";
 if(p==BattleScript_MoveUsedIsTaunted)return "taunted";
 if(p==BattleScript_NoPPForMove)return "no-pp";
 if(p==BattleScript_TookAttack)return "lightning-rod-announcement";
 if(p==BattleScript_SoundproofProtected)return "soundproof";
 return "advance-or-other";
}
static void setup(u16 move,u8 actor){
 reset(4,actor,0x12345678);gBattlerAttacker=actor;gBattlerTarget=actor;gActiveBattler=actor;
 gCurrentMove=gChosenMove=move;gCurrMovePos=gChosenMovePos=2;gBattleMons[actor].moves[0]=gBattleMons[actor].moves[2]=move;
 gBattleMons[actor].pp[0]=9;gBattleMons[actor].pp[1]=11;gBattleMons[actor].pp[2]=7;
 gBattleStruct->chosenMovePositions[actor]=2;gChosenMoveByBattler[actor]=move;
 memset(gBattleCommunication,0,sizeof(gBattleCommunication));memset(&gBattleScripting,0,sizeof(gBattleScripting));memset(gBattlerControllerFuncs,0,sizeof(gBattlerControllerFuncs));memset(gMoveSelectionCursor,0,sizeof(gMoveSelectionCursor));memset(gLastMoves,0,sizeof(gLastMoves));memset(gLastPrintedMoves,0,sizeof(gLastPrintedMoves));memset(gLastResultingMoves,0,sizeof(gLastResultingMoves));memset(gStatuses3,0,sizeof(gStatuses3));memset(gBattleBufferA,0,sizeof(gBattleBufferA));memset(gBattleBufferB,0,sizeof(gBattleBufferB));memset(gPlayerParty,0,sizeof(gPlayerParty));memset(gEnemyParty,0,sizeof(gEnemyParty));memset(&stack_storage,0,sizeof(stack_storage));memset(&gWishFutureKnock,0,sizeof(gWishFutureKnock));
 for(u8 i=0;i<4;i++){gBattleMons[i].maxHP=601;gBattleMons[i].hp=100;gBattlerPartyIndexes[i]=i>>1;gBattleMons[i].type1=gBattleMons[i].type2=TYPE_NORMAL;}
 gBattleMoveDamage=123456;gBattleWeather=0;gBattleControllerExecFlags=0;gHitMarker=HITMARKER_OBEYS;gBattleOutcome=0;gLastUsedAbility=0;ability_calls=0;gMoveResultFlags=0;gBattleScripting.animTurn=0;
}
static void emitrow(const char*name,const char*stage,u8 actor){
 printf("{\"case\":\"%s\",\"stage\":\"%s\",\"actor\":%u,\"current\":%u,\"chosen\":%u,\"current_slot\":%u,\"chosen_slot\":%u,\"selection_slot\":%u,\"target\":%u,\"hp\":%u,\"max_hp\":%u,\"raw_damage\":%d,\"status1\":%u,\"weather\":%u,\"ability_calls\":%u,\"last_ability\":%u,\"pp\":[%u,%u,%u,%u],\"stock\":%u,\"anim_turn\":%u,\"script\":\"%s\",\"multistring\":%u,\"move_result\":%u,\"hit_marker\":%u,\"random_values\":[",name,stage,actor,gCurrentMove,gChosenMove,gCurrMovePos,gChosenMovePos,gBattleStruct->chosenMovePositions[actor],gBattlerTarget,gBattleMons[actor].hp,gBattleMons[actor].maxHP,gBattleMoveDamage,gBattleMons[actor].status1,gBattleWeather,ability_calls,gLastUsedAbility,gBattleMons[actor].pp[0],gBattleMons[actor].pp[1],gBattleMons[actor].pp[2],gBattleMons[actor].pp[3],gDisableStructs[actor].stockpileCounter,gBattleScripting.animTurn,script_name(gBattlescriptCurrInstr),gBattleCommunication[MULTISTRING_CHOOSER],gMoveResultFlags,gHitMarker);
 for(unsigned i=0;i<random_count;i++)printf("%s%u",i?",":"",random_values[i]);
 printf("],\"rng_after\":%u,\"last_printed\":%u,\"last_move\":%u,\"last_resulting\":%u,\"controller_bytes\":[%u,%u,%u,%u],\"party_mask\":%u,\"book_slot2\":%u,\"wish_counter\":%u,\"rooted\":%u,\"redirected\":[%u,%u,%u,%u]}\n",gRngValue,gLastPrintedMoves[actor],gLastMoves[actor],gLastResultingMoves[actor],gBattleBufferB[actor][0],gBattleBufferB[actor][1],gBattleBufferB[actor][2],gBattleBufferB[actor][3],gBattleBufferA[actor][2],gBattleMons[actor].moves[2],gWishFutureKnock.wishCounter[actor],(gStatuses3[actor]&STATUS3_ROOTED)!=0,gSpecialStatuses[0].lightningRodRedirected,gSpecialStatuses[1].lightningRodRedirected,gSpecialStatuses[2].lightningRodRedirected,gSpecialStatuses[3].lightningRodRedirected);
}
static void original_pp(void){gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_ppreduce();gBattleControllerExecFlags=0;}
static void native_last_only(void){gBattleScripting.moveendState=MOVEEND_UPDATE_LAST_MOVES;selection_script[1]=1;selection_script[2]=0;gBattlescriptCurrInstr=selection_script;Cmd_moveend();}
static void select_physical(u8 actor,u16 move,u8 target,u8 physical_slot){
 gActiveBattler=actor;gMoveSelectionCursor[actor]=0;gNumberOfMovesToChoose=3;gMain.newKeys=physical_slot==2?DPAD_DOWN:0;
 struct ChooseMoveStruct *info=(struct ChooseMoveStruct*)&gBattleBufferA[actor][4];
 for(u8 i=0;i<4;i++){info->moves[i]=gBattleMons[actor].moves[i];info->currentPp[i]=gBattleMons[actor].pp[i];}info->monType1=info->monType2=TYPE_NORMAL;
 gBattleBufferA[actor][1]=1;HandleInputChooseMove();
 gMain.newKeys=A_BUTTON;HandleInputChooseMove();
 if(gBattlerControllerFuncs[actor]==HandleInputChooseTarget){
  for(unsigned i=0;i<5&&gMultiUsePlayerCursor!=target;i++){gMain.newKeys=DPAD_RIGHT;HandleInputChooseTarget();}
  gMain.newKeys=A_BUTTON;HandleInputChooseTarget();
 }
 for(u8 i=0;i<4;i++){gBattleCommunication[i]=STATE_WAIT_ACTION_CONFIRMED;gChosenActionByBattler[i]=B_ACTION_USE_MOVE;}
 gBattleCommunication[actor]=STATE_WAIT_ACTION_CASE_CHOSEN;gBattleControllerExecFlags=0;
 HandleTurnActionSelectionState();
 gCurrentTurnActionNumber=actor;HandleAction_UseMove();(void)move;
}
int main(void){char name[160];
 for(u8 a=0;a<=2;a+=2){for(unsigned m=0;m<2;m++){u16 move=m?MOVE_SWORDS_DANCE:MOVE_MEAN_LOOK;setup(move,a);select_physical(a,move,3,2);snprintf(name,sizeof(name),"physical-later-duplicate-actor%u-%s",a,m?"swords-dance":"mean-look");emitrow(name,"controller-action-entry",a);original_pp();emitrow(name,"after-original-ppreduce",a);}}
 const u16 healMoves[]={MOVE_MORNING_SUN,MOVE_SYNTHESIS,MOVE_MOONLIGHT};const u16 weather[]={0,B_WEATHER_SUN,B_WEATHER_RAIN,B_WEATHER_SANDSTORM,B_WEATHER_HAIL};
 for(unsigned m=0;m<3;m++)for(unsigned w=0;w<5;w++)for(unsigned suppress=0;suppress<9;suppress++){
  setup(healMoves[m],0);gBattleWeather=weather[w];if(suppress){u8 a=(suppress-1)%4;gBattleMons[a].ability=suppress<=4?ABILITY_CLOUD_NINE:ABILITY_AIR_LOCK;}
  original_pp();gBattlerTarget=3;gBattlescriptCurrInstr=selection_script;Cmd_recoverbasedonsunlight();snprintf(name,sizeof(name),"weather-move%u-weather%u-suppress%u",healMoves[m],weather[w],suppress);emitrow(name,"native-command-after-pp",0);
 }
 const u16 maxes[]={601,601,3,60000};const u16 hps[]={601,600,1,1};
 for(unsigned i=0;i<4;i++){setup(MOVE_SYNTHESIS,0);gBattleWeather=B_WEATHER_SUN;gBattleMons[0].hp=hps[i];gBattleMons[0].maxHP=maxes[i];original_pp();gBattlerTarget=3;gBattlescriptCurrInstr=selection_script;Cmd_recoverbasedonsunlight();snprintf(name,sizeof(name),"weather-full-near-tiny-wide-%u",i);emitrow(name,"native-command-after-pp",0);}
 for(unsigned poison=0;poison<2;poison++)for(unsigned full=0;full<2;full++){setup(MOVE_REST,0);gBattleMons[0].status1=poison?STATUS1_POISON:0;gBattleMons[0].hp=full?601:100;original_pp();gBattlescriptCurrInstr=selection_script;Cmd_trysetrest();snprintf(name,sizeof(name),"rest-poison%u-full%u",poison,full);emitrow(name,"native-rest-command",0);}
 for(unsigned s=0;s<4;s++)for(unsigned full=0;full<2;full++){setup(MOVE_SWALLOW,0);gDisableStructs[0].stockpileCounter=s;gBattleMons[0].hp=full?601:100;original_pp();gBattlerTarget=3;gBattlescriptCurrInstr=selection_script;Cmd_stockpiletohpheal();snprintf(name,sizeof(name),"swallow-stock%u-full%u",s,full);emitrow(name,"native-swallow-command",0);}
 setup(MOVE_STOCKPILE,0);for(unsigned i=0;i<4;i++){original_pp();gBattlescriptCurrInstr=selection_script;Cmd_stockpile();snprintf(name,sizeof(name),"stockpile-natural-command-%u",i+1);emitrow(name,"native-stockpile-command",0);}
 for(unsigned a=0;a<4;a++)for(unsigned ability=0;ability<3;ability++)for(unsigned full=0;full<2;full++){
  setup(MOVE_REST,0);gBattleMons[0].hp=full?601:100;gBattleMons[a].status2=STATUS2_UPROAR;if(ability)gBattleMons[0].ability=ability==1?ABILITY_SOUNDPROOF:ABILITY_INSOMNIA;original_pp();gBattlescriptCurrInstr=selection_script;Cmd_jumpifcantmakeasleep();if(gBattlescriptCurrInstr!=fail_script){gBattlescriptCurrInstr=selection_script;Cmd_trysetrest();}snprintf(name,sizeof(name),"rest-uproar-at%u-ownability%u-full%u",a,ability,full);emitrow(name,"native-rest-gate-plus-command",0);
 }
 for(unsigned block=0;block<3;block++){setup(MOVE_SYNTHESIS,0);gBattleWeather=B_WEATHER_SUN;if(block==0)gBattleMons[0].status1=STATUS1_SLEEP_TURN(3);if(block==1)gDisableStructs[0].tauntTimer=2;if(block==2)gBattleMons[0].pp[2]=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();snprintf(name,sizeof(name),"native-canceller-heal-block-%u",block);emitrow(name,"before-any-pp-command",0);}
 for(unsigned b=0;b<2;b++){setup(b?MOVE_AROMATHERAPY:MOVE_HEAL_BELL,0);gBattleMons[0].ability=ABILITY_SOUNDPROOF;gBattleMons[0].status1=STATUS1_POISON;gPlayerParty[0].species=SPECIES_WHISMUR;gPlayerParty[1].species=SPECIES_WHISMUR;gPlayerParty[2].species=SPECIES_PIKACHU;gBattlerPartyIndexes[0]=0;gBattlerPartyIndexes[2]=3;original_pp();gBattlescriptCurrInstr=selection_script;Cmd_healpartystatus();snprintf(name,sizeof(name),"party-heal-soundproof-%s",b?"aromatherapy":"bell");emitrow(name,"native-party-heal-command",0);}
 for(unsigned existing=0;existing<2;existing++){setup(MOVE_WISH,0);gWishFutureKnock.wishCounter[0]=existing?1:0;original_pp();selection_script[1]=0;gBattlescriptCurrInstr=selection_script;Cmd_trywish();snprintf(name,sizeof(name),"wish-existing-%u",existing);emitrow(name,"native-wish-command",0);setup(MOVE_INGRAIN,0);gStatuses3[0]=existing?STATUS3_ROOTED:0;original_pp();gBattlescriptCurrInstr=selection_script;Cmd_trysetroots();snprintf(name,sizeof(name),"ingrain-existing-%u",existing);emitrow(name,"native-ingrain-command",0);}
 const u16 called[]={MOVE_MEAN_LOOK,MOVE_SPLASH,MOVE_SYNTHESIS};
 for(unsigned i=0;i<3;i++){setup(called[i],0);gChosenMove=MOVE_METRONOME;gHitMarker|=HITMARKER_ATTACKSTRING_PRINTED;native_last_only();snprintf(name,sizeof(name),"moveend-meta-current-%u",called[i]);emitrow(name,"native-moveend-update-last-only",0);}

 // Source-proven prefix order, with only video/pause callbacks omitted.
 const u16 prefixCalled[]={MOVE_MEAN_LOOK,MOVE_SYNTHESIS,MOVE_REST,MOVE_SWALLOW,MOVE_THUNDERBOLT};
 const u32 prefixSeeds[]={1016,981,134,107,126};
 for(unsigned i=0;i<5;i++){
  setup(MOVE_METRONOME,0);gBattleMons[0].moves[1]=prefixCalled[i];select_physical(0,MOVE_METRONOME,1,2);gBattleMons[1].ability=gBattleMons[3].ability=ABILITY_PRESSURE;
  if(i==4)gBattleMons[1].ability=ABILITY_LIGHTNING_ROD;
  gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();Cmd_attackstring();
  gRngValue=prefixSeeds[i];random_count=target_calls=0;
  snprintf(name,sizeof(name),"prefix-meta-called-%u",prefixCalled[i]);emitrow(name,"metronome-prefix-before-chooser-no-setup-pp",0);
  Cmd_metronome();emitrow(name,"after-original-metronome-gettarget",0);
  Cmd_attackcanceler();emitrow(name,"after-original-called-attackcanceler",0);
  if(gBattlescriptCurrInstr==BattleScript_TookAttack){Cmd_return();Cmd_attackcanceler();emitrow(name,"after-original-lr-return-and-canceller",0);}
  if(i!=4){Cmd_attackstring();original_pp();emitrow(name,"called-original-prefix-after-pp",0);}
 }

 setup(MOVE_METRONOME,0);gBattleMons[0].moves[2]=MOVE_MEAN_LOOK;gBattleMons[0].pp[0]=10;gBattleMons[3].ability=ABILITY_PRESSURE;select_physical(0,MOVE_METRONOME,1,0);gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();Cmd_attackstring();gRngValue=1363;random_count=target_calls=0;emitrow("prefix-meta-pressure-initial1-none-final3-pressure","before-chooser-no-setup-pp",0);Cmd_metronome();Cmd_attackcanceler();Cmd_attackstring();original_pp();emitrow("prefix-meta-pressure-initial1-none-final3-pressure","after-called-original-ppreduce",0);
 // Complete moveend command executes native mode1 at its real last-history
 // boundary; a complete original Sketch command consumes that native history.
 setup(MOVE_MEAN_LOOK,0);gChosenMove=MOVE_METRONOME;gHitMarker|=HITMARKER_ATTACKSTRING_PRINTED;native_last_only();
 gBattlerAttacker=1;gBattlerTarget=0;gCurrMovePos=2;gCurrentMove=gChosenMove=MOVE_SKETCH;gBattleMons[1].moves[0]=MOVE_GROWL;gBattleMons[1].moves[1]=MOVE_RECOVER;gBattleMons[1].moves[2]=MOVE_SKETCH;gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_copymovepermanently();emitrow("sketch-consumes-original-meta-lastprinted","native-sketch-command",1);
 for(unsigned which=0;which<2;which++){setup(MOVE_REST,0);gBattleMons[0].ability=which?ABILITY_VITAL_SPIRIT:ABILITY_INSOMNIA;gBattleMons[0].hp=601;original_pp();gBattlescriptCurrInstr=selection_script;Cmd_jumpifcantmakeasleep();snprintf(name,sizeof(name),"rest-ability-prior-full-%u",which);emitrow(name,"native-rest-gate",0);}
 setup(MOVE_REST,0);gChosenMove=MOVE_SLEEP_TALK;gBattleMons[0].status1=STATUS1_SLEEP_TURN(2);gHitMarker|=HITMARKER_NO_PPDEDUCT;original_pp();selection_script[1]=BS_ATTACKER;u32 sleepMask=STATUS1_SLEEP;memcpy(selection_script+2,&sleepMask,4);gBattlescriptCurrInstr=selection_script;Cmd_jumpifstatus();emitrow("sleep-talk-called-rest-already-asleep","native-rest-status-gate-no-second-pp",0);
 for(unsigned special=0;special<3;special++){setup(MOVE_SYNTHESIS,0);gBattleWeather=special==0?B_WEATHER_RAIN:B_WEATHER_SUN;gBattleMons[0].maxHP=special==0?3:601;gBattleMons[0].hp=1;if(special){gBattleMons[3].ability=ABILITY_CLOUD_NINE;gBattleMons[3].hp=special==1?0:1;if(special==2)gAbsentBattlerFlags|=gBitTable[3];}original_pp();gBattlescriptCurrInstr=selection_script;Cmd_recoverbasedonsunlight();snprintf(name,sizeof(name),"weather-min1-dead-or-absent-suppress-%u",special);emitrow(name,"native-weather-command",0);}
 for(unsigned ppCase=0;ppCase<3;ppCase++){setup(MOVE_MEAN_LOOK,0);gBattlerTarget=1;gBattleMons[1].ability=ABILITY_PRESSURE;if(ppCase==0)gBattleMons[0].pp[2]=1;if(ppCase==1)gHitMarker|=HITMARKER_NO_PPDEDUCT;if(ppCase==2)gHitMarker|=HITMARKER_NO_ATTACKSTRING;original_pp();snprintf(name,sizeof(name),"pp-saturation-or-replay-%u",ppCase);emitrow(name,"native-pp-command",0);}

 for(unsigned control=0;control<3;control++){setup(MOVE_SYNTHESIS,0);gBattleMons[0].ability=ABILITY_STATIC;gLastUsedAbility=ABILITY_SOUNDPROOF;gBattleWeather=control==0?0:B_WEATHER_SUN;if(control==2)gBattleMons[0].hp=601;gBattlescriptCurrInstr=selection_script;Cmd_recoverbasedonsunlight();snprintf(name,sizeof(name),"weather-last-used-ability-control-%u",control);emitrow(name,"native-weather-no-pp-register-control",0);}
 return 0;
}
'''
alltext='\n'.join(functions)+globals+ability+targetids+sounds+prototypes+scripts+cases
for token in re.findall(r'\b[A-Z_][A-Z_0-9]*\b',alltext):require(token)
for path in sorted((REF/'include').rglob('*.h')):
 for m in re.finditer(r'enum(?:\s+\w+)?\s*\{.*?\};',path.read_text(),re.S):
  if 'LINK_STANDBY_MSG_STOP_BOUNCE' in m[0]:enums.append(m[0])
headers='\n'.join(need)+'\n'+'\n'.join(enums)+'\n'
# The ability helper needs host party fields/prototypes before its definition;
# all other new globals precede original definitions without changing bodies.
point=base.index('static u8 gLastUsedAbility;')
base=base[:point]+headers+globals+prototypes+scripts+targetids+'\n'+sounds+'\n'+base[point:]
# Functions and prototype references above require these declarations before
# the inserted host helpers, even though old core defines them later.
point=base.index('static s32 gBattleMoveDamage;')
base=base[:point]+'static u32 gBattleControllerExecFlags;\nstatic u8 gLastUsedAbility;\nstatic const u32 gBitTable[4];\nu8 GetBattlerSide(u8);u8 GetBattlerPosition(u8);u8 GetBattlerAtPosition(u8);\n'+base[point:]
code=base+'\n'+'\n'.join(functions)+cases
(OUT/'command_prefix.c').write_text(code)
subprocess.run(['cc','-std=gnu11','-O2','-Wall','-Wextra',str(OUT/'command_prefix.c'),'-o',str(OUT/'command_prefix')],check=True)
trace=subprocess.check_output([str(OUT/'command_prefix')]);(OUT/'command-prefix.trace.jsonl').write_bytes(trace)
print(json.dumps({'rows':len(trace.splitlines()),'c_sha256':sha(code),'trace_sha256':sha(trace)},indent=2))
