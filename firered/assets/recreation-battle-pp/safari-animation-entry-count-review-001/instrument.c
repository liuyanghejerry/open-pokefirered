/* Instrumentation observer only: original 34 function bodies and driver are
 * included byte-identically. stderr holds counts; stdout remains original trace. */
#define main original_fixture_main
#include "host-driver.c"
#undef main
struct OriginalEntry { const char *name; void *address; unsigned calls; };
static struct OriginalEntry original_entries[] = {
{"Sin",(void *)Sin,0},
{"StartSpriteAnim",(void *)StartSpriteAnim,0},
{"BeginAnim",(void *)BeginAnim,0},
{"ContinueAnim",(void *)ContinueAnim,0},
{"AnimCmd_frame",(void *)AnimCmd_frame,0},
{"AnimCmd_end",(void *)AnimCmd_end,0},
{"AnimCmd_jump",(void *)AnimCmd_jump,0},
{"AnimCmd_loop",(void *)AnimCmd_loop,0},
{"BeginAnimLoop",(void *)BeginAnimLoop,0},
{"ContinueAnimLoop",(void *)ContinueAnimLoop,0},
{"JumpToTopOfAnimLoop",(void *)JumpToTopOfAnimLoop,0},
{"DecrementAnimDelayCounter",(void *)DecrementAnimDelayCounter,0},
{"AnimateSprite",(void *)AnimateSprite,0},
{"AnimateSprites",(void *)AnimateSprites,0},
{"SetAnimSpriteInitialXOffset",(void *)SetAnimSpriteInitialXOffset,0},
{"InitSpritePosToAnimAttacker",(void *)InitSpritePosToAnimAttacker,0},
{"InitAnimLinearTranslation",(void *)InitAnimLinearTranslation,0},
{"AnimTranslateLinear",(void *)AnimTranslateLinear,0},
{"InitAnimArcTranslation",(void *)InitAnimArcTranslation,0},
{"TranslateAnimHorizontalArc",(void *)TranslateAnimHorizontalArc,0},
{"SpriteCB_Idle",(void *)SpriteCB_Idle,0},
{"SpriteCB_PlayerThrowInit",(void *)SpriteCB_PlayerThrowInit,0},
{"UpdatePlayerPosInThrowAnim",(void *)UpdatePlayerPosInThrowAnim,0},
{"SpriteCB_PlayerThrowUpdate",(void *)SpriteCB_PlayerThrowUpdate,0},
{"AnimTask_LoadBaitGfx",(void *)AnimTask_LoadBaitGfx,0},
{"AnimTask_FreeBaitGfx",(void *)AnimTask_FreeBaitGfx,0},
{"SpriteCB_SafariBaitOrRock_Init",(void *)SpriteCB_SafariBaitOrRock_Init,0},
{"SpriteCB_SafariBaitOrRock_WaitPlayerThrow",(void *)SpriteCB_SafariBaitOrRock_WaitPlayerThrow,0},
{"SpriteCB_SafariBaitOrRock_ArcFlight",(void *)SpriteCB_SafariBaitOrRock_ArcFlight,0},
{"SpriteCB_SafariBaitOrRock_Finish",(void *)SpriteCB_SafariBaitOrRock_Finish,0},
{"AnimTask_SafariOrGhost_DecideAnimSides",(void *)AnimTask_SafariOrGhost_DecideAnimSides,0},
{"AnimTask_SafariGetReaction",(void *)AnimTask_SafariGetReaction,0},
{"AnimTask_SwayMon",(void *)AnimTask_SwayMon,0},
{"AnimTask_SwayMon_Step",(void *)AnimTask_SwayMon_Step,0},
};
void __attribute__((no_instrument_function)) __cyg_profile_func_enter(void *fn, void *site) {
 (void)site;
 for(unsigned i=0;i<sizeof(original_entries)/sizeof(original_entries[0]);i++)
  if(fn==original_entries[i].address){original_entries[i].calls++;break;}
}
void __attribute__((no_instrument_function)) __cyg_profile_func_exit(void *fn, void *site) {(void)fn;(void)site;}
int main(void) {
 int code=original_fixture_main();
 for(unsigned i=0;i<sizeof(original_entries)/sizeof(original_entries[0]);i++)
  fprintf(stderr,"{\"function\":\"%s\",\"entries\":%u}\n",original_entries[i].name,original_entries[i].calls);
 return code;
}
