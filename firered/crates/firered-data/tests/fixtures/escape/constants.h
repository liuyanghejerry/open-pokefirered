#define B_SIDE_PLAYER     0
#define BATTLE_TYPE_DOUBLE             (1 << 0)
#define BATTLE_TYPE_GHOST              (1 << 15) // Used in pokeemerald as BATTLE_TYPE_TWO_OPPONENTS.
#define BATTLE_TYPE_GHOST_UNVEILED     (1 << 13) // Re-use of BATTLE_TYPE_LEGENDARY, when combined with BATTLE_TYPE_GHOST
#define IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE(flags) ((flags) & BATTLE_TYPE_GHOST && !((flags) & BATTLE_TYPE_GHOST_UNVEILED))
#define FLEE_ITEM    1
#define FLEE_ABILITY 2
#define B_OUTCOME_RAN                  4
#define ITEM_SMOKE_BALL 194
#define ITEM_ENIGMA_BERRY 175
#define ABILITY_RUN_AWAY 50
#define HOLD_EFFECT_CAN_ALWAYS_RUN 37
