#include <assert.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef int16_t s16;
typedef uint8_t bool8; typedef uint32_t bool32;
#define TRUE 1
#define FALSE 0
#define PARTY_SIZE 6
#define MULTI_PARTY_SIZE 3
#define PARTY_LAYOUT_COUNT 4
enum {PARTY_LAYOUT_SINGLE,PARTY_LAYOUT_DOUBLE,PARTY_LAYOUT_MULTI,PARTY_LAYOUT_MULTI_SHOWCASE};
#define PARTY_MENU_TYPE_MULTI_SHOWCASE 3
#define SLOT_CONFIRM 6
#define SLOT_CANCEL 7
#define SPECIES_NONE 0
#define ITEM_NONE 0
enum {AILMENT_NONE,AILMENT_PSN,AILMENT_PRZ,AILMENT_SLP,AILMENT_FRZ,AILMENT_BRN,AILMENT_PKRS,AILMENT_FNT};
#define STATUS1_SLEEP 7
#define STATUS1_POISON 8
#define STATUS1_BURN 16
#define STATUS1_FREEZE 32
#define STATUS1_PARALYSIS 64
#define STATUS1_TOXIC_POISON 128
#define STATUS1_PSN_ANY (STATUS1_POISON | STATUS1_TOXIC_POISON)
#define ST_OAM_AFFINE_OFF 0
#define ST_OAM_AFFINE_ON_MASK 1
#define SPRITE_SHAPE(d) SHAPE_##d
#define SPRITE_SIZE(d) SIZE_##d
#define SHAPE_8x8 0
#define SIZE_8x8 0
#define SHAPE_16x16 0
#define SIZE_16x16 1
#define SHAPE_32x32 0
#define SIZE_32x32 2
#define SHAPE_32x8 1
#define SIZE_32x8 1
struct OamData {u16 y,affineMode,objMode,mosaic,bpp,shape,x,matrixNum,size,tileNum,priority,paletteNum,affineParam;};
union AnimCmd {s16 type; struct {s16 imageValue;u8 duration,hFlip,vFlip;} frame;};
#define ANIMCMD_FRAME(i,d) {.frame={i,d,0,0}}
#define ANIMCMD_END {.type=-1}
struct Sprite {struct OamData oam; s16 x,y; u8 subpriority,invisible,usingSheet,animNum,animBeginning,animEnded,animLoopCounter,animCmdIndex,animDelayCounter;u16 sheetTileStart;const union AnimCmd *const *anims;const void *images;} gSprites[64];
static u8 count; static u16 nextTile;
static void SpriteCallbackDummy(struct Sprite *sprite) {(void)sprite;}
struct SpriteTemplate {u16 tileTag,paletteTag;const struct OamData *oam;const union AnimCmd *const *anims;const void *images,*affineAnims;void (*callback)(struct Sprite *);};
struct SpriteSheet {const void *data;u16 size,tag;};
struct CompressedSpriteSheet {const void *data;u16 size,tag;};
struct SpritePalette {const void *data;u16 tag;};
struct CompressedSpritePalette {const void *data;u16 tag;};
static const u8 sHeldItemGfx[64],sHeldItemPalette[32],gPartyMenuPokeball_Gfx[1024],gPartyMenuPokeballSmall_Gfx[768],gPartyMenuPokeball_Pal[32],gStatusGfx_Icons[1024],gStatusPal_Icons[32],gDummySpriteAffineAnimTable[1];
#include "tables.inc"
#include "coords.inc"
struct Pokemon {u16 species,heldItem,hp;u32 status,personality;u8 pokerus;} gPlayerParty[6],gMultiPartnerParty[3];
struct PartyMenuBox {const u8 *spriteCoords;u8 monSpriteId,itemSpriteId,pokeballSpriteId,statusSpriteId;} sPartyMenuBoxes[6];
static struct {u8 menuType,slotId;} gPartyMenu;
static struct {bool8 chooseMultiple;u8 spriteIdConfirmPokeball,spriteIdCancelPokeball;} internal,*sPartyMenuInternal=&internal;
static struct {bool8 inBattle;} gMain;
static const bool8 sMultiBattlePartnersPartyMask[8];
enum {MON_DATA_SPECIES,MON_DATA_SPECIES_OR_EGG,MON_DATA_HELD_ITEM,MON_DATA_HP,MON_DATA_STATUS,MON_DATA_PERSONALITY};
static u32 GetMonData(struct Pokemon *mon,u16 field) {switch(field) {case MON_DATA_SPECIES:case MON_DATA_SPECIES_OR_EGG:return mon->species;case MON_DATA_HELD_ITEM:return mon->heldItem;case MON_DATA_HP:return mon->hp;case MON_DATA_STATUS:return mon->status;case MON_DATA_PERSONALITY:return mon->personality;default:assert(0);return 0;}}
static bool8 CheckPartyPokerus(struct Pokemon *mon,u8 mask) {assert(mask==0);return mon->pokerus;}
static bool8 IsMultiBattle(void) {return FALSE;}
static bool8 ItemIsMail(u16 item) {return item>=121 && item<=132;}
static u8 CreateSprite(const struct SpriteTemplate *t,s16 x,s16 y,u8 subpriority) {
    assert(count<64);u8 id=count++;struct Sprite *s=&gSprites[id];s->oam=*t->oam;s->x=x;s->y=y;s->subpriority=subpriority;s->usingSheet=TRUE;s->anims=t->anims;s->animBeginning=TRUE;
    switch(t->tileTag) {case 0xD750:s->sheetTileStart=0;s->oam.paletteNum=0;break;case 1200:s->sheetTileStart=2;s->oam.paletteNum=1;break;case 1201:s->sheetTileStart=34;s->oam.paletteNum=1;break;case 1202:s->sheetTileStart=58;s->oam.paletteNum=2;break;default:assert(0);}
    s->oam.tileNum=s->sheetTileStart;return id;
}
static u8 CreateMonIcon(u16 species,void (*cb)(struct Sprite *),s16 x,s16 y,u8 priority,u32 pid,bool32 extra) {
    (void)cb;(void)pid;assert(species==7 && extra==TRUE && count<64);u8 id=count++;
    struct Sprite *s=&gSprites[id];s->x=x;s->y=y;s->subpriority=priority;s->oam.size=2;s->oam.tileNum=nextTile;nextTile+=16;s->oam.paletteNum=3;return id;
}
static void SpriteCB_MonIcon(struct Sprite *s) {(void)s;}
static void UpdatePartyMonHPBar(u8 id,struct Pokemon *m) {(void)id;(void)m;}
static void AnimateSelectedPartyIcon(u8 id,u8 anim) {(void)id;(void)anim;}
static u8 GetPartyBoxPaletteFlags(u8 slot,u8 anim) {(void)slot;return anim;}
static void LoadPartyBoxPalette(struct PartyMenuBox *box,u8 flags) {(void)box;(void)flags;}
static void SetBgTilemapPalette(u8 bg,u8 x,u8 y,u8 w,u8 h,u8 pal) {(void)bg;(void)x;(void)y;(void)w;(void)h;(void)pal;}
static void ScheduleBgCopyTilemapToVram(u8 bg) {(void)bg;}
static void FillBgTilemapBufferRect(u8 a,u8 b,u8 c,u8 d,u8 e,u8 f,u8 g) {(void)a;(void)b;(void)c;(void)d;(void)e;(void)f;(void)g;}
static void DrawCancelConfirmButtons(void) {assert(0);}
static void SetSpriteOamFlipBits(struct Sprite *s,u8 h,u8 v) {(void)s;assert(h==0&&v==0);}
static void RequestSpriteFrameImageCopy(s16 image,u16 tile,const void *images) {(void)image;(void)tile;(void)images;assert(0);}
static void CreatePartyMonIconSprite(struct Pokemon *,struct PartyMenuBox *,u32);
static void CreatePartyMonIconSpriteParameterized(u16,u32,struct PartyMenuBox *,u8,bool32);
static void CreatePartyMonHeldItemSprite(struct Pokemon *,struct PartyMenuBox *);
static void CreatePartyMonHeldItemSpriteParameterized(u16,u16,struct PartyMenuBox *);
static void UpdatePartyMonHeldItemSprite(struct Pokemon *,struct PartyMenuBox *);
static void ShowOrHideHeldItemSprite(u16,struct PartyMenuBox *);
static void CreatePartyMonPokeballSprite(struct Pokemon *,struct PartyMenuBox *);
static void CreatePartyMonPokeballSpriteParameterized(u16,struct PartyMenuBox *);
static void CreatePartyMonStatusSprite(struct Pokemon *,struct PartyMenuBox *);
static void CreatePartyMonStatusSpriteParameterized(u16,u8,struct PartyMenuBox *);
static void SetPartyMonAilmentGfx(struct Pokemon *,struct PartyMenuBox *);
static void UpdatePartyMonAilmentGfx(u8,struct PartyMenuBox *);
u8 GetMonAilment(struct Pokemon *);
u8 GetAilmentFromStatus(u32);
void AnimatePartySlot(u8,u8);
#include "sprite.inc"
#include "party.inc"
static uint64_t hash_word(uint64_t hash,u16 value) {hash=(hash^(value&255))*UINT64_C(1099511628211);return (hash^(value>>8))*UINT64_C(1099511628211);}
int main(void) {
    for(u8 layout=0;layout<2;layout++)for(u8 mask=0;mask<64;mask++)for(u8 cursor=0;cursor<8;cursor++) {
        if(cursor==6)continue;
        uint64_t hash=UINT64_C(14695981039346656037);
        for(u8 variant=0;variant<8;variant++) {
            memset(gSprites,0,sizeof(gSprites));count=0;nextTile=90;
            gPartyMenu.slotId=cursor;
            for(u8 slot=0;slot<6;slot++) {
                u8 ailment=(variant+slot)%8;
                u32 statuses[]={0,8,64,1,32,16,0,8};
                u16 items[]={0,13,121};
                gPlayerParty[slot]=(struct Pokemon){.species=(mask&(1<<slot))?7:0,.heldItem=items[(variant+slot)%3],.hp=ailment==7?0:100,.status=statuses[ailment],.pokerus=ailment==6};
                sPartyMenuBoxes[slot].spriteCoords=sPartyMenuSpriteCoords[layout][slot];
                CreatePartyMonSprites(slot);
            }
            CreateCancelConfirmPokeballSprites();
            for(u8 id=0;id<count;id++)if(gSprites[id].usingSheet)BeginAnim(&gSprites[id]);
            hash=hash_word(hash,count);
            for(u8 id=0;id<count;id++) {
                struct Sprite *s=&gSprites[id];
                u16 width=s->oam.shape==1?32:(8<<s->oam.size),height=s->oam.shape==1?8:(8<<s->oam.size);
                u16 values[]={s->x,s->y,width,height,s->oam.tileNum,s->oam.paletteNum,s->oam.priority,s->subpriority,s->invisible};
                for(unsigned i=0;i<sizeof(values)/sizeof(*values);i++)hash=hash_word(hash,values[i]);
            }
        }
        printf("%u,%u,%u,%"PRIu64"\n",layout,mask,cursor,hash);
    }
}
