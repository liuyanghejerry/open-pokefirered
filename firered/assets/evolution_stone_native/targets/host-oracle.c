
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int bool8;
#define FALSE 0
#define TRUE 1
#include "pokemon.h"
#include "species.h"
#include "items.h"
#include "hold_effects.h"
#include "pokedex.h"
struct Evolution {u16 method,param,targetSpecies;};
#include "evolution.h"
struct Pokemon {u16 species,held;u8 egg;};
static struct Pokemon gPlayerParty[6];
static struct {int action,slotId;} gPartyMenu;
static struct {struct {u8 holdEffect;} enigmaBerry;} save,*gSaveBlock1Ptr=&save;
static int national,description;static u16 gSpecialVar_ItemId,gSpecialVar_Result,gSpecialVar_0x8005;
static u32 GetMonData(struct Pokemon *p,int key,...){switch(key){
 case MON_DATA_SPECIES:return p->species;case MON_DATA_HELD_ITEM:return p->held;case MON_DATA_IS_EGG:return p->egg;
 case MON_DATA_PERSONALITY:case MON_DATA_BEAUTY:return 0;default:__builtin_trap();}}
static void SetMonData(struct Pokemon*p,int key,void*value){__builtin_trap();}
static int ItemId_GetHoldEffect(int item){return item==ITEM_EVERSTONE?HOLD_EFFECT_PREVENT_EVOLVE:0;}
static int IsNationalPokedexEnabled(void){return national;}
#define PARTY_ACTION_MOVE_TUTOR 1000
#define PARTY_ACTION_USE_ITEM 1001
#define TUTOR_MOVE_COUNT 15
#define PARTYBOX_DESC_NO_USE 1002
static int CheckIfItemIsTMHMOrEvolutionStone(int item){return 2;}
static void DisplayPartyPokemonDataToTeachMove(int slot,int item,int move){__builtin_trap();}
static void DisplayPartyPokemonDescriptionData(int slot,int desc){if(desc!=PARTYBOX_DESC_NO_USE)__builtin_trap();description=1;}
#include "original-functions.c"
int main(void){int stones[]={ITEM_SUN_STONE,ITEM_MOON_STONE,ITEM_FIRE_STONE,ITEM_THUNDER_STONE,ITEM_WATER_STONE,ITEM_LEAF_STONE};int first=1;
 gPartyMenu.action=PARTY_ACTION_USE_ITEM;puts("[");
 for(int species=1;species<NUM_SPECIES;species++){if(species>=SPECIES_OLD_UNOWN_B&&species<=SPECIES_OLD_UNOWN_Z)continue;
 for(int item=0;item<6;item++)for(int held=0;held<2;held++)for(int egg=0;egg<2;egg++)for(national=0;national<2;national++){
 gPlayerParty[0]=(struct Pokemon){species,held?ITEM_EVERSTONE:ITEM_NONE,egg};gSpecialVar_ItemId=stones[item];
 int use=GetEvolutionTargetSpecies(gPlayerParty,EVO_MODE_ITEM_USE,gSpecialVar_ItemId);
 int check=GetEvolutionTargetSpecies(gPlayerParty,EVO_MODE_ITEM_CHECK,gSpecialVar_ItemId);
 int allowed=MonCanEvolve();description=0;int result=DisplayPartyPokemonDataForMoveTutorOrEvolutionItem(0);
 if(result!=description)__builtin_trap();
 printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d]",first?"":",\n",species,stones[item],held,egg,national,use,check,allowed,description);first=0;
 }}puts("\n]");}
