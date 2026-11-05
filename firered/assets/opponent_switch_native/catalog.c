#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;
#define ARRAY_COUNT(a) (sizeof(a)/sizeof(*(a)))
#ifndef GUARD_CONSTANTS_POKEMON_H
#define GUARD_CONSTANTS_POKEMON_H

// For (Set|Get)(Box)?MonData
#define MON_DATA_PERSONALITY               0
#define MON_DATA_OT_ID                     1
#define MON_DATA_NICKNAME                  2
#define MON_DATA_LANGUAGE                  3
#define MON_DATA_SANITY_IS_BAD_EGG         4
#define MON_DATA_SANITY_HAS_SPECIES        5
#define MON_DATA_SANITY_IS_EGG             6
#define MON_DATA_OT_NAME                   7
#define MON_DATA_MARKINGS                  8
#define MON_DATA_CHECKSUM                  9
#define MON_DATA_ENCRYPT_SEPARATOR        10
#define MON_DATA_SPECIES                  11
#define MON_DATA_HELD_ITEM                12
#define MON_DATA_MOVE1                    13
#define MON_DATA_MOVE2                    14
#define MON_DATA_MOVE3                    15
#define MON_DATA_MOVE4                    16
#define MON_DATA_PP1                      17
#define MON_DATA_PP2                      18
#define MON_DATA_PP3                      19
#define MON_DATA_PP4                      20
#define MON_DATA_PP_BONUSES               21
#define MON_DATA_COOL                     22
#define MON_DATA_BEAUTY                   23
#define MON_DATA_CUTE                     24
#define MON_DATA_EXP                      25
#define MON_DATA_HP_EV                    26
#define MON_DATA_ATK_EV                   27
#define MON_DATA_DEF_EV                   28
#define MON_DATA_SPEED_EV                 29
#define MON_DATA_SPATK_EV                 30
#define MON_DATA_SPDEF_EV                 31
#define MON_DATA_FRIENDSHIP               32
#define MON_DATA_SMART                    33
#define MON_DATA_POKERUS                  34
#define MON_DATA_MET_LOCATION             35
#define MON_DATA_MET_LEVEL                36
#define MON_DATA_MET_GAME                 37
#define MON_DATA_POKEBALL                 38
#define MON_DATA_HP_IV                    39
#define MON_DATA_ATK_IV                   40
#define MON_DATA_DEF_IV                   41
#define MON_DATA_SPEED_IV                 42
#define MON_DATA_SPATK_IV                 43
#define MON_DATA_SPDEF_IV                 44
#define MON_DATA_IS_EGG                   45
#define MON_DATA_ABILITY_NUM              46
#define MON_DATA_TOUGH                    47
#define MON_DATA_SHEEN                    48
#define MON_DATA_OT_GENDER                49
#define MON_DATA_COOL_RIBBON              50
#define MON_DATA_BEAUTY_RIBBON            51
#define MON_DATA_CUTE_RIBBON              52
#define MON_DATA_SMART_RIBBON             53
#define MON_DATA_TOUGH_RIBBON             54
#define MON_DATA_STATUS                   55
#define MON_DATA_LEVEL                    56
#define MON_DATA_HP                       57
#define MON_DATA_MAX_HP                   58
#define MON_DATA_ATK                      59
#define MON_DATA_DEF                      60
#define MON_DATA_SPEED                    61
#define MON_DATA_SPATK                    62
#define MON_DATA_SPDEF                    63
#define MON_DATA_MAIL                     64
#define MON_DATA_SPECIES_OR_EGG           65
#define MON_DATA_IVS                      66
#define MON_DATA_CHAMPION_RIBBON          67
#define MON_DATA_WINNING_RIBBON           68
#define MON_DATA_VICTORY_RIBBON           69
#define MON_DATA_ARTIST_RIBBON            70
#define MON_DATA_EFFORT_RIBBON            71
#define MON_DATA_MARINE_RIBBON            72
#define MON_DATA_LAND_RIBBON              73
#define MON_DATA_SKY_RIBBON               74
#define MON_DATA_COUNTRY_RIBBON           75
#define MON_DATA_NATIONAL_RIBBON          76
#define MON_DATA_EARTH_RIBBON             77
#define MON_DATA_WORLD_RIBBON             78
#define MON_DATA_UNUSED_RIBBONS           79
#define MON_DATA_MODERN_FATEFUL_ENCOUNTER 80
#define MON_DATA_KNOWN_MOVES              81
#define MON_DATA_RIBBON_COUNT             82
#define MON_DATA_RIBBONS                  83
#define MON_DATA_ATK2                     84
#define MON_DATA_DEF2                     85
#define MON_DATA_SPEED2                   86
#define MON_DATA_SPATK2                   87
#define MON_DATA_SPDEF2                   88

// Pokemon types
#define TYPE_NONE           255
#define TYPE_NORMAL         0
#define TYPE_FIGHTING       1
#define TYPE_FLYING         2
#define TYPE_POISON         3
#define TYPE_GROUND         4
#define TYPE_ROCK           5
#define TYPE_BUG            6
#define TYPE_GHOST          7
#define TYPE_STEEL          8
#define TYPE_MYSTERY        9
#define TYPE_FIRE           10
#define TYPE_WATER          11
#define TYPE_GRASS          12
#define TYPE_ELECTRIC       13
#define TYPE_PSYCHIC        14
#define TYPE_ICE            15
#define TYPE_DRAGON         16
#define TYPE_DARK           17
#define NUMBER_OF_MON_TYPES 18

// Pokemon egg groups
#define EGG_GROUP_NONE         0
#define EGG_GROUP_MONSTER      1
#define EGG_GROUP_WATER_1      2
#define EGG_GROUP_BUG          3
#define EGG_GROUP_FLYING       4
#define EGG_GROUP_FIELD        5
#define EGG_GROUP_FAIRY        6
#define EGG_GROUP_GRASS        7
#define EGG_GROUP_HUMAN_LIKE   8
#define EGG_GROUP_WATER_3      9
#define EGG_GROUP_MINERAL      10
#define EGG_GROUP_AMORPHOUS    11
#define EGG_GROUP_WATER_2      12
#define EGG_GROUP_DITTO        13
#define EGG_GROUP_DRAGON       14
#define EGG_GROUP_UNDISCOVERED 15

#define EGG_GROUPS_PER_MON      2

// Pokemon natures
#define NATURE_HARDY    0
#define NATURE_LONELY   1
#define NATURE_BRAVE    2
#define NATURE_ADAMANT  3
#define NATURE_NAUGHTY  4
#define NATURE_BOLD     5
#define NATURE_DOCILE   6
#define NATURE_RELAXED  7
#define NATURE_IMPISH   8
#define NATURE_LAX      9
#define NATURE_TIMID    10
#define NATURE_HASTY    11
#define NATURE_SERIOUS  12
#define NATURE_JOLLY    13
#define NATURE_NAIVE    14
#define NATURE_MODEST   15
#define NATURE_MILD     16
#define NATURE_QUIET    17
#define NATURE_BASHFUL  18
#define NATURE_RASH     19
#define NATURE_CALM     20
#define NATURE_GENTLE   21
#define NATURE_SASSY    22
#define NATURE_CAREFUL  23
#define NATURE_QUIRKY   24
#define NUM_NATURES     25

// Pokemon Stats
#define STAT_HP      0
#define STAT_ATK     1
#define STAT_DEF     2
#define STAT_SPEED   3
#define STAT_SPATK   4
#define STAT_SPDEF   5
#define NUM_STATS    6

#define STAT_ACC     6 // Only in battles.
#define STAT_EVASION 7 // Only in battles.

#define NUM_NATURE_STATS (NUM_STATS - 1) // excludes HP
#define NUM_BATTLE_STATS (NUM_STATS + 2) // includes Accuracy and Evasion

#define MIN_STAT_STAGE     0
#define DEFAULT_STAT_STAGE 6
#define MAX_STAT_STAGE    12

// Shiny odds
#define SHINY_ODDS 8 // Actual probability is SHINY_ODDS/65536

#define MAX_LEVEL 100

#define OT_ID_PLAYER_ID       0
#define OT_ID_PRESET          1
#define OT_ID_RANDOM_NO_SHINY 2

#define MON_GIVEN_TO_PARTY 0
#define MON_GIVEN_TO_PC    1
#define MON_CANT_GIVE      2

#define PLAYER_HAS_TWO_USABLE_MONS 0
#define PLAYER_HAS_ONE_MON         1
#define PLAYER_HAS_ONE_USABLE_MON  2

// Learning moves
#define MON_ALREADY_KNOWS_MOVE 0xFFFE
#define MON_HAS_MAX_MOVES      0xFFFF

#define LEVEL_UP_MOVE_ID   0x01FF
#define LEVEL_UP_MOVE_LV   0xFE00
#define LEVEL_UP_END       0xFFFF

#define MAX_LEVEL_UP_MOVES       20

#define MON_MALE       0x00
#define MON_FEMALE     0xFE
#define MON_GENDERLESS 0xFF

#define FRIENDSHIP_EVENT_GROW_LEVEL           0
#define FRIENDSHIP_EVENT_VITAMIN              1
#define FRIENDSHIP_EVENT_BATTLE_ITEM          2
#define FRIENDSHIP_EVENT_LEAGUE_BATTLE        3
#define FRIENDSHIP_EVENT_LEARN_TMHM           4
#define FRIENDSHIP_EVENT_WALKING              5
#define FRIENDSHIP_EVENT_MASSAGE              6
#define FRIENDSHIP_EVENT_FAINT_SMALL          7
#define FRIENDSHIP_EVENT_FAINT_OUTSIDE_BATTLE 8
#define FRIENDSHIP_EVENT_FAINT_LARGE          9

#define MAX_FRIENDSHIP  255
#define MAX_SHEEN       255
#define MAX_CONDITION   255

#define MAX_PER_STAT_IVS 31
#define MAX_IV_MASK 31
#define USE_RANDOM_IVS (MAX_PER_STAT_IVS + 1)
#define MAX_PER_STAT_EVS 255
#define MAX_TOTAL_EVS 510
#define EV_ITEM_RAISE_LIMIT 100

// Battle move flags
#define FLAG_MAKES_CONTACT          (1 << 0)
#define FLAG_PROTECT_AFFECTED       (1 << 1)
#define FLAG_MAGIC_COAT_AFFECTED    (1 << 2)
#define FLAG_SNATCH_AFFECTED        (1 << 3)
#define FLAG_MIRROR_MOVE_AFFECTED   (1 << 4)
#define FLAG_KINGS_ROCK_AFFECTED    (1 << 5)

// Growth rates
#define GROWTH_MEDIUM_FAST  0
#define GROWTH_ERRATIC      1
#define GROWTH_FLUCTUATING  2
#define GROWTH_MEDIUM_SLOW  3
#define GROWTH_FAST         4
#define GROWTH_SLOW         5

// Body colors for pokedex search
#define BODY_COLOR_RED      0
#define BODY_COLOR_BLUE     1
#define BODY_COLOR_YELLOW   2
#define BODY_COLOR_GREEN    3
#define BODY_COLOR_BLACK    4
#define BODY_COLOR_BROWN    5
#define BODY_COLOR_PURPLE   6
#define BODY_COLOR_GRAY     7
#define BODY_COLOR_WHITE    8
#define BODY_COLOR_PINK     9

// Evolution types
#define EVO_FRIENDSHIP       1  // Pokémon levels up with friendship ≥ 220
#define EVO_FRIENDSHIP_DAY   2  // Pokémon levels up during the day with friendship ≥ 220
#define EVO_FRIENDSHIP_NIGHT 3  // Pokémon levels up at night with friendship ≥ 220
#define EVO_LEVEL            4  // Pokémon reaches the specified level
#define EVO_TRADE            5  // Pokémon is traded
#define EVO_TRADE_ITEM       6  // Pokémon is traded while it's holding the specified item
#define EVO_ITEM             7  // specified item is used on Pokémon
#define EVO_LEVEL_ATK_GT_DEF 8  // Pokémon reaches the specified level with attack > defense
#define EVO_LEVEL_ATK_EQ_DEF 9  // Pokémon reaches the specified level with attack = defense
#define EVO_LEVEL_ATK_LT_DEF 10 // Pokémon reaches the specified level with attack < defense
#define EVO_LEVEL_SILCOON    11 // Pokémon reaches the specified level with a Silcoon personality value
#define EVO_LEVEL_CASCOON    12 // Pokémon reaches the specified level with a Cascoon personality value
#define EVO_LEVEL_NINJASK    13 // Pokémon reaches the specified level (special value for Ninjask)
#define EVO_LEVEL_SHEDINJA   14 // Pokémon reaches the specified level (special value for Shedinja)
#define EVO_BEAUTY           15 // Pokémon levels up with beauty ≥ specified value

#define EVOS_PER_MON 5

#define EVO_MODE_NORMAL     0
#define EVO_MODE_TRADE      1
#define EVO_MODE_ITEM_USE   2
#define EVO_MODE_ITEM_CHECK 3 // If an Everstone is being held, still want to show that the stone *could* be used on that Pokémon to evolve

#define MON_PIC_WIDTH 64
#define MON_PIC_HEIGHT 64
#define MON_PIC_SIZE (MON_PIC_WIDTH * MON_PIC_HEIGHT / 2)

// Most pokemon have 1 frame. There are 2 exceptions:
// - Castform has 4 frames, 1 for each form
// - Deoxys has 2 frames, 1 for each form
#define MAX_MON_PIC_FRAMES 4

// used by ShouldIgnoreDeoxysForm
#define DEOXYS_CHECK_BATTLE_SPRITE      1
#define DEOXYS_CHECK_TRADE_MAIN         3
#define DEOXYS_CHECK_BATTLE_ANIM        5

#endif // GUARD_CONSTANTS_POKEMON_H
#ifndef GUARD_CONSTANTS_BATTLE_H
#define GUARD_CONSTANTS_BATTLE_H

/*
 * A battler may be in one of four positions on the field. The first bit determines
 * what side the battler is on, either the player's side or the opponent's side.
 * The second bit determines what flank the battler is on, either the left or right.
 * Note that the opponent's flanks are drawn corresponding to their perspective, so
 * their right mon appears on the left, and their left mon appears on the right.
 * The battler ID is usually the same as the position, except in the case of link battles.
 *
 *   + ------------------------- +
 *   |           Opponent's side |
 *   |            Right    Left  |
 *   |              3       1    |
 *   |                           |
 *   | Player's side             |
 *   |  Left   Right             |
 *   |   0       2               |
 *   ----------------------------+
 *   |                           |
 *   |                           |
 *   +---------------------------+
 */

#define MAX_BATTLERS_COUNT  4

#define B_POSITION_PLAYER_LEFT        0
#define B_POSITION_OPPONENT_LEFT      1
#define B_POSITION_PLAYER_RIGHT       2
#define B_POSITION_OPPONENT_RIGHT     3

// These macros can be used with either battler ID or positions to get the partner or the opposite mon
#define BATTLE_OPPOSITE(id) ((id) ^ 1)
#define BATTLE_PARTNER(id) ((id) ^ 2)

#define B_SIDE_PLAYER     0
#define B_SIDE_OPPONENT   1

#define B_FLANK_LEFT 0
#define B_FLANK_RIGHT 1

#define BIT_SIDE        1
#define BIT_FLANK       2

// Battle Type Flags
#define BATTLE_TYPE_DOUBLE             (1 << 0)
#define BATTLE_TYPE_LINK               (1 << 1)
#define BATTLE_TYPE_IS_MASTER          (1 << 2) // In not-link battles, it's always set.
#define BATTLE_TYPE_TRAINER            (1 << 3)
#define BATTLE_TYPE_FIRST_BATTLE       (1 << 4)
#define BATTLE_TYPE_LINK_IN_BATTLE     (1 << 5) // Set on battle entry, cleared on exit. Checked rarely
#define BATTLE_TYPE_MULTI              (1 << 6)
#define BATTLE_TYPE_SAFARI             (1 << 7)
#define BATTLE_TYPE_BATTLE_TOWER       (1 << 8)
#define BATTLE_TYPE_OLD_MAN_TUTORIAL   (1 << 9) // Used in pokeemerald as BATTLE_TYPE_WALLY_TUTORIAL.
#define BATTLE_TYPE_ROAMER             (1 << 10)
#define BATTLE_TYPE_EREADER_TRAINER    (1 << 11)
#define BATTLE_TYPE_KYOGRE_GROUDON     (1 << 12)
#define BATTLE_TYPE_LEGENDARY          (1 << 13)
#define BATTLE_TYPE_GHOST_UNVEILED     (1 << 13) // Re-use of BATTLE_TYPE_LEGENDARY, when combined with BATTLE_TYPE_GHOST
#define BATTLE_TYPE_REGI               (1 << 14)
#define BATTLE_TYPE_GHOST              (1 << 15) // Used in pokeemerald as BATTLE_TYPE_TWO_OPPONENTS.
#define BATTLE_TYPE_POKEDUDE           (1 << 16) // Used in pokeemerald as BATTLE_TYPE_DOME.
#define BATTLE_TYPE_WILD_SCRIPTED      (1 << 17) // Used in pokeemerald as BATTLE_TYPE_PALACE.
#define BATTLE_TYPE_LEGENDARY_FRLG     (1 << 18) // Used in pokeemerald as BATTLE_TYPE_ARENA.
#define BATTLE_TYPE_TRAINER_TOWER      (1 << 19) // Used in pokeemerald as BATTLE_TYPE_FACTORY.

#define IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE(flags) ((flags) & BATTLE_TYPE_GHOST && !((flags) & BATTLE_TYPE_GHOST_UNVEILED))
#define IS_BATTLE_TYPE_GHOST_WITH_SCOPE(flags) ((flags) & BATTLE_TYPE_GHOST && (flags) & BATTLE_TYPE_GHOST_UNVEILED)

#define RIVAL_BATTLE_HEAL_AFTER  1
#define RIVAL_BATTLE_TUTORIAL    3

// Battle Outcome defines
#define B_OUTCOME_WON                  1
#define B_OUTCOME_LOST                 2
#define B_OUTCOME_DREW                 3
#define B_OUTCOME_RAN                  4
#define B_OUTCOME_PLAYER_TELEPORTED    5
#define B_OUTCOME_MON_FLED             6
#define B_OUTCOME_CAUGHT               7
#define B_OUTCOME_NO_SAFARI_BALLS      8
#define B_OUTCOME_FORFEITED            9
#define B_OUTCOME_MON_TELEPORTED       10
#define B_OUTCOME_LINK_BATTLE_RAN      (1 << 7) // 128

// Non-volatile status conditions
// These persist remain outside of battle and after switching out
#define STATUS1_NONE             0
#define STATUS1_SLEEP            (1 << 0 | 1 << 1 | 1 << 2) // First 3 bits (Number of turns to sleep)
#define STATUS1_SLEEP_TURN(num)  ((num) << 0) // Just for readability (or if rearranging statuses)
#define STATUS1_POISON           (1 << 3)
#define STATUS1_BURN             (1 << 4)
#define STATUS1_FREEZE           (1 << 5)
#define STATUS1_PARALYSIS        (1 << 6)
#define STATUS1_TOXIC_POISON     (1 << 7)
#define STATUS1_TOXIC_COUNTER    (1 << 8 | 1 << 9 | 1 << 10 | 1 << 11)
#define STATUS1_TOXIC_TURN(num)  ((num) << 8)
#define STATUS1_PSN_ANY          (STATUS1_POISON | STATUS1_TOXIC_POISON)
#define STATUS1_ANY              (STATUS1_SLEEP | STATUS1_POISON | STATUS1_BURN | STATUS1_FREEZE | STATUS1_PARALYSIS | STATUS1_TOXIC_POISON)

// Volatile status ailments
// These are removed after exiting the battle or switching out
#define STATUS2_CONFUSION             (1 << 0 | 1 << 1 | 1 << 2)
#define STATUS2_CONFUSION_TURN(num)   ((num) << 0)
#define STATUS2_FLINCHED              (1 << 3)
#define STATUS2_UPROAR                (1 << 4 | 1 << 5 | 1 << 6)
#define STATUS2_UPROAR_TURN(num)      ((num) << 4)
#define STATUS2_UNUSED                (1 << 7)
#define STATUS2_BIDE                  (1 << 8 | 1 << 9)
#define STATUS2_BIDE_TURN(num)        (((num) << 8) & STATUS2_BIDE)
#define STATUS2_LOCK_CONFUSE          (1 << 10 | 1 << 11) // e.g. Thrash
#define STATUS2_LOCK_CONFUSE_TURN(num)((num) << 10)
#define STATUS2_MULTIPLETURNS         (1 << 12)
#define STATUS2_WRAPPED               (1 << 13 | 1 << 14 | 1 << 15)
#define STATUS2_WRAPPED_TURN(num)     ((num) << 13)
#define STATUS2_INFATUATION           (1 << 16 | 1 << 17 | 1 << 18 | 1 << 19)  // 4 bits, one for every battler
#define STATUS2_INFATUATED_WITH(battler) (gBitTable[battler] << 16)
#define STATUS2_FOCUS_ENERGY          (1 << 20)
#define STATUS2_TRANSFORMED           (1 << 21)
#define STATUS2_RECHARGE              (1 << 22)
#define STATUS2_RAGE                  (1 << 23)
#define STATUS2_SUBSTITUTE            (1 << 24)
#define STATUS2_DESTINY_BOND          (1 << 25)
#define STATUS2_ESCAPE_PREVENTION     (1 << 26)
#define STATUS2_NIGHTMARE             (1 << 27)
#define STATUS2_CURSED                (1 << 28)
#define STATUS2_FORESIGHT             (1 << 29)
#define STATUS2_DEFENSE_CURL          (1 << 30)
#define STATUS2_TORMENT               (1 << 31)

// Seems like per-battler statuses. Not quite sure how to categorize these
#define STATUS3_LEECHSEED_BATTLER       (1 << 0 | 1 << 1) // The battler to receive HP from Leech Seed
#define STATUS3_LEECHSEED               (1 << 2)
#define STATUS3_ALWAYS_HITS             (1 << 3 | 1 << 4)
#define STATUS3_ALWAYS_HITS_TURN(num)   (((num) << 3) & STATUS3_ALWAYS_HITS) // "Always Hits" is set as a 2 turn timer, i.e. next turn is the last turn when it's active
#define STATUS3_PERISH_SONG             (1 << 5)
#define STATUS3_ON_AIR                  (1 << 6)
#define STATUS3_UNDERGROUND             (1 << 7)
#define STATUS3_MINIMIZED               (1 << 8)
#define STATUS3_CHARGED_UP              (1 << 9)
#define STATUS3_ROOTED                  (1 << 10)
#define STATUS3_YAWN                    (1 << 11 | 1 << 12) // Number of turns to sleep
#define STATUS3_YAWN_TURN(num)          (((num) << 11) & STATUS3_YAWN)
#define STATUS3_IMPRISONED_OTHERS       (1 << 13)
#define STATUS3_GRUDGE                  (1 << 14)
#define STATUS3_CANT_SCORE_A_CRIT       (1 << 15)
#define STATUS3_MUDSPORT                (1 << 16)
#define STATUS3_WATERSPORT              (1 << 17)
#define STATUS3_UNDERWATER              (1 << 18)
#define STATUS3_INTIMIDATE_POKES        (1 << 19)
#define STATUS3_TRACE                   (1 << 20)
#define STATUS3_SEMI_INVULNERABLE       (STATUS3_UNDERGROUND | STATUS3_ON_AIR | STATUS3_UNDERWATER)

// Not really sure what a "hitmarker" is.
#define HITMARKER_WAKE_UP_CLEAR         (1 << 4) // Cleared when waking up. Never set or checked.
#define HITMARKER_SKIP_DMG_TRACK        (1 << 5)
#define HITMARKER_DESTINYBOND           (1 << 6)
#define HITMARKER_NO_ANIMATIONS         (1 << 7)
#define HITMARKER_IGNORE_SUBSTITUTE     (1 << 8)
#define HITMARKER_NO_ATTACKSTRING       (1 << 9)
#define HITMARKER_ATTACKSTRING_PRINTED  (1 << 10)
#define HITMARKER_NO_PPDEDUCT           (1 << 11)
#define HITMARKER_SWAP_ATTACKER_TARGET  (1 << 12)
#define HITMARKER_STATUS_ABILITY_EFFECT (1 << 13)
#define HITMARKER_SYNCHRONISE_EFFECT    (1 << 14)
#define HITMARKER_RUN                   (1 << 15)
#define HITMARKER_IGNORE_ON_AIR         (1 << 16)
#define HITMARKER_IGNORE_UNDERGROUND    (1 << 17)
#define HITMARKER_IGNORE_UNDERWATER     (1 << 18)
#define HITMARKER_UNABLE_TO_USE_MOVE    (1 << 19)
#define HITMARKER_PASSIVE_DAMAGE        (1 << 20)
#define HITMARKER_DISOBEDIENT_MOVE      (1 << 21)
#define HITMARKER_PLAYER_FAINTED        (1 << 22)
#define HITMARKER_ALLOW_NO_PP           (1 << 23)
#define HITMARKER_GRUDGE                (1 << 24)
#define HITMARKER_OBEYS                 (1 << 25)
#define HITMARKER_NEVER_SET             (1 << 26) // Cleared as part of a large group. Never set or checked
#define HITMARKER_CHARGING              (1 << 27)
#define HITMARKER_FAINTED(battler)      (gBitTable[battler] << 28)
#define HITMARKER_FAINTED2(battler)     ((1 << 28) << battler)

// Per-side statuses that affect an entire party
#define SIDE_STATUS_REFLECT          (1 << 0)
#define SIDE_STATUS_LIGHTSCREEN      (1 << 1)
#define SIDE_STATUS_X4               (1 << 2)
#define SIDE_STATUS_SPIKES           (1 << 4)
#define SIDE_STATUS_SAFEGUARD        (1 << 5)
#define SIDE_STATUS_FUTUREATTACK     (1 << 6)
#define SIDE_STATUS_MIST             (1 << 8)
#define SIDE_STATUS_SPIKES_DAMAGED   (1 << 9)

// Flags describing move's result
#define MOVE_RESULT_MISSED             (1 << 0)
#define MOVE_RESULT_SUPER_EFFECTIVE    (1 << 1)
#define MOVE_RESULT_NOT_VERY_EFFECTIVE (1 << 2)
#define MOVE_RESULT_DOESNT_AFFECT_FOE  (1 << 3)
#define MOVE_RESULT_ONE_HIT_KO         (1 << 4)
#define MOVE_RESULT_FAILED             (1 << 5)
#define MOVE_RESULT_FOE_ENDURED        (1 << 6)
#define MOVE_RESULT_FOE_HUNG_ON        (1 << 7)
#define MOVE_RESULT_NO_EFFECT          (MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED)

// Battle Weather flags
#define B_WEATHER_RAIN_TEMPORARY      (1 << 0)
#define B_WEATHER_RAIN_DOWNPOUR       (1 << 1)  // unused
#define B_WEATHER_RAIN_PERMANENT      (1 << 2)
#define B_WEATHER_RAIN                (B_WEATHER_RAIN_TEMPORARY | B_WEATHER_RAIN_DOWNPOUR | B_WEATHER_RAIN_PERMANENT)
#define B_WEATHER_SANDSTORM_TEMPORARY (1 << 3)
#define B_WEATHER_SANDSTORM_PERMANENT (1 << 4)
#define B_WEATHER_SANDSTORM           (B_WEATHER_SANDSTORM_TEMPORARY | B_WEATHER_SANDSTORM_PERMANENT)
#define B_WEATHER_SUN_TEMPORARY       (1 << 5)
#define B_WEATHER_SUN_PERMANENT       (1 << 6)
#define B_WEATHER_SUN                 (B_WEATHER_SUN_TEMPORARY | B_WEATHER_SUN_PERMANENT)
#define B_WEATHER_HAIL_TEMPORARY      (1 << 7)
#define B_WEATHER_HAIL                (B_WEATHER_HAIL_TEMPORARY)
#define B_WEATHER_ANY                 (B_WEATHER_RAIN | B_WEATHER_SANDSTORM | B_WEATHER_SUN | B_WEATHER_HAIL)

// Move Effects
#define MOVE_EFFECT_SLEEP               1
#define MOVE_EFFECT_POISON              2
#define MOVE_EFFECT_BURN                3
#define MOVE_EFFECT_FREEZE              4
#define MOVE_EFFECT_PARALYSIS           5
#define MOVE_EFFECT_TOXIC               6
#define PRIMARY_STATUS_MOVE_EFFECT      MOVE_EFFECT_TOXIC // All above move effects apply primary status
#define MOVE_EFFECT_CONFUSION           7
#define MOVE_EFFECT_FLINCH              8
#define MOVE_EFFECT_TRI_ATTACK          9
#define MOVE_EFFECT_UPROAR              10
#define MOVE_EFFECT_PAYDAY              11
#define MOVE_EFFECT_CHARGING            12
#define MOVE_EFFECT_WRAP                13
#define MOVE_EFFECT_RECOIL_25           14
#define MOVE_EFFECT_ATK_PLUS_1          15
#define MOVE_EFFECT_DEF_PLUS_1          16
#define MOVE_EFFECT_SPD_PLUS_1          17
#define MOVE_EFFECT_SP_ATK_PLUS_1       18
#define MOVE_EFFECT_SP_DEF_PLUS_1       19
#define MOVE_EFFECT_ACC_PLUS_1          20
#define MOVE_EFFECT_EVS_PLUS_1          21
#define MOVE_EFFECT_ATK_MINUS_1         22
#define MOVE_EFFECT_DEF_MINUS_1         23
#define MOVE_EFFECT_SPD_MINUS_1         24
#define MOVE_EFFECT_SP_ATK_MINUS_1      25
#define MOVE_EFFECT_SP_DEF_MINUS_1      26
#define MOVE_EFFECT_ACC_MINUS_1         27
#define MOVE_EFFECT_EVS_MINUS_1         28
#define MOVE_EFFECT_RECHARGE            29
#define MOVE_EFFECT_RAGE                30
#define MOVE_EFFECT_STEAL_ITEM          31
#define MOVE_EFFECT_PREVENT_ESCAPE      32
#define MOVE_EFFECT_NIGHTMARE           33
#define MOVE_EFFECT_ALL_STATS_UP        34
#define MOVE_EFFECT_RAPIDSPIN           35
#define MOVE_EFFECT_REMOVE_PARALYSIS    36
#define MOVE_EFFECT_ATK_DEF_DOWN        37
#define MOVE_EFFECT_RECOIL_33           38
#define MOVE_EFFECT_ATK_PLUS_2          39
#define MOVE_EFFECT_DEF_PLUS_2          40
#define MOVE_EFFECT_SPD_PLUS_2          41
#define MOVE_EFFECT_SP_ATK_PLUS_2       42
#define MOVE_EFFECT_SP_DEF_PLUS_2       43
#define MOVE_EFFECT_ACC_PLUS_2          44
#define MOVE_EFFECT_EVS_PLUS_2          45
#define MOVE_EFFECT_ATK_MINUS_2         46
#define MOVE_EFFECT_DEF_MINUS_2         47
#define MOVE_EFFECT_SPD_MINUS_2         48
#define MOVE_EFFECT_SP_ATK_MINUS_2      49
#define MOVE_EFFECT_SP_DEF_MINUS_2      50
#define MOVE_EFFECT_ACC_MINUS_2         51
#define MOVE_EFFECT_EVS_MINUS_2         52
#define MOVE_EFFECT_THRASH              53
#define MOVE_EFFECT_KNOCK_OFF           54
#define MOVE_EFFECT_NOTHING_37          55
#define MOVE_EFFECT_NOTHING_38          56
#define MOVE_EFFECT_NOTHING_39          57
#define MOVE_EFFECT_NOTHING_3A          58
#define MOVE_EFFECT_SP_ATK_TWO_DOWN     59
#define NUM_MOVE_EFFECTS                60

#define MOVE_EFFECT_AFFECTS_USER        (1 << 6) // 64
#define MOVE_EFFECT_CERTAIN             (1 << 7) // 128

// Battle terrain defines for gBattleTerrain.
#define BATTLE_TERRAIN_GRASS        0
#define BATTLE_TERRAIN_LONG_GRASS   1
#define BATTLE_TERRAIN_SAND         2
#define BATTLE_TERRAIN_UNDERWATER   3
#define BATTLE_TERRAIN_WATER        4
#define BATTLE_TERRAIN_POND         5
#define BATTLE_TERRAIN_MOUNTAIN     6
#define BATTLE_TERRAIN_CAVE         7
#define BATTLE_TERRAIN_BUILDING     8
#define BATTLE_TERRAIN_PLAIN        9
#define BATTLE_TERRAIN_LINK        10
#define BATTLE_TERRAIN_GYM         11
#define BATTLE_TERRAIN_LEADER      12
#define BATTLE_TERRAIN_INDOOR_2    13
#define BATTLE_TERRAIN_INDOOR_1    14
#define BATTLE_TERRAIN_LORELEI     15
#define BATTLE_TERRAIN_BRUNO       16
#define BATTLE_TERRAIN_AGATHA      17
#define BATTLE_TERRAIN_LANCE       18
#define BATTLE_TERRAIN_CHAMPION    19

#define B_WAIT_TIME_LONG  64
#define B_WAIT_TIME_MED   48
#define B_WAIT_TIME_SHORT 32

#define CASTFORM_NORMAL     0
#define CASTFORM_FIRE       1
#define CASTFORM_WATER      2
#define CASTFORM_ICE        3
#define NUM_CASTFORM_FORMS  4
#define CASTFORM_SUBSTITUTE (1 << 7)

#define FLEE_ITEM    1
#define FLEE_ABILITY 2

// Return value for IsRunningFromBattleImpossible.
#define BATTLE_RUN_SUCCESS        0
#define BATTLE_RUN_FORBIDDEN      1
#define BATTLE_RUN_FAILURE        2

// Window Ids for sTextOnWindowsInfo_Normal
#define B_WIN_MSG                 0
#define B_WIN_ACTION_PROMPT       1 // "What will {x} do?"
#define B_WIN_ACTION_MENU         2 // "Fight/Pokémon/Bag/Run" menu
#define B_WIN_MOVE_NAME_1         3 // Top left
#define B_WIN_MOVE_NAME_2         4 // Top right
#define B_WIN_MOVE_NAME_3         5 // Bottom left
#define B_WIN_MOVE_NAME_4         6 // Bottom right
#define B_WIN_PP                  7
#define B_WIN_MOVE_TYPE           8
#define B_WIN_PP_REMAINING        9
#define B_WIN_DUMMY              10
#define B_WIN_SWITCH_PROMPT      11 // "Switch which?"
#define B_WIN_LEVEL_UP_BOX       12
#define B_WIN_LEVEL_UP_BANNER    13
#define B_WIN_YESNO              14
#define B_WIN_VS_PLAYER          15
#define B_WIN_VS_OPPONENT        16
#define B_WIN_VS_MULTI_PLAYER_1  17
#define B_WIN_VS_MULTI_PLAYER_2  18
#define B_WIN_VS_MULTI_PLAYER_3  19
#define B_WIN_VS_MULTI_PLAYER_4  20
#define B_WIN_VS_OUTCOME_DRAW    21
#define B_WIN_VS_OUTCOME_LEFT    22
#define B_WIN_VS_OUTCOME_RIGHT   23
#define B_WIN_OAK_OLD_MAN        24

#define B_TEXT_FLAG_NPC_CONTEXT_FONT    (1 << 6)
#define B_TEXT_FLAG_WINDOW_CLEAR        (1 << 7)

// Indicator for the party summary bar to display an empty slot.
#define HP_EMPTY_SLOT 0xFFFF

#endif // GUARD_CONSTANTS_BATTLE_H
#ifndef GUARD_CONSTANTS_OPPONENTS_H
#define GUARD_CONSTANTS_OPPONENTS_H

#define TRAINER_NONE                               0
// Dummy trainers for all the RS trainer classes
#define TRAINER_AQUA_LEADER                        1
#define TRAINER_AQUA_GRUNT_M                       2
#define TRAINER_AQUA_GRUNT_F                       3
#define TRAINER_RS_AROMA_LADY                      4
#define TRAINER_RS_RUIN_MANIAC                     5
#define TRAINER_INTERVIEWER                        6
#define TRAINER_RS_TUBER_F                         7
#define TRAINER_RS_TUBER_M                         8
#define TRAINER_RS_COOLTRAINER_M                   9
#define TRAINER_RS_COOLTRAINER_F                  10
#define TRAINER_HEX_MANIAC                        11
#define TRAINER_RS_LADY                           12
#define TRAINER_RS_BEAUTY                         13
#define TRAINER_RICH_BOY                          14
#define TRAINER_RS_POKEMANIAC                     15
#define TRAINER_RS_SWIMMER_M                      16
#define TRAINER_RS_BLACK_BELT                     17
#define TRAINER_GUITARIST                         18
#define TRAINER_KINDLER                           19
#define TRAINER_RS_CAMPER                         20
#define TRAINER_BUG_MANIAC                        21
#define TRAINER_RS_PSYCHIC_M                      22
#define TRAINER_RS_PSYCHIC_F                      23
#define TRAINER_RS_GENTLEMAN                      24
#define TRAINER_ELITE_FOUR_SIDNEY                 25
#define TRAINER_ELITE_FOUR_PHOEBE                 26
#define TRAINER_LEADER_ROXANNE                    27
#define TRAINER_LEADER_BRAWLY                     28
#define TRAINER_LEADER_TATE_LIZA                  29
#define TRAINER_SCHOOL_KID_M                      30
#define TRAINER_SCHOOL_KID_F                      31
#define TRAINER_SR_AND_JR                         32
#define TRAINER_POKEFAN_M                         33
#define TRAINER_POKEFAN_F                         34
#define TRAINER_EXPERT_M                          35
#define TRAINER_EXPERT_F                          36
#define TRAINER_RS_YOUNGSTER                      37
#define TRAINER_RS_CHAMPION                       38
#define TRAINER_RS_FISHERMAN                      39
#define TRAINER_CYCLING_TRIATHLETE_M              40
#define TRAINER_CYCLING_TRIATHLETE_F              41
#define TRAINER_RUNNING_TRIATHLETE_M              42
#define TRAINER_RUNNING_TRIATHLETE_F              43
#define TRAINER_SWIMMING_TRIATHLETE_M             44
#define TRAINER_SWIMMING_TRIATHLETE_F             45
#define TRAINER_DRAGON_TAMER                      46
#define TRAINER_RS_BIRD_KEEPER                    47
#define TRAINER_NINJA_BOY                         48
#define TRAINER_BATTLE_GIRL                       49
#define TRAINER_PARASOL_LADY                      50
#define TRAINER_RS_SWIMMER_F                      51
#define TRAINER_RS_PICNICKER                      52
#define TRAINER_RS_TWINS                          53
#define TRAINER_RS_SAILOR                         54
#define TRAINER_BOARDER_M                         55
#define TRAINER_BOARDER_F                         56
#define TRAINER_COLLECTOR                         57
#define TRAINER_WALLY                             58
#define TRAINER_BRENDAN                           59
#define TRAINER_BRENDAN_2                         60
#define TRAINER_BRENDAN_3                         61
#define TRAINER_MAY                               62
#define TRAINER_MAY_2                             63
#define TRAINER_MAY_3                             64
#define TRAINER_RS_PKMN_BREEDER_M                 65
#define TRAINER_RS_PKMN_BREEDER_F                 66
#define TRAINER_RS_PKMN_RANGER_M                  67
#define TRAINER_RS_PKMN_RANGER_F                  68
#define TRAINER_MAGMA_LEADER                      69
#define TRAINER_MAGMA_GRUNT_M                     70
#define TRAINER_MAMGA_GRUNT_F                     71
#define TRAINER_RS_LASS                           72
#define TRAINER_RS_BUG_CATCHER                    73
#define TRAINER_RS_HIKER                          74
#define TRAINER_RS_YOUNG_COUPLE                   75
#define TRAINER_OLD_COUPLE                        76
#define TRAINER_RS_SIS_AND_BRO                    77
#define TRAINER_AQUA_ADMIN_MATT                   78
#define TRAINER_AQUA_ADMIN_SHELLY                 79
#define TRAINER_MAGMA_ADMIN_TABITHA               80
#define TRAINER_MAGMA_ADMIN_COURTNEY              81
#define TRAINER_LEADER_WATTSON                    82
#define TRAINER_LEADER_FLANNERY                   83
#define TRAINER_LEADER_NORMAN                     84
#define TRAINER_LEADER_WINONA                     85
#define TRAINER_LEADER_WALLACE                    86
#define TRAINER_ELITE_FOUR_GLACIA                 87
#define TRAINER_ELITE_FOUR_DRAKE                  88
// Actual FRLG trainers start here
#define TRAINER_YOUNGSTER_BEN                     89
#define TRAINER_YOUNGSTER_CALVIN                  90
#define TRAINER_YOUNGSTER_JOSH                    91
#define TRAINER_YOUNGSTER_TIMMY                   92
#define TRAINER_YOUNGSTER_JOEY                    93
#define TRAINER_YOUNGSTER_DAN                     94
#define TRAINER_YOUNGSTER_CHAD                    95
#define TRAINER_YOUNGSTER_TYLER                   96
#define TRAINER_YOUNGSTER_EDDIE                   97
#define TRAINER_YOUNGSTER_DILLON                  98
#define TRAINER_YOUNGSTER_YASU                    99
#define TRAINER_YOUNGSTER_DAVE                   100
#define TRAINER_YOUNGSTER_BEN_2                  101
#define TRAINER_BUG_CATCHER_RICK                 102
#define TRAINER_BUG_CATCHER_DOUG                 103
#define TRAINER_BUG_CATCHER_SAMMY                104
#define TRAINER_BUG_CATCHER_COLTON               105
#define TRAINER_BUG_CATCHER_GREG                 106
#define TRAINER_BUG_CATCHER_JAMES                107
#define TRAINER_BUG_CATCHER_KENT                 108
#define TRAINER_BUG_CATCHER_ROBBY                109
#define TRAINER_BUG_CATCHER_CALE                 110
#define TRAINER_BUG_CATCHER_KEIGO                111
#define TRAINER_BUG_CATCHER_ELIJAH               112
#define TRAINER_BUG_CATCHER_2                    113
#define TRAINER_BUG_CATCHER_BRENT                114
#define TRAINER_BUG_CATCHER_CONNER               115
#define TRAINER_LASS_JANICE                      116
#define TRAINER_LASS_SALLY                       117
#define TRAINER_LASS_ROBIN                       118
#define TRAINER_LASS_CRISSY                      119
#define TRAINER_LASS_MIRIAM                      120
#define TRAINER_LASS_IRIS                        121
#define TRAINER_LASS_RELI                        122
#define TRAINER_LASS_ALI                         123
#define TRAINER_LASS_2                           124
#define TRAINER_LASS_HALEY                       125
#define TRAINER_LASS_ANN                         126
#define TRAINER_LASS_DAWN                        127
#define TRAINER_LASS_PAIGE                       128
#define TRAINER_LASS_ANDREA                      129
#define TRAINER_LASS_MEGAN                       130
#define TRAINER_LASS_JULIA                       131
#define TRAINER_LASS_KAY                         132
#define TRAINER_LASS_LISA                        133
#define TRAINER_SAILOR_EDMOND                    134
#define TRAINER_SAILOR_TREVOR                    135
#define TRAINER_SAILOR_LEONARD                   136
#define TRAINER_SAILOR_DUNCAN                    137
#define TRAINER_SAILOR_HUEY                      138
#define TRAINER_SAILOR_DYLAN                     139
#define TRAINER_SAILOR_PHILLIP                   140
#define TRAINER_SAILOR_DWAYNE                    141
#define TRAINER_CAMPER_LIAM                      142
#define TRAINER_CAMPER_SHANE                     143
#define TRAINER_CAMPER_ETHAN                     144
#define TRAINER_CAMPER_RICKY                     145
#define TRAINER_CAMPER_JEFF                      146
#define TRAINER_CAMPER_2                         147
#define TRAINER_CAMPER_CHRIS                     148
#define TRAINER_CAMPER_DREW                      149
#define TRAINER_PICNICKER_DIANA                  150
#define TRAINER_PICNICKER_NANCY                  151
#define TRAINER_PICNICKER_ISABELLE               152
#define TRAINER_PICNICKER_KELSEY                 153
#define TRAINER_PICNICKER_ALICIA                 154
#define TRAINER_PICNICKER_CAITLIN                155
#define TRAINER_PICNICKER_HEIDI                  156
#define TRAINER_PICNICKER_CAROL                  157
#define TRAINER_PICNICKER_SOFIA                  158
#define TRAINER_PICNICKER_MARTHA                 159
#define TRAINER_PICNICKER_TINA                   160
#define TRAINER_PICNICKER_HANNAH                 161
#define TRAINER_POKEMANIAC_MARK                  162
#define TRAINER_POKEMANIAC_HERMAN                163
#define TRAINER_POKEMANIAC_COOPER                164
#define TRAINER_POKEMANIAC_STEVE                 165
#define TRAINER_POKEMANIAC_WINSTON               166
#define TRAINER_POKEMANIAC_DAWSON                167
#define TRAINER_POKEMANIAC_ASHTON                168
#define TRAINER_SUPER_NERD_JOVAN                 169
#define TRAINER_SUPER_NERD_MIGUEL                170
#define TRAINER_SUPER_NERD_AIDAN                 171
#define TRAINER_SUPER_NERD_GLENN                 172
#define TRAINER_SUPER_NERD_LESLIE                173
#define TRAINER_SUPER_NERD_1                     174
#define TRAINER_SUPER_NERD_2                     175
#define TRAINER_SUPER_NERD_3                     176
#define TRAINER_SUPER_NERD_ERIK                  177
#define TRAINER_SUPER_NERD_AVERY                 178
#define TRAINER_SUPER_NERD_DEREK                 179
#define TRAINER_SUPER_NERD_ZAC                   180
#define TRAINER_HIKER_MARCOS                     181
#define TRAINER_HIKER_FRANKLIN                   182
#define TRAINER_HIKER_NOB                        183
#define TRAINER_HIKER_WAYNE                      184
#define TRAINER_HIKER_ALAN                       185
#define TRAINER_HIKER_BRICE                      186
#define TRAINER_HIKER_CLARK                      187
#define TRAINER_HIKER_TRENT                      188
#define TRAINER_HIKER_DUDLEY                     189
#define TRAINER_HIKER_ALLEN                      190
#define TRAINER_HIKER_ERIC                       191
#define TRAINER_HIKER_LENNY                      192
#define TRAINER_HIKER_OLIVER                     193
#define TRAINER_HIKER_LUCAS                      194
#define TRAINER_BIKER_JARED                      195
#define TRAINER_BIKER_MALIK                      196
#define TRAINER_BIKER_ERNEST                     197
#define TRAINER_BIKER_ALEX                       198
#define TRAINER_BIKER_LAO                        199
#define TRAINER_BIKER_1                          200
#define TRAINER_BIKER_HIDEO                      201
#define TRAINER_BIKER_RUBEN                      202
#define TRAINER_BIKER_BILLY                      203
#define TRAINER_BIKER_NIKOLAS                    204
#define TRAINER_BIKER_JAXON                      205
#define TRAINER_BIKER_WILLIAM                    206
#define TRAINER_BIKER_LUKAS                      207
#define TRAINER_BIKER_ISAAC                      208
#define TRAINER_BIKER_GERALD                     209
#define TRAINER_BURGLAR_1                        210
#define TRAINER_BURGLAR_2                        211
#define TRAINER_BURGLAR_3                        212
#define TRAINER_BURGLAR_QUINN                    213
#define TRAINER_BURGLAR_RAMON                    214
#define TRAINER_BURGLAR_DUSTY                    215
#define TRAINER_BURGLAR_ARNIE                    216
#define TRAINER_BURGLAR_4                        217
#define TRAINER_BURGLAR_SIMON                    218
#define TRAINER_BURGLAR_LEWIS                    219
#define TRAINER_ENGINEER_BAILY                   220
#define TRAINER_ENGINEER_BRAXTON                 221
#define TRAINER_ENGINEER_BERNIE                  222
#define TRAINER_FISHERMAN_DALE                   223
#define TRAINER_FISHERMAN_BARNY                  224
#define TRAINER_FISHERMAN_NED                    225
#define TRAINER_FISHERMAN_CHIP                   226
#define TRAINER_FISHERMAN_HANK                   227
#define TRAINER_FISHERMAN_ELLIOT                 228
#define TRAINER_FISHERMAN_RONALD                 229
#define TRAINER_FISHERMAN_CLAUDE                 230
#define TRAINER_FISHERMAN_WADE                   231
#define TRAINER_FISHERMAN_NOLAN                  232
#define TRAINER_FISHERMAN_ANDREW                 233
#define TRAINER_SWIMMER_MALE_LUIS                234
#define TRAINER_SWIMMER_MALE_RICHARD             235
#define TRAINER_SWIMMER_MALE_REECE               236
#define TRAINER_SWIMMER_MALE_MATTHEW             237
#define TRAINER_SWIMMER_MALE_DOUGLAS             238
#define TRAINER_SWIMMER_MALE_DAVID               239
#define TRAINER_SWIMMER_MALE_TONY                240
#define TRAINER_SWIMMER_MALE_AXLE                241
#define TRAINER_SWIMMER_MALE_BARRY               242
#define TRAINER_SWIMMER_MALE_DEAN                243
#define TRAINER_SWIMMER_MALE_DARRIN              244
#define TRAINER_SWIMMER_MALE_SPENCER             245
#define TRAINER_SWIMMER_MALE_JACK                246
#define TRAINER_SWIMMER_MALE_JEROME              247
#define TRAINER_SWIMMER_MALE_ROLAND              248
#define TRAINER_CUE_BALL_KOJI                    249
#define TRAINER_CUE_BALL_LUKE                    250
#define TRAINER_CUE_BALL_CAMRON                  251
#define TRAINER_CUE_BALL_RAUL                    252
#define TRAINER_CUE_BALL_ISAIAH                  253
#define TRAINER_CUE_BALL_ZEEK                    254
#define TRAINER_CUE_BALL_JAMAL                   255
#define TRAINER_CUE_BALL_COREY                   256
#define TRAINER_CUE_BALL_CHASE                   257
#define TRAINER_GAMER_HUGO                       258
#define TRAINER_GAMER_JASPER                     259
#define TRAINER_GAMER_DIRK                       260
#define TRAINER_GAMER_DARIAN                     261
#define TRAINER_GAMER_STAN                       262
#define TRAINER_GAMER_1                          263
#define TRAINER_GAMER_RICH                       264
#define TRAINER_BEAUTY_BRIDGET                   265
#define TRAINER_BEAUTY_TAMIA                     266
#define TRAINER_BEAUTY_LORI                      267
#define TRAINER_BEAUTY_LOLA                      268
#define TRAINER_BEAUTY_SHEILA                    269
#define TRAINER_SWIMMER_FEMALE_TIFFANY           270
#define TRAINER_SWIMMER_FEMALE_NORA              271
#define TRAINER_SWIMMER_FEMALE_MELISSA           272
#define TRAINER_BEAUTY_GRACE                     273
#define TRAINER_BEAUTY_OLIVIA                    274
#define TRAINER_BEAUTY_LAUREN                    275
#define TRAINER_SWIMMER_FEMALE_ANYA              276
#define TRAINER_SWIMMER_FEMALE_ALICE             277
#define TRAINER_SWIMMER_FEMALE_CONNIE            278
#define TRAINER_SWIMMER_FEMALE_SHIRLEY           279
#define TRAINER_PSYCHIC_JOHAN                    280
#define TRAINER_PSYCHIC_TYRON                    281
#define TRAINER_PSYCHIC_CAMERON                  282
#define TRAINER_PSYCHIC_PRESTON                  283
#define TRAINER_ROCKER_RANDALL                   284
#define TRAINER_ROCKER_LUCA                      285
#define TRAINER_JUGGLER_DALTON                   286
#define TRAINER_JUGGLER_NELSON                   287
#define TRAINER_JUGGLER_KIRK                     288
#define TRAINER_JUGGLER_SHAWN                    289
#define TRAINER_JUGGLER_GREGORY                  290
#define TRAINER_JUGGLER_EDWARD                   291
#define TRAINER_JUGGLER_KAYDEN                   292
#define TRAINER_JUGGLER_NATE                     293
#define TRAINER_TAMER_PHIL                       294
#define TRAINER_TAMER_EDGAR                      295
#define TRAINER_TAMER_JASON                      296
#define TRAINER_TAMER_COLE                       297
#define TRAINER_TAMER_VINCENT                    298
#define TRAINER_TAMER_JOHN                       299
#define TRAINER_BIRD_KEEPER_SEBASTIAN            300
#define TRAINER_BIRD_KEEPER_PERRY                301
#define TRAINER_BIRD_KEEPER_ROBERT               302
#define TRAINER_BIRD_KEEPER_DONALD               303
#define TRAINER_BIRD_KEEPER_BENNY                304
#define TRAINER_BIRD_KEEPER_EDWIN                305
#define TRAINER_BIRD_KEEPER_CHESTER              306
#define TRAINER_BIRD_KEEPER_WILTON               307
#define TRAINER_BIRD_KEEPER_RAMIRO               308
#define TRAINER_BIRD_KEEPER_JACOB                309
#define TRAINER_BIRD_KEEPER_ROGER                310
#define TRAINER_BIRD_KEEPER_REED                 311
#define TRAINER_BIRD_KEEPER_KEITH                312
#define TRAINER_BIRD_KEEPER_CARTER               313
#define TRAINER_BIRD_KEEPER_MITCH                314
#define TRAINER_BIRD_KEEPER_BECK                 315
#define TRAINER_BIRD_KEEPER_MARLON               316
#define TRAINER_BLACK_BELT_KOICHI                317
#define TRAINER_BLACK_BELT_MIKE                  318
#define TRAINER_BLACK_BELT_HIDEKI                319
#define TRAINER_BLACK_BELT_AARON                 320
#define TRAINER_BLACK_BELT_HITOSHI               321
#define TRAINER_BLACK_BELT_ATSUSHI               322
#define TRAINER_BLACK_BELT_KIYO                  323
#define TRAINER_BLACK_BELT_TAKASHI               324
#define TRAINER_BLACK_BELT_DAISUKE               325
#define TRAINER_RIVAL_OAKS_LAB_SQUIRTLE          326
#define TRAINER_RIVAL_OAKS_LAB_BULBASAUR         327
#define TRAINER_RIVAL_OAKS_LAB_CHARMANDER        328
#define TRAINER_RIVAL_ROUTE22_EARLY_SQUIRTLE     329
#define TRAINER_RIVAL_ROUTE22_EARLY_BULBASAUR    330
#define TRAINER_RIVAL_ROUTE22_EARLY_CHARMANDER   331
#define TRAINER_RIVAL_CERULEAN_SQUIRTLE          332
#define TRAINER_RIVAL_CERULEAN_BULBASAUR         333
#define TRAINER_RIVAL_CERULEAN_CHARMANDER        334
#define TRAINER_SCIENTIST_TED                    335
#define TRAINER_SCIENTIST_CONNOR                 336
#define TRAINER_SCIENTIST_JERRY                  337
#define TRAINER_SCIENTIST_JOSE                   338
#define TRAINER_SCIENTIST_RODNEY                 339
#define TRAINER_SCIENTIST_BEAU                   340
#define TRAINER_SCIENTIST_TAYLOR                 341
#define TRAINER_SCIENTIST_JOSHUA                 342
#define TRAINER_SCIENTIST_PARKER                 343
#define TRAINER_SCIENTIST_ED                     344
#define TRAINER_SCIENTIST_TRAVIS                 345
#define TRAINER_SCIENTIST_BRAYDON                346
#define TRAINER_SCIENTIST_IVAN                   347
#define TRAINER_BOSS_GIOVANNI                    348
#define TRAINER_BOSS_GIOVANNI_2                  349
#define TRAINER_LEADER_GIOVANNI                  350
#define TRAINER_TEAM_ROCKET_GRUNT                351
#define TRAINER_TEAM_ROCKET_GRUNT_2              352
#define TRAINER_TEAM_ROCKET_GRUNT_3              353
#define TRAINER_TEAM_ROCKET_GRUNT_4              354
#define TRAINER_TEAM_ROCKET_GRUNT_5              355
#define TRAINER_TEAM_ROCKET_GRUNT_6              356
#define TRAINER_TEAM_ROCKET_GRUNT_7              357
#define TRAINER_TEAM_ROCKET_GRUNT_8              358
#define TRAINER_TEAM_ROCKET_GRUNT_9              359
#define TRAINER_TEAM_ROCKET_GRUNT_10             360
#define TRAINER_TEAM_ROCKET_GRUNT_11             361
#define TRAINER_TEAM_ROCKET_GRUNT_12             362
#define TRAINER_TEAM_ROCKET_GRUNT_13             363
#define TRAINER_TEAM_ROCKET_GRUNT_14             364
#define TRAINER_TEAM_ROCKET_GRUNT_15             365
#define TRAINER_TEAM_ROCKET_GRUNT_16             366
#define TRAINER_TEAM_ROCKET_GRUNT_17             367
#define TRAINER_TEAM_ROCKET_GRUNT_18             368
#define TRAINER_TEAM_ROCKET_GRUNT_19             369
#define TRAINER_TEAM_ROCKET_GRUNT_20             370
#define TRAINER_TEAM_ROCKET_GRUNT_21             371
#define TRAINER_TEAM_ROCKET_GRUNT_22             372
#define TRAINER_TEAM_ROCKET_GRUNT_23             373
#define TRAINER_TEAM_ROCKET_GRUNT_24             374
#define TRAINER_TEAM_ROCKET_GRUNT_25             375
#define TRAINER_TEAM_ROCKET_GRUNT_26             376
#define TRAINER_TEAM_ROCKET_GRUNT_27             377
#define TRAINER_TEAM_ROCKET_GRUNT_28             378
#define TRAINER_TEAM_ROCKET_GRUNT_29             379
#define TRAINER_TEAM_ROCKET_GRUNT_30             380
#define TRAINER_TEAM_ROCKET_GRUNT_31             381
#define TRAINER_TEAM_ROCKET_GRUNT_32             382
#define TRAINER_TEAM_ROCKET_GRUNT_33             383
#define TRAINER_TEAM_ROCKET_GRUNT_34             384
#define TRAINER_TEAM_ROCKET_GRUNT_35             385
#define TRAINER_TEAM_ROCKET_GRUNT_36             386
#define TRAINER_TEAM_ROCKET_GRUNT_37             387
#define TRAINER_TEAM_ROCKET_GRUNT_38             388
#define TRAINER_TEAM_ROCKET_GRUNT_39             389
#define TRAINER_TEAM_ROCKET_GRUNT_40             390
#define TRAINER_TEAM_ROCKET_GRUNT_41             391
#define TRAINER_COOLTRAINER_SAMUEL               392
#define TRAINER_COOLTRAINER_GEORGE               393
#define TRAINER_COOLTRAINER_COLBY                394
#define TRAINER_COOLTRAINER_PAUL                 395
#define TRAINER_COOLTRAINER_ROLANDO              396
#define TRAINER_COOLTRAINER_GILBERT              397
#define TRAINER_COOLTRAINER_OWEN                 398
#define TRAINER_COOLTRAINER_BERKE                399
#define TRAINER_COOLTRAINER_YUJI                 400
#define TRAINER_COOLTRAINER_WARREN               401
#define TRAINER_COOLTRAINER_MARY                 402
#define TRAINER_COOLTRAINER_CAROLINE             403
#define TRAINER_COOLTRAINER_ALEXA                404
#define TRAINER_COOLTRAINER_SHANNON              405
#define TRAINER_COOLTRAINER_NAOMI                406
#define TRAINER_COOLTRAINER_BROOKE               407
#define TRAINER_COOLTRAINER_AUSTINA              408
#define TRAINER_COOLTRAINER_JULIE                409
#define TRAINER_ELITE_FOUR_LORELEI               410
#define TRAINER_ELITE_FOUR_BRUNO                 411
#define TRAINER_ELITE_FOUR_AGATHA                412
#define TRAINER_ELITE_FOUR_LANCE                 413
#define TRAINER_LEADER_BROCK                     414
#define TRAINER_LEADER_MISTY                     415
#define TRAINER_LEADER_LT_SURGE                  416
#define TRAINER_LEADER_ERIKA                     417
#define TRAINER_LEADER_KOGA                      418
#define TRAINER_LEADER_BLAINE                    419
#define TRAINER_LEADER_SABRINA                   420
#define TRAINER_GENTLEMAN_THOMAS                 421
#define TRAINER_GENTLEMAN_ARTHUR                 422
#define TRAINER_GENTLEMAN_TUCKER                 423
#define TRAINER_GENTLEMAN_NORTON                 424
#define TRAINER_GENTLEMAN_WALTER                 425
#define TRAINER_RIVAL_SS_ANNE_SQUIRTLE           426
#define TRAINER_RIVAL_SS_ANNE_BULBASAUR          427
#define TRAINER_RIVAL_SS_ANNE_CHARMANDER         428
#define TRAINER_RIVAL_POKEMON_TOWER_SQUIRTLE     429
#define TRAINER_RIVAL_POKEMON_TOWER_BULBASAUR    430
#define TRAINER_RIVAL_POKEMON_TOWER_CHARMANDER   431
#define TRAINER_RIVAL_SILPH_SQUIRTLE             432
#define TRAINER_RIVAL_SILPH_BULBASAUR            433
#define TRAINER_RIVAL_SILPH_CHARMANDER           434
#define TRAINER_RIVAL_ROUTE22_LATE_SQUIRTLE      435
#define TRAINER_RIVAL_ROUTE22_LATE_BULBASAUR     436
#define TRAINER_RIVAL_ROUTE22_LATE_CHARMANDER    437
#define TRAINER_CHAMPION_FIRST_SQUIRTLE          438
#define TRAINER_CHAMPION_FIRST_BULBASAUR         439
#define TRAINER_CHAMPION_FIRST_CHARMANDER        440
#define TRAINER_CHANNELER_PATRICIA               441
#define TRAINER_CHANNELER_CARLY                  442
#define TRAINER_CHANNELER_HOPE                   443
#define TRAINER_CHANNELER_PAULA                  444
#define TRAINER_CHANNELER_LAUREL                 445
#define TRAINER_CHANNELER_JODY                   446
#define TRAINER_CHANNELER_TAMMY                  447
#define TRAINER_CHANNELER_RUTH                   448
#define TRAINER_CHANNELER_KARINA                 449
#define TRAINER_CHANNELER_JANAE                  450
#define TRAINER_CHANNELER_ANGELICA               451
#define TRAINER_CHANNELER_EMILIA                 452
#define TRAINER_CHANNELER_JENNIFER               453
#define TRAINER_CHANNELER_1                      454
#define TRAINER_CHANNELER_2                      455
#define TRAINER_CHANNELER_3                      456
#define TRAINER_CHANNELER_4                      457
#define TRAINER_CHANNELER_5                      458
#define TRAINER_CHANNELER_6                      459
#define TRAINER_CHANNELER_7                      460
#define TRAINER_CHANNELER_8                      461
#define TRAINER_CHANNELER_AMANDA                 462
#define TRAINER_CHANNELER_STACY                  463
#define TRAINER_CHANNELER_TASHA                  464
#define TRAINER_HIKER_JEREMY                     465
#define TRAINER_PICNICKER_ALMA                   466
#define TRAINER_PICNICKER_SUSIE                  467
#define TRAINER_PICNICKER_VALERIE                468
#define TRAINER_PICNICKER_GWEN                   469
#define TRAINER_BIKER_VIRGIL                     470
#define TRAINER_CAMPER_FLINT                     471
#define TRAINER_PICNICKER_MISSY                  472
#define TRAINER_PICNICKER_IRENE                  473
#define TRAINER_PICNICKER_DANA                   474
#define TRAINER_PICNICKER_ARIANA                 475
#define TRAINER_PICNICKER_LEAH                   476
#define TRAINER_CAMPER_JUSTIN                    477
#define TRAINER_PICNICKER_YAZMIN                 478
#define TRAINER_PICNICKER_KINDRA                 479
#define TRAINER_PICNICKER_BECKY                  480
#define TRAINER_PICNICKER_CELIA                  481
#define TRAINER_GENTLEMAN_BROOKS                 482
#define TRAINER_GENTLEMAN_LAMAR                  483
#define TRAINER_TWINS_ELI_ANNE                   484
#define TRAINER_COOL_COUPLE_RAY_TYRA             485
#define TRAINER_YOUNG_COUPLE_GIA_JES             486
#define TRAINER_TWINS_KIRI_JAN                   487
#define TRAINER_CRUSH_KIN_RON_MYA                488
#define TRAINER_YOUNG_COUPLE_LEA_JED             489
#define TRAINER_SIS_AND_BRO_LIA_LUC              490
#define TRAINER_SIS_AND_BRO_LIL_IAN              491
#define TRAINER_BUG_CATCHER_3                    492
#define TRAINER_BUG_CATCHER_4                    493
#define TRAINER_BUG_CATCHER_5                    494
#define TRAINER_BUG_CATCHER_6                    495
#define TRAINER_BUG_CATCHER_7                    496
#define TRAINER_BUG_CATCHER_8                    497
#define TRAINER_YOUNGSTER_BEN_3                  498
#define TRAINER_YOUNGSTER_BEN_4                  499
#define TRAINER_YOUNGSTER_CHAD_2                 500
#define TRAINER_LASS_RELI_2                      501
#define TRAINER_LASS_RELI_3                      502
#define TRAINER_YOUNGSTER_TIMMY_2                503
#define TRAINER_YOUNGSTER_TIMMY_3                504
#define TRAINER_YOUNGSTER_TIMMY_4                505
#define TRAINER_YOUNGSTER_CHAD_3                 506
#define TRAINER_LASS_JANICE_2                    507
#define TRAINER_LASS_JANICE_3                    508
#define TRAINER_YOUNGSTER_CHAD_4                 509
#define TRAINER_HIKER_FRANKLIN_2                 510
#define TRAINER_PKMN_PROF_PROF_OAK               511
#define TRAINER_PLAYER_BRENDAN                   512
#define TRAINER_PLAYER_MAY                       513
#define TRAINER_PLAYER_RED                       514
#define TRAINER_PLAYER_LEAF                      515
#define TRAINER_TEAM_ROCKET_GRUNT_42             516
#define TRAINER_PSYCHIC_JACLYN                   517
#define TRAINER_CRUSH_GIRL_SHARON                518
#define TRAINER_TUBER_AMIRA                      519
#define TRAINER_PKMN_BREEDER_ALIZE               520
#define TRAINER_PKMN_RANGER_NICOLAS              521
#define TRAINER_PKMN_RANGER_MADELINE             522
#define TRAINER_AROMA_LADY_NIKKI                 523
#define TRAINER_RUIN_MANIAC_STANLY               524
#define TRAINER_LADY_JACKI                       525
#define TRAINER_PAINTER_DAISY                    526
#define TRAINER_BIKER_GOON                       527
#define TRAINER_BIKER_GOON_2                     528
#define TRAINER_BIKER_GOON_3                     529
#define TRAINER_BIKER_2                          530
#define TRAINER_BUG_CATCHER_ANTHONY              531
#define TRAINER_BUG_CATCHER_CHARLIE              532
#define TRAINER_TWINS_ELI_ANNE_2                 533
#define TRAINER_YOUNGSTER_JOHNSON                534
#define TRAINER_BIKER_RICARDO                    535
#define TRAINER_BIKER_JAREN                      536
#define TRAINER_TEAM_ROCKET_GRUNT_43             537
#define TRAINER_TEAM_ROCKET_GRUNT_44             538
#define TRAINER_TEAM_ROCKET_GRUNT_45             539
#define TRAINER_TEAM_ROCKET_GRUNT_46             540
#define TRAINER_TEAM_ROCKET_GRUNT_47             541
#define TRAINER_TEAM_ROCKET_GRUNT_48             542
#define TRAINER_TEAM_ROCKET_ADMIN                543
#define TRAINER_TEAM_ROCKET_ADMIN_2              544
#define TRAINER_SCIENTIST_GIDEON                 545
#define TRAINER_SWIMMER_FEMALE_AMARA             546
#define TRAINER_SWIMMER_FEMALE_MARIA             547
#define TRAINER_SWIMMER_FEMALE_ABIGAIL           548
#define TRAINER_SWIMMER_MALE_FINN                549
#define TRAINER_SWIMMER_MALE_GARRETT             550
#define TRAINER_FISHERMAN_TOMMY                  551
#define TRAINER_CRUSH_GIRL_TANYA                 552
#define TRAINER_BLACK_BELT_SHEA                  553
#define TRAINER_BLACK_BELT_HUGH                  554
#define TRAINER_CAMPER_BRYCE                     555
#define TRAINER_PICNICKER_CLAIRE                 556
#define TRAINER_CRUSH_KIN_MIK_KIA                557
#define TRAINER_AROMA_LADY_VIOLET                558
#define TRAINER_TUBER_ALEXIS                     559
#define TRAINER_TWINS_JOY_MEG                    560
#define TRAINER_SWIMMER_FEMALE_TISHA             561
#define TRAINER_PAINTER_CELINA                   562
#define TRAINER_PAINTER_RAYNA                    563
#define TRAINER_LADY_GILLIAN                     564
#define TRAINER_YOUNGSTER_DESTIN                 565
#define TRAINER_SWIMMER_MALE_TOBY                566
#define TRAINER_TEAM_ROCKET_GRUNT_49             567
#define TRAINER_TEAM_ROCKET_GRUNT_50             568
#define TRAINER_TEAM_ROCKET_GRUNT_51             569
#define TRAINER_BIRD_KEEPER_MILO                 570
#define TRAINER_BIRD_KEEPER_CHAZ                 571
#define TRAINER_BIRD_KEEPER_HAROLD               572
#define TRAINER_FISHERMAN_TYLOR                  573
#define TRAINER_SWIMMER_MALE_MYMO                574
#define TRAINER_SWIMMER_FEMALE_NICOLE            575
#define TRAINER_SIS_AND_BRO_AVA_GEB              576
#define TRAINER_AROMA_LADY_ROSE                  577
#define TRAINER_SWIMMER_MALE_SAMIR               578
#define TRAINER_SWIMMER_FEMALE_DENISE            579
#define TRAINER_TWINS_MIU_MIA                    580
#define TRAINER_HIKER_EARL                       581
#define TRAINER_RUIN_MANIAC_FOSTER               582
#define TRAINER_RUIN_MANIAC_LARRY                583
#define TRAINER_HIKER_DARYL                      584
#define TRAINER_POKEMANIAC_HECTOR                585
#define TRAINER_PSYCHIC_DARIO                    586
#define TRAINER_PSYCHIC_RODETTE                  587
#define TRAINER_AROMA_LADY_MIAH                  588
#define TRAINER_YOUNG_COUPLE_EVE_JON             589
#define TRAINER_JUGGLER_MASON                    590
#define TRAINER_CRUSH_GIRL_CYNDY                 591
#define TRAINER_CRUSH_GIRL_JOCELYN               592
#define TRAINER_TAMER_EVAN                       593
#define TRAINER_POKEMANIAC_MARK_2                594
#define TRAINER_PKMN_RANGER_LOGAN                595
#define TRAINER_PKMN_RANGER_JACKSON              596
#define TRAINER_PKMN_RANGER_BETH                 597
#define TRAINER_PKMN_RANGER_KATELYN              598
#define TRAINER_COOLTRAINER_LEROY                599
#define TRAINER_COOLTRAINER_MICHELLE             600
#define TRAINER_COOL_COUPLE_LEX_NYA              601
#define TRAINER_RUIN_MANIAC_BRANDON              602
#define TRAINER_RUIN_MANIAC_BENJAMIN             603
#define TRAINER_PAINTER_EDNA                     604
#define TRAINER_GENTLEMAN_CLIFFORD               605
#define TRAINER_LADY_SELPHY                      606
#define TRAINER_RUIN_MANIAC_LAWSON               607
#define TRAINER_PSYCHIC_LAURA                    608
#define TRAINER_PKMN_BREEDER_BETHANY             609
#define TRAINER_PKMN_BREEDER_ALLISON             610
#define TRAINER_BUG_CATCHER_GARRET               611
#define TRAINER_BUG_CATCHER_JONAH                612
#define TRAINER_BUG_CATCHER_VANCE                613
#define TRAINER_YOUNGSTER_NASH                   614
#define TRAINER_YOUNGSTER_CORDELL                615
#define TRAINER_LASS_DALIA                       616
#define TRAINER_LASS_JOANA                       617
#define TRAINER_CAMPER_RILEY                     618
#define TRAINER_PICNICKER_MARCY                  619
#define TRAINER_RUIN_MANIAC_LAYTON               620
#define TRAINER_PICNICKER_KELSEY_2               621
#define TRAINER_PICNICKER_KELSEY_3               622
#define TRAINER_PICNICKER_KELSEY_4               623
#define TRAINER_CAMPER_RICKY_2                   624
#define TRAINER_CAMPER_RICKY_3                   625
#define TRAINER_CAMPER_RICKY_4                   626
#define TRAINER_CAMPER_JEFF_2                    627
#define TRAINER_CAMPER_JEFF_3                    628
#define TRAINER_CAMPER_JEFF_4                    629
#define TRAINER_PICNICKER_ISABELLE_2             630
#define TRAINER_PICNICKER_ISABELLE_3             631
#define TRAINER_PICNICKER_ISABELLE_4             632
#define TRAINER_YOUNGSTER_YASU_2                 633
#define TRAINER_YOUNGSTER_YASU_3                 634
#define TRAINER_ENGINEER_BERNIE_2                635
#define TRAINER_GAMER_DARIAN_2                   636
#define TRAINER_CAMPER_CHRIS_2                   637
#define TRAINER_CAMPER_CHRIS_3                   638
#define TRAINER_CAMPER_CHRIS_4                   639
#define TRAINER_PICNICKER_ALICIA_2               640
#define TRAINER_PICNICKER_ALICIA_3               641
#define TRAINER_PICNICKER_ALICIA_4               642
#define TRAINER_HIKER_JEREMY_2                   643
#define TRAINER_POKEMANIAC_MARK_3                644
#define TRAINER_POKEMANIAC_HERMAN_2              645
#define TRAINER_POKEMANIAC_HERMAN_3              646
#define TRAINER_HIKER_TRENT_2                    647
#define TRAINER_LASS_MEGAN_2                     648
#define TRAINER_LASS_MEGAN_3                     649
#define TRAINER_SUPER_NERD_GLENN_2               650
#define TRAINER_GAMER_RICH_2                     651
#define TRAINER_BIKER_JAREN_2                    652
#define TRAINER_FISHERMAN_ELLIOT_2               653
#define TRAINER_ROCKER_LUCA_2                    654
#define TRAINER_BEAUTY_SHEILA_2                  655
#define TRAINER_BIRD_KEEPER_ROBERT_2             656
#define TRAINER_BIRD_KEEPER_ROBERT_3             657
#define TRAINER_PICNICKER_SUSIE_2                658
#define TRAINER_PICNICKER_SUSIE_3                659
#define TRAINER_PICNICKER_SUSIE_4                660
#define TRAINER_BIKER_LUKAS_2                    661
#define TRAINER_BIRD_KEEPER_BENNY_2              662
#define TRAINER_BIRD_KEEPER_BENNY_3              663
#define TRAINER_BIRD_KEEPER_MARLON_2             664
#define TRAINER_BIRD_KEEPER_MARLON_3             665
#define TRAINER_BEAUTY_GRACE_2                   666
#define TRAINER_BIRD_KEEPER_CHESTER_2            667
#define TRAINER_BIRD_KEEPER_CHESTER_3            668
#define TRAINER_PICNICKER_BECKY_2                669
#define TRAINER_PICNICKER_BECKY_3                670
#define TRAINER_PICNICKER_BECKY_4                671
#define TRAINER_CRUSH_KIN_RON_MYA_2              672
#define TRAINER_CRUSH_KIN_RON_MYA_3              673
#define TRAINER_CRUSH_KIN_RON_MYA_4              674
#define TRAINER_BIKER_RUBEN_2                    675
#define TRAINER_CUE_BALL_CAMRON_2                676
#define TRAINER_BIKER_JAXON_2                    677
#define TRAINER_CUE_BALL_ISAIAH_2                678
#define TRAINER_CUE_BALL_COREY_2                 679
#define TRAINER_BIRD_KEEPER_JACOB_2              680
#define TRAINER_BIRD_KEEPER_JACOB_3              681
#define TRAINER_SWIMMER_FEMALE_ALICE_2           682
#define TRAINER_SWIMMER_MALE_DARRIN_2            683
#define TRAINER_PICNICKER_MISSY_2                684
#define TRAINER_PICNICKER_MISSY_3                685
#define TRAINER_FISHERMAN_WADE_2                 686
#define TRAINER_SWIMMER_MALE_JACK_2              687
#define TRAINER_SIS_AND_BRO_LIL_IAN_2            688
#define TRAINER_SIS_AND_BRO_LIL_IAN_3            689
#define TRAINER_SWIMMER_MALE_FINN_2              690
#define TRAINER_CRUSH_GIRL_SHARON_2              691
#define TRAINER_CRUSH_GIRL_SHARON_3              692
#define TRAINER_CRUSH_GIRL_TANYA_2               693
#define TRAINER_CRUSH_GIRL_TANYA_3               694
#define TRAINER_BLACK_BELT_SHEA_2                695
#define TRAINER_BLACK_BELT_SHEA_3                696
#define TRAINER_BLACK_BELT_HUGH_2                697
#define TRAINER_BLACK_BELT_HUGH_3                698
#define TRAINER_CRUSH_KIN_MIK_KIA_2              699
#define TRAINER_CRUSH_KIN_MIK_KIA_3              700
#define TRAINER_TUBER_AMIRA_2                    701
#define TRAINER_TWINS_JOY_MEG_2                  702
#define TRAINER_PAINTER_RAYNA_2                  703
#define TRAINER_YOUNGSTER_DESTIN_2               704
#define TRAINER_PKMN_BREEDER_ALIZE_2             705
#define TRAINER_YOUNG_COUPLE_GIA_JES_2           706
#define TRAINER_YOUNG_COUPLE_GIA_JES_3           707
#define TRAINER_BIRD_KEEPER_MILO_2               708
#define TRAINER_BIRD_KEEPER_CHAZ_2               709
#define TRAINER_BIRD_KEEPER_HAROLD_2             710
#define TRAINER_SWIMMER_FEMALE_NICOLE_2          711
#define TRAINER_PSYCHIC_JACLYN_2                 712
#define TRAINER_SWIMMER_MALE_SAMIR_2             713
#define TRAINER_HIKER_EARL_2                     714
#define TRAINER_RUIN_MANIAC_LARRY_2              715
#define TRAINER_POKEMANIAC_HECTOR_2              716
#define TRAINER_PSYCHIC_DARIO_2                  717
#define TRAINER_PSYCHIC_RODETTE_2                718
#define TRAINER_JUGGLER_MASON_2                  719
#define TRAINER_PKMN_RANGER_NICOLAS_2            720
#define TRAINER_PKMN_RANGER_MADELINE_2           721
#define TRAINER_CRUSH_GIRL_CYNDY_2               722
#define TRAINER_TAMER_EVAN_2                     723
#define TRAINER_PKMN_RANGER_JACKSON_2            724
#define TRAINER_PKMN_RANGER_KATELYN_2            725
#define TRAINER_COOLTRAINER_LEROY_2              726
#define TRAINER_COOLTRAINER_MICHELLE_2           727
#define TRAINER_COOL_COUPLE_LEX_NYA_2            728
#define TRAINER_BUG_CATCHER_COLTON_2             729
#define TRAINER_BUG_CATCHER_COLTON_3             730
#define TRAINER_BUG_CATCHER_COLTON_4             731
#define TRAINER_SWIMMER_MALE_MATTHEW_2           732
#define TRAINER_SWIMMER_MALE_TONY_2              733
#define TRAINER_SWIMMER_FEMALE_MELISSA_2         734
#define TRAINER_ELITE_FOUR_LORELEI_2             735
#define TRAINER_ELITE_FOUR_BRUNO_2               736
#define TRAINER_ELITE_FOUR_AGATHA_2              737
#define TRAINER_ELITE_FOUR_LANCE_2               738
#define TRAINER_CHAMPION_REMATCH_SQUIRTLE        739
#define TRAINER_CHAMPION_REMATCH_BULBASAUR       740
#define TRAINER_CHAMPION_REMATCH_CHARMANDER      741
#define TRAINER_CUE_BALL_PAXTON                  742

// NOTE: Because each Trainer uses a flag to determine when they are defeated, there is 
//       only space for 25 additional trainers before trainer flag space overflows.
//       MAX_TRAINERS_COUNT can be increased but will take up additional saveblock space

#define NUM_TRAINERS                             743
#define MAX_TRAINERS_COUNT                       768

#endif  // GUARD_CONSTANTS_OPPONENTS_H
#ifndef GUARD_CONSTANTS_ABILITIES_H
#define GUARD_CONSTANTS_ABILITIES_H

#define ABILITY_NONE 0
#define ABILITY_STENCH 1
#define ABILITY_DRIZZLE 2
#define ABILITY_SPEED_BOOST 3
#define ABILITY_BATTLE_ARMOR 4
#define ABILITY_STURDY 5
#define ABILITY_DAMP 6
#define ABILITY_LIMBER 7
#define ABILITY_SAND_VEIL 8
#define ABILITY_STATIC 9
#define ABILITY_VOLT_ABSORB 10
#define ABILITY_WATER_ABSORB 11
#define ABILITY_OBLIVIOUS 12
#define ABILITY_CLOUD_NINE 13
#define ABILITY_COMPOUND_EYES 14
#define ABILITY_INSOMNIA 15
#define ABILITY_COLOR_CHANGE 16
#define ABILITY_IMMUNITY 17
#define ABILITY_FLASH_FIRE 18
#define ABILITY_SHIELD_DUST 19
#define ABILITY_OWN_TEMPO 20
#define ABILITY_SUCTION_CUPS 21
#define ABILITY_INTIMIDATE 22
#define ABILITY_SHADOW_TAG 23
#define ABILITY_ROUGH_SKIN 24
#define ABILITY_WONDER_GUARD 25
#define ABILITY_LEVITATE 26
#define ABILITY_EFFECT_SPORE 27
#define ABILITY_SYNCHRONIZE 28
#define ABILITY_CLEAR_BODY 29
#define ABILITY_NATURAL_CURE 30
#define ABILITY_LIGHTNING_ROD 31
#define ABILITY_SERENE_GRACE 32
#define ABILITY_SWIFT_SWIM 33
#define ABILITY_CHLOROPHYLL 34
#define ABILITY_ILLUMINATE 35
#define ABILITY_TRACE 36
#define ABILITY_HUGE_POWER 37
#define ABILITY_POISON_POINT 38
#define ABILITY_INNER_FOCUS 39
#define ABILITY_MAGMA_ARMOR 40
#define ABILITY_WATER_VEIL 41
#define ABILITY_MAGNET_PULL 42
#define ABILITY_SOUNDPROOF 43
#define ABILITY_RAIN_DISH 44
#define ABILITY_SAND_STREAM 45
#define ABILITY_PRESSURE 46
#define ABILITY_THICK_FAT 47
#define ABILITY_EARLY_BIRD 48
#define ABILITY_FLAME_BODY 49
#define ABILITY_RUN_AWAY 50
#define ABILITY_KEEN_EYE 51
#define ABILITY_HYPER_CUTTER 52
#define ABILITY_PICKUP 53
#define ABILITY_TRUANT 54
#define ABILITY_HUSTLE 55
#define ABILITY_CUTE_CHARM 56
#define ABILITY_PLUS 57
#define ABILITY_MINUS 58
#define ABILITY_FORECAST 59
#define ABILITY_STICKY_HOLD 60
#define ABILITY_SHED_SKIN 61
#define ABILITY_GUTS 62
#define ABILITY_MARVEL_SCALE 63
#define ABILITY_LIQUID_OOZE 64
#define ABILITY_OVERGROW 65
#define ABILITY_BLAZE 66
#define ABILITY_TORRENT 67
#define ABILITY_SWARM 68
#define ABILITY_ROCK_HEAD 69
#define ABILITY_DROUGHT 70
#define ABILITY_ARENA_TRAP 71
#define ABILITY_VITAL_SPIRIT 72
#define ABILITY_WHITE_SMOKE 73
#define ABILITY_PURE_POWER 74
#define ABILITY_SHELL_ARMOR 75
#define ABILITY_CACOPHONY 76
#define ABILITY_AIR_LOCK 77

#define ABILITIES_COUNT 78

#endif  // GUARD_CONSTANTS_ABILITIES_H
#ifndef GUARD_CONSTANTS_ITEMS_H
#define GUARD_CONSTANTS_ITEMS_H

#define ITEM_NONE 0
#define ITEM_MASTER_BALL 1
#define ITEM_ULTRA_BALL 2
#define ITEM_GREAT_BALL 3
#define ITEM_POKE_BALL 4
#define ITEM_SAFARI_BALL 5
#define ITEM_NET_BALL 6
#define ITEM_DIVE_BALL 7
#define ITEM_NEST_BALL 8
#define ITEM_REPEAT_BALL 9
#define ITEM_TIMER_BALL 10
#define ITEM_LUXURY_BALL 11
#define ITEM_PREMIER_BALL 12
#define ITEM_POTION 13
#define ITEM_ANTIDOTE 14
#define ITEM_BURN_HEAL 15
#define ITEM_ICE_HEAL 16
#define ITEM_AWAKENING 17
#define ITEM_PARALYZE_HEAL 18
#define ITEM_FULL_RESTORE 19
#define ITEM_MAX_POTION 20
#define ITEM_HYPER_POTION 21
#define ITEM_SUPER_POTION 22
#define ITEM_FULL_HEAL 23
#define ITEM_REVIVE 24
#define ITEM_MAX_REVIVE 25
#define ITEM_FRESH_WATER 26
#define ITEM_SODA_POP 27
#define ITEM_LEMONADE 28
#define ITEM_MOOMOO_MILK 29
#define ITEM_ENERGY_POWDER 30
#define ITEM_ENERGY_ROOT 31
#define ITEM_HEAL_POWDER 32
#define ITEM_REVIVAL_HERB 33
#define ITEM_ETHER 34
#define ITEM_MAX_ETHER 35
#define ITEM_ELIXIR 36
#define ITEM_MAX_ELIXIR 37
#define ITEM_LAVA_COOKIE 38
#define ITEM_BLUE_FLUTE 39
#define ITEM_YELLOW_FLUTE 40
#define ITEM_RED_FLUTE 41
#define ITEM_BLACK_FLUTE 42
#define ITEM_WHITE_FLUTE 43
#define ITEM_BERRY_JUICE 44
#define ITEM_SACRED_ASH 45
#define ITEM_SHOAL_SALT 46
#define ITEM_SHOAL_SHELL 47
#define ITEM_RED_SHARD 48
#define ITEM_BLUE_SHARD 49
#define ITEM_YELLOW_SHARD 50
#define ITEM_GREEN_SHARD 51
#define ITEM_034 52
#define ITEM_035 53
#define ITEM_036 54
#define ITEM_037 55
#define ITEM_038 56
#define ITEM_039 57
#define ITEM_03A 58
#define ITEM_03B 59
#define ITEM_03C 60
#define ITEM_03D 61
#define ITEM_03E 62
#define ITEM_HP_UP 63
#define ITEM_PROTEIN 64
#define ITEM_IRON 65
#define ITEM_CARBOS 66
#define ITEM_CALCIUM 67
#define ITEM_RARE_CANDY 68
#define ITEM_PP_UP 69
#define ITEM_ZINC 70
#define ITEM_PP_MAX 71
#define ITEM_048 72
#define ITEM_GUARD_SPEC 73
#define ITEM_DIRE_HIT 74
#define ITEM_X_ATTACK 75
#define ITEM_X_DEFEND 76
#define ITEM_X_SPEED 77
#define ITEM_X_ACCURACY 78
#define ITEM_X_SPECIAL 79
#define ITEM_POKE_DOLL 80
#define ITEM_FLUFFY_TAIL 81
#define ITEM_052 82
#define ITEM_SUPER_REPEL 83
#define ITEM_MAX_REPEL 84
#define ITEM_ESCAPE_ROPE 85
#define ITEM_REPEL 86
#define ITEM_057 87
#define ITEM_058 88
#define ITEM_059 89
#define ITEM_05A 90
#define ITEM_05B 91
#define ITEM_05C 92
#define ITEM_SUN_STONE 93
#define ITEM_MOON_STONE 94
#define ITEM_FIRE_STONE 95
#define ITEM_THUNDER_STONE 96
#define ITEM_WATER_STONE 97
#define ITEM_LEAF_STONE 98
#define ITEM_063 99
#define ITEM_064 100
#define ITEM_065 101
#define ITEM_066 102
#define ITEM_TINY_MUSHROOM 103
#define ITEM_BIG_MUSHROOM 104
#define ITEM_069 105
#define ITEM_PEARL 106
#define ITEM_BIG_PEARL 107
#define ITEM_STARDUST 108
#define ITEM_STAR_PIECE 109
#define ITEM_NUGGET 110
#define ITEM_HEART_SCALE 111
#define ITEM_070 112
#define ITEM_071 113
#define ITEM_072 114
#define ITEM_073 115
#define ITEM_074 116
#define ITEM_075 117
#define ITEM_076 118
#define ITEM_077 119
#define ITEM_078 120
#define ITEM_ORANGE_MAIL 121
#define ITEM_HARBOR_MAIL 122
#define ITEM_GLITTER_MAIL 123
#define ITEM_MECH_MAIL 124
#define ITEM_WOOD_MAIL 125
#define ITEM_WAVE_MAIL 126
#define ITEM_BEAD_MAIL 127
#define ITEM_SHADOW_MAIL 128
#define ITEM_TROPIC_MAIL 129
#define ITEM_DREAM_MAIL 130
#define ITEM_FAB_MAIL 131
#define ITEM_RETRO_MAIL 132
#define ITEM_CHERI_BERRY 133
#define ITEM_CHESTO_BERRY 134
#define ITEM_PECHA_BERRY 135
#define ITEM_RAWST_BERRY 136
#define ITEM_ASPEAR_BERRY 137
#define ITEM_LEPPA_BERRY 138
#define ITEM_ORAN_BERRY 139
#define ITEM_PERSIM_BERRY 140
#define ITEM_LUM_BERRY 141
#define ITEM_SITRUS_BERRY 142
#define ITEM_FIGY_BERRY 143
#define ITEM_WIKI_BERRY 144
#define ITEM_MAGO_BERRY 145
#define ITEM_AGUAV_BERRY 146
#define ITEM_IAPAPA_BERRY 147
#define ITEM_RAZZ_BERRY 148
#define ITEM_BLUK_BERRY 149
#define ITEM_NANAB_BERRY 150
#define ITEM_WEPEAR_BERRY 151
#define ITEM_PINAP_BERRY 152
#define ITEM_POMEG_BERRY 153
#define ITEM_KELPSY_BERRY 154
#define ITEM_QUALOT_BERRY 155
#define ITEM_HONDEW_BERRY 156
#define ITEM_GREPA_BERRY 157
#define ITEM_TAMATO_BERRY 158
#define ITEM_CORNN_BERRY 159
#define ITEM_MAGOST_BERRY 160
#define ITEM_RABUTA_BERRY 161
#define ITEM_NOMEL_BERRY 162
#define ITEM_SPELON_BERRY 163
#define ITEM_PAMTRE_BERRY 164
#define ITEM_WATMEL_BERRY 165
#define ITEM_DURIN_BERRY 166
#define ITEM_BELUE_BERRY 167
#define ITEM_LIECHI_BERRY 168
#define ITEM_GANLON_BERRY 169
#define ITEM_SALAC_BERRY 170
#define ITEM_PETAYA_BERRY 171
#define ITEM_APICOT_BERRY 172
#define ITEM_LANSAT_BERRY 173
#define ITEM_STARF_BERRY 174
#define ITEM_ENIGMA_BERRY 175

#define FIRST_BERRY_INDEX ITEM_CHERI_BERRY
#define LAST_BERRY_INDEX  ITEM_ENIGMA_BERRY

#define ITEM_UNUSED_BERRY_1 176
#define ITEM_UNUSED_BERRY_2 177
#define ITEM_UNUSED_BERRY_3 178

#define MAX_BERRY_INDEX ITEM_UNUSED_BERRY_3

#define ITEM_BRIGHT_POWDER 179
#define ITEM_WHITE_HERB 180
#define ITEM_MACHO_BRACE 181
#define ITEM_EXP_SHARE 182
#define ITEM_QUICK_CLAW 183
#define ITEM_SOOTHE_BELL 184
#define ITEM_MENTAL_HERB 185
#define ITEM_CHOICE_BAND 186
#define ITEM_KINGS_ROCK 187
#define ITEM_SILVER_POWDER 188
#define ITEM_AMULET_COIN 189
#define ITEM_CLEANSE_TAG 190
#define ITEM_SOUL_DEW 191
#define ITEM_DEEP_SEA_TOOTH 192
#define ITEM_DEEP_SEA_SCALE 193
#define ITEM_SMOKE_BALL 194
#define ITEM_EVERSTONE 195
#define ITEM_FOCUS_BAND 196
#define ITEM_LUCKY_EGG 197
#define ITEM_SCOPE_LENS 198
#define ITEM_METAL_COAT 199
#define ITEM_LEFTOVERS 200
#define ITEM_DRAGON_SCALE 201
#define ITEM_LIGHT_BALL 202
#define ITEM_SOFT_SAND 203
#define ITEM_HARD_STONE 204
#define ITEM_MIRACLE_SEED 205
#define ITEM_BLACK_GLASSES 206
#define ITEM_BLACK_BELT 207
#define ITEM_MAGNET 208
#define ITEM_MYSTIC_WATER 209
#define ITEM_SHARP_BEAK 210
#define ITEM_POISON_BARB 211
#define ITEM_NEVER_MELT_ICE 212
#define ITEM_SPELL_TAG 213
#define ITEM_TWISTED_SPOON 214
#define ITEM_CHARCOAL 215
#define ITEM_DRAGON_FANG 216
#define ITEM_SILK_SCARF 217
#define ITEM_UP_GRADE 218
#define ITEM_SHELL_BELL 219
#define ITEM_SEA_INCENSE 220
#define ITEM_LAX_INCENSE 221
#define ITEM_LUCKY_PUNCH 222
#define ITEM_METAL_POWDER 223
#define ITEM_THICK_CLUB 224
#define ITEM_STICK 225
#define ITEM_0E2 226
#define ITEM_0E3 227
#define ITEM_0E4 228
#define ITEM_0E5 229
#define ITEM_0E6 230
#define ITEM_0E7 231
#define ITEM_0E8 232
#define ITEM_0E9 233
#define ITEM_0EA 234
#define ITEM_0EB 235
#define ITEM_0EC 236
#define ITEM_0ED 237
#define ITEM_0EE 238
#define ITEM_0EF 239
#define ITEM_0F0 240
#define ITEM_0F1 241
#define ITEM_0F2 242
#define ITEM_0F3 243
#define ITEM_0F4 244
#define ITEM_0F5 245
#define ITEM_0F6 246
#define ITEM_0F7 247
#define ITEM_0F8 248
#define ITEM_0F9 249
#define ITEM_0FA 250
#define ITEM_0FB 251
#define ITEM_0FC 252
#define ITEM_0FD 253
#define ITEM_RED_SCARF 254
#define ITEM_BLUE_SCARF 255
#define ITEM_PINK_SCARF 256
#define ITEM_GREEN_SCARF 257
#define ITEM_YELLOW_SCARF 258
#define ITEM_MACH_BIKE 259
#define ITEM_COIN_CASE 260
#define ITEM_ITEMFINDER 261
#define ITEM_OLD_ROD 262
#define ITEM_GOOD_ROD 263
#define ITEM_SUPER_ROD 264
#define ITEM_SS_TICKET 265
#define ITEM_CONTEST_PASS 266
#define ITEM_10B 267
#define ITEM_WAILMER_PAIL 268
#define ITEM_DEVON_GOODS 269
#define ITEM_SOOT_SACK 270
#define ITEM_BASEMENT_KEY 271
#define ITEM_ACRO_BIKE 272
#define ITEM_POKEBLOCK_CASE 273
#define ITEM_LETTER 274
#define ITEM_EON_TICKET 275
#define ITEM_RED_ORB 276
#define ITEM_BLUE_ORB 277
#define ITEM_SCANNER 278
#define ITEM_GO_GOGGLES 279
#define ITEM_METEORITE 280
#define ITEM_ROOM_1_KEY 281
#define ITEM_ROOM_2_KEY 282
#define ITEM_ROOM_4_KEY 283
#define ITEM_ROOM_6_KEY 284
#define ITEM_STORAGE_KEY 285
#define ITEM_ROOT_FOSSIL 286
#define ITEM_CLAW_FOSSIL 287
#define ITEM_DEVON_SCOPE 288
#define ITEM_TM01 289
#define ITEM_TM02 290
#define ITEM_TM03 291
#define ITEM_TM04 292
#define ITEM_TM05 293
#define ITEM_TM06 294
#define ITEM_TM07 295
#define ITEM_TM08 296
#define ITEM_TM09 297
#define ITEM_TM10 298
#define ITEM_TM11 299
#define ITEM_TM12 300
#define ITEM_TM13 301
#define ITEM_TM14 302
#define ITEM_TM15 303
#define ITEM_TM16 304
#define ITEM_TM17 305
#define ITEM_TM18 306
#define ITEM_TM19 307
#define ITEM_TM20 308
#define ITEM_TM21 309
#define ITEM_TM22 310
#define ITEM_TM23 311
#define ITEM_TM24 312
#define ITEM_TM25 313
#define ITEM_TM26 314
#define ITEM_TM27 315
#define ITEM_TM28 316
#define ITEM_TM29 317
#define ITEM_TM30 318
#define ITEM_TM31 319
#define ITEM_TM32 320
#define ITEM_TM33 321
#define ITEM_TM34 322
#define ITEM_TM35 323
#define ITEM_TM36 324
#define ITEM_TM37 325
#define ITEM_TM38 326
#define ITEM_TM39 327
#define ITEM_TM40 328
#define ITEM_TM41 329
#define ITEM_TM42 330
#define ITEM_TM43 331
#define ITEM_TM44 332
#define ITEM_TM45 333
#define ITEM_TM46 334
#define ITEM_TM47 335
#define ITEM_TM48 336
#define ITEM_TM49 337
#define ITEM_TM50 338
#define ITEM_HM01 339
#define ITEM_HM02 340
#define ITEM_HM03 341
#define ITEM_HM04 342
#define ITEM_HM05 343
#define ITEM_HM06 344
#define ITEM_HM07 345
#define ITEM_HM08 346
#define ITEM_15B 347
#define ITEM_15C 348

#define ITEM_TM01_FOCUS_PUNCH ITEM_TM01
#define ITEM_TM02_DRAGON_CLAW ITEM_TM02
#define ITEM_TM03_WATER_PULSE ITEM_TM03
#define ITEM_TM04_CALM_MIND ITEM_TM04
#define ITEM_TM05_ROAR ITEM_TM05
#define ITEM_TM06_TOXIC ITEM_TM06
#define ITEM_TM07_HAIL ITEM_TM07
#define ITEM_TM08_BULK_UP ITEM_TM08
#define ITEM_TM09_BULLET_SEED ITEM_TM09
#define ITEM_TM10_HIDDEN_POWER ITEM_TM10
#define ITEM_TM11_SUNNY_DAY ITEM_TM11
#define ITEM_TM12_TAUNT ITEM_TM12
#define ITEM_TM13_ICE_BEAM ITEM_TM13
#define ITEM_TM14_BLIZZARD ITEM_TM14
#define ITEM_TM15_HYPER_BEAM ITEM_TM15
#define ITEM_TM16_LIGHT_SCREEN ITEM_TM16
#define ITEM_TM17_PROTECT ITEM_TM17
#define ITEM_TM18_RAIN_DANCE ITEM_TM18
#define ITEM_TM19_GIGA_DRAIN ITEM_TM19
#define ITEM_TM20_SAFEGUARD ITEM_TM20
#define ITEM_TM21_FRUSTRATION ITEM_TM21
#define ITEM_TM22_SOLAR_BEAM ITEM_TM22
#define ITEM_TM23_IRON_TAIL ITEM_TM23
#define ITEM_TM24_THUNDERBOLT ITEM_TM24
#define ITEM_TM25_THUNDER ITEM_TM25
#define ITEM_TM26_EARTHQUAKE ITEM_TM26
#define ITEM_TM27_RETURN ITEM_TM27
#define ITEM_TM28_DIG ITEM_TM28
#define ITEM_TM29_PSYCHIC ITEM_TM29
#define ITEM_TM30_SHADOW_BALL ITEM_TM30
#define ITEM_TM31_BRICK_BREAK ITEM_TM31
#define ITEM_TM32_DOUBLE_TEAM ITEM_TM32
#define ITEM_TM33_REFLECT ITEM_TM33
#define ITEM_TM34_SHOCK_WAVE ITEM_TM34
#define ITEM_TM35_FLAMETHROWER ITEM_TM35
#define ITEM_TM36_SLUDGE_BOMB ITEM_TM36
#define ITEM_TM37_SANDSTORM ITEM_TM37
#define ITEM_TM38_FIRE_BLAST ITEM_TM38
#define ITEM_TM39_ROCK_TOMB ITEM_TM39
#define ITEM_TM40_AERIAL_ACE ITEM_TM40
#define ITEM_TM41_TORMENT ITEM_TM41
#define ITEM_TM42_FACADE ITEM_TM42
#define ITEM_TM43_SECRET_POWER ITEM_TM43
#define ITEM_TM44_REST ITEM_TM44
#define ITEM_TM45_ATTRACT ITEM_TM45
#define ITEM_TM46_THIEF ITEM_TM46
#define ITEM_TM47_STEEL_WING ITEM_TM47
#define ITEM_TM48_SKILL_SWAP ITEM_TM48
#define ITEM_TM49_SNATCH ITEM_TM49
#define ITEM_TM50_OVERHEAT ITEM_TM50
#define ITEM_HM01_CUT ITEM_HM01
#define ITEM_HM02_FLY ITEM_HM02
#define ITEM_HM03_SURF ITEM_HM03
#define ITEM_HM04_STRENGTH ITEM_HM04
#define ITEM_HM05_FLASH ITEM_HM05
#define ITEM_HM06_ROCK_SMASH ITEM_HM06
#define ITEM_HM07_WATERFALL ITEM_HM07
#define ITEM_HM08_DIVE ITEM_HM08

// FireRed/LeafGreen
#define ITEM_OAKS_PARCEL 349
#define ITEM_POKE_FLUTE 350
#define ITEM_SECRET_KEY 351
#define ITEM_BIKE_VOUCHER 352
#define ITEM_GOLD_TEETH 353
#define ITEM_OLD_AMBER 354
#define ITEM_CARD_KEY 355
#define ITEM_LIFT_KEY 356
#define ITEM_HELIX_FOSSIL 357
#define ITEM_DOME_FOSSIL 358
#define ITEM_SILPH_SCOPE 359
#define ITEM_BICYCLE 360
#define ITEM_TOWN_MAP 361
#define ITEM_VS_SEEKER 362
#define ITEM_FAME_CHECKER 363
#define ITEM_TM_CASE 364
#define ITEM_BERRY_POUCH 365
#define ITEM_TEACHY_TV 366
#define ITEM_TRI_PASS 367
#define ITEM_RAINBOW_PASS 368
#define ITEM_TEA 369
#define ITEM_MYSTIC_TICKET 370
#define ITEM_AURORA_TICKET 371
#define ITEM_POWDER_JAR 372
#define ITEM_RUBY 373
#define ITEM_SAPPHIRE 374

#define ITEMS_COUNT 375

#define ITEM_TO_BERRY(itemId)(((itemId - FIRST_BERRY_INDEX) + 1))
#define MAIL_NONE 0xFF

#define NUM_TECHNICAL_MACHINES 50
#define NUM_HIDDEN_MACHINES     8

// Secondary IDs for rods
#define OLD_ROD   0
#define GOOD_ROD  1
#define SUPER_ROD 2

// Check if the item is one that can be used on a Pokemon.
#define IS_POKEMON_ITEM(item) ((item) >= ITEM_POTION && (item) <= MAX_BERRY_INDEX)

#endif  // GUARD_CONSTANTS_ITEMS_H
#ifndef GUARD_CONSTANTS_MOVES_H
#define GUARD_CONSTANTS_MOVES_H

#define MOVE_NONE 0
#define MOVE_POUND 1
#define MOVE_KARATE_CHOP 2
#define MOVE_DOUBLE_SLAP 3
#define MOVE_COMET_PUNCH 4
#define MOVE_MEGA_PUNCH 5
#define MOVE_PAY_DAY 6
#define MOVE_FIRE_PUNCH 7
#define MOVE_ICE_PUNCH 8
#define MOVE_THUNDER_PUNCH 9
#define MOVE_SCRATCH 10
#define MOVE_VICE_GRIP 11
#define MOVE_GUILLOTINE 12
#define MOVE_RAZOR_WIND 13
#define MOVE_SWORDS_DANCE 14
#define MOVE_CUT 15
#define MOVE_GUST 16
#define MOVE_WING_ATTACK 17
#define MOVE_WHIRLWIND 18
#define MOVE_FLY 19
#define MOVE_BIND 20
#define MOVE_SLAM 21
#define MOVE_VINE_WHIP 22
#define MOVE_STOMP 23
#define MOVE_DOUBLE_KICK 24
#define MOVE_MEGA_KICK 25
#define MOVE_JUMP_KICK 26
#define MOVE_ROLLING_KICK 27
#define MOVE_SAND_ATTACK 28
#define MOVE_HEADBUTT 29
#define MOVE_HORN_ATTACK 30
#define MOVE_FURY_ATTACK 31
#define MOVE_HORN_DRILL 32
#define MOVE_TACKLE 33
#define MOVE_BODY_SLAM 34
#define MOVE_WRAP 35
#define MOVE_TAKE_DOWN 36
#define MOVE_THRASH 37
#define MOVE_DOUBLE_EDGE 38
#define MOVE_TAIL_WHIP 39
#define MOVE_POISON_STING 40
#define MOVE_TWINEEDLE 41
#define MOVE_PIN_MISSILE 42
#define MOVE_LEER 43
#define MOVE_BITE 44
#define MOVE_GROWL 45
#define MOVE_ROAR 46
#define MOVE_SING 47
#define MOVE_SUPERSONIC 48
#define MOVE_SONIC_BOOM 49
#define MOVE_DISABLE 50
#define MOVE_ACID 51
#define MOVE_EMBER 52
#define MOVE_FLAMETHROWER 53
#define MOVE_MIST 54
#define MOVE_WATER_GUN 55
#define MOVE_HYDRO_PUMP 56
#define MOVE_SURF 57
#define MOVE_ICE_BEAM 58
#define MOVE_BLIZZARD 59
#define MOVE_PSYBEAM 60
#define MOVE_BUBBLE_BEAM 61
#define MOVE_AURORA_BEAM 62
#define MOVE_HYPER_BEAM 63
#define MOVE_PECK 64
#define MOVE_DRILL_PECK 65
#define MOVE_SUBMISSION 66
#define MOVE_LOW_KICK 67
#define MOVE_COUNTER 68
#define MOVE_SEISMIC_TOSS 69
#define MOVE_STRENGTH 70
#define MOVE_ABSORB 71
#define MOVE_MEGA_DRAIN 72
#define MOVE_LEECH_SEED 73
#define MOVE_GROWTH 74
#define MOVE_RAZOR_LEAF 75
#define MOVE_SOLAR_BEAM 76
#define MOVE_POISON_POWDER 77
#define MOVE_STUN_SPORE 78
#define MOVE_SLEEP_POWDER 79
#define MOVE_PETAL_DANCE 80
#define MOVE_STRING_SHOT 81
#define MOVE_DRAGON_RAGE 82
#define MOVE_FIRE_SPIN 83
#define MOVE_THUNDER_SHOCK 84
#define MOVE_THUNDERBOLT 85
#define MOVE_THUNDER_WAVE 86
#define MOVE_THUNDER 87
#define MOVE_ROCK_THROW 88
#define MOVE_EARTHQUAKE 89
#define MOVE_FISSURE 90
#define MOVE_DIG 91
#define MOVE_TOXIC 92
#define MOVE_CONFUSION 93
#define MOVE_PSYCHIC 94
#define MOVE_HYPNOSIS 95
#define MOVE_MEDITATE 96
#define MOVE_AGILITY 97
#define MOVE_QUICK_ATTACK 98
#define MOVE_RAGE 99
#define MOVE_TELEPORT 100
#define MOVE_NIGHT_SHADE 101
#define MOVE_MIMIC 102
#define MOVE_SCREECH 103
#define MOVE_DOUBLE_TEAM 104
#define MOVE_RECOVER 105
#define MOVE_HARDEN 106
#define MOVE_MINIMIZE 107
#define MOVE_SMOKESCREEN 108
#define MOVE_CONFUSE_RAY 109
#define MOVE_WITHDRAW 110
#define MOVE_DEFENSE_CURL 111
#define MOVE_BARRIER 112
#define MOVE_LIGHT_SCREEN 113
#define MOVE_HAZE 114
#define MOVE_REFLECT 115
#define MOVE_FOCUS_ENERGY 116
#define MOVE_BIDE 117
#define MOVE_METRONOME 118
#define MOVE_MIRROR_MOVE 119
#define MOVE_SELF_DESTRUCT 120
#define MOVE_EGG_BOMB 121
#define MOVE_LICK 122
#define MOVE_SMOG 123
#define MOVE_SLUDGE 124
#define MOVE_BONE_CLUB 125
#define MOVE_FIRE_BLAST 126
#define MOVE_WATERFALL 127
#define MOVE_CLAMP 128
#define MOVE_SWIFT 129
#define MOVE_SKULL_BASH 130
#define MOVE_SPIKE_CANNON 131
#define MOVE_CONSTRICT 132
#define MOVE_AMNESIA 133
#define MOVE_KINESIS 134
#define MOVE_SOFT_BOILED 135
#define MOVE_HI_JUMP_KICK 136
#define MOVE_GLARE 137
#define MOVE_DREAM_EATER 138
#define MOVE_POISON_GAS 139
#define MOVE_BARRAGE 140
#define MOVE_LEECH_LIFE 141
#define MOVE_LOVELY_KISS 142
#define MOVE_SKY_ATTACK 143
#define MOVE_TRANSFORM 144
#define MOVE_BUBBLE 145
#define MOVE_DIZZY_PUNCH 146
#define MOVE_SPORE 147
#define MOVE_FLASH 148
#define MOVE_PSYWAVE 149
#define MOVE_SPLASH 150
#define MOVE_ACID_ARMOR 151
#define MOVE_CRABHAMMER 152
#define MOVE_EXPLOSION 153
#define MOVE_FURY_SWIPES 154
#define MOVE_BONEMERANG 155
#define MOVE_REST 156
#define MOVE_ROCK_SLIDE 157
#define MOVE_HYPER_FANG 158
#define MOVE_SHARPEN 159
#define MOVE_CONVERSION 160
#define MOVE_TRI_ATTACK 161
#define MOVE_SUPER_FANG 162
#define MOVE_SLASH 163
#define MOVE_SUBSTITUTE 164
#define MOVE_STRUGGLE 165
#define MOVE_SKETCH 166
#define MOVE_TRIPLE_KICK 167
#define MOVE_THIEF 168
#define MOVE_SPIDER_WEB 169
#define MOVE_MIND_READER 170
#define MOVE_NIGHTMARE 171
#define MOVE_FLAME_WHEEL 172
#define MOVE_SNORE 173
#define MOVE_CURSE 174
#define MOVE_FLAIL 175
#define MOVE_CONVERSION_2 176
#define MOVE_AEROBLAST 177
#define MOVE_COTTON_SPORE 178
#define MOVE_REVERSAL 179
#define MOVE_SPITE 180
#define MOVE_POWDER_SNOW 181
#define MOVE_PROTECT 182
#define MOVE_MACH_PUNCH 183
#define MOVE_SCARY_FACE 184
#define MOVE_FAINT_ATTACK 185
#define MOVE_SWEET_KISS 186
#define MOVE_BELLY_DRUM 187
#define MOVE_SLUDGE_BOMB 188
#define MOVE_MUD_SLAP 189
#define MOVE_OCTAZOOKA 190
#define MOVE_SPIKES 191
#define MOVE_ZAP_CANNON 192
#define MOVE_FORESIGHT 193
#define MOVE_DESTINY_BOND 194
#define MOVE_PERISH_SONG 195
#define MOVE_ICY_WIND 196
#define MOVE_DETECT 197
#define MOVE_BONE_RUSH 198
#define MOVE_LOCK_ON 199
#define MOVE_OUTRAGE 200
#define MOVE_SANDSTORM 201
#define MOVE_GIGA_DRAIN 202
#define MOVE_ENDURE 203
#define MOVE_CHARM 204
#define MOVE_ROLLOUT 205
#define MOVE_FALSE_SWIPE 206
#define MOVE_SWAGGER 207
#define MOVE_MILK_DRINK 208
#define MOVE_SPARK 209
#define MOVE_FURY_CUTTER 210
#define MOVE_STEEL_WING 211
#define MOVE_MEAN_LOOK 212
#define MOVE_ATTRACT 213
#define MOVE_SLEEP_TALK 214
#define MOVE_HEAL_BELL 215
#define MOVE_RETURN 216
#define MOVE_PRESENT 217
#define MOVE_FRUSTRATION 218
#define MOVE_SAFEGUARD 219
#define MOVE_PAIN_SPLIT 220
#define MOVE_SACRED_FIRE 221
#define MOVE_MAGNITUDE 222
#define MOVE_DYNAMIC_PUNCH 223
#define MOVE_MEGAHORN 224
#define MOVE_DRAGON_BREATH 225
#define MOVE_BATON_PASS 226
#define MOVE_ENCORE 227
#define MOVE_PURSUIT 228
#define MOVE_RAPID_SPIN 229
#define MOVE_SWEET_SCENT 230
#define MOVE_IRON_TAIL 231
#define MOVE_METAL_CLAW 232
#define MOVE_VITAL_THROW 233
#define MOVE_MORNING_SUN 234
#define MOVE_SYNTHESIS 235
#define MOVE_MOONLIGHT 236
#define MOVE_HIDDEN_POWER 237
#define MOVE_CROSS_CHOP 238
#define MOVE_TWISTER 239
#define MOVE_RAIN_DANCE 240
#define MOVE_SUNNY_DAY 241
#define MOVE_CRUNCH 242
#define MOVE_MIRROR_COAT 243
#define MOVE_PSYCH_UP 244
#define MOVE_EXTREME_SPEED 245
#define MOVE_ANCIENT_POWER 246
#define MOVE_SHADOW_BALL 247
#define MOVE_FUTURE_SIGHT 248
#define MOVE_ROCK_SMASH 249
#define MOVE_WHIRLPOOL 250
#define MOVE_BEAT_UP 251
#define MOVE_FAKE_OUT 252
#define MOVE_UPROAR 253
#define MOVE_STOCKPILE 254
#define MOVE_SPIT_UP 255
#define MOVE_SWALLOW 256
#define MOVE_HEAT_WAVE 257
#define MOVE_HAIL 258
#define MOVE_TORMENT 259
#define MOVE_FLATTER 260
#define MOVE_WILL_O_WISP 261
#define MOVE_MEMENTO 262
#define MOVE_FACADE 263
#define MOVE_FOCUS_PUNCH 264
#define MOVE_SMELLING_SALT 265
#define MOVE_FOLLOW_ME 266
#define MOVE_NATURE_POWER 267
#define MOVE_CHARGE 268
#define MOVE_TAUNT 269
#define MOVE_HELPING_HAND 270
#define MOVE_TRICK 271
#define MOVE_ROLE_PLAY 272
#define MOVE_WISH 273
#define MOVE_ASSIST 274
#define MOVE_INGRAIN 275
#define MOVE_SUPERPOWER 276
#define MOVE_MAGIC_COAT 277
#define MOVE_RECYCLE 278
#define MOVE_REVENGE 279
#define MOVE_BRICK_BREAK 280
#define MOVE_YAWN 281
#define MOVE_KNOCK_OFF 282
#define MOVE_ENDEAVOR 283
#define MOVE_ERUPTION 284
#define MOVE_SKILL_SWAP 285
#define MOVE_IMPRISON 286
#define MOVE_REFRESH 287
#define MOVE_GRUDGE 288
#define MOVE_SNATCH 289
#define MOVE_SECRET_POWER 290
#define MOVE_DIVE 291
#define MOVE_ARM_THRUST 292
#define MOVE_CAMOUFLAGE 293
#define MOVE_TAIL_GLOW 294
#define MOVE_LUSTER_PURGE 295
#define MOVE_MIST_BALL 296
#define MOVE_FEATHER_DANCE 297
#define MOVE_TEETER_DANCE 298
#define MOVE_BLAZE_KICK 299
#define MOVE_MUD_SPORT 300
#define MOVE_ICE_BALL 301
#define MOVE_NEEDLE_ARM 302
#define MOVE_SLACK_OFF 303
#define MOVE_HYPER_VOICE 304
#define MOVE_POISON_FANG 305
#define MOVE_CRUSH_CLAW 306
#define MOVE_BLAST_BURN 307
#define MOVE_HYDRO_CANNON 308
#define MOVE_METEOR_MASH 309
#define MOVE_ASTONISH 310
#define MOVE_WEATHER_BALL 311
#define MOVE_AROMATHERAPY 312
#define MOVE_FAKE_TEARS 313
#define MOVE_AIR_CUTTER 314
#define MOVE_OVERHEAT 315
#define MOVE_ODOR_SLEUTH 316
#define MOVE_ROCK_TOMB 317
#define MOVE_SILVER_WIND 318
#define MOVE_METAL_SOUND 319
#define MOVE_GRASS_WHISTLE 320
#define MOVE_TICKLE 321
#define MOVE_COSMIC_POWER 322
#define MOVE_WATER_SPOUT 323
#define MOVE_SIGNAL_BEAM 324
#define MOVE_SHADOW_PUNCH 325
#define MOVE_EXTRASENSORY 326
#define MOVE_SKY_UPPERCUT 327
#define MOVE_SAND_TOMB 328
#define MOVE_SHEER_COLD 329
#define MOVE_MUDDY_WATER 330
#define MOVE_BULLET_SEED 331
#define MOVE_AERIAL_ACE 332
#define MOVE_ICICLE_SPEAR 333
#define MOVE_IRON_DEFENSE 334
#define MOVE_BLOCK 335
#define MOVE_HOWL 336
#define MOVE_DRAGON_CLAW 337
#define MOVE_FRENZY_PLANT 338
#define MOVE_BULK_UP 339
#define MOVE_BOUNCE 340
#define MOVE_MUD_SHOT 341
#define MOVE_POISON_TAIL 342
#define MOVE_COVET 343
#define MOVE_VOLT_TACKLE 344
#define MOVE_MAGICAL_LEAF 345
#define MOVE_WATER_SPORT 346
#define MOVE_CALM_MIND 347
#define MOVE_LEAF_BLADE 348
#define MOVE_DRAGON_DANCE 349
#define MOVE_ROCK_BLAST 350
#define MOVE_SHOCK_WAVE 351
#define MOVE_WATER_PULSE 352
#define MOVE_DOOM_DESIRE 353
#define MOVE_PSYCHO_BOOST 354

#define MOVES_COUNT 355

// Used for checks for moves affected by Disable, Mimic, etc.
#define MOVE_UNAVAILABLE 0xFFFF

#define MOVETUTOR_MEGA_PUNCH    0
#define MOVETUTOR_SWORDS_DANCE  1
#define MOVETUTOR_MEGA_KICK     2
#define MOVETUTOR_BODY_SLAM     3
#define MOVETUTOR_DOUBLE_EDGE   4
#define MOVETUTOR_COUNTER       5
#define MOVETUTOR_SEISMIC_TOSS  6
#define MOVETUTOR_MIMIC         7
#define MOVETUTOR_METRONOME     8
#define MOVETUTOR_SOFT_BOILED   9
#define MOVETUTOR_DREAM_EATER  10
#define MOVETUTOR_THUNDER_WAVE 11
#define MOVETUTOR_EXPLOSION    12
#define MOVETUTOR_ROCK_SLIDE   13
#define MOVETUTOR_SUBSTITUTE   14
#define MOVETUTOR_FRENZY_PLANT 15
#define MOVETUTOR_BLAST_BURN   16
#define MOVETUTOR_HYDRO_CANNON 17

#endif  // GUARD_CONSTANTS_MOVES_H
#ifndef GUARD_CONSTANTS_SPECIES_H
#define GUARD_CONSTANTS_SPECIES_H

#define SPECIES_NONE 0
#define SPECIES_BULBASAUR 1
#define SPECIES_IVYSAUR 2
#define SPECIES_VENUSAUR 3
#define SPECIES_CHARMANDER 4
#define SPECIES_CHARMELEON 5
#define SPECIES_CHARIZARD 6
#define SPECIES_SQUIRTLE 7
#define SPECIES_WARTORTLE 8
#define SPECIES_BLASTOISE 9
#define SPECIES_CATERPIE 10
#define SPECIES_METAPOD 11
#define SPECIES_BUTTERFREE 12
#define SPECIES_WEEDLE 13
#define SPECIES_KAKUNA 14
#define SPECIES_BEEDRILL 15
#define SPECIES_PIDGEY 16
#define SPECIES_PIDGEOTTO 17
#define SPECIES_PIDGEOT 18
#define SPECIES_RATTATA 19
#define SPECIES_RATICATE 20
#define SPECIES_SPEAROW 21
#define SPECIES_FEAROW 22
#define SPECIES_EKANS 23
#define SPECIES_ARBOK 24
#define SPECIES_PIKACHU 25
#define SPECIES_RAICHU 26
#define SPECIES_SANDSHREW 27
#define SPECIES_SANDSLASH 28
#define SPECIES_NIDORAN_F 29
#define SPECIES_NIDORINA 30
#define SPECIES_NIDOQUEEN 31
#define SPECIES_NIDORAN_M 32
#define SPECIES_NIDORINO 33
#define SPECIES_NIDOKING 34
#define SPECIES_CLEFAIRY 35
#define SPECIES_CLEFABLE 36
#define SPECIES_VULPIX 37
#define SPECIES_NINETALES 38
#define SPECIES_JIGGLYPUFF 39
#define SPECIES_WIGGLYTUFF 40
#define SPECIES_ZUBAT 41
#define SPECIES_GOLBAT 42
#define SPECIES_ODDISH 43
#define SPECIES_GLOOM 44
#define SPECIES_VILEPLUME 45
#define SPECIES_PARAS 46
#define SPECIES_PARASECT 47
#define SPECIES_VENONAT 48
#define SPECIES_VENOMOTH 49
#define SPECIES_DIGLETT 50
#define SPECIES_DUGTRIO 51
#define SPECIES_MEOWTH 52
#define SPECIES_PERSIAN 53
#define SPECIES_PSYDUCK 54
#define SPECIES_GOLDUCK 55
#define SPECIES_MANKEY 56
#define SPECIES_PRIMEAPE 57
#define SPECIES_GROWLITHE 58
#define SPECIES_ARCANINE 59
#define SPECIES_POLIWAG 60
#define SPECIES_POLIWHIRL 61
#define SPECIES_POLIWRATH 62
#define SPECIES_ABRA 63
#define SPECIES_KADABRA 64
#define SPECIES_ALAKAZAM 65
#define SPECIES_MACHOP 66
#define SPECIES_MACHOKE 67
#define SPECIES_MACHAMP 68
#define SPECIES_BELLSPROUT 69
#define SPECIES_WEEPINBELL 70
#define SPECIES_VICTREEBEL 71
#define SPECIES_TENTACOOL 72
#define SPECIES_TENTACRUEL 73
#define SPECIES_GEODUDE 74
#define SPECIES_GRAVELER 75
#define SPECIES_GOLEM 76
#define SPECIES_PONYTA 77
#define SPECIES_RAPIDASH 78
#define SPECIES_SLOWPOKE 79
#define SPECIES_SLOWBRO 80
#define SPECIES_MAGNEMITE 81
#define SPECIES_MAGNETON 82
#define SPECIES_FARFETCHD 83
#define SPECIES_DODUO 84
#define SPECIES_DODRIO 85
#define SPECIES_SEEL 86
#define SPECIES_DEWGONG 87
#define SPECIES_GRIMER 88
#define SPECIES_MUK 89
#define SPECIES_SHELLDER 90
#define SPECIES_CLOYSTER 91
#define SPECIES_GASTLY 92
#define SPECIES_HAUNTER 93
#define SPECIES_GENGAR 94
#define SPECIES_ONIX 95
#define SPECIES_DROWZEE 96
#define SPECIES_HYPNO 97
#define SPECIES_KRABBY 98
#define SPECIES_KINGLER 99
#define SPECIES_VOLTORB 100
#define SPECIES_ELECTRODE 101
#define SPECIES_EXEGGCUTE 102
#define SPECIES_EXEGGUTOR 103
#define SPECIES_CUBONE 104
#define SPECIES_MAROWAK 105
#define SPECIES_HITMONLEE 106
#define SPECIES_HITMONCHAN 107
#define SPECIES_LICKITUNG 108
#define SPECIES_KOFFING 109
#define SPECIES_WEEZING 110
#define SPECIES_RHYHORN 111
#define SPECIES_RHYDON 112
#define SPECIES_CHANSEY 113
#define SPECIES_TANGELA 114
#define SPECIES_KANGASKHAN 115
#define SPECIES_HORSEA 116
#define SPECIES_SEADRA 117
#define SPECIES_GOLDEEN 118
#define SPECIES_SEAKING 119
#define SPECIES_STARYU 120
#define SPECIES_STARMIE 121
#define SPECIES_MR_MIME 122
#define SPECIES_SCYTHER 123
#define SPECIES_JYNX 124
#define SPECIES_ELECTABUZZ 125
#define SPECIES_MAGMAR 126
#define SPECIES_PINSIR 127
#define SPECIES_TAUROS 128
#define SPECIES_MAGIKARP 129
#define SPECIES_GYARADOS 130
#define SPECIES_LAPRAS 131
#define SPECIES_DITTO 132
#define SPECIES_EEVEE 133
#define SPECIES_VAPOREON 134
#define SPECIES_JOLTEON 135
#define SPECIES_FLAREON 136
#define SPECIES_PORYGON 137
#define SPECIES_OMANYTE 138
#define SPECIES_OMASTAR 139
#define SPECIES_KABUTO 140
#define SPECIES_KABUTOPS 141
#define SPECIES_AERODACTYL 142
#define SPECIES_SNORLAX 143
#define SPECIES_ARTICUNO 144
#define SPECIES_ZAPDOS 145
#define SPECIES_MOLTRES 146
#define SPECIES_DRATINI 147
#define SPECIES_DRAGONAIR 148
#define SPECIES_DRAGONITE 149
#define SPECIES_MEWTWO 150
#define SPECIES_MEW 151

#define KANTO_SPECIES_END SPECIES_MEW

#define SPECIES_CHIKORITA 152
#define SPECIES_BAYLEEF 153
#define SPECIES_MEGANIUM 154
#define SPECIES_CYNDAQUIL 155
#define SPECIES_QUILAVA 156
#define SPECIES_TYPHLOSION 157
#define SPECIES_TOTODILE 158
#define SPECIES_CROCONAW 159
#define SPECIES_FERALIGATR 160
#define SPECIES_SENTRET 161
#define SPECIES_FURRET 162
#define SPECIES_HOOTHOOT 163
#define SPECIES_NOCTOWL 164
#define SPECIES_LEDYBA 165
#define SPECIES_LEDIAN 166
#define SPECIES_SPINARAK 167
#define SPECIES_ARIADOS 168
#define SPECIES_CROBAT 169
#define SPECIES_CHINCHOU 170
#define SPECIES_LANTURN 171
#define SPECIES_PICHU 172
#define SPECIES_CLEFFA 173
#define SPECIES_IGGLYBUFF 174
#define SPECIES_TOGEPI 175
#define SPECIES_TOGETIC 176
#define SPECIES_NATU 177
#define SPECIES_XATU 178
#define SPECIES_MAREEP 179
#define SPECIES_FLAAFFY 180
#define SPECIES_AMPHAROS 181
#define SPECIES_BELLOSSOM 182
#define SPECIES_MARILL 183
#define SPECIES_AZUMARILL 184
#define SPECIES_SUDOWOODO 185
#define SPECIES_POLITOED 186
#define SPECIES_HOPPIP 187
#define SPECIES_SKIPLOOM 188
#define SPECIES_JUMPLUFF 189
#define SPECIES_AIPOM 190
#define SPECIES_SUNKERN 191
#define SPECIES_SUNFLORA 192
#define SPECIES_YANMA 193
#define SPECIES_WOOPER 194
#define SPECIES_QUAGSIRE 195
#define SPECIES_ESPEON 196
#define SPECIES_UMBREON 197
#define SPECIES_MURKROW 198
#define SPECIES_SLOWKING 199
#define SPECIES_MISDREAVUS 200
#define SPECIES_UNOWN 201
#define SPECIES_WOBBUFFET 202
#define SPECIES_GIRAFARIG 203
#define SPECIES_PINECO 204
#define SPECIES_FORRETRESS 205
#define SPECIES_DUNSPARCE 206
#define SPECIES_GLIGAR 207
#define SPECIES_STEELIX 208
#define SPECIES_SNUBBULL 209
#define SPECIES_GRANBULL 210
#define SPECIES_QWILFISH 211
#define SPECIES_SCIZOR 212
#define SPECIES_SHUCKLE 213
#define SPECIES_HERACROSS 214
#define SPECIES_SNEASEL 215
#define SPECIES_TEDDIURSA 216
#define SPECIES_URSARING 217
#define SPECIES_SLUGMA 218
#define SPECIES_MAGCARGO 219
#define SPECIES_SWINUB 220
#define SPECIES_PILOSWINE 221
#define SPECIES_CORSOLA 222
#define SPECIES_REMORAID 223
#define SPECIES_OCTILLERY 224
#define SPECIES_DELIBIRD 225
#define SPECIES_MANTINE 226
#define SPECIES_SKARMORY 227
#define SPECIES_HOUNDOUR 228
#define SPECIES_HOUNDOOM 229
#define SPECIES_KINGDRA 230
#define SPECIES_PHANPY 231
#define SPECIES_DONPHAN 232
#define SPECIES_PORYGON2 233
#define SPECIES_STANTLER 234
#define SPECIES_SMEARGLE 235
#define SPECIES_TYROGUE 236
#define SPECIES_HITMONTOP 237
#define SPECIES_SMOOCHUM 238
#define SPECIES_ELEKID 239
#define SPECIES_MAGBY 240
#define SPECIES_MILTANK 241
#define SPECIES_BLISSEY 242
#define SPECIES_RAIKOU 243
#define SPECIES_ENTEI 244
#define SPECIES_SUICUNE 245
#define SPECIES_LARVITAR 246
#define SPECIES_PUPITAR 247
#define SPECIES_TYRANITAR 248
#define SPECIES_LUGIA 249
#define SPECIES_HO_OH 250
#define SPECIES_CELEBI 251

#define SPECIES_OLD_UNOWN_B 252
#define SPECIES_OLD_UNOWN_C 253
#define SPECIES_OLD_UNOWN_D 254
#define SPECIES_OLD_UNOWN_E 255
#define SPECIES_OLD_UNOWN_F 256
#define SPECIES_OLD_UNOWN_G 257
#define SPECIES_OLD_UNOWN_H 258
#define SPECIES_OLD_UNOWN_I 259
#define SPECIES_OLD_UNOWN_J 260
#define SPECIES_OLD_UNOWN_K 261
#define SPECIES_OLD_UNOWN_L 262
#define SPECIES_OLD_UNOWN_M 263
#define SPECIES_OLD_UNOWN_N 264
#define SPECIES_OLD_UNOWN_O 265
#define SPECIES_OLD_UNOWN_P 266
#define SPECIES_OLD_UNOWN_Q 267
#define SPECIES_OLD_UNOWN_R 268
#define SPECIES_OLD_UNOWN_S 269
#define SPECIES_OLD_UNOWN_T 270
#define SPECIES_OLD_UNOWN_U 271
#define SPECIES_OLD_UNOWN_V 272
#define SPECIES_OLD_UNOWN_W 273
#define SPECIES_OLD_UNOWN_X 274
#define SPECIES_OLD_UNOWN_Y 275
#define SPECIES_OLD_UNOWN_Z 276

#define SPECIES_TREECKO 277
#define SPECIES_GROVYLE 278
#define SPECIES_SCEPTILE 279
#define SPECIES_TORCHIC 280
#define SPECIES_COMBUSKEN 281
#define SPECIES_BLAZIKEN 282
#define SPECIES_MUDKIP 283
#define SPECIES_MARSHTOMP 284
#define SPECIES_SWAMPERT 285
#define SPECIES_POOCHYENA 286
#define SPECIES_MIGHTYENA 287
#define SPECIES_ZIGZAGOON 288
#define SPECIES_LINOONE 289
#define SPECIES_WURMPLE 290
#define SPECIES_SILCOON 291
#define SPECIES_BEAUTIFLY 292
#define SPECIES_CASCOON 293
#define SPECIES_DUSTOX 294
#define SPECIES_LOTAD 295
#define SPECIES_LOMBRE 296
#define SPECIES_LUDICOLO 297
#define SPECIES_SEEDOT 298
#define SPECIES_NUZLEAF 299
#define SPECIES_SHIFTRY 300
#define SPECIES_NINCADA 301
#define SPECIES_NINJASK 302
#define SPECIES_SHEDINJA 303
#define SPECIES_TAILLOW 304
#define SPECIES_SWELLOW 305
#define SPECIES_SHROOMISH 306
#define SPECIES_BRELOOM 307
#define SPECIES_SPINDA 308
#define SPECIES_WINGULL 309
#define SPECIES_PELIPPER 310
#define SPECIES_SURSKIT 311
#define SPECIES_MASQUERAIN 312
#define SPECIES_WAILMER 313
#define SPECIES_WAILORD 314
#define SPECIES_SKITTY 315
#define SPECIES_DELCATTY 316
#define SPECIES_KECLEON 317
#define SPECIES_BALTOY 318
#define SPECIES_CLAYDOL 319
#define SPECIES_NOSEPASS 320
#define SPECIES_TORKOAL 321
#define SPECIES_SABLEYE 322
#define SPECIES_BARBOACH 323
#define SPECIES_WHISCASH 324
#define SPECIES_LUVDISC 325
#define SPECIES_CORPHISH 326
#define SPECIES_CRAWDAUNT 327
#define SPECIES_FEEBAS 328
#define SPECIES_MILOTIC 329
#define SPECIES_CARVANHA 330
#define SPECIES_SHARPEDO 331
#define SPECIES_TRAPINCH 332
#define SPECIES_VIBRAVA 333
#define SPECIES_FLYGON 334
#define SPECIES_MAKUHITA 335
#define SPECIES_HARIYAMA 336
#define SPECIES_ELECTRIKE 337
#define SPECIES_MANECTRIC 338
#define SPECIES_NUMEL 339
#define SPECIES_CAMERUPT 340
#define SPECIES_SPHEAL 341
#define SPECIES_SEALEO 342
#define SPECIES_WALREIN 343
#define SPECIES_CACNEA 344
#define SPECIES_CACTURNE 345
#define SPECIES_SNORUNT 346
#define SPECIES_GLALIE 347
#define SPECIES_LUNATONE 348
#define SPECIES_SOLROCK 349
#define SPECIES_AZURILL 350
#define SPECIES_SPOINK 351
#define SPECIES_GRUMPIG 352
#define SPECIES_PLUSLE 353
#define SPECIES_MINUN 354
#define SPECIES_MAWILE 355
#define SPECIES_MEDITITE 356
#define SPECIES_MEDICHAM 357
#define SPECIES_SWABLU 358
#define SPECIES_ALTARIA 359
#define SPECIES_WYNAUT 360
#define SPECIES_DUSKULL 361
#define SPECIES_DUSCLOPS 362
#define SPECIES_ROSELIA 363
#define SPECIES_SLAKOTH 364
#define SPECIES_VIGOROTH 365
#define SPECIES_SLAKING 366
#define SPECIES_GULPIN 367
#define SPECIES_SWALOT 368
#define SPECIES_TROPIUS 369
#define SPECIES_WHISMUR 370
#define SPECIES_LOUDRED 371
#define SPECIES_EXPLOUD 372
#define SPECIES_CLAMPERL 373
#define SPECIES_HUNTAIL 374
#define SPECIES_GOREBYSS 375
#define SPECIES_ABSOL 376
#define SPECIES_SHUPPET 377
#define SPECIES_BANETTE 378
#define SPECIES_SEVIPER 379
#define SPECIES_ZANGOOSE 380
#define SPECIES_RELICANTH 381
#define SPECIES_ARON 382
#define SPECIES_LAIRON 383
#define SPECIES_AGGRON 384
#define SPECIES_CASTFORM 385
#define SPECIES_VOLBEAT 386
#define SPECIES_ILLUMISE 387
#define SPECIES_LILEEP 388
#define SPECIES_CRADILY 389
#define SPECIES_ANORITH 390
#define SPECIES_ARMALDO 391
#define SPECIES_RALTS 392
#define SPECIES_KIRLIA 393
#define SPECIES_GARDEVOIR 394
#define SPECIES_BAGON 395
#define SPECIES_SHELGON 396
#define SPECIES_SALAMENCE 397
#define SPECIES_BELDUM 398
#define SPECIES_METANG 399
#define SPECIES_METAGROSS 400
#define SPECIES_REGIROCK 401
#define SPECIES_REGICE 402
#define SPECIES_REGISTEEL 403
#define SPECIES_KYOGRE 404
#define SPECIES_GROUDON 405
#define SPECIES_RAYQUAZA 406
#define SPECIES_LATIAS 407
#define SPECIES_LATIOS 408
#define SPECIES_JIRACHI 409
#define SPECIES_DEOXYS 410
#define SPECIES_CHIMECHO 411
#define SPECIES_EGG 412

#define NUM_SPECIES SPECIES_EGG

#define SPECIES_UNOWN_B (NUM_SPECIES + 1)
#define SPECIES_UNOWN_C (NUM_SPECIES + 2)
#define SPECIES_UNOWN_D (NUM_SPECIES + 3)
#define SPECIES_UNOWN_E (NUM_SPECIES + 4)
#define SPECIES_UNOWN_F (NUM_SPECIES + 5)
#define SPECIES_UNOWN_G (NUM_SPECIES + 6)
#define SPECIES_UNOWN_H (NUM_SPECIES + 7)
#define SPECIES_UNOWN_I (NUM_SPECIES + 8)
#define SPECIES_UNOWN_J (NUM_SPECIES + 9)
#define SPECIES_UNOWN_K (NUM_SPECIES + 10)
#define SPECIES_UNOWN_L (NUM_SPECIES + 11)
#define SPECIES_UNOWN_M (NUM_SPECIES + 12)
#define SPECIES_UNOWN_N (NUM_SPECIES + 13)
#define SPECIES_UNOWN_O (NUM_SPECIES + 14)
#define SPECIES_UNOWN_P (NUM_SPECIES + 15)
#define SPECIES_UNOWN_Q (NUM_SPECIES + 16)
#define SPECIES_UNOWN_R (NUM_SPECIES + 17)
#define SPECIES_UNOWN_S (NUM_SPECIES + 18)
#define SPECIES_UNOWN_T (NUM_SPECIES + 19)
#define SPECIES_UNOWN_U (NUM_SPECIES + 20)
#define SPECIES_UNOWN_V (NUM_SPECIES + 21)
#define SPECIES_UNOWN_W (NUM_SPECIES + 22)
#define SPECIES_UNOWN_X (NUM_SPECIES + 23)
#define SPECIES_UNOWN_Y (NUM_SPECIES + 24)
#define SPECIES_UNOWN_Z (NUM_SPECIES + 25)
#define SPECIES_UNOWN_EMARK (NUM_SPECIES + 26)
#define SPECIES_UNOWN_QMARK (NUM_SPECIES + 27)

#endif  // GUARD_CONSTANTS_SPECIES_H
#ifndef GUARD_HOLD_EFFECTS_H
#define GUARD_HOLD_EFFECTS_H

#define HOLD_EFFECT_NONE            0
#define HOLD_EFFECT_RESTORE_HP      1
#define HOLD_EFFECT_CURE_PAR        2
#define HOLD_EFFECT_CURE_SLP        3
#define HOLD_EFFECT_CURE_PSN        4
#define HOLD_EFFECT_CURE_BRN        5
#define HOLD_EFFECT_CURE_FRZ        6
#define HOLD_EFFECT_RESTORE_PP      7
#define HOLD_EFFECT_CURE_CONFUSION  8
#define HOLD_EFFECT_CURE_STATUS     9
#define HOLD_EFFECT_CONFUSE_SPICY  10
#define HOLD_EFFECT_CONFUSE_DRY    11
#define HOLD_EFFECT_CONFUSE_SWEET  12
#define HOLD_EFFECT_CONFUSE_BITTER 13
#define HOLD_EFFECT_CONFUSE_SOUR   14
#define HOLD_EFFECT_ATTACK_UP      15
#define HOLD_EFFECT_DEFENSE_UP     16
#define HOLD_EFFECT_SPEED_UP       17
#define HOLD_EFFECT_SP_ATTACK_UP   18
#define HOLD_EFFECT_SP_DEFENSE_UP  19
#define HOLD_EFFECT_CRITICAL_UP    20
#define HOLD_EFFECT_RANDOM_STAT_UP 21
#define HOLD_EFFECT_EVASION_UP     22
#define HOLD_EFFECT_RESTORE_STATS  23
#define HOLD_EFFECT_MACHO_BRACE    24
#define HOLD_EFFECT_EXP_SHARE      25
#define HOLD_EFFECT_QUICK_CLAW     26
#define HOLD_EFFECT_FRIENDSHIP_UP  27
#define HOLD_EFFECT_CURE_ATTRACT   28
#define HOLD_EFFECT_CHOICE_BAND    29
#define HOLD_EFFECT_FLINCH         30
#define HOLD_EFFECT_BUG_POWER      31
#define HOLD_EFFECT_DOUBLE_PRIZE   32
#define HOLD_EFFECT_REPEL          33
#define HOLD_EFFECT_SOUL_DEW       34
#define HOLD_EFFECT_DEEP_SEA_TOOTH 35
#define HOLD_EFFECT_DEEP_SEA_SCALE 36
#define HOLD_EFFECT_CAN_ALWAYS_RUN 37
#define HOLD_EFFECT_PREVENT_EVOLVE 38
#define HOLD_EFFECT_FOCUS_BAND     39
#define HOLD_EFFECT_LUCKY_EGG      40
#define HOLD_EFFECT_SCOPE_LENS     41
#define HOLD_EFFECT_STEEL_POWER    42
#define HOLD_EFFECT_LEFTOVERS      43
#define HOLD_EFFECT_DRAGON_SCALE   44
#define HOLD_EFFECT_LIGHT_BALL     45
#define HOLD_EFFECT_GROUND_POWER   46
#define HOLD_EFFECT_ROCK_POWER     47
#define HOLD_EFFECT_GRASS_POWER    48
#define HOLD_EFFECT_DARK_POWER     49
#define HOLD_EFFECT_FIGHTING_POWER 50
#define HOLD_EFFECT_ELECTRIC_POWER 51
#define HOLD_EFFECT_WATER_POWER    52
#define HOLD_EFFECT_FLYING_POWER   53
#define HOLD_EFFECT_POISON_POWER   54
#define HOLD_EFFECT_ICE_POWER      55
#define HOLD_EFFECT_GHOST_POWER    56
#define HOLD_EFFECT_PSYCHIC_POWER  57
#define HOLD_EFFECT_FIRE_POWER     58
#define HOLD_EFFECT_DRAGON_POWER   59
#define HOLD_EFFECT_NORMAL_POWER   60
#define HOLD_EFFECT_UP_GRADE       61
#define HOLD_EFFECT_SHELL_BELL     62
#define HOLD_EFFECT_LUCKY_PUNCH    63
#define HOLD_EFFECT_METAL_POWDER   64
#define HOLD_EFFECT_THICK_CLUB     65
#define HOLD_EFFECT_STICK          66

#endif // GUARD_HOLD_EFFECTS_H
#ifndef GUARD_CONSTANTS_FLAGS_H
#define GUARD_CONSTANTS_FLAGS_H


// Temporary Flags
// These temporary flags are are cleared every time a map is loaded. They are used
// for things like shortening an NPCs introduction text if the player already spoke
// to them once.
#define TEMP_FLAGS_START 0x0
#define FLAG_TEMP_1      (TEMP_FLAGS_START + 0x01)
#define FLAG_TEMP_2      (TEMP_FLAGS_START + 0x02)
#define FLAG_TEMP_3      (TEMP_FLAGS_START + 0x03)
#define FLAG_TEMP_4      (TEMP_FLAGS_START + 0x04)
#define FLAG_TEMP_5      (TEMP_FLAGS_START + 0x05)
#define FLAG_TEMP_6      (TEMP_FLAGS_START + 0x06)
#define FLAG_TEMP_7      (TEMP_FLAGS_START + 0x07)
#define FLAG_TEMP_8      (TEMP_FLAGS_START + 0x08)
#define FLAG_TEMP_9      (TEMP_FLAGS_START + 0x09)
#define FLAG_TEMP_A      (TEMP_FLAGS_START + 0x0A)
#define FLAG_TEMP_B      (TEMP_FLAGS_START + 0x0B)
#define FLAG_TEMP_C      (TEMP_FLAGS_START + 0x0C)
#define FLAG_TEMP_D      (TEMP_FLAGS_START + 0x0D)
#define FLAG_TEMP_E      (TEMP_FLAGS_START + 0x0E)
#define FLAG_TEMP_F      (TEMP_FLAGS_START + 0x0F)
#define FLAG_TEMP_10     (TEMP_FLAGS_START + 0x10)

// Used for obstacles (e.g. cut trees and rock smash rocks)
#define FLAG_TEMP_11     (TEMP_FLAGS_START + 0x11)
#define FLAG_TEMP_12     (TEMP_FLAGS_START + 0x12)
#define FLAG_TEMP_13     (TEMP_FLAGS_START + 0x13)
#define FLAG_TEMP_14     (TEMP_FLAGS_START + 0x14)
#define FLAG_TEMP_15     (TEMP_FLAGS_START + 0x15)
#define FLAG_TEMP_16     (TEMP_FLAGS_START + 0x16)
#define FLAG_TEMP_17     (TEMP_FLAGS_START + 0x17)
#define FLAG_TEMP_18     (TEMP_FLAGS_START + 0x18)
#define FLAG_TEMP_19     (TEMP_FLAGS_START + 0x19)
#define FLAG_TEMP_1A     (TEMP_FLAGS_START + 0x1A)
#define FLAG_TEMP_1B     (TEMP_FLAGS_START + 0x1B)
#define FLAG_TEMP_1C     (TEMP_FLAGS_START + 0x1C)
#define FLAG_TEMP_1D     (TEMP_FLAGS_START + 0x1D)
#define FLAG_TEMP_1E     (TEMP_FLAGS_START + 0x1E)
#define FLAG_TEMP_1F     (TEMP_FLAGS_START + 0x1F)
#define TEMP_FLAGS_END   FLAG_TEMP_1F

#define FLAG_0x020               0x020
#define FLAG_0x021               0x021
#define FLAG_0x022               0x022
#define FLAG_0x023               0x023
#define FLAG_0x024               0x024
#define FLAG_0x025               0x025
#define FLAG_0x026               0x026
#define FLAG_0x027               0x027

// Hide/show flags
#define FLAG_HIDE_BULBASAUR_BALL                           0x028
#define FLAG_HIDE_SQUIRTLE_BALL                            0x029
#define FLAG_HIDE_CHARMANDER_BALL                          0x02A
#define FLAG_HIDE_OAK_IN_HIS_LAB                           0x02B
#define FLAG_HIDE_OAK_IN_PALLET_TOWN                       0x02C
#define FLAG_HIDE_RIVAL_IN_LAB                             0x02D
#define FLAG_HIDE_PEWTER_CITY_GYM_GUIDE                    0x02E
#define FLAG_HIDE_DOME_FOSSIL                              0x02F
#define FLAG_HIDE_HELIX_FOSSIL                             0x030
#define FLAG_HIDE_NUGGET_BRIDGE_ROCKET                     0x031
#define FLAG_HIDE_BILL_CLEFAIRY                            0x032
#define FLAG_HIDE_BILL_HUMAN_SEA_COTTAGE                   0x033
#define FLAG_HIDE_TOWER_FUJI                               0x034
#define FLAG_HIDE_POKEHOUSE_FUJI                           0x035
#define FLAG_HIDE_LIFT_KEY                                 0x036
#define FLAG_HIDE_SILPH_SCOPE                              0x037
#define FLAG_HIDE_HIDEOUT_GIOVANNI                         0x038
#define FLAG_HIDE_TOWN_MAP                                 0x039
#define FLAG_HIDE_POKEDEX                                  0x03A
#define FLAG_HIDE_CERULEAN_ROCKET                          0x03B
#define FLAG_HIDE_CERULEAN_RIVAL                           0x03C
#define FLAG_HIDE_SS_ANNE_RIVAL                            0x03D
#define FLAG_HIDE_SAFFRON_ROCKETS                          0x03E
#define FLAG_HIDE_SAFFRON_CIVILIANS                        0x03F
#define FLAG_HIDE_SEAFOAM_1F_BOULDER_1                     0x040
#define FLAG_HIDE_SEAFOAM_1F_BOULDER_2                     0x041
#define FLAG_HIDE_SEAFOAM_B1F_BOULDER_1                    0x042
#define FLAG_HIDE_SEAFOAM_B1F_BOULDER_2                    0x043
#define FLAG_HIDE_SEAFOAM_B2F_BOULDER_1                    0x044
#define FLAG_HIDE_SEAFOAM_B2F_BOULDER_2                    0x045
#define FLAG_HIDE_SEAFOAM_B3F_BOULDER_1                    0x046
#define FLAG_HIDE_SEAFOAM_B3F_BOULDER_2                    0x047
#define FLAG_HIDE_SEAFOAM_B3F_BOULDER_3                    0x048
#define FLAG_HIDE_SEAFOAM_B3F_BOULDER_4                    0x049
#define FLAG_HIDE_SEAFOAM_B3F_BOULDER_5                    0x04A
#define FLAG_HIDE_SEAFOAM_B3F_BOULDER_6                    0x04B
#define FLAG_HIDE_SEAFOAM_B4F_BOULDER_1                    0x04C
#define FLAG_HIDE_SEAFOAM_B4F_BOULDER_2                    0x04D
#define FLAG_HIDE_SILPH_RIVAL                              0x04E
#define FLAG_HIDE_ROUTE_22_RIVAL                           0x04F
#define FLAG_HIDE_PEWTER_MUSEUM_GUIDE                      0x050
#define FLAG_HIDE_TOWER_RIVAL                              0x051
#define FLAG_HIDE_MOLTRES                                  0x052
#define FLAG_HIDE_SILPH_ROCKETS                            0x053
#define FLAG_HIDE_ROUTE_12_SNORLAX                         0x054
#define FLAG_HIDE_VIRIDIAN_GIOVANNI                        0x055
#define FLAG_HIDE_OLD_AMBER                                0x056
#define FLAG_HIDE_EEVEE_BALL                               0x057
#define FLAG_HIDE_VICTORY_ROAD_2F_BOULDER                  0x058
#define FLAG_HIDE_VICTORY_ROAD_3F_BOULDER                  0x059
#define FLAG_HIDE_OAK_IN_CHAMP_ROOM                        0x05A
#define FLAG_HIDE_GAME_CORNER_ROCKET                       0x05B
#define FLAG_HIDE_CERULEAN_CAVE_GUARD                      0x05C
#define FLAG_HIDE_ZAPDOS                                   0x05D
#define FLAG_HIDE_TOWER_ROCKET_1                           0x05E
#define FLAG_HIDE_CELADON_ROCKETS                          0x05F
#define FLAG_HIDE_DOJO_HITMONLEE_BALL                      0x060
#define FLAG_HIDE_DOJO_HITMONCHAN_BALL                     0x061
#define FLAG_HIDE_CINNABAR_BILL                            0x062
#define FLAG_HIDE_UNION_ROOM_PLAYER_1                      0x063
#define FLAG_HIDE_UNION_ROOM_PLAYER_2                      0x064
#define FLAG_HIDE_UNION_ROOM_PLAYER_3                      0x065
#define FLAG_HIDE_UNION_ROOM_PLAYER_4                      0x066
#define FLAG_HIDE_UNION_ROOM_PLAYER_5                      0x067
#define FLAG_HIDE_UNION_ROOM_PLAYER_6                      0x068
#define FLAG_HIDE_UNION_ROOM_PLAYER_7                      0x069
#define FLAG_HIDE_UNION_ROOM_PLAYER_8                      0x06A
#define FLAG_HIDE_CINNABAR_SEAGALLOP                       0x06B
#define FLAG_HIDE_SAFFRON_FAN_CLUB_BLACK_BELT               0x06C
#define FLAG_HIDE_SAFFRON_FAN_CLUB_ROCKER                  0x06D
#define FLAG_HIDE_SAFFRON_FAN_CLUB_WOMAN                   0x06E
#define FLAG_HIDE_SAFFRON_FAN_CLUB_BEAUTY                  0x06F
#define FLAG_HIDE_MG_DELIVERYMEN                           0x070
#define FLAG_HIDE_ONE_ISLAND_BILL                          0x071
#define FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL               0x072
#define FLAG_HIDE_ONE_ISLAND_POKECENTER_CELIO              0x073
#define FLAG_HIDE_TWO_ISLAND_GAME_CORNER_BIKER             0x074
#define FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE          0x075
#define FLAG_HIDE_LOSTELLE_IN_HER_HOME                     0x076
#define FLAG_0x077                                         0x077
#define FLAG_0x078                                         0x078
#define FLAG_HIDE_THREE_ISLAND_BIKERS                      0x079
#define FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST                 0x07A
#define FLAG_HIDE_TWO_ISLAND_WOMAN                         0x07B
#define FLAG_HIDE_TWO_ISLAND_BEAUTY                        0x07C
#define FLAG_HIDE_TWO_ISLAND_POKE_MANIAC                   0x07D
#define FLAG_HIDE_THREE_ISLAND_ANTIBIKERS                  0x07E
#define FLAG_0x07F                                         0x07F
#define FLAG_HIDE_ROUTE_16_SNORLAX                         0x080
#define FLAG_HIDE_MEWTWO                                   0x081
#define FLAG_HIDE_ARTICUNO                                 0x082
#define FLAG_HIDE_TOWER_ROCKET_2                           0x083
#define FLAG_HIDE_TOWER_ROCKET_3                           0x084
#define FLAG_HIDE_POWER_PLANT_ELECTRODE_1                  0x085
#define FLAG_HIDE_POWER_PLANT_ELECTRODE_2                  0x086
#define FLAG_HIDE_SS_ANNE                                  0x087
#define FLAG_HIDE_FIVE_ISLAND_ROCKETS                      0x088
#define FLAG_HIDE_MT_EMBER_EXTERIOR_ROCKETS                0x089
#define FLAG_HIDE_RUBY                                     0x08A
#define FLAG_HIDE_ICEFALL_CAVE_LORELEI                     0x08B
#define FLAG_HIDE_LORELEI_IN_HER_HOUSE                     0x08C
#define FLAG_HIDE_ICEFALL_CAVE_ROCKETS                     0x08D
#define FLAG_HIDE_RUIN_VALLEY_SCIENTIST                    0x08E
#define FLAG_HIDE_SAPPHIRE                                 0x08F
#define FLAG_HIDE_DOTTED_HOLE_SCIENTIST                    0x090
#define FLAG_HIDE_THREE_ISLAND_LONE_BIKER                  0x091
#define FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY            0x092
#define FLAG_HIDE_LOST_CAVE_SELPHY                         0x093
#define FLAG_HIDE_RESORT_GORGEOUS_SELPHY                   0x094
#define FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY            0x095
#define FLAG_HIDE_SELPHYS_BUTLER                           0x096
#define FLAG_HIDE_FOUR_ISLAND_RIVAL                        0x097
#define FLAG_HIDE_SIX_ISLAND_POKECENTER_RIVAL              0x098
#define FLAG_HIDE_DEOXYS                                   0x099
#define FLAG_HIDE_BIRTH_ISLAND_METEORITE                   0x09A
#define FLAG_HIDE_LUGIA                                    0x09B
#define FLAG_HIDE_HO_OH                                    0x09C
#define FLAG_HIDE_POSTGAME_GOSSIPERS                       0x09D
#define FLAG_HIDE_FAME_CHECKER_ERIKA_JOURNALS              0x09E
#define FLAG_HIDE_FAME_CHECKER_KOGA_JOURNAL                0x09F
#define FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL            0x0A0
#define FLAG_HIDE_VERMILION_CITY_OAKS_AIDE                 0x0A1
#define FLAG_HIDE_CINNABAR_POKECENTER_BILL                 0x0A2
#define FLAG_HIDE_CREDITS_RIVAL                            0x0A3
#define FLAG_HIDE_CREDITS_OAK                              0x0A4
#define FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL                0x0A5
#define FLAG_HIDE_LORELEI_HOUSE_CHANSEY_DOLL               0x0A6
#define FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_F_DOLL            0x0A7
#define FLAG_HIDE_LORELEI_HOUSE_JIGGLYPUFF_DOLL            0x0A8
#define FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_M_DOLL            0x0A9
#define FLAG_HIDE_LORELEIS_HOUSE_FEAROW_DOLL               0x0AA
#define FLAG_HIDE_LORELEIS_HOUSE_PIDGEOT_DOLL              0x0AB
#define FLAG_HIDE_LORELEIS_HOUSE_LAPRAS_DOLL               0x0AC
#define FLAG_HIDE_MISC_KANTO_ROCKETS                       0x0AD
#define FLAG_HIDE_SAFFRON_CITY_POKECENTER_SABRINA_JOURNALS 0x0AE

// Unused?
#define FLAG_0x0AF               0x0AF
#define FLAG_0x0B0               0x0B0
#define FLAG_0x0B1               0x0B1
#define FLAG_0x0B2               0x0B2
#define FLAG_0x0B3               0x0B3
#define FLAG_0x0B4               0x0B4
#define FLAG_0x0B5               0x0B5
#define FLAG_0x0B6               0x0B6
#define FLAG_0x0B7               0x0B7
#define FLAG_0x0B8               0x0B8
#define FLAG_0x0B9               0x0B9
#define FLAG_0x0BA               0x0BA
#define FLAG_0x0BB               0x0BB
#define FLAG_0x0BC               0x0BC
#define FLAG_0x0BD               0x0BD
#define FLAG_0x0BE               0x0BE
#define FLAG_0x0BF               0x0BF
#define FLAG_0x0C0               0x0C0
#define FLAG_0x0C1               0x0C1
#define FLAG_0x0C2               0x0C2
#define FLAG_0x0C3               0x0C3
#define FLAG_0x0C4               0x0C4
#define FLAG_0x0C5               0x0C5
#define FLAG_0x0C6               0x0C6
#define FLAG_0x0C7               0x0C7
#define FLAG_0x0C8               0x0C8
#define FLAG_0x0C9               0x0C9
#define FLAG_0x0CA               0x0CA
#define FLAG_0x0CB               0x0CB
#define FLAG_0x0CC               0x0CC
#define FLAG_0x0CD               0x0CD
#define FLAG_0x0CE               0x0CE
#define FLAG_0x0CF               0x0CF
#define FLAG_0x0D0               0x0D0
#define FLAG_0x0D1               0x0D1
#define FLAG_0x0D2               0x0D2
#define FLAG_0x0D3               0x0D3
#define FLAG_0x0D4               0x0D4
#define FLAG_0x0D5               0x0D5
#define FLAG_0x0D6               0x0D6
#define FLAG_0x0D7               0x0D7
#define FLAG_0x0D8               0x0D8
#define FLAG_0x0D9               0x0D9
#define FLAG_0x0DA               0x0DA
#define FLAG_0x0DB               0x0DB
#define FLAG_0x0DC               0x0DC
#define FLAG_0x0DD               0x0DD
#define FLAG_0x0DE               0x0DE
#define FLAG_0x0DF               0x0DF
#define FLAG_0x0E0               0x0E0
#define FLAG_0x0E1               0x0E1
#define FLAG_0x0E2               0x0E2
#define FLAG_0x0E3               0x0E3
#define FLAG_0x0E4               0x0E4
#define FLAG_0x0E5               0x0E5
#define FLAG_0x0E6               0x0E6
#define FLAG_0x0E7               0x0E7
#define FLAG_0x0E8               0x0E8
#define FLAG_0x0E9               0x0E9
#define FLAG_0x0EA               0x0EA
#define FLAG_0x0EB               0x0EB
#define FLAG_0x0EC               0x0EC
#define FLAG_0x0ED               0x0ED
#define FLAG_0x0EE               0x0EE
#define FLAG_0x0EF               0x0EF
#define FLAG_0x0F0               0x0F0
#define FLAG_0x0F1               0x0F1
#define FLAG_0x0F2               0x0F2
#define FLAG_0x0F3               0x0F3
#define FLAG_0x0F4               0x0F4
#define FLAG_0x0F5               0x0F5
#define FLAG_0x0F6               0x0F6
#define FLAG_0x0F7               0x0F7
#define FLAG_0x0F8               0x0F8
#define FLAG_0x0F9               0x0F9
#define FLAG_0x0FA               0x0FA
#define FLAG_0x0FB               0x0FB
#define FLAG_0x0FC               0x0FC
#define FLAG_0x0FD               0x0FD
#define FLAG_0x0FE               0x0FE
#define FLAG_0x0FF               0x0FF
#define FLAG_0x100               0x100
#define FLAG_0x101               0x101
#define FLAG_0x102               0x102
#define FLAG_0x103               0x103
#define FLAG_0x104               0x104
#define FLAG_0x105               0x105
#define FLAG_0x106               0x106
#define FLAG_0x107               0x107
#define FLAG_0x108               0x108
#define FLAG_0x109               0x109
#define FLAG_0x10A               0x10A
#define FLAG_0x10B               0x10B
#define FLAG_0x10C               0x10C
#define FLAG_0x10D               0x10D
#define FLAG_0x10E               0x10E
#define FLAG_0x10F               0x10F
#define FLAG_0x110               0x110
#define FLAG_0x111               0x111
#define FLAG_0x112               0x112
#define FLAG_0x113               0x113
#define FLAG_0x114               0x114
#define FLAG_0x115               0x115
#define FLAG_0x116               0x116
#define FLAG_0x117               0x117
#define FLAG_0x118               0x118
#define FLAG_0x119               0x119
#define FLAG_0x11A               0x11A
#define FLAG_0x11B               0x11B
#define FLAG_0x11C               0x11C
#define FLAG_0x11D               0x11D
#define FLAG_0x11E               0x11E
#define FLAG_0x11F               0x11F
#define FLAG_0x120               0x120
#define FLAG_0x121               0x121
#define FLAG_0x122               0x122
#define FLAG_0x123               0x123
#define FLAG_0x124               0x124
#define FLAG_0x125               0x125
#define FLAG_0x126               0x126
#define FLAG_0x127               0x127
#define FLAG_0x128               0x128
#define FLAG_0x129               0x129
#define FLAG_0x12A               0x12A
#define FLAG_0x12B               0x12B
#define FLAG_0x12C               0x12C
#define FLAG_0x12D               0x12D
#define FLAG_0x12E               0x12E
#define FLAG_0x12F               0x12F
#define FLAG_0x130               0x130
#define FLAG_0x131               0x131
#define FLAG_0x132               0x132
#define FLAG_0x133               0x133
#define FLAG_0x134               0x134
#define FLAG_0x135               0x135
#define FLAG_0x136               0x136
#define FLAG_0x137               0x137
#define FLAG_0x138               0x138
#define FLAG_0x139               0x139
#define FLAG_0x13A               0x13A
#define FLAG_0x13B               0x13B
#define FLAG_0x13C               0x13C
#define FLAG_0x13D               0x13D
#define FLAG_0x13E               0x13E
#define FLAG_0x13F               0x13F
#define FLAG_0x140               0x140
#define FLAG_0x141               0x141
#define FLAG_0x142               0x142
#define FLAG_0x143               0x143
#define FLAG_0x144               0x144
#define FLAG_0x145               0x145
#define FLAG_0x146               0x146
#define FLAG_0x147               0x147
#define FLAG_0x148               0x148
#define FLAG_0x149               0x149
#define FLAG_0x14A               0x14A
#define FLAG_0x14B               0x14B
#define FLAG_0x14C               0x14C
#define FLAG_0x14D               0x14D
#define FLAG_0x14E               0x14E
#define FLAG_0x14F               0x14F
#define FLAG_0x150               0x150
#define FLAG_0x151               0x151
#define FLAG_0x152               0x152
#define FLAG_0x153               0x153

// Item ball hide/show
#define FLAG_HIDE_ROUTE2_ETHER                                  0x154
#define FLAG_HIDE_ROUTE2_PARALYZE_HEAL                          0x155
#define FLAG_HIDE_VIRIDIAN_FOREST_POKE_BALL                     0x156
#define FLAG_HIDE_VIRIDIAN_FOREST_ANTIDOTE                      0x157
#define FLAG_HIDE_VIRIDIAN_FOREST_POTION                        0x158
#define FLAG_HIDE_MT_MOON_1F_PARALYZE_HEAL                      0x159
#define FLAG_HIDE_MT_MOON_1F_TM09                               0x15A
#define FLAG_HIDE_MT_MOON_1F_POTION                             0x15B
#define FLAG_HIDE_MT_MOON_1F_RARE_CANDY                         0x15C
#define FLAG_HIDE_MT_MOON_1F_ESCAPE_ROPE                        0x15D
#define FLAG_HIDE_MT_MOON_1F_MOON_STONE                         0x15E
#define FLAG_HIDE_MT_MOON_B2F_STAR_PIECE                        0x15F
#define FLAG_HIDE_MT_MOON_B2F_TM46                              0x160
#define FLAG_HIDE_ROUTE4_TM05                                   0x161
#define FLAG_HIDE_ROUTE24_TM45                                  0x162
#define FLAG_HIDE_ROUTE25_TM43                                  0x163
#define FLAG_HIDE_SSANNE_1F_ROOM2_TM31                          0x164
#define FLAG_HIDE_SSANNE_2F_ROOM2_STARDUST                      0x165
#define FLAG_HIDE_SSANNE_2F_ROOM4_X_ATTACK                      0x166
#define FLAG_HIDE_SSANNE_B1F_ROOM2_TM44                         0x167
#define FLAG_HIDE_SSANNE_B1F_ROOM3_ETHER                        0x168
#define FLAG_HIDE_SSANNE_B1F_ROOM5_SUPER_POTION                 0x169
#define FLAG_HIDE_SSANNE_KITCHEN_GREAT_BALL                     0x16A
#define FLAG_HIDE_ROUTE9_TM40                                   0x16B
#define FLAG_HIDE_ROCKET_HIDEOUT_B1F_ESCAPE_ROPE                0x16C
#define FLAG_HIDE_ROCKET_HIDEOUT_B1F_HYPER_POTION               0x16D
#define FLAG_HIDE_ROCKET_HIDEOUT_B2F_X_SPEED                    0x16E
#define FLAG_HIDE_ROCKET_HIDEOUT_B2F_MOON_STONE                 0x16F
#define FLAG_HIDE_ROCKET_HIDEOUT_B2F_TM12                       0x170
#define FLAG_HIDE_ROCKET_HIDEOUT_B2F_SUPER_POTION               0x171
#define FLAG_HIDE_ROCKET_HIDEOUT_B3F_RARE_CANDY                 0x172
#define FLAG_HIDE_ROCKET_HIDEOUT_B3F_TM21                       0x173
#define FLAG_HIDE_ROCKET_HIDEOUT_B4F_TM49                       0x174
#define FLAG_HIDE_ROCKET_HIDEOUT_B4F_MAX_ETHER                  0x175
#define FLAG_HIDE_ROCKET_HIDEOUT_B4F_CALCIUM                    0x176
#define FLAG_HIDE_POKEMON_TOWER_3F_ESCAPE_ROPE                  0x177
#define FLAG_HIDE_POKEMON_TOWER_4F_ELIXIR                       0x178
#define FLAG_HIDE_POKEMON_TOWER_4F_AWAKENING                    0x179
#define FLAG_HIDE_POKEMON_TOWER_4F_GREAT_BALL                   0x17A
#define FLAG_HIDE_POKEMON_TOWER_5F_NUGGET                       0x17B
#define FLAG_HIDE_POKEMON_TOWER_6F_RARE_CANDY                   0x17C
#define FLAG_HIDE_POKEMON_TOWER_6F_X_ACCURACY                   0x17D
#define FLAG_HIDE_ROUTE12_TM48                                  0x17E
#define FLAG_HIDE_ROUTE12_IRON                                  0x17F
#define FLAG_HIDE_ROUTE15_TM18                                  0x180
#define FLAG_HIDE_SAFARI_ZONE_CENTER_NUGGET                     0x181
#define FLAG_HIDE_SAFARI_ZONE_EAST_MAX_POTION                   0x182
#define FLAG_HIDE_SAFARI_ZONE_EAST_FULL_RESTORE                 0x183
#define FLAG_HIDE_SAFARI_ZONE_EAST_TM11                         0x184
#define FLAG_HIDE_SAFARI_ZONE_EAST_LEAF_STONE                   0x185
#define FLAG_HIDE_SAFARI_ZONE_NORTH_PROTEIN                     0x186
#define FLAG_HIDE_SAFARI_ZONE_NORTH_TM47                        0x187
#define FLAG_HIDE_SAFARI_ZONE_WEST_TM32                         0x188
#define FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH                   0x189
#define FLAG_HIDE_SAFARI_ZONE_WEST_MAX_POTION                   0x18A
#define FLAG_HIDE_SAFARI_ZONE_WEST_MAX_REVIVE                   0x18B
#define FLAG_HIDE_SILPH_CO_3F_HYPER_POTION                      0x18C
#define FLAG_HIDE_SILPH_CO_4F_MAX_REVIVE                        0x18D
#define FLAG_HIDE_SILPH_CO_4F_ESCAPE_ROPE                       0x18E
#define FLAG_HIDE_SILPH_CO_4F_FULL_HEAL                         0x18F
#define FLAG_HIDE_SILPH_CO_5F_PROTEIN                           0x190
#define FLAG_HIDE_SILPH_CO_5F_TM01                              0x191
#define FLAG_HIDE_SILPH_CO_5F_CARD_KEY                          0x192
#define FLAG_HIDE_SILPH_CO_6F_HP_UP                             0x193
#define FLAG_HIDE_SILPH_CO_6F_X_SPECIAL                         0x194
#define FLAG_HIDE_SILPH_CO_7F_CALCIUM                           0x195
#define FLAG_HIDE_SILPH_CO_7F_TM08                              0x196
#define FLAG_HIDE_SILPH_CO_10F_CARBOS                           0x197
#define FLAG_HIDE_SILPH_CO_10F_ULTRA_BALL                       0x198
#define FLAG_HIDE_SILPH_CO_10F_RARE_CANDY                       0x199
#define FLAG_HIDE_POWER_PLANT_MAX_POTION                        0x19A
#define FLAG_HIDE_POWER_PLANT_TM17                              0x19B
#define FLAG_HIDE_POWER_PLANT_TM25                              0x19C
#define FLAG_HIDE_POWER_PLANT_THUNDER_STONE                     0x19D
#define FLAG_HIDE_POWER_PLANT_ELIXIR                            0x19E
#define FLAG_HIDE_POKEMON_MANSION_1F_CARBOS                     0x19F
#define FLAG_HIDE_POKEMON_MANSION_1F_ESCAPE_ROPE                0x1A0
#define FLAG_HIDE_POKEMON_MANSION_2F_CALCIUM                    0x1A1
#define FLAG_HIDE_POKEMON_MANSION_3F_MAX_POTION                 0x1A2
#define FLAG_HIDE_POKEMON_MANSION_3F_IRON                       0x1A3
#define FLAG_HIDE_POKEMON_MANSION_B1F_TM14                      0x1A4
#define FLAG_HIDE_POKEMON_MANSION_B1F_FULL_RESTORE              0x1A5
#define FLAG_0x1A6                                              0x1A6
#define FLAG_HIDE_POKEMON_MANSION_B1F_TM22                      0x1A7
#define FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY                0x1A8
#define FLAG_HIDE_VICTORY_ROAD_1F_RARE_CANDY                    0x1A9
#define FLAG_HIDE_VICTORY_ROAD_1F_TM02                          0x1AA
#define FLAG_HIDE_VICTORY_ROAD_2F_GUARD_SPEC                    0x1AB
#define FLAG_HIDE_VICTORY_ROAD_2F_TM07                          0x1AC
#define FLAG_HIDE_VICTORY_ROAD_2F_FULL_HEAL                     0x1AD
#define FLAG_HIDE_VICTORY_ROAD_2F_TM37                          0x1AE
#define FLAG_HIDE_VICTORY_ROAD_3F_MAX_REVIVE                    0x1AF
#define FLAG_HIDE_VICTORY_ROAD_3F_TM50                          0x1B0
#define FLAG_HIDE_CERULEAN_CAVE_1F_MAX_ELIXIR                   0x1B1
#define FLAG_HIDE_CERULEAN_CAVE_1F_NUGGET                       0x1B2
#define FLAG_HIDE_CERULEAN_CAVE_1F_FULL_RESTORE                 0x1B3
#define FLAG_HIDE_CERULEAN_CAVE_2F_FULL_RESTORE                 0x1B4
#define FLAG_HIDE_CERULEAN_CAVE_2F_PP_UP                        0x1B5
#define FLAG_HIDE_CERULEAN_CAVE_2F_ULTRA_BALL                   0x1B6
#define FLAG_HIDE_CERULEAN_CAVE_B1F_MAX_REVIVE                  0x1B7
#define FLAG_HIDE_CERULEAN_CAVE_B1F_ULTRA_BALL                  0x1B8
#define FLAG_HIDE_FUCHSIA_CITY_WARDENS_HOUSE_RARE_CANDY         0x1B9
#define FLAG_HIDE_TWO_ISLAND_REVIVE                             0x1BA
#define FLAG_HIDE_THREE_ISLAND_ZINC                             0x1BB
#define FLAG_0x1BC                                              0x1BC
#define FLAG_0x1BD                                              0x1BD
#define FLAG_HIDE_VIRIDIAN_FOREST_POTION_2                      0x1BE
#define FLAG_HIDE_MT_MOON_B2F_REVIVE                            0x1BF
#define FLAG_HIDE_MT_MOON_B2F_ANTIDOTE                          0x1C0
#define FLAG_HIDE_ROUTE11_X_DEFEND                              0x1C1
#define FLAG_HIDE_ROUTE9_BURN_HEAL                              0x1C2
#define FLAG_HIDE_ROCK_TUNNEL_1F_REPEL                          0x1C3
#define FLAG_HIDE_ROCK_TUNNEL_1F_PEARL                          0x1C4
#define FLAG_HIDE_ROCK_TUNNEL_1F_ESCAPE_ROPE                    0x1C5
#define FLAG_HIDE_ROCK_TUNNEL_B1F_REVIVE                        0x1C6
#define FLAG_HIDE_ROCK_TUNNEL_B1F_MAX_ETHER                     0x1C7
#define FLAG_HIDE_SILPH_CO_8F_IRON                              0x1C8
#define FLAG_HIDE_SILPH_CO_11F_ZINC                             0x1C9
#define FLAG_HIDE_POKEMON_MANSION_1F_PROTEIN                    0x1CA
#define FLAG_HIDE_POKEMON_MANSION_2F_ZINC                       0x1CB
#define FLAG_HIDE_POKEMON_MANSION_2F_HP_UP                      0x1CC
#define FLAG_HIDE_VIRIDIAN_CITY_POTION                          0x1CD
#define FLAG_HIDE_ROUTE11_GREAT_BALL                            0x1CE
#define FLAG_HIDE_ROUTE11_AWAKENING                             0x1CF
#define FLAG_HIDE_POKEMON_TOWER_5F_CLEANSE_TAG                  0x1D0
#define FLAG_HIDE_CELADON_CITY_ETHER                            0x1D1
#define FLAG_HIDE_ROCKET_HIDEOUT_B3F_BLACK_GLASSES              0x1D2
#define FLAG_HIDE_SAFARI_ZONE_NORTH_QUICK_CLAW                  0x1D3
#define FLAG_HIDE_SEAFOAM_ISLANDS_1F_ICE_HEAL                   0x1D4
#define FLAG_HIDE_SEAFOAM_ISLANDS_B1F_WATER_STONE               0x1D5
#define FLAG_HIDE_SEAFOAM_ISLANDS_B1F_REVIVE                    0x1D6
#define FLAG_HIDE_SEAFOAM_ISLANDS_B2F_BIG_PEARL                 0x1D7
#define FLAG_HIDE_SEAFOAM_ISLANDS_B4F_ULTRA_BALL                0x1D8
#define FLAG_HIDE_FOUR_ISLAND_STAR_PIECE                        0x1D9
#define FLAG_HIDE_FOUR_ISLAND_STARDUST                          0x1DA
#define FLAG_HIDE_ONE_ISLAND_KINDLE_ROAD_ETHER                  0x1DB
#define FLAG_HIDE_ONE_ISLAND_KINDLE_ROAD_MAX_REPEL              0x1DC
#define FLAG_HIDE_ONE_ISLAND_KINDLE_ROAD_CARBOS                 0x1DD
#define FLAG_HIDE_FIVE_ISLAND_MEADOW_MAX_POTION                 0x1DE
#define FLAG_HIDE_FIVE_ISLAND_MEADOW_PP_UP                      0x1DF
#define FLAG_HIDE_FIVE_ISLAND_MEMORIAL_PILLAR_METAL_COAT        0x1E0
#define FLAG_HIDE_SIX_ISLAND_OUTCAST_ISLAND_PP_UP               0x1E1
#define FLAG_HIDE_SIX_ISLAND_WATER_PATH_ELIXIR                  0x1E2
#define FLAG_HIDE_SIX_ISLAND_WATER_PATH_DRAGON_SCALE            0x1E3
#define FLAG_HIDE_SIX_ISLAND_RUIN_VALLEY_FULL_RESTORE           0x1E4
#define FLAG_HIDE_SIX_ISLAND_RUIN_VALLEY_HP_UP                  0x1E5
#define FLAG_HIDE_SIX_ISLAND_RUIN_VALLEY_SUN_STONE              0x1E6
#define FLAG_HIDE_SEVEN_ISLAND_SEVAULT_CANYON_KINGS_ROCK        0x1E7
#define FLAG_HIDE_SEVEN_ISLAND_SEVAULT_CANYON_MAX_ELIXIR        0x1E8
#define FLAG_HIDE_SEVEN_ISLAND_SEVAULT_CANYON_NUGGET            0x1E9
#define FLAG_HIDE_THREE_ISLAND_BERRY_FOREST_MAX_ETHER           0x1EA
#define FLAG_HIDE_THREE_ISLAND_BERRY_FOREST_FULL_HEAL           0x1EB
#define FLAG_HIDE_THREE_ISLAND_BERRY_FOREST_MAX_ELIXIR          0x1EC
#define FLAG_HIDE_MT_EMBER_EXTERIOR_ULTRA_BALL                  0x1ED
#define FLAG_HIDE_MT_EMBER_EXTERIOR_FIRE_STONE                  0x1EE
#define FLAG_HIDE_MT_EMBER_EXTERIOR_DIRE_HIT                    0x1EF
#define FLAG_HIDE_FOUR_ISLAND_ICEFALL_CAVE_1F_ULTRA_BALL        0x1F0
#define FLAG_HIDE_FOUR_ISLAND_ICEFALL_CAVE_1F_HM07              0x1F1
#define FLAG_HIDE_FOUR_ISLAND_ICEFALL_CAVE_B1F_FULL_RESTORE     0x1F2
#define FLAG_HIDE_FOUR_ISLAND_ICEFALL_CAVE_B1F_NEVER_MELT_ICE   0x1F3
#define FLAG_HIDE_FIVE_ISLAND_ROCKET_WAREHOUSE_BIG_PEARL        0x1F4
#define FLAG_HIDE_FIVE_ISLAND_ROCKET_WAREHOUSE_TM36             0x1F5
#define FLAG_HIDE_FIVE_ISLAND_ROCKET_WAREHOUSE_PEARL            0x1F6
#define FLAG_HIDE_FIVE_ISLAND_ROCKET_WAREHOUSE_UP_GRADE         0x1F7
#define FLAG_HIDE_FIVE_ISLAND_LOST_CAVE_ROOM10_SILK_SCARF       0x1F8
#define FLAG_HIDE_FIVE_ISLAND_LOST_CAVE_ROOM11_LAX_INCENSE      0x1F9
#define FLAG_HIDE_FIVE_ISLAND_LOST_CAVE_ROOM12_SEA_INCENSE      0x1FA
#define FLAG_HIDE_FIVE_ISLAND_LOST_CAVE_ROOM13_MAX_REVIVE       0x1FB
#define FLAG_HIDE_FIVE_ISLAND_LOST_CAVE_ROOM14_RARE_CANDY       0x1FC
#define FLAG_HIDE_SEVEN_ISLAND_SEVAULT_CANYON_HOUSE_LUCKY_PUNCH 0x1FD
#define FLAG_HIDE_SILPH_CO_4F_TM41                              0x1FE

// Unused?
#define FLAG_0x1FF               0x1FF
#define FLAG_0x200               0x200
#define FLAG_0x201               0x201
#define FLAG_0x202               0x202
#define FLAG_0x203               0x203
#define FLAG_0x204               0x204
#define FLAG_0x205               0x205
#define FLAG_0x206               0x206
#define FLAG_0x207               0x207
#define FLAG_0x208               0x208
#define FLAG_0x209               0x209
#define FLAG_0x20A               0x20A
#define FLAG_0x20B               0x20B
#define FLAG_0x20C               0x20C
#define FLAG_0x20D               0x20D
#define FLAG_0x20E               0x20E
#define FLAG_0x20F               0x20F
#define FLAG_0x210               0x210
#define FLAG_0x211               0x211
#define FLAG_0x212               0x212
#define FLAG_0x213               0x213
#define FLAG_0x214               0x214
#define FLAG_0x215               0x215
#define FLAG_0x216               0x216
#define FLAG_0x217               0x217
#define FLAG_0x218               0x218
#define FLAG_0x219               0x219
#define FLAG_0x21A               0x21A
#define FLAG_0x21B               0x21B
#define FLAG_0x21C               0x21C
#define FLAG_0x21D               0x21D
#define FLAG_0x21E               0x21E
#define FLAG_0x21F               0x21F
#define FLAG_0x220               0x220
#define FLAG_0x221               0x221
#define FLAG_0x222               0x222
#define FLAG_0x223               0x223
#define FLAG_0x224               0x224
#define FLAG_0x225               0x225
#define FLAG_0x226               0x226
#define FLAG_0x227               0x227
#define FLAG_0x228               0x228
#define FLAG_0x229               0x229
#define FLAG_0x22A               0x22A
#define FLAG_0x22B               0x22B
#define FLAG_0x22C               0x22C
#define FLAG_0x22D               0x22D
#define FLAG_0x22E               0x22E
#define FLAG_0x22F               0x22F

// Story flags
#define STORY_FLAGS_START 0x230
#define FLAG_GOT_POTION_ON_ROUTE_1                       0x230
#define FLAG_GOT_TM34_FROM_SURGE                         0x231
#define FLAG_GOT_FOSSIL_FROM_MT_MOON                     0x232
#define FLAG_HELPED_BILL_IN_SEA_COTTAGE                  0x233
#define FLAG_GOT_SS_TICKET                               0x234
#define FLAG_GOT_SS_TICKET_DUP                           0x235
#define FLAG_GOT_TM42_AT_MEMORIAL_PILLAR                 0x236
#define FLAG_GOT_HM01                                    0x237
#define FLAG_GOT_HM02                                    0x238
#define FLAG_GOT_HM03                                    0x239
#define FLAG_GOT_HM04                                    0x23A
#define FLAG_GOT_HM05                                    0x23B
#define FLAG_RESCUED_MR_FUJI                             0x23C
#define FLAG_GOT_POKE_FLUTE                              0x23D
#define FLAG_0x23E                                       0x23E
#define FLAG_GOT_TM28_FROM_ROCKET                        0x23F
#define FLAG_GOT_OLD_ROD                                 0x240
#define FLAG_GOT_BIKE_VOUCHER                            0x241
#define FLAG_0x242                                       0x242
#define FLAG_GOT_COIN_CASE                               0x243
#define FLAG_GOT_GOOD_ROD                                0x244
#define FLAG_GOT_TM29_FROM_MR_PSYCHIC                    0x245
#define FLAG_GOT_LAPRAS_FROM_SILPH                       0x246
#define FLAG_GOT_POKEBALLS_FROM_OAK_AFTER_22_RIVAL       0x247
#define FLAG_DID_MIMIEN_TRADE                            0x248
#define FLAG_BOUGHT_MAGIKARP                             0x249
#define FLAG_DID_ZYNX_TRADE                              0x24A
#define FLAG_DID_MS_NIDO_TRADE                           0x24B
#define FLAG_0x24C                                       0x24C
#define FLAG_DID_CH_DING_TRADE                           0x24D
#define FLAG_GOT_TM38_FROM_BLAINE                        0x24E
#define FLAG_OAK_SKIP_22_RIVAL_CHECK                     0x24F
#define FLAG_GOT_MASTER_BALL_FROM_SILPH                  0x250
#define FLAG_DID_NINA_TRADE                              0x251
#define FLAG_GOT_ITEMFINDER                              0x252
#define FLAG_WOKE_UP_ROUTE_12_SNORLAX                    0x253
#define FLAG_GOT_TM39_FROM_BROCK                         0x254
#define FLAG_GOT_SUPER_ROD                               0x255
#define FLAG_GOT_EXP_SHARE_FROM_OAKS_AIDE                0x256
#define FLAG_DID_MARC_TRADE                              0x257
#define FLAG_BEAT_RIVAL_IN_OAKS_LAB                      0x258
#define FLAG_GOT_TM06_FROM_KOGA                          0x259
#define FLAG_0x25A                                       0x25A
#define FLAG_GOT_TM27                                    0x25B
#define FLAG_0x25C                                       0x25C
#define FLAG_0x25D                                       0x25D
#define FLAG_GOT_OLD_AMBER                               0x25E
#define FLAG_0x25F                                       0x25F
#define FLAG_0x260                                       0x260
#define FLAG_0x261                                       0x261
#define FLAG_0x262                                       0x262
#define FLAG_GOT_EEVEE                                   0x263
#define FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES           0x264
#define FLAG_CINNABAR_GYM_QUIZ_1                         0x265
#define FLAG_PENDING_DAYCARE_EGG                         0x266
#define FLAG_CINNABAR_GYM_QUIZ_2                         0x267
#define FLAG_CINNABAR_GYM_QUIZ_3                         0x268
#define FLAG_CINNABAR_GYM_QUIZ_4                         0x269
#define FLAG_CINNABAR_GYM_QUIZ_5                         0x26A
#define FLAG_CINNABAR_GYM_QUIZ_6                         0x26B
#define FLAG_POKEMON_MANSION_SWITCH_STATE                0x26C
#define FLAG_OPENED_ROCKET_HIDEOUT                       0x26D
#define FLAG_GOT_10_COINS_FROM_GAMBLER                   0x26E
#define FLAG_GOT_20_COINS_FROM_GAMBLER                   0x26F
#define FLAG_GOT_20_COINS_FROM_GAMBLER_2                 0x270
#define FLAG_GOT_BICYCLE                                 0x271
#define FLAG_GOT_DOME_FOSSIL                             0x272
#define FLAG_GOT_HELIX_FOSSIL                            0x273
#define FLAG_DID_ESPHERE_TRADE                           0x274
#define FLAG_DID_TANGENY_TRADE                           0x275
#define FLAG_DID_SEELOR_TRADE                            0x276
#define FLAG_0x277                                       0x277
#define FLAG_GOT_HITMON_FROM_DOJO                        0x278
#define FLAG_0x279                                       0x279
#define FLAG_SILPH_2F_DOOR_1                             0x27A
#define FLAG_SILPH_2F_DOOR_2                             0x27B
#define FLAG_SILPH_3F_DOOR_1                             0x27C
#define FLAG_SILPH_3F_DOOR_2                             0x27D
#define FLAG_SILPH_4F_DOOR_1                             0x27E
#define FLAG_SILPH_4F_DOOR_2                             0x27F
#define FLAG_SILPH_5F_DOOR_1                             0x280
#define FLAG_SILPH_5F_DOOR_2                             0x281
#define FLAG_SILPH_5F_DOOR_3                             0x282
#define FLAG_SILPH_6F_DOOR                               0x283
#define FLAG_SILPH_7F_DOOR_1                             0x284
#define FLAG_SILPH_7F_DOOR_2                             0x285
#define FLAG_SILPH_7F_DOOR_3                             0x286
#define FLAG_SILPH_8F_DOOR                               0x287
#define FLAG_SILPH_9F_DOOR_1                             0x288
#define FLAG_SILPH_9F_DOOR_2                             0x289
#define FLAG_SILPH_9F_DOOR_3                             0x28A
#define FLAG_SILPH_9F_DOOR_4                             0x28B
#define FLAG_SILPH_10F_DOOR                              0x28C
#define FLAG_SILPH_11F_DOOR                              0x28D
#define FLAG_0x28E                                       0x28E
#define FLAG_0x28F                                       0x28F
#define FLAG_MET_STICKER_MAN                             0x290
#define FLAG_PALLET_LADY_NOT_BLOCKING_SIGN               0x291
#define FLAG_GOT_VS_SEEKER                               0x292
#define FLAG_GOT_TM19_FROM_ERIKA                         0x293
#define FLAG_GOT_TM33_FROM_THIRSTY_GIRL                  0x294
#define FLAG_GOT_TM20_FROM_THIRSTY_GIRL                  0x295
#define FLAG_GOT_TM16_FROM_THIRSTY_GIRL                  0x296
#define FLAG_GOT_TM03_FROM_MISTY                         0x297
#define FLAG_GOT_TM26_FROM_GIOVANNI                      0x298
#define FLAG_0x299                                       0x299
#define FLAG_GOT_TM04_FROM_SABRINA                       0x29A
#define FLAG_GOT_FAME_CHECKER                            0x29B
#define FLAG_GOT_RECORD_SETTING_MAGIKARP                 0x29C
#define FLAG_TWO_ISLAND_SHOP_INTRODUCED                  0x29D
#define FLAG_TWO_ISLAND_SHOP_EXPANDED_1                  0x29E
#define FLAG_TWO_ISLAND_SHOP_EXPANDED_2                  0x29F
#define FLAG_TWO_ISLAND_SHOP_EXPANDED_3                  0x2A0
#define FLAG_SEVII_DETOUR_FINISHED                       0x2A1
#define FLAG_VISITED_TWO_ISLAND                          0x2A2
#define FLAG_RESCUED_LOSTELLE                            0x2A3
#define FLAG_0x2A4                                       0x2A4
#define FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT                 0x2A5
#define FLAG_GOT_TEA                                     0x2A6
#define FLAG_RECEIVED_AURORA_TICKET                      0x2A7
#define FLAG_RECEIVED_MYSTIC_TICKET                      0x2A8
#define FLAG_RECEIVED_OLD_SEA_MAP                        0x2A9
#define FLAG_WONDER_CARD_UNUSED_1                        0x2AA
#define FLAG_WONDER_CARD_UNUSED_2                        0x2AB
#define FLAG_WONDER_CARD_UNUSED_3                        0x2AC
#define FLAG_WONDER_CARD_UNUSED_4                        0x2AD
#define FLAG_WONDER_CARD_UNUSED_5                        0x2AE
#define FLAG_WONDER_CARD_UNUSED_6                        0x2AF
#define FLAG_WONDER_CARD_UNUSED_7                        0x2B0
#define FLAG_WONDER_CARD_UNUSED_8                        0x2B1
#define FLAG_WONDER_CARD_UNUSED_9                        0x2B2
#define FLAG_WONDER_CARD_UNUSED_10                       0x2B3
#define FLAG_WONDER_CARD_UNUSED_11                       0x2B4
#define FLAG_WONDER_CARD_UNUSED_12                       0x2B5
#define FLAG_WONDER_CARD_UNUSED_13                       0x2B6
#define FLAG_WONDER_CARD_UNUSED_14                       0x2B7
#define FLAG_WONDER_CARD_UNUSED_15                       0x2B8
#define FLAG_WONDER_CARD_UNUSED_16                       0x2B9
#define FLAG_WONDER_CARD_UNUSED_17                       0x2BA
#define NUM_WONDER_CARD_FLAGS                            (1 + FLAG_WONDER_CARD_UNUSED_17 - FLAG_RECEIVED_AURORA_TICKET)

#define FLAG_GOT_POWDER_JAR                              0x2BB
#define FLAG_FOUGHT_MEWTWO                               0x2BC
#define FLAG_FOUGHT_MOLTRES                              0x2BD
#define FLAG_FOUGHT_ARTICUNO                             0x2BE
#define FLAG_FOUGHT_ZAPDOS                               0x2BF
#define FLAG_TUTOR_DOUBLE_EDGE                           0x2C0
#define FLAG_TUTOR_THUNDER_WAVE                          0x2C1
#define FLAG_TUTOR_ROCK_SLIDE                            0x2C2
#define FLAG_TUTOR_EXPLOSION                             0x2C3
#define FLAG_TUTOR_MEGA_PUNCH                            0x2C4
#define FLAG_TUTOR_MEGA_KICK                             0x2C5
#define FLAG_TUTOR_DREAM_EATER                           0x2C6
#define FLAG_TUTOR_SOFT_BOILED                           0x2C7
#define FLAG_TUTOR_SUBSTITUTE                            0x2C8
#define FLAG_TUTOR_SWORDS_DANCE                          0x2C9
#define FLAG_TUTOR_SEISMIC_TOSS                          0x2CA
#define FLAG_TUTOR_COUNTER                               0x2CB
#define FLAG_TUTOR_METRONOME                             0x2CC
#define FLAG_TUTOR_MIMIC                                 0x2CD
#define FLAG_TUTOR_BODY_SLAM                             0x2CE
#define FLAG_VISITED_OAKS_LAB                            0x2CF
#define FLAG_FOUGHT_POWER_PLANT_ELECTRODE_1              0x2D0
#define FLAG_FOUGHT_POWER_PLANT_ELECTRODE_2              0x2D1
#define FLAG_STOPPED_SEAFOAM_B3F_CURRENT                 0x2D2
#define FLAG_STOPPED_SEAFOAM_B4F_CURRENT                 0x2D3
#define FLAG_TALKED_TO_LORELEI_AFTER_WAREHOUSE           0x2D4
#define FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE               0x2D5
#define FLAG_UNLOCKED_ROCKET_WAREHOUSE                   0x2D6
#define FLAG_NO_ROOM_FOR_TM42_AT_MEMORIAL_PILLAR         0x2D7
#define FLAG_LEARNED_YES_NAH_CHANSEY                     0x2D8
#define FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1       0x2D9
#define FLAG_GOT_TOGEPI_EGG                              0x2DA
#define FLAG_NO_ROOM_FOR_TOGEPI_EGG                      0x2DB
#define FLAG_RECOVERED_SAPPHIRE                          0x2DC
#define FLAG_GOT_RUBY                                    0x2DD
#define FLAG_TUTOR_FRENZY_PLANT                          0x2DE
#define FLAG_TUTOR_BLAST_BURN                            0x2DF
#define FLAG_TUTOR_HYDRO_CANNON                          0x2E0
#define FLAG_LEARNED_ALL_MOVES_AT_CAPE_BRINK             0x2E1
#define FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL            0x2E2
#define FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE             0x2E3
#define FLAG_FOUGHT_DEOXYS                               0x2E4
#define FLAG_0x2E5                                       0x2E5
#define FLAG_0x2E6                                       0x2E6
#define FLAG_0x2E7                                       0x2E7
#define FLAG_0x2E8                                       0x2E8
#define FLAG_0x2E9                                       0x2E9
#define FLAG_0x2EA                                       0x2EA
#define FLAG_0x2EB                                       0x2EB
#define FLAG_REVIVED_DOME                                0x2EC
#define FLAG_REVIVED_HELIX                               0x2ED
#define FLAG_REVIVED_AMBER                               0x2EE
#define FLAG_GOT_HM06                                    0x2EF
#define FLAG_SHOWN_MYSTIC_TICKET                         0x2F0
#define FLAG_SHOWN_AURORA_TICKET                         0x2F1
#define FLAG_FOUGHT_LUGIA                                0x2F2
#define FLAG_FOUGHT_HO_OH                                0x2F3
#define FLAG_OAK_SAW_DEX_COMPLETION                      0x2F4
#define FLAG_LUGIA_FLEW_AWAY                             0x2F5
#define FLAG_HO_OH_FLEW_AWAY                             0x2F6
#define FLAG_DEOXYS_FLEW_AWAY                            0x2F7
#define FLAG_TALKED_TO_TEA_LADY_AFTER_HOF                0x2F8
#define FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION            0x2F9
#define FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE                0x2FA
#define FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER      0x2FB
#define FLAG_GOT_FULL_RESTORE_FROM_THREE_ISLAND_DEFENDER 0x2FC
#define FLAG_GOT_AMULET_COIN_FROM_OAKS_AIDE              0x2FD
#define FLAG_NO_ROOM_FOR_JOYFUL_GAME_CORNER_MOON_STONE   0x2FE
#define FLAG_OAKS_RATING_IS_VIA_PC                       0x2FF

// Unused?
#define FLAG_0x300               0x300
#define FLAG_0x301               0x301
#define FLAG_0x302               0x302
#define FLAG_0x303               0x303
#define FLAG_0x304               0x304
#define FLAG_0x305               0x305
#define FLAG_0x306               0x306
#define FLAG_0x307               0x307
#define FLAG_0x308               0x308
#define FLAG_0x309               0x309
#define FLAG_0x30A               0x30A
#define FLAG_0x30B               0x30B
#define FLAG_0x30C               0x30C
#define FLAG_0x30D               0x30D
#define FLAG_0x30E               0x30E
#define FLAG_0x30F               0x30F
#define FLAG_0x310               0x310
#define FLAG_0x311               0x311
#define FLAG_0x312               0x312
#define FLAG_0x313               0x313
#define FLAG_0x314               0x314
#define FLAG_0x315               0x315
#define FLAG_0x316               0x316
#define FLAG_0x317               0x317
#define FLAG_0x318               0x318
#define FLAG_0x319               0x319
#define FLAG_0x31A               0x31A
#define FLAG_0x31B               0x31B
#define FLAG_0x31C               0x31C
#define FLAG_0x31D               0x31D
#define FLAG_0x31E               0x31E
#define FLAG_0x31F               0x31F
#define FLAG_0x320               0x320
#define FLAG_0x321               0x321
#define FLAG_0x322               0x322
#define FLAG_0x323               0x323
#define FLAG_0x324               0x324
#define FLAG_0x325               0x325
#define FLAG_0x326               0x326
#define FLAG_0x327               0x327
#define FLAG_0x328               0x328
#define FLAG_0x329               0x329
#define FLAG_0x32A               0x32A
#define FLAG_0x32B               0x32B
#define FLAG_0x32C               0x32C
#define FLAG_0x32D               0x32D
#define FLAG_0x32E               0x32E
#define FLAG_0x32F               0x32F
#define FLAG_0x330               0x330
#define FLAG_0x331               0x331
#define FLAG_0x332               0x332
#define FLAG_0x333               0x333
#define FLAG_0x334               0x334
#define FLAG_0x335               0x335
#define FLAG_0x336               0x336
#define FLAG_0x337               0x337
#define FLAG_0x338               0x338
#define FLAG_0x339               0x339
#define FLAG_0x33A               0x33A
#define FLAG_0x33B               0x33B
#define FLAG_0x33C               0x33C
#define FLAG_0x33D               0x33D
#define FLAG_0x33E               0x33E
#define FLAG_0x33F               0x33F
#define FLAG_0x340               0x340
#define FLAG_0x341               0x341
#define FLAG_0x342               0x342
#define FLAG_0x343               0x343
#define FLAG_0x344               0x344
#define FLAG_0x345               0x345
#define FLAG_0x346               0x346
#define FLAG_0x347               0x347
#define FLAG_0x348               0x348
#define FLAG_0x349               0x349
#define FLAG_0x34A               0x34A
#define FLAG_0x34B               0x34B
#define FLAG_0x34C               0x34C
#define FLAG_0x34D               0x34D
#define FLAG_0x34E               0x34E
#define FLAG_0x34F               0x34F
#define FLAG_0x350               0x350
#define FLAG_0x351               0x351
#define FLAG_0x352               0x352
#define FLAG_0x353               0x353
#define FLAG_0x354               0x354
#define FLAG_0x355               0x355
#define FLAG_0x356               0x356
#define FLAG_0x357               0x357
#define FLAG_0x358               0x358
#define FLAG_0x359               0x359
#define FLAG_0x35A               0x35A
#define FLAG_0x35B               0x35B
#define FLAG_0x35C               0x35C
#define FLAG_0x35D               0x35D
#define FLAG_0x35E               0x35E
#define FLAG_0x35F               0x35F
#define FLAG_0x360               0x360
#define FLAG_0x361               0x361
#define FLAG_0x362               0x362
#define FLAG_0x363               0x363
#define FLAG_0x364               0x364
#define FLAG_0x365               0x365
#define FLAG_0x366               0x366
#define FLAG_0x367               0x367
#define FLAG_0x368               0x368
#define FLAG_0x369               0x369
#define FLAG_0x36A               0x36A
#define FLAG_0x36B               0x36B
#define FLAG_0x36C               0x36C
#define FLAG_0x36D               0x36D
#define FLAG_0x36E               0x36E
#define FLAG_0x36F               0x36F
#define FLAG_0x370               0x370
#define FLAG_0x371               0x371
#define FLAG_0x372               0x372
#define FLAG_0x373               0x373
#define FLAG_0x374               0x374
#define FLAG_0x375               0x375
#define FLAG_0x376               0x376
#define FLAG_0x377               0x377
#define FLAG_0x378               0x378
#define FLAG_0x379               0x379
#define FLAG_0x37A               0x37A
#define FLAG_0x37B               0x37B
#define FLAG_0x37C               0x37C
#define FLAG_0x37D               0x37D
#define FLAG_0x37E               0x37E
#define FLAG_0x37F               0x37F
#define FLAG_0x380               0x380
#define FLAG_0x381               0x381
#define FLAG_0x382               0x382
#define FLAG_0x383               0x383
#define FLAG_0x384               0x384
#define FLAG_0x385               0x385
#define FLAG_0x386               0x386
#define FLAG_0x387               0x387
#define FLAG_0x388               0x388
#define FLAG_0x389               0x389
#define FLAG_0x38A               0x38A
#define FLAG_0x38B               0x38B
#define FLAG_0x38C               0x38C
#define FLAG_0x38D               0x38D
#define FLAG_0x38E               0x38E
#define FLAG_0x38F               0x38F
#define FLAG_0x390               0x390
#define FLAG_0x391               0x391
#define FLAG_0x392               0x392
#define FLAG_0x393               0x393
#define FLAG_0x394               0x394
#define FLAG_0x395               0x395
#define FLAG_0x396               0x396
#define FLAG_0x397               0x397
#define FLAG_0x398               0x398
#define FLAG_0x399               0x399
#define FLAG_0x39A               0x39A
#define FLAG_0x39B               0x39B
#define FLAG_0x39C               0x39C
#define FLAG_0x39D               0x39D
#define FLAG_0x39E               0x39E
#define FLAG_0x39F               0x39F
#define FLAG_0x3A0               0x3A0
#define FLAG_0x3A1               0x3A1
#define FLAG_0x3A2               0x3A2
#define FLAG_0x3A3               0x3A3
#define FLAG_0x3A4               0x3A4
#define FLAG_0x3A5               0x3A5
#define FLAG_0x3A6               0x3A6
#define FLAG_0x3A7               0x3A7
#define FLAG_0x3A8               0x3A8
#define FLAG_0x3A9               0x3A9
#define FLAG_0x3AA               0x3AA
#define FLAG_0x3AB               0x3AB
#define FLAG_0x3AC               0x3AC
#define FLAG_0x3AD               0x3AD
#define FLAG_0x3AE               0x3AE
#define FLAG_0x3AF               0x3AF
#define FLAG_0x3B0               0x3B0
#define FLAG_0x3B1               0x3B1
#define FLAG_0x3B2               0x3B2
#define FLAG_0x3B3               0x3B3
#define FLAG_0x3B4               0x3B4
#define FLAG_0x3B5               0x3B5
#define FLAG_0x3B6               0x3B6
#define FLAG_0x3B7               0x3B7
#define FLAG_0x3B8               0x3B8
#define FLAG_0x3B9               0x3B9
#define FLAG_0x3BA               0x3BA
#define FLAG_0x3BB               0x3BB
#define FLAG_0x3BC               0x3BC
#define FLAG_0x3BD               0x3BD
#define FLAG_0x3BE               0x3BE
#define FLAG_0x3BF               0x3BF
#define FLAG_0x3C0               0x3C0
#define FLAG_0x3C1               0x3C1
#define FLAG_0x3C2               0x3C2
#define FLAG_0x3C3               0x3C3
#define FLAG_0x3C4               0x3C4
#define FLAG_0x3C5               0x3C5
#define FLAG_0x3C6               0x3C6
#define FLAG_0x3C7               0x3C7
#define FLAG_0x3C8               0x3C8
#define FLAG_0x3C9               0x3C9
#define FLAG_0x3CA               0x3CA
#define FLAG_0x3CB               0x3CB
#define FLAG_0x3CC               0x3CC
#define FLAG_0x3CD               0x3CD
#define FLAG_0x3CE               0x3CE
#define FLAG_0x3CF               0x3CF
#define FLAG_0x3D0               0x3D0
#define FLAG_0x3D1               0x3D1
#define FLAG_0x3D2               0x3D2
#define FLAG_0x3D3               0x3D3
#define FLAG_0x3D4               0x3D4
#define FLAG_0x3D5               0x3D5
#define FLAG_0x3D6               0x3D6
#define FLAG_0x3D7               0x3D7
#define FLAG_MYSTERY_GIFT_DONE   0x3D8
#define FLAG_MYSTERY_GIFT_1      0x3D9
#define FLAG_MYSTERY_GIFT_2      0x3DA
#define FLAG_MYSTERY_GIFT_3      0x3DB
#define FLAG_MYSTERY_GIFT_4      0x3DC
#define FLAG_MYSTERY_GIFT_5      0x3DD
#define FLAG_MYSTERY_GIFT_6      0x3DE
#define FLAG_MYSTERY_GIFT_7      0x3DF
#define FLAG_MYSTERY_GIFT_8      0x3E0
#define FLAG_MYSTERY_GIFT_9      0x3E1
#define FLAG_MYSTERY_GIFT_10     0x3E2
#define FLAG_MYSTERY_GIFT_11     0x3E3
#define FLAG_MYSTERY_GIFT_12     0x3E4
#define FLAG_MYSTERY_GIFT_13     0x3E5
#define FLAG_MYSTERY_GIFT_14     0x3E6
#define FLAG_MYSTERY_GIFT_15     0x3E7

#define FLAG_HIDDEN_ITEMS_START 1000 // 0x3E8

#define FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_POTION                            (FLAG_HIDDEN_ITEMS_START +   0)
#define FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_ANTIDOTE                          (FLAG_HIDDEN_ITEMS_START +   1)
#define FLAG_HIDDEN_ITEM_MT_MOON_B2F_MOON_STONE                            (FLAG_HIDDEN_ITEMS_START +   2)
#define FLAG_HIDDEN_ITEM_MT_MOON_B2F_ETHER                                 (FLAG_HIDDEN_ITEMS_START +   3)
#define FLAG_HIDDEN_ITEM_ROUTE25_ELIXIR                                    (FLAG_HIDDEN_ITEMS_START +   4)
#define FLAG_HIDDEN_ITEM_ROUTE25_ETHER                                     (FLAG_HIDDEN_ITEMS_START +   5)
#define FLAG_HIDDEN_ITEM_ROUTE9_ETHER                                      (FLAG_HIDDEN_ITEMS_START +   6)
#define FLAG_HIDDEN_ITEM_UNUSED_0x07                                       (FLAG_HIDDEN_ITEMS_START +   7)
#define FLAG_HIDDEN_ITEM_SSANNE_B1F_CORRIDOR_HYPER_POTION                  (FLAG_HIDDEN_ITEMS_START +   8)
#define FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION                              (FLAG_HIDDEN_ITEMS_START +   9)
#define FLAG_HIDDEN_ITEM_ROUTE10_MAX_ETHER                                 (FLAG_HIDDEN_ITEMS_START +  10)
#define FLAG_HIDDEN_ITEM_ROCKET_HIDEOUT_B1F_PP_UP                          (FLAG_HIDDEN_ITEMS_START +  11)
#define FLAG_HIDDEN_ITEM_ROCKET_HIDEOUT_B3F_NUGGET                         (FLAG_HIDDEN_ITEMS_START +  12)
#define FLAG_HIDDEN_ITEM_ROCKET_HIDEOUT_B4F_NEST_BALL                      (FLAG_HIDDEN_ITEMS_START +  13)
#define FLAG_HIDDEN_ITEM_POKEMON_TOWER_5F_BIG_MUSHROOM                     (FLAG_HIDDEN_ITEMS_START +  14)
#define FLAG_HIDDEN_ITEM_ROUTE13_PP_UP                                     (FLAG_HIDDEN_ITEMS_START +  15)
#define FLAG_HIDDEN_ITEM_UNUSED_0x10                                       (FLAG_HIDDEN_ITEMS_START +  16)
#define FLAG_HIDDEN_ITEM_ROUTE17_RARE_CANDY                                (FLAG_HIDDEN_ITEMS_START +  17)
#define FLAG_HIDDEN_ITEM_ROUTE17_FULL_RESTORE                              (FLAG_HIDDEN_ITEMS_START +  18)
#define FLAG_HIDDEN_ITEM_ROUTE17_PP_UP                                     (FLAG_HIDDEN_ITEMS_START +  19)
#define FLAG_HIDDEN_ITEM_ROUTE17_MAX_REVIVE                                (FLAG_HIDDEN_ITEMS_START +  20)
#define FLAG_HIDDEN_ITEM_ROUTE17_MAX_ELIXIR                                (FLAG_HIDDEN_ITEMS_START +  21)
#define FLAG_HIDDEN_ITEM_SAFARI_ZONE_CENTER_LEAF_STONE                     (FLAG_HIDDEN_ITEMS_START +  22)
#define FLAG_HIDDEN_ITEM_SAFARI_ZONE_WEST_REVIVE                           (FLAG_HIDDEN_ITEMS_START +  23)
#define FLAG_HIDDEN_ITEM_SILPH_CO_5F_ELIXIR                                (FLAG_HIDDEN_ITEMS_START +  24)
#define FLAG_HIDDEN_ITEM_SILPH_CO_9F_MAX_POTION                            (FLAG_HIDDEN_ITEMS_START +  25)
#define FLAG_HIDDEN_ITEM_SAFFRON_CITY_COPYCATS_HOUSE_2F_NUGGET             (FLAG_HIDDEN_ITEMS_START +  26)
#define FLAG_HIDDEN_ITEM_POWER_PLANT_MAX_ELIXIR                            (FLAG_HIDDEN_ITEMS_START +  27)
#define FLAG_HIDDEN_ITEM_POWER_PLANT_THUNDER_STONE                         (FLAG_HIDDEN_ITEMS_START +  28)
#define FLAG_HIDDEN_ITEM_SEAFOAM_ISLANDS_B3F_NUGGET                        (FLAG_HIDDEN_ITEMS_START +  29)
#define FLAG_HIDDEN_ITEM_SEAFOAM_ISLANDS_B4F_WATER_STONE                   (FLAG_HIDDEN_ITEMS_START +  30)
#define FLAG_HIDDEN_ITEM_POKEMON_MANSION_1F_MOON_STONE                     (FLAG_HIDDEN_ITEMS_START +  31)
#define FLAG_HIDDEN_ITEM_POKEMON_MANSION_3F_RARE_CANDY                     (FLAG_HIDDEN_ITEMS_START +  32)
#define FLAG_HIDDEN_ITEM_POKEMON_MANSION_B1F_ELIXIR                        (FLAG_HIDDEN_ITEMS_START +  33)
#define FLAG_HIDDEN_ITEM_ROUTE23_FULL_RESTORE                              (FLAG_HIDDEN_ITEMS_START +  34)
#define FLAG_HIDDEN_ITEM_ROUTE23_ULTRA_BALL                                (FLAG_HIDDEN_ITEMS_START +  35)
#define FLAG_HIDDEN_ITEM_ROUTE23_MAX_ETHER                                 (FLAG_HIDDEN_ITEMS_START +  36)
#define FLAG_HIDDEN_ITEM_VICTORY_ROAD_1F_ULTRA_BALL                        (FLAG_HIDDEN_ITEMS_START +  37)
#define FLAG_HIDDEN_ITEM_VICTORY_ROAD_1F_FULL_RESTORE                      (FLAG_HIDDEN_ITEMS_START +  38)
#define FLAG_HIDDEN_ITEM_CERULEAN_CAVE_1F_ULTRA_BALL                       (FLAG_HIDDEN_ITEMS_START +  39)
#define FLAG_HIDDEN_ITEM_UNUSED_0x28                                       (FLAG_HIDDEN_ITEMS_START +  40)
#define FLAG_HIDDEN_ITEM_ROUTE11_ESCAPE_ROPE                               (FLAG_HIDDEN_ITEMS_START +  41)
#define FLAG_HIDDEN_ITEM_ROUTE12_HYPER_POTION                              (FLAG_HIDDEN_ITEMS_START +  42)
#define FLAG_HIDDEN_ITEM_UNUSED_0x2B                                       (FLAG_HIDDEN_ITEMS_START +  43)
#define FLAG_HIDDEN_ITEM_UNUSED_0x2C                                       (FLAG_HIDDEN_ITEMS_START +  44)
#define FLAG_HIDDEN_ITEM_UNUSED_0x2D                                       (FLAG_HIDDEN_ITEMS_START +  45)
#define FLAG_HIDDEN_ITEM_UNUSED_0x2E                                       (FLAG_HIDDEN_ITEMS_START +  46)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_PP_UP                                (FLAG_HIDDEN_ITEMS_START +  47)
#define FLAG_HIDDEN_ITEM_VERMILION_CITY_MAX_ETHER                          (FLAG_HIDDEN_ITEMS_START +  48)
#define FLAG_HIDDEN_ITEM_CERULEAN_CITY_RARE_CANDY                          (FLAG_HIDDEN_ITEMS_START +  49)
#define FLAG_HIDDEN_ITEM_ROUTE4_GREAT_BALL                                 (FLAG_HIDDEN_ITEMS_START +  50)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS                    (FLAG_HIDDEN_ITEMS_START +  51)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_2                  (FLAG_HIDDEN_ITEMS_START +  52)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_3                  (FLAG_HIDDEN_ITEMS_START +  53)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_4                  (FLAG_HIDDEN_ITEMS_START +  54)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_5                  (FLAG_HIDDEN_ITEMS_START +  55)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_6                  (FLAG_HIDDEN_ITEMS_START +  56)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_7                  (FLAG_HIDDEN_ITEMS_START +  57)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_8                  (FLAG_HIDDEN_ITEMS_START +  58)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_9                  (FLAG_HIDDEN_ITEMS_START +  59)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_10                 (FLAG_HIDDEN_ITEMS_START +  60)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_11                 (FLAG_HIDDEN_ITEMS_START +  61)
#define FLAG_HIDDEN_ITEM_CELADON_CITY_GAME_CORNER_COINS_12                 (FLAG_HIDDEN_ITEMS_START +  62)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_SEVAULT_CANYON_CHERI_BERRY           (FLAG_HIDDEN_ITEMS_START +  63)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE_4           (FLAG_HIDDEN_ITEMS_START +  64)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE             (FLAG_HIDDEN_ITEMS_START +  65)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE_2           (FLAG_HIDDEN_ITEMS_START +  66)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE_3           (FLAG_HIDDEN_ITEMS_START +  67)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_ROCKET_WAREHOUSE_NEST_BALL            (FLAG_HIDDEN_ITEMS_START +  68)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_ROCKET_WAREHOUSE_NET_BALL             (FLAG_HIDDEN_ITEMS_START +  69)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_POTION        (FLAG_HIDDEN_ITEMS_START +  70)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_ANTIDOTE      (FLAG_HIDDEN_ITEMS_START +  71)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_PARALYZE_HEAL (FLAG_HIDDEN_ITEMS_START +  72)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_AWAKENING     (FLAG_HIDDEN_ITEMS_START +  73)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_BURN_HEAL     (FLAG_HIDDEN_ITEMS_START +  74)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_ICE_HEAL      (FLAG_HIDDEN_ITEMS_START +  75)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_ETHER         (FLAG_HIDDEN_ITEMS_START +  76)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_POTION          (FLAG_HIDDEN_ITEMS_START +  77)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_ANTIDOTE        (FLAG_HIDDEN_ITEMS_START +  78)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_PARALYZE_HEAL   (FLAG_HIDDEN_ITEMS_START +  79)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_AWAKENING       (FLAG_HIDDEN_ITEMS_START +  80)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_BURN_HEAL       (FLAG_HIDDEN_ITEMS_START +  81)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_ICE_HEAL        (FLAG_HIDDEN_ITEMS_START +  82)
#define FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_ETHER           (FLAG_HIDDEN_ITEMS_START +  83)
#define FLAG_HIDDEN_ITEM_MT_MOON_B1F_TINY_MUSHROOM                         (FLAG_HIDDEN_ITEMS_START +  84)
#define FLAG_HIDDEN_ITEM_MT_MOON_B1F_TINY_MUSHROOM_2                       (FLAG_HIDDEN_ITEMS_START +  85)
#define FLAG_HIDDEN_ITEM_MT_MOON_B1F_TINY_MUSHROOM_3                       (FLAG_HIDDEN_ITEMS_START +  86)
#define FLAG_HIDDEN_ITEM_MT_MOON_B1F_BIG_MUSHROOM                          (FLAG_HIDDEN_ITEMS_START +  87)
#define FLAG_HIDDEN_ITEM_MT_MOON_B1F_BIG_MUSHROOM_2                        (FLAG_HIDDEN_ITEMS_START +  88)
#define FLAG_HIDDEN_ITEM_MT_MOON_B1F_BIG_MUSHROOM_3                        (FLAG_HIDDEN_ITEMS_START +  89)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_RAZZ_BERRY              (FLAG_HIDDEN_ITEMS_START +  90)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_BLUK_BERRY              (FLAG_HIDDEN_ITEMS_START +  91)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_NANAB_BERRY             (FLAG_HIDDEN_ITEMS_START +  92)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_WEPEAR_BERRY            (FLAG_HIDDEN_ITEMS_START +  93)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_ORAN_BERRY              (FLAG_HIDDEN_ITEMS_START +  94)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_CHERI_BERRY             (FLAG_HIDDEN_ITEMS_START +  95)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_CHESTO_BERRY            (FLAG_HIDDEN_ITEMS_START +  96)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PECHA_BERRY             (FLAG_HIDDEN_ITEMS_START +  97)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_RAWST_BERRY             (FLAG_HIDDEN_ITEMS_START +  98)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_ASPEAR_BERRY            (FLAG_HIDDEN_ITEMS_START +  99)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PERSIM_BERRY            (FLAG_HIDDEN_ITEMS_START + 100)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PINAP_BERRY             (FLAG_HIDDEN_ITEMS_START + 101)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_LUM_BERRY               (FLAG_HIDDEN_ITEMS_START + 102)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STARDUST                (FLAG_HIDDEN_ITEMS_START + 103)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STARDUST_2              (FLAG_HIDDEN_ITEMS_START + 104)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_PEARL                   (FLAG_HIDDEN_ITEMS_START + 105)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_PEARL_2                 (FLAG_HIDDEN_ITEMS_START + 106)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL              (FLAG_HIDDEN_ITEMS_START + 107)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL_2            (FLAG_HIDDEN_ITEMS_START + 108)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STAR_PIECE              (FLAG_HIDDEN_ITEMS_START + 109)
#define FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_BIG_PEARL               (FLAG_HIDDEN_ITEMS_START + 110)
#define FLAG_HIDDEN_ITEM_TWO_ISLAND_CAPE_BRINK_RARE_CANDY                  (FLAG_HIDDEN_ITEMS_START + 111)
#define FLAG_HIDDEN_ITEM_PEWTER_CITY_POKE_BALL                             (FLAG_HIDDEN_ITEMS_START + 112)
#define FLAG_HIDDEN_ITEM_ROUTE3_ORAN_BERRY                                 (FLAG_HIDDEN_ITEMS_START + 113)
#define FLAG_HIDDEN_ITEM_ROUTE4_PERSIM_BERRY                               (FLAG_HIDDEN_ITEMS_START + 114)
#define FLAG_HIDDEN_ITEM_ROUTE24_PECHA_BERRY                               (FLAG_HIDDEN_ITEMS_START + 115)
#define FLAG_HIDDEN_ITEM_ROUTE25_ORAN_BERRY                                (FLAG_HIDDEN_ITEMS_START + 116)
#define FLAG_HIDDEN_ITEM_ROUTE25_BLUK_BERRY                                (FLAG_HIDDEN_ITEMS_START + 117)
#define FLAG_HIDDEN_ITEM_ROUTE6_SITRUS_BERRY                               (FLAG_HIDDEN_ITEMS_START + 118)
#define FLAG_HIDDEN_ITEM_ROUTE6_RARE_CANDY                                 (FLAG_HIDDEN_ITEMS_START + 119)
#define FLAG_HIDDEN_ITEM_SSANNE_KITCHEN_PECHA_BERRY                        (FLAG_HIDDEN_ITEMS_START + 120)
#define FLAG_HIDDEN_ITEM_SSANNE_KITCHEN_CHERI_BERRY                        (FLAG_HIDDEN_ITEMS_START + 121)
#define FLAG_HIDDEN_ITEM_SSANNE_KITCHEN_CHESTO_BERRY                       (FLAG_HIDDEN_ITEMS_START + 122)
#define FLAG_HIDDEN_ITEM_ROUTE9_RARE_CANDY                                 (FLAG_HIDDEN_ITEMS_START + 123)
#define FLAG_HIDDEN_ITEM_UNUSED_0x7C                                       (FLAG_HIDDEN_ITEMS_START + 124)
#define FLAG_HIDDEN_ITEM_ROUTE10_PERSIM_BERRY                              (FLAG_HIDDEN_ITEMS_START + 125)
#define FLAG_HIDDEN_ITEM_ROUTE10_CHERI_BERRY                               (FLAG_HIDDEN_ITEMS_START + 126)
#define FLAG_HIDDEN_ITEM_ROUTE8_RAWST_BERRY                                (FLAG_HIDDEN_ITEMS_START + 127)
#define FLAG_HIDDEN_ITEM_ROUTE8_LUM_BERRY                                  (FLAG_HIDDEN_ITEMS_START + 128)
#define FLAG_HIDDEN_ITEM_ROUTE8_LEPPA_BERRY                                (FLAG_HIDDEN_ITEMS_START + 129)
#define FLAG_HIDDEN_ITEM_ROUTE12_RARE_CANDY                                (FLAG_HIDDEN_ITEMS_START + 130)
#define FLAG_HIDDEN_ITEM_ROUTE12_LEFTOVERS                                 (FLAG_HIDDEN_ITEMS_START + 131)
#define FLAG_HIDDEN_ITEM_ROUTE16_LEFTOVERS                                 (FLAG_HIDDEN_ITEMS_START + 132)
#define FLAG_HIDDEN_ITEM_FUCHSIA_CITY_MAX_REVIVE                           (FLAG_HIDDEN_ITEMS_START + 133)
#define FLAG_HIDDEN_ITEM_ROCKET_HIDEOUT_B4F_NET_BALL                       (FLAG_HIDDEN_ITEMS_START + 134)
#define FLAG_HIDDEN_ITEM_SILPH_CO_2F_ULTRA_BALL                            (FLAG_HIDDEN_ITEMS_START + 135)
#define FLAG_HIDDEN_ITEM_SILPH_CO_3F_PROTEIN                               (FLAG_HIDDEN_ITEMS_START + 136)
#define FLAG_HIDDEN_ITEM_SILPH_CO_4F_IRON                                  (FLAG_HIDDEN_ITEMS_START + 137)
#define FLAG_HIDDEN_ITEM_SILPH_CO_5F_PP_UP                                 (FLAG_HIDDEN_ITEMS_START + 138)
#define FLAG_HIDDEN_ITEM_SILPH_CO_6F_CARBOS                                (FLAG_HIDDEN_ITEMS_START + 139)
#define FLAG_HIDDEN_ITEM_SILPH_CO_7F_ZINC                                  (FLAG_HIDDEN_ITEMS_START + 140)
#define FLAG_HIDDEN_ITEM_SILPH_CO_8F_NUGGET                                (FLAG_HIDDEN_ITEMS_START + 141)
#define FLAG_HIDDEN_ITEM_SILPH_CO_9F_CALCIUM                               (FLAG_HIDDEN_ITEMS_START + 142)
#define FLAG_HIDDEN_ITEM_SILPH_CO_10F_HP_UP                                (FLAG_HIDDEN_ITEMS_START + 143)
#define FLAG_HIDDEN_ITEM_SILPH_CO_11F_REVIVE                               (FLAG_HIDDEN_ITEMS_START + 144)
#define FLAG_HIDDEN_ITEM_ROUTE23_LUM_BERRY                                 (FLAG_HIDDEN_ITEMS_START + 145)
#define FLAG_HIDDEN_ITEM_ROUTE23_SITRUS_BERRY                              (FLAG_HIDDEN_ITEMS_START + 146)
#define FLAG_HIDDEN_ITEM_ROUTE23_ASPEAR_BERRY                              (FLAG_HIDDEN_ITEMS_START + 147)
#define FLAG_HIDDEN_ITEM_ROUTE23_LEPPA_BERRY                               (FLAG_HIDDEN_ITEMS_START + 148)
#define FLAG_HIDDEN_ITEM_ROUTE14_ZINC                                      (FLAG_HIDDEN_ITEMS_START + 149)
#define FLAG_HIDDEN_ITEM_ROUTE9_CHESTO_BERRY                               (FLAG_HIDDEN_ITEMS_START + 150)
#define FLAG_HIDDEN_ITEM_ROUTE10_NANAB_BERRY                               (FLAG_HIDDEN_ITEMS_START + 151)
#define FLAG_HIDDEN_ITEM_ROUTE7_WEPEAR_BERRY                               (FLAG_HIDDEN_ITEMS_START + 152)
#define FLAG_HIDDEN_ITEM_ROUTE20_STARDUST                                  (FLAG_HIDDEN_ITEMS_START + 153)
#define FLAG_HIDDEN_ITEM_ROUTE21_NORTH_PEARL                               (FLAG_HIDDEN_ITEMS_START + 154)
#define FLAG_HIDDEN_ITEM_ROUTE23_MAX_ELIXIR                                (FLAG_HIDDEN_ITEMS_START + 155)
#define FLAG_HIDDEN_ITEM_ROUTE4_RAZZ_BERRY                                 (FLAG_HIDDEN_ITEMS_START + 156)
#define FLAG_HIDDEN_ITEM_ROUTE14_PINAP_BERRY                               (FLAG_HIDDEN_ITEMS_START + 157)
#define FLAG_HIDDEN_ITEM_MT_EMBER_EXTERIOR_FIRE_STONE                      (FLAG_HIDDEN_ITEMS_START + 158)
#define FLAG_HIDDEN_ITEM_POKEMON_TOWER_7F_SOOTHE_BELL                      (FLAG_HIDDEN_ITEMS_START + 159)
#define FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH                      (FLAG_HIDDEN_ITEMS_START + 160)
#define FLAG_HIDDEN_ITEM_TWO_ISLAND_CAPE_BRINK_PP_MAX                      (FLAG_HIDDEN_ITEMS_START + 161)
#define FLAG_HIDDEN_ITEM_MT_EMBER_EXTERIOR_ULTRA_BALL                      (FLAG_HIDDEN_ITEMS_START + 162)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_DUNSPARCE_TUNNEL_NUGGET              (FLAG_HIDDEN_ITEMS_START + 163)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_PP_UP                                (FLAG_HIDDEN_ITEMS_START + 164)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BOND_BRIDGE_MAX_REPEL                (FLAG_HIDDEN_ITEMS_START + 165)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BOND_BRIDGE_PEARL                    (FLAG_HIDDEN_ITEMS_START + 166)
#define FLAG_HIDDEN_ITEM_THREE_ISLAND_BOND_BRIDGE_STARDUST                 (FLAG_HIDDEN_ITEMS_START + 167)
#define FLAG_HIDDEN_ITEM_FOUR_ISLAND_PEARL                                 (FLAG_HIDDEN_ITEMS_START + 168)
#define FLAG_HIDDEN_ITEM_FOUR_ISLAND_ULTRA_BALL                            (FLAG_HIDDEN_ITEMS_START + 169)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_MEMORIAL_PILLAR_BIG_PEARL             (FLAG_HIDDEN_ITEMS_START + 170)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_MEMORIAL_PILLAR_RAZZ_BERRY            (FLAG_HIDDEN_ITEMS_START + 171)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_MEMORIAL_PILLAR_SITRUS_BERRY          (FLAG_HIDDEN_ITEMS_START + 172)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_MEMORIAL_PILLAR_BLUK_BERRY            (FLAG_HIDDEN_ITEMS_START + 173)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_NEST_BALL             (FLAG_HIDDEN_ITEMS_START + 174)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_STARDUST              (FLAG_HIDDEN_ITEMS_START + 175)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_STAR_PIECE            (FLAG_HIDDEN_ITEMS_START + 176)
#define FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_STARDUST_2            (FLAG_HIDDEN_ITEMS_START + 177)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_OUTCAST_ISLAND_STAR_PIECE              (FLAG_HIDDEN_ITEMS_START + 178)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_OUTCAST_ISLAND_NET_BALL                (FLAG_HIDDEN_ITEMS_START + 179)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_GREEN_PATH_ULTRA_BALL                  (FLAG_HIDDEN_ITEMS_START + 180)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_WATER_PATH_ASPEAR_BERRY                (FLAG_HIDDEN_ITEMS_START + 181)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_WATER_PATH_ORAN_BERRY                  (FLAG_HIDDEN_ITEMS_START + 182)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_WATER_PATH_PINAP_BERRY                 (FLAG_HIDDEN_ITEMS_START + 183)
#define FLAG_HIDDEN_ITEM_SIX_ISLAND_LEPPA_BERRY                            (FLAG_HIDDEN_ITEMS_START + 184)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TRAINER_TOWER_BIG_PEARL              (FLAG_HIDDEN_ITEMS_START + 185)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TRAINER_TOWER_PEARL                  (FLAG_HIDDEN_ITEMS_START + 186)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TRAINER_TOWER_NANAB_BERRY            (FLAG_HIDDEN_ITEMS_START + 187)
#define FLAG_HIDDEN_ITEM_SEVEN_ISLAND_SEVAULT_CANYON_ENTRANCE_RAWST_BERRY  (FLAG_HIDDEN_ITEMS_START + 188)
#define FLAG_HIDDEN_ITEM_VIRIDIAN_CITY_GYM_MACHO_BRACE                     (FLAG_HIDDEN_ITEMS_START + 189)
#define FLAG_HIDDEN_ITEM_SSANNE_EXTERIOR_LAVA_COOKIE                       (FLAG_HIDDEN_ITEMS_START + 190)

// Unused hidden item flags
#define FLAG_UNUSED_0x4A7               0x4A7 // Unused Flag
#define FLAG_UNUSED_0x4A8               0x4A8 // Unused Flag
#define FLAG_UNUSED_0x4A9               0x4A9 // Unused Flag
#define FLAG_UNUSED_0x4AA               0x4AA // Unused Flag
#define FLAG_UNUSED_0x4AB               0x4AB // Unused Flag
#define FLAG_UNUSED_0x4AC               0x4AC // Unused Flag
#define FLAG_UNUSED_0x4AD               0x4AD // Unused Flag
#define FLAG_UNUSED_0x4AE               0x4AE // Unused Flag
#define FLAG_UNUSED_0x4AF               0x4AF // Unused Flag

// Boss clear flags, 1200
#define FLAG_DEFEATED_BROCK           0x4B0
#define FLAG_DEFEATED_MISTY           0x4B1
#define FLAG_DEFEATED_LT_SURGE        0x4B2
#define FLAG_DEFEATED_ERIKA           0x4B3
#define FLAG_DEFEATED_KOGA            0x4B4
#define FLAG_DEFEATED_SABRINA         0x4B5
#define FLAG_DEFEATED_BLAINE          0x4B6
#define FLAG_DEFEATED_LEADER_GIOVANNI 0x4B7
#define FLAG_DEFEATED_LORELEI         0x4B8
#define FLAG_DEFEATED_BRUNO           0x4B9
#define FLAG_DEFEATED_AGATHA          0x4BA
#define FLAG_DEFEATED_LANCE           0x4BB
#define FLAG_DEFEATED_CHAMP           0x4BC

// Unused?
#define FLAG_0x4BD               0x4BD
#define FLAG_0x4BE               0x4BE
#define FLAG_0x4BF               0x4BF
#define FLAG_0x4C0               0x4C0
#define FLAG_0x4C1               0x4C1
#define FLAG_0x4C2               0x4C2
#define FLAG_0x4C3               0x4C3
#define FLAG_0x4C4               0x4C4
#define FLAG_0x4C5               0x4C5
#define FLAG_0x4C6               0x4C6
#define FLAG_0x4C7               0x4C7
#define FLAG_0x4C8               0x4C8
#define FLAG_0x4C9               0x4C9
#define FLAG_0x4CA               0x4CA
#define FLAG_0x4CB               0x4CB
#define FLAG_0x4CC               0x4CC
#define FLAG_0x4CD               0x4CD
#define FLAG_0x4CE               0x4CE
#define FLAG_0x4CF               0x4CF
#define FLAG_0x4D0               0x4D0
#define FLAG_0x4D1               0x4D1
#define FLAG_0x4D2               0x4D2
#define FLAG_0x4D3               0x4D3
#define FLAG_0x4D4               0x4D4
#define FLAG_0x4D5               0x4D5
#define FLAG_0x4D6               0x4D6
#define FLAG_0x4D7               0x4D7
#define FLAG_0x4D8               0x4D8
#define FLAG_0x4D9               0x4D9
#define FLAG_0x4DA               0x4DA
#define FLAG_0x4DB               0x4DB
#define FLAG_0x4DC               0x4DC
#define FLAG_0x4DD               0x4DD
#define FLAG_0x4DE               0x4DE
#define FLAG_0x4DF               0x4DF
#define FLAG_0x4E0               0x4E0
#define FLAG_0x4E1               0x4E1
#define FLAG_0x4E2               0x4E2
#define FLAG_0x4E3               0x4E3
#define FLAG_0x4E4               0x4E4
#define FLAG_0x4E5               0x4E5
#define FLAG_0x4E6               0x4E6
#define FLAG_0x4E7               0x4E7
#define FLAG_0x4E8               0x4E8
#define FLAG_0x4E9               0x4E9
#define FLAG_0x4EA               0x4EA
#define FLAG_0x4EB               0x4EB
#define FLAG_0x4EC               0x4EC
#define FLAG_0x4ED               0x4ED
#define FLAG_0x4EE               0x4EE
#define FLAG_0x4EF               0x4EF
#define FLAG_0x4F0               0x4F0
#define FLAG_0x4F1               0x4F1
#define FLAG_0x4F2               0x4F2
#define FLAG_0x4F3               0x4F3
#define FLAG_0x4F4               0x4F4
#define FLAG_0x4F5               0x4F5
#define FLAG_0x4F6               0x4F6
#define FLAG_0x4F7               0x4F7
#define FLAG_0x4F8               0x4F8
#define FLAG_0x4F9               0x4F9
#define FLAG_0x4FA               0x4FA
#define FLAG_0x4FB               0x4FB
#define FLAG_0x4FC               0x4FC
#define FLAG_0x4FD               0x4FD
#define FLAG_0x4FE               0x4FE
#define FLAG_0x4FF               0x4FF

#define TRAINER_FLAGS_START      (FLAG_0x4FF + 1)
#define TRAINER_FLAGS_END        (TRAINER_FLAGS_START + MAX_TRAINERS_COUNT - 1) // 0x7FF

// SYSTEM FLAGS

#define SYS_FLAGS (TRAINER_FLAGS_END + 1) // 0x800

// Temporary system flags
#define FLAG_SYS_SAFARI_MODE                                        (SYS_FLAGS + 0x0)
#define FLAG_SYS_VS_SEEKER_CHARGING                                 (SYS_FLAGS + 0x1)
#define FLAG_SYS_CRUISE_MODE                                        (SYS_FLAGS + 0x2)
#define FLAG_SYS_WHITE_FLUTE_ACTIVE                                 (SYS_FLAGS + 0x3)
#define FLAG_SYS_BLACK_FLUTE_ACTIVE                                 (SYS_FLAGS + 0x4)
#define FLAG_SYS_USE_STRENGTH                                       (SYS_FLAGS + 0x5)
#define FLAG_SYS_FLASH_ACTIVE                                       (SYS_FLAGS + 0x6)
#define FLAG_SYS_SPECIAL_WILD_BATTLE                                (SYS_FLAGS + 0x7)

#define FLAG_SYS_QL_DEPARTED                                        (SYS_FLAGS + 0x8)
#define FLAG_0x809                                                  (SYS_FLAGS + 0x9)
#define FLAG_0x80A                                                  (SYS_FLAGS + 0xA)
#define FLAG_0x80B                                                  (SYS_FLAGS + 0xB)
#define FLAG_0x80C                                                  (SYS_FLAGS + 0xC)
#define FLAG_0x80D                                                  (SYS_FLAGS + 0xD)
#define FLAG_0x80E                                                  (SYS_FLAGS + 0xE)
#define FLAG_0x80F                                                  (SYS_FLAGS + 0xF)
#define FLAG_0x810                                                  (SYS_FLAGS + 0x10)
#define FLAG_0x811                                                  (SYS_FLAGS + 0x11)
#define FLAG_0x812                                                  (SYS_FLAGS + 0x12)
#define FLAG_0x813                                                  (SYS_FLAGS + 0x13)
#define FLAG_0x814                                                  (SYS_FLAGS + 0x14)
#define FLAG_0x815                                                  (SYS_FLAGS + 0x15)
#define FLAG_0x816                                                  (SYS_FLAGS + 0x16)
#define FLAG_0x817                                                  (SYS_FLAGS + 0x17)
#define FLAG_0x818                                                  (SYS_FLAGS + 0x18)
#define FLAG_0x819                                                  (SYS_FLAGS + 0x19)
#define FLAG_0x81A                                                  (SYS_FLAGS + 0x1A)
#define FLAG_0x81B                                                  (SYS_FLAGS + 0x1B)
#define FLAG_0x81C                                                  (SYS_FLAGS + 0x1C)
#define FLAG_0x81D                                                  (SYS_FLAGS + 0x1D)
#define FLAG_0x81E                                                  (SYS_FLAGS + 0x1E)
#define FLAG_0x81F                                                  (SYS_FLAGS + 0x1F)

// Permanent system flags
#define PERMA_SYS_FLAGS_START                                       (FLAG_0x81F + 1)

#define FLAG_BADGE01_GET                                            (SYS_FLAGS + 0x20)
#define FLAG_BADGE02_GET                                            (SYS_FLAGS + 0x21)
#define FLAG_BADGE03_GET                                            (SYS_FLAGS + 0x22)
#define FLAG_BADGE04_GET                                            (SYS_FLAGS + 0x23)
#define FLAG_BADGE05_GET                                            (SYS_FLAGS + 0x24)
#define FLAG_BADGE06_GET                                            (SYS_FLAGS + 0x25)
#define FLAG_BADGE07_GET                                            (SYS_FLAGS + 0x26)
#define FLAG_BADGE08_GET                                            (SYS_FLAGS + 0x27)
#define NUM_BADGES                                                  (1 + FLAG_BADGE08_GET - FLAG_BADGE01_GET)

#define FLAG_SYS_POKEMON_GET                                        (SYS_FLAGS + 0x28)
#define FLAG_SYS_POKEDEX_GET                                        (SYS_FLAGS + 0x29)
#define FLAG_0x82A                                                  (SYS_FLAGS + 0x2A)
#define FLAG_0x82B                                                  (SYS_FLAGS + 0x2B)
#define FLAG_SYS_GAME_CLEAR                                         (SYS_FLAGS + 0x2C)
#define FLAG_SYS_SET_TRAINER_CARD_PROFILE                           (SYS_FLAGS + 0x2D)
#define FLAG_0x82E                                                  (SYS_FLAGS + 0x2E)
#define FLAG_SYS_B_DASH                                             (SYS_FLAGS + 0x2F)
#define FLAG_SYS_ON_CYCLING_ROAD                                    (SYS_FLAGS + 0x30)
#define FLAG_0x831                                                  (SYS_FLAGS + 0x31)
#define FLAG_0x832                                                  (SYS_FLAGS + 0x32)
#define FLAG_0x833                                                  (SYS_FLAGS + 0x33)
#define FLAG_SYS_NOT_SOMEONES_PC                                    (SYS_FLAGS + 0x34)
#define FLAG_0x835                                                  (SYS_FLAGS + 0x35)
#define FLAG_0x836                                                  (SYS_FLAGS + 0x36)
#define FLAG_SYS_RESET_RTC_ENABLE                                   (SYS_FLAGS + 0x37)
#define FLAG_0x838                                                  (SYS_FLAGS + 0x38) // Set, never read
#define FLAG_SYS_MYSTERY_GIFT_ENABLED                               (SYS_FLAGS + 0x39)
#define FLAG_0x83A                                                  (SYS_FLAGS + 0x3A)
#define FLAG_SYS_RIBBON_GET                                         (SYS_FLAGS + 0x3B)
#define FLAG_SYS_SAW_HELP_SYSTEM_INTRO                              (SYS_FLAGS + 0x3C)
#define FLAG_0x83D                                                  (SYS_FLAGS + 0x3D)
#define FLAG_OPENED_START_MENU                                      (SYS_FLAGS + 0x3E)
#define FLAG_0x83F                                                  (SYS_FLAGS + 0x3F)
#define FLAG_SYS_NATIONAL_DEX                                       (SYS_FLAGS + 0x40)
#define FLAG_SYS_PC_STORAGE_DISABLED                                (SYS_FLAGS + 0x41)
#define FLAG_SYS_INFORMED_OF_LOCAL_WIRELESS_PLAYER                  (SYS_FLAGS + 0x42)
#define FLAG_SHOWN_BOX_WAS_FULL_MESSAGE                             (SYS_FLAGS + 0x43)
#define FLAG_SYS_CAN_LINK_WITH_RS                                   (SYS_FLAGS + 0x44)
#define FLAG_SYS_SEVII_MAP_123                                      (SYS_FLAGS + 0x45)
#define FLAG_SYS_SEVII_MAP_4567                                     (SYS_FLAGS + 0x46)
#define FLAG_SYS_GOT_BERRY_POUCH                                    (SYS_FLAGS + 0x47)
#define FLAG_SYS_DEOXYS_AWAKENED                                    (SYS_FLAGS + 0x48)
#define FLAG_SYS_UNLOCKED_TANOBY_RUINS                              (SYS_FLAGS + 0x49)
#define FLAG_ENABLE_SHIP_NAVEL_ROCK                                 (SYS_FLAGS + 0x4A)
#define FLAG_ENABLE_SHIP_BIRTH_ISLAND                               (SYS_FLAGS + 0x4B)

// World Map Flags
#define FLAG_WORLD_MAP_PALLET_TOWN                                  (SYS_FLAGS + 0x90)
#define FLAG_WORLD_MAP_VIRIDIAN_CITY                                (SYS_FLAGS + 0x91)
#define FLAG_WORLD_MAP_PEWTER_CITY                                  (SYS_FLAGS + 0x92)
#define FLAG_WORLD_MAP_CERULEAN_CITY                                (SYS_FLAGS + 0x93)
#define FLAG_WORLD_MAP_LAVENDER_TOWN                                (SYS_FLAGS + 0x94)
#define FLAG_WORLD_MAP_VERMILION_CITY                               (SYS_FLAGS + 0x95)
#define FLAG_WORLD_MAP_CELADON_CITY                                 (SYS_FLAGS + 0x96)
#define FLAG_WORLD_MAP_FUCHSIA_CITY                                 (SYS_FLAGS + 0x97)
#define FLAG_WORLD_MAP_CINNABAR_ISLAND                              (SYS_FLAGS + 0x98)
#define FLAG_WORLD_MAP_INDIGO_PLATEAU_EXTERIOR                      (SYS_FLAGS + 0x99)
#define FLAG_WORLD_MAP_SAFFRON_CITY                                 (SYS_FLAGS + 0x9A)
#define FLAG_WORLD_MAP_ONE_ISLAND                                   (SYS_FLAGS + 0x9B)
#define FLAG_WORLD_MAP_TWO_ISLAND                                   (SYS_FLAGS + 0x9C)
#define FLAG_WORLD_MAP_THREE_ISLAND                                 (SYS_FLAGS + 0x9D)
#define FLAG_WORLD_MAP_FOUR_ISLAND                                  (SYS_FLAGS + 0x9E)
#define FLAG_WORLD_MAP_FIVE_ISLAND                                  (SYS_FLAGS + 0x9F)
#define FLAG_WORLD_MAP_SEVEN_ISLAND                                 (SYS_FLAGS + 0xA0)
#define FLAG_WORLD_MAP_SIX_ISLAND                                   (SYS_FLAGS + 0xA1)
#define FLAG_WORLD_MAP_ROUTE4_POKEMON_CENTER_1F                     (SYS_FLAGS + 0xA2)
#define FLAG_WORLD_MAP_ROUTE10_POKEMON_CENTER_1F                    (SYS_FLAGS + 0xA3)
#define FLAG_WORLD_MAP_VIRIDIAN_FOREST                              (SYS_FLAGS + 0xA4)
#define FLAG_WORLD_MAP_MT_MOON_1F                                   (SYS_FLAGS + 0xA5)
#define FLAG_WORLD_MAP_SSANNE_EXTERIOR                              (SYS_FLAGS + 0xA6)
#define FLAG_WORLD_MAP_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL          (SYS_FLAGS + 0xA7)
#define FLAG_WORLD_MAP_UNDERGROUND_PATH_EAST_WEST_TUNNEL            (SYS_FLAGS + 0xA8)
#define FLAG_WORLD_MAP_DIGLETTS_CAVE_B1F                            (SYS_FLAGS + 0xA9)
#define FLAG_WORLD_MAP_VICTORY_ROAD_1F                              (SYS_FLAGS + 0xAA)
#define FLAG_WORLD_MAP_ROCKET_HIDEOUT_B1F                           (SYS_FLAGS + 0xAB)
#define FLAG_WORLD_MAP_SILPH_CO_1F                                  (SYS_FLAGS + 0xAC)
#define FLAG_WORLD_MAP_POKEMON_MANSION_1F                           (SYS_FLAGS + 0xAD)
#define FLAG_WORLD_MAP_SAFARI_ZONE_CENTER                           (SYS_FLAGS + 0xAE)
#define FLAG_WORLD_MAP_POKEMON_LEAGUE_LORELEIS_ROOM                 (SYS_FLAGS + 0xAF)
#define FLAG_WORLD_MAP_ROCK_TUNNEL_1F                               (SYS_FLAGS + 0xB0)
#define FLAG_WORLD_MAP_SEAFOAM_ISLANDS_1F                           (SYS_FLAGS + 0xB1)
#define FLAG_WORLD_MAP_POKEMON_TOWER_1F                             (SYS_FLAGS + 0xB2)
#define FLAG_WORLD_MAP_CERULEAN_CAVE_1F                             (SYS_FLAGS + 0xB3)
#define FLAG_WORLD_MAP_POWER_PLANT                                  (SYS_FLAGS + 0xB4)
#define FLAG_WORLD_MAP_NAVEL_ROCK_EXTERIOR                          (SYS_FLAGS + 0xB5)
#define FLAG_WORLD_MAP_MT_EMBER_EXTERIOR                            (SYS_FLAGS + 0xB6)
#define FLAG_WORLD_MAP_THREE_ISLAND_BERRY_FOREST                    (SYS_FLAGS + 0xB7)
#define FLAG_WORLD_MAP_FOUR_ISLAND_ICEFALL_CAVE_ENTRANCE            (SYS_FLAGS + 0xB8)
#define FLAG_WORLD_MAP_FIVE_ISLAND_ROCKET_WAREHOUSE                 (SYS_FLAGS + 0xB9)
#define FLAG_WORLD_MAP_TRAINER_TOWER_LOBBY                          (SYS_FLAGS + 0xBA)
#define FLAG_WORLD_MAP_SIX_ISLAND_DOTTED_HOLE_1F                    (SYS_FLAGS + 0xBB)
#define FLAG_WORLD_MAP_FIVE_ISLAND_LOST_CAVE_ENTRANCE               (SYS_FLAGS + 0xBC)
#define FLAG_WORLD_MAP_SIX_ISLAND_PATTERN_BUSH                      (SYS_FLAGS + 0xBD)
#define FLAG_WORLD_MAP_SIX_ISLAND_ALTERING_CAVE                     (SYS_FLAGS + 0xBE)
#define FLAG_WORLD_MAP_SEVEN_ISLAND_TANOBY_RUINS_MONEAN_CHAMBER     (SYS_FLAGS + 0xBF)
#define FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL                (SYS_FLAGS + 0xC0)
#define FLAG_WORLD_MAP_SEVEN_ISLAND_SEVAULT_CANYON_TANOBY_KEY       (SYS_FLAGS + 0xC1)
#define FLAG_WORLD_MAP_BIRTH_ISLAND_EXTERIOR                        (SYS_FLAGS + 0xC2)

#define FLAG_0x8C3                                                  (SYS_FLAGS + 0xC3)
#define FLAG_0x8C4                                                  (SYS_FLAGS + 0xC4)
#define FLAG_0x8C5                                                  (SYS_FLAGS + 0xC5)
#define FLAG_0x8C6                                                  (SYS_FLAGS + 0xC6)
#define FLAG_0x8C7                                                  (SYS_FLAGS + 0xC7)
#define FLAG_0x8C8                                                  (SYS_FLAGS + 0xC8)
#define FLAG_0x8C9                                                  (SYS_FLAGS + 0xC9)
#define FLAG_0x8CA                                                  (SYS_FLAGS + 0xCA)
#define FLAG_0x8CB                                                  (SYS_FLAGS + 0xCB)
#define FLAG_0x8CC                                                  (SYS_FLAGS + 0xCC)
#define FLAG_0x8CD                                                  (SYS_FLAGS + 0xCD)
#define FLAG_0x8CE                                                  (SYS_FLAGS + 0xCE)
#define FLAG_0x8CF                                                  (SYS_FLAGS + 0xCF)
#define FLAG_0x8D0                                                  (SYS_FLAGS + 0xD0)
#define FLAG_0x8D1                                                  (SYS_FLAGS + 0xD1)
#define FLAG_0x8D2                                                  (SYS_FLAGS + 0xD2)
#define FLAG_0x8D3                                                  (SYS_FLAGS + 0xD3)
#define FLAG_0x8D4                                                  (SYS_FLAGS + 0xD4)
#define FLAG_0x8D5                                                  (SYS_FLAGS + 0xD5)
#define FLAG_0x8D6                                                  (SYS_FLAGS + 0xD6)
#define FLAG_0x8D7                                                  (SYS_FLAGS + 0xD7)
#define FLAG_0x8D8                                                  (SYS_FLAGS + 0xD8)
#define FLAG_0x8D9                                                  (SYS_FLAGS + 0xD9)
#define FLAG_0x8DA                                                  (SYS_FLAGS + 0xDA)
#define FLAG_0x8DB                                                  (SYS_FLAGS + 0xDB)
#define FLAG_0x8DC                                                  (SYS_FLAGS + 0xDC)
#define FLAG_0x8DD                                                  (SYS_FLAGS + 0xDD)
#define FLAG_0x8DE                                                  (SYS_FLAGS + 0xDE)
#define FLAG_0x8DF                                                  (SYS_FLAGS + 0xDF)
#define FLAG_0x8E0                                                  (SYS_FLAGS + 0xE0)
#define FLAG_0x8E1                                                  (SYS_FLAGS + 0xE1)
#define FLAG_0x8E2                                                  (SYS_FLAGS + 0xE2)
#define FLAG_0x8E3                                                  (SYS_FLAGS + 0xE3)
#define FLAG_0x8E4                                                  (SYS_FLAGS + 0xE4)
#define FLAG_0x8E5                                                  (SYS_FLAGS + 0xE5)
#define FLAG_0x8E6                                                  (SYS_FLAGS + 0xE6)
#define FLAG_0x8E7                                                  (SYS_FLAGS + 0xE7)
#define FLAG_0x8E8                                                  (SYS_FLAGS + 0xE8)
#define FLAG_0x8E9                                                  (SYS_FLAGS + 0xE9)
#define FLAG_0x8EA                                                  (SYS_FLAGS + 0xEA)
#define FLAG_0x8EB                                                  (SYS_FLAGS + 0xEB)
#define FLAG_0x8EC                                                  (SYS_FLAGS + 0xEC)
#define FLAG_0x8ED                                                  (SYS_FLAGS + 0xED)
#define FLAG_0x8EE                                                  (SYS_FLAGS + 0xEE)
#define FLAG_0x8EF                                                  (SYS_FLAGS + 0xEF)
#define FLAG_0x8F0                                                  (SYS_FLAGS + 0xF0)
#define FLAG_0x8F1                                                  (SYS_FLAGS + 0xF1)
#define FLAG_0x8F2                                                  (SYS_FLAGS + 0xF2)
#define FLAG_0x8F3                                                  (SYS_FLAGS + 0xF3)
#define FLAG_0x8F4                                                  (SYS_FLAGS + 0xF4)
#define FLAG_0x8F5                                                  (SYS_FLAGS + 0xF5)
#define FLAG_0x8F6                                                  (SYS_FLAGS + 0xF6)
#define FLAG_0x8F7                                                  (SYS_FLAGS + 0xF7)
#define FLAG_0x8F8                                                  (SYS_FLAGS + 0xF8)
#define FLAG_0x8F9                                                  (SYS_FLAGS + 0xF9)
#define FLAG_0x8FA                                                  (SYS_FLAGS + 0xFA)
#define FLAG_0x8FB                                                  (SYS_FLAGS + 0xFB)
#define FLAG_0x8FC                                                  (SYS_FLAGS + 0xFC)
#define FLAG_0x8FD                                                  (SYS_FLAGS + 0xFD)
#define FLAG_0x8FE                                                  (SYS_FLAGS + 0xFE)
#define FLAG_0x8FF                                                  (SYS_FLAGS + 0xFF)

#define FLAGS_COUNT (FLAG_0x8FF + 1)

// Special Flags (Stored in EWRAM (sSpecialFlags, not in the SaveBlock)
#define SPECIAL_FLAGS_START           0x4000
#define FLAG_DONT_SHOW_MAP_NAME_POPUP (SPECIAL_FLAGS_START + 0x0)
#define FLAG_DONT_TRANSITION_MUSIC    (SPECIAL_FLAGS_START + 0x1)
// FLAG_SPECIAL_FLAG_0x4002 - 0x407F also exist and are unused
#define SPECIAL_FLAGS_END             (SPECIAL_FLAGS_START + 0x7F)

#endif // GUARD_CONSTANTS_FLAGS_H
#ifndef GUARD_CONSTANTS_BATTLE_MOVE_EFFECTS_H
#define GUARD_CONSTANTS_BATTLE_MOVE_EFFECTS_H

#define EFFECT_HIT 0
#define EFFECT_SLEEP 1
#define EFFECT_POISON_HIT 2
#define EFFECT_ABSORB 3
#define EFFECT_BURN_HIT 4
#define EFFECT_FREEZE_HIT 5
#define EFFECT_PARALYZE_HIT 6
#define EFFECT_EXPLOSION 7
#define EFFECT_DREAM_EATER 8
#define EFFECT_MIRROR_MOVE 9
#define EFFECT_ATTACK_UP 10
#define EFFECT_DEFENSE_UP 11
#define EFFECT_SPEED_UP 12
#define EFFECT_SPECIAL_ATTACK_UP 13
#define EFFECT_SPECIAL_DEFENSE_UP 14
#define EFFECT_ACCURACY_UP 15
#define EFFECT_EVASION_UP 16
#define EFFECT_ALWAYS_HIT 17
#define EFFECT_ATTACK_DOWN 18
#define EFFECT_DEFENSE_DOWN 19
#define EFFECT_SPEED_DOWN 20
#define EFFECT_SPECIAL_ATTACK_DOWN 21  // unused
#define EFFECT_SPECIAL_DEFENSE_DOWN 22  // unused
#define EFFECT_ACCURACY_DOWN 23
#define EFFECT_EVASION_DOWN 24
#define EFFECT_HAZE 25
#define EFFECT_BIDE 26
#define EFFECT_RAMPAGE 27
#define EFFECT_ROAR 28
#define EFFECT_MULTI_HIT 29
#define EFFECT_CONVERSION 30
#define EFFECT_FLINCH_HIT 31
#define EFFECT_RESTORE_HP 32
#define EFFECT_TOXIC 33
#define EFFECT_PAY_DAY 34
#define EFFECT_LIGHT_SCREEN 35
#define EFFECT_TRI_ATTACK 36
#define EFFECT_REST 37
#define EFFECT_OHKO 38
#define EFFECT_RAZOR_WIND 39
#define EFFECT_SUPER_FANG 40
#define EFFECT_DRAGON_RAGE 41
#define EFFECT_TRAP 42
#define EFFECT_HIGH_CRITICAL 43
#define EFFECT_DOUBLE_HIT 44
#define EFFECT_RECOIL_IF_MISS 45
#define EFFECT_MIST 46
#define EFFECT_FOCUS_ENERGY 47
#define EFFECT_RECOIL 48
#define EFFECT_CONFUSE 49
#define EFFECT_ATTACK_UP_2 50
#define EFFECT_DEFENSE_UP_2 51
#define EFFECT_SPEED_UP_2 52
#define EFFECT_SPECIAL_ATTACK_UP_2 53
#define EFFECT_SPECIAL_DEFENSE_UP_2 54
#define EFFECT_ACCURACY_UP_2 55
#define EFFECT_EVASION_UP_2 56
#define EFFECT_TRANSFORM 57
#define EFFECT_ATTACK_DOWN_2 58
#define EFFECT_DEFENSE_DOWN_2 59
#define EFFECT_SPEED_DOWN_2 60
#define EFFECT_SPECIAL_ATTACK_DOWN_2 61
#define EFFECT_SPECIAL_DEFENSE_DOWN_2 62
#define EFFECT_ACCURACY_DOWN_2 63
#define EFFECT_EVASION_DOWN_2 64
#define EFFECT_REFLECT 65
#define EFFECT_POISON 66
#define EFFECT_PARALYZE 67
#define EFFECT_ATTACK_DOWN_HIT 68
#define EFFECT_DEFENSE_DOWN_HIT 69
#define EFFECT_SPEED_DOWN_HIT 70
#define EFFECT_SPECIAL_ATTACK_DOWN_HIT 71
#define EFFECT_SPECIAL_DEFENSE_DOWN_HIT 72
#define EFFECT_ACCURACY_DOWN_HIT 73
#define EFFECT_EVASION_DOWN_HIT 74
#define EFFECT_SKY_ATTACK 75
#define EFFECT_CONFUSE_HIT 76
#define EFFECT_TWINEEDLE 77
#define EFFECT_VITAL_THROW 78
#define EFFECT_SUBSTITUTE 79
#define EFFECT_RECHARGE 80
#define EFFECT_RAGE 81
#define EFFECT_MIMIC 82
#define EFFECT_METRONOME 83
#define EFFECT_LEECH_SEED 84
#define EFFECT_SPLASH 85
#define EFFECT_DISABLE 86
#define EFFECT_LEVEL_DAMAGE 87
#define EFFECT_PSYWAVE 88
#define EFFECT_COUNTER 89
#define EFFECT_ENCORE 90
#define EFFECT_PAIN_SPLIT 91
#define EFFECT_SNORE 92
#define EFFECT_CONVERSION_2 93
#define EFFECT_LOCK_ON 94
#define EFFECT_SKETCH 95
#define EFFECT_UNUSED_60 96  // thaw
#define EFFECT_SLEEP_TALK 97
#define EFFECT_DESTINY_BOND 98
#define EFFECT_FLAIL 99
#define EFFECT_SPITE 100
#define EFFECT_FALSE_SWIPE 101
#define EFFECT_HEAL_BELL 102
#define EFFECT_QUICK_ATTACK 103
#define EFFECT_TRIPLE_KICK 104
#define EFFECT_THIEF 105
#define EFFECT_MEAN_LOOK 106
#define EFFECT_NIGHTMARE 107
#define EFFECT_MINIMIZE 108
#define EFFECT_CURSE 109
#define EFFECT_UNUSED_6E 110
#define EFFECT_PROTECT 111
#define EFFECT_SPIKES 112
#define EFFECT_FORESIGHT 113
#define EFFECT_PERISH_SONG 114
#define EFFECT_SANDSTORM 115
#define EFFECT_ENDURE 116
#define EFFECT_ROLLOUT 117
#define EFFECT_SWAGGER 118
#define EFFECT_FURY_CUTTER 119
#define EFFECT_ATTRACT 120
#define EFFECT_RETURN 121
#define EFFECT_PRESENT 122
#define EFFECT_FRUSTRATION 123
#define EFFECT_SAFEGUARD 124
#define EFFECT_THAW_HIT 125
#define EFFECT_MAGNITUDE 126
#define EFFECT_BATON_PASS 127
#define EFFECT_PURSUIT 128
#define EFFECT_RAPID_SPIN 129
#define EFFECT_SONICBOOM 130
#define EFFECT_UNUSED_83 131
#define EFFECT_MORNING_SUN 132
#define EFFECT_SYNTHESIS 133
#define EFFECT_MOONLIGHT 134
#define EFFECT_HIDDEN_POWER 135
#define EFFECT_RAIN_DANCE 136
#define EFFECT_SUNNY_DAY 137
#define EFFECT_DEFENSE_UP_HIT 138
#define EFFECT_ATTACK_UP_HIT 139
#define EFFECT_ALL_STATS_UP_HIT 140
#define EFFECT_UNUSED_8D 141  // incomplete fake out in gen 2
#define EFFECT_BELLY_DRUM 142
#define EFFECT_PSYCH_UP 143
#define EFFECT_MIRROR_COAT 144
#define EFFECT_SKULL_BASH 145
#define EFFECT_TWISTER 146
#define EFFECT_EARTHQUAKE 147
#define EFFECT_FUTURE_SIGHT 148
#define EFFECT_GUST 149
#define EFFECT_FLINCH_MINIMIZE_HIT 150  // STOMP ASTONISH EXTRASENSORY NEEDLE_ARM
#define EFFECT_SOLAR_BEAM 151
#define EFFECT_THUNDER 152
#define EFFECT_TELEPORT 153
#define EFFECT_BEAT_UP 154
#define EFFECT_SEMI_INVULNERABLE 155
#define EFFECT_DEFENSE_CURL 156
#define EFFECT_SOFTBOILED 157
#define EFFECT_FAKE_OUT 158
#define EFFECT_UPROAR 159
#define EFFECT_STOCKPILE 160
#define EFFECT_SPIT_UP 161
#define EFFECT_SWALLOW 162
#define EFFECT_UNUSED_A3 163
#define EFFECT_HAIL 164
#define EFFECT_TORMENT 165
#define EFFECT_FLATTER 166
#define EFFECT_WILL_O_WISP 167
#define EFFECT_MEMENTO 168
#define EFFECT_FACADE 169
#define EFFECT_FOCUS_PUNCH 170
#define EFFECT_SMELLINGSALT 171
#define EFFECT_FOLLOW_ME 172
#define EFFECT_NATURE_POWER 173
#define EFFECT_CHARGE 174
#define EFFECT_TAUNT 175
#define EFFECT_HELPING_HAND 176
#define EFFECT_TRICK 177
#define EFFECT_ROLE_PLAY 178
#define EFFECT_WISH 179
#define EFFECT_ASSIST 180
#define EFFECT_INGRAIN 181
#define EFFECT_SUPERPOWER 182
#define EFFECT_MAGIC_COAT 183
#define EFFECT_RECYCLE 184
#define EFFECT_REVENGE 185
#define EFFECT_BRICK_BREAK 186
#define EFFECT_YAWN 187
#define EFFECT_KNOCK_OFF 188
#define EFFECT_ENDEAVOR 189
#define EFFECT_ERUPTION 190
#define EFFECT_SKILL_SWAP 191
#define EFFECT_IMPRISON 192
#define EFFECT_REFRESH 193
#define EFFECT_GRUDGE 194
#define EFFECT_SNATCH 195
#define EFFECT_LOW_KICK 196
#define EFFECT_SECRET_POWER 197
#define EFFECT_DOUBLE_EDGE 198
#define EFFECT_TEETER_DANCE 199
#define EFFECT_BLAZE_KICK 200
#define EFFECT_MUD_SPORT 201
#define EFFECT_POISON_FANG 202
#define EFFECT_WEATHER_BALL 203
#define EFFECT_OVERHEAT 204
#define EFFECT_TICKLE 205
#define EFFECT_COSMIC_POWER 206
#define EFFECT_SKY_UPPERCUT 207
#define EFFECT_BULK_UP 208
#define EFFECT_POISON_TAIL 209
#define EFFECT_WATER_SPORT 210
#define EFFECT_CALM_MIND 211
#define EFFECT_DRAGON_DANCE 212
#define EFFECT_CAMOUFLAGE 213

#endif  // GUARD_CONSTANTS_BATTLE_MOVE_EFFECTS_H
#define APPLY_STAT_MOD(var, mon, stat, statIndex)                                   \
{                                                                                   \
    (var) = (stat) * (gStatStageRatios)[(mon)->statStages[(statIndex)]][0];         \
    (var) /= (gStatStageRatios)[(mon)->statStages[(statIndex)]][1];                 \
}
#define ShouldGetStatBadgeBoost(flag, battler)\
    (!(gBattleTypeFlags & (BATTLE_TYPE_LINK | BATTLE_TYPE_EREADER_TRAINER)) && FlagGet(flag) && GetBattlerSide(battler) == B_SIDE_PLAYER)
#define F_DYNAMIC_TYPE_1 (1 << 6)
#define DYNAMIC_TYPE_MASK (F_DYNAMIC_TYPE_1 - 1)
#define MOVE_TARGET_BOTH                (1 << 3)
#define MOVE_TARGET_SELECTED            0
#define IS_TYPE_PHYSICAL(moveType)(moveType < TYPE_MYSTERY)
#define IS_TYPE_SPECIAL(moveType)(moveType > TYPE_MYSTERY)
#define RESOURCE_FLAG_FLASH_FIRE 1
#define ABILITY_ON_FIELD2(abilityId)(AbilityBattleEffects(ABILITYEFFECT_FIELD_SPORT, 0, abilityId, 0, 0))
#define WEATHER_HAS_EFFECT2 ((!AbilityBattleEffects(ABILITYEFFECT_FIELD_SPORT, 0, ABILITY_CLOUD_NINE, 0, 0) && !AbilityBattleEffects(ABILITYEFFECT_FIELD_SPORT, 0, ABILITY_AIR_LOCK, 0, 0)))

#define TYPE_MUL_NO_EFFECT          0
#define TYPE_MUL_NOT_EFFECTIVE      5
#define TYPE_MUL_NORMAL             10
#define TYPE_MUL_SUPER_EFFECTIVE    20
#define TYPE_FORESIGHT  0xFE
#define TYPE_ENDTABLE   0xFF
#define GET_BATTLER_SIDE(battler)((GetBattlerPosition(battler) & BIT_SIDE))
#define MOVE_TARGET_DEPENDS             (1 << 0)
#define MOVE_TARGET_USER_OR_SELECTED    (1 << 1)
#define MOVE_TARGET_RANDOM              (1 << 2)
#define MOVE_TARGET_USER                (1 << 4)
#define MOVE_TARGET_FOES_AND_ALLY       (1 << 5)
#define MOVE_TARGET_OPPONENTS_FIELD     (1 << 6)
#define MAX_MON_MOVES 4
#define PARTY_SIZE 6
#define ABILITYEFFECT_ON_SWITCHIN                0
#define ABILITYEFFECT_ENDTURN                    1
#define ABILITYEFFECT_MOVES_BLOCK                2
#define ABILITYEFFECT_ABSORBING                  3
#define ABILITYEFFECT_ON_DAMAGE                  4
#define ABILITYEFFECT_IMMUNITY                   5
#define ABILITYEFFECT_FORECAST                   6
#define ABILITYEFFECT_SYNCHRONIZE                7
#define ABILITYEFFECT_ATK_SYNCHRONIZE            8
#define ABILITYEFFECT_INTIMIDATE1                9
#define ABILITYEFFECT_INTIMIDATE2                10
#define ABILITYEFFECT_TRACE                      11
#define ABILITYEFFECT_CHECK_OTHER_SIDE           12
#define ABILITYEFFECT_CHECK_BATTLER_SIDE         13
#define ABILITYEFFECT_FIELD_SPORT                14
#define ABILITYEFFECT_CHECK_FIELD_EXCEPT_BATTLER 15
#define ABILITYEFFECT_COUNT_OTHER_SIDE           16
#define ABILITYEFFECT_COUNT_BATTLER_SIDE         17
#define ABILITYEFFECT_COUNT_ON_FIELD             18
#define ABILITYEFFECT_CHECK_ON_FIELD             19
#define ABILITYEFFECT_MUD_SPORT                  253
#define ABILITYEFFECT_WATER_SPORT                254
#define ABILITYEFFECT_SWITCH_IN_WEATHER          255
#define BATTLE_ALIVE_EXCEPT_ACTIVE  0
#define BATTLE_ALIVE_ATK_SIDE       1
#define BATTLE_ALIVE_DEF_SIDE       2
static const struct {u8 holdEffect,holdEffectParam;}gItems[ITEMS_COUNT]={
 [0]={HOLD_EFFECT_NONE,0},
 [1]={HOLD_EFFECT_NONE,0},
 [2]={HOLD_EFFECT_NONE,0},
 [3]={HOLD_EFFECT_NONE,0},
 [4]={HOLD_EFFECT_NONE,0},
 [5]={HOLD_EFFECT_NONE,0},
 [6]={HOLD_EFFECT_NONE,0},
 [7]={HOLD_EFFECT_NONE,0},
 [8]={HOLD_EFFECT_NONE,0},
 [9]={HOLD_EFFECT_NONE,0},
 [10]={HOLD_EFFECT_NONE,0},
 [11]={HOLD_EFFECT_NONE,0},
 [12]={HOLD_EFFECT_NONE,0},
 [13]={HOLD_EFFECT_NONE,20},
 [14]={HOLD_EFFECT_NONE,0},
 [15]={HOLD_EFFECT_NONE,0},
 [16]={HOLD_EFFECT_NONE,0},
 [17]={HOLD_EFFECT_NONE,0},
 [18]={HOLD_EFFECT_NONE,0},
 [19]={HOLD_EFFECT_NONE,255},
 [20]={HOLD_EFFECT_NONE,255},
 [21]={HOLD_EFFECT_NONE,200},
 [22]={HOLD_EFFECT_NONE,50},
 [23]={HOLD_EFFECT_NONE,0},
 [24]={HOLD_EFFECT_NONE,0},
 [25]={HOLD_EFFECT_NONE,0},
 [26]={HOLD_EFFECT_NONE,50},
 [27]={HOLD_EFFECT_NONE,60},
 [28]={HOLD_EFFECT_NONE,80},
 [29]={HOLD_EFFECT_NONE,100},
 [30]={HOLD_EFFECT_NONE,0},
 [31]={HOLD_EFFECT_NONE,0},
 [32]={HOLD_EFFECT_NONE,0},
 [33]={HOLD_EFFECT_NONE,0},
 [34]={HOLD_EFFECT_NONE,10},
 [35]={HOLD_EFFECT_NONE,255},
 [36]={HOLD_EFFECT_NONE,10},
 [37]={HOLD_EFFECT_NONE,255},
 [38]={HOLD_EFFECT_NONE,0},
 [39]={HOLD_EFFECT_NONE,0},
 [40]={HOLD_EFFECT_NONE,0},
 [41]={HOLD_EFFECT_NONE,0},
 [42]={HOLD_EFFECT_NONE,50},
 [43]={HOLD_EFFECT_NONE,150},
 [44]={HOLD_EFFECT_RESTORE_HP,20},
 [45]={HOLD_EFFECT_NONE,0},
 [46]={HOLD_EFFECT_NONE,0},
 [47]={HOLD_EFFECT_NONE,0},
 [48]={HOLD_EFFECT_NONE,0},
 [49]={HOLD_EFFECT_NONE,0},
 [50]={HOLD_EFFECT_NONE,0},
 [51]={HOLD_EFFECT_NONE,0},
 [52]={HOLD_EFFECT_NONE,0},
 [53]={HOLD_EFFECT_NONE,0},
 [54]={HOLD_EFFECT_NONE,0},
 [55]={HOLD_EFFECT_NONE,0},
 [56]={HOLD_EFFECT_NONE,0},
 [57]={HOLD_EFFECT_NONE,0},
 [58]={HOLD_EFFECT_NONE,0},
 [59]={HOLD_EFFECT_NONE,0},
 [60]={HOLD_EFFECT_NONE,0},
 [61]={HOLD_EFFECT_NONE,0},
 [62]={HOLD_EFFECT_NONE,0},
 [63]={HOLD_EFFECT_NONE,0},
 [64]={HOLD_EFFECT_NONE,0},
 [65]={HOLD_EFFECT_NONE,0},
 [66]={HOLD_EFFECT_NONE,0},
 [67]={HOLD_EFFECT_NONE,0},
 [68]={HOLD_EFFECT_NONE,0},
 [69]={HOLD_EFFECT_NONE,0},
 [70]={HOLD_EFFECT_NONE,0},
 [71]={HOLD_EFFECT_NONE,0},
 [72]={HOLD_EFFECT_NONE,0},
 [73]={HOLD_EFFECT_NONE,0},
 [74]={HOLD_EFFECT_NONE,0},
 [75]={HOLD_EFFECT_NONE,0},
 [76]={HOLD_EFFECT_NONE,0},
 [77]={HOLD_EFFECT_NONE,0},
 [78]={HOLD_EFFECT_NONE,0},
 [79]={HOLD_EFFECT_NONE,0},
 [80]={HOLD_EFFECT_NONE,0},
 [81]={HOLD_EFFECT_NONE,0},
 [82]={HOLD_EFFECT_NONE,0},
 [83]={HOLD_EFFECT_NONE,200},
 [84]={HOLD_EFFECT_NONE,250},
 [85]={HOLD_EFFECT_NONE,0},
 [86]={HOLD_EFFECT_NONE,100},
 [87]={HOLD_EFFECT_NONE,0},
 [88]={HOLD_EFFECT_NONE,0},
 [89]={HOLD_EFFECT_NONE,0},
 [90]={HOLD_EFFECT_NONE,0},
 [91]={HOLD_EFFECT_NONE,0},
 [92]={HOLD_EFFECT_NONE,0},
 [93]={HOLD_EFFECT_NONE,0},
 [94]={HOLD_EFFECT_NONE,0},
 [95]={HOLD_EFFECT_NONE,0},
 [96]={HOLD_EFFECT_NONE,0},
 [97]={HOLD_EFFECT_NONE,0},
 [98]={HOLD_EFFECT_NONE,0},
 [99]={HOLD_EFFECT_NONE,0},
 [100]={HOLD_EFFECT_NONE,0},
 [101]={HOLD_EFFECT_NONE,0},
 [102]={HOLD_EFFECT_NONE,0},
 [103]={HOLD_EFFECT_NONE,0},
 [104]={HOLD_EFFECT_NONE,0},
 [105]={HOLD_EFFECT_NONE,0},
 [106]={HOLD_EFFECT_NONE,0},
 [107]={HOLD_EFFECT_NONE,0},
 [108]={HOLD_EFFECT_NONE,0},
 [109]={HOLD_EFFECT_NONE,0},
 [110]={HOLD_EFFECT_NONE,0},
 [111]={HOLD_EFFECT_NONE,0},
 [112]={HOLD_EFFECT_NONE,0},
 [113]={HOLD_EFFECT_NONE,0},
 [114]={HOLD_EFFECT_NONE,0},
 [115]={HOLD_EFFECT_NONE,0},
 [116]={HOLD_EFFECT_NONE,0},
 [117]={HOLD_EFFECT_NONE,0},
 [118]={HOLD_EFFECT_NONE,0},
 [119]={HOLD_EFFECT_NONE,0},
 [120]={HOLD_EFFECT_NONE,0},
 [121]={HOLD_EFFECT_NONE,0},
 [122]={HOLD_EFFECT_NONE,0},
 [123]={HOLD_EFFECT_NONE,0},
 [124]={HOLD_EFFECT_NONE,0},
 [125]={HOLD_EFFECT_NONE,0},
 [126]={HOLD_EFFECT_NONE,0},
 [127]={HOLD_EFFECT_NONE,0},
 [128]={HOLD_EFFECT_NONE,0},
 [129]={HOLD_EFFECT_NONE,0},
 [130]={HOLD_EFFECT_NONE,0},
 [131]={HOLD_EFFECT_NONE,0},
 [132]={HOLD_EFFECT_NONE,0},
 [133]={HOLD_EFFECT_CURE_PAR,0},
 [134]={HOLD_EFFECT_CURE_SLP,0},
 [135]={HOLD_EFFECT_CURE_PSN,0},
 [136]={HOLD_EFFECT_CURE_BRN,0},
 [137]={HOLD_EFFECT_CURE_FRZ,0},
 [138]={HOLD_EFFECT_RESTORE_PP,10},
 [139]={HOLD_EFFECT_RESTORE_HP,10},
 [140]={HOLD_EFFECT_CURE_CONFUSION,0},
 [141]={HOLD_EFFECT_CURE_STATUS,0},
 [142]={HOLD_EFFECT_RESTORE_HP,30},
 [143]={HOLD_EFFECT_CONFUSE_SPICY,8},
 [144]={HOLD_EFFECT_CONFUSE_DRY,8},
 [145]={HOLD_EFFECT_CONFUSE_SWEET,8},
 [146]={HOLD_EFFECT_CONFUSE_BITTER,8},
 [147]={HOLD_EFFECT_CONFUSE_SOUR,8},
 [148]={HOLD_EFFECT_NONE,0},
 [149]={HOLD_EFFECT_NONE,0},
 [150]={HOLD_EFFECT_NONE,0},
 [151]={HOLD_EFFECT_NONE,0},
 [152]={HOLD_EFFECT_NONE,0},
 [153]={HOLD_EFFECT_NONE,0},
 [154]={HOLD_EFFECT_NONE,0},
 [155]={HOLD_EFFECT_NONE,0},
 [156]={HOLD_EFFECT_NONE,0},
 [157]={HOLD_EFFECT_NONE,0},
 [158]={HOLD_EFFECT_NONE,0},
 [159]={HOLD_EFFECT_NONE,0},
 [160]={HOLD_EFFECT_NONE,0},
 [161]={HOLD_EFFECT_NONE,0},
 [162]={HOLD_EFFECT_NONE,0},
 [163]={HOLD_EFFECT_NONE,0},
 [164]={HOLD_EFFECT_NONE,0},
 [165]={HOLD_EFFECT_NONE,0},
 [166]={HOLD_EFFECT_NONE,0},
 [167]={HOLD_EFFECT_NONE,0},
 [168]={HOLD_EFFECT_ATTACK_UP,4},
 [169]={HOLD_EFFECT_DEFENSE_UP,4},
 [170]={HOLD_EFFECT_SPEED_UP,4},
 [171]={HOLD_EFFECT_SP_ATTACK_UP,4},
 [172]={HOLD_EFFECT_SP_DEFENSE_UP,4},
 [173]={HOLD_EFFECT_CRITICAL_UP,4},
 [174]={HOLD_EFFECT_RANDOM_STAT_UP,4},
 [175]={HOLD_EFFECT_NONE,0},
 [176]={HOLD_EFFECT_NONE,0},
 [177]={HOLD_EFFECT_NONE,0},
 [178]={HOLD_EFFECT_NONE,0},
 [179]={HOLD_EFFECT_EVASION_UP,10},
 [180]={HOLD_EFFECT_RESTORE_STATS,0},
 [181]={HOLD_EFFECT_MACHO_BRACE,0},
 [182]={HOLD_EFFECT_EXP_SHARE,0},
 [183]={HOLD_EFFECT_QUICK_CLAW,20},
 [184]={HOLD_EFFECT_FRIENDSHIP_UP,0},
 [185]={HOLD_EFFECT_CURE_ATTRACT,0},
 [186]={HOLD_EFFECT_CHOICE_BAND,0},
 [187]={HOLD_EFFECT_FLINCH,10},
 [188]={HOLD_EFFECT_BUG_POWER,10},
 [189]={HOLD_EFFECT_DOUBLE_PRIZE,10},
 [190]={HOLD_EFFECT_REPEL,0},
 [191]={HOLD_EFFECT_SOUL_DEW,0},
 [192]={HOLD_EFFECT_DEEP_SEA_TOOTH,0},
 [193]={HOLD_EFFECT_DEEP_SEA_SCALE,0},
 [194]={HOLD_EFFECT_CAN_ALWAYS_RUN,0},
 [195]={HOLD_EFFECT_PREVENT_EVOLVE,0},
 [196]={HOLD_EFFECT_FOCUS_BAND,10},
 [197]={HOLD_EFFECT_LUCKY_EGG,0},
 [198]={HOLD_EFFECT_SCOPE_LENS,0},
 [199]={HOLD_EFFECT_STEEL_POWER,10},
 [200]={HOLD_EFFECT_LEFTOVERS,10},
 [201]={HOLD_EFFECT_DRAGON_SCALE,10},
 [202]={HOLD_EFFECT_LIGHT_BALL,0},
 [203]={HOLD_EFFECT_GROUND_POWER,10},
 [204]={HOLD_EFFECT_ROCK_POWER,10},
 [205]={HOLD_EFFECT_GRASS_POWER,10},
 [206]={HOLD_EFFECT_DARK_POWER,10},
 [207]={HOLD_EFFECT_FIGHTING_POWER,10},
 [208]={HOLD_EFFECT_ELECTRIC_POWER,10},
 [209]={HOLD_EFFECT_WATER_POWER,10},
 [210]={HOLD_EFFECT_FLYING_POWER,10},
 [211]={HOLD_EFFECT_POISON_POWER,10},
 [212]={HOLD_EFFECT_ICE_POWER,10},
 [213]={HOLD_EFFECT_GHOST_POWER,10},
 [214]={HOLD_EFFECT_PSYCHIC_POWER,10},
 [215]={HOLD_EFFECT_FIRE_POWER,10},
 [216]={HOLD_EFFECT_DRAGON_POWER,10},
 [217]={HOLD_EFFECT_NORMAL_POWER,10},
 [218]={HOLD_EFFECT_UP_GRADE,0},
 [219]={HOLD_EFFECT_SHELL_BELL,8},
 [220]={HOLD_EFFECT_WATER_POWER,5},
 [221]={HOLD_EFFECT_EVASION_UP,5},
 [222]={HOLD_EFFECT_LUCKY_PUNCH,0},
 [223]={HOLD_EFFECT_METAL_POWDER,0},
 [224]={HOLD_EFFECT_THICK_CLUB,0},
 [225]={HOLD_EFFECT_STICK,0},
 [226]={HOLD_EFFECT_NONE,0},
 [227]={HOLD_EFFECT_NONE,0},
 [228]={HOLD_EFFECT_NONE,0},
 [229]={HOLD_EFFECT_NONE,0},
 [230]={HOLD_EFFECT_NONE,0},
 [231]={HOLD_EFFECT_NONE,0},
 [232]={HOLD_EFFECT_NONE,0},
 [233]={HOLD_EFFECT_NONE,0},
 [234]={HOLD_EFFECT_NONE,0},
 [235]={HOLD_EFFECT_NONE,0},
 [236]={HOLD_EFFECT_NONE,0},
 [237]={HOLD_EFFECT_NONE,0},
 [238]={HOLD_EFFECT_NONE,0},
 [239]={HOLD_EFFECT_NONE,0},
 [240]={HOLD_EFFECT_NONE,0},
 [241]={HOLD_EFFECT_NONE,0},
 [242]={HOLD_EFFECT_NONE,0},
 [243]={HOLD_EFFECT_NONE,0},
 [244]={HOLD_EFFECT_NONE,0},
 [245]={HOLD_EFFECT_NONE,0},
 [246]={HOLD_EFFECT_NONE,0},
 [247]={HOLD_EFFECT_NONE,0},
 [248]={HOLD_EFFECT_NONE,0},
 [249]={HOLD_EFFECT_NONE,0},
 [250]={HOLD_EFFECT_NONE,0},
 [251]={HOLD_EFFECT_NONE,0},
 [252]={HOLD_EFFECT_NONE,0},
 [253]={HOLD_EFFECT_NONE,0},
 [254]={HOLD_EFFECT_NONE,0},
 [255]={HOLD_EFFECT_NONE,0},
 [256]={HOLD_EFFECT_NONE,0},
 [257]={HOLD_EFFECT_NONE,0},
 [258]={HOLD_EFFECT_NONE,0},
 [259]={HOLD_EFFECT_NONE,0},
 [260]={HOLD_EFFECT_NONE,0},
 [261]={HOLD_EFFECT_NONE,0},
 [262]={HOLD_EFFECT_NONE,0},
 [263]={HOLD_EFFECT_NONE,0},
 [264]={HOLD_EFFECT_NONE,0},
 [265]={HOLD_EFFECT_NONE,0},
 [266]={HOLD_EFFECT_NONE,0},
 [267]={HOLD_EFFECT_NONE,0},
 [268]={HOLD_EFFECT_NONE,0},
 [269]={HOLD_EFFECT_NONE,0},
 [270]={HOLD_EFFECT_NONE,0},
 [271]={HOLD_EFFECT_NONE,0},
 [272]={HOLD_EFFECT_NONE,0},
 [273]={HOLD_EFFECT_NONE,0},
 [274]={HOLD_EFFECT_NONE,0},
 [275]={HOLD_EFFECT_NONE,0},
 [276]={HOLD_EFFECT_NONE,0},
 [277]={HOLD_EFFECT_NONE,0},
 [278]={HOLD_EFFECT_NONE,0},
 [279]={HOLD_EFFECT_NONE,0},
 [280]={HOLD_EFFECT_NONE,0},
 [281]={HOLD_EFFECT_NONE,0},
 [282]={HOLD_EFFECT_NONE,0},
 [283]={HOLD_EFFECT_NONE,0},
 [284]={HOLD_EFFECT_NONE,0},
 [285]={HOLD_EFFECT_NONE,0},
 [286]={HOLD_EFFECT_NONE,0},
 [287]={HOLD_EFFECT_NONE,0},
 [288]={HOLD_EFFECT_NONE,0},
 [289]={HOLD_EFFECT_NONE,0},
 [290]={HOLD_EFFECT_NONE,0},
 [291]={HOLD_EFFECT_NONE,0},
 [292]={HOLD_EFFECT_NONE,0},
 [293]={HOLD_EFFECT_NONE,0},
 [294]={HOLD_EFFECT_NONE,0},
 [295]={HOLD_EFFECT_NONE,0},
 [296]={HOLD_EFFECT_NONE,0},
 [297]={HOLD_EFFECT_NONE,0},
 [298]={HOLD_EFFECT_NONE,0},
 [299]={HOLD_EFFECT_NONE,0},
 [300]={HOLD_EFFECT_NONE,0},
 [301]={HOLD_EFFECT_NONE,0},
 [302]={HOLD_EFFECT_NONE,0},
 [303]={HOLD_EFFECT_NONE,0},
 [304]={HOLD_EFFECT_NONE,0},
 [305]={HOLD_EFFECT_NONE,0},
 [306]={HOLD_EFFECT_NONE,0},
 [307]={HOLD_EFFECT_NONE,0},
 [308]={HOLD_EFFECT_NONE,0},
 [309]={HOLD_EFFECT_NONE,0},
 [310]={HOLD_EFFECT_NONE,0},
 [311]={HOLD_EFFECT_NONE,0},
 [312]={HOLD_EFFECT_NONE,0},
 [313]={HOLD_EFFECT_NONE,0},
 [314]={HOLD_EFFECT_NONE,0},
 [315]={HOLD_EFFECT_NONE,0},
 [316]={HOLD_EFFECT_NONE,0},
 [317]={HOLD_EFFECT_NONE,0},
 [318]={HOLD_EFFECT_NONE,0},
 [319]={HOLD_EFFECT_NONE,0},
 [320]={HOLD_EFFECT_NONE,0},
 [321]={HOLD_EFFECT_NONE,0},
 [322]={HOLD_EFFECT_NONE,0},
 [323]={HOLD_EFFECT_NONE,0},
 [324]={HOLD_EFFECT_NONE,0},
 [325]={HOLD_EFFECT_NONE,0},
 [326]={HOLD_EFFECT_NONE,0},
 [327]={HOLD_EFFECT_NONE,0},
 [328]={HOLD_EFFECT_NONE,0},
 [329]={HOLD_EFFECT_NONE,0},
 [330]={HOLD_EFFECT_NONE,0},
 [331]={HOLD_EFFECT_NONE,0},
 [332]={HOLD_EFFECT_NONE,0},
 [333]={HOLD_EFFECT_NONE,0},
 [334]={HOLD_EFFECT_NONE,0},
 [335]={HOLD_EFFECT_NONE,0},
 [336]={HOLD_EFFECT_NONE,0},
 [337]={HOLD_EFFECT_NONE,0},
 [338]={HOLD_EFFECT_NONE,0},
 [339]={HOLD_EFFECT_NONE,0},
 [340]={HOLD_EFFECT_NONE,0},
 [341]={HOLD_EFFECT_NONE,0},
 [342]={HOLD_EFFECT_NONE,0},
 [343]={HOLD_EFFECT_NONE,0},
 [344]={HOLD_EFFECT_NONE,0},
 [345]={HOLD_EFFECT_NONE,0},
 [346]={HOLD_EFFECT_NONE,0},
 [347]={HOLD_EFFECT_NONE,0},
 [348]={HOLD_EFFECT_NONE,0},
 [349]={HOLD_EFFECT_NONE,0},
 [350]={HOLD_EFFECT_NONE,0},
 [351]={HOLD_EFFECT_NONE,0},
 [352]={HOLD_EFFECT_NONE,0},
 [353]={HOLD_EFFECT_NONE,0},
 [354]={HOLD_EFFECT_NONE,0},
 [355]={HOLD_EFFECT_NONE,0},
 [356]={HOLD_EFFECT_NONE,0},
 [357]={HOLD_EFFECT_NONE,0},
 [358]={HOLD_EFFECT_NONE,0},
 [359]={HOLD_EFFECT_NONE,0},
 [360]={HOLD_EFFECT_NONE,0},
 [361]={HOLD_EFFECT_NONE,0},
 [362]={HOLD_EFFECT_NONE,0},
 [363]={HOLD_EFFECT_NONE,0},
 [364]={HOLD_EFFECT_NONE,0},
 [365]={HOLD_EFFECT_NONE,0},
 [366]={HOLD_EFFECT_NONE,0},
 [367]={HOLD_EFFECT_NONE,0},
 [368]={HOLD_EFFECT_NONE,0},
 [369]={HOLD_EFFECT_NONE,0},
 [370]={HOLD_EFFECT_NONE,0},
 [371]={HOLD_EFFECT_NONE,0},
 [372]={HOLD_EFFECT_NONE,0},
 [373]={HOLD_EFFECT_NONE,0},
 [374]={HOLD_EFFECT_NONE,0},
};
u16 SanitizeItemId(u16 itemId)
{
    if (itemId >= ITEMS_COUNT)
        return ITEM_NONE;
    return itemId;
}
u8 ItemId_GetHoldEffect(u16 itemId)
{
    return gItems[SanitizeItemId(itemId)].holdEffect;
}
u8 ItemId_GetHoldEffectParam(u16 itemId)
{
    return gItems[SanitizeItemId(itemId)].holdEffectParam;
}
const u8 gStatStageRatios[MAX_STAT_STAGE + 1][2] =
{
    {10, 40}, // -6, MIN_STAT_STAGE
    {10, 35}, // -5
    {10, 30}, // -4
    {10, 25}, // -3
    {10, 20}, // -2
    {10, 15}, // -1
    {10, 10}, //  0, DEFAULT_STAT_STAGE
    {15, 10}, // +1
    {20, 10}, // +2
    {25, 10}, // +3
    {30, 10}, // +4
    {35, 10}, // +5
    {40, 10}, // +6, MAX_STAT_STAGE
};
static const u8 sHoldEffectToType[][2] = 
{
    {HOLD_EFFECT_BUG_POWER, TYPE_BUG},
    {HOLD_EFFECT_STEEL_POWER, TYPE_STEEL},
    {HOLD_EFFECT_GROUND_POWER, TYPE_GROUND},
    {HOLD_EFFECT_ROCK_POWER, TYPE_ROCK},
    {HOLD_EFFECT_GRASS_POWER, TYPE_GRASS},
    {HOLD_EFFECT_DARK_POWER, TYPE_DARK},
    {HOLD_EFFECT_FIGHTING_POWER, TYPE_FIGHTING},
    {HOLD_EFFECT_ELECTRIC_POWER, TYPE_ELECTRIC},
    {HOLD_EFFECT_WATER_POWER, TYPE_WATER},
    {HOLD_EFFECT_FLYING_POWER, TYPE_FLYING},
    {HOLD_EFFECT_POISON_POWER, TYPE_POISON},
    {HOLD_EFFECT_ICE_POWER, TYPE_ICE},
    {HOLD_EFFECT_GHOST_POWER, TYPE_GHOST},
    {HOLD_EFFECT_PSYCHIC_POWER, TYPE_PSYCHIC},
    {HOLD_EFFECT_FIRE_POWER, TYPE_FIRE},
    {HOLD_EFFECT_DRAGON_POWER, TYPE_DRAGON},
    {HOLD_EFFECT_NORMAL_POWER, TYPE_NORMAL},
};
const u8 gTypeEffectiveness[336] =
{
    TYPE_NORMAL, TYPE_ROCK, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_NORMAL, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIRE, TYPE_FIRE, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIRE, TYPE_WATER, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIRE, TYPE_GRASS, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIRE, TYPE_ICE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIRE, TYPE_BUG, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIRE, TYPE_ROCK, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIRE, TYPE_DRAGON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIRE, TYPE_STEEL, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_WATER, TYPE_FIRE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_WATER, TYPE_WATER, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_WATER, TYPE_GRASS, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_WATER, TYPE_GROUND, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_WATER, TYPE_ROCK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_WATER, TYPE_DRAGON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ELECTRIC, TYPE_WATER, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ELECTRIC, TYPE_ELECTRIC, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ELECTRIC, TYPE_GRASS, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ELECTRIC, TYPE_GROUND, TYPE_MUL_NO_EFFECT,
    TYPE_ELECTRIC, TYPE_FLYING, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ELECTRIC, TYPE_DRAGON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_FIRE, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_WATER, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GRASS, TYPE_GRASS, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_POISON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_GROUND, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GRASS, TYPE_FLYING, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_BUG, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_ROCK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GRASS, TYPE_DRAGON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GRASS, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ICE, TYPE_WATER, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ICE, TYPE_GRASS, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ICE, TYPE_ICE, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ICE, TYPE_GROUND, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ICE, TYPE_FLYING, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ICE, TYPE_DRAGON, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ICE, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ICE, TYPE_FIRE, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIGHTING, TYPE_NORMAL, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIGHTING, TYPE_ICE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIGHTING, TYPE_POISON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIGHTING, TYPE_FLYING, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIGHTING, TYPE_PSYCHIC, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIGHTING, TYPE_BUG, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FIGHTING, TYPE_ROCK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIGHTING, TYPE_DARK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FIGHTING, TYPE_STEEL, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_POISON, TYPE_GRASS, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_POISON, TYPE_POISON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_POISON, TYPE_GROUND, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_POISON, TYPE_ROCK, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_POISON, TYPE_GHOST, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_POISON, TYPE_STEEL, TYPE_MUL_NO_EFFECT,
    TYPE_GROUND, TYPE_FIRE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GROUND, TYPE_ELECTRIC, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GROUND, TYPE_GRASS, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GROUND, TYPE_POISON, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GROUND, TYPE_FLYING, TYPE_MUL_NO_EFFECT,
    TYPE_GROUND, TYPE_BUG, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GROUND, TYPE_ROCK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GROUND, TYPE_STEEL, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FLYING, TYPE_ELECTRIC, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FLYING, TYPE_GRASS, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FLYING, TYPE_FIGHTING, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FLYING, TYPE_BUG, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_FLYING, TYPE_ROCK, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FLYING, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_PSYCHIC, TYPE_FIGHTING, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_PSYCHIC, TYPE_POISON, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_PSYCHIC, TYPE_PSYCHIC, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_PSYCHIC, TYPE_DARK, TYPE_MUL_NO_EFFECT,
    TYPE_PSYCHIC, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_BUG, TYPE_FIRE, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_BUG, TYPE_GRASS, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_BUG, TYPE_FIGHTING, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_BUG, TYPE_POISON, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_BUG, TYPE_FLYING, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_BUG, TYPE_PSYCHIC, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_BUG, TYPE_GHOST, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_BUG, TYPE_DARK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_BUG, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ROCK, TYPE_FIRE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ROCK, TYPE_ICE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ROCK, TYPE_FIGHTING, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ROCK, TYPE_GROUND, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_ROCK, TYPE_FLYING, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ROCK, TYPE_BUG, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_ROCK, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GHOST, TYPE_NORMAL, TYPE_MUL_NO_EFFECT,
    TYPE_GHOST, TYPE_PSYCHIC, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_GHOST, TYPE_DARK, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GHOST, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_GHOST, TYPE_GHOST, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_DRAGON, TYPE_DRAGON, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_DRAGON, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_DARK, TYPE_FIGHTING, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_DARK, TYPE_PSYCHIC, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_DARK, TYPE_GHOST, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_DARK, TYPE_DARK, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_DARK, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_STEEL, TYPE_FIRE, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_STEEL, TYPE_WATER, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_STEEL, TYPE_ELECTRIC, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_STEEL, TYPE_ICE, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_STEEL, TYPE_ROCK, TYPE_MUL_SUPER_EFFECTIVE,
    TYPE_STEEL, TYPE_STEEL, TYPE_MUL_NOT_EFFECTIVE,
    TYPE_FORESIGHT, TYPE_FORESIGHT, TYPE_MUL_NO_EFFECT,
    TYPE_NORMAL, TYPE_GHOST, TYPE_MUL_NO_EFFECT,
    TYPE_FIGHTING, TYPE_GHOST, TYPE_MUL_NO_EFFECT,
    TYPE_ENDTABLE, TYPE_ENDTABLE, TYPE_MUL_NO_EFFECT
};
static const struct {u8 power,type,effect,target;}gBattleMoves[MOVES_COUNT]={
[MOVE_NONE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_POUND]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_KARATE_CHOP]={.power=50,.type=TYPE_FIGHTING,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_SELECTED},
[MOVE_DOUBLE_SLAP]={.power=15,.type=TYPE_NORMAL,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_COMET_PUNCH]={.power=18,.type=TYPE_NORMAL,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MEGA_PUNCH]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_PAY_DAY]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_PAY_DAY,.target=MOVE_TARGET_SELECTED},
[MOVE_FIRE_PUNCH]={.power=75,.type=TYPE_FIRE,.effect=EFFECT_BURN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_ICE_PUNCH]={.power=75,.type=TYPE_ICE,.effect=EFFECT_FREEZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_THUNDER_PUNCH]={.power=75,.type=TYPE_ELECTRIC,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SCRATCH]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_VICE_GRIP]={.power=55,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_GUILLOTINE]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_OHKO,.target=MOVE_TARGET_SELECTED},
[MOVE_RAZOR_WIND]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_RAZOR_WIND,.target=MOVE_TARGET_BOTH},
[MOVE_SWORDS_DANCE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ATTACK_UP_2,.target=MOVE_TARGET_USER},
[MOVE_CUT]={.power=50,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_GUST]={.power=40,.type=TYPE_FLYING,.effect=EFFECT_GUST,.target=MOVE_TARGET_SELECTED},
[MOVE_WING_ATTACK]={.power=60,.type=TYPE_FLYING,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WHIRLWIND]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ROAR,.target=MOVE_TARGET_SELECTED},
[MOVE_FLY]={.power=70,.type=TYPE_FLYING,.effect=EFFECT_SEMI_INVULNERABLE,.target=MOVE_TARGET_SELECTED},
[MOVE_BIND]={.power=15,.type=TYPE_NORMAL,.effect=EFFECT_TRAP,.target=MOVE_TARGET_SELECTED},
[MOVE_SLAM]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_VINE_WHIP]={.power=35,.type=TYPE_GRASS,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_STOMP]={.power=65,.type=TYPE_NORMAL,.effect=EFFECT_FLINCH_MINIMIZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_DOUBLE_KICK]={.power=30,.type=TYPE_FIGHTING,.effect=EFFECT_DOUBLE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MEGA_KICK]={.power=120,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_JUMP_KICK]={.power=70,.type=TYPE_FIGHTING,.effect=EFFECT_RECOIL_IF_MISS,.target=MOVE_TARGET_SELECTED},
[MOVE_ROLLING_KICK]={.power=60,.type=TYPE_FIGHTING,.effect=EFFECT_FLINCH_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SAND_ATTACK]={.power=0,.type=TYPE_GROUND,.effect=EFFECT_ACCURACY_DOWN,.target=MOVE_TARGET_SELECTED},
[MOVE_HEADBUTT]={.power=70,.type=TYPE_NORMAL,.effect=EFFECT_FLINCH_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_HORN_ATTACK]={.power=65,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FURY_ATTACK]={.power=15,.type=TYPE_NORMAL,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_HORN_DRILL]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_OHKO,.target=MOVE_TARGET_SELECTED},
[MOVE_TACKLE]={.power=35,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BODY_SLAM]={.power=85,.type=TYPE_NORMAL,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WRAP]={.power=15,.type=TYPE_NORMAL,.effect=EFFECT_TRAP,.target=MOVE_TARGET_SELECTED},
[MOVE_TAKE_DOWN]={.power=90,.type=TYPE_NORMAL,.effect=EFFECT_RECOIL,.target=MOVE_TARGET_SELECTED},
[MOVE_THRASH]={.power=90,.type=TYPE_NORMAL,.effect=EFFECT_RAMPAGE,.target=MOVE_TARGET_RANDOM},
[MOVE_DOUBLE_EDGE]={.power=120,.type=TYPE_NORMAL,.effect=EFFECT_DOUBLE_EDGE,.target=MOVE_TARGET_SELECTED},
[MOVE_TAIL_WHIP]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_DEFENSE_DOWN,.target=MOVE_TARGET_BOTH},
[MOVE_POISON_STING]={.power=15,.type=TYPE_POISON,.effect=EFFECT_POISON_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_TWINEEDLE]={.power=25,.type=TYPE_BUG,.effect=EFFECT_TWINEEDLE,.target=MOVE_TARGET_SELECTED},
[MOVE_PIN_MISSILE]={.power=14,.type=TYPE_BUG,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_LEER]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_DEFENSE_DOWN,.target=MOVE_TARGET_BOTH},
[MOVE_BITE]={.power=60,.type=TYPE_DARK,.effect=EFFECT_FLINCH_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_GROWL]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ATTACK_DOWN,.target=MOVE_TARGET_BOTH},
[MOVE_ROAR]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ROAR,.target=MOVE_TARGET_SELECTED},
[MOVE_SING]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SLEEP,.target=MOVE_TARGET_SELECTED},
[MOVE_SUPERSONIC]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_CONFUSE,.target=MOVE_TARGET_SELECTED},
[MOVE_SONIC_BOOM]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_SONICBOOM,.target=MOVE_TARGET_SELECTED},
[MOVE_DISABLE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_DISABLE,.target=MOVE_TARGET_SELECTED},
[MOVE_ACID]={.power=40,.type=TYPE_POISON,.effect=EFFECT_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_EMBER]={.power=40,.type=TYPE_FIRE,.effect=EFFECT_BURN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FLAMETHROWER]={.power=95,.type=TYPE_FIRE,.effect=EFFECT_BURN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MIST]={.power=0,.type=TYPE_ICE,.effect=EFFECT_MIST,.target=MOVE_TARGET_USER},
[MOVE_WATER_GUN]={.power=40,.type=TYPE_WATER,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_HYDRO_PUMP]={.power=120,.type=TYPE_WATER,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SURF]={.power=95,.type=TYPE_WATER,.effect=EFFECT_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_ICE_BEAM]={.power=95,.type=TYPE_ICE,.effect=EFFECT_FREEZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BLIZZARD]={.power=120,.type=TYPE_ICE,.effect=EFFECT_FREEZE_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_PSYBEAM]={.power=65,.type=TYPE_PSYCHIC,.effect=EFFECT_CONFUSE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BUBBLE_BEAM]={.power=65,.type=TYPE_WATER,.effect=EFFECT_SPEED_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_AURORA_BEAM]={.power=65,.type=TYPE_ICE,.effect=EFFECT_ATTACK_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_HYPER_BEAM]={.power=150,.type=TYPE_NORMAL,.effect=EFFECT_RECHARGE,.target=MOVE_TARGET_SELECTED},
[MOVE_PECK]={.power=35,.type=TYPE_FLYING,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_DRILL_PECK]={.power=80,.type=TYPE_FLYING,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SUBMISSION]={.power=80,.type=TYPE_FIGHTING,.effect=EFFECT_RECOIL,.target=MOVE_TARGET_SELECTED},
[MOVE_LOW_KICK]={.power=1,.type=TYPE_FIGHTING,.effect=EFFECT_LOW_KICK,.target=MOVE_TARGET_SELECTED},
[MOVE_COUNTER]={.power=1,.type=TYPE_FIGHTING,.effect=EFFECT_COUNTER,.target=MOVE_TARGET_DEPENDS},
[MOVE_SEISMIC_TOSS]={.power=1,.type=TYPE_FIGHTING,.effect=EFFECT_LEVEL_DAMAGE,.target=MOVE_TARGET_SELECTED},
[MOVE_STRENGTH]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_ABSORB]={.power=20,.type=TYPE_GRASS,.effect=EFFECT_ABSORB,.target=MOVE_TARGET_SELECTED},
[MOVE_MEGA_DRAIN]={.power=40,.type=TYPE_GRASS,.effect=EFFECT_ABSORB,.target=MOVE_TARGET_SELECTED},
[MOVE_LEECH_SEED]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_LEECH_SEED,.target=MOVE_TARGET_SELECTED},
[MOVE_GROWTH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SPECIAL_ATTACK_UP,.target=MOVE_TARGET_USER},
[MOVE_RAZOR_LEAF]={.power=55,.type=TYPE_GRASS,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_BOTH},
[MOVE_SOLAR_BEAM]={.power=120,.type=TYPE_GRASS,.effect=EFFECT_SOLAR_BEAM,.target=MOVE_TARGET_SELECTED},
[MOVE_POISON_POWDER]={.power=0,.type=TYPE_POISON,.effect=EFFECT_POISON,.target=MOVE_TARGET_SELECTED},
[MOVE_STUN_SPORE]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_PARALYZE,.target=MOVE_TARGET_SELECTED},
[MOVE_SLEEP_POWDER]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_SLEEP,.target=MOVE_TARGET_SELECTED},
[MOVE_PETAL_DANCE]={.power=70,.type=TYPE_GRASS,.effect=EFFECT_RAMPAGE,.target=MOVE_TARGET_RANDOM},
[MOVE_STRING_SHOT]={.power=0,.type=TYPE_BUG,.effect=EFFECT_SPEED_DOWN,.target=MOVE_TARGET_BOTH},
[MOVE_DRAGON_RAGE]={.power=1,.type=TYPE_DRAGON,.effect=EFFECT_DRAGON_RAGE,.target=MOVE_TARGET_SELECTED},
[MOVE_FIRE_SPIN]={.power=15,.type=TYPE_FIRE,.effect=EFFECT_TRAP,.target=MOVE_TARGET_SELECTED},
[MOVE_THUNDER_SHOCK]={.power=40,.type=TYPE_ELECTRIC,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_THUNDERBOLT]={.power=95,.type=TYPE_ELECTRIC,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_THUNDER_WAVE]={.power=0,.type=TYPE_ELECTRIC,.effect=EFFECT_PARALYZE,.target=MOVE_TARGET_SELECTED},
[MOVE_THUNDER]={.power=120,.type=TYPE_ELECTRIC,.effect=EFFECT_THUNDER,.target=MOVE_TARGET_SELECTED},
[MOVE_ROCK_THROW]={.power=50,.type=TYPE_ROCK,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_EARTHQUAKE]={.power=100,.type=TYPE_GROUND,.effect=EFFECT_EARTHQUAKE,.target=MOVE_TARGET_FOES_AND_ALLY},
[MOVE_FISSURE]={.power=1,.type=TYPE_GROUND,.effect=EFFECT_OHKO,.target=MOVE_TARGET_SELECTED},
[MOVE_DIG]={.power=60,.type=TYPE_GROUND,.effect=EFFECT_SEMI_INVULNERABLE,.target=MOVE_TARGET_SELECTED},
[MOVE_TOXIC]={.power=0,.type=TYPE_POISON,.effect=EFFECT_TOXIC,.target=MOVE_TARGET_SELECTED},
[MOVE_CONFUSION]={.power=50,.type=TYPE_PSYCHIC,.effect=EFFECT_CONFUSE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_PSYCHIC]={.power=90,.type=TYPE_PSYCHIC,.effect=EFFECT_SPECIAL_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_HYPNOSIS]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_SLEEP,.target=MOVE_TARGET_SELECTED},
[MOVE_MEDITATE]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_ATTACK_UP,.target=MOVE_TARGET_USER},
[MOVE_AGILITY]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_SPEED_UP_2,.target=MOVE_TARGET_USER},
[MOVE_QUICK_ATTACK]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_QUICK_ATTACK,.target=MOVE_TARGET_SELECTED},
[MOVE_RAGE]={.power=20,.type=TYPE_NORMAL,.effect=EFFECT_RAGE,.target=MOVE_TARGET_SELECTED},
[MOVE_TELEPORT]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_TELEPORT,.target=MOVE_TARGET_USER},
[MOVE_NIGHT_SHADE]={.power=1,.type=TYPE_GHOST,.effect=EFFECT_LEVEL_DAMAGE,.target=MOVE_TARGET_SELECTED},
[MOVE_MIMIC]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_MIMIC,.target=MOVE_TARGET_SELECTED},
[MOVE_SCREECH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_DEFENSE_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_DOUBLE_TEAM]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_EVASION_UP,.target=MOVE_TARGET_USER},
[MOVE_RECOVER]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_RESTORE_HP,.target=MOVE_TARGET_USER},
[MOVE_HARDEN]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_DEFENSE_UP,.target=MOVE_TARGET_USER},
[MOVE_MINIMIZE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_MINIMIZE,.target=MOVE_TARGET_USER},
[MOVE_SMOKESCREEN]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ACCURACY_DOWN,.target=MOVE_TARGET_SELECTED},
[MOVE_CONFUSE_RAY]={.power=0,.type=TYPE_GHOST,.effect=EFFECT_CONFUSE,.target=MOVE_TARGET_SELECTED},
[MOVE_WITHDRAW]={.power=0,.type=TYPE_WATER,.effect=EFFECT_DEFENSE_UP,.target=MOVE_TARGET_USER},
[MOVE_DEFENSE_CURL]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_DEFENSE_CURL,.target=MOVE_TARGET_USER},
[MOVE_BARRIER]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_DEFENSE_UP_2,.target=MOVE_TARGET_USER},
[MOVE_LIGHT_SCREEN]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_LIGHT_SCREEN,.target=MOVE_TARGET_USER},
[MOVE_HAZE]={.power=0,.type=TYPE_ICE,.effect=EFFECT_HAZE,.target=MOVE_TARGET_USER},
[MOVE_REFLECT]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_REFLECT,.target=MOVE_TARGET_USER},
[MOVE_FOCUS_ENERGY]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_FOCUS_ENERGY,.target=MOVE_TARGET_USER},
[MOVE_BIDE]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_BIDE,.target=MOVE_TARGET_USER},
[MOVE_METRONOME]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_METRONOME,.target=MOVE_TARGET_DEPENDS},
[MOVE_MIRROR_MOVE]={.power=0,.type=TYPE_FLYING,.effect=EFFECT_MIRROR_MOVE,.target=MOVE_TARGET_DEPENDS},
[MOVE_SELF_DESTRUCT]={.power=200,.type=TYPE_NORMAL,.effect=EFFECT_EXPLOSION,.target=MOVE_TARGET_FOES_AND_ALLY},
[MOVE_EGG_BOMB]={.power=100,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_LICK]={.power=20,.type=TYPE_GHOST,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SMOG]={.power=20,.type=TYPE_POISON,.effect=EFFECT_POISON_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SLUDGE]={.power=65,.type=TYPE_POISON,.effect=EFFECT_POISON_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BONE_CLUB]={.power=65,.type=TYPE_GROUND,.effect=EFFECT_FLINCH_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FIRE_BLAST]={.power=120,.type=TYPE_FIRE,.effect=EFFECT_BURN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WATERFALL]={.power=80,.type=TYPE_WATER,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_CLAMP]={.power=35,.type=TYPE_WATER,.effect=EFFECT_TRAP,.target=MOVE_TARGET_SELECTED},
[MOVE_SWIFT]={.power=60,.type=TYPE_NORMAL,.effect=EFFECT_ALWAYS_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_SKULL_BASH]={.power=100,.type=TYPE_NORMAL,.effect=EFFECT_SKULL_BASH,.target=MOVE_TARGET_SELECTED},
[MOVE_SPIKE_CANNON]={.power=20,.type=TYPE_NORMAL,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_CONSTRICT]={.power=10,.type=TYPE_NORMAL,.effect=EFFECT_SPEED_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_AMNESIA]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_SPECIAL_DEFENSE_UP_2,.target=MOVE_TARGET_USER},
[MOVE_KINESIS]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_ACCURACY_DOWN,.target=MOVE_TARGET_SELECTED},
[MOVE_SOFT_BOILED]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SOFTBOILED,.target=MOVE_TARGET_USER},
[MOVE_HI_JUMP_KICK]={.power=85,.type=TYPE_FIGHTING,.effect=EFFECT_RECOIL_IF_MISS,.target=MOVE_TARGET_SELECTED},
[MOVE_GLARE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_PARALYZE,.target=MOVE_TARGET_SELECTED},
[MOVE_DREAM_EATER]={.power=100,.type=TYPE_PSYCHIC,.effect=EFFECT_DREAM_EATER,.target=MOVE_TARGET_SELECTED},
[MOVE_POISON_GAS]={.power=0,.type=TYPE_POISON,.effect=EFFECT_POISON,.target=MOVE_TARGET_SELECTED},
[MOVE_BARRAGE]={.power=15,.type=TYPE_NORMAL,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_LEECH_LIFE]={.power=20,.type=TYPE_BUG,.effect=EFFECT_ABSORB,.target=MOVE_TARGET_SELECTED},
[MOVE_LOVELY_KISS]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SLEEP,.target=MOVE_TARGET_SELECTED},
[MOVE_SKY_ATTACK]={.power=140,.type=TYPE_FLYING,.effect=EFFECT_SKY_ATTACK,.target=MOVE_TARGET_SELECTED},
[MOVE_TRANSFORM]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_TRANSFORM,.target=MOVE_TARGET_SELECTED},
[MOVE_BUBBLE]={.power=20,.type=TYPE_WATER,.effect=EFFECT_SPEED_DOWN_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_DIZZY_PUNCH]={.power=70,.type=TYPE_NORMAL,.effect=EFFECT_CONFUSE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SPORE]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_SLEEP,.target=MOVE_TARGET_SELECTED},
[MOVE_FLASH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ACCURACY_DOWN,.target=MOVE_TARGET_SELECTED},
[MOVE_PSYWAVE]={.power=1,.type=TYPE_PSYCHIC,.effect=EFFECT_PSYWAVE,.target=MOVE_TARGET_SELECTED},
[MOVE_SPLASH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SPLASH,.target=MOVE_TARGET_USER},
[MOVE_ACID_ARMOR]={.power=0,.type=TYPE_POISON,.effect=EFFECT_DEFENSE_UP_2,.target=MOVE_TARGET_USER},
[MOVE_CRABHAMMER]={.power=90,.type=TYPE_WATER,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_SELECTED},
[MOVE_EXPLOSION]={.power=250,.type=TYPE_NORMAL,.effect=EFFECT_EXPLOSION,.target=MOVE_TARGET_FOES_AND_ALLY},
[MOVE_FURY_SWIPES]={.power=18,.type=TYPE_NORMAL,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BONEMERANG]={.power=50,.type=TYPE_GROUND,.effect=EFFECT_DOUBLE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_REST]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_REST,.target=MOVE_TARGET_USER},
[MOVE_ROCK_SLIDE]={.power=75,.type=TYPE_ROCK,.effect=EFFECT_FLINCH_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_HYPER_FANG]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_FLINCH_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SHARPEN]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ATTACK_UP,.target=MOVE_TARGET_USER},
[MOVE_CONVERSION]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_CONVERSION,.target=MOVE_TARGET_USER},
[MOVE_TRI_ATTACK]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_TRI_ATTACK,.target=MOVE_TARGET_SELECTED},
[MOVE_SUPER_FANG]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_SUPER_FANG,.target=MOVE_TARGET_SELECTED},
[MOVE_SLASH]={.power=70,.type=TYPE_NORMAL,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_SELECTED},
[MOVE_SUBSTITUTE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SUBSTITUTE,.target=MOVE_TARGET_USER},
[MOVE_STRUGGLE]={.power=50,.type=TYPE_NORMAL,.effect=EFFECT_RECOIL,.target=MOVE_TARGET_SELECTED},
[MOVE_SKETCH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SKETCH,.target=MOVE_TARGET_SELECTED},
[MOVE_TRIPLE_KICK]={.power=10,.type=TYPE_FIGHTING,.effect=EFFECT_TRIPLE_KICK,.target=MOVE_TARGET_SELECTED},
[MOVE_THIEF]={.power=40,.type=TYPE_DARK,.effect=EFFECT_THIEF,.target=MOVE_TARGET_SELECTED},
[MOVE_SPIDER_WEB]={.power=0,.type=TYPE_BUG,.effect=EFFECT_MEAN_LOOK,.target=MOVE_TARGET_SELECTED},
[MOVE_MIND_READER]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_LOCK_ON,.target=MOVE_TARGET_SELECTED},
[MOVE_NIGHTMARE]={.power=0,.type=TYPE_GHOST,.effect=EFFECT_NIGHTMARE,.target=MOVE_TARGET_SELECTED},
[MOVE_FLAME_WHEEL]={.power=60,.type=TYPE_FIRE,.effect=EFFECT_THAW_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SNORE]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_SNORE,.target=MOVE_TARGET_SELECTED},
[MOVE_CURSE]={.power=0,.type=TYPE_MYSTERY,.effect=EFFECT_CURSE,.target=MOVE_TARGET_SELECTED},
[MOVE_FLAIL]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_FLAIL,.target=MOVE_TARGET_SELECTED},
[MOVE_CONVERSION_2]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_CONVERSION_2,.target=MOVE_TARGET_USER},
[MOVE_AEROBLAST]={.power=100,.type=TYPE_FLYING,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_SELECTED},
[MOVE_COTTON_SPORE]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_SPEED_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_REVERSAL]={.power=1,.type=TYPE_FIGHTING,.effect=EFFECT_FLAIL,.target=MOVE_TARGET_SELECTED},
[MOVE_SPITE]={.power=0,.type=TYPE_GHOST,.effect=EFFECT_SPITE,.target=MOVE_TARGET_SELECTED},
[MOVE_POWDER_SNOW]={.power=40,.type=TYPE_ICE,.effect=EFFECT_FREEZE_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_PROTECT]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_PROTECT,.target=MOVE_TARGET_USER},
[MOVE_MACH_PUNCH]={.power=40,.type=TYPE_FIGHTING,.effect=EFFECT_QUICK_ATTACK,.target=MOVE_TARGET_SELECTED},
[MOVE_SCARY_FACE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SPEED_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_FAINT_ATTACK]={.power=60,.type=TYPE_DARK,.effect=EFFECT_ALWAYS_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SWEET_KISS]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_CONFUSE,.target=MOVE_TARGET_SELECTED},
[MOVE_BELLY_DRUM]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_BELLY_DRUM,.target=MOVE_TARGET_USER},
[MOVE_SLUDGE_BOMB]={.power=90,.type=TYPE_POISON,.effect=EFFECT_POISON_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MUD_SLAP]={.power=20,.type=TYPE_GROUND,.effect=EFFECT_ACCURACY_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_OCTAZOOKA]={.power=65,.type=TYPE_WATER,.effect=EFFECT_ACCURACY_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SPIKES]={.power=0,.type=TYPE_GROUND,.effect=EFFECT_SPIKES,.target=MOVE_TARGET_OPPONENTS_FIELD},
[MOVE_ZAP_CANNON]={.power=100,.type=TYPE_ELECTRIC,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FORESIGHT]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_FORESIGHT,.target=MOVE_TARGET_SELECTED},
[MOVE_DESTINY_BOND]={.power=0,.type=TYPE_GHOST,.effect=EFFECT_DESTINY_BOND,.target=MOVE_TARGET_USER},
[MOVE_PERISH_SONG]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_PERISH_SONG,.target=MOVE_TARGET_USER},
[MOVE_ICY_WIND]={.power=55,.type=TYPE_ICE,.effect=EFFECT_SPEED_DOWN_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_DETECT]={.power=0,.type=TYPE_FIGHTING,.effect=EFFECT_PROTECT,.target=MOVE_TARGET_USER},
[MOVE_BONE_RUSH]={.power=25,.type=TYPE_GROUND,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_LOCK_ON]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_LOCK_ON,.target=MOVE_TARGET_SELECTED},
[MOVE_OUTRAGE]={.power=90,.type=TYPE_DRAGON,.effect=EFFECT_RAMPAGE,.target=MOVE_TARGET_RANDOM},
[MOVE_SANDSTORM]={.power=0,.type=TYPE_ROCK,.effect=EFFECT_SANDSTORM,.target=MOVE_TARGET_USER},
[MOVE_GIGA_DRAIN]={.power=60,.type=TYPE_GRASS,.effect=EFFECT_ABSORB,.target=MOVE_TARGET_SELECTED},
[MOVE_ENDURE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ENDURE,.target=MOVE_TARGET_USER},
[MOVE_CHARM]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ATTACK_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_ROLLOUT]={.power=30,.type=TYPE_ROCK,.effect=EFFECT_ROLLOUT,.target=MOVE_TARGET_SELECTED},
[MOVE_FALSE_SWIPE]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_FALSE_SWIPE,.target=MOVE_TARGET_SELECTED},
[MOVE_SWAGGER]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SWAGGER,.target=MOVE_TARGET_SELECTED},
[MOVE_MILK_DRINK]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SOFTBOILED,.target=MOVE_TARGET_USER},
[MOVE_SPARK]={.power=65,.type=TYPE_ELECTRIC,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FURY_CUTTER]={.power=10,.type=TYPE_BUG,.effect=EFFECT_FURY_CUTTER,.target=MOVE_TARGET_SELECTED},
[MOVE_STEEL_WING]={.power=70,.type=TYPE_STEEL,.effect=EFFECT_DEFENSE_UP_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MEAN_LOOK]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_MEAN_LOOK,.target=MOVE_TARGET_SELECTED},
[MOVE_ATTRACT]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ATTRACT,.target=MOVE_TARGET_SELECTED},
[MOVE_SLEEP_TALK]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SLEEP_TALK,.target=MOVE_TARGET_DEPENDS},
[MOVE_HEAL_BELL]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_HEAL_BELL,.target=MOVE_TARGET_USER},
[MOVE_RETURN]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_RETURN,.target=MOVE_TARGET_SELECTED},
[MOVE_PRESENT]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_PRESENT,.target=MOVE_TARGET_SELECTED},
[MOVE_FRUSTRATION]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_FRUSTRATION,.target=MOVE_TARGET_SELECTED},
[MOVE_SAFEGUARD]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SAFEGUARD,.target=MOVE_TARGET_USER},
[MOVE_PAIN_SPLIT]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_PAIN_SPLIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SACRED_FIRE]={.power=100,.type=TYPE_FIRE,.effect=EFFECT_THAW_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MAGNITUDE]={.power=1,.type=TYPE_GROUND,.effect=EFFECT_MAGNITUDE,.target=MOVE_TARGET_FOES_AND_ALLY},
[MOVE_DYNAMIC_PUNCH]={.power=100,.type=TYPE_FIGHTING,.effect=EFFECT_CONFUSE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MEGAHORN]={.power=120,.type=TYPE_BUG,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_DRAGON_BREATH]={.power=60,.type=TYPE_DRAGON,.effect=EFFECT_PARALYZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BATON_PASS]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_BATON_PASS,.target=MOVE_TARGET_USER},
[MOVE_ENCORE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ENCORE,.target=MOVE_TARGET_SELECTED},
[MOVE_PURSUIT]={.power=40,.type=TYPE_DARK,.effect=EFFECT_PURSUIT,.target=MOVE_TARGET_SELECTED},
[MOVE_RAPID_SPIN]={.power=20,.type=TYPE_NORMAL,.effect=EFFECT_RAPID_SPIN,.target=MOVE_TARGET_SELECTED},
[MOVE_SWEET_SCENT]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_EVASION_DOWN,.target=MOVE_TARGET_BOTH},
[MOVE_IRON_TAIL]={.power=100,.type=TYPE_STEEL,.effect=EFFECT_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_METAL_CLAW]={.power=50,.type=TYPE_STEEL,.effect=EFFECT_ATTACK_UP_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_VITAL_THROW]={.power=70,.type=TYPE_FIGHTING,.effect=EFFECT_VITAL_THROW,.target=MOVE_TARGET_SELECTED},
[MOVE_MORNING_SUN]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_MORNING_SUN,.target=MOVE_TARGET_USER},
[MOVE_SYNTHESIS]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_SYNTHESIS,.target=MOVE_TARGET_USER},
[MOVE_MOONLIGHT]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_MOONLIGHT,.target=MOVE_TARGET_USER},
[MOVE_HIDDEN_POWER]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_HIDDEN_POWER,.target=MOVE_TARGET_SELECTED},
[MOVE_CROSS_CHOP]={.power=100,.type=TYPE_FIGHTING,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_SELECTED},
[MOVE_TWISTER]={.power=40,.type=TYPE_DRAGON,.effect=EFFECT_TWISTER,.target=MOVE_TARGET_BOTH},
[MOVE_RAIN_DANCE]={.power=0,.type=TYPE_WATER,.effect=EFFECT_RAIN_DANCE,.target=MOVE_TARGET_USER},
[MOVE_SUNNY_DAY]={.power=0,.type=TYPE_FIRE,.effect=EFFECT_SUNNY_DAY,.target=MOVE_TARGET_USER},
[MOVE_CRUNCH]={.power=80,.type=TYPE_DARK,.effect=EFFECT_SPECIAL_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MIRROR_COAT]={.power=1,.type=TYPE_PSYCHIC,.effect=EFFECT_MIRROR_COAT,.target=MOVE_TARGET_DEPENDS},
[MOVE_PSYCH_UP]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_PSYCH_UP,.target=MOVE_TARGET_SELECTED},
[MOVE_EXTREME_SPEED]={.power=80,.type=TYPE_NORMAL,.effect=EFFECT_QUICK_ATTACK,.target=MOVE_TARGET_SELECTED},
[MOVE_ANCIENT_POWER]={.power=60,.type=TYPE_ROCK,.effect=EFFECT_ALL_STATS_UP_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SHADOW_BALL]={.power=80,.type=TYPE_GHOST,.effect=EFFECT_SPECIAL_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FUTURE_SIGHT]={.power=80,.type=TYPE_PSYCHIC,.effect=EFFECT_FUTURE_SIGHT,.target=MOVE_TARGET_SELECTED},
[MOVE_ROCK_SMASH]={.power=20,.type=TYPE_FIGHTING,.effect=EFFECT_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WHIRLPOOL]={.power=15,.type=TYPE_WATER,.effect=EFFECT_TRAP,.target=MOVE_TARGET_SELECTED},
[MOVE_BEAT_UP]={.power=10,.type=TYPE_DARK,.effect=EFFECT_BEAT_UP,.target=MOVE_TARGET_SELECTED},
[MOVE_FAKE_OUT]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_FAKE_OUT,.target=MOVE_TARGET_SELECTED},
[MOVE_UPROAR]={.power=50,.type=TYPE_NORMAL,.effect=EFFECT_UPROAR,.target=MOVE_TARGET_RANDOM},
[MOVE_STOCKPILE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_STOCKPILE,.target=MOVE_TARGET_USER},
[MOVE_SPIT_UP]={.power=100,.type=TYPE_NORMAL,.effect=EFFECT_SPIT_UP,.target=MOVE_TARGET_SELECTED},
[MOVE_SWALLOW]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_SWALLOW,.target=MOVE_TARGET_USER},
[MOVE_HEAT_WAVE]={.power=100,.type=TYPE_FIRE,.effect=EFFECT_BURN_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_HAIL]={.power=0,.type=TYPE_ICE,.effect=EFFECT_HAIL,.target=MOVE_TARGET_USER},
[MOVE_TORMENT]={.power=0,.type=TYPE_DARK,.effect=EFFECT_TORMENT,.target=MOVE_TARGET_SELECTED},
[MOVE_FLATTER]={.power=0,.type=TYPE_DARK,.effect=EFFECT_FLATTER,.target=MOVE_TARGET_SELECTED},
[MOVE_WILL_O_WISP]={.power=0,.type=TYPE_FIRE,.effect=EFFECT_WILL_O_WISP,.target=MOVE_TARGET_SELECTED},
[MOVE_MEMENTO]={.power=0,.type=TYPE_DARK,.effect=EFFECT_MEMENTO,.target=MOVE_TARGET_SELECTED},
[MOVE_FACADE]={.power=70,.type=TYPE_NORMAL,.effect=EFFECT_FACADE,.target=MOVE_TARGET_SELECTED},
[MOVE_FOCUS_PUNCH]={.power=150,.type=TYPE_FIGHTING,.effect=EFFECT_FOCUS_PUNCH,.target=MOVE_TARGET_SELECTED},
[MOVE_SMELLING_SALT]={.power=60,.type=TYPE_NORMAL,.effect=EFFECT_SMELLINGSALT,.target=MOVE_TARGET_SELECTED},
[MOVE_FOLLOW_ME]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_FOLLOW_ME,.target=MOVE_TARGET_USER},
[MOVE_NATURE_POWER]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_NATURE_POWER,.target=MOVE_TARGET_DEPENDS},
[MOVE_CHARGE]={.power=0,.type=TYPE_ELECTRIC,.effect=EFFECT_CHARGE,.target=MOVE_TARGET_USER},
[MOVE_TAUNT]={.power=0,.type=TYPE_DARK,.effect=EFFECT_TAUNT,.target=MOVE_TARGET_SELECTED},
[MOVE_HELPING_HAND]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_HELPING_HAND,.target=MOVE_TARGET_USER},
[MOVE_TRICK]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_TRICK,.target=MOVE_TARGET_SELECTED},
[MOVE_ROLE_PLAY]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_ROLE_PLAY,.target=MOVE_TARGET_SELECTED},
[MOVE_WISH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_WISH,.target=MOVE_TARGET_USER},
[MOVE_ASSIST]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ASSIST,.target=MOVE_TARGET_DEPENDS},
[MOVE_INGRAIN]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_INGRAIN,.target=MOVE_TARGET_USER},
[MOVE_SUPERPOWER]={.power=120,.type=TYPE_FIGHTING,.effect=EFFECT_SUPERPOWER,.target=MOVE_TARGET_SELECTED},
[MOVE_MAGIC_COAT]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_MAGIC_COAT,.target=MOVE_TARGET_DEPENDS},
[MOVE_RECYCLE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_RECYCLE,.target=MOVE_TARGET_USER},
[MOVE_REVENGE]={.power=60,.type=TYPE_FIGHTING,.effect=EFFECT_REVENGE,.target=MOVE_TARGET_SELECTED},
[MOVE_BRICK_BREAK]={.power=75,.type=TYPE_FIGHTING,.effect=EFFECT_BRICK_BREAK,.target=MOVE_TARGET_SELECTED},
[MOVE_YAWN]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_YAWN,.target=MOVE_TARGET_SELECTED},
[MOVE_KNOCK_OFF]={.power=20,.type=TYPE_DARK,.effect=EFFECT_KNOCK_OFF,.target=MOVE_TARGET_SELECTED},
[MOVE_ENDEAVOR]={.power=1,.type=TYPE_NORMAL,.effect=EFFECT_ENDEAVOR,.target=MOVE_TARGET_SELECTED},
[MOVE_ERUPTION]={.power=150,.type=TYPE_FIRE,.effect=EFFECT_ERUPTION,.target=MOVE_TARGET_BOTH},
[MOVE_SKILL_SWAP]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_SKILL_SWAP,.target=MOVE_TARGET_SELECTED},
[MOVE_IMPRISON]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_IMPRISON,.target=MOVE_TARGET_USER},
[MOVE_REFRESH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_REFRESH,.target=MOVE_TARGET_USER},
[MOVE_GRUDGE]={.power=0,.type=TYPE_GHOST,.effect=EFFECT_GRUDGE,.target=MOVE_TARGET_USER},
[MOVE_SNATCH]={.power=0,.type=TYPE_DARK,.effect=EFFECT_SNATCH,.target=MOVE_TARGET_DEPENDS},
[MOVE_SECRET_POWER]={.power=70,.type=TYPE_NORMAL,.effect=EFFECT_SECRET_POWER,.target=MOVE_TARGET_SELECTED},
[MOVE_DIVE]={.power=60,.type=TYPE_WATER,.effect=EFFECT_SEMI_INVULNERABLE,.target=MOVE_TARGET_SELECTED},
[MOVE_ARM_THRUST]={.power=15,.type=TYPE_FIGHTING,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_CAMOUFLAGE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_CAMOUFLAGE,.target=MOVE_TARGET_USER},
[MOVE_TAIL_GLOW]={.power=0,.type=TYPE_BUG,.effect=EFFECT_SPECIAL_ATTACK_UP_2,.target=MOVE_TARGET_USER},
[MOVE_LUSTER_PURGE]={.power=70,.type=TYPE_PSYCHIC,.effect=EFFECT_SPECIAL_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_MIST_BALL]={.power=70,.type=TYPE_PSYCHIC,.effect=EFFECT_SPECIAL_ATTACK_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FEATHER_DANCE]={.power=0,.type=TYPE_FLYING,.effect=EFFECT_ATTACK_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_TEETER_DANCE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_TEETER_DANCE,.target=MOVE_TARGET_FOES_AND_ALLY},
[MOVE_BLAZE_KICK]={.power=85,.type=TYPE_FIRE,.effect=EFFECT_BLAZE_KICK,.target=MOVE_TARGET_SELECTED},
[MOVE_MUD_SPORT]={.power=0,.type=TYPE_GROUND,.effect=EFFECT_MUD_SPORT,.target=MOVE_TARGET_USER},
[MOVE_ICE_BALL]={.power=30,.type=TYPE_ICE,.effect=EFFECT_ROLLOUT,.target=MOVE_TARGET_SELECTED},
[MOVE_NEEDLE_ARM]={.power=60,.type=TYPE_GRASS,.effect=EFFECT_FLINCH_MINIMIZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SLACK_OFF]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_RESTORE_HP,.target=MOVE_TARGET_USER},
[MOVE_HYPER_VOICE]={.power=90,.type=TYPE_NORMAL,.effect=EFFECT_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_POISON_FANG]={.power=50,.type=TYPE_POISON,.effect=EFFECT_POISON_FANG,.target=MOVE_TARGET_SELECTED},
[MOVE_CRUSH_CLAW]={.power=75,.type=TYPE_NORMAL,.effect=EFFECT_DEFENSE_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_BLAST_BURN]={.power=150,.type=TYPE_FIRE,.effect=EFFECT_RECHARGE,.target=MOVE_TARGET_SELECTED},
[MOVE_HYDRO_CANNON]={.power=150,.type=TYPE_WATER,.effect=EFFECT_RECHARGE,.target=MOVE_TARGET_SELECTED},
[MOVE_METEOR_MASH]={.power=100,.type=TYPE_STEEL,.effect=EFFECT_ATTACK_UP_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_ASTONISH]={.power=30,.type=TYPE_GHOST,.effect=EFFECT_FLINCH_MINIMIZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WEATHER_BALL]={.power=50,.type=TYPE_NORMAL,.effect=EFFECT_WEATHER_BALL,.target=MOVE_TARGET_SELECTED},
[MOVE_AROMATHERAPY]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_HEAL_BELL,.target=MOVE_TARGET_USER},
[MOVE_FAKE_TEARS]={.power=0,.type=TYPE_DARK,.effect=EFFECT_SPECIAL_DEFENSE_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_AIR_CUTTER]={.power=55,.type=TYPE_FLYING,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_BOTH},
[MOVE_OVERHEAT]={.power=140,.type=TYPE_FIRE,.effect=EFFECT_OVERHEAT,.target=MOVE_TARGET_SELECTED},
[MOVE_ODOR_SLEUTH]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_FORESIGHT,.target=MOVE_TARGET_SELECTED},
[MOVE_ROCK_TOMB]={.power=50,.type=TYPE_ROCK,.effect=EFFECT_SPEED_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SILVER_WIND]={.power=60,.type=TYPE_BUG,.effect=EFFECT_ALL_STATS_UP_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_METAL_SOUND]={.power=0,.type=TYPE_STEEL,.effect=EFFECT_SPECIAL_DEFENSE_DOWN_2,.target=MOVE_TARGET_SELECTED},
[MOVE_GRASS_WHISTLE]={.power=0,.type=TYPE_GRASS,.effect=EFFECT_SLEEP,.target=MOVE_TARGET_SELECTED},
[MOVE_TICKLE]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_TICKLE,.target=MOVE_TARGET_SELECTED},
[MOVE_COSMIC_POWER]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_COSMIC_POWER,.target=MOVE_TARGET_USER},
[MOVE_WATER_SPOUT]={.power=150,.type=TYPE_WATER,.effect=EFFECT_ERUPTION,.target=MOVE_TARGET_BOTH},
[MOVE_SIGNAL_BEAM]={.power=75,.type=TYPE_BUG,.effect=EFFECT_CONFUSE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SHADOW_PUNCH]={.power=60,.type=TYPE_GHOST,.effect=EFFECT_ALWAYS_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_EXTRASENSORY]={.power=80,.type=TYPE_PSYCHIC,.effect=EFFECT_FLINCH_MINIMIZE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SKY_UPPERCUT]={.power=85,.type=TYPE_FIGHTING,.effect=EFFECT_SKY_UPPERCUT,.target=MOVE_TARGET_SELECTED},
[MOVE_SAND_TOMB]={.power=15,.type=TYPE_GROUND,.effect=EFFECT_TRAP,.target=MOVE_TARGET_SELECTED},
[MOVE_SHEER_COLD]={.power=1,.type=TYPE_ICE,.effect=EFFECT_OHKO,.target=MOVE_TARGET_SELECTED},
[MOVE_MUDDY_WATER]={.power=95,.type=TYPE_WATER,.effect=EFFECT_ACCURACY_DOWN_HIT,.target=MOVE_TARGET_BOTH},
[MOVE_BULLET_SEED]={.power=10,.type=TYPE_GRASS,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_AERIAL_ACE]={.power=60,.type=TYPE_FLYING,.effect=EFFECT_ALWAYS_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_ICICLE_SPEAR]={.power=10,.type=TYPE_ICE,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_IRON_DEFENSE]={.power=0,.type=TYPE_STEEL,.effect=EFFECT_DEFENSE_UP_2,.target=MOVE_TARGET_USER},
[MOVE_BLOCK]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_MEAN_LOOK,.target=MOVE_TARGET_SELECTED},
[MOVE_HOWL]={.power=0,.type=TYPE_NORMAL,.effect=EFFECT_ATTACK_UP,.target=MOVE_TARGET_USER},
[MOVE_DRAGON_CLAW]={.power=80,.type=TYPE_DRAGON,.effect=EFFECT_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_FRENZY_PLANT]={.power=150,.type=TYPE_GRASS,.effect=EFFECT_RECHARGE,.target=MOVE_TARGET_SELECTED},
[MOVE_BULK_UP]={.power=0,.type=TYPE_FIGHTING,.effect=EFFECT_BULK_UP,.target=MOVE_TARGET_USER},
[MOVE_BOUNCE]={.power=85,.type=TYPE_FLYING,.effect=EFFECT_SEMI_INVULNERABLE,.target=MOVE_TARGET_SELECTED},
[MOVE_MUD_SHOT]={.power=55,.type=TYPE_GROUND,.effect=EFFECT_SPEED_DOWN_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_POISON_TAIL]={.power=50,.type=TYPE_POISON,.effect=EFFECT_POISON_TAIL,.target=MOVE_TARGET_SELECTED},
[MOVE_COVET]={.power=40,.type=TYPE_NORMAL,.effect=EFFECT_THIEF,.target=MOVE_TARGET_SELECTED},
[MOVE_VOLT_TACKLE]={.power=120,.type=TYPE_ELECTRIC,.effect=EFFECT_DOUBLE_EDGE,.target=MOVE_TARGET_SELECTED},
[MOVE_MAGICAL_LEAF]={.power=60,.type=TYPE_GRASS,.effect=EFFECT_ALWAYS_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WATER_SPORT]={.power=0,.type=TYPE_WATER,.effect=EFFECT_WATER_SPORT,.target=MOVE_TARGET_USER},
[MOVE_CALM_MIND]={.power=0,.type=TYPE_PSYCHIC,.effect=EFFECT_CALM_MIND,.target=MOVE_TARGET_USER},
[MOVE_LEAF_BLADE]={.power=70,.type=TYPE_GRASS,.effect=EFFECT_HIGH_CRITICAL,.target=MOVE_TARGET_SELECTED},
[MOVE_DRAGON_DANCE]={.power=0,.type=TYPE_DRAGON,.effect=EFFECT_DRAGON_DANCE,.target=MOVE_TARGET_USER},
[MOVE_ROCK_BLAST]={.power=25,.type=TYPE_ROCK,.effect=EFFECT_MULTI_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_SHOCK_WAVE]={.power=60,.type=TYPE_ELECTRIC,.effect=EFFECT_ALWAYS_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_WATER_PULSE]={.power=60,.type=TYPE_WATER,.effect=EFFECT_CONFUSE_HIT,.target=MOVE_TARGET_SELECTED},
[MOVE_DOOM_DESIRE]={.power=120,.type=TYPE_STEEL,.effect=EFFECT_FUTURE_SIGHT,.target=MOVE_TARGET_SELECTED},
[MOVE_PSYCHO_BOOST]={.power=140,.type=TYPE_PSYCHIC,.effect=EFFECT_OVERHEAT,.target=MOVE_TARGET_SELECTED},
};
int main(void){printf("{\"constants\":{");
printf("\"ABILITY_AIR_LOCK\":%u",(unsigned)ABILITY_AIR_LOCK);
printf(",\"ABILITY_ARENA_TRAP\":%u",(unsigned)ABILITY_ARENA_TRAP);
printf(",\"ABILITY_BATTLE_ARMOR\":%u",(unsigned)ABILITY_BATTLE_ARMOR);
printf(",\"ABILITY_BLAZE\":%u",(unsigned)ABILITY_BLAZE);
printf(",\"ABILITY_CACOPHONY\":%u",(unsigned)ABILITY_CACOPHONY);
printf(",\"ABILITY_CHLOROPHYLL\":%u",(unsigned)ABILITY_CHLOROPHYLL);
printf(",\"ABILITY_CLEAR_BODY\":%u",(unsigned)ABILITY_CLEAR_BODY);
printf(",\"ABILITY_CLOUD_NINE\":%u",(unsigned)ABILITY_CLOUD_NINE);
printf(",\"ABILITY_COLOR_CHANGE\":%u",(unsigned)ABILITY_COLOR_CHANGE);
printf(",\"ABILITY_COMPOUND_EYES\":%u",(unsigned)ABILITY_COMPOUND_EYES);
printf(",\"ABILITY_CUTE_CHARM\":%u",(unsigned)ABILITY_CUTE_CHARM);
printf(",\"ABILITY_DAMP\":%u",(unsigned)ABILITY_DAMP);
printf(",\"ABILITY_DRIZZLE\":%u",(unsigned)ABILITY_DRIZZLE);
printf(",\"ABILITY_DROUGHT\":%u",(unsigned)ABILITY_DROUGHT);
printf(",\"ABILITY_EARLY_BIRD\":%u",(unsigned)ABILITY_EARLY_BIRD);
printf(",\"ABILITY_EFFECT_SPORE\":%u",(unsigned)ABILITY_EFFECT_SPORE);
printf(",\"ABILITY_FLAME_BODY\":%u",(unsigned)ABILITY_FLAME_BODY);
printf(",\"ABILITY_FLASH_FIRE\":%u",(unsigned)ABILITY_FLASH_FIRE);
printf(",\"ABILITY_FORECAST\":%u",(unsigned)ABILITY_FORECAST);
printf(",\"ABILITY_GUTS\":%u",(unsigned)ABILITY_GUTS);
printf(",\"ABILITY_HUGE_POWER\":%u",(unsigned)ABILITY_HUGE_POWER);
printf(",\"ABILITY_HUSTLE\":%u",(unsigned)ABILITY_HUSTLE);
printf(",\"ABILITY_HYPER_CUTTER\":%u",(unsigned)ABILITY_HYPER_CUTTER);
printf(",\"ABILITY_ILLUMINATE\":%u",(unsigned)ABILITY_ILLUMINATE);
printf(",\"ABILITY_IMMUNITY\":%u",(unsigned)ABILITY_IMMUNITY);
printf(",\"ABILITY_INNER_FOCUS\":%u",(unsigned)ABILITY_INNER_FOCUS);
printf(",\"ABILITY_INSOMNIA\":%u",(unsigned)ABILITY_INSOMNIA);
printf(",\"ABILITY_INTIMIDATE\":%u",(unsigned)ABILITY_INTIMIDATE);
printf(",\"ABILITY_KEEN_EYE\":%u",(unsigned)ABILITY_KEEN_EYE);
printf(",\"ABILITY_LEVITATE\":%u",(unsigned)ABILITY_LEVITATE);
printf(",\"ABILITY_LIGHTNING_ROD\":%u",(unsigned)ABILITY_LIGHTNING_ROD);
printf(",\"ABILITY_LIMBER\":%u",(unsigned)ABILITY_LIMBER);
printf(",\"ABILITY_LIQUID_OOZE\":%u",(unsigned)ABILITY_LIQUID_OOZE);
printf(",\"ABILITY_MAGMA_ARMOR\":%u",(unsigned)ABILITY_MAGMA_ARMOR);
printf(",\"ABILITY_MAGNET_PULL\":%u",(unsigned)ABILITY_MAGNET_PULL);
printf(",\"ABILITY_MARVEL_SCALE\":%u",(unsigned)ABILITY_MARVEL_SCALE);
printf(",\"ABILITY_MINUS\":%u",(unsigned)ABILITY_MINUS);
printf(",\"ABILITY_NATURAL_CURE\":%u",(unsigned)ABILITY_NATURAL_CURE);
printf(",\"ABILITY_NONE\":%u",(unsigned)ABILITY_NONE);
printf(",\"ABILITY_OBLIVIOUS\":%u",(unsigned)ABILITY_OBLIVIOUS);
printf(",\"ABILITY_OVERGROW\":%u",(unsigned)ABILITY_OVERGROW);
printf(",\"ABILITY_OWN_TEMPO\":%u",(unsigned)ABILITY_OWN_TEMPO);
printf(",\"ABILITY_PICKUP\":%u",(unsigned)ABILITY_PICKUP);
printf(",\"ABILITY_PLUS\":%u",(unsigned)ABILITY_PLUS);
printf(",\"ABILITY_POISON_POINT\":%u",(unsigned)ABILITY_POISON_POINT);
printf(",\"ABILITY_PRESSURE\":%u",(unsigned)ABILITY_PRESSURE);
printf(",\"ABILITY_PURE_POWER\":%u",(unsigned)ABILITY_PURE_POWER);
printf(",\"ABILITY_RAIN_DISH\":%u",(unsigned)ABILITY_RAIN_DISH);
printf(",\"ABILITY_ROCK_HEAD\":%u",(unsigned)ABILITY_ROCK_HEAD);
printf(",\"ABILITY_ROUGH_SKIN\":%u",(unsigned)ABILITY_ROUGH_SKIN);
printf(",\"ABILITY_RUN_AWAY\":%u",(unsigned)ABILITY_RUN_AWAY);
printf(",\"ABILITY_SAND_STREAM\":%u",(unsigned)ABILITY_SAND_STREAM);
printf(",\"ABILITY_SAND_VEIL\":%u",(unsigned)ABILITY_SAND_VEIL);
printf(",\"ABILITY_SERENE_GRACE\":%u",(unsigned)ABILITY_SERENE_GRACE);
printf(",\"ABILITY_SHADOW_TAG\":%u",(unsigned)ABILITY_SHADOW_TAG);
printf(",\"ABILITY_SHED_SKIN\":%u",(unsigned)ABILITY_SHED_SKIN);
printf(",\"ABILITY_SHELL_ARMOR\":%u",(unsigned)ABILITY_SHELL_ARMOR);
printf(",\"ABILITY_SHIELD_DUST\":%u",(unsigned)ABILITY_SHIELD_DUST);
printf(",\"ABILITY_SOUNDPROOF\":%u",(unsigned)ABILITY_SOUNDPROOF);
printf(",\"ABILITY_SPEED_BOOST\":%u",(unsigned)ABILITY_SPEED_BOOST);
printf(",\"ABILITY_STATIC\":%u",(unsigned)ABILITY_STATIC);
printf(",\"ABILITY_STENCH\":%u",(unsigned)ABILITY_STENCH);
printf(",\"ABILITY_STICKY_HOLD\":%u",(unsigned)ABILITY_STICKY_HOLD);
printf(",\"ABILITY_STURDY\":%u",(unsigned)ABILITY_STURDY);
printf(",\"ABILITY_SUCTION_CUPS\":%u",(unsigned)ABILITY_SUCTION_CUPS);
printf(",\"ABILITY_SWARM\":%u",(unsigned)ABILITY_SWARM);
printf(",\"ABILITY_SWIFT_SWIM\":%u",(unsigned)ABILITY_SWIFT_SWIM);
printf(",\"ABILITY_SYNCHRONIZE\":%u",(unsigned)ABILITY_SYNCHRONIZE);
printf(",\"ABILITY_THICK_FAT\":%u",(unsigned)ABILITY_THICK_FAT);
printf(",\"ABILITY_TORRENT\":%u",(unsigned)ABILITY_TORRENT);
printf(",\"ABILITY_TRACE\":%u",(unsigned)ABILITY_TRACE);
printf(",\"ABILITY_TRUANT\":%u",(unsigned)ABILITY_TRUANT);
printf(",\"ABILITY_VITAL_SPIRIT\":%u",(unsigned)ABILITY_VITAL_SPIRIT);
printf(",\"ABILITY_VOLT_ABSORB\":%u",(unsigned)ABILITY_VOLT_ABSORB);
printf(",\"ABILITY_WATER_ABSORB\":%u",(unsigned)ABILITY_WATER_ABSORB);
printf(",\"ABILITY_WATER_VEIL\":%u",(unsigned)ABILITY_WATER_VEIL);
printf(",\"ABILITY_WHITE_SMOKE\":%u",(unsigned)ABILITY_WHITE_SMOKE);
printf(",\"ABILITY_WONDER_GUARD\":%u",(unsigned)ABILITY_WONDER_GUARD);
printf(",\"BATTLE_TYPE_BATTLE_TOWER\":%u",(unsigned)BATTLE_TYPE_BATTLE_TOWER);
printf(",\"BATTLE_TYPE_DOUBLE\":%u",(unsigned)BATTLE_TYPE_DOUBLE);
printf(",\"BATTLE_TYPE_EREADER_TRAINER\":%u",(unsigned)BATTLE_TYPE_EREADER_TRAINER);
printf(",\"BATTLE_TYPE_GHOST\":%u",(unsigned)BATTLE_TYPE_GHOST);
printf(",\"BATTLE_TYPE_GHOST_UNVEILED\":%u",(unsigned)BATTLE_TYPE_GHOST_UNVEILED);
printf(",\"BATTLE_TYPE_LINK\":%u",(unsigned)BATTLE_TYPE_LINK);
printf(",\"BATTLE_TYPE_SAFARI\":%u",(unsigned)BATTLE_TYPE_SAFARI);
printf(",\"BATTLE_TYPE_TRAINER\":%u",(unsigned)BATTLE_TYPE_TRAINER);
printf(",\"B_WEATHER_HAIL_TEMPORARY\":%u",(unsigned)B_WEATHER_HAIL_TEMPORARY);
printf(",\"B_WEATHER_RAIN\":%u",(unsigned)B_WEATHER_RAIN);
printf(",\"B_WEATHER_RAIN_TEMPORARY\":%u",(unsigned)B_WEATHER_RAIN_TEMPORARY);
printf(",\"B_WEATHER_SANDSTORM\":%u",(unsigned)B_WEATHER_SANDSTORM);
printf(",\"B_WEATHER_SUN\":%u",(unsigned)B_WEATHER_SUN);
printf(",\"EFFECT_ABSORB\":%u",(unsigned)EFFECT_ABSORB);
printf(",\"EFFECT_ACCURACY_DOWN\":%u",(unsigned)EFFECT_ACCURACY_DOWN);
printf(",\"EFFECT_ACCURACY_DOWN_2\":%u",(unsigned)EFFECT_ACCURACY_DOWN_2);
printf(",\"EFFECT_ACCURACY_DOWN_HIT\":%u",(unsigned)EFFECT_ACCURACY_DOWN_HIT);
printf(",\"EFFECT_ACCURACY_UP\":%u",(unsigned)EFFECT_ACCURACY_UP);
printf(",\"EFFECT_ACCURACY_UP_2\":%u",(unsigned)EFFECT_ACCURACY_UP_2);
printf(",\"EFFECT_ALL_STATS_UP_HIT\":%u",(unsigned)EFFECT_ALL_STATS_UP_HIT);
printf(",\"EFFECT_ALWAYS_HIT\":%u",(unsigned)EFFECT_ALWAYS_HIT);
printf(",\"EFFECT_ASSIST\":%u",(unsigned)EFFECT_ASSIST);
printf(",\"EFFECT_ATTACK_DOWN\":%u",(unsigned)EFFECT_ATTACK_DOWN);
printf(",\"EFFECT_ATTACK_DOWN_2\":%u",(unsigned)EFFECT_ATTACK_DOWN_2);
printf(",\"EFFECT_ATTACK_DOWN_HIT\":%u",(unsigned)EFFECT_ATTACK_DOWN_HIT);
printf(",\"EFFECT_ATTACK_UP\":%u",(unsigned)EFFECT_ATTACK_UP);
printf(",\"EFFECT_ATTACK_UP_2\":%u",(unsigned)EFFECT_ATTACK_UP_2);
printf(",\"EFFECT_ATTACK_UP_HIT\":%u",(unsigned)EFFECT_ATTACK_UP_HIT);
printf(",\"EFFECT_ATTRACT\":%u",(unsigned)EFFECT_ATTRACT);
printf(",\"EFFECT_BATON_PASS\":%u",(unsigned)EFFECT_BATON_PASS);
printf(",\"EFFECT_BEAT_UP\":%u",(unsigned)EFFECT_BEAT_UP);
printf(",\"EFFECT_BELLY_DRUM\":%u",(unsigned)EFFECT_BELLY_DRUM);
printf(",\"EFFECT_BIDE\":%u",(unsigned)EFFECT_BIDE);
printf(",\"EFFECT_BLAZE_KICK\":%u",(unsigned)EFFECT_BLAZE_KICK);
printf(",\"EFFECT_BRICK_BREAK\":%u",(unsigned)EFFECT_BRICK_BREAK);
printf(",\"EFFECT_BULK_UP\":%u",(unsigned)EFFECT_BULK_UP);
printf(",\"EFFECT_BURN_HIT\":%u",(unsigned)EFFECT_BURN_HIT);
printf(",\"EFFECT_CALM_MIND\":%u",(unsigned)EFFECT_CALM_MIND);
printf(",\"EFFECT_CAMOUFLAGE\":%u",(unsigned)EFFECT_CAMOUFLAGE);
printf(",\"EFFECT_CHARGE\":%u",(unsigned)EFFECT_CHARGE);
printf(",\"EFFECT_CONFUSE\":%u",(unsigned)EFFECT_CONFUSE);
printf(",\"EFFECT_CONFUSE_HIT\":%u",(unsigned)EFFECT_CONFUSE_HIT);
printf(",\"EFFECT_CONVERSION\":%u",(unsigned)EFFECT_CONVERSION);
printf(",\"EFFECT_CONVERSION_2\":%u",(unsigned)EFFECT_CONVERSION_2);
printf(",\"EFFECT_COSMIC_POWER\":%u",(unsigned)EFFECT_COSMIC_POWER);
printf(",\"EFFECT_COUNTER\":%u",(unsigned)EFFECT_COUNTER);
printf(",\"EFFECT_CURSE\":%u",(unsigned)EFFECT_CURSE);
printf(",\"EFFECT_DEFENSE_CURL\":%u",(unsigned)EFFECT_DEFENSE_CURL);
printf(",\"EFFECT_DEFENSE_DOWN\":%u",(unsigned)EFFECT_DEFENSE_DOWN);
printf(",\"EFFECT_DEFENSE_DOWN_2\":%u",(unsigned)EFFECT_DEFENSE_DOWN_2);
printf(",\"EFFECT_DEFENSE_DOWN_HIT\":%u",(unsigned)EFFECT_DEFENSE_DOWN_HIT);
printf(",\"EFFECT_DEFENSE_UP\":%u",(unsigned)EFFECT_DEFENSE_UP);
printf(",\"EFFECT_DEFENSE_UP_2\":%u",(unsigned)EFFECT_DEFENSE_UP_2);
printf(",\"EFFECT_DEFENSE_UP_HIT\":%u",(unsigned)EFFECT_DEFENSE_UP_HIT);
printf(",\"EFFECT_DESTINY_BOND\":%u",(unsigned)EFFECT_DESTINY_BOND);
printf(",\"EFFECT_DISABLE\":%u",(unsigned)EFFECT_DISABLE);
printf(",\"EFFECT_DOUBLE_EDGE\":%u",(unsigned)EFFECT_DOUBLE_EDGE);
printf(",\"EFFECT_DOUBLE_HIT\":%u",(unsigned)EFFECT_DOUBLE_HIT);
printf(",\"EFFECT_DRAGON_DANCE\":%u",(unsigned)EFFECT_DRAGON_DANCE);
printf(",\"EFFECT_DRAGON_RAGE\":%u",(unsigned)EFFECT_DRAGON_RAGE);
printf(",\"EFFECT_DREAM_EATER\":%u",(unsigned)EFFECT_DREAM_EATER);
printf(",\"EFFECT_EARTHQUAKE\":%u",(unsigned)EFFECT_EARTHQUAKE);
printf(",\"EFFECT_ENCORE\":%u",(unsigned)EFFECT_ENCORE);
printf(",\"EFFECT_ENDEAVOR\":%u",(unsigned)EFFECT_ENDEAVOR);
printf(",\"EFFECT_ENDURE\":%u",(unsigned)EFFECT_ENDURE);
printf(",\"EFFECT_ERUPTION\":%u",(unsigned)EFFECT_ERUPTION);
printf(",\"EFFECT_EVASION_DOWN\":%u",(unsigned)EFFECT_EVASION_DOWN);
printf(",\"EFFECT_EVASION_DOWN_2\":%u",(unsigned)EFFECT_EVASION_DOWN_2);
printf(",\"EFFECT_EVASION_DOWN_HIT\":%u",(unsigned)EFFECT_EVASION_DOWN_HIT);
printf(",\"EFFECT_EVASION_UP\":%u",(unsigned)EFFECT_EVASION_UP);
printf(",\"EFFECT_EVASION_UP_2\":%u",(unsigned)EFFECT_EVASION_UP_2);
printf(",\"EFFECT_EXPLOSION\":%u",(unsigned)EFFECT_EXPLOSION);
printf(",\"EFFECT_FACADE\":%u",(unsigned)EFFECT_FACADE);
printf(",\"EFFECT_FAKE_OUT\":%u",(unsigned)EFFECT_FAKE_OUT);
printf(",\"EFFECT_FALSE_SWIPE\":%u",(unsigned)EFFECT_FALSE_SWIPE);
printf(",\"EFFECT_FLAIL\":%u",(unsigned)EFFECT_FLAIL);
printf(",\"EFFECT_FLATTER\":%u",(unsigned)EFFECT_FLATTER);
printf(",\"EFFECT_FLINCH_HIT\":%u",(unsigned)EFFECT_FLINCH_HIT);
printf(",\"EFFECT_FLINCH_MINIMIZE_HIT\":%u",(unsigned)EFFECT_FLINCH_MINIMIZE_HIT);
printf(",\"EFFECT_FOCUS_ENERGY\":%u",(unsigned)EFFECT_FOCUS_ENERGY);
printf(",\"EFFECT_FOCUS_PUNCH\":%u",(unsigned)EFFECT_FOCUS_PUNCH);
printf(",\"EFFECT_FOLLOW_ME\":%u",(unsigned)EFFECT_FOLLOW_ME);
printf(",\"EFFECT_FORESIGHT\":%u",(unsigned)EFFECT_FORESIGHT);
printf(",\"EFFECT_FREEZE_HIT\":%u",(unsigned)EFFECT_FREEZE_HIT);
printf(",\"EFFECT_FRUSTRATION\":%u",(unsigned)EFFECT_FRUSTRATION);
printf(",\"EFFECT_FURY_CUTTER\":%u",(unsigned)EFFECT_FURY_CUTTER);
printf(",\"EFFECT_FUTURE_SIGHT\":%u",(unsigned)EFFECT_FUTURE_SIGHT);
printf(",\"EFFECT_GRUDGE\":%u",(unsigned)EFFECT_GRUDGE);
printf(",\"EFFECT_GUST\":%u",(unsigned)EFFECT_GUST);
printf(",\"EFFECT_HAIL\":%u",(unsigned)EFFECT_HAIL);
printf(",\"EFFECT_HAZE\":%u",(unsigned)EFFECT_HAZE);
printf(",\"EFFECT_HEAL_BELL\":%u",(unsigned)EFFECT_HEAL_BELL);
printf(",\"EFFECT_HELPING_HAND\":%u",(unsigned)EFFECT_HELPING_HAND);
printf(",\"EFFECT_HIDDEN_POWER\":%u",(unsigned)EFFECT_HIDDEN_POWER);
printf(",\"EFFECT_HIGH_CRITICAL\":%u",(unsigned)EFFECT_HIGH_CRITICAL);
printf(",\"EFFECT_HIT\":%u",(unsigned)EFFECT_HIT);
printf(",\"EFFECT_IMPRISON\":%u",(unsigned)EFFECT_IMPRISON);
printf(",\"EFFECT_INGRAIN\":%u",(unsigned)EFFECT_INGRAIN);
printf(",\"EFFECT_KNOCK_OFF\":%u",(unsigned)EFFECT_KNOCK_OFF);
printf(",\"EFFECT_LEECH_SEED\":%u",(unsigned)EFFECT_LEECH_SEED);
printf(",\"EFFECT_LEVEL_DAMAGE\":%u",(unsigned)EFFECT_LEVEL_DAMAGE);
printf(",\"EFFECT_LIGHT_SCREEN\":%u",(unsigned)EFFECT_LIGHT_SCREEN);
printf(",\"EFFECT_LOCK_ON\":%u",(unsigned)EFFECT_LOCK_ON);
printf(",\"EFFECT_LOW_KICK\":%u",(unsigned)EFFECT_LOW_KICK);
printf(",\"EFFECT_MAGIC_COAT\":%u",(unsigned)EFFECT_MAGIC_COAT);
printf(",\"EFFECT_MAGNITUDE\":%u",(unsigned)EFFECT_MAGNITUDE);
printf(",\"EFFECT_MEAN_LOOK\":%u",(unsigned)EFFECT_MEAN_LOOK);
printf(",\"EFFECT_MEMENTO\":%u",(unsigned)EFFECT_MEMENTO);
printf(",\"EFFECT_METRONOME\":%u",(unsigned)EFFECT_METRONOME);
printf(",\"EFFECT_MIMIC\":%u",(unsigned)EFFECT_MIMIC);
printf(",\"EFFECT_MINIMIZE\":%u",(unsigned)EFFECT_MINIMIZE);
printf(",\"EFFECT_MIRROR_COAT\":%u",(unsigned)EFFECT_MIRROR_COAT);
printf(",\"EFFECT_MIRROR_MOVE\":%u",(unsigned)EFFECT_MIRROR_MOVE);
printf(",\"EFFECT_MIST\":%u",(unsigned)EFFECT_MIST);
printf(",\"EFFECT_MOONLIGHT\":%u",(unsigned)EFFECT_MOONLIGHT);
printf(",\"EFFECT_MORNING_SUN\":%u",(unsigned)EFFECT_MORNING_SUN);
printf(",\"EFFECT_MUD_SPORT\":%u",(unsigned)EFFECT_MUD_SPORT);
printf(",\"EFFECT_MULTI_HIT\":%u",(unsigned)EFFECT_MULTI_HIT);
printf(",\"EFFECT_NATURE_POWER\":%u",(unsigned)EFFECT_NATURE_POWER);
printf(",\"EFFECT_NIGHTMARE\":%u",(unsigned)EFFECT_NIGHTMARE);
printf(",\"EFFECT_OHKO\":%u",(unsigned)EFFECT_OHKO);
printf(",\"EFFECT_OVERHEAT\":%u",(unsigned)EFFECT_OVERHEAT);
printf(",\"EFFECT_PAIN_SPLIT\":%u",(unsigned)EFFECT_PAIN_SPLIT);
printf(",\"EFFECT_PARALYZE\":%u",(unsigned)EFFECT_PARALYZE);
printf(",\"EFFECT_PARALYZE_HIT\":%u",(unsigned)EFFECT_PARALYZE_HIT);
printf(",\"EFFECT_PAY_DAY\":%u",(unsigned)EFFECT_PAY_DAY);
printf(",\"EFFECT_PERISH_SONG\":%u",(unsigned)EFFECT_PERISH_SONG);
printf(",\"EFFECT_POISON\":%u",(unsigned)EFFECT_POISON);
printf(",\"EFFECT_POISON_FANG\":%u",(unsigned)EFFECT_POISON_FANG);
printf(",\"EFFECT_POISON_HIT\":%u",(unsigned)EFFECT_POISON_HIT);
printf(",\"EFFECT_POISON_TAIL\":%u",(unsigned)EFFECT_POISON_TAIL);
printf(",\"EFFECT_PRESENT\":%u",(unsigned)EFFECT_PRESENT);
printf(",\"EFFECT_PROTECT\":%u",(unsigned)EFFECT_PROTECT);
printf(",\"EFFECT_PSYCH_UP\":%u",(unsigned)EFFECT_PSYCH_UP);
printf(",\"EFFECT_PSYWAVE\":%u",(unsigned)EFFECT_PSYWAVE);
printf(",\"EFFECT_PURSUIT\":%u",(unsigned)EFFECT_PURSUIT);
printf(",\"EFFECT_QUICK_ATTACK\":%u",(unsigned)EFFECT_QUICK_ATTACK);
printf(",\"EFFECT_RAGE\":%u",(unsigned)EFFECT_RAGE);
printf(",\"EFFECT_RAIN_DANCE\":%u",(unsigned)EFFECT_RAIN_DANCE);
printf(",\"EFFECT_RAMPAGE\":%u",(unsigned)EFFECT_RAMPAGE);
printf(",\"EFFECT_RAPID_SPIN\":%u",(unsigned)EFFECT_RAPID_SPIN);
printf(",\"EFFECT_RAZOR_WIND\":%u",(unsigned)EFFECT_RAZOR_WIND);
printf(",\"EFFECT_RECHARGE\":%u",(unsigned)EFFECT_RECHARGE);
printf(",\"EFFECT_RECOIL\":%u",(unsigned)EFFECT_RECOIL);
printf(",\"EFFECT_RECOIL_IF_MISS\":%u",(unsigned)EFFECT_RECOIL_IF_MISS);
printf(",\"EFFECT_RECYCLE\":%u",(unsigned)EFFECT_RECYCLE);
printf(",\"EFFECT_REFLECT\":%u",(unsigned)EFFECT_REFLECT);
printf(",\"EFFECT_REFRESH\":%u",(unsigned)EFFECT_REFRESH);
printf(",\"EFFECT_REST\":%u",(unsigned)EFFECT_REST);
printf(",\"EFFECT_RESTORE_HP\":%u",(unsigned)EFFECT_RESTORE_HP);
printf(",\"EFFECT_RETURN\":%u",(unsigned)EFFECT_RETURN);
printf(",\"EFFECT_REVENGE\":%u",(unsigned)EFFECT_REVENGE);
printf(",\"EFFECT_ROAR\":%u",(unsigned)EFFECT_ROAR);
printf(",\"EFFECT_ROLE_PLAY\":%u",(unsigned)EFFECT_ROLE_PLAY);
printf(",\"EFFECT_ROLLOUT\":%u",(unsigned)EFFECT_ROLLOUT);
printf(",\"EFFECT_SAFEGUARD\":%u",(unsigned)EFFECT_SAFEGUARD);
printf(",\"EFFECT_SANDSTORM\":%u",(unsigned)EFFECT_SANDSTORM);
printf(",\"EFFECT_SECRET_POWER\":%u",(unsigned)EFFECT_SECRET_POWER);
printf(",\"EFFECT_SEMI_INVULNERABLE\":%u",(unsigned)EFFECT_SEMI_INVULNERABLE);
printf(",\"EFFECT_SKETCH\":%u",(unsigned)EFFECT_SKETCH);
printf(",\"EFFECT_SKILL_SWAP\":%u",(unsigned)EFFECT_SKILL_SWAP);
printf(",\"EFFECT_SKULL_BASH\":%u",(unsigned)EFFECT_SKULL_BASH);
printf(",\"EFFECT_SKY_ATTACK\":%u",(unsigned)EFFECT_SKY_ATTACK);
printf(",\"EFFECT_SKY_UPPERCUT\":%u",(unsigned)EFFECT_SKY_UPPERCUT);
printf(",\"EFFECT_SLEEP\":%u",(unsigned)EFFECT_SLEEP);
printf(",\"EFFECT_SLEEP_TALK\":%u",(unsigned)EFFECT_SLEEP_TALK);
printf(",\"EFFECT_SMELLINGSALT\":%u",(unsigned)EFFECT_SMELLINGSALT);
printf(",\"EFFECT_SNATCH\":%u",(unsigned)EFFECT_SNATCH);
printf(",\"EFFECT_SNORE\":%u",(unsigned)EFFECT_SNORE);
printf(",\"EFFECT_SOFTBOILED\":%u",(unsigned)EFFECT_SOFTBOILED);
printf(",\"EFFECT_SOLAR_BEAM\":%u",(unsigned)EFFECT_SOLAR_BEAM);
printf(",\"EFFECT_SONICBOOM\":%u",(unsigned)EFFECT_SONICBOOM);
printf(",\"EFFECT_SPECIAL_ATTACK_DOWN\":%u",(unsigned)EFFECT_SPECIAL_ATTACK_DOWN);
printf(",\"EFFECT_SPECIAL_ATTACK_DOWN_2\":%u",(unsigned)EFFECT_SPECIAL_ATTACK_DOWN_2);
printf(",\"EFFECT_SPECIAL_ATTACK_DOWN_HIT\":%u",(unsigned)EFFECT_SPECIAL_ATTACK_DOWN_HIT);
printf(",\"EFFECT_SPECIAL_ATTACK_UP\":%u",(unsigned)EFFECT_SPECIAL_ATTACK_UP);
printf(",\"EFFECT_SPECIAL_ATTACK_UP_2\":%u",(unsigned)EFFECT_SPECIAL_ATTACK_UP_2);
printf(",\"EFFECT_SPECIAL_DEFENSE_DOWN\":%u",(unsigned)EFFECT_SPECIAL_DEFENSE_DOWN);
printf(",\"EFFECT_SPECIAL_DEFENSE_DOWN_2\":%u",(unsigned)EFFECT_SPECIAL_DEFENSE_DOWN_2);
printf(",\"EFFECT_SPECIAL_DEFENSE_DOWN_HIT\":%u",(unsigned)EFFECT_SPECIAL_DEFENSE_DOWN_HIT);
printf(",\"EFFECT_SPECIAL_DEFENSE_UP\":%u",(unsigned)EFFECT_SPECIAL_DEFENSE_UP);
printf(",\"EFFECT_SPECIAL_DEFENSE_UP_2\":%u",(unsigned)EFFECT_SPECIAL_DEFENSE_UP_2);
printf(",\"EFFECT_SPEED_DOWN\":%u",(unsigned)EFFECT_SPEED_DOWN);
printf(",\"EFFECT_SPEED_DOWN_2\":%u",(unsigned)EFFECT_SPEED_DOWN_2);
printf(",\"EFFECT_SPEED_DOWN_HIT\":%u",(unsigned)EFFECT_SPEED_DOWN_HIT);
printf(",\"EFFECT_SPEED_UP\":%u",(unsigned)EFFECT_SPEED_UP);
printf(",\"EFFECT_SPEED_UP_2\":%u",(unsigned)EFFECT_SPEED_UP_2);
printf(",\"EFFECT_SPIKES\":%u",(unsigned)EFFECT_SPIKES);
printf(",\"EFFECT_SPITE\":%u",(unsigned)EFFECT_SPITE);
printf(",\"EFFECT_SPIT_UP\":%u",(unsigned)EFFECT_SPIT_UP);
printf(",\"EFFECT_SPLASH\":%u",(unsigned)EFFECT_SPLASH);
printf(",\"EFFECT_STOCKPILE\":%u",(unsigned)EFFECT_STOCKPILE);
printf(",\"EFFECT_SUBSTITUTE\":%u",(unsigned)EFFECT_SUBSTITUTE);
printf(",\"EFFECT_SUNNY_DAY\":%u",(unsigned)EFFECT_SUNNY_DAY);
printf(",\"EFFECT_SUPERPOWER\":%u",(unsigned)EFFECT_SUPERPOWER);
printf(",\"EFFECT_SUPER_FANG\":%u",(unsigned)EFFECT_SUPER_FANG);
printf(",\"EFFECT_SWAGGER\":%u",(unsigned)EFFECT_SWAGGER);
printf(",\"EFFECT_SWALLOW\":%u",(unsigned)EFFECT_SWALLOW);
printf(",\"EFFECT_SYNTHESIS\":%u",(unsigned)EFFECT_SYNTHESIS);
printf(",\"EFFECT_TAUNT\":%u",(unsigned)EFFECT_TAUNT);
printf(",\"EFFECT_TEETER_DANCE\":%u",(unsigned)EFFECT_TEETER_DANCE);
printf(",\"EFFECT_TELEPORT\":%u",(unsigned)EFFECT_TELEPORT);
printf(",\"EFFECT_THAW_HIT\":%u",(unsigned)EFFECT_THAW_HIT);
printf(",\"EFFECT_THIEF\":%u",(unsigned)EFFECT_THIEF);
printf(",\"EFFECT_THUNDER\":%u",(unsigned)EFFECT_THUNDER);
printf(",\"EFFECT_TICKLE\":%u",(unsigned)EFFECT_TICKLE);
printf(",\"EFFECT_TORMENT\":%u",(unsigned)EFFECT_TORMENT);
printf(",\"EFFECT_TOXIC\":%u",(unsigned)EFFECT_TOXIC);
printf(",\"EFFECT_TRANSFORM\":%u",(unsigned)EFFECT_TRANSFORM);
printf(",\"EFFECT_TRAP\":%u",(unsigned)EFFECT_TRAP);
printf(",\"EFFECT_TRICK\":%u",(unsigned)EFFECT_TRICK);
printf(",\"EFFECT_TRIPLE_KICK\":%u",(unsigned)EFFECT_TRIPLE_KICK);
printf(",\"EFFECT_TRI_ATTACK\":%u",(unsigned)EFFECT_TRI_ATTACK);
printf(",\"EFFECT_TWINEEDLE\":%u",(unsigned)EFFECT_TWINEEDLE);
printf(",\"EFFECT_TWISTER\":%u",(unsigned)EFFECT_TWISTER);
printf(",\"EFFECT_UNUSED_60\":%u",(unsigned)EFFECT_UNUSED_60);
printf(",\"EFFECT_UNUSED_6E\":%u",(unsigned)EFFECT_UNUSED_6E);
printf(",\"EFFECT_UNUSED_83\":%u",(unsigned)EFFECT_UNUSED_83);
printf(",\"EFFECT_UNUSED_8D\":%u",(unsigned)EFFECT_UNUSED_8D);
printf(",\"EFFECT_UNUSED_A3\":%u",(unsigned)EFFECT_UNUSED_A3);
printf(",\"EFFECT_UPROAR\":%u",(unsigned)EFFECT_UPROAR);
printf(",\"EFFECT_VITAL_THROW\":%u",(unsigned)EFFECT_VITAL_THROW);
printf(",\"EFFECT_WATER_SPORT\":%u",(unsigned)EFFECT_WATER_SPORT);
printf(",\"EFFECT_WEATHER_BALL\":%u",(unsigned)EFFECT_WEATHER_BALL);
printf(",\"EFFECT_WILL_O_WISP\":%u",(unsigned)EFFECT_WILL_O_WISP);
printf(",\"EFFECT_WISH\":%u",(unsigned)EFFECT_WISH);
printf(",\"EFFECT_YAWN\":%u",(unsigned)EFFECT_YAWN);
printf(",\"HITMARKER_CHARGING\":%u",(unsigned)HITMARKER_CHARGING);
printf(",\"HOLD_EFFECT_CHOICE_BAND\":%u",(unsigned)HOLD_EFFECT_CHOICE_BAND);
printf(",\"HOLD_EFFECT_DEEP_SEA_SCALE\":%u",(unsigned)HOLD_EFFECT_DEEP_SEA_SCALE);
printf(",\"HOLD_EFFECT_DEEP_SEA_TOOTH\":%u",(unsigned)HOLD_EFFECT_DEEP_SEA_TOOTH);
printf(",\"HOLD_EFFECT_LIGHT_BALL\":%u",(unsigned)HOLD_EFFECT_LIGHT_BALL);
printf(",\"HOLD_EFFECT_METAL_POWDER\":%u",(unsigned)HOLD_EFFECT_METAL_POWDER);
printf(",\"HOLD_EFFECT_SOUL_DEW\":%u",(unsigned)HOLD_EFFECT_SOUL_DEW);
printf(",\"HOLD_EFFECT_THICK_CLUB\":%u",(unsigned)HOLD_EFFECT_THICK_CLUB);
printf(",\"MOVE_RESULT_DOESNT_AFFECT_FOE\":%u",(unsigned)MOVE_RESULT_DOESNT_AFFECT_FOE);
printf(",\"MOVE_RESULT_MISSED\":%u",(unsigned)MOVE_RESULT_MISSED);
printf(",\"MOVE_RESULT_NOT_VERY_EFFECTIVE\":%u",(unsigned)MOVE_RESULT_NOT_VERY_EFFECTIVE);
printf(",\"MOVE_RESULT_NO_EFFECT\":%u",(unsigned)MOVE_RESULT_NO_EFFECT);
printf(",\"MOVE_RESULT_SUPER_EFFECTIVE\":%u",(unsigned)MOVE_RESULT_SUPER_EFFECTIVE);
printf(",\"MOVE_SOLAR_BEAM\":%u",(unsigned)MOVE_SOLAR_BEAM);
printf(",\"MOVE_STRUGGLE\":%u",(unsigned)MOVE_STRUGGLE);
printf(",\"MOVE_TARGET_BOTH\":%u",(unsigned)MOVE_TARGET_BOTH);
printf(",\"SIDE_STATUS_LIGHTSCREEN\":%u",(unsigned)SIDE_STATUS_LIGHTSCREEN);
printf(",\"SIDE_STATUS_REFLECT\":%u",(unsigned)SIDE_STATUS_REFLECT);
printf(",\"SPECIES_CLAMPERL\":%u",(unsigned)SPECIES_CLAMPERL);
printf(",\"SPECIES_CUBONE\":%u",(unsigned)SPECIES_CUBONE);
printf(",\"SPECIES_DITTO\":%u",(unsigned)SPECIES_DITTO);
printf(",\"SPECIES_LATIAS\":%u",(unsigned)SPECIES_LATIAS);
printf(",\"SPECIES_LATIOS\":%u",(unsigned)SPECIES_LATIOS);
printf(",\"SPECIES_MAROWAK\":%u",(unsigned)SPECIES_MAROWAK);
printf(",\"SPECIES_PIKACHU\":%u",(unsigned)SPECIES_PIKACHU);
printf(",\"STATUS1_BURN\":%u",(unsigned)STATUS1_BURN);
printf(",\"STATUS2_FORESIGHT\":%u",(unsigned)STATUS2_FORESIGHT);
printf(",\"STATUS3_CHARGED_UP\":%u",(unsigned)STATUS3_CHARGED_UP);
printf(",\"STATUS3_MUDSPORT\":%u",(unsigned)STATUS3_MUDSPORT);
printf(",\"STATUS3_WATERSPORT\":%u",(unsigned)STATUS3_WATERSPORT);
printf(",\"TYPE_BUG\":%u",(unsigned)TYPE_BUG);
printf(",\"TYPE_ELECTRIC\":%u",(unsigned)TYPE_ELECTRIC);
printf(",\"TYPE_ENDTABLE\":%u",(unsigned)TYPE_ENDTABLE);
printf(",\"TYPE_FIRE\":%u",(unsigned)TYPE_FIRE);
printf(",\"TYPE_FORESIGHT\":%u",(unsigned)TYPE_FORESIGHT);
printf(",\"TYPE_GRASS\":%u",(unsigned)TYPE_GRASS);
printf(",\"TYPE_GROUND\":%u",(unsigned)TYPE_GROUND);
printf(",\"TYPE_ICE\":%u",(unsigned)TYPE_ICE);
printf(",\"TYPE_MYSTERY\":%u",(unsigned)TYPE_MYSTERY);
printf(",\"TYPE_WATER\":%u",(unsigned)TYPE_WATER);puts("},\"moves\":{");
printf("\"NONE\":[%u,%u,%u,%u,%u]",MOVE_NONE,gBattleMoves[MOVE_NONE].power,gBattleMoves[MOVE_NONE].type,gBattleMoves[MOVE_NONE].effect,gBattleMoves[MOVE_NONE].target);
printf(",\"POUND\":[%u,%u,%u,%u,%u]",MOVE_POUND,gBattleMoves[MOVE_POUND].power,gBattleMoves[MOVE_POUND].type,gBattleMoves[MOVE_POUND].effect,gBattleMoves[MOVE_POUND].target);
printf(",\"KARATE_CHOP\":[%u,%u,%u,%u,%u]",MOVE_KARATE_CHOP,gBattleMoves[MOVE_KARATE_CHOP].power,gBattleMoves[MOVE_KARATE_CHOP].type,gBattleMoves[MOVE_KARATE_CHOP].effect,gBattleMoves[MOVE_KARATE_CHOP].target);
printf(",\"DOUBLE_SLAP\":[%u,%u,%u,%u,%u]",MOVE_DOUBLE_SLAP,gBattleMoves[MOVE_DOUBLE_SLAP].power,gBattleMoves[MOVE_DOUBLE_SLAP].type,gBattleMoves[MOVE_DOUBLE_SLAP].effect,gBattleMoves[MOVE_DOUBLE_SLAP].target);
printf(",\"COMET_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_COMET_PUNCH,gBattleMoves[MOVE_COMET_PUNCH].power,gBattleMoves[MOVE_COMET_PUNCH].type,gBattleMoves[MOVE_COMET_PUNCH].effect,gBattleMoves[MOVE_COMET_PUNCH].target);
printf(",\"MEGA_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_MEGA_PUNCH,gBattleMoves[MOVE_MEGA_PUNCH].power,gBattleMoves[MOVE_MEGA_PUNCH].type,gBattleMoves[MOVE_MEGA_PUNCH].effect,gBattleMoves[MOVE_MEGA_PUNCH].target);
printf(",\"PAY_DAY\":[%u,%u,%u,%u,%u]",MOVE_PAY_DAY,gBattleMoves[MOVE_PAY_DAY].power,gBattleMoves[MOVE_PAY_DAY].type,gBattleMoves[MOVE_PAY_DAY].effect,gBattleMoves[MOVE_PAY_DAY].target);
printf(",\"FIRE_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_FIRE_PUNCH,gBattleMoves[MOVE_FIRE_PUNCH].power,gBattleMoves[MOVE_FIRE_PUNCH].type,gBattleMoves[MOVE_FIRE_PUNCH].effect,gBattleMoves[MOVE_FIRE_PUNCH].target);
printf(",\"ICE_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_ICE_PUNCH,gBattleMoves[MOVE_ICE_PUNCH].power,gBattleMoves[MOVE_ICE_PUNCH].type,gBattleMoves[MOVE_ICE_PUNCH].effect,gBattleMoves[MOVE_ICE_PUNCH].target);
printf(",\"THUNDER_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_THUNDER_PUNCH,gBattleMoves[MOVE_THUNDER_PUNCH].power,gBattleMoves[MOVE_THUNDER_PUNCH].type,gBattleMoves[MOVE_THUNDER_PUNCH].effect,gBattleMoves[MOVE_THUNDER_PUNCH].target);
printf(",\"SCRATCH\":[%u,%u,%u,%u,%u]",MOVE_SCRATCH,gBattleMoves[MOVE_SCRATCH].power,gBattleMoves[MOVE_SCRATCH].type,gBattleMoves[MOVE_SCRATCH].effect,gBattleMoves[MOVE_SCRATCH].target);
printf(",\"VICE_GRIP\":[%u,%u,%u,%u,%u]",MOVE_VICE_GRIP,gBattleMoves[MOVE_VICE_GRIP].power,gBattleMoves[MOVE_VICE_GRIP].type,gBattleMoves[MOVE_VICE_GRIP].effect,gBattleMoves[MOVE_VICE_GRIP].target);
printf(",\"GUILLOTINE\":[%u,%u,%u,%u,%u]",MOVE_GUILLOTINE,gBattleMoves[MOVE_GUILLOTINE].power,gBattleMoves[MOVE_GUILLOTINE].type,gBattleMoves[MOVE_GUILLOTINE].effect,gBattleMoves[MOVE_GUILLOTINE].target);
printf(",\"RAZOR_WIND\":[%u,%u,%u,%u,%u]",MOVE_RAZOR_WIND,gBattleMoves[MOVE_RAZOR_WIND].power,gBattleMoves[MOVE_RAZOR_WIND].type,gBattleMoves[MOVE_RAZOR_WIND].effect,gBattleMoves[MOVE_RAZOR_WIND].target);
printf(",\"SWORDS_DANCE\":[%u,%u,%u,%u,%u]",MOVE_SWORDS_DANCE,gBattleMoves[MOVE_SWORDS_DANCE].power,gBattleMoves[MOVE_SWORDS_DANCE].type,gBattleMoves[MOVE_SWORDS_DANCE].effect,gBattleMoves[MOVE_SWORDS_DANCE].target);
printf(",\"CUT\":[%u,%u,%u,%u,%u]",MOVE_CUT,gBattleMoves[MOVE_CUT].power,gBattleMoves[MOVE_CUT].type,gBattleMoves[MOVE_CUT].effect,gBattleMoves[MOVE_CUT].target);
printf(",\"GUST\":[%u,%u,%u,%u,%u]",MOVE_GUST,gBattleMoves[MOVE_GUST].power,gBattleMoves[MOVE_GUST].type,gBattleMoves[MOVE_GUST].effect,gBattleMoves[MOVE_GUST].target);
printf(",\"WING_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_WING_ATTACK,gBattleMoves[MOVE_WING_ATTACK].power,gBattleMoves[MOVE_WING_ATTACK].type,gBattleMoves[MOVE_WING_ATTACK].effect,gBattleMoves[MOVE_WING_ATTACK].target);
printf(",\"WHIRLWIND\":[%u,%u,%u,%u,%u]",MOVE_WHIRLWIND,gBattleMoves[MOVE_WHIRLWIND].power,gBattleMoves[MOVE_WHIRLWIND].type,gBattleMoves[MOVE_WHIRLWIND].effect,gBattleMoves[MOVE_WHIRLWIND].target);
printf(",\"FLY\":[%u,%u,%u,%u,%u]",MOVE_FLY,gBattleMoves[MOVE_FLY].power,gBattleMoves[MOVE_FLY].type,gBattleMoves[MOVE_FLY].effect,gBattleMoves[MOVE_FLY].target);
printf(",\"BIND\":[%u,%u,%u,%u,%u]",MOVE_BIND,gBattleMoves[MOVE_BIND].power,gBattleMoves[MOVE_BIND].type,gBattleMoves[MOVE_BIND].effect,gBattleMoves[MOVE_BIND].target);
printf(",\"SLAM\":[%u,%u,%u,%u,%u]",MOVE_SLAM,gBattleMoves[MOVE_SLAM].power,gBattleMoves[MOVE_SLAM].type,gBattleMoves[MOVE_SLAM].effect,gBattleMoves[MOVE_SLAM].target);
printf(",\"VINE_WHIP\":[%u,%u,%u,%u,%u]",MOVE_VINE_WHIP,gBattleMoves[MOVE_VINE_WHIP].power,gBattleMoves[MOVE_VINE_WHIP].type,gBattleMoves[MOVE_VINE_WHIP].effect,gBattleMoves[MOVE_VINE_WHIP].target);
printf(",\"STOMP\":[%u,%u,%u,%u,%u]",MOVE_STOMP,gBattleMoves[MOVE_STOMP].power,gBattleMoves[MOVE_STOMP].type,gBattleMoves[MOVE_STOMP].effect,gBattleMoves[MOVE_STOMP].target);
printf(",\"DOUBLE_KICK\":[%u,%u,%u,%u,%u]",MOVE_DOUBLE_KICK,gBattleMoves[MOVE_DOUBLE_KICK].power,gBattleMoves[MOVE_DOUBLE_KICK].type,gBattleMoves[MOVE_DOUBLE_KICK].effect,gBattleMoves[MOVE_DOUBLE_KICK].target);
printf(",\"MEGA_KICK\":[%u,%u,%u,%u,%u]",MOVE_MEGA_KICK,gBattleMoves[MOVE_MEGA_KICK].power,gBattleMoves[MOVE_MEGA_KICK].type,gBattleMoves[MOVE_MEGA_KICK].effect,gBattleMoves[MOVE_MEGA_KICK].target);
printf(",\"JUMP_KICK\":[%u,%u,%u,%u,%u]",MOVE_JUMP_KICK,gBattleMoves[MOVE_JUMP_KICK].power,gBattleMoves[MOVE_JUMP_KICK].type,gBattleMoves[MOVE_JUMP_KICK].effect,gBattleMoves[MOVE_JUMP_KICK].target);
printf(",\"ROLLING_KICK\":[%u,%u,%u,%u,%u]",MOVE_ROLLING_KICK,gBattleMoves[MOVE_ROLLING_KICK].power,gBattleMoves[MOVE_ROLLING_KICK].type,gBattleMoves[MOVE_ROLLING_KICK].effect,gBattleMoves[MOVE_ROLLING_KICK].target);
printf(",\"SAND_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_SAND_ATTACK,gBattleMoves[MOVE_SAND_ATTACK].power,gBattleMoves[MOVE_SAND_ATTACK].type,gBattleMoves[MOVE_SAND_ATTACK].effect,gBattleMoves[MOVE_SAND_ATTACK].target);
printf(",\"HEADBUTT\":[%u,%u,%u,%u,%u]",MOVE_HEADBUTT,gBattleMoves[MOVE_HEADBUTT].power,gBattleMoves[MOVE_HEADBUTT].type,gBattleMoves[MOVE_HEADBUTT].effect,gBattleMoves[MOVE_HEADBUTT].target);
printf(",\"HORN_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_HORN_ATTACK,gBattleMoves[MOVE_HORN_ATTACK].power,gBattleMoves[MOVE_HORN_ATTACK].type,gBattleMoves[MOVE_HORN_ATTACK].effect,gBattleMoves[MOVE_HORN_ATTACK].target);
printf(",\"FURY_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_FURY_ATTACK,gBattleMoves[MOVE_FURY_ATTACK].power,gBattleMoves[MOVE_FURY_ATTACK].type,gBattleMoves[MOVE_FURY_ATTACK].effect,gBattleMoves[MOVE_FURY_ATTACK].target);
printf(",\"HORN_DRILL\":[%u,%u,%u,%u,%u]",MOVE_HORN_DRILL,gBattleMoves[MOVE_HORN_DRILL].power,gBattleMoves[MOVE_HORN_DRILL].type,gBattleMoves[MOVE_HORN_DRILL].effect,gBattleMoves[MOVE_HORN_DRILL].target);
printf(",\"TACKLE\":[%u,%u,%u,%u,%u]",MOVE_TACKLE,gBattleMoves[MOVE_TACKLE].power,gBattleMoves[MOVE_TACKLE].type,gBattleMoves[MOVE_TACKLE].effect,gBattleMoves[MOVE_TACKLE].target);
printf(",\"BODY_SLAM\":[%u,%u,%u,%u,%u]",MOVE_BODY_SLAM,gBattleMoves[MOVE_BODY_SLAM].power,gBattleMoves[MOVE_BODY_SLAM].type,gBattleMoves[MOVE_BODY_SLAM].effect,gBattleMoves[MOVE_BODY_SLAM].target);
printf(",\"WRAP\":[%u,%u,%u,%u,%u]",MOVE_WRAP,gBattleMoves[MOVE_WRAP].power,gBattleMoves[MOVE_WRAP].type,gBattleMoves[MOVE_WRAP].effect,gBattleMoves[MOVE_WRAP].target);
printf(",\"TAKE_DOWN\":[%u,%u,%u,%u,%u]",MOVE_TAKE_DOWN,gBattleMoves[MOVE_TAKE_DOWN].power,gBattleMoves[MOVE_TAKE_DOWN].type,gBattleMoves[MOVE_TAKE_DOWN].effect,gBattleMoves[MOVE_TAKE_DOWN].target);
printf(",\"THRASH\":[%u,%u,%u,%u,%u]",MOVE_THRASH,gBattleMoves[MOVE_THRASH].power,gBattleMoves[MOVE_THRASH].type,gBattleMoves[MOVE_THRASH].effect,gBattleMoves[MOVE_THRASH].target);
printf(",\"DOUBLE_EDGE\":[%u,%u,%u,%u,%u]",MOVE_DOUBLE_EDGE,gBattleMoves[MOVE_DOUBLE_EDGE].power,gBattleMoves[MOVE_DOUBLE_EDGE].type,gBattleMoves[MOVE_DOUBLE_EDGE].effect,gBattleMoves[MOVE_DOUBLE_EDGE].target);
printf(",\"TAIL_WHIP\":[%u,%u,%u,%u,%u]",MOVE_TAIL_WHIP,gBattleMoves[MOVE_TAIL_WHIP].power,gBattleMoves[MOVE_TAIL_WHIP].type,gBattleMoves[MOVE_TAIL_WHIP].effect,gBattleMoves[MOVE_TAIL_WHIP].target);
printf(",\"POISON_STING\":[%u,%u,%u,%u,%u]",MOVE_POISON_STING,gBattleMoves[MOVE_POISON_STING].power,gBattleMoves[MOVE_POISON_STING].type,gBattleMoves[MOVE_POISON_STING].effect,gBattleMoves[MOVE_POISON_STING].target);
printf(",\"TWINEEDLE\":[%u,%u,%u,%u,%u]",MOVE_TWINEEDLE,gBattleMoves[MOVE_TWINEEDLE].power,gBattleMoves[MOVE_TWINEEDLE].type,gBattleMoves[MOVE_TWINEEDLE].effect,gBattleMoves[MOVE_TWINEEDLE].target);
printf(",\"PIN_MISSILE\":[%u,%u,%u,%u,%u]",MOVE_PIN_MISSILE,gBattleMoves[MOVE_PIN_MISSILE].power,gBattleMoves[MOVE_PIN_MISSILE].type,gBattleMoves[MOVE_PIN_MISSILE].effect,gBattleMoves[MOVE_PIN_MISSILE].target);
printf(",\"LEER\":[%u,%u,%u,%u,%u]",MOVE_LEER,gBattleMoves[MOVE_LEER].power,gBattleMoves[MOVE_LEER].type,gBattleMoves[MOVE_LEER].effect,gBattleMoves[MOVE_LEER].target);
printf(",\"BITE\":[%u,%u,%u,%u,%u]",MOVE_BITE,gBattleMoves[MOVE_BITE].power,gBattleMoves[MOVE_BITE].type,gBattleMoves[MOVE_BITE].effect,gBattleMoves[MOVE_BITE].target);
printf(",\"GROWL\":[%u,%u,%u,%u,%u]",MOVE_GROWL,gBattleMoves[MOVE_GROWL].power,gBattleMoves[MOVE_GROWL].type,gBattleMoves[MOVE_GROWL].effect,gBattleMoves[MOVE_GROWL].target);
printf(",\"ROAR\":[%u,%u,%u,%u,%u]",MOVE_ROAR,gBattleMoves[MOVE_ROAR].power,gBattleMoves[MOVE_ROAR].type,gBattleMoves[MOVE_ROAR].effect,gBattleMoves[MOVE_ROAR].target);
printf(",\"SING\":[%u,%u,%u,%u,%u]",MOVE_SING,gBattleMoves[MOVE_SING].power,gBattleMoves[MOVE_SING].type,gBattleMoves[MOVE_SING].effect,gBattleMoves[MOVE_SING].target);
printf(",\"SUPERSONIC\":[%u,%u,%u,%u,%u]",MOVE_SUPERSONIC,gBattleMoves[MOVE_SUPERSONIC].power,gBattleMoves[MOVE_SUPERSONIC].type,gBattleMoves[MOVE_SUPERSONIC].effect,gBattleMoves[MOVE_SUPERSONIC].target);
printf(",\"SONIC_BOOM\":[%u,%u,%u,%u,%u]",MOVE_SONIC_BOOM,gBattleMoves[MOVE_SONIC_BOOM].power,gBattleMoves[MOVE_SONIC_BOOM].type,gBattleMoves[MOVE_SONIC_BOOM].effect,gBattleMoves[MOVE_SONIC_BOOM].target);
printf(",\"DISABLE\":[%u,%u,%u,%u,%u]",MOVE_DISABLE,gBattleMoves[MOVE_DISABLE].power,gBattleMoves[MOVE_DISABLE].type,gBattleMoves[MOVE_DISABLE].effect,gBattleMoves[MOVE_DISABLE].target);
printf(",\"ACID\":[%u,%u,%u,%u,%u]",MOVE_ACID,gBattleMoves[MOVE_ACID].power,gBattleMoves[MOVE_ACID].type,gBattleMoves[MOVE_ACID].effect,gBattleMoves[MOVE_ACID].target);
printf(",\"EMBER\":[%u,%u,%u,%u,%u]",MOVE_EMBER,gBattleMoves[MOVE_EMBER].power,gBattleMoves[MOVE_EMBER].type,gBattleMoves[MOVE_EMBER].effect,gBattleMoves[MOVE_EMBER].target);
printf(",\"FLAMETHROWER\":[%u,%u,%u,%u,%u]",MOVE_FLAMETHROWER,gBattleMoves[MOVE_FLAMETHROWER].power,gBattleMoves[MOVE_FLAMETHROWER].type,gBattleMoves[MOVE_FLAMETHROWER].effect,gBattleMoves[MOVE_FLAMETHROWER].target);
printf(",\"MIST\":[%u,%u,%u,%u,%u]",MOVE_MIST,gBattleMoves[MOVE_MIST].power,gBattleMoves[MOVE_MIST].type,gBattleMoves[MOVE_MIST].effect,gBattleMoves[MOVE_MIST].target);
printf(",\"WATER_GUN\":[%u,%u,%u,%u,%u]",MOVE_WATER_GUN,gBattleMoves[MOVE_WATER_GUN].power,gBattleMoves[MOVE_WATER_GUN].type,gBattleMoves[MOVE_WATER_GUN].effect,gBattleMoves[MOVE_WATER_GUN].target);
printf(",\"HYDRO_PUMP\":[%u,%u,%u,%u,%u]",MOVE_HYDRO_PUMP,gBattleMoves[MOVE_HYDRO_PUMP].power,gBattleMoves[MOVE_HYDRO_PUMP].type,gBattleMoves[MOVE_HYDRO_PUMP].effect,gBattleMoves[MOVE_HYDRO_PUMP].target);
printf(",\"SURF\":[%u,%u,%u,%u,%u]",MOVE_SURF,gBattleMoves[MOVE_SURF].power,gBattleMoves[MOVE_SURF].type,gBattleMoves[MOVE_SURF].effect,gBattleMoves[MOVE_SURF].target);
printf(",\"ICE_BEAM\":[%u,%u,%u,%u,%u]",MOVE_ICE_BEAM,gBattleMoves[MOVE_ICE_BEAM].power,gBattleMoves[MOVE_ICE_BEAM].type,gBattleMoves[MOVE_ICE_BEAM].effect,gBattleMoves[MOVE_ICE_BEAM].target);
printf(",\"BLIZZARD\":[%u,%u,%u,%u,%u]",MOVE_BLIZZARD,gBattleMoves[MOVE_BLIZZARD].power,gBattleMoves[MOVE_BLIZZARD].type,gBattleMoves[MOVE_BLIZZARD].effect,gBattleMoves[MOVE_BLIZZARD].target);
printf(",\"PSYBEAM\":[%u,%u,%u,%u,%u]",MOVE_PSYBEAM,gBattleMoves[MOVE_PSYBEAM].power,gBattleMoves[MOVE_PSYBEAM].type,gBattleMoves[MOVE_PSYBEAM].effect,gBattleMoves[MOVE_PSYBEAM].target);
printf(",\"BUBBLE_BEAM\":[%u,%u,%u,%u,%u]",MOVE_BUBBLE_BEAM,gBattleMoves[MOVE_BUBBLE_BEAM].power,gBattleMoves[MOVE_BUBBLE_BEAM].type,gBattleMoves[MOVE_BUBBLE_BEAM].effect,gBattleMoves[MOVE_BUBBLE_BEAM].target);
printf(",\"AURORA_BEAM\":[%u,%u,%u,%u,%u]",MOVE_AURORA_BEAM,gBattleMoves[MOVE_AURORA_BEAM].power,gBattleMoves[MOVE_AURORA_BEAM].type,gBattleMoves[MOVE_AURORA_BEAM].effect,gBattleMoves[MOVE_AURORA_BEAM].target);
printf(",\"HYPER_BEAM\":[%u,%u,%u,%u,%u]",MOVE_HYPER_BEAM,gBattleMoves[MOVE_HYPER_BEAM].power,gBattleMoves[MOVE_HYPER_BEAM].type,gBattleMoves[MOVE_HYPER_BEAM].effect,gBattleMoves[MOVE_HYPER_BEAM].target);
printf(",\"PECK\":[%u,%u,%u,%u,%u]",MOVE_PECK,gBattleMoves[MOVE_PECK].power,gBattleMoves[MOVE_PECK].type,gBattleMoves[MOVE_PECK].effect,gBattleMoves[MOVE_PECK].target);
printf(",\"DRILL_PECK\":[%u,%u,%u,%u,%u]",MOVE_DRILL_PECK,gBattleMoves[MOVE_DRILL_PECK].power,gBattleMoves[MOVE_DRILL_PECK].type,gBattleMoves[MOVE_DRILL_PECK].effect,gBattleMoves[MOVE_DRILL_PECK].target);
printf(",\"SUBMISSION\":[%u,%u,%u,%u,%u]",MOVE_SUBMISSION,gBattleMoves[MOVE_SUBMISSION].power,gBattleMoves[MOVE_SUBMISSION].type,gBattleMoves[MOVE_SUBMISSION].effect,gBattleMoves[MOVE_SUBMISSION].target);
printf(",\"LOW_KICK\":[%u,%u,%u,%u,%u]",MOVE_LOW_KICK,gBattleMoves[MOVE_LOW_KICK].power,gBattleMoves[MOVE_LOW_KICK].type,gBattleMoves[MOVE_LOW_KICK].effect,gBattleMoves[MOVE_LOW_KICK].target);
printf(",\"COUNTER\":[%u,%u,%u,%u,%u]",MOVE_COUNTER,gBattleMoves[MOVE_COUNTER].power,gBattleMoves[MOVE_COUNTER].type,gBattleMoves[MOVE_COUNTER].effect,gBattleMoves[MOVE_COUNTER].target);
printf(",\"SEISMIC_TOSS\":[%u,%u,%u,%u,%u]",MOVE_SEISMIC_TOSS,gBattleMoves[MOVE_SEISMIC_TOSS].power,gBattleMoves[MOVE_SEISMIC_TOSS].type,gBattleMoves[MOVE_SEISMIC_TOSS].effect,gBattleMoves[MOVE_SEISMIC_TOSS].target);
printf(",\"STRENGTH\":[%u,%u,%u,%u,%u]",MOVE_STRENGTH,gBattleMoves[MOVE_STRENGTH].power,gBattleMoves[MOVE_STRENGTH].type,gBattleMoves[MOVE_STRENGTH].effect,gBattleMoves[MOVE_STRENGTH].target);
printf(",\"ABSORB\":[%u,%u,%u,%u,%u]",MOVE_ABSORB,gBattleMoves[MOVE_ABSORB].power,gBattleMoves[MOVE_ABSORB].type,gBattleMoves[MOVE_ABSORB].effect,gBattleMoves[MOVE_ABSORB].target);
printf(",\"MEGA_DRAIN\":[%u,%u,%u,%u,%u]",MOVE_MEGA_DRAIN,gBattleMoves[MOVE_MEGA_DRAIN].power,gBattleMoves[MOVE_MEGA_DRAIN].type,gBattleMoves[MOVE_MEGA_DRAIN].effect,gBattleMoves[MOVE_MEGA_DRAIN].target);
printf(",\"LEECH_SEED\":[%u,%u,%u,%u,%u]",MOVE_LEECH_SEED,gBattleMoves[MOVE_LEECH_SEED].power,gBattleMoves[MOVE_LEECH_SEED].type,gBattleMoves[MOVE_LEECH_SEED].effect,gBattleMoves[MOVE_LEECH_SEED].target);
printf(",\"GROWTH\":[%u,%u,%u,%u,%u]",MOVE_GROWTH,gBattleMoves[MOVE_GROWTH].power,gBattleMoves[MOVE_GROWTH].type,gBattleMoves[MOVE_GROWTH].effect,gBattleMoves[MOVE_GROWTH].target);
printf(",\"RAZOR_LEAF\":[%u,%u,%u,%u,%u]",MOVE_RAZOR_LEAF,gBattleMoves[MOVE_RAZOR_LEAF].power,gBattleMoves[MOVE_RAZOR_LEAF].type,gBattleMoves[MOVE_RAZOR_LEAF].effect,gBattleMoves[MOVE_RAZOR_LEAF].target);
printf(",\"SOLAR_BEAM\":[%u,%u,%u,%u,%u]",MOVE_SOLAR_BEAM,gBattleMoves[MOVE_SOLAR_BEAM].power,gBattleMoves[MOVE_SOLAR_BEAM].type,gBattleMoves[MOVE_SOLAR_BEAM].effect,gBattleMoves[MOVE_SOLAR_BEAM].target);
printf(",\"POISON_POWDER\":[%u,%u,%u,%u,%u]",MOVE_POISON_POWDER,gBattleMoves[MOVE_POISON_POWDER].power,gBattleMoves[MOVE_POISON_POWDER].type,gBattleMoves[MOVE_POISON_POWDER].effect,gBattleMoves[MOVE_POISON_POWDER].target);
printf(",\"STUN_SPORE\":[%u,%u,%u,%u,%u]",MOVE_STUN_SPORE,gBattleMoves[MOVE_STUN_SPORE].power,gBattleMoves[MOVE_STUN_SPORE].type,gBattleMoves[MOVE_STUN_SPORE].effect,gBattleMoves[MOVE_STUN_SPORE].target);
printf(",\"SLEEP_POWDER\":[%u,%u,%u,%u,%u]",MOVE_SLEEP_POWDER,gBattleMoves[MOVE_SLEEP_POWDER].power,gBattleMoves[MOVE_SLEEP_POWDER].type,gBattleMoves[MOVE_SLEEP_POWDER].effect,gBattleMoves[MOVE_SLEEP_POWDER].target);
printf(",\"PETAL_DANCE\":[%u,%u,%u,%u,%u]",MOVE_PETAL_DANCE,gBattleMoves[MOVE_PETAL_DANCE].power,gBattleMoves[MOVE_PETAL_DANCE].type,gBattleMoves[MOVE_PETAL_DANCE].effect,gBattleMoves[MOVE_PETAL_DANCE].target);
printf(",\"STRING_SHOT\":[%u,%u,%u,%u,%u]",MOVE_STRING_SHOT,gBattleMoves[MOVE_STRING_SHOT].power,gBattleMoves[MOVE_STRING_SHOT].type,gBattleMoves[MOVE_STRING_SHOT].effect,gBattleMoves[MOVE_STRING_SHOT].target);
printf(",\"DRAGON_RAGE\":[%u,%u,%u,%u,%u]",MOVE_DRAGON_RAGE,gBattleMoves[MOVE_DRAGON_RAGE].power,gBattleMoves[MOVE_DRAGON_RAGE].type,gBattleMoves[MOVE_DRAGON_RAGE].effect,gBattleMoves[MOVE_DRAGON_RAGE].target);
printf(",\"FIRE_SPIN\":[%u,%u,%u,%u,%u]",MOVE_FIRE_SPIN,gBattleMoves[MOVE_FIRE_SPIN].power,gBattleMoves[MOVE_FIRE_SPIN].type,gBattleMoves[MOVE_FIRE_SPIN].effect,gBattleMoves[MOVE_FIRE_SPIN].target);
printf(",\"THUNDER_SHOCK\":[%u,%u,%u,%u,%u]",MOVE_THUNDER_SHOCK,gBattleMoves[MOVE_THUNDER_SHOCK].power,gBattleMoves[MOVE_THUNDER_SHOCK].type,gBattleMoves[MOVE_THUNDER_SHOCK].effect,gBattleMoves[MOVE_THUNDER_SHOCK].target);
printf(",\"THUNDERBOLT\":[%u,%u,%u,%u,%u]",MOVE_THUNDERBOLT,gBattleMoves[MOVE_THUNDERBOLT].power,gBattleMoves[MOVE_THUNDERBOLT].type,gBattleMoves[MOVE_THUNDERBOLT].effect,gBattleMoves[MOVE_THUNDERBOLT].target);
printf(",\"THUNDER_WAVE\":[%u,%u,%u,%u,%u]",MOVE_THUNDER_WAVE,gBattleMoves[MOVE_THUNDER_WAVE].power,gBattleMoves[MOVE_THUNDER_WAVE].type,gBattleMoves[MOVE_THUNDER_WAVE].effect,gBattleMoves[MOVE_THUNDER_WAVE].target);
printf(",\"THUNDER\":[%u,%u,%u,%u,%u]",MOVE_THUNDER,gBattleMoves[MOVE_THUNDER].power,gBattleMoves[MOVE_THUNDER].type,gBattleMoves[MOVE_THUNDER].effect,gBattleMoves[MOVE_THUNDER].target);
printf(",\"ROCK_THROW\":[%u,%u,%u,%u,%u]",MOVE_ROCK_THROW,gBattleMoves[MOVE_ROCK_THROW].power,gBattleMoves[MOVE_ROCK_THROW].type,gBattleMoves[MOVE_ROCK_THROW].effect,gBattleMoves[MOVE_ROCK_THROW].target);
printf(",\"EARTHQUAKE\":[%u,%u,%u,%u,%u]",MOVE_EARTHQUAKE,gBattleMoves[MOVE_EARTHQUAKE].power,gBattleMoves[MOVE_EARTHQUAKE].type,gBattleMoves[MOVE_EARTHQUAKE].effect,gBattleMoves[MOVE_EARTHQUAKE].target);
printf(",\"FISSURE\":[%u,%u,%u,%u,%u]",MOVE_FISSURE,gBattleMoves[MOVE_FISSURE].power,gBattleMoves[MOVE_FISSURE].type,gBattleMoves[MOVE_FISSURE].effect,gBattleMoves[MOVE_FISSURE].target);
printf(",\"DIG\":[%u,%u,%u,%u,%u]",MOVE_DIG,gBattleMoves[MOVE_DIG].power,gBattleMoves[MOVE_DIG].type,gBattleMoves[MOVE_DIG].effect,gBattleMoves[MOVE_DIG].target);
printf(",\"TOXIC\":[%u,%u,%u,%u,%u]",MOVE_TOXIC,gBattleMoves[MOVE_TOXIC].power,gBattleMoves[MOVE_TOXIC].type,gBattleMoves[MOVE_TOXIC].effect,gBattleMoves[MOVE_TOXIC].target);
printf(",\"CONFUSION\":[%u,%u,%u,%u,%u]",MOVE_CONFUSION,gBattleMoves[MOVE_CONFUSION].power,gBattleMoves[MOVE_CONFUSION].type,gBattleMoves[MOVE_CONFUSION].effect,gBattleMoves[MOVE_CONFUSION].target);
printf(",\"PSYCHIC\":[%u,%u,%u,%u,%u]",MOVE_PSYCHIC,gBattleMoves[MOVE_PSYCHIC].power,gBattleMoves[MOVE_PSYCHIC].type,gBattleMoves[MOVE_PSYCHIC].effect,gBattleMoves[MOVE_PSYCHIC].target);
printf(",\"HYPNOSIS\":[%u,%u,%u,%u,%u]",MOVE_HYPNOSIS,gBattleMoves[MOVE_HYPNOSIS].power,gBattleMoves[MOVE_HYPNOSIS].type,gBattleMoves[MOVE_HYPNOSIS].effect,gBattleMoves[MOVE_HYPNOSIS].target);
printf(",\"MEDITATE\":[%u,%u,%u,%u,%u]",MOVE_MEDITATE,gBattleMoves[MOVE_MEDITATE].power,gBattleMoves[MOVE_MEDITATE].type,gBattleMoves[MOVE_MEDITATE].effect,gBattleMoves[MOVE_MEDITATE].target);
printf(",\"AGILITY\":[%u,%u,%u,%u,%u]",MOVE_AGILITY,gBattleMoves[MOVE_AGILITY].power,gBattleMoves[MOVE_AGILITY].type,gBattleMoves[MOVE_AGILITY].effect,gBattleMoves[MOVE_AGILITY].target);
printf(",\"QUICK_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_QUICK_ATTACK,gBattleMoves[MOVE_QUICK_ATTACK].power,gBattleMoves[MOVE_QUICK_ATTACK].type,gBattleMoves[MOVE_QUICK_ATTACK].effect,gBattleMoves[MOVE_QUICK_ATTACK].target);
printf(",\"RAGE\":[%u,%u,%u,%u,%u]",MOVE_RAGE,gBattleMoves[MOVE_RAGE].power,gBattleMoves[MOVE_RAGE].type,gBattleMoves[MOVE_RAGE].effect,gBattleMoves[MOVE_RAGE].target);
printf(",\"TELEPORT\":[%u,%u,%u,%u,%u]",MOVE_TELEPORT,gBattleMoves[MOVE_TELEPORT].power,gBattleMoves[MOVE_TELEPORT].type,gBattleMoves[MOVE_TELEPORT].effect,gBattleMoves[MOVE_TELEPORT].target);
printf(",\"NIGHT_SHADE\":[%u,%u,%u,%u,%u]",MOVE_NIGHT_SHADE,gBattleMoves[MOVE_NIGHT_SHADE].power,gBattleMoves[MOVE_NIGHT_SHADE].type,gBattleMoves[MOVE_NIGHT_SHADE].effect,gBattleMoves[MOVE_NIGHT_SHADE].target);
printf(",\"MIMIC\":[%u,%u,%u,%u,%u]",MOVE_MIMIC,gBattleMoves[MOVE_MIMIC].power,gBattleMoves[MOVE_MIMIC].type,gBattleMoves[MOVE_MIMIC].effect,gBattleMoves[MOVE_MIMIC].target);
printf(",\"SCREECH\":[%u,%u,%u,%u,%u]",MOVE_SCREECH,gBattleMoves[MOVE_SCREECH].power,gBattleMoves[MOVE_SCREECH].type,gBattleMoves[MOVE_SCREECH].effect,gBattleMoves[MOVE_SCREECH].target);
printf(",\"DOUBLE_TEAM\":[%u,%u,%u,%u,%u]",MOVE_DOUBLE_TEAM,gBattleMoves[MOVE_DOUBLE_TEAM].power,gBattleMoves[MOVE_DOUBLE_TEAM].type,gBattleMoves[MOVE_DOUBLE_TEAM].effect,gBattleMoves[MOVE_DOUBLE_TEAM].target);
printf(",\"RECOVER\":[%u,%u,%u,%u,%u]",MOVE_RECOVER,gBattleMoves[MOVE_RECOVER].power,gBattleMoves[MOVE_RECOVER].type,gBattleMoves[MOVE_RECOVER].effect,gBattleMoves[MOVE_RECOVER].target);
printf(",\"HARDEN\":[%u,%u,%u,%u,%u]",MOVE_HARDEN,gBattleMoves[MOVE_HARDEN].power,gBattleMoves[MOVE_HARDEN].type,gBattleMoves[MOVE_HARDEN].effect,gBattleMoves[MOVE_HARDEN].target);
printf(",\"MINIMIZE\":[%u,%u,%u,%u,%u]",MOVE_MINIMIZE,gBattleMoves[MOVE_MINIMIZE].power,gBattleMoves[MOVE_MINIMIZE].type,gBattleMoves[MOVE_MINIMIZE].effect,gBattleMoves[MOVE_MINIMIZE].target);
printf(",\"SMOKESCREEN\":[%u,%u,%u,%u,%u]",MOVE_SMOKESCREEN,gBattleMoves[MOVE_SMOKESCREEN].power,gBattleMoves[MOVE_SMOKESCREEN].type,gBattleMoves[MOVE_SMOKESCREEN].effect,gBattleMoves[MOVE_SMOKESCREEN].target);
printf(",\"CONFUSE_RAY\":[%u,%u,%u,%u,%u]",MOVE_CONFUSE_RAY,gBattleMoves[MOVE_CONFUSE_RAY].power,gBattleMoves[MOVE_CONFUSE_RAY].type,gBattleMoves[MOVE_CONFUSE_RAY].effect,gBattleMoves[MOVE_CONFUSE_RAY].target);
printf(",\"WITHDRAW\":[%u,%u,%u,%u,%u]",MOVE_WITHDRAW,gBattleMoves[MOVE_WITHDRAW].power,gBattleMoves[MOVE_WITHDRAW].type,gBattleMoves[MOVE_WITHDRAW].effect,gBattleMoves[MOVE_WITHDRAW].target);
printf(",\"DEFENSE_CURL\":[%u,%u,%u,%u,%u]",MOVE_DEFENSE_CURL,gBattleMoves[MOVE_DEFENSE_CURL].power,gBattleMoves[MOVE_DEFENSE_CURL].type,gBattleMoves[MOVE_DEFENSE_CURL].effect,gBattleMoves[MOVE_DEFENSE_CURL].target);
printf(",\"BARRIER\":[%u,%u,%u,%u,%u]",MOVE_BARRIER,gBattleMoves[MOVE_BARRIER].power,gBattleMoves[MOVE_BARRIER].type,gBattleMoves[MOVE_BARRIER].effect,gBattleMoves[MOVE_BARRIER].target);
printf(",\"LIGHT_SCREEN\":[%u,%u,%u,%u,%u]",MOVE_LIGHT_SCREEN,gBattleMoves[MOVE_LIGHT_SCREEN].power,gBattleMoves[MOVE_LIGHT_SCREEN].type,gBattleMoves[MOVE_LIGHT_SCREEN].effect,gBattleMoves[MOVE_LIGHT_SCREEN].target);
printf(",\"HAZE\":[%u,%u,%u,%u,%u]",MOVE_HAZE,gBattleMoves[MOVE_HAZE].power,gBattleMoves[MOVE_HAZE].type,gBattleMoves[MOVE_HAZE].effect,gBattleMoves[MOVE_HAZE].target);
printf(",\"REFLECT\":[%u,%u,%u,%u,%u]",MOVE_REFLECT,gBattleMoves[MOVE_REFLECT].power,gBattleMoves[MOVE_REFLECT].type,gBattleMoves[MOVE_REFLECT].effect,gBattleMoves[MOVE_REFLECT].target);
printf(",\"FOCUS_ENERGY\":[%u,%u,%u,%u,%u]",MOVE_FOCUS_ENERGY,gBattleMoves[MOVE_FOCUS_ENERGY].power,gBattleMoves[MOVE_FOCUS_ENERGY].type,gBattleMoves[MOVE_FOCUS_ENERGY].effect,gBattleMoves[MOVE_FOCUS_ENERGY].target);
printf(",\"BIDE\":[%u,%u,%u,%u,%u]",MOVE_BIDE,gBattleMoves[MOVE_BIDE].power,gBattleMoves[MOVE_BIDE].type,gBattleMoves[MOVE_BIDE].effect,gBattleMoves[MOVE_BIDE].target);
printf(",\"METRONOME\":[%u,%u,%u,%u,%u]",MOVE_METRONOME,gBattleMoves[MOVE_METRONOME].power,gBattleMoves[MOVE_METRONOME].type,gBattleMoves[MOVE_METRONOME].effect,gBattleMoves[MOVE_METRONOME].target);
printf(",\"MIRROR_MOVE\":[%u,%u,%u,%u,%u]",MOVE_MIRROR_MOVE,gBattleMoves[MOVE_MIRROR_MOVE].power,gBattleMoves[MOVE_MIRROR_MOVE].type,gBattleMoves[MOVE_MIRROR_MOVE].effect,gBattleMoves[MOVE_MIRROR_MOVE].target);
printf(",\"SELF_DESTRUCT\":[%u,%u,%u,%u,%u]",MOVE_SELF_DESTRUCT,gBattleMoves[MOVE_SELF_DESTRUCT].power,gBattleMoves[MOVE_SELF_DESTRUCT].type,gBattleMoves[MOVE_SELF_DESTRUCT].effect,gBattleMoves[MOVE_SELF_DESTRUCT].target);
printf(",\"EGG_BOMB\":[%u,%u,%u,%u,%u]",MOVE_EGG_BOMB,gBattleMoves[MOVE_EGG_BOMB].power,gBattleMoves[MOVE_EGG_BOMB].type,gBattleMoves[MOVE_EGG_BOMB].effect,gBattleMoves[MOVE_EGG_BOMB].target);
printf(",\"LICK\":[%u,%u,%u,%u,%u]",MOVE_LICK,gBattleMoves[MOVE_LICK].power,gBattleMoves[MOVE_LICK].type,gBattleMoves[MOVE_LICK].effect,gBattleMoves[MOVE_LICK].target);
printf(",\"SMOG\":[%u,%u,%u,%u,%u]",MOVE_SMOG,gBattleMoves[MOVE_SMOG].power,gBattleMoves[MOVE_SMOG].type,gBattleMoves[MOVE_SMOG].effect,gBattleMoves[MOVE_SMOG].target);
printf(",\"SLUDGE\":[%u,%u,%u,%u,%u]",MOVE_SLUDGE,gBattleMoves[MOVE_SLUDGE].power,gBattleMoves[MOVE_SLUDGE].type,gBattleMoves[MOVE_SLUDGE].effect,gBattleMoves[MOVE_SLUDGE].target);
printf(",\"BONE_CLUB\":[%u,%u,%u,%u,%u]",MOVE_BONE_CLUB,gBattleMoves[MOVE_BONE_CLUB].power,gBattleMoves[MOVE_BONE_CLUB].type,gBattleMoves[MOVE_BONE_CLUB].effect,gBattleMoves[MOVE_BONE_CLUB].target);
printf(",\"FIRE_BLAST\":[%u,%u,%u,%u,%u]",MOVE_FIRE_BLAST,gBattleMoves[MOVE_FIRE_BLAST].power,gBattleMoves[MOVE_FIRE_BLAST].type,gBattleMoves[MOVE_FIRE_BLAST].effect,gBattleMoves[MOVE_FIRE_BLAST].target);
printf(",\"WATERFALL\":[%u,%u,%u,%u,%u]",MOVE_WATERFALL,gBattleMoves[MOVE_WATERFALL].power,gBattleMoves[MOVE_WATERFALL].type,gBattleMoves[MOVE_WATERFALL].effect,gBattleMoves[MOVE_WATERFALL].target);
printf(",\"CLAMP\":[%u,%u,%u,%u,%u]",MOVE_CLAMP,gBattleMoves[MOVE_CLAMP].power,gBattleMoves[MOVE_CLAMP].type,gBattleMoves[MOVE_CLAMP].effect,gBattleMoves[MOVE_CLAMP].target);
printf(",\"SWIFT\":[%u,%u,%u,%u,%u]",MOVE_SWIFT,gBattleMoves[MOVE_SWIFT].power,gBattleMoves[MOVE_SWIFT].type,gBattleMoves[MOVE_SWIFT].effect,gBattleMoves[MOVE_SWIFT].target);
printf(",\"SKULL_BASH\":[%u,%u,%u,%u,%u]",MOVE_SKULL_BASH,gBattleMoves[MOVE_SKULL_BASH].power,gBattleMoves[MOVE_SKULL_BASH].type,gBattleMoves[MOVE_SKULL_BASH].effect,gBattleMoves[MOVE_SKULL_BASH].target);
printf(",\"SPIKE_CANNON\":[%u,%u,%u,%u,%u]",MOVE_SPIKE_CANNON,gBattleMoves[MOVE_SPIKE_CANNON].power,gBattleMoves[MOVE_SPIKE_CANNON].type,gBattleMoves[MOVE_SPIKE_CANNON].effect,gBattleMoves[MOVE_SPIKE_CANNON].target);
printf(",\"CONSTRICT\":[%u,%u,%u,%u,%u]",MOVE_CONSTRICT,gBattleMoves[MOVE_CONSTRICT].power,gBattleMoves[MOVE_CONSTRICT].type,gBattleMoves[MOVE_CONSTRICT].effect,gBattleMoves[MOVE_CONSTRICT].target);
printf(",\"AMNESIA\":[%u,%u,%u,%u,%u]",MOVE_AMNESIA,gBattleMoves[MOVE_AMNESIA].power,gBattleMoves[MOVE_AMNESIA].type,gBattleMoves[MOVE_AMNESIA].effect,gBattleMoves[MOVE_AMNESIA].target);
printf(",\"KINESIS\":[%u,%u,%u,%u,%u]",MOVE_KINESIS,gBattleMoves[MOVE_KINESIS].power,gBattleMoves[MOVE_KINESIS].type,gBattleMoves[MOVE_KINESIS].effect,gBattleMoves[MOVE_KINESIS].target);
printf(",\"SOFT_BOILED\":[%u,%u,%u,%u,%u]",MOVE_SOFT_BOILED,gBattleMoves[MOVE_SOFT_BOILED].power,gBattleMoves[MOVE_SOFT_BOILED].type,gBattleMoves[MOVE_SOFT_BOILED].effect,gBattleMoves[MOVE_SOFT_BOILED].target);
printf(",\"HI_JUMP_KICK\":[%u,%u,%u,%u,%u]",MOVE_HI_JUMP_KICK,gBattleMoves[MOVE_HI_JUMP_KICK].power,gBattleMoves[MOVE_HI_JUMP_KICK].type,gBattleMoves[MOVE_HI_JUMP_KICK].effect,gBattleMoves[MOVE_HI_JUMP_KICK].target);
printf(",\"GLARE\":[%u,%u,%u,%u,%u]",MOVE_GLARE,gBattleMoves[MOVE_GLARE].power,gBattleMoves[MOVE_GLARE].type,gBattleMoves[MOVE_GLARE].effect,gBattleMoves[MOVE_GLARE].target);
printf(",\"DREAM_EATER\":[%u,%u,%u,%u,%u]",MOVE_DREAM_EATER,gBattleMoves[MOVE_DREAM_EATER].power,gBattleMoves[MOVE_DREAM_EATER].type,gBattleMoves[MOVE_DREAM_EATER].effect,gBattleMoves[MOVE_DREAM_EATER].target);
printf(",\"POISON_GAS\":[%u,%u,%u,%u,%u]",MOVE_POISON_GAS,gBattleMoves[MOVE_POISON_GAS].power,gBattleMoves[MOVE_POISON_GAS].type,gBattleMoves[MOVE_POISON_GAS].effect,gBattleMoves[MOVE_POISON_GAS].target);
printf(",\"BARRAGE\":[%u,%u,%u,%u,%u]",MOVE_BARRAGE,gBattleMoves[MOVE_BARRAGE].power,gBattleMoves[MOVE_BARRAGE].type,gBattleMoves[MOVE_BARRAGE].effect,gBattleMoves[MOVE_BARRAGE].target);
printf(",\"LEECH_LIFE\":[%u,%u,%u,%u,%u]",MOVE_LEECH_LIFE,gBattleMoves[MOVE_LEECH_LIFE].power,gBattleMoves[MOVE_LEECH_LIFE].type,gBattleMoves[MOVE_LEECH_LIFE].effect,gBattleMoves[MOVE_LEECH_LIFE].target);
printf(",\"LOVELY_KISS\":[%u,%u,%u,%u,%u]",MOVE_LOVELY_KISS,gBattleMoves[MOVE_LOVELY_KISS].power,gBattleMoves[MOVE_LOVELY_KISS].type,gBattleMoves[MOVE_LOVELY_KISS].effect,gBattleMoves[MOVE_LOVELY_KISS].target);
printf(",\"SKY_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_SKY_ATTACK,gBattleMoves[MOVE_SKY_ATTACK].power,gBattleMoves[MOVE_SKY_ATTACK].type,gBattleMoves[MOVE_SKY_ATTACK].effect,gBattleMoves[MOVE_SKY_ATTACK].target);
printf(",\"TRANSFORM\":[%u,%u,%u,%u,%u]",MOVE_TRANSFORM,gBattleMoves[MOVE_TRANSFORM].power,gBattleMoves[MOVE_TRANSFORM].type,gBattleMoves[MOVE_TRANSFORM].effect,gBattleMoves[MOVE_TRANSFORM].target);
printf(",\"BUBBLE\":[%u,%u,%u,%u,%u]",MOVE_BUBBLE,gBattleMoves[MOVE_BUBBLE].power,gBattleMoves[MOVE_BUBBLE].type,gBattleMoves[MOVE_BUBBLE].effect,gBattleMoves[MOVE_BUBBLE].target);
printf(",\"DIZZY_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_DIZZY_PUNCH,gBattleMoves[MOVE_DIZZY_PUNCH].power,gBattleMoves[MOVE_DIZZY_PUNCH].type,gBattleMoves[MOVE_DIZZY_PUNCH].effect,gBattleMoves[MOVE_DIZZY_PUNCH].target);
printf(",\"SPORE\":[%u,%u,%u,%u,%u]",MOVE_SPORE,gBattleMoves[MOVE_SPORE].power,gBattleMoves[MOVE_SPORE].type,gBattleMoves[MOVE_SPORE].effect,gBattleMoves[MOVE_SPORE].target);
printf(",\"FLASH\":[%u,%u,%u,%u,%u]",MOVE_FLASH,gBattleMoves[MOVE_FLASH].power,gBattleMoves[MOVE_FLASH].type,gBattleMoves[MOVE_FLASH].effect,gBattleMoves[MOVE_FLASH].target);
printf(",\"PSYWAVE\":[%u,%u,%u,%u,%u]",MOVE_PSYWAVE,gBattleMoves[MOVE_PSYWAVE].power,gBattleMoves[MOVE_PSYWAVE].type,gBattleMoves[MOVE_PSYWAVE].effect,gBattleMoves[MOVE_PSYWAVE].target);
printf(",\"SPLASH\":[%u,%u,%u,%u,%u]",MOVE_SPLASH,gBattleMoves[MOVE_SPLASH].power,gBattleMoves[MOVE_SPLASH].type,gBattleMoves[MOVE_SPLASH].effect,gBattleMoves[MOVE_SPLASH].target);
printf(",\"ACID_ARMOR\":[%u,%u,%u,%u,%u]",MOVE_ACID_ARMOR,gBattleMoves[MOVE_ACID_ARMOR].power,gBattleMoves[MOVE_ACID_ARMOR].type,gBattleMoves[MOVE_ACID_ARMOR].effect,gBattleMoves[MOVE_ACID_ARMOR].target);
printf(",\"CRABHAMMER\":[%u,%u,%u,%u,%u]",MOVE_CRABHAMMER,gBattleMoves[MOVE_CRABHAMMER].power,gBattleMoves[MOVE_CRABHAMMER].type,gBattleMoves[MOVE_CRABHAMMER].effect,gBattleMoves[MOVE_CRABHAMMER].target);
printf(",\"EXPLOSION\":[%u,%u,%u,%u,%u]",MOVE_EXPLOSION,gBattleMoves[MOVE_EXPLOSION].power,gBattleMoves[MOVE_EXPLOSION].type,gBattleMoves[MOVE_EXPLOSION].effect,gBattleMoves[MOVE_EXPLOSION].target);
printf(",\"FURY_SWIPES\":[%u,%u,%u,%u,%u]",MOVE_FURY_SWIPES,gBattleMoves[MOVE_FURY_SWIPES].power,gBattleMoves[MOVE_FURY_SWIPES].type,gBattleMoves[MOVE_FURY_SWIPES].effect,gBattleMoves[MOVE_FURY_SWIPES].target);
printf(",\"BONEMERANG\":[%u,%u,%u,%u,%u]",MOVE_BONEMERANG,gBattleMoves[MOVE_BONEMERANG].power,gBattleMoves[MOVE_BONEMERANG].type,gBattleMoves[MOVE_BONEMERANG].effect,gBattleMoves[MOVE_BONEMERANG].target);
printf(",\"REST\":[%u,%u,%u,%u,%u]",MOVE_REST,gBattleMoves[MOVE_REST].power,gBattleMoves[MOVE_REST].type,gBattleMoves[MOVE_REST].effect,gBattleMoves[MOVE_REST].target);
printf(",\"ROCK_SLIDE\":[%u,%u,%u,%u,%u]",MOVE_ROCK_SLIDE,gBattleMoves[MOVE_ROCK_SLIDE].power,gBattleMoves[MOVE_ROCK_SLIDE].type,gBattleMoves[MOVE_ROCK_SLIDE].effect,gBattleMoves[MOVE_ROCK_SLIDE].target);
printf(",\"HYPER_FANG\":[%u,%u,%u,%u,%u]",MOVE_HYPER_FANG,gBattleMoves[MOVE_HYPER_FANG].power,gBattleMoves[MOVE_HYPER_FANG].type,gBattleMoves[MOVE_HYPER_FANG].effect,gBattleMoves[MOVE_HYPER_FANG].target);
printf(",\"SHARPEN\":[%u,%u,%u,%u,%u]",MOVE_SHARPEN,gBattleMoves[MOVE_SHARPEN].power,gBattleMoves[MOVE_SHARPEN].type,gBattleMoves[MOVE_SHARPEN].effect,gBattleMoves[MOVE_SHARPEN].target);
printf(",\"CONVERSION\":[%u,%u,%u,%u,%u]",MOVE_CONVERSION,gBattleMoves[MOVE_CONVERSION].power,gBattleMoves[MOVE_CONVERSION].type,gBattleMoves[MOVE_CONVERSION].effect,gBattleMoves[MOVE_CONVERSION].target);
printf(",\"TRI_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_TRI_ATTACK,gBattleMoves[MOVE_TRI_ATTACK].power,gBattleMoves[MOVE_TRI_ATTACK].type,gBattleMoves[MOVE_TRI_ATTACK].effect,gBattleMoves[MOVE_TRI_ATTACK].target);
printf(",\"SUPER_FANG\":[%u,%u,%u,%u,%u]",MOVE_SUPER_FANG,gBattleMoves[MOVE_SUPER_FANG].power,gBattleMoves[MOVE_SUPER_FANG].type,gBattleMoves[MOVE_SUPER_FANG].effect,gBattleMoves[MOVE_SUPER_FANG].target);
printf(",\"SLASH\":[%u,%u,%u,%u,%u]",MOVE_SLASH,gBattleMoves[MOVE_SLASH].power,gBattleMoves[MOVE_SLASH].type,gBattleMoves[MOVE_SLASH].effect,gBattleMoves[MOVE_SLASH].target);
printf(",\"SUBSTITUTE\":[%u,%u,%u,%u,%u]",MOVE_SUBSTITUTE,gBattleMoves[MOVE_SUBSTITUTE].power,gBattleMoves[MOVE_SUBSTITUTE].type,gBattleMoves[MOVE_SUBSTITUTE].effect,gBattleMoves[MOVE_SUBSTITUTE].target);
printf(",\"STRUGGLE\":[%u,%u,%u,%u,%u]",MOVE_STRUGGLE,gBattleMoves[MOVE_STRUGGLE].power,gBattleMoves[MOVE_STRUGGLE].type,gBattleMoves[MOVE_STRUGGLE].effect,gBattleMoves[MOVE_STRUGGLE].target);
printf(",\"SKETCH\":[%u,%u,%u,%u,%u]",MOVE_SKETCH,gBattleMoves[MOVE_SKETCH].power,gBattleMoves[MOVE_SKETCH].type,gBattleMoves[MOVE_SKETCH].effect,gBattleMoves[MOVE_SKETCH].target);
printf(",\"TRIPLE_KICK\":[%u,%u,%u,%u,%u]",MOVE_TRIPLE_KICK,gBattleMoves[MOVE_TRIPLE_KICK].power,gBattleMoves[MOVE_TRIPLE_KICK].type,gBattleMoves[MOVE_TRIPLE_KICK].effect,gBattleMoves[MOVE_TRIPLE_KICK].target);
printf(",\"THIEF\":[%u,%u,%u,%u,%u]",MOVE_THIEF,gBattleMoves[MOVE_THIEF].power,gBattleMoves[MOVE_THIEF].type,gBattleMoves[MOVE_THIEF].effect,gBattleMoves[MOVE_THIEF].target);
printf(",\"SPIDER_WEB\":[%u,%u,%u,%u,%u]",MOVE_SPIDER_WEB,gBattleMoves[MOVE_SPIDER_WEB].power,gBattleMoves[MOVE_SPIDER_WEB].type,gBattleMoves[MOVE_SPIDER_WEB].effect,gBattleMoves[MOVE_SPIDER_WEB].target);
printf(",\"MIND_READER\":[%u,%u,%u,%u,%u]",MOVE_MIND_READER,gBattleMoves[MOVE_MIND_READER].power,gBattleMoves[MOVE_MIND_READER].type,gBattleMoves[MOVE_MIND_READER].effect,gBattleMoves[MOVE_MIND_READER].target);
printf(",\"NIGHTMARE\":[%u,%u,%u,%u,%u]",MOVE_NIGHTMARE,gBattleMoves[MOVE_NIGHTMARE].power,gBattleMoves[MOVE_NIGHTMARE].type,gBattleMoves[MOVE_NIGHTMARE].effect,gBattleMoves[MOVE_NIGHTMARE].target);
printf(",\"FLAME_WHEEL\":[%u,%u,%u,%u,%u]",MOVE_FLAME_WHEEL,gBattleMoves[MOVE_FLAME_WHEEL].power,gBattleMoves[MOVE_FLAME_WHEEL].type,gBattleMoves[MOVE_FLAME_WHEEL].effect,gBattleMoves[MOVE_FLAME_WHEEL].target);
printf(",\"SNORE\":[%u,%u,%u,%u,%u]",MOVE_SNORE,gBattleMoves[MOVE_SNORE].power,gBattleMoves[MOVE_SNORE].type,gBattleMoves[MOVE_SNORE].effect,gBattleMoves[MOVE_SNORE].target);
printf(",\"CURSE\":[%u,%u,%u,%u,%u]",MOVE_CURSE,gBattleMoves[MOVE_CURSE].power,gBattleMoves[MOVE_CURSE].type,gBattleMoves[MOVE_CURSE].effect,gBattleMoves[MOVE_CURSE].target);
printf(",\"FLAIL\":[%u,%u,%u,%u,%u]",MOVE_FLAIL,gBattleMoves[MOVE_FLAIL].power,gBattleMoves[MOVE_FLAIL].type,gBattleMoves[MOVE_FLAIL].effect,gBattleMoves[MOVE_FLAIL].target);
printf(",\"CONVERSION_2\":[%u,%u,%u,%u,%u]",MOVE_CONVERSION_2,gBattleMoves[MOVE_CONVERSION_2].power,gBattleMoves[MOVE_CONVERSION_2].type,gBattleMoves[MOVE_CONVERSION_2].effect,gBattleMoves[MOVE_CONVERSION_2].target);
printf(",\"AEROBLAST\":[%u,%u,%u,%u,%u]",MOVE_AEROBLAST,gBattleMoves[MOVE_AEROBLAST].power,gBattleMoves[MOVE_AEROBLAST].type,gBattleMoves[MOVE_AEROBLAST].effect,gBattleMoves[MOVE_AEROBLAST].target);
printf(",\"COTTON_SPORE\":[%u,%u,%u,%u,%u]",MOVE_COTTON_SPORE,gBattleMoves[MOVE_COTTON_SPORE].power,gBattleMoves[MOVE_COTTON_SPORE].type,gBattleMoves[MOVE_COTTON_SPORE].effect,gBattleMoves[MOVE_COTTON_SPORE].target);
printf(",\"REVERSAL\":[%u,%u,%u,%u,%u]",MOVE_REVERSAL,gBattleMoves[MOVE_REVERSAL].power,gBattleMoves[MOVE_REVERSAL].type,gBattleMoves[MOVE_REVERSAL].effect,gBattleMoves[MOVE_REVERSAL].target);
printf(",\"SPITE\":[%u,%u,%u,%u,%u]",MOVE_SPITE,gBattleMoves[MOVE_SPITE].power,gBattleMoves[MOVE_SPITE].type,gBattleMoves[MOVE_SPITE].effect,gBattleMoves[MOVE_SPITE].target);
printf(",\"POWDER_SNOW\":[%u,%u,%u,%u,%u]",MOVE_POWDER_SNOW,gBattleMoves[MOVE_POWDER_SNOW].power,gBattleMoves[MOVE_POWDER_SNOW].type,gBattleMoves[MOVE_POWDER_SNOW].effect,gBattleMoves[MOVE_POWDER_SNOW].target);
printf(",\"PROTECT\":[%u,%u,%u,%u,%u]",MOVE_PROTECT,gBattleMoves[MOVE_PROTECT].power,gBattleMoves[MOVE_PROTECT].type,gBattleMoves[MOVE_PROTECT].effect,gBattleMoves[MOVE_PROTECT].target);
printf(",\"MACH_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_MACH_PUNCH,gBattleMoves[MOVE_MACH_PUNCH].power,gBattleMoves[MOVE_MACH_PUNCH].type,gBattleMoves[MOVE_MACH_PUNCH].effect,gBattleMoves[MOVE_MACH_PUNCH].target);
printf(",\"SCARY_FACE\":[%u,%u,%u,%u,%u]",MOVE_SCARY_FACE,gBattleMoves[MOVE_SCARY_FACE].power,gBattleMoves[MOVE_SCARY_FACE].type,gBattleMoves[MOVE_SCARY_FACE].effect,gBattleMoves[MOVE_SCARY_FACE].target);
printf(",\"FAINT_ATTACK\":[%u,%u,%u,%u,%u]",MOVE_FAINT_ATTACK,gBattleMoves[MOVE_FAINT_ATTACK].power,gBattleMoves[MOVE_FAINT_ATTACK].type,gBattleMoves[MOVE_FAINT_ATTACK].effect,gBattleMoves[MOVE_FAINT_ATTACK].target);
printf(",\"SWEET_KISS\":[%u,%u,%u,%u,%u]",MOVE_SWEET_KISS,gBattleMoves[MOVE_SWEET_KISS].power,gBattleMoves[MOVE_SWEET_KISS].type,gBattleMoves[MOVE_SWEET_KISS].effect,gBattleMoves[MOVE_SWEET_KISS].target);
printf(",\"BELLY_DRUM\":[%u,%u,%u,%u,%u]",MOVE_BELLY_DRUM,gBattleMoves[MOVE_BELLY_DRUM].power,gBattleMoves[MOVE_BELLY_DRUM].type,gBattleMoves[MOVE_BELLY_DRUM].effect,gBattleMoves[MOVE_BELLY_DRUM].target);
printf(",\"SLUDGE_BOMB\":[%u,%u,%u,%u,%u]",MOVE_SLUDGE_BOMB,gBattleMoves[MOVE_SLUDGE_BOMB].power,gBattleMoves[MOVE_SLUDGE_BOMB].type,gBattleMoves[MOVE_SLUDGE_BOMB].effect,gBattleMoves[MOVE_SLUDGE_BOMB].target);
printf(",\"MUD_SLAP\":[%u,%u,%u,%u,%u]",MOVE_MUD_SLAP,gBattleMoves[MOVE_MUD_SLAP].power,gBattleMoves[MOVE_MUD_SLAP].type,gBattleMoves[MOVE_MUD_SLAP].effect,gBattleMoves[MOVE_MUD_SLAP].target);
printf(",\"OCTAZOOKA\":[%u,%u,%u,%u,%u]",MOVE_OCTAZOOKA,gBattleMoves[MOVE_OCTAZOOKA].power,gBattleMoves[MOVE_OCTAZOOKA].type,gBattleMoves[MOVE_OCTAZOOKA].effect,gBattleMoves[MOVE_OCTAZOOKA].target);
printf(",\"SPIKES\":[%u,%u,%u,%u,%u]",MOVE_SPIKES,gBattleMoves[MOVE_SPIKES].power,gBattleMoves[MOVE_SPIKES].type,gBattleMoves[MOVE_SPIKES].effect,gBattleMoves[MOVE_SPIKES].target);
printf(",\"ZAP_CANNON\":[%u,%u,%u,%u,%u]",MOVE_ZAP_CANNON,gBattleMoves[MOVE_ZAP_CANNON].power,gBattleMoves[MOVE_ZAP_CANNON].type,gBattleMoves[MOVE_ZAP_CANNON].effect,gBattleMoves[MOVE_ZAP_CANNON].target);
printf(",\"FORESIGHT\":[%u,%u,%u,%u,%u]",MOVE_FORESIGHT,gBattleMoves[MOVE_FORESIGHT].power,gBattleMoves[MOVE_FORESIGHT].type,gBattleMoves[MOVE_FORESIGHT].effect,gBattleMoves[MOVE_FORESIGHT].target);
printf(",\"DESTINY_BOND\":[%u,%u,%u,%u,%u]",MOVE_DESTINY_BOND,gBattleMoves[MOVE_DESTINY_BOND].power,gBattleMoves[MOVE_DESTINY_BOND].type,gBattleMoves[MOVE_DESTINY_BOND].effect,gBattleMoves[MOVE_DESTINY_BOND].target);
printf(",\"PERISH_SONG\":[%u,%u,%u,%u,%u]",MOVE_PERISH_SONG,gBattleMoves[MOVE_PERISH_SONG].power,gBattleMoves[MOVE_PERISH_SONG].type,gBattleMoves[MOVE_PERISH_SONG].effect,gBattleMoves[MOVE_PERISH_SONG].target);
printf(",\"ICY_WIND\":[%u,%u,%u,%u,%u]",MOVE_ICY_WIND,gBattleMoves[MOVE_ICY_WIND].power,gBattleMoves[MOVE_ICY_WIND].type,gBattleMoves[MOVE_ICY_WIND].effect,gBattleMoves[MOVE_ICY_WIND].target);
printf(",\"DETECT\":[%u,%u,%u,%u,%u]",MOVE_DETECT,gBattleMoves[MOVE_DETECT].power,gBattleMoves[MOVE_DETECT].type,gBattleMoves[MOVE_DETECT].effect,gBattleMoves[MOVE_DETECT].target);
printf(",\"BONE_RUSH\":[%u,%u,%u,%u,%u]",MOVE_BONE_RUSH,gBattleMoves[MOVE_BONE_RUSH].power,gBattleMoves[MOVE_BONE_RUSH].type,gBattleMoves[MOVE_BONE_RUSH].effect,gBattleMoves[MOVE_BONE_RUSH].target);
printf(",\"LOCK_ON\":[%u,%u,%u,%u,%u]",MOVE_LOCK_ON,gBattleMoves[MOVE_LOCK_ON].power,gBattleMoves[MOVE_LOCK_ON].type,gBattleMoves[MOVE_LOCK_ON].effect,gBattleMoves[MOVE_LOCK_ON].target);
printf(",\"OUTRAGE\":[%u,%u,%u,%u,%u]",MOVE_OUTRAGE,gBattleMoves[MOVE_OUTRAGE].power,gBattleMoves[MOVE_OUTRAGE].type,gBattleMoves[MOVE_OUTRAGE].effect,gBattleMoves[MOVE_OUTRAGE].target);
printf(",\"SANDSTORM\":[%u,%u,%u,%u,%u]",MOVE_SANDSTORM,gBattleMoves[MOVE_SANDSTORM].power,gBattleMoves[MOVE_SANDSTORM].type,gBattleMoves[MOVE_SANDSTORM].effect,gBattleMoves[MOVE_SANDSTORM].target);
printf(",\"GIGA_DRAIN\":[%u,%u,%u,%u,%u]",MOVE_GIGA_DRAIN,gBattleMoves[MOVE_GIGA_DRAIN].power,gBattleMoves[MOVE_GIGA_DRAIN].type,gBattleMoves[MOVE_GIGA_DRAIN].effect,gBattleMoves[MOVE_GIGA_DRAIN].target);
printf(",\"ENDURE\":[%u,%u,%u,%u,%u]",MOVE_ENDURE,gBattleMoves[MOVE_ENDURE].power,gBattleMoves[MOVE_ENDURE].type,gBattleMoves[MOVE_ENDURE].effect,gBattleMoves[MOVE_ENDURE].target);
printf(",\"CHARM\":[%u,%u,%u,%u,%u]",MOVE_CHARM,gBattleMoves[MOVE_CHARM].power,gBattleMoves[MOVE_CHARM].type,gBattleMoves[MOVE_CHARM].effect,gBattleMoves[MOVE_CHARM].target);
printf(",\"ROLLOUT\":[%u,%u,%u,%u,%u]",MOVE_ROLLOUT,gBattleMoves[MOVE_ROLLOUT].power,gBattleMoves[MOVE_ROLLOUT].type,gBattleMoves[MOVE_ROLLOUT].effect,gBattleMoves[MOVE_ROLLOUT].target);
printf(",\"FALSE_SWIPE\":[%u,%u,%u,%u,%u]",MOVE_FALSE_SWIPE,gBattleMoves[MOVE_FALSE_SWIPE].power,gBattleMoves[MOVE_FALSE_SWIPE].type,gBattleMoves[MOVE_FALSE_SWIPE].effect,gBattleMoves[MOVE_FALSE_SWIPE].target);
printf(",\"SWAGGER\":[%u,%u,%u,%u,%u]",MOVE_SWAGGER,gBattleMoves[MOVE_SWAGGER].power,gBattleMoves[MOVE_SWAGGER].type,gBattleMoves[MOVE_SWAGGER].effect,gBattleMoves[MOVE_SWAGGER].target);
printf(",\"MILK_DRINK\":[%u,%u,%u,%u,%u]",MOVE_MILK_DRINK,gBattleMoves[MOVE_MILK_DRINK].power,gBattleMoves[MOVE_MILK_DRINK].type,gBattleMoves[MOVE_MILK_DRINK].effect,gBattleMoves[MOVE_MILK_DRINK].target);
printf(",\"SPARK\":[%u,%u,%u,%u,%u]",MOVE_SPARK,gBattleMoves[MOVE_SPARK].power,gBattleMoves[MOVE_SPARK].type,gBattleMoves[MOVE_SPARK].effect,gBattleMoves[MOVE_SPARK].target);
printf(",\"FURY_CUTTER\":[%u,%u,%u,%u,%u]",MOVE_FURY_CUTTER,gBattleMoves[MOVE_FURY_CUTTER].power,gBattleMoves[MOVE_FURY_CUTTER].type,gBattleMoves[MOVE_FURY_CUTTER].effect,gBattleMoves[MOVE_FURY_CUTTER].target);
printf(",\"STEEL_WING\":[%u,%u,%u,%u,%u]",MOVE_STEEL_WING,gBattleMoves[MOVE_STEEL_WING].power,gBattleMoves[MOVE_STEEL_WING].type,gBattleMoves[MOVE_STEEL_WING].effect,gBattleMoves[MOVE_STEEL_WING].target);
printf(",\"MEAN_LOOK\":[%u,%u,%u,%u,%u]",MOVE_MEAN_LOOK,gBattleMoves[MOVE_MEAN_LOOK].power,gBattleMoves[MOVE_MEAN_LOOK].type,gBattleMoves[MOVE_MEAN_LOOK].effect,gBattleMoves[MOVE_MEAN_LOOK].target);
printf(",\"ATTRACT\":[%u,%u,%u,%u,%u]",MOVE_ATTRACT,gBattleMoves[MOVE_ATTRACT].power,gBattleMoves[MOVE_ATTRACT].type,gBattleMoves[MOVE_ATTRACT].effect,gBattleMoves[MOVE_ATTRACT].target);
printf(",\"SLEEP_TALK\":[%u,%u,%u,%u,%u]",MOVE_SLEEP_TALK,gBattleMoves[MOVE_SLEEP_TALK].power,gBattleMoves[MOVE_SLEEP_TALK].type,gBattleMoves[MOVE_SLEEP_TALK].effect,gBattleMoves[MOVE_SLEEP_TALK].target);
printf(",\"HEAL_BELL\":[%u,%u,%u,%u,%u]",MOVE_HEAL_BELL,gBattleMoves[MOVE_HEAL_BELL].power,gBattleMoves[MOVE_HEAL_BELL].type,gBattleMoves[MOVE_HEAL_BELL].effect,gBattleMoves[MOVE_HEAL_BELL].target);
printf(",\"RETURN\":[%u,%u,%u,%u,%u]",MOVE_RETURN,gBattleMoves[MOVE_RETURN].power,gBattleMoves[MOVE_RETURN].type,gBattleMoves[MOVE_RETURN].effect,gBattleMoves[MOVE_RETURN].target);
printf(",\"PRESENT\":[%u,%u,%u,%u,%u]",MOVE_PRESENT,gBattleMoves[MOVE_PRESENT].power,gBattleMoves[MOVE_PRESENT].type,gBattleMoves[MOVE_PRESENT].effect,gBattleMoves[MOVE_PRESENT].target);
printf(",\"FRUSTRATION\":[%u,%u,%u,%u,%u]",MOVE_FRUSTRATION,gBattleMoves[MOVE_FRUSTRATION].power,gBattleMoves[MOVE_FRUSTRATION].type,gBattleMoves[MOVE_FRUSTRATION].effect,gBattleMoves[MOVE_FRUSTRATION].target);
printf(",\"SAFEGUARD\":[%u,%u,%u,%u,%u]",MOVE_SAFEGUARD,gBattleMoves[MOVE_SAFEGUARD].power,gBattleMoves[MOVE_SAFEGUARD].type,gBattleMoves[MOVE_SAFEGUARD].effect,gBattleMoves[MOVE_SAFEGUARD].target);
printf(",\"PAIN_SPLIT\":[%u,%u,%u,%u,%u]",MOVE_PAIN_SPLIT,gBattleMoves[MOVE_PAIN_SPLIT].power,gBattleMoves[MOVE_PAIN_SPLIT].type,gBattleMoves[MOVE_PAIN_SPLIT].effect,gBattleMoves[MOVE_PAIN_SPLIT].target);
printf(",\"SACRED_FIRE\":[%u,%u,%u,%u,%u]",MOVE_SACRED_FIRE,gBattleMoves[MOVE_SACRED_FIRE].power,gBattleMoves[MOVE_SACRED_FIRE].type,gBattleMoves[MOVE_SACRED_FIRE].effect,gBattleMoves[MOVE_SACRED_FIRE].target);
printf(",\"MAGNITUDE\":[%u,%u,%u,%u,%u]",MOVE_MAGNITUDE,gBattleMoves[MOVE_MAGNITUDE].power,gBattleMoves[MOVE_MAGNITUDE].type,gBattleMoves[MOVE_MAGNITUDE].effect,gBattleMoves[MOVE_MAGNITUDE].target);
printf(",\"DYNAMIC_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_DYNAMIC_PUNCH,gBattleMoves[MOVE_DYNAMIC_PUNCH].power,gBattleMoves[MOVE_DYNAMIC_PUNCH].type,gBattleMoves[MOVE_DYNAMIC_PUNCH].effect,gBattleMoves[MOVE_DYNAMIC_PUNCH].target);
printf(",\"MEGAHORN\":[%u,%u,%u,%u,%u]",MOVE_MEGAHORN,gBattleMoves[MOVE_MEGAHORN].power,gBattleMoves[MOVE_MEGAHORN].type,gBattleMoves[MOVE_MEGAHORN].effect,gBattleMoves[MOVE_MEGAHORN].target);
printf(",\"DRAGON_BREATH\":[%u,%u,%u,%u,%u]",MOVE_DRAGON_BREATH,gBattleMoves[MOVE_DRAGON_BREATH].power,gBattleMoves[MOVE_DRAGON_BREATH].type,gBattleMoves[MOVE_DRAGON_BREATH].effect,gBattleMoves[MOVE_DRAGON_BREATH].target);
printf(",\"BATON_PASS\":[%u,%u,%u,%u,%u]",MOVE_BATON_PASS,gBattleMoves[MOVE_BATON_PASS].power,gBattleMoves[MOVE_BATON_PASS].type,gBattleMoves[MOVE_BATON_PASS].effect,gBattleMoves[MOVE_BATON_PASS].target);
printf(",\"ENCORE\":[%u,%u,%u,%u,%u]",MOVE_ENCORE,gBattleMoves[MOVE_ENCORE].power,gBattleMoves[MOVE_ENCORE].type,gBattleMoves[MOVE_ENCORE].effect,gBattleMoves[MOVE_ENCORE].target);
printf(",\"PURSUIT\":[%u,%u,%u,%u,%u]",MOVE_PURSUIT,gBattleMoves[MOVE_PURSUIT].power,gBattleMoves[MOVE_PURSUIT].type,gBattleMoves[MOVE_PURSUIT].effect,gBattleMoves[MOVE_PURSUIT].target);
printf(",\"RAPID_SPIN\":[%u,%u,%u,%u,%u]",MOVE_RAPID_SPIN,gBattleMoves[MOVE_RAPID_SPIN].power,gBattleMoves[MOVE_RAPID_SPIN].type,gBattleMoves[MOVE_RAPID_SPIN].effect,gBattleMoves[MOVE_RAPID_SPIN].target);
printf(",\"SWEET_SCENT\":[%u,%u,%u,%u,%u]",MOVE_SWEET_SCENT,gBattleMoves[MOVE_SWEET_SCENT].power,gBattleMoves[MOVE_SWEET_SCENT].type,gBattleMoves[MOVE_SWEET_SCENT].effect,gBattleMoves[MOVE_SWEET_SCENT].target);
printf(",\"IRON_TAIL\":[%u,%u,%u,%u,%u]",MOVE_IRON_TAIL,gBattleMoves[MOVE_IRON_TAIL].power,gBattleMoves[MOVE_IRON_TAIL].type,gBattleMoves[MOVE_IRON_TAIL].effect,gBattleMoves[MOVE_IRON_TAIL].target);
printf(",\"METAL_CLAW\":[%u,%u,%u,%u,%u]",MOVE_METAL_CLAW,gBattleMoves[MOVE_METAL_CLAW].power,gBattleMoves[MOVE_METAL_CLAW].type,gBattleMoves[MOVE_METAL_CLAW].effect,gBattleMoves[MOVE_METAL_CLAW].target);
printf(",\"VITAL_THROW\":[%u,%u,%u,%u,%u]",MOVE_VITAL_THROW,gBattleMoves[MOVE_VITAL_THROW].power,gBattleMoves[MOVE_VITAL_THROW].type,gBattleMoves[MOVE_VITAL_THROW].effect,gBattleMoves[MOVE_VITAL_THROW].target);
printf(",\"MORNING_SUN\":[%u,%u,%u,%u,%u]",MOVE_MORNING_SUN,gBattleMoves[MOVE_MORNING_SUN].power,gBattleMoves[MOVE_MORNING_SUN].type,gBattleMoves[MOVE_MORNING_SUN].effect,gBattleMoves[MOVE_MORNING_SUN].target);
printf(",\"SYNTHESIS\":[%u,%u,%u,%u,%u]",MOVE_SYNTHESIS,gBattleMoves[MOVE_SYNTHESIS].power,gBattleMoves[MOVE_SYNTHESIS].type,gBattleMoves[MOVE_SYNTHESIS].effect,gBattleMoves[MOVE_SYNTHESIS].target);
printf(",\"MOONLIGHT\":[%u,%u,%u,%u,%u]",MOVE_MOONLIGHT,gBattleMoves[MOVE_MOONLIGHT].power,gBattleMoves[MOVE_MOONLIGHT].type,gBattleMoves[MOVE_MOONLIGHT].effect,gBattleMoves[MOVE_MOONLIGHT].target);
printf(",\"HIDDEN_POWER\":[%u,%u,%u,%u,%u]",MOVE_HIDDEN_POWER,gBattleMoves[MOVE_HIDDEN_POWER].power,gBattleMoves[MOVE_HIDDEN_POWER].type,gBattleMoves[MOVE_HIDDEN_POWER].effect,gBattleMoves[MOVE_HIDDEN_POWER].target);
printf(",\"CROSS_CHOP\":[%u,%u,%u,%u,%u]",MOVE_CROSS_CHOP,gBattleMoves[MOVE_CROSS_CHOP].power,gBattleMoves[MOVE_CROSS_CHOP].type,gBattleMoves[MOVE_CROSS_CHOP].effect,gBattleMoves[MOVE_CROSS_CHOP].target);
printf(",\"TWISTER\":[%u,%u,%u,%u,%u]",MOVE_TWISTER,gBattleMoves[MOVE_TWISTER].power,gBattleMoves[MOVE_TWISTER].type,gBattleMoves[MOVE_TWISTER].effect,gBattleMoves[MOVE_TWISTER].target);
printf(",\"RAIN_DANCE\":[%u,%u,%u,%u,%u]",MOVE_RAIN_DANCE,gBattleMoves[MOVE_RAIN_DANCE].power,gBattleMoves[MOVE_RAIN_DANCE].type,gBattleMoves[MOVE_RAIN_DANCE].effect,gBattleMoves[MOVE_RAIN_DANCE].target);
printf(",\"SUNNY_DAY\":[%u,%u,%u,%u,%u]",MOVE_SUNNY_DAY,gBattleMoves[MOVE_SUNNY_DAY].power,gBattleMoves[MOVE_SUNNY_DAY].type,gBattleMoves[MOVE_SUNNY_DAY].effect,gBattleMoves[MOVE_SUNNY_DAY].target);
printf(",\"CRUNCH\":[%u,%u,%u,%u,%u]",MOVE_CRUNCH,gBattleMoves[MOVE_CRUNCH].power,gBattleMoves[MOVE_CRUNCH].type,gBattleMoves[MOVE_CRUNCH].effect,gBattleMoves[MOVE_CRUNCH].target);
printf(",\"MIRROR_COAT\":[%u,%u,%u,%u,%u]",MOVE_MIRROR_COAT,gBattleMoves[MOVE_MIRROR_COAT].power,gBattleMoves[MOVE_MIRROR_COAT].type,gBattleMoves[MOVE_MIRROR_COAT].effect,gBattleMoves[MOVE_MIRROR_COAT].target);
printf(",\"PSYCH_UP\":[%u,%u,%u,%u,%u]",MOVE_PSYCH_UP,gBattleMoves[MOVE_PSYCH_UP].power,gBattleMoves[MOVE_PSYCH_UP].type,gBattleMoves[MOVE_PSYCH_UP].effect,gBattleMoves[MOVE_PSYCH_UP].target);
printf(",\"EXTREME_SPEED\":[%u,%u,%u,%u,%u]",MOVE_EXTREME_SPEED,gBattleMoves[MOVE_EXTREME_SPEED].power,gBattleMoves[MOVE_EXTREME_SPEED].type,gBattleMoves[MOVE_EXTREME_SPEED].effect,gBattleMoves[MOVE_EXTREME_SPEED].target);
printf(",\"ANCIENT_POWER\":[%u,%u,%u,%u,%u]",MOVE_ANCIENT_POWER,gBattleMoves[MOVE_ANCIENT_POWER].power,gBattleMoves[MOVE_ANCIENT_POWER].type,gBattleMoves[MOVE_ANCIENT_POWER].effect,gBattleMoves[MOVE_ANCIENT_POWER].target);
printf(",\"SHADOW_BALL\":[%u,%u,%u,%u,%u]",MOVE_SHADOW_BALL,gBattleMoves[MOVE_SHADOW_BALL].power,gBattleMoves[MOVE_SHADOW_BALL].type,gBattleMoves[MOVE_SHADOW_BALL].effect,gBattleMoves[MOVE_SHADOW_BALL].target);
printf(",\"FUTURE_SIGHT\":[%u,%u,%u,%u,%u]",MOVE_FUTURE_SIGHT,gBattleMoves[MOVE_FUTURE_SIGHT].power,gBattleMoves[MOVE_FUTURE_SIGHT].type,gBattleMoves[MOVE_FUTURE_SIGHT].effect,gBattleMoves[MOVE_FUTURE_SIGHT].target);
printf(",\"ROCK_SMASH\":[%u,%u,%u,%u,%u]",MOVE_ROCK_SMASH,gBattleMoves[MOVE_ROCK_SMASH].power,gBattleMoves[MOVE_ROCK_SMASH].type,gBattleMoves[MOVE_ROCK_SMASH].effect,gBattleMoves[MOVE_ROCK_SMASH].target);
printf(",\"WHIRLPOOL\":[%u,%u,%u,%u,%u]",MOVE_WHIRLPOOL,gBattleMoves[MOVE_WHIRLPOOL].power,gBattleMoves[MOVE_WHIRLPOOL].type,gBattleMoves[MOVE_WHIRLPOOL].effect,gBattleMoves[MOVE_WHIRLPOOL].target);
printf(",\"BEAT_UP\":[%u,%u,%u,%u,%u]",MOVE_BEAT_UP,gBattleMoves[MOVE_BEAT_UP].power,gBattleMoves[MOVE_BEAT_UP].type,gBattleMoves[MOVE_BEAT_UP].effect,gBattleMoves[MOVE_BEAT_UP].target);
printf(",\"FAKE_OUT\":[%u,%u,%u,%u,%u]",MOVE_FAKE_OUT,gBattleMoves[MOVE_FAKE_OUT].power,gBattleMoves[MOVE_FAKE_OUT].type,gBattleMoves[MOVE_FAKE_OUT].effect,gBattleMoves[MOVE_FAKE_OUT].target);
printf(",\"UPROAR\":[%u,%u,%u,%u,%u]",MOVE_UPROAR,gBattleMoves[MOVE_UPROAR].power,gBattleMoves[MOVE_UPROAR].type,gBattleMoves[MOVE_UPROAR].effect,gBattleMoves[MOVE_UPROAR].target);
printf(",\"STOCKPILE\":[%u,%u,%u,%u,%u]",MOVE_STOCKPILE,gBattleMoves[MOVE_STOCKPILE].power,gBattleMoves[MOVE_STOCKPILE].type,gBattleMoves[MOVE_STOCKPILE].effect,gBattleMoves[MOVE_STOCKPILE].target);
printf(",\"SPIT_UP\":[%u,%u,%u,%u,%u]",MOVE_SPIT_UP,gBattleMoves[MOVE_SPIT_UP].power,gBattleMoves[MOVE_SPIT_UP].type,gBattleMoves[MOVE_SPIT_UP].effect,gBattleMoves[MOVE_SPIT_UP].target);
printf(",\"SWALLOW\":[%u,%u,%u,%u,%u]",MOVE_SWALLOW,gBattleMoves[MOVE_SWALLOW].power,gBattleMoves[MOVE_SWALLOW].type,gBattleMoves[MOVE_SWALLOW].effect,gBattleMoves[MOVE_SWALLOW].target);
printf(",\"HEAT_WAVE\":[%u,%u,%u,%u,%u]",MOVE_HEAT_WAVE,gBattleMoves[MOVE_HEAT_WAVE].power,gBattleMoves[MOVE_HEAT_WAVE].type,gBattleMoves[MOVE_HEAT_WAVE].effect,gBattleMoves[MOVE_HEAT_WAVE].target);
printf(",\"HAIL\":[%u,%u,%u,%u,%u]",MOVE_HAIL,gBattleMoves[MOVE_HAIL].power,gBattleMoves[MOVE_HAIL].type,gBattleMoves[MOVE_HAIL].effect,gBattleMoves[MOVE_HAIL].target);
printf(",\"TORMENT\":[%u,%u,%u,%u,%u]",MOVE_TORMENT,gBattleMoves[MOVE_TORMENT].power,gBattleMoves[MOVE_TORMENT].type,gBattleMoves[MOVE_TORMENT].effect,gBattleMoves[MOVE_TORMENT].target);
printf(",\"FLATTER\":[%u,%u,%u,%u,%u]",MOVE_FLATTER,gBattleMoves[MOVE_FLATTER].power,gBattleMoves[MOVE_FLATTER].type,gBattleMoves[MOVE_FLATTER].effect,gBattleMoves[MOVE_FLATTER].target);
printf(",\"WILL_O_WISP\":[%u,%u,%u,%u,%u]",MOVE_WILL_O_WISP,gBattleMoves[MOVE_WILL_O_WISP].power,gBattleMoves[MOVE_WILL_O_WISP].type,gBattleMoves[MOVE_WILL_O_WISP].effect,gBattleMoves[MOVE_WILL_O_WISP].target);
printf(",\"MEMENTO\":[%u,%u,%u,%u,%u]",MOVE_MEMENTO,gBattleMoves[MOVE_MEMENTO].power,gBattleMoves[MOVE_MEMENTO].type,gBattleMoves[MOVE_MEMENTO].effect,gBattleMoves[MOVE_MEMENTO].target);
printf(",\"FACADE\":[%u,%u,%u,%u,%u]",MOVE_FACADE,gBattleMoves[MOVE_FACADE].power,gBattleMoves[MOVE_FACADE].type,gBattleMoves[MOVE_FACADE].effect,gBattleMoves[MOVE_FACADE].target);
printf(",\"FOCUS_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_FOCUS_PUNCH,gBattleMoves[MOVE_FOCUS_PUNCH].power,gBattleMoves[MOVE_FOCUS_PUNCH].type,gBattleMoves[MOVE_FOCUS_PUNCH].effect,gBattleMoves[MOVE_FOCUS_PUNCH].target);
printf(",\"SMELLING_SALT\":[%u,%u,%u,%u,%u]",MOVE_SMELLING_SALT,gBattleMoves[MOVE_SMELLING_SALT].power,gBattleMoves[MOVE_SMELLING_SALT].type,gBattleMoves[MOVE_SMELLING_SALT].effect,gBattleMoves[MOVE_SMELLING_SALT].target);
printf(",\"FOLLOW_ME\":[%u,%u,%u,%u,%u]",MOVE_FOLLOW_ME,gBattleMoves[MOVE_FOLLOW_ME].power,gBattleMoves[MOVE_FOLLOW_ME].type,gBattleMoves[MOVE_FOLLOW_ME].effect,gBattleMoves[MOVE_FOLLOW_ME].target);
printf(",\"NATURE_POWER\":[%u,%u,%u,%u,%u]",MOVE_NATURE_POWER,gBattleMoves[MOVE_NATURE_POWER].power,gBattleMoves[MOVE_NATURE_POWER].type,gBattleMoves[MOVE_NATURE_POWER].effect,gBattleMoves[MOVE_NATURE_POWER].target);
printf(",\"CHARGE\":[%u,%u,%u,%u,%u]",MOVE_CHARGE,gBattleMoves[MOVE_CHARGE].power,gBattleMoves[MOVE_CHARGE].type,gBattleMoves[MOVE_CHARGE].effect,gBattleMoves[MOVE_CHARGE].target);
printf(",\"TAUNT\":[%u,%u,%u,%u,%u]",MOVE_TAUNT,gBattleMoves[MOVE_TAUNT].power,gBattleMoves[MOVE_TAUNT].type,gBattleMoves[MOVE_TAUNT].effect,gBattleMoves[MOVE_TAUNT].target);
printf(",\"HELPING_HAND\":[%u,%u,%u,%u,%u]",MOVE_HELPING_HAND,gBattleMoves[MOVE_HELPING_HAND].power,gBattleMoves[MOVE_HELPING_HAND].type,gBattleMoves[MOVE_HELPING_HAND].effect,gBattleMoves[MOVE_HELPING_HAND].target);
printf(",\"TRICK\":[%u,%u,%u,%u,%u]",MOVE_TRICK,gBattleMoves[MOVE_TRICK].power,gBattleMoves[MOVE_TRICK].type,gBattleMoves[MOVE_TRICK].effect,gBattleMoves[MOVE_TRICK].target);
printf(",\"ROLE_PLAY\":[%u,%u,%u,%u,%u]",MOVE_ROLE_PLAY,gBattleMoves[MOVE_ROLE_PLAY].power,gBattleMoves[MOVE_ROLE_PLAY].type,gBattleMoves[MOVE_ROLE_PLAY].effect,gBattleMoves[MOVE_ROLE_PLAY].target);
printf(",\"WISH\":[%u,%u,%u,%u,%u]",MOVE_WISH,gBattleMoves[MOVE_WISH].power,gBattleMoves[MOVE_WISH].type,gBattleMoves[MOVE_WISH].effect,gBattleMoves[MOVE_WISH].target);
printf(",\"ASSIST\":[%u,%u,%u,%u,%u]",MOVE_ASSIST,gBattleMoves[MOVE_ASSIST].power,gBattleMoves[MOVE_ASSIST].type,gBattleMoves[MOVE_ASSIST].effect,gBattleMoves[MOVE_ASSIST].target);
printf(",\"INGRAIN\":[%u,%u,%u,%u,%u]",MOVE_INGRAIN,gBattleMoves[MOVE_INGRAIN].power,gBattleMoves[MOVE_INGRAIN].type,gBattleMoves[MOVE_INGRAIN].effect,gBattleMoves[MOVE_INGRAIN].target);
printf(",\"SUPERPOWER\":[%u,%u,%u,%u,%u]",MOVE_SUPERPOWER,gBattleMoves[MOVE_SUPERPOWER].power,gBattleMoves[MOVE_SUPERPOWER].type,gBattleMoves[MOVE_SUPERPOWER].effect,gBattleMoves[MOVE_SUPERPOWER].target);
printf(",\"MAGIC_COAT\":[%u,%u,%u,%u,%u]",MOVE_MAGIC_COAT,gBattleMoves[MOVE_MAGIC_COAT].power,gBattleMoves[MOVE_MAGIC_COAT].type,gBattleMoves[MOVE_MAGIC_COAT].effect,gBattleMoves[MOVE_MAGIC_COAT].target);
printf(",\"RECYCLE\":[%u,%u,%u,%u,%u]",MOVE_RECYCLE,gBattleMoves[MOVE_RECYCLE].power,gBattleMoves[MOVE_RECYCLE].type,gBattleMoves[MOVE_RECYCLE].effect,gBattleMoves[MOVE_RECYCLE].target);
printf(",\"REVENGE\":[%u,%u,%u,%u,%u]",MOVE_REVENGE,gBattleMoves[MOVE_REVENGE].power,gBattleMoves[MOVE_REVENGE].type,gBattleMoves[MOVE_REVENGE].effect,gBattleMoves[MOVE_REVENGE].target);
printf(",\"BRICK_BREAK\":[%u,%u,%u,%u,%u]",MOVE_BRICK_BREAK,gBattleMoves[MOVE_BRICK_BREAK].power,gBattleMoves[MOVE_BRICK_BREAK].type,gBattleMoves[MOVE_BRICK_BREAK].effect,gBattleMoves[MOVE_BRICK_BREAK].target);
printf(",\"YAWN\":[%u,%u,%u,%u,%u]",MOVE_YAWN,gBattleMoves[MOVE_YAWN].power,gBattleMoves[MOVE_YAWN].type,gBattleMoves[MOVE_YAWN].effect,gBattleMoves[MOVE_YAWN].target);
printf(",\"KNOCK_OFF\":[%u,%u,%u,%u,%u]",MOVE_KNOCK_OFF,gBattleMoves[MOVE_KNOCK_OFF].power,gBattleMoves[MOVE_KNOCK_OFF].type,gBattleMoves[MOVE_KNOCK_OFF].effect,gBattleMoves[MOVE_KNOCK_OFF].target);
printf(",\"ENDEAVOR\":[%u,%u,%u,%u,%u]",MOVE_ENDEAVOR,gBattleMoves[MOVE_ENDEAVOR].power,gBattleMoves[MOVE_ENDEAVOR].type,gBattleMoves[MOVE_ENDEAVOR].effect,gBattleMoves[MOVE_ENDEAVOR].target);
printf(",\"ERUPTION\":[%u,%u,%u,%u,%u]",MOVE_ERUPTION,gBattleMoves[MOVE_ERUPTION].power,gBattleMoves[MOVE_ERUPTION].type,gBattleMoves[MOVE_ERUPTION].effect,gBattleMoves[MOVE_ERUPTION].target);
printf(",\"SKILL_SWAP\":[%u,%u,%u,%u,%u]",MOVE_SKILL_SWAP,gBattleMoves[MOVE_SKILL_SWAP].power,gBattleMoves[MOVE_SKILL_SWAP].type,gBattleMoves[MOVE_SKILL_SWAP].effect,gBattleMoves[MOVE_SKILL_SWAP].target);
printf(",\"IMPRISON\":[%u,%u,%u,%u,%u]",MOVE_IMPRISON,gBattleMoves[MOVE_IMPRISON].power,gBattleMoves[MOVE_IMPRISON].type,gBattleMoves[MOVE_IMPRISON].effect,gBattleMoves[MOVE_IMPRISON].target);
printf(",\"REFRESH\":[%u,%u,%u,%u,%u]",MOVE_REFRESH,gBattleMoves[MOVE_REFRESH].power,gBattleMoves[MOVE_REFRESH].type,gBattleMoves[MOVE_REFRESH].effect,gBattleMoves[MOVE_REFRESH].target);
printf(",\"GRUDGE\":[%u,%u,%u,%u,%u]",MOVE_GRUDGE,gBattleMoves[MOVE_GRUDGE].power,gBattleMoves[MOVE_GRUDGE].type,gBattleMoves[MOVE_GRUDGE].effect,gBattleMoves[MOVE_GRUDGE].target);
printf(",\"SNATCH\":[%u,%u,%u,%u,%u]",MOVE_SNATCH,gBattleMoves[MOVE_SNATCH].power,gBattleMoves[MOVE_SNATCH].type,gBattleMoves[MOVE_SNATCH].effect,gBattleMoves[MOVE_SNATCH].target);
printf(",\"SECRET_POWER\":[%u,%u,%u,%u,%u]",MOVE_SECRET_POWER,gBattleMoves[MOVE_SECRET_POWER].power,gBattleMoves[MOVE_SECRET_POWER].type,gBattleMoves[MOVE_SECRET_POWER].effect,gBattleMoves[MOVE_SECRET_POWER].target);
printf(",\"DIVE\":[%u,%u,%u,%u,%u]",MOVE_DIVE,gBattleMoves[MOVE_DIVE].power,gBattleMoves[MOVE_DIVE].type,gBattleMoves[MOVE_DIVE].effect,gBattleMoves[MOVE_DIVE].target);
printf(",\"ARM_THRUST\":[%u,%u,%u,%u,%u]",MOVE_ARM_THRUST,gBattleMoves[MOVE_ARM_THRUST].power,gBattleMoves[MOVE_ARM_THRUST].type,gBattleMoves[MOVE_ARM_THRUST].effect,gBattleMoves[MOVE_ARM_THRUST].target);
printf(",\"CAMOUFLAGE\":[%u,%u,%u,%u,%u]",MOVE_CAMOUFLAGE,gBattleMoves[MOVE_CAMOUFLAGE].power,gBattleMoves[MOVE_CAMOUFLAGE].type,gBattleMoves[MOVE_CAMOUFLAGE].effect,gBattleMoves[MOVE_CAMOUFLAGE].target);
printf(",\"TAIL_GLOW\":[%u,%u,%u,%u,%u]",MOVE_TAIL_GLOW,gBattleMoves[MOVE_TAIL_GLOW].power,gBattleMoves[MOVE_TAIL_GLOW].type,gBattleMoves[MOVE_TAIL_GLOW].effect,gBattleMoves[MOVE_TAIL_GLOW].target);
printf(",\"LUSTER_PURGE\":[%u,%u,%u,%u,%u]",MOVE_LUSTER_PURGE,gBattleMoves[MOVE_LUSTER_PURGE].power,gBattleMoves[MOVE_LUSTER_PURGE].type,gBattleMoves[MOVE_LUSTER_PURGE].effect,gBattleMoves[MOVE_LUSTER_PURGE].target);
printf(",\"MIST_BALL\":[%u,%u,%u,%u,%u]",MOVE_MIST_BALL,gBattleMoves[MOVE_MIST_BALL].power,gBattleMoves[MOVE_MIST_BALL].type,gBattleMoves[MOVE_MIST_BALL].effect,gBattleMoves[MOVE_MIST_BALL].target);
printf(",\"FEATHER_DANCE\":[%u,%u,%u,%u,%u]",MOVE_FEATHER_DANCE,gBattleMoves[MOVE_FEATHER_DANCE].power,gBattleMoves[MOVE_FEATHER_DANCE].type,gBattleMoves[MOVE_FEATHER_DANCE].effect,gBattleMoves[MOVE_FEATHER_DANCE].target);
printf(",\"TEETER_DANCE\":[%u,%u,%u,%u,%u]",MOVE_TEETER_DANCE,gBattleMoves[MOVE_TEETER_DANCE].power,gBattleMoves[MOVE_TEETER_DANCE].type,gBattleMoves[MOVE_TEETER_DANCE].effect,gBattleMoves[MOVE_TEETER_DANCE].target);
printf(",\"BLAZE_KICK\":[%u,%u,%u,%u,%u]",MOVE_BLAZE_KICK,gBattleMoves[MOVE_BLAZE_KICK].power,gBattleMoves[MOVE_BLAZE_KICK].type,gBattleMoves[MOVE_BLAZE_KICK].effect,gBattleMoves[MOVE_BLAZE_KICK].target);
printf(",\"MUD_SPORT\":[%u,%u,%u,%u,%u]",MOVE_MUD_SPORT,gBattleMoves[MOVE_MUD_SPORT].power,gBattleMoves[MOVE_MUD_SPORT].type,gBattleMoves[MOVE_MUD_SPORT].effect,gBattleMoves[MOVE_MUD_SPORT].target);
printf(",\"ICE_BALL\":[%u,%u,%u,%u,%u]",MOVE_ICE_BALL,gBattleMoves[MOVE_ICE_BALL].power,gBattleMoves[MOVE_ICE_BALL].type,gBattleMoves[MOVE_ICE_BALL].effect,gBattleMoves[MOVE_ICE_BALL].target);
printf(",\"NEEDLE_ARM\":[%u,%u,%u,%u,%u]",MOVE_NEEDLE_ARM,gBattleMoves[MOVE_NEEDLE_ARM].power,gBattleMoves[MOVE_NEEDLE_ARM].type,gBattleMoves[MOVE_NEEDLE_ARM].effect,gBattleMoves[MOVE_NEEDLE_ARM].target);
printf(",\"SLACK_OFF\":[%u,%u,%u,%u,%u]",MOVE_SLACK_OFF,gBattleMoves[MOVE_SLACK_OFF].power,gBattleMoves[MOVE_SLACK_OFF].type,gBattleMoves[MOVE_SLACK_OFF].effect,gBattleMoves[MOVE_SLACK_OFF].target);
printf(",\"HYPER_VOICE\":[%u,%u,%u,%u,%u]",MOVE_HYPER_VOICE,gBattleMoves[MOVE_HYPER_VOICE].power,gBattleMoves[MOVE_HYPER_VOICE].type,gBattleMoves[MOVE_HYPER_VOICE].effect,gBattleMoves[MOVE_HYPER_VOICE].target);
printf(",\"POISON_FANG\":[%u,%u,%u,%u,%u]",MOVE_POISON_FANG,gBattleMoves[MOVE_POISON_FANG].power,gBattleMoves[MOVE_POISON_FANG].type,gBattleMoves[MOVE_POISON_FANG].effect,gBattleMoves[MOVE_POISON_FANG].target);
printf(",\"CRUSH_CLAW\":[%u,%u,%u,%u,%u]",MOVE_CRUSH_CLAW,gBattleMoves[MOVE_CRUSH_CLAW].power,gBattleMoves[MOVE_CRUSH_CLAW].type,gBattleMoves[MOVE_CRUSH_CLAW].effect,gBattleMoves[MOVE_CRUSH_CLAW].target);
printf(",\"BLAST_BURN\":[%u,%u,%u,%u,%u]",MOVE_BLAST_BURN,gBattleMoves[MOVE_BLAST_BURN].power,gBattleMoves[MOVE_BLAST_BURN].type,gBattleMoves[MOVE_BLAST_BURN].effect,gBattleMoves[MOVE_BLAST_BURN].target);
printf(",\"HYDRO_CANNON\":[%u,%u,%u,%u,%u]",MOVE_HYDRO_CANNON,gBattleMoves[MOVE_HYDRO_CANNON].power,gBattleMoves[MOVE_HYDRO_CANNON].type,gBattleMoves[MOVE_HYDRO_CANNON].effect,gBattleMoves[MOVE_HYDRO_CANNON].target);
printf(",\"METEOR_MASH\":[%u,%u,%u,%u,%u]",MOVE_METEOR_MASH,gBattleMoves[MOVE_METEOR_MASH].power,gBattleMoves[MOVE_METEOR_MASH].type,gBattleMoves[MOVE_METEOR_MASH].effect,gBattleMoves[MOVE_METEOR_MASH].target);
printf(",\"ASTONISH\":[%u,%u,%u,%u,%u]",MOVE_ASTONISH,gBattleMoves[MOVE_ASTONISH].power,gBattleMoves[MOVE_ASTONISH].type,gBattleMoves[MOVE_ASTONISH].effect,gBattleMoves[MOVE_ASTONISH].target);
printf(",\"WEATHER_BALL\":[%u,%u,%u,%u,%u]",MOVE_WEATHER_BALL,gBattleMoves[MOVE_WEATHER_BALL].power,gBattleMoves[MOVE_WEATHER_BALL].type,gBattleMoves[MOVE_WEATHER_BALL].effect,gBattleMoves[MOVE_WEATHER_BALL].target);
printf(",\"AROMATHERAPY\":[%u,%u,%u,%u,%u]",MOVE_AROMATHERAPY,gBattleMoves[MOVE_AROMATHERAPY].power,gBattleMoves[MOVE_AROMATHERAPY].type,gBattleMoves[MOVE_AROMATHERAPY].effect,gBattleMoves[MOVE_AROMATHERAPY].target);
printf(",\"FAKE_TEARS\":[%u,%u,%u,%u,%u]",MOVE_FAKE_TEARS,gBattleMoves[MOVE_FAKE_TEARS].power,gBattleMoves[MOVE_FAKE_TEARS].type,gBattleMoves[MOVE_FAKE_TEARS].effect,gBattleMoves[MOVE_FAKE_TEARS].target);
printf(",\"AIR_CUTTER\":[%u,%u,%u,%u,%u]",MOVE_AIR_CUTTER,gBattleMoves[MOVE_AIR_CUTTER].power,gBattleMoves[MOVE_AIR_CUTTER].type,gBattleMoves[MOVE_AIR_CUTTER].effect,gBattleMoves[MOVE_AIR_CUTTER].target);
printf(",\"OVERHEAT\":[%u,%u,%u,%u,%u]",MOVE_OVERHEAT,gBattleMoves[MOVE_OVERHEAT].power,gBattleMoves[MOVE_OVERHEAT].type,gBattleMoves[MOVE_OVERHEAT].effect,gBattleMoves[MOVE_OVERHEAT].target);
printf(",\"ODOR_SLEUTH\":[%u,%u,%u,%u,%u]",MOVE_ODOR_SLEUTH,gBattleMoves[MOVE_ODOR_SLEUTH].power,gBattleMoves[MOVE_ODOR_SLEUTH].type,gBattleMoves[MOVE_ODOR_SLEUTH].effect,gBattleMoves[MOVE_ODOR_SLEUTH].target);
printf(",\"ROCK_TOMB\":[%u,%u,%u,%u,%u]",MOVE_ROCK_TOMB,gBattleMoves[MOVE_ROCK_TOMB].power,gBattleMoves[MOVE_ROCK_TOMB].type,gBattleMoves[MOVE_ROCK_TOMB].effect,gBattleMoves[MOVE_ROCK_TOMB].target);
printf(",\"SILVER_WIND\":[%u,%u,%u,%u,%u]",MOVE_SILVER_WIND,gBattleMoves[MOVE_SILVER_WIND].power,gBattleMoves[MOVE_SILVER_WIND].type,gBattleMoves[MOVE_SILVER_WIND].effect,gBattleMoves[MOVE_SILVER_WIND].target);
printf(",\"METAL_SOUND\":[%u,%u,%u,%u,%u]",MOVE_METAL_SOUND,gBattleMoves[MOVE_METAL_SOUND].power,gBattleMoves[MOVE_METAL_SOUND].type,gBattleMoves[MOVE_METAL_SOUND].effect,gBattleMoves[MOVE_METAL_SOUND].target);
printf(",\"GRASS_WHISTLE\":[%u,%u,%u,%u,%u]",MOVE_GRASS_WHISTLE,gBattleMoves[MOVE_GRASS_WHISTLE].power,gBattleMoves[MOVE_GRASS_WHISTLE].type,gBattleMoves[MOVE_GRASS_WHISTLE].effect,gBattleMoves[MOVE_GRASS_WHISTLE].target);
printf(",\"TICKLE\":[%u,%u,%u,%u,%u]",MOVE_TICKLE,gBattleMoves[MOVE_TICKLE].power,gBattleMoves[MOVE_TICKLE].type,gBattleMoves[MOVE_TICKLE].effect,gBattleMoves[MOVE_TICKLE].target);
printf(",\"COSMIC_POWER\":[%u,%u,%u,%u,%u]",MOVE_COSMIC_POWER,gBattleMoves[MOVE_COSMIC_POWER].power,gBattleMoves[MOVE_COSMIC_POWER].type,gBattleMoves[MOVE_COSMIC_POWER].effect,gBattleMoves[MOVE_COSMIC_POWER].target);
printf(",\"WATER_SPOUT\":[%u,%u,%u,%u,%u]",MOVE_WATER_SPOUT,gBattleMoves[MOVE_WATER_SPOUT].power,gBattleMoves[MOVE_WATER_SPOUT].type,gBattleMoves[MOVE_WATER_SPOUT].effect,gBattleMoves[MOVE_WATER_SPOUT].target);
printf(",\"SIGNAL_BEAM\":[%u,%u,%u,%u,%u]",MOVE_SIGNAL_BEAM,gBattleMoves[MOVE_SIGNAL_BEAM].power,gBattleMoves[MOVE_SIGNAL_BEAM].type,gBattleMoves[MOVE_SIGNAL_BEAM].effect,gBattleMoves[MOVE_SIGNAL_BEAM].target);
printf(",\"SHADOW_PUNCH\":[%u,%u,%u,%u,%u]",MOVE_SHADOW_PUNCH,gBattleMoves[MOVE_SHADOW_PUNCH].power,gBattleMoves[MOVE_SHADOW_PUNCH].type,gBattleMoves[MOVE_SHADOW_PUNCH].effect,gBattleMoves[MOVE_SHADOW_PUNCH].target);
printf(",\"EXTRASENSORY\":[%u,%u,%u,%u,%u]",MOVE_EXTRASENSORY,gBattleMoves[MOVE_EXTRASENSORY].power,gBattleMoves[MOVE_EXTRASENSORY].type,gBattleMoves[MOVE_EXTRASENSORY].effect,gBattleMoves[MOVE_EXTRASENSORY].target);
printf(",\"SKY_UPPERCUT\":[%u,%u,%u,%u,%u]",MOVE_SKY_UPPERCUT,gBattleMoves[MOVE_SKY_UPPERCUT].power,gBattleMoves[MOVE_SKY_UPPERCUT].type,gBattleMoves[MOVE_SKY_UPPERCUT].effect,gBattleMoves[MOVE_SKY_UPPERCUT].target);
printf(",\"SAND_TOMB\":[%u,%u,%u,%u,%u]",MOVE_SAND_TOMB,gBattleMoves[MOVE_SAND_TOMB].power,gBattleMoves[MOVE_SAND_TOMB].type,gBattleMoves[MOVE_SAND_TOMB].effect,gBattleMoves[MOVE_SAND_TOMB].target);
printf(",\"SHEER_COLD\":[%u,%u,%u,%u,%u]",MOVE_SHEER_COLD,gBattleMoves[MOVE_SHEER_COLD].power,gBattleMoves[MOVE_SHEER_COLD].type,gBattleMoves[MOVE_SHEER_COLD].effect,gBattleMoves[MOVE_SHEER_COLD].target);
printf(",\"MUDDY_WATER\":[%u,%u,%u,%u,%u]",MOVE_MUDDY_WATER,gBattleMoves[MOVE_MUDDY_WATER].power,gBattleMoves[MOVE_MUDDY_WATER].type,gBattleMoves[MOVE_MUDDY_WATER].effect,gBattleMoves[MOVE_MUDDY_WATER].target);
printf(",\"BULLET_SEED\":[%u,%u,%u,%u,%u]",MOVE_BULLET_SEED,gBattleMoves[MOVE_BULLET_SEED].power,gBattleMoves[MOVE_BULLET_SEED].type,gBattleMoves[MOVE_BULLET_SEED].effect,gBattleMoves[MOVE_BULLET_SEED].target);
printf(",\"AERIAL_ACE\":[%u,%u,%u,%u,%u]",MOVE_AERIAL_ACE,gBattleMoves[MOVE_AERIAL_ACE].power,gBattleMoves[MOVE_AERIAL_ACE].type,gBattleMoves[MOVE_AERIAL_ACE].effect,gBattleMoves[MOVE_AERIAL_ACE].target);
printf(",\"ICICLE_SPEAR\":[%u,%u,%u,%u,%u]",MOVE_ICICLE_SPEAR,gBattleMoves[MOVE_ICICLE_SPEAR].power,gBattleMoves[MOVE_ICICLE_SPEAR].type,gBattleMoves[MOVE_ICICLE_SPEAR].effect,gBattleMoves[MOVE_ICICLE_SPEAR].target);
printf(",\"IRON_DEFENSE\":[%u,%u,%u,%u,%u]",MOVE_IRON_DEFENSE,gBattleMoves[MOVE_IRON_DEFENSE].power,gBattleMoves[MOVE_IRON_DEFENSE].type,gBattleMoves[MOVE_IRON_DEFENSE].effect,gBattleMoves[MOVE_IRON_DEFENSE].target);
printf(",\"BLOCK\":[%u,%u,%u,%u,%u]",MOVE_BLOCK,gBattleMoves[MOVE_BLOCK].power,gBattleMoves[MOVE_BLOCK].type,gBattleMoves[MOVE_BLOCK].effect,gBattleMoves[MOVE_BLOCK].target);
printf(",\"HOWL\":[%u,%u,%u,%u,%u]",MOVE_HOWL,gBattleMoves[MOVE_HOWL].power,gBattleMoves[MOVE_HOWL].type,gBattleMoves[MOVE_HOWL].effect,gBattleMoves[MOVE_HOWL].target);
printf(",\"DRAGON_CLAW\":[%u,%u,%u,%u,%u]",MOVE_DRAGON_CLAW,gBattleMoves[MOVE_DRAGON_CLAW].power,gBattleMoves[MOVE_DRAGON_CLAW].type,gBattleMoves[MOVE_DRAGON_CLAW].effect,gBattleMoves[MOVE_DRAGON_CLAW].target);
printf(",\"FRENZY_PLANT\":[%u,%u,%u,%u,%u]",MOVE_FRENZY_PLANT,gBattleMoves[MOVE_FRENZY_PLANT].power,gBattleMoves[MOVE_FRENZY_PLANT].type,gBattleMoves[MOVE_FRENZY_PLANT].effect,gBattleMoves[MOVE_FRENZY_PLANT].target);
printf(",\"BULK_UP\":[%u,%u,%u,%u,%u]",MOVE_BULK_UP,gBattleMoves[MOVE_BULK_UP].power,gBattleMoves[MOVE_BULK_UP].type,gBattleMoves[MOVE_BULK_UP].effect,gBattleMoves[MOVE_BULK_UP].target);
printf(",\"BOUNCE\":[%u,%u,%u,%u,%u]",MOVE_BOUNCE,gBattleMoves[MOVE_BOUNCE].power,gBattleMoves[MOVE_BOUNCE].type,gBattleMoves[MOVE_BOUNCE].effect,gBattleMoves[MOVE_BOUNCE].target);
printf(",\"MUD_SHOT\":[%u,%u,%u,%u,%u]",MOVE_MUD_SHOT,gBattleMoves[MOVE_MUD_SHOT].power,gBattleMoves[MOVE_MUD_SHOT].type,gBattleMoves[MOVE_MUD_SHOT].effect,gBattleMoves[MOVE_MUD_SHOT].target);
printf(",\"POISON_TAIL\":[%u,%u,%u,%u,%u]",MOVE_POISON_TAIL,gBattleMoves[MOVE_POISON_TAIL].power,gBattleMoves[MOVE_POISON_TAIL].type,gBattleMoves[MOVE_POISON_TAIL].effect,gBattleMoves[MOVE_POISON_TAIL].target);
printf(",\"COVET\":[%u,%u,%u,%u,%u]",MOVE_COVET,gBattleMoves[MOVE_COVET].power,gBattleMoves[MOVE_COVET].type,gBattleMoves[MOVE_COVET].effect,gBattleMoves[MOVE_COVET].target);
printf(",\"VOLT_TACKLE\":[%u,%u,%u,%u,%u]",MOVE_VOLT_TACKLE,gBattleMoves[MOVE_VOLT_TACKLE].power,gBattleMoves[MOVE_VOLT_TACKLE].type,gBattleMoves[MOVE_VOLT_TACKLE].effect,gBattleMoves[MOVE_VOLT_TACKLE].target);
printf(",\"MAGICAL_LEAF\":[%u,%u,%u,%u,%u]",MOVE_MAGICAL_LEAF,gBattleMoves[MOVE_MAGICAL_LEAF].power,gBattleMoves[MOVE_MAGICAL_LEAF].type,gBattleMoves[MOVE_MAGICAL_LEAF].effect,gBattleMoves[MOVE_MAGICAL_LEAF].target);
printf(",\"WATER_SPORT\":[%u,%u,%u,%u,%u]",MOVE_WATER_SPORT,gBattleMoves[MOVE_WATER_SPORT].power,gBattleMoves[MOVE_WATER_SPORT].type,gBattleMoves[MOVE_WATER_SPORT].effect,gBattleMoves[MOVE_WATER_SPORT].target);
printf(",\"CALM_MIND\":[%u,%u,%u,%u,%u]",MOVE_CALM_MIND,gBattleMoves[MOVE_CALM_MIND].power,gBattleMoves[MOVE_CALM_MIND].type,gBattleMoves[MOVE_CALM_MIND].effect,gBattleMoves[MOVE_CALM_MIND].target);
printf(",\"LEAF_BLADE\":[%u,%u,%u,%u,%u]",MOVE_LEAF_BLADE,gBattleMoves[MOVE_LEAF_BLADE].power,gBattleMoves[MOVE_LEAF_BLADE].type,gBattleMoves[MOVE_LEAF_BLADE].effect,gBattleMoves[MOVE_LEAF_BLADE].target);
printf(",\"DRAGON_DANCE\":[%u,%u,%u,%u,%u]",MOVE_DRAGON_DANCE,gBattleMoves[MOVE_DRAGON_DANCE].power,gBattleMoves[MOVE_DRAGON_DANCE].type,gBattleMoves[MOVE_DRAGON_DANCE].effect,gBattleMoves[MOVE_DRAGON_DANCE].target);
printf(",\"ROCK_BLAST\":[%u,%u,%u,%u,%u]",MOVE_ROCK_BLAST,gBattleMoves[MOVE_ROCK_BLAST].power,gBattleMoves[MOVE_ROCK_BLAST].type,gBattleMoves[MOVE_ROCK_BLAST].effect,gBattleMoves[MOVE_ROCK_BLAST].target);
printf(",\"SHOCK_WAVE\":[%u,%u,%u,%u,%u]",MOVE_SHOCK_WAVE,gBattleMoves[MOVE_SHOCK_WAVE].power,gBattleMoves[MOVE_SHOCK_WAVE].type,gBattleMoves[MOVE_SHOCK_WAVE].effect,gBattleMoves[MOVE_SHOCK_WAVE].target);
printf(",\"WATER_PULSE\":[%u,%u,%u,%u,%u]",MOVE_WATER_PULSE,gBattleMoves[MOVE_WATER_PULSE].power,gBattleMoves[MOVE_WATER_PULSE].type,gBattleMoves[MOVE_WATER_PULSE].effect,gBattleMoves[MOVE_WATER_PULSE].target);
printf(",\"DOOM_DESIRE\":[%u,%u,%u,%u,%u]",MOVE_DOOM_DESIRE,gBattleMoves[MOVE_DOOM_DESIRE].power,gBattleMoves[MOVE_DOOM_DESIRE].type,gBattleMoves[MOVE_DOOM_DESIRE].effect,gBattleMoves[MOVE_DOOM_DESIRE].target);
printf(",\"PSYCHO_BOOST\":[%u,%u,%u,%u,%u]",MOVE_PSYCHO_BOOST,gBattleMoves[MOVE_PSYCHO_BOOST].power,gBattleMoves[MOVE_PSYCHO_BOOST].type,gBattleMoves[MOVE_PSYCHO_BOOST].effect,gBattleMoves[MOVE_PSYCHO_BOOST].target);puts("},\"items\":{");
printf("\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"MASTER_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MASTER_BALL),ItemId_GetHoldEffectParam(ITEM_MASTER_BALL));
printf(",\"ULTRA_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ULTRA_BALL),ItemId_GetHoldEffectParam(ITEM_ULTRA_BALL));
printf(",\"GREAT_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GREAT_BALL),ItemId_GetHoldEffectParam(ITEM_GREAT_BALL));
printf(",\"POKE_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POKE_BALL),ItemId_GetHoldEffectParam(ITEM_POKE_BALL));
printf(",\"SAFARI_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SAFARI_BALL),ItemId_GetHoldEffectParam(ITEM_SAFARI_BALL));
printf(",\"NET_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NET_BALL),ItemId_GetHoldEffectParam(ITEM_NET_BALL));
printf(",\"DIVE_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DIVE_BALL),ItemId_GetHoldEffectParam(ITEM_DIVE_BALL));
printf(",\"NEST_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NEST_BALL),ItemId_GetHoldEffectParam(ITEM_NEST_BALL));
printf(",\"REPEAT_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_REPEAT_BALL),ItemId_GetHoldEffectParam(ITEM_REPEAT_BALL));
printf(",\"TIMER_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TIMER_BALL),ItemId_GetHoldEffectParam(ITEM_TIMER_BALL));
printf(",\"LUXURY_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LUXURY_BALL),ItemId_GetHoldEffectParam(ITEM_LUXURY_BALL));
printf(",\"PREMIER_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PREMIER_BALL),ItemId_GetHoldEffectParam(ITEM_PREMIER_BALL));
printf(",\"POTION\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POTION),ItemId_GetHoldEffectParam(ITEM_POTION));
printf(",\"ANTIDOTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ANTIDOTE),ItemId_GetHoldEffectParam(ITEM_ANTIDOTE));
printf(",\"BURN_HEAL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BURN_HEAL),ItemId_GetHoldEffectParam(ITEM_BURN_HEAL));
printf(",\"ICE_HEAL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ICE_HEAL),ItemId_GetHoldEffectParam(ITEM_ICE_HEAL));
printf(",\"AWAKENING\":[%u,%u]",ItemId_GetHoldEffect(ITEM_AWAKENING),ItemId_GetHoldEffectParam(ITEM_AWAKENING));
printf(",\"PARALYZE_HEAL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PARALYZE_HEAL),ItemId_GetHoldEffectParam(ITEM_PARALYZE_HEAL));
printf(",\"FULL_RESTORE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FULL_RESTORE),ItemId_GetHoldEffectParam(ITEM_FULL_RESTORE));
printf(",\"MAX_POTION\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAX_POTION),ItemId_GetHoldEffectParam(ITEM_MAX_POTION));
printf(",\"HYPER_POTION\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HYPER_POTION),ItemId_GetHoldEffectParam(ITEM_HYPER_POTION));
printf(",\"SUPER_POTION\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SUPER_POTION),ItemId_GetHoldEffectParam(ITEM_SUPER_POTION));
printf(",\"FULL_HEAL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FULL_HEAL),ItemId_GetHoldEffectParam(ITEM_FULL_HEAL));
printf(",\"REVIVE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_REVIVE),ItemId_GetHoldEffectParam(ITEM_REVIVE));
printf(",\"MAX_REVIVE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAX_REVIVE),ItemId_GetHoldEffectParam(ITEM_MAX_REVIVE));
printf(",\"FRESH_WATER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FRESH_WATER),ItemId_GetHoldEffectParam(ITEM_FRESH_WATER));
printf(",\"SODA_POP\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SODA_POP),ItemId_GetHoldEffectParam(ITEM_SODA_POP));
printf(",\"LEMONADE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LEMONADE),ItemId_GetHoldEffectParam(ITEM_LEMONADE));
printf(",\"MOOMOO_MILK\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MOOMOO_MILK),ItemId_GetHoldEffectParam(ITEM_MOOMOO_MILK));
printf(",\"ENERGY_POWDER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ENERGY_POWDER),ItemId_GetHoldEffectParam(ITEM_ENERGY_POWDER));
printf(",\"ENERGY_ROOT\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ENERGY_ROOT),ItemId_GetHoldEffectParam(ITEM_ENERGY_ROOT));
printf(",\"HEAL_POWDER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HEAL_POWDER),ItemId_GetHoldEffectParam(ITEM_HEAL_POWDER));
printf(",\"REVIVAL_HERB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_REVIVAL_HERB),ItemId_GetHoldEffectParam(ITEM_REVIVAL_HERB));
printf(",\"ETHER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ETHER),ItemId_GetHoldEffectParam(ITEM_ETHER));
printf(",\"MAX_ETHER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAX_ETHER),ItemId_GetHoldEffectParam(ITEM_MAX_ETHER));
printf(",\"ELIXIR\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ELIXIR),ItemId_GetHoldEffectParam(ITEM_ELIXIR));
printf(",\"MAX_ELIXIR\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAX_ELIXIR),ItemId_GetHoldEffectParam(ITEM_MAX_ELIXIR));
printf(",\"LAVA_COOKIE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LAVA_COOKIE),ItemId_GetHoldEffectParam(ITEM_LAVA_COOKIE));
printf(",\"BLUE_FLUTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLUE_FLUTE),ItemId_GetHoldEffectParam(ITEM_BLUE_FLUTE));
printf(",\"YELLOW_FLUTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_YELLOW_FLUTE),ItemId_GetHoldEffectParam(ITEM_YELLOW_FLUTE));
printf(",\"RED_FLUTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RED_FLUTE),ItemId_GetHoldEffectParam(ITEM_RED_FLUTE));
printf(",\"BLACK_FLUTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLACK_FLUTE),ItemId_GetHoldEffectParam(ITEM_BLACK_FLUTE));
printf(",\"WHITE_FLUTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WHITE_FLUTE),ItemId_GetHoldEffectParam(ITEM_WHITE_FLUTE));
printf(",\"BERRY_JUICE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BERRY_JUICE),ItemId_GetHoldEffectParam(ITEM_BERRY_JUICE));
printf(",\"SACRED_ASH\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SACRED_ASH),ItemId_GetHoldEffectParam(ITEM_SACRED_ASH));
printf(",\"SHOAL_SALT\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SHOAL_SALT),ItemId_GetHoldEffectParam(ITEM_SHOAL_SALT));
printf(",\"SHOAL_SHELL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SHOAL_SHELL),ItemId_GetHoldEffectParam(ITEM_SHOAL_SHELL));
printf(",\"RED_SHARD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RED_SHARD),ItemId_GetHoldEffectParam(ITEM_RED_SHARD));
printf(",\"BLUE_SHARD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLUE_SHARD),ItemId_GetHoldEffectParam(ITEM_BLUE_SHARD));
printf(",\"YELLOW_SHARD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_YELLOW_SHARD),ItemId_GetHoldEffectParam(ITEM_YELLOW_SHARD));
printf(",\"GREEN_SHARD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GREEN_SHARD),ItemId_GetHoldEffectParam(ITEM_GREEN_SHARD));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"HP_UP\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HP_UP),ItemId_GetHoldEffectParam(ITEM_HP_UP));
printf(",\"PROTEIN\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PROTEIN),ItemId_GetHoldEffectParam(ITEM_PROTEIN));
printf(",\"IRON\":[%u,%u]",ItemId_GetHoldEffect(ITEM_IRON),ItemId_GetHoldEffectParam(ITEM_IRON));
printf(",\"CARBOS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CARBOS),ItemId_GetHoldEffectParam(ITEM_CARBOS));
printf(",\"CALCIUM\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CALCIUM),ItemId_GetHoldEffectParam(ITEM_CALCIUM));
printf(",\"RARE_CANDY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RARE_CANDY),ItemId_GetHoldEffectParam(ITEM_RARE_CANDY));
printf(",\"PP_UP\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PP_UP),ItemId_GetHoldEffectParam(ITEM_PP_UP));
printf(",\"ZINC\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ZINC),ItemId_GetHoldEffectParam(ITEM_ZINC));
printf(",\"PP_MAX\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PP_MAX),ItemId_GetHoldEffectParam(ITEM_PP_MAX));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"GUARD_SPEC\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GUARD_SPEC),ItemId_GetHoldEffectParam(ITEM_GUARD_SPEC));
printf(",\"DIRE_HIT\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DIRE_HIT),ItemId_GetHoldEffectParam(ITEM_DIRE_HIT));
printf(",\"X_ATTACK\":[%u,%u]",ItemId_GetHoldEffect(ITEM_X_ATTACK),ItemId_GetHoldEffectParam(ITEM_X_ATTACK));
printf(",\"X_DEFEND\":[%u,%u]",ItemId_GetHoldEffect(ITEM_X_DEFEND),ItemId_GetHoldEffectParam(ITEM_X_DEFEND));
printf(",\"X_SPEED\":[%u,%u]",ItemId_GetHoldEffect(ITEM_X_SPEED),ItemId_GetHoldEffectParam(ITEM_X_SPEED));
printf(",\"X_ACCURACY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_X_ACCURACY),ItemId_GetHoldEffectParam(ITEM_X_ACCURACY));
printf(",\"X_SPECIAL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_X_SPECIAL),ItemId_GetHoldEffectParam(ITEM_X_SPECIAL));
printf(",\"POKE_DOLL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POKE_DOLL),ItemId_GetHoldEffectParam(ITEM_POKE_DOLL));
printf(",\"FLUFFY_TAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FLUFFY_TAIL),ItemId_GetHoldEffectParam(ITEM_FLUFFY_TAIL));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"SUPER_REPEL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SUPER_REPEL),ItemId_GetHoldEffectParam(ITEM_SUPER_REPEL));
printf(",\"MAX_REPEL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAX_REPEL),ItemId_GetHoldEffectParam(ITEM_MAX_REPEL));
printf(",\"ESCAPE_ROPE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ESCAPE_ROPE),ItemId_GetHoldEffectParam(ITEM_ESCAPE_ROPE));
printf(",\"REPEL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_REPEL),ItemId_GetHoldEffectParam(ITEM_REPEL));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"SUN_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SUN_STONE),ItemId_GetHoldEffectParam(ITEM_SUN_STONE));
printf(",\"MOON_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MOON_STONE),ItemId_GetHoldEffectParam(ITEM_MOON_STONE));
printf(",\"FIRE_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FIRE_STONE),ItemId_GetHoldEffectParam(ITEM_FIRE_STONE));
printf(",\"THUNDER_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_THUNDER_STONE),ItemId_GetHoldEffectParam(ITEM_THUNDER_STONE));
printf(",\"WATER_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WATER_STONE),ItemId_GetHoldEffectParam(ITEM_WATER_STONE));
printf(",\"LEAF_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LEAF_STONE),ItemId_GetHoldEffectParam(ITEM_LEAF_STONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"TINY_MUSHROOM\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TINY_MUSHROOM),ItemId_GetHoldEffectParam(ITEM_TINY_MUSHROOM));
printf(",\"BIG_MUSHROOM\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BIG_MUSHROOM),ItemId_GetHoldEffectParam(ITEM_BIG_MUSHROOM));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"PEARL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PEARL),ItemId_GetHoldEffectParam(ITEM_PEARL));
printf(",\"BIG_PEARL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BIG_PEARL),ItemId_GetHoldEffectParam(ITEM_BIG_PEARL));
printf(",\"STARDUST\":[%u,%u]",ItemId_GetHoldEffect(ITEM_STARDUST),ItemId_GetHoldEffectParam(ITEM_STARDUST));
printf(",\"STAR_PIECE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_STAR_PIECE),ItemId_GetHoldEffectParam(ITEM_STAR_PIECE));
printf(",\"NUGGET\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NUGGET),ItemId_GetHoldEffectParam(ITEM_NUGGET));
printf(",\"HEART_SCALE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HEART_SCALE),ItemId_GetHoldEffectParam(ITEM_HEART_SCALE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"ORANGE_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ORANGE_MAIL),ItemId_GetHoldEffectParam(ITEM_ORANGE_MAIL));
printf(",\"HARBOR_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HARBOR_MAIL),ItemId_GetHoldEffectParam(ITEM_HARBOR_MAIL));
printf(",\"GLITTER_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GLITTER_MAIL),ItemId_GetHoldEffectParam(ITEM_GLITTER_MAIL));
printf(",\"MECH_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MECH_MAIL),ItemId_GetHoldEffectParam(ITEM_MECH_MAIL));
printf(",\"WOOD_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WOOD_MAIL),ItemId_GetHoldEffectParam(ITEM_WOOD_MAIL));
printf(",\"WAVE_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WAVE_MAIL),ItemId_GetHoldEffectParam(ITEM_WAVE_MAIL));
printf(",\"BEAD_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BEAD_MAIL),ItemId_GetHoldEffectParam(ITEM_BEAD_MAIL));
printf(",\"SHADOW_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SHADOW_MAIL),ItemId_GetHoldEffectParam(ITEM_SHADOW_MAIL));
printf(",\"TROPIC_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TROPIC_MAIL),ItemId_GetHoldEffectParam(ITEM_TROPIC_MAIL));
printf(",\"DREAM_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DREAM_MAIL),ItemId_GetHoldEffectParam(ITEM_DREAM_MAIL));
printf(",\"FAB_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FAB_MAIL),ItemId_GetHoldEffectParam(ITEM_FAB_MAIL));
printf(",\"RETRO_MAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RETRO_MAIL),ItemId_GetHoldEffectParam(ITEM_RETRO_MAIL));
printf(",\"CHERI_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CHERI_BERRY),ItemId_GetHoldEffectParam(ITEM_CHERI_BERRY));
printf(",\"CHESTO_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CHESTO_BERRY),ItemId_GetHoldEffectParam(ITEM_CHESTO_BERRY));
printf(",\"PECHA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PECHA_BERRY),ItemId_GetHoldEffectParam(ITEM_PECHA_BERRY));
printf(",\"RAWST_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RAWST_BERRY),ItemId_GetHoldEffectParam(ITEM_RAWST_BERRY));
printf(",\"ASPEAR_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ASPEAR_BERRY),ItemId_GetHoldEffectParam(ITEM_ASPEAR_BERRY));
printf(",\"LEPPA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LEPPA_BERRY),ItemId_GetHoldEffectParam(ITEM_LEPPA_BERRY));
printf(",\"ORAN_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ORAN_BERRY),ItemId_GetHoldEffectParam(ITEM_ORAN_BERRY));
printf(",\"PERSIM_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PERSIM_BERRY),ItemId_GetHoldEffectParam(ITEM_PERSIM_BERRY));
printf(",\"LUM_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LUM_BERRY),ItemId_GetHoldEffectParam(ITEM_LUM_BERRY));
printf(",\"SITRUS_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SITRUS_BERRY),ItemId_GetHoldEffectParam(ITEM_SITRUS_BERRY));
printf(",\"FIGY_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FIGY_BERRY),ItemId_GetHoldEffectParam(ITEM_FIGY_BERRY));
printf(",\"WIKI_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WIKI_BERRY),ItemId_GetHoldEffectParam(ITEM_WIKI_BERRY));
printf(",\"MAGO_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAGO_BERRY),ItemId_GetHoldEffectParam(ITEM_MAGO_BERRY));
printf(",\"AGUAV_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_AGUAV_BERRY),ItemId_GetHoldEffectParam(ITEM_AGUAV_BERRY));
printf(",\"IAPAPA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_IAPAPA_BERRY),ItemId_GetHoldEffectParam(ITEM_IAPAPA_BERRY));
printf(",\"RAZZ_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RAZZ_BERRY),ItemId_GetHoldEffectParam(ITEM_RAZZ_BERRY));
printf(",\"BLUK_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLUK_BERRY),ItemId_GetHoldEffectParam(ITEM_BLUK_BERRY));
printf(",\"NANAB_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NANAB_BERRY),ItemId_GetHoldEffectParam(ITEM_NANAB_BERRY));
printf(",\"WEPEAR_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WEPEAR_BERRY),ItemId_GetHoldEffectParam(ITEM_WEPEAR_BERRY));
printf(",\"PINAP_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PINAP_BERRY),ItemId_GetHoldEffectParam(ITEM_PINAP_BERRY));
printf(",\"POMEG_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POMEG_BERRY),ItemId_GetHoldEffectParam(ITEM_POMEG_BERRY));
printf(",\"KELPSY_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_KELPSY_BERRY),ItemId_GetHoldEffectParam(ITEM_KELPSY_BERRY));
printf(",\"QUALOT_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_QUALOT_BERRY),ItemId_GetHoldEffectParam(ITEM_QUALOT_BERRY));
printf(",\"HONDEW_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HONDEW_BERRY),ItemId_GetHoldEffectParam(ITEM_HONDEW_BERRY));
printf(",\"GREPA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GREPA_BERRY),ItemId_GetHoldEffectParam(ITEM_GREPA_BERRY));
printf(",\"TAMATO_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TAMATO_BERRY),ItemId_GetHoldEffectParam(ITEM_TAMATO_BERRY));
printf(",\"CORNN_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CORNN_BERRY),ItemId_GetHoldEffectParam(ITEM_CORNN_BERRY));
printf(",\"MAGOST_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAGOST_BERRY),ItemId_GetHoldEffectParam(ITEM_MAGOST_BERRY));
printf(",\"RABUTA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RABUTA_BERRY),ItemId_GetHoldEffectParam(ITEM_RABUTA_BERRY));
printf(",\"NOMEL_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NOMEL_BERRY),ItemId_GetHoldEffectParam(ITEM_NOMEL_BERRY));
printf(",\"SPELON_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SPELON_BERRY),ItemId_GetHoldEffectParam(ITEM_SPELON_BERRY));
printf(",\"PAMTRE_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PAMTRE_BERRY),ItemId_GetHoldEffectParam(ITEM_PAMTRE_BERRY));
printf(",\"WATMEL_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WATMEL_BERRY),ItemId_GetHoldEffectParam(ITEM_WATMEL_BERRY));
printf(",\"DURIN_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DURIN_BERRY),ItemId_GetHoldEffectParam(ITEM_DURIN_BERRY));
printf(",\"BELUE_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BELUE_BERRY),ItemId_GetHoldEffectParam(ITEM_BELUE_BERRY));
printf(",\"LIECHI_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LIECHI_BERRY),ItemId_GetHoldEffectParam(ITEM_LIECHI_BERRY));
printf(",\"GANLON_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GANLON_BERRY),ItemId_GetHoldEffectParam(ITEM_GANLON_BERRY));
printf(",\"SALAC_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SALAC_BERRY),ItemId_GetHoldEffectParam(ITEM_SALAC_BERRY));
printf(",\"PETAYA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PETAYA_BERRY),ItemId_GetHoldEffectParam(ITEM_PETAYA_BERRY));
printf(",\"APICOT_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_APICOT_BERRY),ItemId_GetHoldEffectParam(ITEM_APICOT_BERRY));
printf(",\"LANSAT_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LANSAT_BERRY),ItemId_GetHoldEffectParam(ITEM_LANSAT_BERRY));
printf(",\"STARF_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_STARF_BERRY),ItemId_GetHoldEffectParam(ITEM_STARF_BERRY));
printf(",\"ENIGMA_BERRY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ENIGMA_BERRY),ItemId_GetHoldEffectParam(ITEM_ENIGMA_BERRY));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"BRIGHT_POWDER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BRIGHT_POWDER),ItemId_GetHoldEffectParam(ITEM_BRIGHT_POWDER));
printf(",\"WHITE_HERB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WHITE_HERB),ItemId_GetHoldEffectParam(ITEM_WHITE_HERB));
printf(",\"MACHO_BRACE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MACHO_BRACE),ItemId_GetHoldEffectParam(ITEM_MACHO_BRACE));
printf(",\"EXP_SHARE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_EXP_SHARE),ItemId_GetHoldEffectParam(ITEM_EXP_SHARE));
printf(",\"QUICK_CLAW\":[%u,%u]",ItemId_GetHoldEffect(ITEM_QUICK_CLAW),ItemId_GetHoldEffectParam(ITEM_QUICK_CLAW));
printf(",\"SOOTHE_BELL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SOOTHE_BELL),ItemId_GetHoldEffectParam(ITEM_SOOTHE_BELL));
printf(",\"MENTAL_HERB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MENTAL_HERB),ItemId_GetHoldEffectParam(ITEM_MENTAL_HERB));
printf(",\"CHOICE_BAND\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CHOICE_BAND),ItemId_GetHoldEffectParam(ITEM_CHOICE_BAND));
printf(",\"KINGS_ROCK\":[%u,%u]",ItemId_GetHoldEffect(ITEM_KINGS_ROCK),ItemId_GetHoldEffectParam(ITEM_KINGS_ROCK));
printf(",\"SILVER_POWDER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SILVER_POWDER),ItemId_GetHoldEffectParam(ITEM_SILVER_POWDER));
printf(",\"AMULET_COIN\":[%u,%u]",ItemId_GetHoldEffect(ITEM_AMULET_COIN),ItemId_GetHoldEffectParam(ITEM_AMULET_COIN));
printf(",\"CLEANSE_TAG\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CLEANSE_TAG),ItemId_GetHoldEffectParam(ITEM_CLEANSE_TAG));
printf(",\"SOUL_DEW\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SOUL_DEW),ItemId_GetHoldEffectParam(ITEM_SOUL_DEW));
printf(",\"DEEP_SEA_TOOTH\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DEEP_SEA_TOOTH),ItemId_GetHoldEffectParam(ITEM_DEEP_SEA_TOOTH));
printf(",\"DEEP_SEA_SCALE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DEEP_SEA_SCALE),ItemId_GetHoldEffectParam(ITEM_DEEP_SEA_SCALE));
printf(",\"SMOKE_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SMOKE_BALL),ItemId_GetHoldEffectParam(ITEM_SMOKE_BALL));
printf(",\"EVERSTONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_EVERSTONE),ItemId_GetHoldEffectParam(ITEM_EVERSTONE));
printf(",\"FOCUS_BAND\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FOCUS_BAND),ItemId_GetHoldEffectParam(ITEM_FOCUS_BAND));
printf(",\"LUCKY_EGG\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LUCKY_EGG),ItemId_GetHoldEffectParam(ITEM_LUCKY_EGG));
printf(",\"SCOPE_LENS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SCOPE_LENS),ItemId_GetHoldEffectParam(ITEM_SCOPE_LENS));
printf(",\"METAL_COAT\":[%u,%u]",ItemId_GetHoldEffect(ITEM_METAL_COAT),ItemId_GetHoldEffectParam(ITEM_METAL_COAT));
printf(",\"LEFTOVERS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LEFTOVERS),ItemId_GetHoldEffectParam(ITEM_LEFTOVERS));
printf(",\"DRAGON_SCALE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DRAGON_SCALE),ItemId_GetHoldEffectParam(ITEM_DRAGON_SCALE));
printf(",\"LIGHT_BALL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LIGHT_BALL),ItemId_GetHoldEffectParam(ITEM_LIGHT_BALL));
printf(",\"SOFT_SAND\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SOFT_SAND),ItemId_GetHoldEffectParam(ITEM_SOFT_SAND));
printf(",\"HARD_STONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HARD_STONE),ItemId_GetHoldEffectParam(ITEM_HARD_STONE));
printf(",\"MIRACLE_SEED\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MIRACLE_SEED),ItemId_GetHoldEffectParam(ITEM_MIRACLE_SEED));
printf(",\"BLACK_GLASSES\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLACK_GLASSES),ItemId_GetHoldEffectParam(ITEM_BLACK_GLASSES));
printf(",\"BLACK_BELT\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLACK_BELT),ItemId_GetHoldEffectParam(ITEM_BLACK_BELT));
printf(",\"MAGNET\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MAGNET),ItemId_GetHoldEffectParam(ITEM_MAGNET));
printf(",\"MYSTIC_WATER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MYSTIC_WATER),ItemId_GetHoldEffectParam(ITEM_MYSTIC_WATER));
printf(",\"SHARP_BEAK\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SHARP_BEAK),ItemId_GetHoldEffectParam(ITEM_SHARP_BEAK));
printf(",\"POISON_BARB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POISON_BARB),ItemId_GetHoldEffectParam(ITEM_POISON_BARB));
printf(",\"NEVER_MELT_ICE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NEVER_MELT_ICE),ItemId_GetHoldEffectParam(ITEM_NEVER_MELT_ICE));
printf(",\"SPELL_TAG\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SPELL_TAG),ItemId_GetHoldEffectParam(ITEM_SPELL_TAG));
printf(",\"TWISTED_SPOON\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TWISTED_SPOON),ItemId_GetHoldEffectParam(ITEM_TWISTED_SPOON));
printf(",\"CHARCOAL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CHARCOAL),ItemId_GetHoldEffectParam(ITEM_CHARCOAL));
printf(",\"DRAGON_FANG\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DRAGON_FANG),ItemId_GetHoldEffectParam(ITEM_DRAGON_FANG));
printf(",\"SILK_SCARF\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SILK_SCARF),ItemId_GetHoldEffectParam(ITEM_SILK_SCARF));
printf(",\"UP_GRADE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_UP_GRADE),ItemId_GetHoldEffectParam(ITEM_UP_GRADE));
printf(",\"SHELL_BELL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SHELL_BELL),ItemId_GetHoldEffectParam(ITEM_SHELL_BELL));
printf(",\"SEA_INCENSE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SEA_INCENSE),ItemId_GetHoldEffectParam(ITEM_SEA_INCENSE));
printf(",\"LAX_INCENSE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LAX_INCENSE),ItemId_GetHoldEffectParam(ITEM_LAX_INCENSE));
printf(",\"LUCKY_PUNCH\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LUCKY_PUNCH),ItemId_GetHoldEffectParam(ITEM_LUCKY_PUNCH));
printf(",\"METAL_POWDER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_METAL_POWDER),ItemId_GetHoldEffectParam(ITEM_METAL_POWDER));
printf(",\"THICK_CLUB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_THICK_CLUB),ItemId_GetHoldEffectParam(ITEM_THICK_CLUB));
printf(",\"STICK\":[%u,%u]",ItemId_GetHoldEffect(ITEM_STICK),ItemId_GetHoldEffectParam(ITEM_STICK));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"RED_SCARF\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RED_SCARF),ItemId_GetHoldEffectParam(ITEM_RED_SCARF));
printf(",\"BLUE_SCARF\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLUE_SCARF),ItemId_GetHoldEffectParam(ITEM_BLUE_SCARF));
printf(",\"PINK_SCARF\":[%u,%u]",ItemId_GetHoldEffect(ITEM_PINK_SCARF),ItemId_GetHoldEffectParam(ITEM_PINK_SCARF));
printf(",\"GREEN_SCARF\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GREEN_SCARF),ItemId_GetHoldEffectParam(ITEM_GREEN_SCARF));
printf(",\"YELLOW_SCARF\":[%u,%u]",ItemId_GetHoldEffect(ITEM_YELLOW_SCARF),ItemId_GetHoldEffectParam(ITEM_YELLOW_SCARF));
printf(",\"MACH_BIKE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MACH_BIKE),ItemId_GetHoldEffectParam(ITEM_MACH_BIKE));
printf(",\"COIN_CASE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_COIN_CASE),ItemId_GetHoldEffectParam(ITEM_COIN_CASE));
printf(",\"ITEMFINDER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ITEMFINDER),ItemId_GetHoldEffectParam(ITEM_ITEMFINDER));
printf(",\"OLD_ROD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_OLD_ROD),ItemId_GetHoldEffectParam(ITEM_OLD_ROD));
printf(",\"GOOD_ROD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GOOD_ROD),ItemId_GetHoldEffectParam(ITEM_GOOD_ROD));
printf(",\"SUPER_ROD\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SUPER_ROD),ItemId_GetHoldEffectParam(ITEM_SUPER_ROD));
printf(",\"SS_TICKET\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SS_TICKET),ItemId_GetHoldEffectParam(ITEM_SS_TICKET));
printf(",\"CONTEST_PASS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CONTEST_PASS),ItemId_GetHoldEffectParam(ITEM_CONTEST_PASS));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"WAILMER_PAIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_WAILMER_PAIL),ItemId_GetHoldEffectParam(ITEM_WAILMER_PAIL));
printf(",\"DEVON_GOODS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DEVON_GOODS),ItemId_GetHoldEffectParam(ITEM_DEVON_GOODS));
printf(",\"SOOT_SACK\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SOOT_SACK),ItemId_GetHoldEffectParam(ITEM_SOOT_SACK));
printf(",\"BASEMENT_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BASEMENT_KEY),ItemId_GetHoldEffectParam(ITEM_BASEMENT_KEY));
printf(",\"ACRO_BIKE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ACRO_BIKE),ItemId_GetHoldEffectParam(ITEM_ACRO_BIKE));
printf(",\"POKEBLOCK_CASE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POKEBLOCK_CASE),ItemId_GetHoldEffectParam(ITEM_POKEBLOCK_CASE));
printf(",\"LETTER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LETTER),ItemId_GetHoldEffectParam(ITEM_LETTER));
printf(",\"EON_TICKET\":[%u,%u]",ItemId_GetHoldEffect(ITEM_EON_TICKET),ItemId_GetHoldEffectParam(ITEM_EON_TICKET));
printf(",\"RED_ORB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RED_ORB),ItemId_GetHoldEffectParam(ITEM_RED_ORB));
printf(",\"BLUE_ORB\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BLUE_ORB),ItemId_GetHoldEffectParam(ITEM_BLUE_ORB));
printf(",\"SCANNER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SCANNER),ItemId_GetHoldEffectParam(ITEM_SCANNER));
printf(",\"GO_GOGGLES\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GO_GOGGLES),ItemId_GetHoldEffectParam(ITEM_GO_GOGGLES));
printf(",\"METEORITE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_METEORITE),ItemId_GetHoldEffectParam(ITEM_METEORITE));
printf(",\"ROOM_1_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ROOM_1_KEY),ItemId_GetHoldEffectParam(ITEM_ROOM_1_KEY));
printf(",\"ROOM_2_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ROOM_2_KEY),ItemId_GetHoldEffectParam(ITEM_ROOM_2_KEY));
printf(",\"ROOM_4_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ROOM_4_KEY),ItemId_GetHoldEffectParam(ITEM_ROOM_4_KEY));
printf(",\"ROOM_6_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ROOM_6_KEY),ItemId_GetHoldEffectParam(ITEM_ROOM_6_KEY));
printf(",\"STORAGE_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_STORAGE_KEY),ItemId_GetHoldEffectParam(ITEM_STORAGE_KEY));
printf(",\"ROOT_FOSSIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_ROOT_FOSSIL),ItemId_GetHoldEffectParam(ITEM_ROOT_FOSSIL));
printf(",\"CLAW_FOSSIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CLAW_FOSSIL),ItemId_GetHoldEffectParam(ITEM_CLAW_FOSSIL));
printf(",\"DEVON_SCOPE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DEVON_SCOPE),ItemId_GetHoldEffectParam(ITEM_DEVON_SCOPE));
printf(",\"TM01\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM01),ItemId_GetHoldEffectParam(ITEM_TM01));
printf(",\"TM02\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM02),ItemId_GetHoldEffectParam(ITEM_TM02));
printf(",\"TM03\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM03),ItemId_GetHoldEffectParam(ITEM_TM03));
printf(",\"TM04\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM04),ItemId_GetHoldEffectParam(ITEM_TM04));
printf(",\"TM05\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM05),ItemId_GetHoldEffectParam(ITEM_TM05));
printf(",\"TM06\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM06),ItemId_GetHoldEffectParam(ITEM_TM06));
printf(",\"TM07\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM07),ItemId_GetHoldEffectParam(ITEM_TM07));
printf(",\"TM08\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM08),ItemId_GetHoldEffectParam(ITEM_TM08));
printf(",\"TM09\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM09),ItemId_GetHoldEffectParam(ITEM_TM09));
printf(",\"TM10\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM10),ItemId_GetHoldEffectParam(ITEM_TM10));
printf(",\"TM11\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM11),ItemId_GetHoldEffectParam(ITEM_TM11));
printf(",\"TM12\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM12),ItemId_GetHoldEffectParam(ITEM_TM12));
printf(",\"TM13\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM13),ItemId_GetHoldEffectParam(ITEM_TM13));
printf(",\"TM14\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM14),ItemId_GetHoldEffectParam(ITEM_TM14));
printf(",\"TM15\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM15),ItemId_GetHoldEffectParam(ITEM_TM15));
printf(",\"TM16\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM16),ItemId_GetHoldEffectParam(ITEM_TM16));
printf(",\"TM17\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM17),ItemId_GetHoldEffectParam(ITEM_TM17));
printf(",\"TM18\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM18),ItemId_GetHoldEffectParam(ITEM_TM18));
printf(",\"TM19\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM19),ItemId_GetHoldEffectParam(ITEM_TM19));
printf(",\"TM20\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM20),ItemId_GetHoldEffectParam(ITEM_TM20));
printf(",\"TM21\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM21),ItemId_GetHoldEffectParam(ITEM_TM21));
printf(",\"TM22\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM22),ItemId_GetHoldEffectParam(ITEM_TM22));
printf(",\"TM23\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM23),ItemId_GetHoldEffectParam(ITEM_TM23));
printf(",\"TM24\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM24),ItemId_GetHoldEffectParam(ITEM_TM24));
printf(",\"TM25\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM25),ItemId_GetHoldEffectParam(ITEM_TM25));
printf(",\"TM26\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM26),ItemId_GetHoldEffectParam(ITEM_TM26));
printf(",\"TM27\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM27),ItemId_GetHoldEffectParam(ITEM_TM27));
printf(",\"TM28\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM28),ItemId_GetHoldEffectParam(ITEM_TM28));
printf(",\"TM29\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM29),ItemId_GetHoldEffectParam(ITEM_TM29));
printf(",\"TM30\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM30),ItemId_GetHoldEffectParam(ITEM_TM30));
printf(",\"TM31\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM31),ItemId_GetHoldEffectParam(ITEM_TM31));
printf(",\"TM32\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM32),ItemId_GetHoldEffectParam(ITEM_TM32));
printf(",\"TM33\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM33),ItemId_GetHoldEffectParam(ITEM_TM33));
printf(",\"TM34\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM34),ItemId_GetHoldEffectParam(ITEM_TM34));
printf(",\"TM35\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM35),ItemId_GetHoldEffectParam(ITEM_TM35));
printf(",\"TM36\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM36),ItemId_GetHoldEffectParam(ITEM_TM36));
printf(",\"TM37\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM37),ItemId_GetHoldEffectParam(ITEM_TM37));
printf(",\"TM38\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM38),ItemId_GetHoldEffectParam(ITEM_TM38));
printf(",\"TM39\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM39),ItemId_GetHoldEffectParam(ITEM_TM39));
printf(",\"TM40\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM40),ItemId_GetHoldEffectParam(ITEM_TM40));
printf(",\"TM41\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM41),ItemId_GetHoldEffectParam(ITEM_TM41));
printf(",\"TM42\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM42),ItemId_GetHoldEffectParam(ITEM_TM42));
printf(",\"TM43\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM43),ItemId_GetHoldEffectParam(ITEM_TM43));
printf(",\"TM44\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM44),ItemId_GetHoldEffectParam(ITEM_TM44));
printf(",\"TM45\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM45),ItemId_GetHoldEffectParam(ITEM_TM45));
printf(",\"TM46\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM46),ItemId_GetHoldEffectParam(ITEM_TM46));
printf(",\"TM47\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM47),ItemId_GetHoldEffectParam(ITEM_TM47));
printf(",\"TM48\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM48),ItemId_GetHoldEffectParam(ITEM_TM48));
printf(",\"TM49\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM49),ItemId_GetHoldEffectParam(ITEM_TM49));
printf(",\"TM50\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM50),ItemId_GetHoldEffectParam(ITEM_TM50));
printf(",\"HM01\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM01),ItemId_GetHoldEffectParam(ITEM_HM01));
printf(",\"HM02\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM02),ItemId_GetHoldEffectParam(ITEM_HM02));
printf(",\"HM03\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM03),ItemId_GetHoldEffectParam(ITEM_HM03));
printf(",\"HM04\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM04),ItemId_GetHoldEffectParam(ITEM_HM04));
printf(",\"HM05\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM05),ItemId_GetHoldEffectParam(ITEM_HM05));
printf(",\"HM06\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM06),ItemId_GetHoldEffectParam(ITEM_HM06));
printf(",\"HM07\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM07),ItemId_GetHoldEffectParam(ITEM_HM07));
printf(",\"HM08\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HM08),ItemId_GetHoldEffectParam(ITEM_HM08));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"NONE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_NONE),ItemId_GetHoldEffectParam(ITEM_NONE));
printf(",\"OAKS_PARCEL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_OAKS_PARCEL),ItemId_GetHoldEffectParam(ITEM_OAKS_PARCEL));
printf(",\"POKE_FLUTE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POKE_FLUTE),ItemId_GetHoldEffectParam(ITEM_POKE_FLUTE));
printf(",\"SECRET_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SECRET_KEY),ItemId_GetHoldEffectParam(ITEM_SECRET_KEY));
printf(",\"BIKE_VOUCHER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BIKE_VOUCHER),ItemId_GetHoldEffectParam(ITEM_BIKE_VOUCHER));
printf(",\"GOLD_TEETH\":[%u,%u]",ItemId_GetHoldEffect(ITEM_GOLD_TEETH),ItemId_GetHoldEffectParam(ITEM_GOLD_TEETH));
printf(",\"OLD_AMBER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_OLD_AMBER),ItemId_GetHoldEffectParam(ITEM_OLD_AMBER));
printf(",\"CARD_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_CARD_KEY),ItemId_GetHoldEffectParam(ITEM_CARD_KEY));
printf(",\"LIFT_KEY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_LIFT_KEY),ItemId_GetHoldEffectParam(ITEM_LIFT_KEY));
printf(",\"HELIX_FOSSIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_HELIX_FOSSIL),ItemId_GetHoldEffectParam(ITEM_HELIX_FOSSIL));
printf(",\"DOME_FOSSIL\":[%u,%u]",ItemId_GetHoldEffect(ITEM_DOME_FOSSIL),ItemId_GetHoldEffectParam(ITEM_DOME_FOSSIL));
printf(",\"SILPH_SCOPE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SILPH_SCOPE),ItemId_GetHoldEffectParam(ITEM_SILPH_SCOPE));
printf(",\"BICYCLE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BICYCLE),ItemId_GetHoldEffectParam(ITEM_BICYCLE));
printf(",\"TOWN_MAP\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TOWN_MAP),ItemId_GetHoldEffectParam(ITEM_TOWN_MAP));
printf(",\"VS_SEEKER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_VS_SEEKER),ItemId_GetHoldEffectParam(ITEM_VS_SEEKER));
printf(",\"FAME_CHECKER\":[%u,%u]",ItemId_GetHoldEffect(ITEM_FAME_CHECKER),ItemId_GetHoldEffectParam(ITEM_FAME_CHECKER));
printf(",\"TM_CASE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TM_CASE),ItemId_GetHoldEffectParam(ITEM_TM_CASE));
printf(",\"BERRY_POUCH\":[%u,%u]",ItemId_GetHoldEffect(ITEM_BERRY_POUCH),ItemId_GetHoldEffectParam(ITEM_BERRY_POUCH));
printf(",\"TEACHY_TV\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TEACHY_TV),ItemId_GetHoldEffectParam(ITEM_TEACHY_TV));
printf(",\"TRI_PASS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TRI_PASS),ItemId_GetHoldEffectParam(ITEM_TRI_PASS));
printf(",\"RAINBOW_PASS\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RAINBOW_PASS),ItemId_GetHoldEffectParam(ITEM_RAINBOW_PASS));
printf(",\"TEA\":[%u,%u]",ItemId_GetHoldEffect(ITEM_TEA),ItemId_GetHoldEffectParam(ITEM_TEA));
printf(",\"MYSTIC_TICKET\":[%u,%u]",ItemId_GetHoldEffect(ITEM_MYSTIC_TICKET),ItemId_GetHoldEffectParam(ITEM_MYSTIC_TICKET));
printf(",\"AURORA_TICKET\":[%u,%u]",ItemId_GetHoldEffect(ITEM_AURORA_TICKET),ItemId_GetHoldEffectParam(ITEM_AURORA_TICKET));
printf(",\"POWDER_JAR\":[%u,%u]",ItemId_GetHoldEffect(ITEM_POWDER_JAR),ItemId_GetHoldEffectParam(ITEM_POWDER_JAR));
printf(",\"RUBY\":[%u,%u]",ItemId_GetHoldEffect(ITEM_RUBY),ItemId_GetHoldEffectParam(ITEM_RUBY));
printf(",\"SAPPHIRE\":[%u,%u]",ItemId_GetHoldEffect(ITEM_SAPPHIRE),ItemId_GetHoldEffectParam(ITEM_SAPPHIRE));puts("},\"types\":[");for(unsigned i=0;i<sizeof(gTypeEffectiveness);i++)printf("%s%u",i?",":"",gTypeEffectiveness[i]);puts("],\"hold_types\":[");for(unsigned i=0;i<sizeof(sHoldEffectToType)/2;i++)printf("%s[%u,%u]",i?",":"",sHoldEffectToType[i][0],sHoldEffectToType[i][1]);puts("]}");}
