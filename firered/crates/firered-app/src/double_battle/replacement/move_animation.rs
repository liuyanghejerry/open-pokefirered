//! Shared move-controller animation resources for replacement moves.
use crate::double_battle::{battler_at, battler_index, Action, DoubleBattle, Side};
use crate::move_anim::MoveAnim;
use firered_data::pokedex::MoveData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::double_battle) enum AnimationPart {
    SubstituteOut,
    Move,
    SubstituteBack,
}

impl DoubleBattle {
    pub(in crate::double_battle) fn replacement_move_animation(
        &self,
        action: &Action,
        mv: &MoveData,
        target: usize,
        part: AnimationPart,
        hide_target: bool,
    ) -> Option<MoveAnim<'static>> {
        let actor = battler_index(action.side, action.slot);
        let player = action.side == Side::Player;
        let mut animation = match part {
            AnimationPart::Move => self.animation_for_move(&mv.name, player, target & 1 == 0, 0),
            AnimationPart::SubstituteOut | AnimationPart::SubstituteBack => {
                let label = if part == AnimationPart::SubstituteOut {
                    "Special_SubstituteToMon"
                } else {
                    "Special_MonToSubstitute"
                };
                Some(
                    MoveAnim::from_label(
                        firered_data::move_anims::MoveAnimsDb::shared(),
                        label,
                        player,
                        player,
                        0,
                    )
                    .expect("native substitute swap animation"),
                )
            }
        };
        if let Some(anim) = animation.as_mut() {
            anim.preview_icons = self.studio_icons.clone();
            anim.bind_picture_forms(self.animation_forms());
            anim.bind_double_participants(
                actor,
                if part == AnimationPart::Move {
                    target
                } else {
                    actor
                },
                std::array::from_fn(|id| {
                    let (side, slot) = battler_at(id);
                    self.battler(side, slot).mon.species.clone()
                }),
            );
            anim.bind_substitute_pictures(std::array::from_fn(|id| {
                if id == actor {
                    part == AnimationPart::SubstituteOut
                } else {
                    let (side, slot) = battler_at(id);
                    self.battler(side, slot).sub_hp > 0
                }
            }));
            anim.bind_battler_visibility(std::array::from_fn(|id| {
                let (side, slot) = battler_at(id);
                let battler = self.battler(side, slot);
                battler.alive()
                    && battler.semi_move().is_none()
                    && !(hide_target && part == AnimationPart::SubstituteBack && id == target)
            }));
            anim.move_power = mv.power;
        }
        animation
    }

    pub(in crate::double_battle) fn tick_replacement_move_animation(
        &mut self,
        animation: &mut Option<MoveAnim<'static>>,
        actor: usize,
        target: usize,
    ) -> bool {
        let Some(anim) = animation.as_mut() else {
            return true;
        };
        anim.tick_shared(&mut self.rng);
        for sound in anim.sfx_log.drain(..) {
            self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                sound.song as u16,
                sound.pan.clamp(-64, 63) as i8,
                crate::sfx::SfxSource::MoveAnim,
            ));
        }
        for cry in anim.cry_log.drain(..) {
            let id = [actor, target][(cry.side & 1) as usize] ^ if cry.side >= 2 { 2 } else { 0 };
            let (side, slot) = battler_at(id);
            let species = &self.battler(side, slot).mon.species;
            let source = self
                .studio_cry_sources
                .get(species)
                .map(String::as_str)
                .unwrap_or(species);
            let cry_id = self
                .studio_cries
                .clip(source)
                .map_or(crate::sfx::NO_CRY, |c| c.cry_id);
            self.pending_sfx.push(crate::sfx::SfxRequest::cry(
                cry_id,
                cry.mode,
                if side == Side::Player { -64 } else { 63 },
            ));
        }
        anim.is_done()
    }
}
