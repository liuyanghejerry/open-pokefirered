#define ABILITYEFFECT_ABSORBING                  3
#define ABILITYEFFECT_CHECK_BATTLER_SIDE         13
#define ABILITYEFFECT_CHECK_OTHER_SIDE           12
#define ABILITY_INSOMNIA 15
#define ABILITY_SOUNDPROOF 43
#define ABILITY_VITAL_SPIRIT 72
#define BS_ATTACKER                 1
#define BS_ATTACKER_SIDE            8 // for Cmd_jumpifability
#define BS_NOT_ATTACKER_SIDE        9 // for Cmd_jumpifability
#define BS_TARGET                   0
#define B_MSG_CANT_SLEEP_UPROAR  0
#define B_MSG_PROTECTED    1
#define B_MSG_STAYED_AWAKE_USING 2
#define B_MSG_UPROAR_KEPT_AWAKE  1
#define DEFENDER_IS_PROTECTED ((gProtectStructs[gBattlerTarget].protected) && (gBattleMoves[gCurrentMove].flags & FLAG_PROTECT_AFFECTED))
#define FLAG_PROTECT_AFFECTED       (1 << 1)
#define MISS_TYPE               6
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#define MOVE_RESULT_FAILED             (1 << 5)
#define MOVE_RESULT_MISSED             (1 << 0)
#define MOVE_RESULT_NO_EFFECT          (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED)
#define MULTISTRING_CHOOSER     5
#define NO_ACC_CALC 0xFFFE
#define NO_ACC_CALC_CHECK_LOCK_ON 0xFFFF
#define SIDE_STATUS_SAFEGUARD        (1 << 5)
#define STATUS1_ANY              (STATUS1_SLEEP | STATUS1_POISON | STATUS1_BURN | STATUS1_FREEZE | STATUS1_PARALYSIS | STATUS1_TOXIC_POISON)
#define STATUS1_BURN             (1 << 4)
#define STATUS1_FREEZE           (1 << 5)
#define STATUS1_PARALYSIS        (1 << 6)
#define STATUS1_POISON           (1 << 3)
#define STATUS1_SLEEP            (1 << 0 | 1 << 1 | 1 << 2) // First 3 bits (Number of turns to sleep)
#define STATUS1_TOXIC_POISON     (1 << 7)
#define STATUS2_SUBSTITUTE            (1 << 24)
#define STATUS2_UPROAR                (1 << 4 | 1 << 5 | 1 << 6)
#define STATUS3_ALWAYS_HITS             (1 << 3 | 1 << 4)
#define STATUS3_ON_AIR                  (1 << 6)
#define STATUS3_UNDERGROUND             (1 << 7)
#define STATUS3_UNDERWATER              (1 << 18)
#define STATUS3_YAWN                    (1 << 11 | 1 << 12) // Number of turns to sleep
#define STATUS3_YAWN_TURN(num)          (((num) << 11) & STATUS3_YAWN)
