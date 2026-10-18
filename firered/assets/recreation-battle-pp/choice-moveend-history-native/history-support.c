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
