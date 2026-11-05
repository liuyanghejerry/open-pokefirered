/* Reuse the maintained original catalog/AttacksThisTurn, not a second table. */
#define main opponent_oracle_main
#define gProtectStructs opponentProtectStructs
#include "../../../../../assets/opponent_switch_native/oracle.c"
#undef main
#undef gProtectStructs
static struct {u8 targetNotAffected;} gProtectStructs[4];
static const u8 script[2]={0}, *gBattlescriptCurrInstr;
static u16 gLastLandedMoves[4];
static u8 gLastHitByType[4],gBattleCommunication[8];
#define MISS_TYPE 6
#define B_MSG_GROUND_MISS 4
#define B_MSG_AVOIDED_DMG 3
#define GET_MOVE_TYPE(move,typeArg) do {typeArg=gBattleStruct->dynamicMoveType ? gBattleStruct->dynamicMoveType&63 : gBattleMoves[move].type;} while(0)
static void RecordAbilityBattle(u8 battler,u8 ability){assert(battler<4&&ability==gBattleMons[battler].ability);}
#include "type.inc"

int main(void){
 const u8 types[][2]={{14,14},{7,7},{17,17},{1,1},{8,8},{0,0},{14,17},{14,7},{7,8},{14,1}};
 const u8 flags[]={0,1,2,4,6,8,32,64,128};const s32 damages[]={1,33,100};
 for(unsigned t=0;t<10;t++)for(unsigned f=0;f<9;f++)for(unsigned wg=0;wg<2;wg++)
 for(unsigned stab=0;stab<2;stab++)for(unsigned d=0;d<3;d++){
  memset(gBattleMons,0,sizeof gBattleMons);memset(gProtectStructs,0,sizeof gProtectStructs);
  gCurrentMove=MOVE_PURSUIT;gBattlerAttacker=0;gBattlerTarget=1;
  gBattleMons[0].type1=gBattleMons[0].type2=stab?TYPE_DARK:TYPE_NORMAL;
  gBattleMons[1].type1=types[t][0];gBattleMons[1].type2=types[t][1];
  gBattleMons[1].ability=wg?ABILITY_WONDER_GUARD:ABILITY_NONE;
  gBattleMoveDamage=damages[d];gMoveResultFlags=flags[f];gBattlescriptCurrInstr=script;
  Cmd_typecalc();assert(gBattlescriptCurrInstr==script+1);
  printf("%u,%u,%u,%u,%u,%d,%d,%u\n",types[t][0],types[t][1],flags[f],wg,stab,damages[d],gBattleMoveDamage,gMoveResultFlags);
 }
}
