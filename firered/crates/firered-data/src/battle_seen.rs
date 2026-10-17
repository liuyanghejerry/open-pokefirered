//! Original Seen policy at BattleIntroDrawTrainersOrMonsSprites.
//! Caller supplies actual raw flags, battler side and prior controller flags.
//! This predicate does not create an opening callback or establish its timing.

pub const LINK: u32 = 1 << 1;
pub const TRAINER: u32 = 1 << 3;
pub const SAFARI: u32 = 1 << 7;
pub const OLD_MAN_TUTORIAL: u32 = 1 << 9;
pub const ROAMER: u32 = 1 << 10;
pub const EREADER_TRAINER: u32 = 1 << 11;
pub const LEGENDARY: u32 = 1 << 13;
pub const GHOST_UNVEILED: u32 = 1 << 13;
pub const GHOST: u32 = 1 << 15;
pub const POKEDUDE: u32 = 1 << 16;
pub const LEGENDARY_FRLG: u32 = 1 << 18;

const EXCLUDED: u32 =
    EREADER_TRAINER | POKEDUDE | LINK | GHOST | OLD_MAN_TUTORIAL | LEGENDARY;

/// Entire source branch priority, including the LEGENDARY/UNVEILED alias.
/// `battler_side` is native0 player /1 opponent. Other side values do not
/// equal B_SIDE_OPPONENT. A busy controller makes the whole source callback
/// return before its loop. The caller must invoke at the actual owner boundary.
pub const fn intro_draw_sets_seen(
    flags: u32,
    battler_side: u8,
    controller_exec_flags: u32,
) -> bool {
    if controller_exec_flags != 0 {
        return false;
    }
    if flags & TRAINER != 0 {
        battler_side == 1 && flags & EXCLUDED == 0
    } else if battler_side == 1 {
        if flags & (GHOST | GHOST_UNVEILED) != 0 {
            // IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE, preserved before the else.
            !(flags & GHOST != 0 && flags & GHOST_UNVEILED == 0)
        } else {
            flags & EXCLUDED == 0
        }
    } else {
        false
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/drafts/opening-seen-correction-next-001/tests/opening_seen_original.rs"]
mod original;
