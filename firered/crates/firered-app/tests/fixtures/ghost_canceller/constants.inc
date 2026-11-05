#define ABILITY_EARLY_BIRD 48
#define ABILITY_TRUANT 54
#define BATTLE_TYPE_GHOST              (1 << 15) // Used in pokeemerald as BATTLE_TYPE_TWO_OPPONENTS.
#define BATTLE_TYPE_GHOST_UNVEILED     (1 << 13) // Re-use of BATTLE_TYPE_LEGENDARY, when combined with BATTLE_TYPE_GHOST
#define BATTLE_TYPE_LEGENDARY          (1 << 13)
#define B_MSG_DEFROSTED         0
#define B_MSG_DEFROSTED_BY_MOVE 1
#define B_MSG_LOAFING            0
#define B_MSG_WOKE_UP        0
#define B_MSG_WOKE_UP_UPROAR 1
#define B_SIDE_PLAYER     0
#define EFFECT_THAW_HIT 125
#define HITMARKER_NO_ATTACKSTRING       (1 << 9)
#define HITMARKER_UNABLE_TO_USE_MOVE    (1 << 19)
#define ISO_RANDOMIZE1(val)(RAND_MULT * (val) + 24691)
#define IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE(flags) ((flags) & BATTLE_TYPE_GHOST && !((flags) & BATTLE_TYPE_GHOST_UNVEILED))
#define MOVE_BIDE 117
#define MOVE_FLAME_WHEEL 172
#define MOVE_GROWL 45
#define MOVE_NONE 0
#define MOVE_POUND 1
#define MOVE_RESULT_MISSED             (1 << 0)
#define MOVE_SLEEP_TALK 214
#define MOVE_SNORE 173
#define MOVE_TACKLE 33
#define MOVE_TARGET_SELECTED            0
#define MULTISTRING_CHOOSER     5
#define RAND_MULT 1103515245
#define STATUS1_FREEZE           (1 << 5)
#define STATUS1_PARALYSIS        (1 << 6)
#define STATUS1_SLEEP            (1 << 0 | 1 << 1 | 1 << 2) // First 3 bits (Number of turns to sleep)
#define STATUS2_BIDE                  (1 << 8 | 1 << 9)
#define STATUS2_BIDE_TURN(num)        (((num) << 8) & STATUS2_BIDE)
#define STATUS2_CONFUSION             (1 << 0 | 1 << 1 | 1 << 2)
#define STATUS2_CONFUSION_TURN(num)   ((num) << 0)
#define STATUS2_DESTINY_BOND          (1 << 25)
#define STATUS2_FLINCHED              (1 << 3)
#define STATUS2_INFATUATION           (1 << 16 | 1 << 17 | 1 << 18 | 1 << 19)  // 4 bits, one for every battler
#define STATUS2_MULTIPLETURNS         (1 << 12)
#define STATUS2_NIGHTMARE             (1 << 27)
#define STATUS2_RECHARGE              (1 << 22)
#define STATUS3_GRUDGE                  (1 << 14)
