#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
#include <stdlib.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int16_t s16;typedef int32_t s32;
#define MAX_BATTLERS_COUNT 4
#define TRUE 1
#define B_SIDE_PLAYER 0
#define STRINGID_SUBSTITUTEDAMAGED 128
#define BUFFER_A 0
#define MSG_DISPLAY 0
#define IS_TYPE_PHYSICAL(t) ((t)<9)
#define REQUEST_HP_BATTLE 42
#define HITMARKER_NO_ANIMATIONS         (1 << 7)
#define HITMARKER_IGNORE_SUBSTITUTE     (1 << 8)
#define HITMARKER_SKIP_DMG_TRACK        (1 << 5)
#define HITMARKER_PASSIVE_DAMAGE        (1 << 20)
#define MOVE_RESULT_MISSED             (1 << 0)
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#define MOVE_RESULT_FAILED             (1 << 5)
#define MOVE_RESULT_NO_EFFECT          (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED)
#define STATUS2_SUBSTITUTE            (1 << 24)
#define BATTLE_TYPE_LINK               (1 << 1)
#define MOVE_TARGET_BOTH                (1 << 3)
#define MOVE_TARGET_FOES_AND_ALLY       (1 << 5)
#define MOVE_TARGET_DEPENDS             (1 << 0)
#define F_DYNAMIC_TYPE_1 (1 << 6)
#define DYNAMIC_TYPE_MASK (F_DYNAMIC_TYPE_1 - 1)
#define MOVE_TRANSFORM 144
#define MOVE_SUBSTITUTE 164
#define MOVE_PAIN_SPLIT 220
#define MOVE_MORNING_SUN 234
#define MOVE_PRESENT 217
#define BS_TARGET                   0
#define BS_ATTACKER                 1
#define STRINGID_PKMNREGAINEDHEALTH 75

struct BattleMon {u16 hp,maxHP;u32 status2;u8 friendship;};
struct Disable {s32 substituteHP;};
struct Special {s32 dmg,physicalDmg,specialDmg;u8 physicalBattlerId,specialBattlerId;};
struct Protect {s32 physicalDmg,specialDmg;u8 physicalBattlerId,specialBattlerId;};
struct BattleMove {u8 target,type;};
struct BattleStruct {u8 dynamicMoveType;};
static struct BattleMon gBattleMons[4];static struct Disable gDisableStructs[4];static struct Special gSpecialStatuses[4];static struct Protect gProtectStructs[4];
static struct BattleMove gBattleMoves[400];static struct BattleStruct battleStruct,*gBattleStruct=&battleStruct;
static struct {u8 animTurn,animTargetsHit;} gBattleScripting;
static struct {u8 playerMonWasDamaged;} gBattleResults;
static u32 gBattleControllerExecFlags,gHitMarker,gBattleTypeFlags,gMoveResultFlags,gTakenDmg[4];static u8 gTakenDmgByBattler[4];
static u8 gBattlerAttacker,gBattlerTarget,gActiveBattler,gBattleCommunication[8];static u16 gCurrentMove,gBattleMovePower;static s32 gBattleMoveDamage,gHpDealt;
static const u32 gBitTable[4]={1,2,4,8};static const u8 *gBattlescriptCurrInstr;static u8 BattleScript_Pausex20[1],BattleScript_SubstituteFade[1];
static unsigned movie_packets,bar_packets,hp_packets,text_packets;static u8 movie_owner,bar_owner,hp_owner,text_owner,hp_request,hp_bytes;static s16 bar_delta;static u16 hp_payload,string_id;
static u8 script[18];
static u16 read16(const u8*p){return p[0]|((u16)p[1]<<8);}
static u32 read32(const u8*p){return read16(p)|((u32)read16(p+2)<<16);}
static u32 *hostptr(const u8*p){assert(read32(p)==1);return &gHitMarker;}
#define T2_READ_16(p) read16(p)
#define T2_READ_32(p) read32(p)
#define T2_READ_PTR(p) hostptr(p)
static u8 GetBattlerForBattleScript(u8 which){assert(which==BS_ATTACKER||which==BS_TARGET);return which==BS_ATTACKER?gBattlerAttacker:gBattlerTarget;}
static u8 GetBattlerSide(u8 b){return b&1;}
static void BattleScriptPush(const u8*p){(void)p;assert(!"uncovered no-animation/no-effect branch");}
static void BattleScriptPushCursor(void){assert(!"uncovered substitute-fade branch");}
static void BtlController_EmitMoveAnimation(u8 buf,u16 move,u8 turn,u16 power,s32 damage,u8 friendship,const struct Disable*d){(void)buf;(void)move;(void)turn;(void)power;(void)damage;(void)friendship;(void)d;movie_packets++;movie_owner=gActiveBattler;}
static void BtlController_EmitHealthBarUpdate(u8 buf,s16 delta){(void)buf;bar_packets++;bar_owner=gActiveBattler;bar_delta=delta;}
static void BtlController_EmitSetMonData(u8 buf,u8 req,u8 mask,unsigned bytes,const void*payload){(void)buf;(void)mask;hp_packets++;hp_owner=gActiveBattler;hp_request=req;hp_bytes=bytes;assert(bytes==2);memcpy(&hp_payload,payload,2);}
static void BtlController_EmitPrintString(u8 buf,u16 id){(void)buf;text_packets++;text_owner=gActiveBattler;string_id=id;}
void MarkBattlerForControllerExec(u8 battlerId);void PrepareStringBattle(u16 stringId,u8 battler);
static void Cmd_attackanimation(void)
{
    if (gBattleControllerExecFlags)
        return;

    if ((gHitMarker & HITMARKER_NO_ANIMATIONS) && (gCurrentMove != MOVE_TRANSFORM && gCurrentMove != MOVE_SUBSTITUTE))
    {
        BattleScriptPush(gBattlescriptCurrInstr + 1);
        gBattlescriptCurrInstr = BattleScript_Pausex20;
        gBattleScripting.animTurn++;
        gBattleScripting.animTargetsHit++;
    }
    else
    {
        if ((gBattleMoves[gCurrentMove].target & MOVE_TARGET_BOTH
            || gBattleMoves[gCurrentMove].target & MOVE_TARGET_FOES_AND_ALLY
            || gBattleMoves[gCurrentMove].target & MOVE_TARGET_DEPENDS)
            && gBattleScripting.animTargetsHit)
        {
            gBattlescriptCurrInstr++;
            return;
        }
        if (!(gMoveResultFlags & MOVE_RESULT_NO_EFFECT))
        {
            gActiveBattler = gBattlerAttacker;

            BtlController_EmitMoveAnimation(BUFFER_A, gCurrentMove, gBattleScripting.animTurn, gBattleMovePower, gBattleMoveDamage, gBattleMons[gBattlerAttacker].friendship, &gDisableStructs[gBattlerAttacker]);
            gBattleScripting.animTurn++;
            gBattleScripting.animTargetsHit++;
            MarkBattlerForControllerExec(gBattlerAttacker);
            gBattlescriptCurrInstr++;
        }
        else
        {
            BattleScriptPush(gBattlescriptCurrInstr + 1);
            gBattlescriptCurrInstr = BattleScript_Pausex20;
        }
    }
}

static void Cmd_waitanimation(void)
{
    if (gBattleControllerExecFlags == 0)
        gBattlescriptCurrInstr++;
}

static void Cmd_healthbarupdate(void)
{
    if (gBattleControllerExecFlags)
        return;

    if (!(gMoveResultFlags & MOVE_RESULT_NO_EFFECT))
    {
        gActiveBattler = GetBattlerForBattleScript(gBattlescriptCurrInstr[1]);

        if (gBattleMons[gActiveBattler].status2 & STATUS2_SUBSTITUTE && gDisableStructs[gActiveBattler].substituteHP && !(gHitMarker & HITMARKER_IGNORE_SUBSTITUTE))
        {
            PrepareStringBattle(STRINGID_SUBSTITUTEDAMAGED, gActiveBattler);
        }
        else
        {
            s16 healthValue;

            s32 currDmg = gBattleMoveDamage;
            s32 maxPossibleDmgValue = 10000; // not present in R/S, ensures that huge damage values don't change sign

            if (currDmg <= maxPossibleDmgValue)
                healthValue = currDmg;
            else
                healthValue = maxPossibleDmgValue;

            BtlController_EmitHealthBarUpdate(BUFFER_A, healthValue);
            MarkBattlerForControllerExec(gActiveBattler);

            if (GetBattlerSide(gActiveBattler) == B_SIDE_PLAYER && gBattleMoveDamage > 0)
                gBattleResults.playerMonWasDamaged = TRUE;
        }
    }

    gBattlescriptCurrInstr += 2;
}

static void Cmd_datahpupdate(void)
{
    u32 moveType;

    if (gBattleControllerExecFlags)
        return;

    if (gBattleStruct->dynamicMoveType == 0)
        moveType = gBattleMoves[gCurrentMove].type;
    else if (!(gBattleStruct->dynamicMoveType & F_DYNAMIC_TYPE_1))
        moveType = gBattleStruct->dynamicMoveType & DYNAMIC_TYPE_MASK;
    else
        moveType = gBattleMoves[gCurrentMove].type;

    if (!(gMoveResultFlags & MOVE_RESULT_NO_EFFECT))
    {
        gActiveBattler = GetBattlerForBattleScript(gBattlescriptCurrInstr[1]);
        if (gBattleMons[gActiveBattler].status2 & STATUS2_SUBSTITUTE && gDisableStructs[gActiveBattler].substituteHP && !(gHitMarker & HITMARKER_IGNORE_SUBSTITUTE))
        {
            if (gDisableStructs[gActiveBattler].substituteHP >= gBattleMoveDamage)
            {
                if (gSpecialStatuses[gActiveBattler].dmg == 0)
                    gSpecialStatuses[gActiveBattler].dmg = gBattleMoveDamage;
                gDisableStructs[gActiveBattler].substituteHP -= gBattleMoveDamage;
                gHpDealt = gBattleMoveDamage;
            }
            else
            {
                if (gSpecialStatuses[gActiveBattler].dmg == 0)
                    gSpecialStatuses[gActiveBattler].dmg = gDisableStructs[gActiveBattler].substituteHP;
                gHpDealt = gDisableStructs[gActiveBattler].substituteHP;
                gDisableStructs[gActiveBattler].substituteHP = 0;
            }
            // check substitute fading
            if (gDisableStructs[gActiveBattler].substituteHP == 0)
            {
                gBattlescriptCurrInstr += 2;
                BattleScriptPushCursor();
                gBattlescriptCurrInstr = BattleScript_SubstituteFade;
                return;
            }
        }
        else
        {
            gHitMarker &= ~HITMARKER_IGNORE_SUBSTITUTE;
            if (gBattleMoveDamage < 0) // hp goes up
            {
                gBattleMons[gActiveBattler].hp -= gBattleMoveDamage;
                if (gBattleMons[gActiveBattler].hp > gBattleMons[gActiveBattler].maxHP)
                    gBattleMons[gActiveBattler].hp = gBattleMons[gActiveBattler].maxHP;

            }
            else // hp goes down
            {
                if (gHitMarker & HITMARKER_SKIP_DMG_TRACK)
                {
                    gHitMarker &= ~HITMARKER_SKIP_DMG_TRACK;
                }
                else
                {
                    gTakenDmg[gActiveBattler] += gBattleMoveDamage;
                    if (gBattlescriptCurrInstr[1] == BS_TARGET)
                        gTakenDmgByBattler[gActiveBattler] = gBattlerAttacker;
                    else
                        gTakenDmgByBattler[gActiveBattler] = gBattlerTarget;
                }

                if (gBattleMons[gActiveBattler].hp > gBattleMoveDamage)
                {
                    gBattleMons[gActiveBattler].hp -= gBattleMoveDamage;
                    gHpDealt = gBattleMoveDamage;
                }
                else
                {
                    gHpDealt = gBattleMons[gActiveBattler].hp;
                    gBattleMons[gActiveBattler].hp = 0;
                }

                if (!gSpecialStatuses[gActiveBattler].dmg && !(gHitMarker & HITMARKER_PASSIVE_DAMAGE))
                    gSpecialStatuses[gActiveBattler].dmg = gHpDealt;

                if (IS_TYPE_PHYSICAL(moveType) && !(gHitMarker & HITMARKER_PASSIVE_DAMAGE) && gCurrentMove != MOVE_PAIN_SPLIT)
                {
                    gProtectStructs[gActiveBattler].physicalDmg = gHpDealt;
                    gSpecialStatuses[gActiveBattler].physicalDmg = gHpDealt;
                    if (gBattlescriptCurrInstr[1] == BS_TARGET)
                    {
                        gProtectStructs[gActiveBattler].physicalBattlerId = gBattlerAttacker;
                        gSpecialStatuses[gActiveBattler].physicalBattlerId = gBattlerAttacker;
                    }
                    else
                    {
                        gProtectStructs[gActiveBattler].physicalBattlerId = gBattlerTarget;
                        gSpecialStatuses[gActiveBattler].physicalBattlerId = gBattlerTarget;
                    }
                }
                else if (!IS_TYPE_PHYSICAL(moveType) && !(gHitMarker & HITMARKER_PASSIVE_DAMAGE))
                {
                    gProtectStructs[gActiveBattler].specialDmg = gHpDealt;
                    gSpecialStatuses[gActiveBattler].specialDmg = gHpDealt;
                    if (gBattlescriptCurrInstr[1] == BS_TARGET)
                    {
                        gProtectStructs[gActiveBattler].specialBattlerId = gBattlerAttacker;
                        gSpecialStatuses[gActiveBattler].specialBattlerId = gBattlerAttacker;
                    }
                    else
                    {
                        gProtectStructs[gActiveBattler].specialBattlerId = gBattlerTarget;
                        gSpecialStatuses[gActiveBattler].specialBattlerId = gBattlerTarget;
                    }
                }
            }
            gHitMarker &= ~HITMARKER_PASSIVE_DAMAGE;
            BtlController_EmitSetMonData(BUFFER_A, REQUEST_HP_BATTLE, 0, sizeof(gBattleMons[gActiveBattler].hp), &gBattleMons[gActiveBattler].hp);
            MarkBattlerForControllerExec(gActiveBattler);
        }
    }
    else
    {
        gActiveBattler = GetBattlerForBattleScript(gBattlescriptCurrInstr[1]);
        if (gSpecialStatuses[gActiveBattler].dmg == 0)
            gSpecialStatuses[gActiveBattler].dmg = 0xFFFF;
    }
    gBattlescriptCurrInstr += 2;
}

static void Cmd_orword(void)
{
    u32 *memWord = T2_READ_PTR(gBattlescriptCurrInstr + 1);
    u32 val = T2_READ_32(gBattlescriptCurrInstr + 5);

    *memWord |= val;
    gBattlescriptCurrInstr += 9;
}

static void Cmd_printstring(void)
{
    if (gBattleControllerExecFlags == 0)
    {
        u16 var = T2_READ_16(gBattlescriptCurrInstr + 1);
        PrepareStringBattle(var, gBattlerAttacker);
        gBattlescriptCurrInstr += 3;
        gBattleCommunication[MSG_DISPLAY] = 1;
    }
}

void MarkBattlerForControllerExec(u8 battlerId)
{
    if (gBattleTypeFlags & BATTLE_TYPE_LINK)
        gBattleControllerExecFlags |= gBitTable[battlerId] << (32 - MAX_BATTLERS_COUNT);
    else
        gBattleControllerExecFlags |= gBitTable[battlerId];
}

void PrepareStringBattle(u16 stringId, u8 battler)
{
    gActiveBattler = battler;
    BtlController_EmitPrintString(BUFFER_A, stringId);
    MarkBattlerForControllerExec(gActiveBattler);
}

static const char*case_name;
static long pc(void){return gBattlescriptCurrInstr-script;}
static void trace(const char*kind,const char*event,long before){
 printf("{\"case\":\"%s\",\"kind\":\"%s\",\"event\":\"%s\",\"pc_before\":%ld,\"pc\":%ld,\"exec\":%u,\"actor\":%u,\"target\":%u,\"hp\":[%u,%u],\"movie_packets\":%u,\"movie_owner\":%u,\"bar_packets\":%u,\"bar_owner\":%u,\"bar_delta\":%d,\"hp_packets\":%u,\"hp_owner\":%u,\"hp_request\":%u,\"hp_bytes\":%u,\"hp_payload\":%u,\"text_packets\":%u,\"text_owner\":%u,\"string_id\":%u,\"hit_marker\":%u}\n",case_name,kind,event,before,pc(),gBattleControllerExecFlags,gBattlerAttacker,gBattlerTarget,gBattleMons[0].hp,gBattleMons[1].hp,movie_packets,movie_owner,bar_packets,bar_owner,bar_delta,hp_packets,hp_owner,hp_request,hp_bytes,hp_payload,text_packets,text_owner,string_id,gHitMarker);
}
static void attempt(const char*name,void(*command)(void)){long before=pc();command();trace("original-command-attempt",name,before);}
static void admit(const char*name){long before=pc();gBattleControllerExecFlags=0;trace("admitted-controller-completion",name,before);}
static void reset(unsigned actor,unsigned target,u8 selector,u16 hp,u16 max,u16 amount){
 memset(gBattleMons,0,sizeof gBattleMons);memset(gDisableStructs,0,sizeof gDisableStructs);memset(gSpecialStatuses,0,sizeof gSpecialStatuses);memset(gProtectStructs,0,sizeof gProtectStructs);memset(&gBattleScripting,0,sizeof gBattleScripting);memset(gBattleCommunication,0,sizeof gBattleCommunication);memset(gBattleMoves,0,sizeof gBattleMoves);
 movie_packets=bar_packets=hp_packets=text_packets=0;movie_owner=bar_owner=hp_owner=text_owner=hp_request=hp_bytes=0;bar_delta=hp_payload=string_id=0;gHitMarker=gBattleTypeFlags=gMoveResultFlags=0;gActiveBattler=0;
 for(unsigned i=0;i<4;i++){gBattleMons[i].hp=100;gBattleMons[i].maxHP=200;gBattleMons[i].friendship=70;}
 gBattlerAttacker=actor;gBattlerTarget=target;gBattleMons[target].hp=hp;gBattleMons[target].maxHP=max;gCurrentMove=actor==target?MOVE_MORNING_SUN:MOVE_PRESENT;gBattleMoves[gCurrentMove].target=16;gBattleMoveDamage=-(s32)amount;
 /* Macro bytes from asm/macros/battle_script.inc, in the exact shared heal order. Address1 is an explicitly mapped host pointer for gHitMarker. */
 u8 bytes[18]={0x9,0xa,0x35,1,0,0,0,0,1,0,0,0xb,selector,0xc,selector,0x10,STRINGID_PKMNREGAINEDHEALTH,0};memcpy(script,bytes,sizeof script);gBattlescriptCurrInstr=script;
 gBattleControllerExecFlags=gBitTable[actor]; /* an admitted, outstanding prior PP/controller packet */
}
int main(void){
 static const struct {u16 hp,max,amount;} profiles[]={{34,148,98},{38,155,103},{147,148,98}};
 for(unsigned actor=0;actor<2;actor++)for(unsigned sel=0;sel<2;sel++)for(unsigned profile=0;profile<3;profile++)for(unsigned retries=0;retries<3;retries++){
  char name[96];snprintf(name,sizeof name,"self-actor%u-selector%u-profile%u-busy-attempts%u",actor,sel,profile,retries);case_name=name;
  u8 selector=sel?BS_ATTACKER:BS_TARGET;reset(actor,actor,selector,profiles[profile].hp,profiles[profile].max,profiles[profile].amount);
  trace("prepared-native-entry","negative-heal-damage-and-prior-packet-busy",pc());
  for(unsigned i=0;i<=retries;i++)attempt("attackanimation-busy",Cmd_attackanimation);
  admit("prior-pp-controller-completed");attempt("attackanimation-admitted",Cmd_attackanimation);
  for(unsigned i=0;i<=retries;i++)attempt("waitanimation-movie-pending",Cmd_waitanimation);
  admit("movie-controller-completed");attempt("waitanimation-admitted",Cmd_waitanimation);attempt("orword-ignore-substitute",Cmd_orword);attempt("healthbarupdate-admitted",Cmd_healthbarupdate);
  for(unsigned i=0;i<=retries;i++)attempt("datahpupdate-bar-pending",Cmd_datahpupdate);
  admit("healthbar-controller-completed");trace("before-command","bar-ack-is-not-a-datahp-execution",pc());attempt("datahpupdate-admitted",Cmd_datahpupdate);
  for(unsigned i=0;i<=retries;i++)attempt("printstring-hp-packet-pending",Cmd_printstring);
  admit("setmondata-hp-controller-completed");attempt("printstring-admitted",Cmd_printstring);admit("text-controller-completed");
 }
 /* A real shared Target-heal command domain, e.g. Present's healing branch;
    does not claim that its earlier random selection was executed here. */
 case_name="prepared-present-target1-actor0";reset(0,1,BS_TARGET,38,155,103);admit("prior-controller-completed");attempt("attackanimation-admitted",Cmd_attackanimation);admit("movie-controller-completed");attempt("waitanimation-admitted",Cmd_waitanimation);attempt("orword-ignore-substitute",Cmd_orword);attempt("healthbarupdate-admitted",Cmd_healthbarupdate);attempt("datahpupdate-bar-pending",Cmd_datahpupdate);admit("healthbar-controller-completed");attempt("datahpupdate-admitted",Cmd_datahpupdate);attempt("printstring-hp-packet-pending",Cmd_printstring);admit("setmondata-hp-controller-completed");attempt("printstring-admitted",Cmd_printstring);
}
