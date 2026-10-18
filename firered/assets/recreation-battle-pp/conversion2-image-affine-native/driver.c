/* Snapshot-only observer around the original AnimateSprite call. */
static unsigned current_case,current_frame,current_wait;
static const char *callback_name(SpriteCallback f){if(f==AnimConversion2)return "Init";if(f==AnimConversion2_Step)return "Wait";if(f==StartAnimLinearTranslation)return "StartLinear";if(f==AnimTranslateLinear_WithFollowup)return "Linear";if(f==DestroyAnimSprite)return "Destroy";assert(!"unknown callback");return "?";}
static void row(const char *stage,struct Sprite*s){
 struct AffineAnimState *a=&sAffineAnimStates[0];struct OamMatrix*m=&gOamMatrices[0];
 printf("{\"case\":%u,\"actor\":%u,\"wait\":%u,\"frame\":%u,\"stage\":\"%s\",\"callback\":\"%s\",\"alive\":%u,\"x\":%d,\"y\":%d,\"x2\":%d,\"y2\":%d,\"data\":[%d,%d,%d,%d,%d,%d],\"image_cmd\":%u,\"image_value\":%u,\"tile\":%u,\"image_delay\":%u,\"image_begin\":%u,\"image_ended\":%u,\"image_paused\":%u,\"affine_begin\":%u,\"affine_ended\":%u,\"affine_paused\":%u,\"affine_cmd\":%u,\"affine_delay\":%u,\"x_scale\":%d,\"y_scale\":%d,\"rotation\":%u,\"matrix\":[%d,%d,%d,%d],\"bios_calls\":%u,\"matrix_frees\":%u,\"visual_count\":%u}\n",current_case,gBattleAnimAttacker,current_wait,current_frame,stage,callback_name(s->callback),s->inUse,s->x,s->y,s->x2,s->y2,s->data[0],s->data[1],s->data[2],s->data[3],s->data[4],s->data[5],s->animCmdIndex,s->anims[s->animNum][s->animCmdIndex].frame.imageValue,s->oam.tileNum,s->animDelayCounter,s->animBeginning,s->animEnded,s->animPaused,s->affineAnimBeginning,s->affineAnimEnded,s->affineAnimPaused,a->animCmdIndex,a->delayCounter,a->xScale,a->yScale,a->rotation,m->a,m->b,m->c,m->d,bios_calls,matrix_frees,gAnimVisualTaskCount);
}
static void ObserveAnimateSprite(struct Sprite*s){row("AfterCallbackBeforeImage",s);AnimateSprite(s);row("AfterImageAffine",s);}
int main(void){
 _Static_assert(sizeof(union AnimCmd)==4,"native image-command scalar representation");_Static_assert(sizeof(struct OamData)==8,"native OAM scalar representation");
 assert((uintptr_t)DestroyAnimSprite<=UINT32_MAX); /* Explicit low-address -no-pie admission for literal u32 callback storage. */
 const unsigned waits[2]={60,135};
 for(u8 actor=0;actor<4;actor++)for(u8 k=0;k<2;k++){
  current_case=actor*2+k;current_wait=waits[k];current_frame=0;memset(gSprites,0,sizeof gSprites);memset(sAffineAnimStates,0,sizeof sAffineAnimStates);memset(gOamMatrices,0,sizeof gOamMatrices);memset(gBattleAnimArgs,0,sizeof gBattleAnimArgs);
  matrix_frees=bios_calls=0;gAffineAnimsDisabled=FALSE;gAnimVisualTaskCount=1;gBattleAnimAttacker=gBattleAnimTarget=actor;gBattleAnimArgs[0]=k?24:-24;gBattleAnimArgs[1]=k?24:-24;gBattleAnimArgs[2]=current_wait;
  struct Sprite*s=&gSprites[0];s->inUse=TRUE;s->usingSheet=TRUE;s->sheetTileStart=100;s->anims=sConversion2AnimTable;s->affineAnims=sConversionAffineAnimTable;s->callback=AnimConversion2;s->animBeginning=TRUE;s->affineAnimBeginning=TRUE;s->oam.affineMode=ST_OAM_AFFINE_DOUBLE;s->oam.objMode=ST_OAM_OBJ_BLEND;s->oam.matrixNum=0;s->x=xy[actor][2];s->y=xy[actor][3];
  AffineAnimStateReset(0);row("AdmittedCreatedSprite",s);
  while(s->inUse){assert(++current_frame<200);row("BeforeCallback",s);AnimateSprites();row("AfterSpriteLoop",s);}
  assert(matrix_frees==1&&gAnimVisualTaskCount==0);
 }
 return 0;
}
