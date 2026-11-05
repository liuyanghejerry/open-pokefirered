#define B_POSITION_PLAYER_LEFT        0
#define B_POSITION_PLAYER_RIGHT       2
#define B_SIDE_PLAYER     0
#define BATTLE_TYPE_DOUBLE             (1 << 0)
#define BATTLE_TYPE_LINK               (1 << 1)
#define BATTLE_TYPE_TRAINER            (1 << 3)
#define BATTLE_TYPE_FIRST_BATTLE       (1 << 4)
#define BATTLE_TYPE_SAFARI             (1 << 7)
#define BATTLE_TYPE_ROAMER             (1 << 10)
#define BATTLE_TYPE_GHOST              (1 << 15) // Used in pokeemerald as BATTLE_TYPE_TWO_OPPONENTS.
#define BATTLE_TYPE_GHOST_UNVEILED     (1 << 13) // Re-use of BATTLE_TYPE_LEGENDARY, when combined with BATTLE_TYPE_GHOST
#define IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE(flags) ((flags) & BATTLE_TYPE_GHOST && !((flags) & BATTLE_TYPE_GHOST_UNVEILED))
#define B_OUTCOME_WON                  1
#define B_OUTCOME_LOST                 2
#define B_OUTCOME_RAN                  4
#define B_OUTCOME_MON_FLED             6
#define B_OUTCOME_LINK_BATTLE_RAN      (1 << 7) // 128
#define STATUS1_SLEEP            (1 << 0 | 1 << 1 | 1 << 2) // First 3 bits (Number of turns to sleep)
#define STATUS2_WRAPPED               (1 << 13 | 1 << 14 | 1 << 15)
#define STATUS2_ESCAPE_PREVENTION     (1 << 26)
#define STATUS2_RAGE                  (1 << 23)
#define STATUS2_DESTINY_BOND          (1 << 25)
#define STATUS3_GRUDGE                  (1 << 14)
#define HITMARKER_RUN                   (1 << 15)
#define FLEE_ITEM    1
#define FLEE_ABILITY 2
#define B_ACTION_USE_MOVE                  0
#define B_ACTION_USE_ITEM                  1
#define B_ACTION_SWITCH                    2
#define B_ACTION_RUN                       3
#define B_ACTION_SAFARI_WATCH_CAREFULLY    4
#define B_ACTION_EXEC_SCRIPT               10
#define MOVE_TARGET_USER_OR_SELECTED    (1 << 1)
#define MOVE_TARGET_USER                (1 << 4)
#define MOVE_TARGET_BOTH                (1 << 3)
#define MOVE_NONE 0
#define MOVE_SPLASH 150
#define MOVE_FOCUS_PUNCH 264
#define MOVE_RAGE 99
#define MULTISTRING_CHOOSER     5
#define ITEM_SMOKE_BALL 194
#define ITEM_ENIGMA_BERRY 175
#define ABILITY_RUN_AWAY 50
#define HOLD_EFFECT_CAN_ALWAYS_RUN 37
#define AI_CHOICE_WATCH 5
#define AI_CHOICE_FLEE 4
