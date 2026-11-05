#include <assert.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef int8_t s8; typedef uint16_t u16;
#define TRUE 1
#define DPAD_UP 0x40
#define DPAD_DOWN 0x80
#define DPAD_LEFT 0x20
#define DPAD_RIGHT 0x10
#define A_BUTTON 1
#define B_BUTTON 2
#define START_BUTTON 8
#define MENU_DIR_UP -1
#define MENU_DIR_DOWN 1
#define MENU_DIR_LEFT -2
#define MENU_DIR_RIGHT 2
#define MENU_L_PRESSED 1
#define MENU_R_PRESSED 2
#define SLOT_CONFIRM 6
#define SLOT_CANCEL 7
#define PARTY_LAYOUT_SINGLE 0
#define SE_SELECT 5
#define SPECIES_NONE 0
#define MON_DATA_SPECIES 11
static struct {u16 newKeys,newAndRepeatedKeys;} gMain;
#define JOY_NEW(mask) (gMain.newKeys & (mask))
static struct {u8 layout;} gPartyMenu={1};
static struct {u8 chooseMultiple,lastSelectedSlot;} internal,*sPartyMenuInternal=&internal;
static u8 gPlayerPartyCount=6, gPlayerParty[6], lr,sound,animations[4],count;
static u8 GetLRKeysPressedAndHeld(void) {return lr;}
static u16 GetMonData(const u8 *mon,u16 field) {assert(field==MON_DATA_SPECIES);return *mon;}
static void PlaySE(u16 se) {assert(se==SE_SELECT);sound=se;}
static void AnimatePartySlot(u8 slot,u8 anim) {assert(count<2);animations[count*2]=slot;animations[count*2+1]=anim;count++;}
static void UpdatePartySelectionSingleLayout(s8 *s,s8 d) {(void)s;(void)d;assert(0);}
static void UpdateCurrentPartySelection(s8 *,s8);
static void UpdatePartySelectionDoubleLayout(s8 *,s8);
static s8 GetNewSlotDoubleLayout(s8,s8);
#include "input.inc"
int main(void) {
    u16 news[]={0,1,2,3,8,9,10,11,16,32,64,128,256,512};
    u16 repeats[]={0,1,2,3,8,16,32,64,128,48,192,65,129,256,512,768,528};
    for(unsigned mask=0;mask<64;mask++)for(s8 start=0;start<8;start++) {
        if(start==6)continue;
        for(u8 remembered=0;remembered<6;remembered++) {
            uint64_t hash=UINT64_C(14695981039346656037);
            for(unsigned n=0;n<14;n++)for(unsigned r=0;r<17;r++)for(lr=0;lr<3;lr++) {
                for(unsigned i=0;i<6;i++)gPlayerParty[i]=(mask>>i)&1;
                s8 slot=start;internal.lastSelectedSlot=remembered;
                gMain.newKeys=news[n];gMain.newAndRepeatedKeys=repeats[r];
                sound=count=0;memset(animations,0,sizeof(animations));
                u16 button=PartyMenuButtonHandler(&slot);
                u8 row[]={button&255,button>>8,(u8)slot,internal.lastSelectedSlot,sound,count,
                    animations[0],animations[1],animations[2],animations[3]};
                for(unsigned i=0;i<sizeof(row);i++)hash=(hash^row[i])*UINT64_C(1099511628211);
            }
            printf("%u,%d,%u,%"PRIu64"\n",mask,start,remembered,hash);
        }
    }
}
