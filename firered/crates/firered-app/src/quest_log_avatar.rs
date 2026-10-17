//! All nine original `quest_log_player.c` graphics transitions and their
//! priority0 VS Seeker / priority255 fishing task bodies. World graphics,
//! held movement and field effects are services, not substitutes for these
//! source task states. Dispatch occurs from QL_UpdateObject in AnimateSprites,
//! after RunTasks; newly created tasks first run on the next callback.

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct AvatarInputs {
    pub playback_state: u8,
    pub avatar_flags: u8,
    pub facing_direction: u8,
    pub movement_direction: u8,
    pub vs_effect_active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    SetGraphicsByState(u8),
    TurnToMovementDirection,
    SetAvatarStateMask(u8),
    BikeClearState,
    LockFieldControls,
    UnlockFieldControls,
    SetPreventStep(bool),
    ClearHeldMovement,
    EnableAnimation,
    StartSpriteAnimation(u8),
    ResetSpriteOffsets,
    StartSurfBlob,
    BobPlayerAndMon,
    StartVsSeekerFieldEffect,
    UnfreezeObjects,
    CreateStopSurfingNoMusic { direction: u8 },
}

#[derive(Clone, Copy, Debug, Default)]
struct FishTask { state: u8, timer: u16 }

#[derive(Clone, Debug, Default)]
pub(crate) struct QuestLogAvatar {
    fishing: Vec<FishTask>,
    vs_tasks: usize,
    effects: Vec<Effect>,
}

impl QuestLogAvatar {
    pub(crate) fn new() -> Self { Self::default() }

    pub(crate) fn transition(&mut self, state: u8, input: AvatarInputs) {
        match state {
            0 => self.effects.extend([
                Effect::SetGraphicsByState(0), Effect::TurnToMovementDirection,
                Effect::SetAvatarStateMask(1),
            ]),
            1 => self.effects.extend([
                Effect::SetGraphicsByState(1), Effect::TurnToMovementDirection,
                Effect::SetAvatarStateMask(2), Effect::BikeClearState,
            ]),
            2 => {
                if matches!(input.playback_state, 1 | 3) {
                    self.effects.extend([Effect::LockFieldControls, Effect::SetPreventStep(true)]);
                    self.fishing.push(FishTask::default());
                } else {
                    self.effects.extend([Effect::SetGraphicsByState(4),
                        Effect::StartSpriteAnimation(fishing_animation(input.facing_direction, false))]);
                }
            }
            3 => {
                if input.avatar_flags & 8 == 0 {
                    self.effects.extend([
                        Effect::SetGraphicsByState(2), Effect::TurnToMovementDirection,
                        Effect::SetAvatarStateMask(8), Effect::StartSurfBlob, Effect::BobPlayerAndMon,
                    ]);
                }
            }
            4..=7 => self.effects.push(Effect::CreateStopSurfingNoMusic { direction: state - 3 }),
            8 => {
                self.effects.push(Effect::StartVsSeekerFieldEffect);
                self.vs_tasks += 1;
            }
            _ => {} // Original QuestLogUpdatePlayerSprite bounds check.
        }
    }

    /// The alignment service runs synchronously at the original source site.
    /// It must return animEnded *after* AlignFishingAnimationFrames calls
    /// AnimateSprite, rather than a stale pre-task flag.
    pub(crate) fn run_task_priority(&mut self, priority: u8, input: AvatarInputs,
        align_fishing: &mut impl FnMut() -> bool) {
        if priority == 0 && !input.vs_effect_active {
            for _ in 0..std::mem::take(&mut self.vs_tasks) {
                self.effects.extend([Effect::UnfreezeObjects, Effect::UnlockFieldControls]);
            }
        }
        if priority != 255 { return; }
        let mut survivors = Vec::new();
        for mut task in std::mem::take(&mut self.fishing) {
            match task.state {
                0 => {
                    self.effects.extend([Effect::ClearHeldMovement, Effect::EnableAnimation,
                        Effect::SetGraphicsByState(4),
                        Effect::StartSpriteAnimation(fishing_animation(input.facing_direction, false))]);
                    task.state = 1; task.timer = 0;
                    survivors.push(task);
                }
                1 => {
                    align_fishing();
                    if task.timer < 60 { task.timer += 1; } else { task.state = 2; }
                    survivors.push(task);
                }
                2 => {
                    self.effects.push(Effect::StartSpriteAnimation(fishing_animation(input.facing_direction, true)));
                    task.state = 3;
                    survivors.push(task);
                }
                _ => {
                    if align_fishing() {
                        self.effects.extend([
                            Effect::SetGraphicsByState(if input.avatar_flags & 8 == 0 { 0 } else { 2 }),
                            Effect::TurnToMovementDirection, Effect::ResetSpriteOffsets,
                            Effect::UnlockFieldControls,
                        ]);
                    } else { survivors.push(task); }
                }
            }
        }
        self.fishing = survivors;
    }

    pub(crate) fn has_tasks(&self) -> bool { !self.fishing.is_empty() || self.vs_tasks != 0 }
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> { std::mem::take(&mut self.effects) }
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"fishing":self.fishing.iter().map(|t|serde_json::json!({"state":t.state,"timer":t.timer})).collect::<Vec<_>>(),
            "vs_tasks":self.vs_tasks})
    }
}

/// Original GetFishingDirectionAnimNum / GetFishingNoCatchDirectionAnimNum
/// tables include DIR_NONE and four diagonal aliases. Invalid directions are
/// a portable corrupt-input fallback to south, never an unchecked table read.
pub(crate) fn fishing_animation(direction: u8, put_away: bool) -> u8 {
    const CAST: [u8;9] = [0,0,1,2,3,0,0,1,1];
    CAST.get(usize::from(direction)).copied().unwrap_or(0) + if put_away {4} else {0}
}

#[cfg(test)]
#[path = "../../../../assets/recreation-quest-log-playback/tests/avatar.rs"]
mod tests;
