#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;typedef uint8_t bool8;typedef int32_t s32;typedef uint32_t u32;
#define TRUE 1
#define FALSE 0
#define B_SIDE_PLAYER 0
#define B_POSITION_PLAYER_LEFT 0
#define B_POSITION_OPPONENT_LEFT 1
#define B_POSITION_PLAYER_RIGHT 2
#define B_POSITION_OPPONENT_RIGHT 3
#define MON_DATA_HP 0
struct Mon {u32 hp;}gPlayerParty[1],gEnemyParty[1];
struct Sprite{u8 inUse,invisible,subpriority;struct{u8 priority;}oam;}gSprites[65];
struct Data{struct{u8 invisible;}battlerData[4];}data;
#define gBattleSpritesDataPtr (&data)
u8 gBattlerPositions[4],gBattlerPartyIndexes[4],gBattlerSpriteIds[4],gBattlersCount=1,gAbsentBattlerFlags;
static u8 GetBattlerSide(u8 b){return gBattlerPositions[b]&1;}
static u8 GetBattlerPosition(u8 b){return gBattlerPositions[b];}
static u32 GetMonData(struct Mon*m,u8 field){(void)field;return m->hp;}
#include "original-functions.c"
int main(void){u8 positions[]={0,1,2,3,255};for(int p=0;p<5;p++)for(int hp=0;hp<2;hp++)for(int absent=0;absent<2;absent++)for(int dataInv=0;dataInv<2;dataInv++)for(int spriteInv=0;spriteInv<2;spriteInv++)for(int inUse=0;inUse<2;inUse++){memset(gSprites,0,sizeof gSprites);gBattlerPositions[0]=positions[p];gPlayerParty[0].hp=gEnemyParty[0].hp=hp;gAbsentBattlerFlags=absent;data.battlerData[0].invisible=dataInv;gSprites[0].invisible=spriteInv;gSprites[0].inUse=inUse;gSprites[0].subpriority=7;gSprites[0].oam.priority=0;int present=IsBattlerSpritePresent(0),visible=IsBattlerSpriteVisible(0);InitPrioritiesForVisibleBattlers();printf("{\"position\":%u,\"hp\":%d,\"absent\":%d,\"data_invisible\":%d,\"sprite_invisible\":%d,\"in_use\":%d,\"present\":%d,\"visible\":%d,\"priority\":%u,\"subpriority\":%u}\n",positions[p],hp,absent,dataInv,spriteInv,inUse,present,visible,gSprites[0].oam.priority,gSprites[0].subpriority);}return 0;}
