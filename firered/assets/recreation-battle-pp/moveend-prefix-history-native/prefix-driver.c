/* Host admission/observations only; original command functions are unmodified. */
static void print16(const u16 *v){printf("[%u,%u,%u,%u]",v[0],v[1],v[2],v[3]);}
static void print8(const u8 *v){printf("[%u,%u,%u,%u]",v[0],v[1],v[2],v[3]);}
static const char *prefix_pc(void){
 if(gBattlescriptCurrInstr==fail_script)return "failure-pointer";
 if(gBattlescriptCurrInstr==BattleScript_MoveUsedIsAsleep)return "asleep-script";
 if(gBattlescriptCurrInstr==BattleScript_HitFromCritCalc)return "present-damage-script";
 if(gBattlescriptCurrInstr==BattleScript_AlreadyAtFullHp)return "full-hp-script";
 if(gBattlescriptCurrInstr==BattleScript_PresentHealTarget)return "present-heal-script";
 uintptr_t at=(uintptr_t)gBattlescriptCurrInstr,base=(uintptr_t)selection_script;
 if(at>=base && at<base+sizeof selection_script){static char pc[32];snprintf(pc,sizeof pc,"selection+%u",(unsigned)(at-base));return pc;}
 return "other-original-script";
}
static void snap(const char *key){
 printf("\"%s\":{\"actor\":%u,\"target\":%u,\"current\":%u,\"chosen\":%u,\"flags\":%u,\"marker\":%u,\"raw_damage\":%d,\"dynamic_power\":%u,\"miss_type\":%u,\"last_used_ability\":%u,\"ability_records\":%u,\"ability_calls\":%u,\"target_not_affected\":%u,\"rng_state\":%u,\"random_values\":[",key,gBattlerAttacker,gBattlerTarget,gCurrentMove,gChosenMove,gMoveResultFlags,gHitMarker,gBattleMoveDamage,gDynamicBasePower,gBattleCommunication[MISS_TYPE],gLastUsedAbility,ability_records,ability_calls,gProtectStructs[gBattlerAttacker].targetNotAffected,gRngValue);
 for(unsigned i=0;i<random_count;i++)printf("%s%u",i?",":"",random_values[i]);
 printf("],\"pc\":\"%s\",\"landed\":",prefix_pc());print16(gLastLandedMoves);printf(",\"hit_type\":");print16(gLastHitByType);printf(",\"source\":");print8(gLastHitBy);printf(",\"last\":");print16(gLastMoves);printf(",\"resulting\":");print16(gLastResultingMoves);printf(",\"printed\":");print16(gLastPrintedMoves);
 printf(",\"status1\":%u,\"action_number\":%u}",gBattleMons[gBattlerAttacker].status1,gCurrentTurnActionNumber);
}
static void admit(u16 move,u8 actor,u8 target,u32 seed){
 setup(move,actor);gBattlerTarget=target;gHitMarker=HITMARKER_OBEYS|HITMARKER_ATTACKSTRING_PRINTED;gRngValue=seed;gDynamicBasePower=0;
 for(u8 i=0;i<4;i++){gLastLandedMoves[i]=MOVE_SAND_ATTACK;gLastHitByType[i]=TYPE_GROUND;gLastHitBy[i]=i^1;gLastMoves[i]=MOVE_SPLASH;gLastPrintedMoves[i]=MOVE_SPLASH;gLastResultingMoves[i]=MOVE_SPLASH;gActionsByTurnOrder[i]=i;for(u8 j=0;j<8;j++)gBattleMons[i].statStages[j]=DEFAULT_STAT_STAGE;}
 gCurrentTurnActionNumber=0;gBattleStruct->atkCancellerTracker=0;gBattlescriptCurrInstr=selection_script;random_count=0;
}
static void accuracy(u16 operand){memset(selection_script,0,sizeof selection_script);selection_script[5]=operand;selection_script[6]=operand>>8;gBattlescriptCurrInstr=selection_script;Cmd_accuracycheck();}
static void typecalc(void){gBattlescriptCurrInstr=selection_script;Cmd_typecalc();}
static void present(void){gBattlescriptCurrInstr=selection_script;Cmd_presentdamagecalculation();}
static void failed_opcode(void){
 uintptr_t ptr=(uintptr_t)&gMoveResultFlags;assert(ptr<=UINT32_MAX);
 memset(selection_script,0,sizeof selection_script);u32 address=(u32)ptr;memcpy(selection_script+1,&address,4);selection_script[5]=MOVE_RESULT_FAILED;gBattlescriptCurrInstr=selection_script;Cmd_orbyte();
}
static void finish(void){printf(",");snap("before_moveend");printf(",");native_last_only();snap("after_moveend");printf(",");HandleAction_ActionFinished();snap("after_action_finished");printf("}\n");}
int main(void){
 const char *names[]={"present-random-miss","tackle-random-miss","present-ghost-damage-choice","present-ghost-full-hp-choice","present-ghost-wounded-heal-choice","tackle-ghost-typecalc","psybeam-wonder-guard-typecalc","earthquake-levitate-typecalc","present-random-miss-wonder-guard","bone-club-random-miss-levitate","protect-attackcanceller","protect-accuracy-command","noacc-semi-failure","normal-accuracy-semi-failure","noacc-lockon-bypasses-semi","but-it-failed-only","sleep-canceller","self-sleep-af-clears-actor","present-random-miss-ghost","present-wonder-guard-heal-choice"};
 for(u8 actor=0;actor<4;actor++)for(u8 kind=0;kind<20;kind++){
  u8 target=kind==17?actor:actor^1;u16 move=MOVE_PRESENT;u32 seed=1;
  switch(kind){case 0:case 8:case 9:case 18:seed=6;break;case 1:seed=30;break;case 3:case 4:case 19:seed=7;break;}
  if(kind==1||kind==5||kind==10||kind==11||kind==13)move=MOVE_TACKLE;
  if(kind==6||kind==12||kind==14||kind==15||kind==16||kind==17)move=MOVE_PSYBEAM;
  if(kind==7)move=MOVE_EARTHQUAKE;if(kind==9)move=MOVE_BONE_CLUB;
  admit(move,actor,target,seed);
  if(kind==2||kind==3||kind==4||kind==5||kind==18)gBattleMons[target].type1=gBattleMons[target].type2=TYPE_GHOST;
  if(kind==6||kind==8||kind==19)gBattleMons[target].ability=ABILITY_WONDER_GUARD;
  if(kind==7||kind==9)gBattleMons[target].ability=ABILITY_LEVITATE;
  if(kind==3)gBattleMons[target].hp=gBattleMons[target].maxHP;
  if(kind==10||kind==11)gProtectStructs[target].protected=TRUE;
  if(kind==12||kind==13||kind==14)gStatuses3[target]=STATUS3_ON_AIR;
  if(kind==14){gStatuses3[target]|=STATUS3_ALWAYS_HITS;gDisableStructs[target].battlerWithSureHit=actor;}
  if(kind==16||kind==17){gBattleMons[actor].status1=3;gHitMarker=0;}
  printf("{\"case\":\"%s-actor%u-target%u\",\"kind\":\"%s\",\"admitted_seed\":%u,\"actor\":%u,\"target\":%u,",names[kind],actor,target,names[kind],seed,actor,target);snap("before");
  if(kind<=9||kind==18||kind==19){
   accuracy(ACC_CURR_MOVE);printf(",");snap("after_accuracy");
   if(gBattlescriptCurrInstr!=fail_script){
    typecalc();printf(",");snap("after_typecalc");
    if(kind==2||kind==3||kind==4||kind==19){present();printf(",");snap("after_present");}
   }
  }else if(kind==10){gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();}
  else if(kind==11){accuracy(ACC_CURR_MOVE);}
  else if(kind==12){accuracy(NO_ACC_CALC_CHECK_LOCK_ON);printf(",");snap("after_noacc");assert(gBattlescriptCurrInstr==fail_script);failed_opcode();}
  else if(kind==13){accuracy(ACC_CURR_MOVE);}
  else if(kind==14){accuracy(NO_ACC_CALC_CHECK_LOCK_ON);}
  else if(kind==15){failed_opcode();}
  else {gBattlescriptCurrInstr=selection_script;Cmd_attackcanceler();assert(gBattlescriptCurrInstr==BattleScript_MoveUsedIsAsleep);}
  finish();
 }
 return 0;
}
