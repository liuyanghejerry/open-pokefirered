/* Host orchestration and readonly snapshots. Original Cmd_moveend is unchanged. */
#include "history-support.c"
static void probe(const char *name){
 snapshot(name);printf(",\"choice_%s\":",name);arr16(gBattleStruct->choicedMove);
 printf(",\"held_items_%s\":[%u,%u,%u,%u],\"exec_%s\":%u,\"sprite_packets_%s\":[[%u,%u,%u,%u],[%u,%u,%u,%u],[%u,%u,%u,%u],[%u,%u,%u,%u]]",name,gBattleMons[0].item,gBattleMons[1].item,gBattleMons[2].item,gBattleMons[3].item,name,gBattleControllerExecFlags,name,gBattleBufferA[0][0],gBattleBufferA[0][1],gBattleBufferA[0][2],gBattleBufferA[0][3],gBattleBufferA[1][0],gBattleBufferA[1][1],gBattleBufferA[1][2],gBattleBufferA[1][3],gBattleBufferA[2][0],gBattleBufferA[2][1],gBattleBufferA[2][2],gBattleBufferA[2][3],gBattleBufferA[3][0],gBattleBufferA[3][1],gBattleBufferA[3][2],gBattleBufferA[3][3]);
}
static void combo(const char *name,const char *qualifier,u8 scheduled){
 printf("{\"case\":\"%s\",\"qualifier\":\"%s\",\"scheduled_actor\":%u,",name,qualifier,scheduled);
 gBattleScripting.moveendState=MOVEEND_CHOICE_MOVE;selection_script[1]=2;selection_script[2]=MOVEEND_MIRROR_MOVE;gBattlescriptCurrInstr=selection_script;gBattleControllerExecFlags=0;
 probe("before_choice");printf(",");unsigned calls=0;
 while(gBattleScripting.moveendState!=MOVEEND_COUNT){
  assert(gBattleControllerExecFlags==0);assert(calls<5);Cmd_moveend();
  char stage[40];snprintf(stage,sizeof stage,"native_return_%u",calls);probe(stage);printf(",");
  u32 mask=gBattleControllerExecFlags;
  printf("\"host_ack_mask_%u\":%u,",calls,mask);
  /* Explicit host completion of only the emitted sprite visibility packet.
     This is not a complete GBA sprite/controller rendering implementation. */
  if(mask){assert((mask&(mask-1))==0);u8 id=0;while(!(mask&(1u<<id)))id++;assert(gBattleBufferA[id][0]==CONTROLLER_SPRITEINVISIBILITY);gBattleControllerExecFlags&=~mask;}
  calls++;
 }
 assert(gBattlescriptCurrInstr==selection_script+3);probe("after_update_last");printf(",");HandleAction_ActionFinished();probe("after_action_finished");printf(",\"native_command_calls\":%u}\n",calls);
}
static void arm_interceptor(bool8 snatch){
 gBattlerAttacker=1;gBattlerTarget=0;gCurrentMove=gChosenMove=snatch?MOVE_SNATCH:MOVE_MAGIC_COAT;gCurrMovePos=gChosenMovePos=0;
 gBattleMons[1].moves[0]=gCurrentMove;gBattleMons[1].pp[0]=10;gCurrentTurnActionNumber=0;gBattlescriptCurrInstr=selection_script;
 if(snatch)Cmd_trysetsnatch();else Cmd_trysetmagiccoat();
}
static void intercepted(u16 current,u16 chosen,bool8 snatch,bool8 called){
 bool8 self=(current==MOVE_SWORDS_DANCE);history_setup(chosen,0,self?0:1);arm_interceptor(snatch);
 gBattlerAttacker=gActiveBattler=0;gBattlerTarget=self?0:(snatch?3:1);gCurrentMove=gChosenMove=chosen;gCurrMovePos=gChosenMovePos=2;gBattleMons[0].moves[2]=chosen;gBattleMons[0].pp[2]=10;gBattleStruct->chosenMovePositions[0]=2;gBattleStruct->atkCancellerTracker=0;gHitMarker=HITMARKER_OBEYS;gBattleControllerExecFlags=0;
 if(called){
  gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;gRngValue=snatch?266:318;random_count=target_calls=0;Cmd_metronome();assert(gCurrentMove==current);
 }
 gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();assert(gBattlescriptCurrInstr==(snatch?BattleScript_SnatchedMove:BattleScript_MagicCoatBounce));
 gBattleControllerExecFlags=0;gBattlescriptCurrInstr=selection_script;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();
 if(snatch){gBattlescriptCurrInstr=selection_script;Cmd_snatchsetbattlers();marker_or();gBattlescriptCurrInstr=selection_script;Cmd_swapattackerwithtarget();}
 else{marker_or();selection_script[1]=BS_ATTACKER;selection_script[2]=VARIOUS_SET_MAGIC_COAT_TARGET;gBattlescriptCurrInstr=selection_script;Cmd_various();}
 gBattlescriptCurrInstr=selection_script;Cmd_return();Cmd_attackcanceler();gBattleControllerExecFlags=0;Cmd_attackstring();gBattleControllerExecFlags=0;original_pp();
 if(self){SET_STATCHANGER(STAT_ATK,2,FALSE);selection_script[1]=MOVE_EFFECT_AFFECTS_USER|STAT_CHANGE_ALLOW_PTR;gBattlescriptCurrInstr=selection_script;Cmd_statbuffchange();}
 /* Every remaining command fixture starts here, before original Choice. Held
    item and Choice inputs are admitted at this boundary, not a whole-turn claim. */
 for(u8 i=0;i<4;i++){gBattleMons[i].item=ITEM_NONE;gBattleStruct->choicedMove[i]=MOVE_NONE;}
 gBattleMons[1].moves[1]=chosen;
}
int main(void){
 for(u8 mode=0;mode<6;mode++){
  intercepted(MOVE_PSYCH_UP,MOVE_PSYCH_UP,TRUE,FALSE);
  gBattleMons[1].item=ITEM_CHOICE_BAND;
  const char *name="selected-psych-up-snatch-thief-band-knows";
  const char *q="legal original PsychUp selected-target/Snatch metadata; original native role handoff ran; admitted item/Choice/effect-result boundary";
  if(mode==1){gBattleMons[1].item=ITEM_NONE;gBattleMons[0].item=ITEM_CHOICE_BAND;name="selected-psych-up-snatch-caller-band-only";}
  if(mode==2){gBattleMons[1].item=ITEM_NONE;name="selected-psych-up-snatch-no-band";}
  if(mode==3){gBattleMons[1].moves[1]=MOVE_TACKLE;name="selected-psych-up-snatch-thief-band-not-knows";}
  if(mode==4){gMoveResultFlags=MOVE_RESULT_FAILED;name="selected-psych-up-snatch-thief-band-failed";}
  if(mode==5){gHitMarker&=~HITMARKER_OBEYS;name="selected-psych-up-snatch-thief-band-not-obeying";}
  assert(gBattlerAttacker==1&&gBattlerTarget==0&&(gHitMarker&HITMARKER_SWAP_ATTACKER_TARGET));combo(name,q,0);
 }
 intercepted(MOVE_SWORDS_DANCE,MOVE_SWORDS_DANCE,TRUE,FALSE);gBattleMons[1].item=ITEM_CHOICE_BAND;combo("selected-self-swords-dance-snatch-thief-band","original selected self-target Snatch role handoff and stat effect; item/Choice boundary admitted",0);
 intercepted(MOVE_SWORDS_DANCE,MOVE_METRONOME,TRUE,TRUE);gBattleMons[1].item=ITEM_CHOICE_BAND;combo("called-self-swords-dance-snatch-thief-band","original Metronome chooses current14/chosen118; thief knows chosen; item/Choice boundary admitted",0);
 intercepted(MOVE_THUNDER_WAVE,MOVE_THUNDER_WAVE,FALSE,FALSE);gBattleMons[1].item=ITEM_CHOICE_BAND;combo("selected-thunder-wave-coat-reflector-band","original Coat role commands; paralysis effect result admitted; no Swap restoration",0);
 intercepted(MOVE_THUNDER_WAVE,MOVE_METRONOME,FALSE,TRUE);gBattleMons[1].item=ITEM_CHOICE_BAND;combo("called-thunder-wave-coat-reflector-band","original Metronome current86/chosen118 and Coat role commands; effect result admitted",0);
 for(u8 failed=0;failed<2;failed++){
  history_setup(MOVE_BATON_PASS,2,2);gBattleMons[2].item=ITEM_CHOICE_BAND;gMoveResultFlags=failed?MOVE_RESULT_FAILED:0;
  combo(failed?"ordinary-baton-pass-band-failed":"ordinary-baton-pass-band-success","admitted BatonPass command boundary without executing switch; original Choice FAILED exception and original history BatonPass gate",2);
 }
 return 0;
}
