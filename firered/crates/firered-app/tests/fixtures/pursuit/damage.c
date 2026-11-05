/* Reuse the verified literal original base/command and native item tables.
 * Its field-ability leaf returns none; these profiles deliberately admit
 * no field ability, weather, sport or Enigma override. */
#define main retained_present_fixture_main
#include "../../../../../assets/recreation-battle-pp/present-double-damage-native/present-double-damage.original.c"
#undef main
int main(void){
 const u16 species[7][2]={{SPECIES_UMBREON,SPECIES_STARMIE},{SPECIES_UMBREON,SPECIES_STARMIE},
  {SPECIES_UMBREON,SPECIES_STARMIE},{SPECIES_LATIAS,SPECIES_LATIOS},
  {SPECIES_PIKACHU,SPECIES_CLAMPERL},{SPECIES_CLAMPERL,SPECIES_STARMIE},{SPECIES_UMBREON,SPECIES_STARMIE}};
 const u16 items[7][2]={{ITEM_NONE,ITEM_NONE},{ITEM_BLACK_GLASSES,ITEM_NONE},{ITEM_CHOICE_BAND,ITEM_NONE},
  {ITEM_SOUL_DEW,ITEM_SOUL_DEW},{ITEM_LIGHT_BALL,ITEM_DEEP_SEA_SCALE},{ITEM_DEEP_SEA_TOOTH,ITEM_NONE},{ITEM_NONE,ITEM_NONE}};
 const int stages[3][2]={{0,0},{-3,4},{4,-3}};
 resource.flags=(void*)&resource_flags;
 gBattleMoves[MOVE_PURSUIT].power=40;gBattleMoves[MOVE_PURSUIT].type=TYPE_DARK;
 gBattleMoves[MOVE_PURSUIT].effect=EFFECT_PURSUIT;gBattleMoves[MOVE_PURSUIT].target=MOVE_TARGET_SELECTED;
 for(int actor=0;actor<4;actor++)for(int profile=0;profile<7;profile++)for(int st=0;st<3;st++)
 for(int crit=0;crit<2;crit++)for(int screen=0;screen<2;screen++)for(int absent=0;absent<2;absent++)for(int helping=0;helping<2;helping++){
  int target=actor^1;
  memset(gBattleMons,0,sizeof(gBattleMons));memset(gProtectStructs,0,sizeof(gProtectStructs));memset(gStatuses3,0,sizeof(gStatuses3));
  gBattleWeather=0;gBattleTypeFlags=BATTLE_TYPE_DOUBLE|BATTLE_TYPE_TRAINER;gCritMultiplier=crit?2:1;
  gCurrentMove=MOVE_PURSUIT;gDynamicBasePower=0;gBattleStruct->dynamicMoveType=0;gBattleScripting.dmgMultiplier=2;
  gBattlerAttacker=actor;gActiveBattler=actor;gBattlerTarget=target;gAbsentBattlerFlags=absent?(1<<(target^2)):0;
  badges=(profile&1)?7:0;gSideStatuses[0]=gSideStatuses[1]=0;gSideStatuses[target&1]=screen?SIDE_STATUS_LIGHTSCREEN:0;
  for(int i=0;i<4;i++){gBattleMons[i].hp=100;gBattleMons[i].maxHP=100;gBattleMons[i].level=37;
   gBattleMons[i].attack=79;gBattleMons[i].defense=67;gBattleMons[i].spAttack=111;gBattleMons[i].spDefense=123;
   for(int j=0;j<8;j++)gBattleMons[i].statStages[j]=6;}
  /* HP0 partner still counts; only absence changes the screen divisor. */
  gBattleMons[target^2].hp=0;
  gBattleMons[actor].species=species[profile][0];gBattleMons[target].species=species[profile][1];
  gBattleMons[actor].item=items[profile][0];gBattleMons[target].item=items[profile][1];
  gBattleMons[actor].statStages[STAT_SPATK]=6+stages[st][0];gBattleMons[target].statStages[STAT_SPDEF]=6+stages[st][1];
  if(profile==6){gBattleMons[actor].ability=ABILITY_HUSTLE;gBattleMons[target].ability=ABILITY_MARVEL_SCALE;gBattleMons[actor].status1=gBattleMons[target].status1=STATUS1_BURN;}
  gProtectStructs[actor].helpingHand=helping;
  const u8 code[2]={0};gBattlescriptCurrInstr=code;Cmd_damagecalc();
  printf("%d,%d,%d,%d,%d,%d,%d,%d\n",actor,profile,st,crit,screen,absent,helping,gBattleMoveDamage);
 }
}
