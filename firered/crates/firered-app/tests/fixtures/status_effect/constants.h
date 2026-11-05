#define ABILITY_IMMUNITY 17
#define ABILITY_INSOMNIA 15
#define ABILITY_LIMBER 7
#define ABILITY_MAGMA_ARMOR 40
#define ABILITY_SHIELD_DUST 19
#define ABILITY_SOUNDPROOF 43
#define ABILITY_VITAL_SPIRIT 72
#define ABILITY_WATER_VEIL 41
#define BATTLE_TYPE_POKEDUDE           (1 << 16) // Used in pokeemerald as BATTLE_TYPE_DOME.
#define B_MSG_ABILITY_PREVENTS_ABILITY_STATUS 1
#define B_MSG_ABILITY_PREVENTS_MOVE_STATUS    0
#define B_MSG_STATUSED            0
#define B_MSG_STATUSED_BY_ABILITY 1
#define B_MSG_STATUS_HAD_NO_EFFECT            2
#define B_SIDE_OPPONENT   1
#define B_WEATHER_SUN                 (B_WEATHER_SUN_TEMPORARY | B_WEATHER_SUN_PERMANENT)
#define B_WEATHER_SUN_PERMANENT       (1 << 6)
#define B_WEATHER_SUN_TEMPORARY       (1 << 5)
#define HITMARKER_STATUS_ABILITY_EFFECT (1 << 13)
#define HITMARKER_SYNCHRONISE_EFFECT    (1 << 14)
#define ISO_RANDOMIZE1(val)(RAND_MULT * (val) + 24691)
#define MOVE_EFFECT_AFFECTS_USER        (1 << 6) // 64
#define MOVE_EFFECT_BURN                3
#define MOVE_EFFECT_BYTE        3
#define MOVE_EFFECT_CERTAIN             (1 << 7) // 128
#define MOVE_EFFECT_FREEZE              4
#define MOVE_EFFECT_PARALYSIS           5
#define MOVE_EFFECT_PAYDAY              11
#define MOVE_EFFECT_POISON              2
#define MOVE_EFFECT_SLEEP               1
#define MOVE_EFFECT_STEAL_ITEM          31
#define MOVE_EFFECT_TOXIC               6
#define MOVE_EFFECT_TRI_ATTACK          9
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#define MULTISTRING_CHOOSER     5
#define PRIMARY_STATUS_MOVE_EFFECT      MOVE_EFFECT_TOXIC // All above move effects apply primary status
#define RAND_MULT 1103515245
#define SIDE_STATUS_SAFEGUARD        (1 << 5)
#define STATUS1_BURN             (1 << 4)
#define STATUS1_FREEZE           (1 << 5)
#define STATUS1_PARALYSIS        (1 << 6)
#define STATUS1_POISON           (1 << 3)
#define STATUS1_SLEEP            (1 << 0 | 1 << 1 | 1 << 2) // First 3 bits (Number of turns to sleep)
#define STATUS1_SLEEP_TURN(num)  ((num) << 0) // Just for readability (or if rearranging statuses)
#define STATUS1_TOXIC_POISON     (1 << 7)
#define STATUS2_SUBSTITUTE            (1 << 24)
#define STATUS2_UPROAR                (1 << 4 | 1 << 5 | 1 << 6)
#define TYPE_ELECTRIC       13
#define TYPE_FIRE           10
#define TYPE_GROUND         4
#define TYPE_ICE            15
#define TYPE_POISON         3
#define TYPE_STEEL          8
