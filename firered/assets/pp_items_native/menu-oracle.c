
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8; typedef int8_t s8; typedef int32_t s32;
#define A_BUTTON 1
#define B_BUTTON 2
#define DPAD_UP 64
#define DPAD_DOWN 128
#define JOY_NEW(x) (keys & (x))
#define MENU_B_PRESSED -1
#define MENU_NOTHING_CHOSEN -2
#define SE_SELECT 5
static unsigned keys,sound,redraw;
static struct {u8 cursorPos,minCursorPos,maxCursorPos,APressMuted;} sMenu;
static void PlaySE(unsigned id){sound++;}
static void Menu_RedrawCursor(u8 old,u8 pos){redraw++;}

u8 Menu_MoveCursor(s8 cursorDelta)
{
    u8 oldPos = sMenu.cursorPos;
    s32 newPos = sMenu.cursorPos + cursorDelta;

    if (newPos < sMenu.minCursorPos)
        sMenu.cursorPos = sMenu.maxCursorPos;
    else if (newPos > sMenu.maxCursorPos)
        sMenu.cursorPos = sMenu.minCursorPos;
    else
        sMenu.cursorPos += cursorDelta;
    Menu_RedrawCursor(oldPos, sMenu.cursorPos);
    return sMenu.cursorPos;
}
s8 Menu_ProcessInput(void)
{
    if (JOY_NEW(A_BUTTON))
    {
        if (!sMenu.APressMuted)
            PlaySE(SE_SELECT);
        return sMenu.cursorPos;
    }
    if (JOY_NEW(B_BUTTON))
    {
        return MENU_B_PRESSED;
    }
    if (JOY_NEW(DPAD_UP))
    {
        PlaySE(SE_SELECT);
        Menu_MoveCursor(-1);
        return MENU_NOTHING_CHOSEN;
    }
    if (JOY_NEW(DPAD_DOWN))
    {
        PlaySE(SE_SELECT);
        Menu_MoveCursor(1);
        return MENU_NOTHING_CHOSEN;
    }
    return MENU_NOTHING_CHOSEN;
}

int main(void){
  u8 in[4],out[4];
  while(fread(in,1,4,stdin)==4){
    keys=in[0]|(in[1]<<8);sound=redraw=0;
    sMenu.cursorPos=in[3];sMenu.minCursorPos=0;sMenu.maxCursorPos=in[2]-1;sMenu.APressMuted=0;
    s8 result=Menu_ProcessInput();
    out[0]=result>=0?1:result==MENU_B_PRESSED?2:redraw?3:0;
    out[1]=sMenu.cursorPos;out[2]=sound;out[3]=redraw;
    fwrite(out,1,4,stdout);
  }return 0;
}
