//! Roar/Whirlwind's live attack-animation barrier.
//!
//! Selection precedes animation. Game then hands control to replacement.rs
//! for return/data/send-out callbacks; standalone rule callers use the
//! synchronous switching path. replacement/finish owns the script return
//! through entry effects, EXP, moveend and any mandatory replacement.

use super::{
    battler_index, Action, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side,
};
use crate::{game::BattleLearnPage, move_anim::MoveAnim};
use dotzuki_renderer::input::InputState;
use firered_data::pokedex::{MoveData, Pokedex};

/// The reserve offset belongs to the unchanged party/bench until commit.
/// The live action holds the turn; no later action can rearrange that owner.
#[derive(Clone, Copy)]
pub(super) struct Selection {
    pub(super) side: Side,
    pub(super) slot: usize,
    pub(super) reserve: usize,
}

use super::replacement::move_animation::AnimationPart;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    AttackString,
    Admission,
    NoAnimationPause(u8),
    Animation(AnimationPart),
    Controller(AnimationPart),
    Commit,
    Replacement,
}

pub(super) struct Roar {
    action: Action,
    mv: MoveData,
    selected: Option<Selection>,
    phase: Phase,
    substitute: bool,
    animation: Option<MoveAnim<'static>>,
}

impl Roar {
    pub(super) fn roles(&self) -> (&Action, Side, usize) {
        let (side, slot) = self
            .selected
            .map(|s| (s.side, s.slot))
            .unwrap_or_else(|| self.action.target_battler());
        (&self.action, side, slot)
    }

    pub(super) fn projection(&self) -> serde_json::Value {
        let (action, side, slot) = self.roles();
        serde_json::json!({
            "move":action.move_name,"phase":format!("{:?}",self.phase),
            "attacker":battler_index(action.side,action.slot),"target":battler_index(side,slot),
            "reserve_offset":self.selected.map(|s|s.reserve),
            "animation_frame":self.animation.as_ref().map(|a|a.frame),
        })
    }
}

impl DoubleBattle {
    pub(super) fn start_live_roar(&mut self, action: &Action, mv: &MoveData) {
        let position = self
            .messages
            .len()
            .checked_sub(1)
            .expect("Roar attack string");
        let per = crate::game::text_speed_per_char(self.text_speed) as usize;
        let printer =
            BattleLearnPage::new_script_wait(&self.messages[position].replace('\n', "\\n"), 1, per);
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::ForcedSwitch;
        page.roar = Some(Roar {
            action: action.clone(),
            mv: mv.clone(),
            selected: None,
            phase: Phase::AttackString,
            substitute: false,
            animation: None,
        });
        self.live_strike = Some(page);
    }

    fn start_roar_animation(&self, roar: &mut Roar, part: AnimationPart) {
        let selected = roar.selected.expect("admitted forced switch");
        roar.animation = self.replacement_move_animation(
            &roar.action, &roar.mv, battler_index(selected.side, selected.slot), part, true,
        );
        roar.phase = Phase::Animation(part);
    }

    fn tick_roar_animation(&mut self, roar: &mut Roar, part: AnimationPart) -> bool {
        let selected = roar.selected.unwrap();
        let actor = battler_index(roar.action.side, roar.action.slot);
        let target = if part == AnimationPart::Move {
            battler_index(selected.side, selected.slot)
        } else { actor };
        self.tick_replacement_move_animation(&mut roar.animation, actor, target)
    }

    pub(super) fn tick_live_roar(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
        input: &InputState,
    ) {
        let mut roar = page.roar.take().expect("live forced-switch owner");
        match roar.phase {
            Phase::AttackString => {
                let per = crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done, sound) = page.printer.update(per, input, &mut page.se_left);
                self.pending_sfx.extend(sound);
                if done {
                    roar.phase = Phase::Admission;
                }
            }
            Phase::Admission => {
                roar.selected = self.prepare_roar(&roar.action, &roar.mv);
                if roar.selected.is_some() {
                    if !self.anim_on {
                        // Cmd_attackanimation jumps to BattleScript_Pausex20
                        // without emitting a move controller. In particular,
                        // that controller must not swap the attacker's doll.
                        roar.phase = Phase::NoAnimationPause(0);
                    } else {
                        roar.substitute =
                            self.battler(roar.action.side, roar.action.slot).sub_hp > 0;
                        let part = if roar.substitute {
                            AnimationPart::SubstituteOut
                        } else {
                            AnimationPart::Move
                        };
                        self.start_roar_animation(&mut roar, part);
                    }
                } else {
                    // Keep the failure caption queued behind the announcement.
                    self.remove_front_message();
                    page.phase = DoubleStrikePhase::AfterHit;
                }
            }
            Phase::NoAnimationPause(elapsed) => {
                roar.phase = if elapsed + 1 == 32 {
                    Phase::Controller(AnimationPart::Move)
                } else {
                    Phase::NoAnimationPause(elapsed + 1)
                };
            }
            Phase::Animation(part) => {
                if self.tick_roar_animation(&mut roar, part) {
                    roar.phase = Phase::Controller(part);
                }
            }
            Phase::Controller(AnimationPart::SubstituteOut) => {
                self.start_roar_animation(&mut roar, AnimationPart::Move);
            }
            Phase::Controller(AnimationPart::Move) if roar.substitute => {
                self.start_roar_animation(&mut roar, AnimationPart::SubstituteBack);
            }
            Phase::Controller(_) => {
                roar.phase = Phase::Commit;
            }
            Phase::Commit => {
                if self.replacement.connected {
                    let selected = roar.selected.unwrap();
                    self.begin_forced_replacement_return(battler_index(selected.side, selected.slot));
                    self.begin_native_replacement(roar.selected.unwrap(), self.anim_on);
                    roar.phase = Phase::Replacement;
                } else {
                    self.install_forced_replacement(roar.selected.unwrap(), dex);
                    self.remove_front_message();
                    page.phase = DoubleStrikePhase::AfterHit;
                }
            }
            Phase::Replacement => {
                if self.tick_native_replacement(page, dex, input) {
                    self.remove_front_message();
                    page.phase = DoubleStrikePhase::AfterHit;
                }
            }
        }
        page.roar = Some(roar);
    }

    pub(super) fn live_roar_animation(&self) -> Option<(usize, &MoveAnim<'static>)> {
        let roar = self
            .live_strike
            .as_ref()
            .filter(|p| p.position == 0)?
            .roar
            .as_ref()?;
        Some((
            battler_index(roar.action.side, roar.action.slot),
            roar.animation.as_ref()?,
        ))
    }

    /// The substitute's new interpreter starts with fresh anchors. The target
    /// remains beyond the screen after SlideOffScreen until the real swap.
    pub(super) fn roar_target_offscreen(&self, id: usize) -> bool {
        self.live_strike
            .as_ref()
            .filter(|p| p.position == 0)
            .and_then(|p| p.roar.as_ref())
            .is_some_and(|roar| {
                roar.substitute
                    && matches!(
                        roar.phase,
                        Phase::Animation(AnimationPart::SubstituteBack)
                            | Phase::Controller(AnimationPart::SubstituteBack)
                            | Phase::Commit
                    )
                    && roar
                        .selected
                        .is_some_and(|s| battler_index(s.side, s.slot) == id)
            })
    }
}

#[cfg(test)]
#[path = "tests/forced_switch_animation.rs"]
mod tests;
