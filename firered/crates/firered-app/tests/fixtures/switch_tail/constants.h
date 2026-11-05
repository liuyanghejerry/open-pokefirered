#define ABILITYEFFECT_ATK_SYNCHRONIZE            8
#define ABILITYEFFECT_IMMUNITY                   5
#define ABILITYEFFECT_ON_DAMAGE                  4
#define ABILITYEFFECT_SYNCHRONIZE                7
#define BATTLE_PARTNER(id) ((id) ^ 2)
#define BATTLE_TYPE_DOUBLE             (1 << 0)
#define B_MSG_CURED_PROBLEM     0
#define DEFAULT_STAT_STAGE 6
#define DYNAMIC_TYPE_MASK (F_DYNAMIC_TYPE_1 - 1)
#define EFFECT_ATTACK_DOWN 18
#define EFFECT_BATON_PASS 127
#define EFFECT_CONFUSE_HIT 76
#define EFFECT_HIT 0
#define FALSE 0
#define FLAG_KINGS_ROCK_AFFECTED    (1 << 5)
#define FLAG_MAGIC_COAT_AFFECTED    (1 << 2)
#define FLAG_MAKES_CONTACT          (1 << 0)
#define FLAG_MIRROR_MOVE_AFFECTED   (1 << 4)
#define FLAG_PROTECT_AFFECTED       (1 << 1)
#define F_DYNAMIC_TYPE_1 (1 << 6)
#define GET_MOVE_TYPE(move, typeArg)                                  \
{                                                                     \
    if (gBattleStruct->dynamicMoveType)                               \
        typeArg = gBattleStruct->dynamicMoveType & DYNAMIC_TYPE_MASK; \
    else                                                              \
        typeArg = gBattleMoves[move].type;                            \
}
#define HITMARKER_ATTACKSTRING_PRINTED  (1 << 10)
#define HITMARKER_FAINTED(battler)      (gBitTable[battler] << 28)
#define HITMARKER_NO_ANIMATIONS         (1 << 7)
#define HITMARKER_NO_ATTACKSTRING       (1 << 9)
#define HITMARKER_OBEYS                 (1 << 25)
#define HITMARKER_SWAP_ATTACKER_TARGET  (1 << 12)
#define HITMARKER_UNABLE_TO_USE_MOVE    (1 << 19)
#define HOLD_EFFECT_ATTACK_UP      15
#define HOLD_EFFECT_CHOICE_BAND    29
#define HOLD_EFFECT_CURE_ATTRACT   28
#define HOLD_EFFECT_CURE_BRN        5
#define HOLD_EFFECT_CURE_CONFUSION  8
#define HOLD_EFFECT_CURE_FRZ        6
#define HOLD_EFFECT_CURE_PAR        2
#define HOLD_EFFECT_CURE_PSN        4
#define HOLD_EFFECT_CURE_SLP        3
#define HOLD_EFFECT_CURE_STATUS     9
#define HOLD_EFFECT_FLINCH         30
#define HOLD_EFFECT_LEFTOVERS      43
#define HOLD_EFFECT_RESTORE_HP      1
#define HOLD_EFFECT_RESTORE_PP      7
#define HOLD_EFFECT_RESTORE_STATS  23
#define HOLD_EFFECT_SHELL_BELL     62
#define ISO_RANDOMIZE1(val)(RAND_MULT * (val) + 24691)
#define ITEMEFFECT_KINGSROCK_SHELLBELL          4
#define ITEMEFFECT_MOVE_END                     3
#define ITEM_ENIGMA_BERRY 175
#define ITEM_KINGS_ROCK 187
#define ITEM_NONE 0
#define ITEM_SHELL_BELL 219
#define MAX_MON_MOVES 4
#define MAX_STAT_STAGE    12
#define MOVEEND_ATTACKER_INVISIBLE              8
#define MOVEEND_ATTACKER_VISIBLE                9
#define MOVEEND_CHANGED_ITEMS                   7
#define MOVEEND_CHOICE_MOVE                     6
#define MOVEEND_COUNT                           17
#define MOVEEND_DEFROST                         1
#define MOVEEND_IMMUNITY_ABILITIES              4
#define MOVEEND_ITEM_EFFECTS_ALL                11
#define MOVEEND_KINGSROCK_SHELLBELL             12
#define MOVEEND_MIRROR_MOVE                     15
#define MOVEEND_NEXT_TARGET                     16
#define MOVEEND_ON_DAMAGE_ABILITIES             3
#define MOVEEND_RAGE                            0
#define MOVEEND_SUBSTITUTE                      13
#define MOVEEND_SYNCHRONIZE_ATTACKER            5
#define MOVEEND_SYNCHRONIZE_TARGET              2
#define MOVEEND_TARGET_VISIBLE                  10
#define MOVEEND_UPDATE_LAST_MOVES               14
#define MOVE_BATON_PASS 226
#define MOVE_EFFECT_BYTE        3
#define MOVE_EFFECT_FLINCH              8
#define MOVE_GROWL 45
#define MOVE_NONE 0
#define MOVE_POUND 1
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#define MOVE_RESULT_FAILED             (1 << 5)
#define MOVE_RESULT_MISSED             (1 << 0)
#define MOVE_RESULT_NO_EFFECT          (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED)
#define MOVE_STRUGGLE 165
#define MOVE_TARGET_BOTH                (1 << 3)
#define MOVE_TARGET_SELECTED            0
#define MOVE_TARGET_USER                (1 << 4)
#define MOVE_UNAVAILABLE 0xFFFF
#define MOVE_WATER_PULSE 352
#define MULTISTRING_CHOOSER     5
#define NUM_BATTLE_STATS (NUM_STATS + 2) // includes Accuracy and Evasion
#define NUM_STATS    6
#define RAND_MULT 1103515245
#define STATUS1_ANY              (STATUS1_SLEEP | STATUS1_POISON | STATUS1_BURN | STATUS1_FREEZE | STATUS1_PARALYSIS | STATUS1_TOXIC_POISON)
#define STATUS1_BURN             (1 << 4)
#define STATUS1_FREEZE           (1 << 5)
#define STATUS1_PARALYSIS        (1 << 6)
#define STATUS1_POISON           (1 << 3)
#define STATUS1_PSN_ANY          (STATUS1_POISON | STATUS1_TOXIC_POISON)
#define STATUS1_SLEEP            (1 << 0 | 1 << 1 | 1 << 2) // First 3 bits (Number of turns to sleep)
#define STATUS1_TOXIC_COUNTER    (1 << 8 | 1 << 9 | 1 << 10 | 1 << 11)
#define STATUS1_TOXIC_POISON     (1 << 7)
#define STATUS1_TOXIC_TURN(num)  ((num) << 8)
#define STATUS2_CONFUSION             (1 << 0 | 1 << 1 | 1 << 2)
#define STATUS2_INFATUATION           (1 << 16 | 1 << 17 | 1 << 18 | 1 << 19)  // 4 bits, one for every battler
#define STATUS2_NIGHTMARE             (1 << 27)
#define STATUS2_RAGE                  (1 << 23)
#define STATUS2_SUBSTITUTE            (1 << 24)
#define STATUS3_ON_AIR                  (1 << 6)
#define STATUS3_SEMI_INVULNERABLE       (STATUS3_UNDERGROUND | STATUS3_ON_AIR | STATUS3_UNDERWATER)
#define STATUS3_UNDERGROUND             (1 << 7)
#define STATUS3_UNDERWATER              (1 << 18)
#define STAT_ATK     1
#define STAT_SPATK   4
#define STAT_SPEED   3
#define TARGET_TURN_DAMAGED ((gSpecialStatuses[gBattlerTarget].physicalDmg != 0 || gSpecialStatuses[gBattlerTarget].specialDmg != 0))
#define TRUE  1
#define TYPE_FIRE           10
#define TYPE_NORMAL         0
#define TYPE_WATER          11
enum
{
    REQUEST_ALL_BATTLE,
    REQUEST_SPECIES_BATTLE,
    REQUEST_HELDITEM_BATTLE,
    REQUEST_MOVES_PP_BATTLE,
    REQUEST_MOVE1_BATTLE,
    REQUEST_MOVE2_BATTLE,
    REQUEST_MOVE3_BATTLE,
    REQUEST_MOVE4_BATTLE,
    REQUEST_PP_DATA_BATTLE,
    REQUEST_PPMOVE1_BATTLE,
    REQUEST_PPMOVE2_BATTLE,
    REQUEST_PPMOVE3_BATTLE,
    REQUEST_PPMOVE4_BATTLE,
    REQUEST_UNUSED_13_BATTLE,
    REQUEST_UNUSED_14_BATTLE,
    REQUEST_UNUSED_15_BATTLE,
    REQUEST_UNUSED_16_BATTLE,
    REQUEST_OTID_BATTLE,
    REQUEST_EXP_BATTLE,
    REQUEST_HP_EV_BATTLE,
    REQUEST_ATK_EV_BATTLE,
    REQUEST_DEF_EV_BATTLE,
    REQUEST_SPEED_EV_BATTLE,
    REQUEST_SPATK_EV_BATTLE,
    REQUEST_SPDEF_EV_BATTLE,
    REQUEST_FRIENDSHIP_BATTLE,
    REQUEST_POKERUS_BATTLE,
    REQUEST_MET_LOCATION_BATTLE,
    REQUEST_MET_LEVEL_BATTLE,
    REQUEST_MET_GAME_BATTLE,
    REQUEST_POKEBALL_BATTLE,
    REQUEST_ALL_IVS_BATTLE,
    REQUEST_HP_IV_BATTLE,
    REQUEST_ATK_IV_BATTLE,
    REQUEST_DEF_IV_BATTLE,
    REQUEST_SPEED_IV_BATTLE,
    REQUEST_SPATK_IV_BATTLE,
    REQUEST_SPDEF_IV_BATTLE,
    REQUEST_PERSONALITY_BATTLE,
    REQUEST_CHECKSUM_BATTLE,
    REQUEST_STATUS_BATTLE,
    REQUEST_LEVEL_BATTLE,
    REQUEST_HP_BATTLE,
    REQUEST_MAX_HP_BATTLE,
    REQUEST_ATK_BATTLE,
    REQUEST_DEF_BATTLE,
    REQUEST_SPEED_BATTLE,
    REQUEST_SPATK_BATTLE,
    REQUEST_SPDEF_BATTLE,
    REQUEST_COOL_BATTLE,
    REQUEST_BEAUTY_BATTLE,
    REQUEST_CUTE_BATTLE,
    REQUEST_SMART_BATTLE,
    REQUEST_TOUGH_BATTLE,
    REQUEST_SHEEN_BATTLE,
    REQUEST_COOL_RIBBON_BATTLE,
    REQUEST_BEAUTY_RIBBON_BATTLE,
    REQUEST_CUTE_RIBBON_BATTLE,
    REQUEST_SMART_RIBBON_BATTLE,
    REQUEST_TOUGH_RIBBON_BATTLE,
};
enum { // Values given to the emit functions to choose gBattleBufferA or gBattleBufferB
    BUFFER_A,
    BUFFER_B
};
enum
{
    ITEM_NO_EFFECT,
    ITEM_STATUS_CHANGE,
    ITEM_EFFECT_OTHER,
    ITEM_PP_CHANGE,
    ITEM_HP_CHANGE,
    ITEM_STATS_CHANGE,
};
