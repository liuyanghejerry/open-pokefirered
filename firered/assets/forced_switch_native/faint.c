#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef int32_t s32;
struct Case { const char *name; u16 species; u8 form; u32 pid; u8 offset; };
#include "faint_coordinates.h"
#define GET_UNOWN_LETTER(p) (((((p)&0x03000000)>>18)|(((p)&0x30000)>>12)|(((p)&0x300)>>6)|((p)&3))%28)
#define DISPLAY_HEIGHT 160
#define B_ANIM_SUBSTITUTE_TO_MON 5
#define MON_DATA_PERSONALITY 0
#define SOUND_PAN_ATTACKER -64
#define SOUND_PAN_TARGET 63
#define SE_FAINT 1
#define sBattler data[0]
#define sSpeciesId data[2]
#define sSpeedX data[1]
#define sSpeedY data[2]
struct Sprite { int16_t data[8],x2,y,y2; unsigned inUse; struct {unsigned matrixNum;} oam; void (*callback)(struct Sprite *); };
struct Health { unsigned animationState,specialAnimActive; };
struct Battler { unsigned behindSubstitute,transformSpecies; };
struct Data { struct Health healthBoxesData[4]; struct Battler battlerData[4]; } data;
static struct Data *gBattleSpritesDataPtr=&data;
struct Coords { u8 y_offset; } gMonFrontPicCoords[500],gCastformFrontSpriteCoords[4];
static u8 gfx[4][8192];
struct Gfx { u8 *sprites[4]; } graphics;
static struct Gfx *gMonSpritesGfxPtr=&graphics;
static struct Sprite gSprites[4];
static u8 gActiveBattler,gBattlerSpriteIds[4]={0,1,2,3},gHealthboxSpriteIds[4]={0,1,2,3};
static u8 gBattleMonForms[4],gBattlerPartyIndexes[4]={0,0,1,1},gIntroSlideFlags;
static int gPlayerParty[6],gEnemyParty[6];
static void (*gBattlerControllerFuncs[4])(void);
static unsigned hidden[4],freed[4],pid;
static void Dummy(struct Sprite *s) {(void)s;}
static void SpriteCB_FaintOpponentMon(struct Sprite *),SpriteCB_AnimFaintOpponent(struct Sprite *),SpriteCB_FaintSlideAnim(struct Sprite *);
static void FreeMonSpriteAfterFaintAnim(void),HideHealthboxAfterMonFaint(void);
static void InitAndLaunchSpecialAnimation(u8 a,u8 b,u8 c,int anim){(void)a;(void)b;(void)c;(void)anim;assert(0);}
static void HandleLowHpMusicChange(int *m,u8 b){(void)m;(void)b;}
static void PlaySE12WithPanning(int se,int pan){(void)pan;assert(se==SE_FAINT);}
static void FreeOamMatrix(unsigned id){freed[id]++;}
static void FreeSpriteOamMatrix(struct Sprite *s){FreeOamMatrix(s->oam.matrixNum);}
/* ResetSprite clears the slot; allocator/OBJ transfers are exercised in Rust. */
static void DestroySprite(struct Sprite *s){memset(s,0,sizeof(*s));s->callback=Dummy;}
static void SetHealthboxSpriteInvisible(u8 id){hidden[id]=1;}
static void PlayerBufferExecCompleted(void){gBattlerControllerFuncs[gActiveBattler]=NULL;}
static void OpponentBufferExecCompleted(void){PlayerBufferExecCompleted();}
static u32 GetMonData(int *m,int field){(void)m;assert(field==MON_DATA_PERSONALITY);return pid;}
static u8 GetBattlerPosition(u8 b){return b;}
static void StartSpriteAnim(struct Sprite *s,u8 form){assert(form==gBattleMonForms[s->sBattler]);}
#include "faint_sprite.inc"
#include "faint_player.inc"
#include "faint_opponent.inc"

int main(void){
    puts("battler,case,species,form,pid,frame,controller,callback,y2,rows,delay,in_use,hidden,freed,erased");
    for(unsigned b=0;b<4;b++) for(unsigned c=0;c<sizeof(cases)/sizeof(cases[0]);c++){
        const struct Case *q=&cases[c];gActiveBattler=b;pid=q->pid;
        memset(&data,0,sizeof(data));memset(gSprites,0,sizeof(gSprites));memset(hidden,0,sizeof(hidden));memset(freed,0,sizeof(freed));memset(gfx,0xa5,sizeof(gfx));
        for(unsigned i=0;i<4;i++){graphics.sprites[i]=gfx[i];gBattleMonForms[i]=q->form;}
        gMonFrontPicCoords[q->species].y_offset=q->offset;
        gMonFrontPicCoords[NUM_SPECIES+GET_UNOWN_LETTER(pid)].y_offset=q->offset;
        gCastformFrontSpriteCoords[q->form].y_offset=q->offset;
        struct Sprite *s=&gSprites[b];s->inUse=1;s->oam.matrixNum=b;s->y=(b&1)?40:80;
        s->sBattler=b;s->sSpeciesId=q->species;s->callback=Dummy;
        gBattlerControllerFuncs[b]=(b&1)?OpponentHandleFaintAnimation:PlayerHandleFaintAnimation;
        for(unsigned frame=0;frame<80;frame++){
            if(gBattlerControllerFuncs[b])gBattlerControllerFuncs[b]();
            if(s->inUse)s->callback(s);
            unsigned controller=gBattlerControllerFuncs[b]==NULL?2:(gBattlerControllerFuncs[b]==PlayerHandleFaintAnimation||gBattlerControllerFuncs[b]==OpponentHandleFaintAnimation?0:1);
            unsigned cb=s->callback==Dummy?0:s->callback==SpriteCB_FaintSlideAnim?1:s->callback==SpriteCB_FaintOpponentMon?2:3;
            unsigned erased=0;for(unsigned row=0;row<8;row++){unsigned sum=0;for(unsigned i=0;i<256;i++)sum+=gfx[b][q->form*2048+row*256+i];if(!sum)erased|=1<<row;}
            printf("%u,%u,%s,%u,%u,%u,%u,%u,%d,%d,%d,%u,%u,%u,%u\n",b,c,q->name,q->form,pid,frame,controller,cb,s->y2,s->data[3],s->data[4],s->inUse,hidden[b],freed[b],erased);
            if(controller==2)break;
        }
    }
}
