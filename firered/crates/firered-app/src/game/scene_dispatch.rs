//! Explicit GBA `CB2` modal scene & `VBlank` transfer ownership table for [`FireRedGame`].
//!
//! Centralizes the priority ordering of full-screen modal `CB2` callbacks (before and after
//! Quest Log interception), field-transition palette fade coefficient queries, and VBlank
//! hardware publication phases so `frame_callback.rs` remains a concise lifecycle coordinator.

use super::*;

/// Exclusive modal `CB2` owners evaluated *before* Quest Log `CB1` interception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreQuestLogModalCb2 {
    CaughtNaming,
    FieldNaming,
    PcNaming,
    Diploma,
    TradeEntry,
    TradeReturn,
    LinkScreen,
    EggHatch,
    ShopScene,
    FlyMap,
    FlashMenu,
    NativeMailView,
    EasyChat,
    PartyChoose,
    FieldTutor,
    MoveDeleter,
    MoveRelearner,
    FameChecker,
    PartyBag,
    PartyItemGive,
    PartyMailTake,
    MailboxLoading,
}

/// Exclusive modal `CB2` owners evaluated *after* Quest Log `CB1` interception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PostQuestLogModalCb2 {
    TeachyTv,
    Pokedex,
    SlotMachine,
    TrainerCard,
    HallOfFamePc,
    HallOfFameScreen,
    AuthoredCredits,
    Credits,
}

impl FireRedGame {
    #[inline]
    fn begin_modal_sound_frame(&mut self) {
        if !self.help_outer_sound_frame_started {
            self.sfx.begin_frame();
        }
        self.help_outer_sound_frame_started = false;
    }

    #[inline]
    fn finish_modal_clock_and_sound(&mut self) {
        self.tick_play_time();
        self.sfx.finish_frame();
    }

    /// Return the active pre-Quest-Log modal `CB2` owner in exact GBA callback precedence.
    pub(crate) fn active_pre_quest_log_cb2(&self) -> Option<PreQuestLogModalCb2> {
        if self.caught_naming.is_some() {
            Some(PreQuestLogModalCb2::CaughtNaming)
        } else if self.field_naming.is_some() {
            Some(PreQuestLogModalCb2::FieldNaming)
        } else if self.pc_naming_owns_callback() {
            Some(PreQuestLogModalCb2::PcNaming)
        } else if self.diploma.is_some() {
            Some(PreQuestLogModalCb2::Diploma)
        } else if self.trade_entry_owns_callback() {
            Some(PreQuestLogModalCb2::TradeEntry)
        } else if matches!(self.script_overlay, Some(ScriptOverlay::TradeReturn(_))) {
            Some(PreQuestLogModalCb2::TradeReturn)
        } else if self.link.owns_callback()
            && self.script_overlay.is_none()
            && self.evolution_scene.is_none()
        {
            Some(PreQuestLogModalCb2::LinkScreen)
        } else if self.egg_hatch_owns_callback() {
            Some(PreQuestLogModalCb2::EggHatch)
        } else if self.shop_owns_scene_callback() {
            Some(PreQuestLogModalCb2::ShopScene)
        } else if self.fly_flow.is_some() {
            Some(PreQuestLogModalCb2::FlyMap)
        } else if self.flash_menu.is_some() {
            Some(PreQuestLogModalCb2::FlashMenu)
        } else if self.native_mail_view.is_some() {
            Some(PreQuestLogModalCb2::NativeMailView)
        } else if self.easy_chat.is_some() || self.profile_chat.is_some() {
            Some(PreQuestLogModalCb2::EasyChat)
        } else if self.native_party_choose_owns_callback() {
            Some(PreQuestLogModalCb2::PartyChoose)
        } else if self.native_field_tutor.is_some() {
            Some(PreQuestLogModalCb2::FieldTutor)
        } else if self.native_move_deleter.is_some() {
            Some(PreQuestLogModalCb2::MoveDeleter)
        } else if self.move_relearner_owns_callback() {
            Some(PreQuestLogModalCb2::MoveRelearner)
        } else if self.native_fame_checker.is_some() {
            Some(PreQuestLogModalCb2::FameChecker)
        } else if self.native_party_bag_parent.is_some() && !self.native_field_bag_yields() {
            Some(PreQuestLogModalCb2::PartyBag)
        } else if self.native_party_item_give.is_some() {
            Some(PreQuestLogModalCb2::PartyItemGive)
        } else if self.native_party_mail_take.is_some() {
            Some(PreQuestLogModalCb2::PartyMailTake)
        } else if self.native_mailbox_loading() {
            Some(PreQuestLogModalCb2::MailboxLoading)
        } else {
            None
        }
    }

    #[inline]
    fn active_post_quest_log_early_cb2(&self) -> Option<PostQuestLogModalCb2> {
        if self.teachy_tv.is_some() {
            Some(PostQuestLogModalCb2::TeachyTv)
        } else if self.pokedex_callback_owned() {
            Some(PostQuestLogModalCb2::Pokedex)
        } else if self.slot_machine_callback_owned() {
            Some(PostQuestLogModalCb2::SlotMachine)
        } else if self.trainer_card_callback_owned() {
            Some(PostQuestLogModalCb2::TrainerCard)
        } else {
            None
        }
    }

    #[inline]
    fn active_post_quest_log_ending_cb2(&self) -> Option<PostQuestLogModalCb2> {
        if self
            .hall_of_fame_pc
            .as_ref()
            .is_some_and(|pc| pc.owner() != crate::hall_of_fame_pc::Owner::FieldPrefix)
        {
            Some(PostQuestLogModalCb2::HallOfFamePc)
        } else if self.hall_of_fame_screen.is_some() {
            Some(PostQuestLogModalCb2::HallOfFameScreen)
        } else if self.authored_credits.is_some() {
            Some(PostQuestLogModalCb2::AuthoredCredits)
        } else if self.credits.is_some() {
            Some(PostQuestLogModalCb2::Credits)
        } else {
            None
        }
    }

    /// Query the currently active post-Quest-Log modal `CB2` owner, if any.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn active_post_quest_log_cb2(&self) -> Option<PostQuestLogModalCb2> {
        self.active_post_quest_log_early_cb2()
            .or_else(|| self.active_post_quest_log_ending_cb2())
    }

    /// Dispatch pre-Quest-Log modal `CB2` owner if one owns the frame.
    #[inline(never)]
    pub(super) fn dispatch_pre_quest_log_cb2(&mut self, input: &InputState) -> bool {
        let Some(owner) = self.active_pre_quest_log_cb2() else {
            return false;
        };
        match owner {
            PreQuestLogModalCb2::CaughtNaming => {
                self.begin_modal_sound_frame();
                self.tick_caught_naming(input);
                self.finish_naming_callback_frame();
            }
            PreQuestLogModalCb2::FieldNaming => {
                self.begin_modal_sound_frame();
                self.tick_field_naming(input);
                self.finish_naming_callback_frame();
            }
            PreQuestLogModalCb2::PcNaming => {
                self.begin_modal_sound_frame();
                self.tick_pc_naming_owner(input);
                self.finish_naming_callback_frame();
            }
            PreQuestLogModalCb2::Diploma => {
                self.begin_modal_sound_frame();
                self.tick_diploma_owner();
                self.finish_diploma_callback_frame();
            }
            PreQuestLogModalCb2::TradeEntry => {
                self.tick_trade_entry();
            }
            PreQuestLogModalCb2::TradeReturn => {
                self.tick_trade_return();
            }
            PreQuestLogModalCb2::LinkScreen => {
                self.begin_modal_sound_frame();
                self.tick_link_screen(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::EggHatch => {
                self.begin_modal_sound_frame();
                self.tick_egg_hatch_owner(input);
                self.finish_naming_callback_frame();
            }
            PreQuestLogModalCb2::ShopScene => {
                self.begin_modal_sound_frame();
                self.tick_shop_scene(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::FlyMap => {
                self.begin_modal_sound_frame();
                self.tick_fly();
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::FlashMenu => {
                self.begin_modal_sound_frame();
                self.tick_flash_menu();
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::NativeMailView => {
                self.begin_modal_sound_frame();
                self.tick_native_mail_read(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::EasyChat => {
                self.begin_modal_sound_frame();
                self.tick_easy_chat_owner(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::PartyChoose => {
                self.begin_modal_sound_frame();
                self.tick_native_party_choose(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::FieldTutor => {
                self.begin_modal_sound_frame();
                self.tick_native_field_tutor(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::MoveDeleter => {
                self.begin_modal_sound_frame();
                self.tick_move_deleter(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::MoveRelearner => {
                self.begin_modal_sound_frame();
                self.tick_move_relearner(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::FameChecker => {
                self.begin_modal_sound_frame();
                self.tick_native_fame_checker(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::PartyBag => {
                self.begin_modal_sound_frame();
                self.tick_native_party_bag(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::PartyItemGive => {
                self.begin_modal_sound_frame();
                self.tick_native_party_item_give(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::PartyMailTake => {
                self.begin_modal_sound_frame();
                self.tick_native_party_mail_take(input);
                self.finish_modal_clock_and_sound();
            }
            PreQuestLogModalCb2::MailboxLoading => {
                self.begin_modal_sound_frame();
                self.tick_native_mailbox(input);
                self.finish_modal_clock_and_sound();
            }
        }
        true
    }

    fn settle_hall_of_fame_pc_handoff(&mut self) {
        if let Some(choice) = self.hall_of_fame_pc_resume_choice.take() {
            if !self.help_outer_sound_frame_started {
                self.sfx.begin_frame();
            }
            self.help_outer_sound_frame_started = true;
            if self.field_pc.owns(pc_field::Service::HallOfFame) {
                self.pc_menu = None;
                self.finish_script_pc_service(pc_field::Service::HallOfFame);
            } else if let Some(mut pc) = self.pc_menu.take() {
                self.help.restore_context();
                pc.hof_return_wait = false;
                let logoff =
                    choice == u16::MAX || usize::from(choice) + 1 == pc_selector_rows(self).len();
                if logoff {
                    self.sfx.play(firered_data::sfx::SE_PC_OFF);
                    self.vars.set("VAR_0x8004", 0);
                    self.animate_pc_turn_off();
                    self.set_help_context_for_map();
                } else {
                    match choice {
                        0 => {
                            self.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                            pc.msgs.push(if self.has_flag("FLAG_SYS_NOT_SOMEONES_PC") {
                                "Accessed BILL's PC.".into()
                            } else {
                                "Accessed Someone's PC.".into()
                            });
                            pc.msgs.push("POKéMON Storage System opened.".into());
                            pc.msg_after = PcAfter::StorageMenu;
                        }
                        1 => {
                            self.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                            pc.msgs.push(format!("Accessed {}'s PC.", self.player_name));
                            pc.msg_after = PcAfter::PlayerPc;
                        }
                        3 if self.has_flag("FLAG_SYS_GAME_CLEAR") => {
                            self.hall_of_fame_pc_pending = true;
                        }
                        _ => {}
                    }
                    self.pc_menu = Some(pc);
                }
            }
        }
        if self.hall_of_fame_pc_pending {
            if !self.help_outer_sound_frame_started {
                self.sfx.begin_frame();
            }
            self.help_outer_sound_frame_started = true;
            self.hall_of_fame_pc_pending = false;
            self.sfx.play(firered_data::sfx::SE_PC_LOGIN);
            self.begin_hall_of_fame_pc();
        }
    }

    fn execute_post_quest_log_cb2(
        &mut self,
        owner: PostQuestLogModalCb2,
        input: &InputState,
    ) {
        self.begin_modal_sound_frame();
        match owner {
            PostQuestLogModalCb2::TeachyTv => self.tick_teachy_tv(input),
            PostQuestLogModalCb2::Pokedex => self.tick_pokedex_owner(input),
            PostQuestLogModalCb2::SlotMachine => self.tick_slot_machine_owner(input),
            PostQuestLogModalCb2::TrainerCard => self.tick_trainer_card_owner(input),
            PostQuestLogModalCb2::HallOfFamePc => self.tick_hall_of_fame_pc_owner(input),
            PostQuestLogModalCb2::HallOfFameScreen => self.tick_hall_of_fame_screen(input),
            PostQuestLogModalCb2::AuthoredCredits => {
                if let Some(credits) = self.authored_credits.as_mut() {
                    if let Some(timeline) = &credits.timeline {
                        timeline.play_cues(&mut self.sfx);
                    }
                    if !credits.update(input) {
                        self.authored_credits = None;
                        self.clear_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP");
                        self.soft_reset_requested = true;
                    }
                }
            }
            PostQuestLogModalCb2::Credits => {
                if let Some(credits) = self.credits.as_mut() {
                    let active = credits.tick(input);
                    for species in credits.take_cries() {
                        let name = match species {
                            6 => "CHARIZARD",
                            3 => "VENUSAUR",
                            9 => "BLASTOISE",
                            25 => "PIKACHU",
                            _ => unreachable!("credits species from original scene table"),
                        };
                        self.sfx.cry_no_ducking_rs(name, 0);
                    }
                    if !active {
                        self.credits = None;
                        self.clear_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP");
                        self.soft_reset_requested = true;
                    }
                }
            }
        }
        self.finish_modal_clock_and_sound();
    }

    /// Dispatch post-Quest-Log modal `CB2` owner (including Hall of Fame PC selector handoff).
    #[inline(never)]
    pub(super) fn dispatch_post_quest_log_cb2(&mut self, input: &InputState) -> bool {
        if let Some(owner) = self.active_post_quest_log_early_cb2() {
            self.execute_post_quest_log_cb2(owner, input);
            return true;
        }
        self.settle_hall_of_fame_pc_handoff();
        if let Some(owner) = self.active_post_quest_log_ending_cb2() {
            self.execute_post_quest_log_cb2(owner, input);
            return true;
        }
        false
    }

    /// Unified query for active field-to-modal or modal-to-field BG/OBJ palette fade coefficients.
    pub(super) fn active_field_transition_coeffs(&self) -> Option<(u8, u8)> {
        self.fly_field_coeffs()
            .or_else(|| self.flash_move_field_coeffs())
            .or_else(|| self.fame_checker_field_coeffs())
            .or_else(|| self.native_mailbox_field_coeffs())
            .or_else(|| self.teachy_field_coeffs())
            .or_else(|| self.pokedex_field_coeffs())
            .or_else(|| self.slot_machine_field_coeffs())
            .or_else(|| self.trainer_card_field_coeffs())
            .or_else(|| self.trade_entry_field_coeffs())
            .or_else(|| {
                self.hall_of_fame_pc
                    .as_ref()
                    .filter(|pc| pc.owner() == crate::hall_of_fame_pc::Owner::FieldPrefix)
                    .map(|pc| pc.field_fade_coeffs())
            })
            .or_else(|| {
                self.hall_of_fame_pc_return
                    .as_ref()
                    .and_then(|(_, fade)| fade.as_ref())
                    .map(|fade| (fade.bg_coeff(), fade.obj_coeff()))
            })
    }

    /// Execute the `VBlankIntr` hardware publication phase (`DMA`, `OAM`, `PLTT`, and battle VBlank RNG).
    pub(super) fn dispatch_vblank_hardware_transfers(&mut self) {
        self.native_field_tasks.vblank_bg_dma_lines =
            std::mem::take(&mut self.native_field_tasks.next_vblank_bg_dma_lines);
        // HELP saves/nulls VBlankCB until state8 restoration, while Fame Checker's
        // global DMA/register tail continues even across a nulled callback.
        self.native_fame_checker_vblank();
        if self.help.video_state != 0 {
            return;
        }
        self.publish_field_and_menu_vblank();
        self.publish_battle_vblank();
        self.trainer_card_vblank();
        self.slot_machine_vblank();
        if let Some(flash) = &mut self.photo_flash {
            flash.vblank();
        }
    }

    fn publish_field_and_menu_vblank(&mut self) {
        self.flash_screen.vblank();
        self.flash_move_vblank();
        self.fly_vblank();
        self.native_mail_vblank();
        self.native_mailbox_vblank();
        self.native_party_mail_take_vblank();
        self.native_party_item_give_vblank();
        if !self.native_fame_checker_owns_video() {
            self.native_party_bag_vblank();
        }
        self.shop_inventory_vblank();
        self.native_field_tutor_vblank();
        self.native_party_choose_vblank();
        self.move_relearner_vblank();
        self.move_deleter_vblank();
        self.field_naming_vblank();
        self.egg_hatch_vblank();
        self.trade_return_vblank();
        self.native_field_message_vblank();
        self.field_pictures.vblank();
        if let Some(popup) = &mut self.native_field_tasks.map_name_popup {
            popup.vblank();
        }
        self.daycare_level_menu.vblank();
        self.game_corner_window.vblank();
        if let Some(text) = &mut self.whiteout_text {
            text.vblank();
        }
        // The last restored-field callback can retire its Tutor/Menu owner while its
        // final queued tile bytes still belong to the next field VBlank.
        if self.native_field_tutor.is_none()
            && !self.native_party_choose_owns_callback()
            && !self.move_relearner_owns_callback()
            && self.native_move_deleter.is_none()
            && self.field_naming.is_none()
        {
            self.publish_return_field_tileset_copies();
        }
        if let Some(write) = &mut self.easy_chat {
            write.screen.vblank();
        }
        self.field_easy_chat_vblank();
        self.diploma_vblank();
        self.teachy_tv_vblank();
        self.quest_log_playback_vblank();
        self.pokedex_vblank();
    }

    fn publish_battle_vblank(&mut self) {
        let battle_vblank_allowed = self.native_learning_battle_vblank_allowed()
            && self.caught_naming.is_none()
            && self.trainer_intro.is_none()
            && !self.trainer_party_ot_pending
            && !self
                .battle_exit_fade
                .as_ref()
                .is_some_and(|exit| exit.ready_to_return);
        // VBlankCB_Battle first calls Random (BPRE 080116F6) in addition
        // to VBlankIntr's shared call (08000788).
        if let Some(battle) = &mut self.battle {
            battle.single_party_vblank();
            if battle_vblank_allowed && battle.single_party_battle_vblank() {
                if battle.battle_vblank_rng_active() {
                    self.rng.next(0x1_0000);
                }
                battle.native_sendout_vblank();
            } else {
                battle.native_reshow_global_dma();
            }
            battle.dex_registration_vblank();
        }
        if battle_vblank_allowed {
            if let Some(prompt) = &mut self.native_battle_learn {
                prompt.vblank();
            }
            if let Some(battle) = &mut self.double_battle {
                battle.native_opening_vblank();
                battle.native_replacement_vblank();
                if battle.battle_vblank_rng_active() {
                    self.rng.next(0x1_0000);
                }
            }
        } else if let Some(battle) = &mut self.double_battle {
            battle.learning_reshow_global_dma();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_overworld_has_no_modal_cb2_owner() {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        assert_eq!(game.active_pre_quest_log_cb2(), None);
        assert_eq!(game.active_post_quest_log_cb2(), None);
        assert_eq!(game.active_field_transition_coeffs(), None);

        game.open_diploma();
        assert_eq!(
            game.active_pre_quest_log_cb2(),
            Some(PreQuestLogModalCb2::Diploma)
        );
    }
}
