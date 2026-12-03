//! Focus punch for double battles.

use super::*;

impl DoubleBattle {

    pub(super) fn start_front_focus_event(&mut self) -> bool {
        if self.phase != DPhase::Resolve || self.focus_page.is_some() { return false; }
        let Some((_, side, slot)) = self.focus_events.iter().find(|(position, _, _)| *position == 0).copied() else { return false; };
        let player = side == Side::Player;
        let mut anim = crate::move_anim::MoveAnim::from_label(
            firered_data::move_anims::MoveAnimsDb::shared(),
            "General_FocusPunchSetUp", player, player, 0,
        ).expect("native Focus Punch setup animation must be present");
        anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(battler_index(side,slot), battler_index(side,slot), std::array::from_fn(|id| {let (side,slot)=battler_at(id);self.battler(side,slot).mon.species.clone()}));
        anim.species = [self.player[slot].mon.species.clone(), self.enemy[slot].mon.species.clone()];
        let per = crate::game::text_speed_per_char(self.text_speed) as usize;
        self.focus_page = Some(Box::new(FocusSetupPage {
            side, slot, text: self.messages[0].clone(), phase: FocusSetupPhase::Clear,
            printer: crate::game::BattleLearnPage::new_script_wait("", 1, per), anim, se_left: 0,
            skip_animation: crate::move_anim::general_animation_skipped_behind_substitute(
                "General_FocusPunchSetUp", self.battler(side, slot).sub_hp > 0,
            ),
        }));
        self.bounce_t = None;
        true
    }

    pub(super) fn update_focus_page(&mut self, input: &InputState) -> bool {
        let Some(page) = &mut self.focus_page else { return false; };
        let per = crate::game::text_speed_per_char(self.text_speed) as usize;
        let done = match page.phase {
            FocusSetupPhase::Clear => {
                let (done, audio) = page.printer.update(per, input, &mut page.se_left);
                self.pending_sfx.extend(audio);
                if done {
                    // TryHandleLaunchBattleTableAnimation bypasses this table
                    // animation behind Substitute, but still prints the page.
                    page.phase = if page.skip_animation { FocusSetupPhase::RegisterText } else { FocusSetupPhase::Animation };
                }
                false
            }
            FocusSetupPhase::Animation => {
                page.anim.tick_shared(&mut self.rng);
                if page.anim.is_done() { page.phase = FocusSetupPhase::AnimationController; }
                for event in page.anim.sfx_log.drain(..) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        event.song as u16, event.pan.clamp(-64, 63) as i8, crate::sfx::SfxSource::Battle,
                    ));
                }
                false
            }
            FocusSetupPhase::AnimationController => { page.phase = FocusSetupPhase::RegisterText; false }
            FocusSetupPhase::RegisterText => {
                page.printer = crate::game::BattleLearnPage::new_script_wait(&page.text.replace('\n', "\\n"), 64, per);
                page.phase = FocusSetupPhase::Text;
                false
            }
            FocusSetupPhase::Text => {
                let (done, audio) = page.printer.update(per, input, &mut page.se_left);
                self.pending_sfx.extend(audio);
                if done { page.phase = FocusSetupPhase::CallbackPop; }
                false
            }
            FocusSetupPhase::CallbackPop => { page.phase = FocusSetupPhase::Scan; false }
            FocusSetupPhase::Scan => {
                if self.focus_events.len() == 1 && self.messages.len() == 1 {
                    // The final scan installs RunTurnActionsFunctions; its
                    // first action runs on the following gBattleMainFunc call.
                    page.phase = FocusSetupPhase::Actions;
                    false
                } else { true }
            }
            FocusSetupPhase::Actions => true,
        };
        if done { self.remove_front_message(); self.continue_messages(); }
        true
    }

    pub(super) fn focus_anim(&self) -> Option<(&FocusSetupPage, &crate::move_anim::MoveAnim<'static>)> {
        self.focus_page.as_deref().filter(|page| page.phase == FocusSetupPhase::Animation).map(|page| (page, &page.anim))
    }
}
