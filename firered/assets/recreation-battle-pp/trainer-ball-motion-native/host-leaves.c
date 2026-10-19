/* Explicit bounded allocation/target/GPU leaves; none implement motion math. */
static u8 CreateSprite(const struct SpriteTemplate*t,s16 x,s16 y,u8 priority){assert(!gSprites[1].inUse);memset(&gSprites[1],0,sizeof gSprites[1]);gSprites[1].x=x;gSprites[1].y=y;gSprites[1].inUse=TRUE;created_kind=(unsigned)(t-gBallSpriteTemplates);created_priority=priority;return 1;}
static u8 GetBattlerSpriteCoord(u8 battler,u8 kind){assert(battler==1);assert(kind==BATTLER_COORD_X||kind==BATTLER_COORD_Y);return kind==BATTLER_COORD_X?coord_x:coord_y;}
static void DestroyTask(u8 id){assert(id==0&&gTasks[id].active);gTasks[id].active=FALSE;task_destroys++;}
static void FreeSpriteOamMatrix(struct Sprite*s){assert(s==&gSprites[1]);oam_frees++;}
static void DestroySprite(struct Sprite*s){assert(s==&gSprites[1]&&s->inUse);s->inUse=FALSE;sprite_destroys++;}
static void UpdateOamPriorityInAllHealthboxes(u8 priority){assert(priority==1);oam_priority_updates++;}
/* Unadmitted branches cannot silently generate reference results. */
static void GhostBallDodge(struct Sprite*s){(void)s;abort();}
static void SpriteCB_ThrowBall_TenFrameDelay(struct Sprite*s){(void)s;abort();}
static void StartSpriteAnim(struct Sprite*s,u8 n){(void)s;(void)n;abort();}
static void AnimateBallOpenParticles(s16 x,s16 y,u8 a,u8 b,u8 c){(void)x;(void)y;(void)a;(void)b;(void)c;abort();}
static void LaunchBallFadeMonTask(u8 a,u8 b,u8 c,u8 d){(void)a;(void)b;(void)c;(void)d;abort();}
