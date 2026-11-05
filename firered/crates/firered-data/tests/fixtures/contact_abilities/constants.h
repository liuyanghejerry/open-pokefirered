#define ABILITYEFFECT_ON_DAMAGE                  4
#define ABILITY_COLOR_CHANGE 16
#define ABILITY_CUTE_CHARM 56
#define ABILITY_EFFECT_SPORE 27
#define ABILITY_FLAME_BODY 49
#define ABILITY_OBLIVIOUS 12
#define ABILITY_POISON_POINT 38
#define ABILITY_ROUGH_SKIN 24
#define ABILITY_STATIC 9
#define FLAG_MAKES_CONTACT          (1 << 0)
#define HITMARKER_STATUS_ABILITY_EFFECT (1 << 13)
#define MON_FEMALE     0xFE
#define MON_GENDERLESS 0xFF
#define MON_MALE       0x00
#define MOVE_EFFECT_AFFECTS_USER        (1 << 6) // 64
#define MOVE_EFFECT_BURN                3
#define MOVE_EFFECT_BYTE        3
#define MOVE_EFFECT_PARALYSIS           5
#define MOVE_EFFECT_POISON              2
#define MOVE_POUND 1
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#define MOVE_RESULT_FAILED             (1 << 5)
#define MOVE_RESULT_MISSED             (1 << 0)
#define MOVE_RESULT_NO_EFFECT          (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED)
#define MOVE_STRUGGLE 165
#define STATUS2_INFATUATED_WITH(battler) (gBitTable[battler] << 16)
#define STATUS2_INFATUATION           (1 << 16 | 1 << 17 | 1 << 18 | 1 << 19)  // 4 bits, one for every battler
#define STATUS2_SUBSTITUTE            (1 << 24)
#define TARGET_TURN_DAMAGED ((gSpecialStatuses[gBattlerTarget].physicalDmg != 0 || gSpecialStatuses[gBattlerTarget].specialDmg != 0))
#define TYPE_FIGHTING       1
