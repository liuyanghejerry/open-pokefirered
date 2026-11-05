/* Host-only ABI for literal opponent selection. Each row declares all inputs.
 * No helper chooses a party member or computes damage/type effectiveness. */
struct BattlePokemon {u16 species,attack,defense,spAttack,spDefense,item,hp,maxHP;u8 ability,level,statStages[8],type1,type2;u32 status1,status2;};
static struct BattlePokemon gBattleMons[4];
static struct {u8 holdEffect,holdEffectParam;}gEnigmaBerries[4];
static struct {u16 species,hp,moves[4];}gEnemyParty[6];
static struct {u8 types[2];}gSpeciesInfo[1024];
static struct {u8 monToSwitchIntoId[4],AI_monToSwitchIntoId[2],dynamicMoveType;}owner,*gBattleStruct=&owner;
static struct {u8 dmgMultiplier;}gBattleScripting;
static struct {u8 helpingHand;}gProtectStructs[4];
static u32 gStatuses3[4],gHitMarker,gBattleTypeFlags;
static u16 gBattleMovePower,gCurrentMove,gBattleWeather,gDynamicBasePower,gSideStatuses[2];
static u8 gCritMultiplier,gMoveResultFlags,gActiveBattler,gBattlerAttacker,gBattlerTarget,gAbsentBattlerFlags,gBattlersCount,gLastUsedAbility;
static u8 gBattlerPartyIndexes[4],positions[4],badges;
static s32 gBattleMoveDamage;
static const u32 gBitTable[8]={1,2,4,8,16,32,64,128};
static struct {struct {u8 flags[4];}*flags;}resource;
static struct {u8 flags[4];}resource_flags;
#define gBattleResources (&resource)
#define TYPE_EFFECT_ATK_TYPE(i) gTypeEffectiveness[i]
#define TYPE_EFFECT_DEF_TYPE(i) gTypeEffectiveness[(i)+1]
#define TYPE_EFFECT_MULTIPLIER(i) gTypeEffectiveness[(i)+2]
#define IS_BATTLER_OF_TYPE(b,t) (gBattleMons[b].type1==(t)||gBattleMons[b].type2==(t))
static u8 GetBattlerSide(u8 b){assert(b<4);return positions[b]&1;}
static u8 GetBattlerPosition(u8 b){assert(b<4);return positions[b];}
static u8 GetBattlerAtPosition(u8 p){for(u8 i=0;i<4;i++)if(positions[i]==p)return i;assert(0);return 0;}
static u8 FlagGet(u16 f){switch(f){case FLAG_BADGE01_GET:return badges&1;case FLAG_BADGE05_GET:return badges&2;case FLAG_BADGE07_GET:return badges&4;default:assert(0);return 0;}}
static u16 random_value;static unsigned random_calls;
static u16 Random(void){random_calls++;return random_value;}
static int chosen,completed;
static void BtlController_EmitChosenMonReturnValue(u8 c,u8 slot,void*p){assert(c==1&&!p);chosen=slot;}
static void OpponentBufferExecCompleted(void){completed++;}
static u32 GetMonData(const void*record,int field){
 size_t i=((const char*)record-(const char*)gEnemyParty)/sizeof(gEnemyParty[0]);assert(i<6);
 switch(field){case MON_DATA_SPECIES:return gEnemyParty[i].species;case MON_DATA_HP:return gEnemyParty[i].hp;
 case MON_DATA_MOVE1:case MON_DATA_MOVE2:case MON_DATA_MOVE3:case MON_DATA_MOVE4:return gEnemyParty[i].moves[field-MON_DATA_MOVE1];default:assert(0);return 0;}
}
static u8 AbilityBattleEffects(u8 caseID,u8 battler,u8 ability,u8 special,u16 moveArg){
 u8 effect=0;assert(caseID==ABILITYEFFECT_FIELD_SPORT&&battler==0&&moveArg==0);
 if(!(gBattleTypeFlags&BATTLE_TYPE_SAFARI)){
  gLastUsedAbility=special?special:gBattleMons[battler].ability;
  if((gBattleTypeFlags&(BATTLE_TYPE_GHOST|BATTLE_TYPE_GHOST_UNVEILED))==BATTLE_TYPE_GHOST
     &&(gLastUsedAbility==ABILITY_INTIMIDATE||gLastUsedAbility==ABILITY_TRACE))return 0;
  s32 i;switch(caseID){
/* ORIGINAL_FIELD_SPORT */
  }
 }
 return effect;
}
u8 CountAliveMonsInBattle(u8);
/* TABLES */
/* FUNCTIONS */
static unsigned read_u(void){unsigned x;assert(scanf("%u",&x)==1);return x;}
static void ints(const char*name,u8*p,unsigned n){printf(",\"%s\":[",name);for(unsigned i=0;i<n;i++)printf("%s%u",i?",":"",p[i]);printf("]");}
int main(void){
 unsigned mode;
 while(scanf("%u",&mode)==1){
  memset(gSpeciesInfo,0,sizeof gSpeciesInfo);memset(&resource_flags,0,sizeof resource_flags);resource.flags=(void*)&resource_flags;
  random_calls=0;chosen=-1;completed=0;
  random_value=read_u();gActiveBattler=read_u();gAbsentBattlerFlags=read_u();gBattlersCount=read_u();gBattleTypeFlags=read_u();
  gBattlerTarget=read_u();gBattlerAttacker=gActiveBattler;gBattleWeather=read_u();badges=read_u();gCurrentMove=read_u();gHitMarker=read_u();
  gBattleMoveDamage=(s32)read_u();gBattleMovePower=read_u();gDynamicBasePower=read_u();owner.dynamicMoveType=read_u();gBattleScripting.dmgMultiplier=read_u();gCritMultiplier=read_u();gMoveResultFlags=read_u();gLastUsedAbility=read_u();
  for(unsigned i=0;i<4;i++)positions[i]=read_u();for(unsigned i=0;i<4;i++)gBattlerPartyIndexes[i]=read_u();
  for(unsigned i=0;i<4;i++)owner.monToSwitchIntoId[i]=read_u();for(unsigned i=0;i<2;i++)owner.AI_monToSwitchIntoId[i]=read_u();for(unsigned i=0;i<2;i++)gSideStatuses[i]=read_u();
  for(unsigned i=0;i<6;i++){
   unsigned species=gEnemyParty[i].species=read_u();assert(species<1024);gEnemyParty[i].hp=read_u();
   gSpeciesInfo[species].types[0]=read_u();gSpeciesInfo[species].types[1]=read_u();
   for(unsigned j=0;j<4;j++)gEnemyParty[i].moves[j]=read_u();
  }
  for(unsigned i=0;i<4;i++){
   struct BattlePokemon*b=&gBattleMons[i];memset(b,0,sizeof(*b));
   b->species=read_u();b->type1=read_u();b->type2=read_u();b->ability=read_u();
   gEnigmaBerries[i].holdEffect=read_u();gEnigmaBerries[i].holdEffectParam=read_u();b->item=ITEM_ENIGMA_BERRY;
   b->level=read_u();b->hp=read_u();b->maxHP=read_u();b->attack=read_u();b->defense=read_u();b->spAttack=read_u();b->spDefense=read_u();
   b->statStages[STAT_ATK]=read_u();b->statStages[STAT_DEF]=read_u();b->statStages[STAT_SPATK]=read_u();b->statStages[STAT_SPDEF]=read_u();
   b->status1=read_u();b->status2=read_u();gStatuses3[i]=read_u();resource_flags.flags[i]=read_u()?RESOURCE_FLAG_FLASH_FIRE:0;gProtectStructs[i].helpingHand=read_u();
  }
  unsigned argument=read_u(),defender=read_u();
  if(mode==0)OpponentHandleChoosePokemon();
  else if(mode==1)chosen=GetMostSuitableMonToSwitchInto();
  else if(mode==2)chosen=TypeCalc(argument,gActiveBattler,defender);
  else if(mode==3)gBattleMoveDamage=CalculateBaseDamage(&gBattleMons[gActiveBattler],&gBattleMons[defender],gCurrentMove,gSideStatuses[GetBattlerSide(defender)],gDynamicBasePower,owner.dynamicMoveType,gActiveBattler,defender);
  else if(mode==4)AI_CalcDmg(gActiveBattler,defender);
  else assert(0);
  printf("{\"chosen\":%d,\"completed\":%d,\"draws\":%u,\"damage\":%d,\"move_power\":%u,\"dynamic_power\":%u,\"dynamic_type\":%u,\"damage_multiplier\":%u,\"critical_multiplier\":%u,\"result_flags\":%u,\"last_ability\":%u",chosen,completed,random_calls,gBattleMoveDamage,gBattleMovePower,gDynamicBasePower,owner.dynamicMoveType,gBattleScripting.dmgMultiplier,gCritMultiplier,gMoveResultFlags,gLastUsedAbility);
  ints("pending",owner.monToSwitchIntoId,4);ints("ai_choice",owner.AI_monToSwitchIntoId,2);puts("}");
 }
}
