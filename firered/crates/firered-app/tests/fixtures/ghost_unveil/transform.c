#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef int16_t s16;
enum {REG_OFFSET_MOSAIC=0x4c, BG_ANIM_MOSAIC=1, B_SIDE_OPPONENT=1, MON_PIC_SIZE=0x800};
static struct {s16 data[16];} gTasks[1];
static unsigned mosaic,enabled,changed,loaded,done;
static u8 gBattleAnimAttacker=1,gBattleAnimTarget=1,gBattleMonForms[2];
static s16 gBattleAnimArgs[1]={255};
struct BattleAnimBgData {u8 *bgTiles;unsigned tilesOffset;};
static u8 bgTiles[0x800],monTiles[2][0x800];
static struct {u8 *sprites[2];} storage={{monTiles[0],monTiles[1]}},*gMonSpritesGfxPtr=&storage;
static struct {struct {u16 transformSpecies;} battlerData[2];} spriteData,*gBattleSpritesDataPtr=&spriteData;
static void SetGpuReg(unsigned reg,unsigned value) {assert(reg==REG_OFFSET_MOSAIC);mosaic=value;}
static unsigned GetBattlerSpriteBGPriorityRank(u8 b) {assert(b==1);return 1;}
static void SetAnimBgAttribute(unsigned bg,unsigned attr,unsigned value) {assert(bg==1&&attr==BG_ANIM_MOSAIC);enabled=value;}
static void HandleSpeciesGfxDataChange(u8 a,u8 b,u8 kind) {assert(a==1&&b==1&&kind==255);changed++;memset(monTiles[1],0x21,0x800);}
static void GetBattleAnimBgDataByPriorityRank(struct BattleAnimBgData *out,u8 b) {assert(b==1);*out=(struct BattleAnimBgData){bgTiles,512};}
static unsigned IsContest(void) {return 0;}
static u8 GetBattlerPosition(u8 b) {return b;}
#define CpuCopy32(src,dst,size) memcpy(dst,src,size)
static void LoadBgTiles(unsigned bg,u8 *tiles,unsigned size,unsigned offset) {assert(bg==1&&tiles==bgTiles&&size==0x800&&offset==512&&tiles[0]==0x21);loaded++;}
static unsigned GetBattlerSide(u8 b) {assert(b==1);return B_SIDE_OPPONENT;}
static void SetBattlerShadowSpriteCallback(u8 b,u16 species) {(void)b;(void)species;assert(0);}
static void DestroyAnimVisualTask(u8 id) {assert(id==0);done=1;}
#include "transform.inc"
int main(void) {
    for(unsigned frame=0;frame<100;frame++) {
        AnimTask_TransformMon(0);
        printf("T,%u,%d,%d,%d,%u,%u,%u,%u,%u\n",frame,gTasks[0].data[0],gTasks[0].data[2],gTasks[0].data[1],mosaic,enabled,changed,loaded,done);
        if(done)break;
    }
    assert(done&&changed==1&&loaded==1&&!mosaic&&!enabled);
}
