use super::*;

impl FireRedGame {
    /// The save dialog's first answer (`SaveDialogCB_AskSaveHandleInput`,
    /// src/start_menu.c:726-743): YES moves on to the overwrite question when a
    /// valid slot exists or this game has already attempted a save. A new game
    /// replacing an older adventure uses the warning and defaults to NO.
    pub(super) fn save_confirm_answer(&mut self, yes: bool) {
        if !yes {
            self.save_dialog = None;
            return;
        }
        self.save_after_confirmation(self.save_slot_requires_overwrite());
    }

    fn save_slot_requires_overwrite(&self) -> bool {
        #[cfg(target_os = "none")]
        {
            return self.save_slot.exists();
        }
        #[cfg(not(target_os = "none"))]
        match self.save_slot.read_state() {
            None => false,
            Some(Ok(_)) => true,
            // Unreadable storage is not proof of an empty/invalid slot.
            Some(Err(_)) => true,
        }
    }

    /// The two field/menu callers share the original AskSaveHandleInput
    /// predicate; EMPTY/INVALID bypass overwrite only for a new adventure.
    pub(super) fn save_after_confirmation(&mut self, slot_requires_overwrite: bool) {
        if slot_requires_overwrite || !self.different_save_file {
            if let Some(d) = self.save_dialog.as_mut() {
                d.stage = SaveStage::Overwrite;
                d.timer = 0;
                self.pending_choice = Some(if d.script_result {
                    ChoiceAction::SaveFieldOverwrite
                } else {
                    ChoiceAction::SaveOverwrite
                });
            }
            let mut dialogue = Dialogue::with_choice(if self.different_save_file {
                "WARNING!\\pThere is a different game file that\\nis already saved.\\pIf you save now, the other file's\\nadventure, including items and\\lPOKéMON, will be entirely lost.\\pAre you sure you want to save now\\nand overwrite the other save file?"
            } else {
                "There is already a saved file.\\nIs it okay to overwrite it?"
            }, &["YES", "NO"]);
            if self.different_save_file { dialogue.cursor = 1; }
            self.native_enable_text_speedup();
            self.dialogue = Some(dialogue);
        } else {
            self.save_write();
        }
    }

    /// `SaveDialogCB_AskOverwriteOrReplacePreviousFileHandleInput` (:767).
    pub(super) fn save_overwrite_answer(&mut self, yes: bool) {
        if !yes {
            self.save_dialog = None;
            return;
        }
        self.save_write();
    }

    /// The scripted pair (`special Field_AskSaveTheGame`): the same two
    /// questions, but the answer is the one `task50_save_game`
    /// (src/start_menu.c:651-669) leaves in `gSpecialVar_Result` — TRUE when
    /// saving succeeds, FALSE on error or when the player backs out of either ask
    /// (`SaveDialogCB_Ask{Save,OverwriteOrReplacePreviousFile}HandleInput`
    /// answer both refusals with `SAVECB_RETURN_CANCEL`, :729-744 / :767-786).
    /// The box that follows each answer (the overwrite ask, "SAVING…", the
    /// result line) keeps the waiting script parked: the run's
    /// `ScriptWait::Box` is only released once the dialog takes the box down.
    pub(super) fn save_field_ask_answer(&mut self, yes: bool) {
        if !yes {
            self.vars.set("VAR_RESULT", 0);
            self.save_dialog = None;
            return;
        }
        self.save_after_confirmation(self.save_slot_requires_overwrite());
    }

    pub(super) fn save_field_overwrite_answer(&mut self, yes: bool) {
        if !yes {
            self.vars.set("VAR_RESULT", 0);
            self.save_dialog = None;
            return;
        }
        self.save_write();
    }

    /// PrintSavingDontTurnOffPower registers DoSave as the next callback;
    /// RunSaveDialogCB does not invoke it until the printer finishes.
    pub(super) fn save_write(&mut self) {
        if self.map.name().starts_with("Johto_") {
            self.save_dialog = None;
            self.dialogue = Some(Dialogue::new("Map trial progress is temporary."));
            return;
        }
        // SaveQuestLogData cuts the live recording before sorting Sav1.
        self.cut_quest_log_recording();
        self.quest_log.sort_for_save();
        if let Some(d) = self.save_dialog.as_mut() {
            d.stage = SaveStage::Saving;
            d.timer = 0;
            d.failed = false;
        }
        self.native_enable_text_speedup();
        self.dialogue = Some(Dialogue::new("SAVING…\\nDON'T TURN OFF THE POWER."));
    }

    /// start_menu.c RunSaveDialogCB / DoSave / PrintSaveResult / ReturnSuccess
    /// and ReturnError. The task owns its terminal message: ordinary field
    /// page-close input must not remove it while writing or playing the SE.
    pub(super) fn tick_save_dialog(&mut self, input: &InputState) {
        if self.tick_touch_save() {return;}
        let Some(stage) = self.save_dialog.as_ref().map(|d| d.stage) else {
            return;
        };
        if matches!(stage, SaveStage::Saving | SaveStage::ResultPrinting) {
            if let Some(d) = self.dialogue.as_mut() {
                if !d.printer_done() {
                    if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                        d.advance();
                    } else if d.tick_box() {
                        d.tick(text_speed_per_char(self.text_speed) as usize);
                    }
                    return;
                }
            }
        }
        match stage {
            // Saving's followup is DoSave itself, not an additional delay.
            SaveStage::Saving => {
                self.save_player_party_to_bank();
                self.game_stats.increment("GAME_STAT_SAVED_GAME");
                #[cfg(target_os = "none")]
                let suspended_map_view = {
                    let pos = self.saved_player_position();
                    let view = Box::new(self.snapshot_map_view_at(pos));
                    self.registry.prune_except(&[]);
                    self.dialogue = None;
                    self.native_free_field_message_windows();
                    if self.map.can_suspend_during_battle() {
                        self.map.suspend_for_battle();
                    }
                    view
                };
                let mut state = self.to_save_boxed();
                #[cfg(target_os = "none")]
                {
                    state.map_view = Some(*suspended_map_view);
                }
                let failed = self.save_slot.write_regular_state(&state, self.different_save_file).is_err();
                drop(state);
                #[cfg(target_os = "none")]
                self.restore_suspended_battle_map();
                self.different_save_file = false;
                let d = self.save_dialog.as_mut().unwrap();
                d.failed = failed;
                d.stage = SaveStage::PrintResult;
            }
            SaveStage::PrintResult => {
                self.native_enable_text_speedup();
                let d = self.save_dialog.as_mut().unwrap();
                d.stage = SaveStage::ResultPrinting;
                d.timer = 60;
                self.dialogue = Some(Dialogue::new(&if d.failed {
                    "Save error.\\pPlease exchange the\\nbackup memory.".to_string()
                } else {
                    format!("{} saved the game.", self.player_name)
                }));
            }
            SaveStage::ResultPrinting => {
                let d = self.save_dialog.as_mut().unwrap();
                self.sfx.play(if d.failed { firered_data::sfx::SE_BOO } else { firered_data::sfx::SE_SAVE });
                d.stage = SaveStage::Result;
            }
            SaveStage::Failure => {},
            SaveStage::Result => {
                let d = self.save_dialog.as_mut().unwrap();
                let held = input.is_held(GbButton::A);
                let close = if d.failed {
                    // Error does not gate its delay on IsSEPlaying.
                    if d.timer == 0 { held } else { d.timer -= 1; false }
                } else if self.sfx.se_busy_until().is_some() {
                    false
                } else {
                    d.timer = d.timer.saturating_sub(1);
                    if held { self.sfx.play(firered_data::sfx::SE_SELECT); }
                    held || d.timer == 0
                };
                if close {
                    if d.script_result {
                        self.vars.set("VAR_RESULT", u16::from(!d.failed));
                    }
                    self.save_dialog = None;
                    self.dialogue = None;
                }
            }
            _ => {}
        }
    }


}

/// `Task_SaveDialog`'s own state (src/start_menu.c:600-840): the stats window
/// (`sSaveStatsWindowTemplate`, :174: bg 0, tile (1, 1), 14x9, palette 13) is
/// stays drawn until the save task returns success, error, or cancellation.
pub(crate) struct SaveDialog {
    pub(super) stage: SaveStage,
    /// Field_AskSaveTheGame returns its answer when the task terminates.
    pub(super) script_result: bool,
    /// Remaining result-delay frames (`sSaveDialogDelay`). Printing and the
    /// success sound do not spend this counter.
    pub(super) timer: u32,
    /// The write behind the "SAVING…" box failed
    /// (`gSaveAttemptStatus != SAVE_STATUS_OK`): the error dialog's own text
    /// and SE_BOO come out instead of the success line.
    pub(super) failed: bool,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum SaveStage {
    /// "Would you like to save the game?"
    Ask,
    /// "There is already a saved file. Is it okay to overwrite it?"
    Overwrite,
    /// "SAVING… DON'T TURN OFF THE POWER." while the write runs.
    Saving,
    /// Print the result on the callback after the write.
    PrintResult,
    /// Wait for the result printer before playing SE_SAVE / SE_BOO.
    ResultPrinting,
    /// Result delay: success waits for SE, error requires A after 60 frames.
    Result,
    /// Shared save card holds the failure until retry or cancel.
    Failure,
}
