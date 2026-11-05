#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef int16_t s16;
#define TILE_SIZE_4BPP 32
#define B_HEALTHBAR_NUM_PIXELS 48
enum {HP_BAR_EMPTY, HP_BAR_RED, HP_BAR_YELLOW, HP_BAR_GREEN, HP_BAR_FULL};
union AnimCmd { struct {s16 imageValue; u16 duration;} frame; };
#define ANIMCMD_FRAME(image, time) {.frame={image,time}}
#define ANIMCMD_JUMP(target) {.frame={-2,target}}
#include "tables.inc"
struct Sprite {
    s16 x,y,x2,y2,data[8];
    struct {u16 tileNum; u8 shape,size;} oam;
    u8 animNum,animCmdIndex,animDelayCounter;
    const union AnimCmd *const *anims;
    const void *images;
    void (*callback)(struct Sprite *);
} gSprites[6];
static u8 source_images[1024], vram[6*512], requested_frame[6];
static const u8 *requests[6];
#define OBJ_VRAM0 vram
static const u16 sSpriteImageSizes[3][4]={{32,128,512,2048},{0},{0}};
static void RequestSpriteCopy(const u8 *source,u8 *dest,unsigned bytes) {
    assert(bytes==512 && dest>=vram && dest+bytes<=vram+sizeof(vram));
    unsigned slot=(unsigned)(dest-vram)/512;
    assert(source==source_images || source==source_images+512);
    requests[slot]=source;
    requested_frame[slot]=(source==source_images+512);
}
static void SpriteCB_BouncePartyMonIcon(struct Sprite *);
static void SpriteCB_UpdatePartyMonIcon(struct Sprite *);
#include "hp.inc"
#include "icon.inc"
#include "party.inc"
struct Oam {s16 x2,y2; u8 valid;} built[6], published[6];
static void vblank(void) {
    memcpy(published,built,sizeof(built));
    for(unsigned slot=0;slot<6;slot++) {
        if(requests[slot]) {memcpy(vram+slot*512,requests[slot],512); requests[slot]=NULL;}
    }
}
int main(void) {
    memset(source_images+512,1,512);
    unsigned hp[6]={100,80,50,20,1,0};
    for(unsigned slot=0;slot<6;slot++) {
        struct Sprite *s=&gSprites[slot];
        s->x=slot<2?16:104;s->oam.size=2;s->oam.tileNum=slot*16;
        s->anims=sMonIconAnims;s->images=source_images;
        UpdateMonIconFrame(s);UpdateHPBar(slot,hp[slot],100);
        AnimateSelectedPartyIcon(slot,slot==0);
    }
    int selected=0;
    for(unsigned frame=0;frame<180;frame++) {
        vblank();
        int next=selected;
        switch(frame) {
            case 7:next=2;break;case 12:next=-1;break;case 15:next=5;break;
            case 50:next=0;break;case 81:next=1;break;case 99:next=3;break;
            case 124:next=4;break;case 146:next=-1;break;case 159:next=2;break;
        }
        if(next!=selected) {
            if(selected>=0) AnimateSelectedPartyIcon(selected,0);
            if(next>=0) AnimateSelectedPartyIcon(next,1);
            selected=next;
        }
        for(unsigned slot=0;slot<6;slot++) {
            struct Sprite *s=&gSprites[slot];
            s->callback(s);built[slot]=(struct Oam){s->x2,s->y2,1};
            printf("S,%u,%u,%d,%u,%u,%u,%u,%d,%d,%d,%d,%d\n",frame,slot,selected,
                s->animNum,s->animCmdIndex,s->animDelayCounter,requested_frame[slot],s->x2,s->y2,
                published[slot].valid?vram[slot*512]:-1,published[slot].x2,published[slot].y2);
        }
    }
    unsigned maximums[]={1,7,10,23,100,701};
    for(unsigned m=0;m<sizeof(maximums)/sizeof(*maximums);m++) {
        for(unsigned hp=0;hp<=maximums[m];hp++) {
            UpdateHPBar(0,hp,maximums[m]);
            printf("H,%u,%u,%u\n",hp,maximums[m],gSprites[0].animNum);
        }
    }
}
