/* Host driver only. Original command bodies are in oracle.c, unchanged. */
static void history_seed(void){
 const u16 landed[4]={MOVE_AERIAL_ACE,MOVE_SAND_ATTACK,MOVE_PSYBEAM,MOVE_TACKLE};
 const u16 types[4]={TYPE_FLYING,TYPE_GROUND,TYPE_PSYCHIC,TYPE_NORMAL};
 const u8 by[4]={1,3,0,2};
 memcpy(gLastLandedMoves,landed,sizeof landed);memcpy(gLastHitByType,types,sizeof types);memcpy(gLastHitBy,by,sizeof by);
 for(unsigned i=0;i<4;i++){gActionsByTurnOrder[i]=(u8)i;for(unsigned j=0;j<8;j++)gBattleMons[i].statStages[j]=6;}
 gCurrentTurnActionNumber=0;gCurrentActionFuncId=255;gDynamicBasePower=123;
 gBattleScripting.animTargetsHit=2;gBattleScripting.multihitMoveEffect=3;
 memset(gSpecialStatuses,0xA5,sizeof gSpecialStatuses);
 /* Special-status command prerequisites use explicit declared neutral fields. */
 memset(gSpecialStatuses,0,sizeof gSpecialStatuses);
}
static void history_setup(u16 move,u8 actor,u8 target){setup(move,actor);history_seed();gBattlerTarget=target;gHitMarker=HITMARKER_OBEYS|HITMARKER_ATTACKSTRING_PRINTED;}
static void arr16(const u16 *p){printf("[%u,%u,%u,%u]",p[0],p[1],p[2],p[3]);}
static void arr8(const u8 *p){printf("[%u,%u,%u,%u]",p[0],p[1],p[2],p[3]);}
static void snapshot(const char *key){
 printf("\"%s\":{\"attacker\":%u,\"target\":%u,\"active\":%u,\"current\":%u,\"chosen\":%u,\"physical_slot\":%u,\"chosen_slot\":%u,\"flags\":%u,\"marker\":%u,\"absent\":%u,\"struct_absent\":%u,\"dynamic_type\":%u,\"last_landed\":",key,gBattlerAttacker,gBattlerTarget,gActiveBattler,gCurrentMove,gChosenMove,gCurrMovePos,gChosenMovePos,gMoveResultFlags,gHitMarker,gAbsentBattlerFlags,gBattleStruct->absentBattlerFlags,gBattleStruct->dynamicMoveType);
 arr16(gLastLandedMoves);printf(",\"last_hit_by_type\":");arr16(gLastHitByType);printf(",\"last_hit_by\":");arr8(gLastHitBy);
 printf(",\"last_moves\":");arr16(gLastMoves);printf(",\"last_resulting\":");arr16(gLastResultingMoves);printf(",\"last_printed\":");arr16(gLastPrintedMoves);
 printf(",\"hp\":[%u,%u,%u,%u],\"speed_stages\":[%u,%u,%u,%u],\"accuracy_stages\":[%u,%u,%u,%u],\"actor_status1\":%u,\"moveend_state\":%u,\"turn_action\":%u,\"action_func\":%u,\"stack_size\":%u,\"rng_state\":%u,\"rng_calls\":%u,\"random_values\":[",gBattleMons[0].hp,gBattleMons[1].hp,gBattleMons[2].hp,gBattleMons[3].hp,gBattleMons[0].statStages[STAT_SPEED],gBattleMons[1].statStages[STAT_SPEED],gBattleMons[2].statStages[STAT_SPEED],gBattleMons[3].statStages[STAT_SPEED],gBattleMons[0].statStages[STAT_ACC],gBattleMons[1].statStages[STAT_ACC],gBattleMons[2].statStages[STAT_ACC],gBattleMons[3].statStages[STAT_ACC],gBattleMons[gBattlerAttacker].status1,gBattleScripting.moveendState,gCurrentTurnActionNumber,gCurrentActionFuncId,stack_storage.size,gRngValue,random_count);
 for(unsigned i=0;i<random_count;i++)printf("%s%u",i?",":"",random_values[i]);
 printf("],\"script\":\"%s\",\"pp_slot2\":[%u,%u,%u,%u]}",script_name(gBattlescriptCurrInstr),gBattleMons[0].pp[2],gBattleMons[1].pp[2],gBattleMons[2].pp[2],gBattleMons[3].pp[2]);
}
static void begin_case(const char *name,const char *route,const char *qualifier,u8 scheduled){
 printf("{\"case\":\"%s\",\"route\":\"%s\",\"qualifier\":\"%s\",\"scheduled_actor\":%u,",name,route,qualifier,scheduled);snapshot("before");printf(",");
}
static void finish_case(void){
 snapshot("before_moveend");printf(",");native_last_only();snapshot("after_moveend");printf(",");
 HandleAction_ActionFinished();snapshot("after_action_finished");printf("}\n");
}
static void literal_prefix(void){gBattleStruct->atkCancellerTracker=0;gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();if(gBattlescriptCurrInstr==BattleScript_MoveUsedIsAsleep)return;gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();}
static void literal_speed_change(void){SET_STATCHANGER(STAT_SPEED,2,FALSE);selection_script[1]=MOVE_EFFECT_AFFECTS_USER|STAT_CHANGE_ALLOW_PTR;gBattlescriptCurrInstr=selection_script;Cmd_statbuffchange();}
static void local_action(u16 move,u8 actor,u8 target){
 gBattlerAttacker=gActiveBattler=actor;gBattlerTarget=target;gCurrentMove=gChosenMove=move;gCurrMovePos=gChosenMovePos=2;
 gBattleMons[actor].moves[2]=move;gBattleMons[actor].pp[2]=7;gChosenMoveByBattler[actor]=move;gBattleStruct->chosenMovePositions[actor]=2;
 gBattleStruct->atkCancellerTracker=0;gMoveResultFlags=0;gHitMarker=HITMARKER_OBEYS;gBattleScripting.moveendState=0;gBattleControllerExecFlags=0;
}
static void simple_matrix(void){
 char name[100];
 for(u8 actor=0;actor<4;actor++){
  history_setup(MOVE_AGILITY,actor,actor);snprintf(name,sizeof name,"self-agility-actor%u",actor);begin_case(name,"literal-prefix-statbuff-then-admitted-update","original AGILITY speed effect; movie/text omitted",actor);literal_prefix();literal_speed_change();finish_case();
  history_setup(MOVE_CONVERSION_2,actor,actor);snprintf(name,sizeof name,"self-conversion2-success-actor%u",actor);begin_case(name,"admitted-update-last-moves","successful Conversion2 flags admitted; type-selection effect is not executed here",actor);finish_case();
  for(u8 t=0;t<2;t++){
   u8 target=actor^(t?2:1);history_setup(MOVE_PSYBEAM,actor,target);snprintf(name,sizeof name,"nonself-psybeam-actor%u-target%u",actor,target);begin_case(name,"admitted-update-last-moves","ordinary or ally target; successful hit flags admitted",actor);finish_case();
  }
 }
 struct {const char *label;u8 flags;u32 marker;} flags[]={
  {"missed",MOVE_RESULT_MISSED,HITMARKER_OBEYS},
  {"failed",MOVE_RESULT_FAILED,HITMARKER_OBEYS},
  {"immune",MOVE_RESULT_DOESNT_AFFECT_FOE,HITMARKER_OBEYS},
  {"ghost-random-miss",MOVE_RESULT_MISSED|MOVE_RESULT_DOESNT_AFFECT_FOE,HITMARKER_OBEYS},
  {"not-obeying",0,0},
  {"unable-not-obeying",0,HITMARKER_UNABLE_TO_USE_MOVE},
  {"unable-but-obeying",0,HITMARKER_UNABLE_TO_USE_MOVE|HITMARKER_OBEYS},
  {"secondary-flags-only",MOVE_RESULT_SUPER_EFFECTIVE|MOVE_RESULT_NOT_VERY_EFFECTIVE,HITMARKER_OBEYS},
 };
 for(unsigned i=0;i<sizeof flags/sizeof*flags;i++){
  history_setup(MOVE_PSYBEAM,0,3);gMoveResultFlags=flags[i].flags;gHitMarker=flags[i].marker;gLastLandedMoves[3]=MOVE_NONE;gLastHitByType[3]=TYPE_NORMAL;gLastHitBy[3]=3;
  snprintf(name,sizeof name,"nonself-psybeam-%s-0-to-3",flags[i].label);begin_case(name,"admitted-update-last-moves","raw result and marker boundary; actor incoming AerialAce/Flying/source1; target bank initially none/Normal/source3",0);finish_case();
 }
 for(u8 kind=0;kind<6;kind++){
  history_setup(MOVE_AGILITY,0,0);
  switch(kind){case 0:gAbsentBattlerFlags=gBitTable[0];break;case 1:gBattleStruct->absentBattlerFlags=gBitTable[0];break;case 2:gAbsentBattlerFlags=gBattleStruct->absentBattlerFlags=gBitTable[0];break;case 3:gHitMarker|=HITMARKER_FAINTED(0);break;case 4:gBattleMons[0].hp=0;break;case 5:gHitMarker&=~HITMARKER_ATTACKSTRING_PRINTED;break;}
  const char *names[]={"global-absent","struct-absent","both-absent","fainted-marker","zero-hp-without-marker","no-attackstring-marker"};
  snprintf(name,sizeof name,"self-agility-%s",names[kind]);begin_case(name,"admitted-update-last-moves","declared command boundary; does not claim UseMove dispatch reaches this phase",0);finish_case();
 }
 history_setup(MOVE_PSYBEAM,0,3);gAbsentBattlerFlags=gBitTable[3];begin_case("target-absent-does-not-block-history","admitted-update-last-moves","outer absence gates test attacker only",0);finish_case();
 history_setup(MOVE_PSYBEAM,0,3);gHitMarker|=HITMARKER_FAINTED(3);begin_case("target-fainted-marker-suppresses-source-only","admitted-update-last-moves","target faint marker gates LastHitBy, not landed/type",0);finish_case();
 history_setup(MOVE_AGILITY,0,0);gChosenMove=MOVE_BATON_PASS;begin_case("original-chosen-baton-pass-blocks-history","admitted-update-last-moves","original chosen effect, not current effect, is the outer gate",0);finish_case();
 history_setup(MOVE_BATON_PASS,0,0);gChosenMove=MOVE_METRONOME;begin_case("called-current-baton-pass-not-outer-gate","admitted-update-last-moves","chosen Metronome plus current BatonPass admitted",0);finish_case();
 history_setup(MOVE_AGILITY,0,0);gChosenMove=MOVE_METRONOME;begin_case("called-current-agility-chosen-metronome","admitted-update-last-moves","landed=current; last selected=chosen",0);finish_case();
 history_setup(MOVE_AGILITY,0,0);gChosenMove=MOVE_UNAVAILABLE;begin_case("chosen-unavailable-keeps-type","admitted-update-last-moves","originallyUsedMove maps unavailable to none before effect access",0);finish_case();
 history_setup(MOVE_PSYBEAM,2,1);gBattleStruct->dynamicMoveType=0x80|TYPE_STEEL;begin_case("dynamic-type-mask-actor2-target1","admitted-update-last-moves","original GET_MOVE_TYPE masks nonzero dynamic type with 0x3f",2);finish_case();
 history_setup(MOVE_AGILITY,0,0);gLastHitByType[0]=0x100;gLastHitByType[1]=0x1234;gLastHitByType[2]=0xFFFF;gLastHitByType[3]=0;
 begin_case("raw-u16-type-bank-width-control","admitted-update-last-moves","diagnostic u16 sentinels, not legal elemental type IDs",0);finish_case();
}
static void real_failure_controls(void){
 history_setup(MOVE_AGILITY,0,0);gBattleMons[0].statStages[STAT_SPEED]=MAX_STAT_STAGE;
 begin_case("self-agility-native-capped-stat-failure","literal-prefix-statbuff-then-admitted-update","complete ChangeStatBuffs sets missed on capped speed; source still self",0);literal_prefix();literal_speed_change();finish_case();
 for(u8 self=0;self<2;self++){
  history_setup(self?MOVE_AGILITY:MOVE_PSYBEAM,0,self?0:3);gHitMarker=0;gBattleMons[0].status1=3;gLastLandedMoves[3]=MOVE_NONE;gLastHitByType[3]=TYPE_NORMAL;gLastHitBy[3]=3;
  begin_case(self?"self-agility-native-asleep":"nonself-psybeam-native-asleep-0-to-3","literal-canceller-then-admitted-update","original asleep script routes to MoveEnd; visual/statusprinter omitted; OBEYS initially clear",0);
  literal_prefix();assert(gBattlescriptCurrInstr==BattleScript_MoveUsedIsAsleep);assert(gHitMarker&HITMARKER_UNABLE_TO_USE_MOVE);snapshot("after_canceller");printf(",");finish_case();
 }
 history_setup(MOVE_PSYBEAM,0,3);gProtectStructs[3].protected=TRUE;gLastLandedMoves[3]=MOVE_NONE;gLastHitByType[3]=TYPE_NORMAL;gLastHitBy[3]=3;gMoveResultFlags=MOVE_RESULT_MISSED;
 begin_case("nonself-psybeam-protected-result-0-to-3","admitted-update-last-moves","Protect flag and original missed result admitted; no accuracy command execution claimed",0);finish_case();
}
static void late_status_chain(void){
 history_setup(MOVE_AGILITY,0,0);literal_prefix();literal_speed_change();native_last_only();HandleAction_ActionFinished();
 local_action(MOVE_SAND_ATTACK,3,0);
 begin_case("late-sand-attack-after-self-agility","literal-prefix-statbuff-then-admitted-update","earlier self AGILITY MoveEnd+AF actually ran; no complete scheduler/accuracy/movie claim",3);
 literal_prefix();SET_STATCHANGER(STAT_ACC,1,TRUE);selection_script[1]=STAT_CHANGE_ALLOW_PTR;gBattlescriptCurrInstr=selection_script;Cmd_statbuffchange();finish_case();
 /* Independent no-resets continuation: only per-action engine-initialized fields are declared. */
 local_action(MOVE_CONVERSION_2,0,0);
 begin_case("self-conversion2-after-late-sand-attack","admitted-update-last-moves","prior original SandAttack history is retained; Conversion2 effect success flags admitted",0);finish_case();
}
static void replay_cases(void){
 for(unsigned mode=0;mode<5;mode++){
  const bool8 snatch=(mode==2||mode==4);const char *label=snatch?"called-swords-dance-snatch-pressure":"called-thunder-wave-coat";
  if(mode==1)label="called-thunder-wave-coat-follow-me";if(mode==3)label="called-thunder-wave-coat-both-pressure";if(mode==4)label="called-swords-dance-snatch-both-pressure";
  history_setup(MOVE_METRONOME,0,0);gBattleMons[0].moves[0]=MOVE_METRONOME;gBattleMons[0].moves[2]=MOVE_MEAN_LOOK;gBattleMons[0].pp[0]=10;
  gBattleMons[1].moves[0]=snatch?MOVE_SNATCH:MOVE_MAGIC_COAT;gBattleMons[1].pp[0]=gBattleMoves[gBattleMons[1].moves[0]].pp;gBattleMons[1].ability=ABILITY_PRESSURE;if(mode>=3)gBattleMons[0].ability=ABILITY_PRESSURE;
  begin_case(label,"literal-native-caller-interception-replay-then-admitted-update","same complete original handoff commands as old 42-row identity attachment; movies and effect-specific bodies outside statbuff omitted",0);
  gBattlerAttacker=1;gBattlerTarget=0;gCurrentMove=gChosenMove=gBattleMons[1].moves[0];gCurrMovePos=gChosenMovePos=0;gCurrentTurnActionNumber=0;
  gBattleStruct->chosenMovePositions[1]=0;gBattleStruct->atkCancellerTracker=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();
  gBattlescriptCurrInstr=selection_script;if(snatch)Cmd_trysetsnatch();else Cmd_trysetmagiccoat();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();
  gBattlerAttacker=0;gBattlerTarget=1;gActiveBattler=0;gCurrentMove=gChosenMove=MOVE_METRONOME;gCurrMovePos=gChosenMovePos=0;gCurrentTurnActionNumber=1;
  gBattleStruct->chosenMovePositions[0]=0;gBattleStruct->atkCancellerTracker=0;gHitMarker=HITMARKER_OBEYS;gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;
  gRngValue=snatch?266:318;random_count=target_calls=0;Cmd_metronome();Cmd_attackcanceler();
  gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();
  if(snatch){gBattlescriptCurrInstr=selection_script;Cmd_snatchsetbattlers();marker_or();gBattlescriptCurrInstr=selection_script;Cmd_swapattackerwithtarget();}
  else{marker_or();if(mode==1){gSideTimers[0].followmeTimer=1;gSideTimers[0].followmeTarget=2;}selection_script[1]=BS_ATTACKER;selection_script[2]=VARIOUS_SET_MAGIC_COAT_TARGET;gBattlescriptCurrInstr=selection_script;Cmd_various();}
  gBattlescriptCurrInstr=selection_script;Cmd_return();Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();
  if(snatch){SET_STATCHANGER(STAT_ATK,2,FALSE);selection_script[1]=MOVE_EFFECT_AFFECTS_USER|STAT_CHANGE_ALLOW_PTR;gBattlescriptCurrInstr=selection_script;Cmd_statbuffchange();}
  finish_case();
 }
 /* Psych Up is the original table's selected-target, Snatch-affected move. */
 history_setup(MOVE_PSYCH_UP,0,3);gProtectStructs[1].stealMove=TRUE;
 begin_case("selected-psych-up-snatch-nonself-target","literal-canceller-snatch-replay-then-admitted-update","native table flags; Snatch arm admitted; PsychUp stage-copy effect omitted",0);
 gBattleStruct->atkCancellerTracker=0;gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();assert(gBattlescriptCurrInstr==BattleScript_SnatchedMove);
 gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();gBattlescriptCurrInstr=selection_script;Cmd_snatchsetbattlers();marker_or();gBattlescriptCurrInstr=selection_script;Cmd_swapattackerwithtarget();gBattlescriptCurrInstr=selection_script;Cmd_return();Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();finish_case();
}
int main(void){
 _Static_assert(sizeof(gLastLandedMoves[0])==2,"native u16 landed bank");_Static_assert(sizeof(gLastHitByType[0])==2,"native u16 type bank");_Static_assert(sizeof(gLastHitBy[0])==1,"native u8 source bank");
 simple_matrix();real_failure_controls();late_status_chain();replay_cases();return 0;
}
