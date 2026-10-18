/* Original macro-line dependency closure; inherited definitions are admitted. */
#define ABILITYEFFECT_ABSORBING                  3
#ifndef ABILITY_COMPOUND_EYES
#define ABILITY_COMPOUND_EYES 14
#endif
#ifndef ABILITY_HUSTLE
#define ABILITY_HUSTLE 55
#endif
#ifndef ABILITY_LEVITATE
#define ABILITY_LEVITATE 26
#endif
#ifndef ABILITY_SAND_VEIL
#define ABILITY_SAND_VEIL 8
#endif
#ifndef ABILITY_WONDER_GUARD
#define ABILITY_WONDER_GUARD 25
#endif
#ifndef ACC_CURR_MOVE
#define ACC_CURR_MOVE 0
#endif
#ifndef BATTLE_TYPE_DOUBLE
#define BATTLE_TYPE_DOUBLE             (1 << 0)
#endif
#ifndef BATTLE_TYPE_FIRST_BATTLE
#define BATTLE_TYPE_FIRST_BATTLE       (1 << 4)
#endif
#ifndef BATTLE_TYPE_POKEDUDE
#define BATTLE_TYPE_POKEDUDE           (1 << 16) // Used in pokeemerald as BATTLE_TYPE_DOME.
#endif
#ifndef B_MSG_AVOIDED_ATK
#define B_MSG_AVOIDED_ATK  2
#endif
#ifndef B_MSG_AVOIDED_DMG
#define B_MSG_AVOIDED_DMG  3
#endif
#ifndef B_MSG_GROUND_MISS
#define B_MSG_GROUND_MISS  4
#endif
#ifndef B_MSG_MISSED
#define B_MSG_MISSED       0
#endif
#ifndef B_MSG_PROTECTED
#define B_MSG_PROTECTED    1
#endif
#ifndef B_SIDE_PLAYER
#define B_SIDE_PLAYER     0
#endif
#ifndef B_WEATHER_RAIN
#define B_WEATHER_RAIN                (B_WEATHER_RAIN_TEMPORARY | B_WEATHER_RAIN_DOWNPOUR | B_WEATHER_RAIN_PERMANENT)
#endif
#ifndef B_WEATHER_RAIN_DOWNPOUR
#define B_WEATHER_RAIN_DOWNPOUR       (1 << 1)  // unused
#endif
#ifndef B_WEATHER_RAIN_PERMANENT
#define B_WEATHER_RAIN_PERMANENT      (1 << 2)
#endif
#ifndef B_WEATHER_RAIN_TEMPORARY
#define B_WEATHER_RAIN_TEMPORARY      (1 << 0)
#endif
#ifndef B_WEATHER_SANDSTORM
#define B_WEATHER_SANDSTORM           (B_WEATHER_SANDSTORM_TEMPORARY | B_WEATHER_SANDSTORM_PERMANENT)
#endif
#ifndef B_WEATHER_SANDSTORM_PERMANENT
#define B_WEATHER_SANDSTORM_PERMANENT (1 << 4)
#endif
#ifndef B_WEATHER_SANDSTORM_TEMPORARY
#define B_WEATHER_SANDSTORM_TEMPORARY (1 << 3)
#endif
#ifndef B_WEATHER_SUN
#define B_WEATHER_SUN                 (B_WEATHER_SUN_TEMPORARY | B_WEATHER_SUN_PERMANENT)
#endif
#ifndef B_WEATHER_SUN_PERMANENT
#define B_WEATHER_SUN_PERMANENT       (1 << 6)
#endif
#ifndef B_WEATHER_SUN_TEMPORARY
#define B_WEATHER_SUN_TEMPORARY       (1 << 5)
#endif
#ifndef DEFAULT_STAT_STAGE
#define DEFAULT_STAT_STAGE 6
#endif
#ifndef EFFECT_ALWAYS_HIT
#define EFFECT_ALWAYS_HIT 17
#endif
#ifndef EFFECT_BIDE
#define EFFECT_BIDE 26
#endif
#ifndef EFFECT_RAZOR_WIND
#define EFFECT_RAZOR_WIND 39
#endif
#ifndef EFFECT_SEMI_INVULNERABLE
#define EFFECT_SEMI_INVULNERABLE 155
#endif
#ifndef EFFECT_SKULL_BASH
#define EFFECT_SKULL_BASH 145
#endif
#ifndef EFFECT_SKY_ATTACK
#define EFFECT_SKY_ATTACK 75
#endif
#ifndef EFFECT_SOLAR_BEAM
#define EFFECT_SOLAR_BEAM 151
#endif
#ifndef EFFECT_THUNDER
#define EFFECT_THUNDER 152
#endif
#ifndef EFFECT_VITAL_THROW
#define EFFECT_VITAL_THROW 78
#endif
#ifndef HITMARKER_CHARGING
#define HITMARKER_CHARGING              (1 << 27)
#endif
#ifndef HITMARKER_DESTINYBOND
#define HITMARKER_DESTINYBOND           (1 << 6)
#endif
#ifndef HITMARKER_GRUDGE
#define HITMARKER_GRUDGE                (1 << 24)
#endif
#ifndef HITMARKER_IGNORE_ON_AIR
#define HITMARKER_IGNORE_ON_AIR         (1 << 16)
#endif
#ifndef HITMARKER_IGNORE_UNDERGROUND
#define HITMARKER_IGNORE_UNDERGROUND    (1 << 17)
#endif
#ifndef HITMARKER_IGNORE_UNDERWATER
#define HITMARKER_IGNORE_UNDERWATER     (1 << 18)
#endif
#ifndef HOLD_EFFECT_EVASION_UP
#define HOLD_EFFECT_EVASION_UP     22
#endif
#define IS_TYPE_PHYSICAL(moveType)(moveType < TYPE_MYSTERY)
#ifndef ITEM_ENIGMA_BERRY
#define ITEM_ENIGMA_BERRY 175
#endif
#ifndef MAX_STAT_STAGE
#define MAX_STAT_STAGE    12
#endif
#ifndef MIN_STAT_STAGE
#define MIN_STAT_STAGE     0
#endif
#ifndef MISS_TYPE
#define MISS_TYPE               6
#endif
#ifndef MOVE_RESULT_DOESNT_AFFECT_FOE
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#endif
#ifndef MOVE_RESULT_FAILED
#define MOVE_RESULT_FAILED             (1 << 5)
#endif
#ifndef MOVE_RESULT_MISSED
#define MOVE_RESULT_MISSED             (1 << 0)
#endif
#ifndef MOVE_RESULT_NOT_VERY_EFFECTIVE
#define MOVE_RESULT_NOT_VERY_EFFECTIVE (1 << 2)
#endif
#ifndef MOVE_RESULT_NO_EFFECT
#define MOVE_RESULT_NO_EFFECT          (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED)
#endif
#ifndef MOVE_RESULT_SUPER_EFFECTIVE
#define MOVE_RESULT_SUPER_EFFECTIVE    (1 << 1)
#endif
#ifndef MOVE_STRUGGLE
#define MOVE_STRUGGLE 165
#endif
#ifndef NO_ACC_CALC
#define NO_ACC_CALC 0xFFFE
#endif
#ifndef NO_ACC_CALC_CHECK_LOCK_ON
#define NO_ACC_CALC_CHECK_LOCK_ON 0xFFFF
#endif
#ifndef STATUS2_DESTINY_BOND
#define STATUS2_DESTINY_BOND          (1 << 25)
#endif
#ifndef STATUS2_FORESIGHT
#define STATUS2_FORESIGHT             (1 << 29)
#endif
#ifndef STATUS3_ALWAYS_HITS
#define STATUS3_ALWAYS_HITS             (1 << 3 | 1 << 4)
#endif
#ifndef STATUS3_ON_AIR
#define STATUS3_ON_AIR                  (1 << 6)
#endif
#ifndef STATUS3_UNDERGROUND
#define STATUS3_UNDERGROUND             (1 << 7)
#endif
#ifndef STATUS3_UNDERWATER
#define STATUS3_UNDERWATER              (1 << 18)
#endif
#ifndef STAT_ACC
#define STAT_ACC     6 // Only in battles.
#endif
#ifndef STAT_EVASION
#define STAT_EVASION 7 // Only in battles.
#endif
#ifndef TYPE_BUG
#define TYPE_BUG            6
#endif
#ifndef TYPE_DARK
#define TYPE_DARK           17
#endif
#ifndef TYPE_DRAGON
#define TYPE_DRAGON         16
#endif
#ifndef TYPE_ELECTRIC
#define TYPE_ELECTRIC       13
#endif
#ifndef TYPE_FIGHTING
#define TYPE_FIGHTING       1
#endif
#ifndef TYPE_FIRE
#define TYPE_FIRE           10
#endif
#ifndef TYPE_FLYING
#define TYPE_FLYING         2
#endif
#ifndef TYPE_GHOST
#define TYPE_GHOST          7
#endif
#ifndef TYPE_GRASS
#define TYPE_GRASS          12
#endif
#ifndef TYPE_GROUND
#define TYPE_GROUND         4
#endif
#ifndef TYPE_ICE
#define TYPE_ICE            15
#endif
#ifndef TYPE_MYSTERY
#define TYPE_MYSTERY        9
#endif
#ifndef TYPE_NORMAL
#define TYPE_NORMAL         0
#endif
#ifndef TYPE_POISON
#define TYPE_POISON         3
#endif
#ifndef TYPE_PSYCHIC
#define TYPE_PSYCHIC        14
#endif
#ifndef TYPE_ROCK
#define TYPE_ROCK           5
#endif
#ifndef TYPE_STEEL
#define TYPE_STEEL          8
#endif
#ifndef TYPE_WATER
#define TYPE_WATER          11
#endif
