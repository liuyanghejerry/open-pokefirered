//! Semantic UI contract. The host submits an action ID with the displayed
//! revision; stale gestures cannot confirm a newly displayed question.
use super::*;
use serde_json::{json, Value};

pub(super) struct TouchUiState {
    pub enabled: bool,
    key: String,
    revision: u32,
    summary: Option<Value>,
    rendered: Option<crate::save_card::Layout>,
    press: Option<Press>,
    pointers: std::collections::HashSet<u64>,
    keyboard: bool,
    rendered_dialogue: Option<DialoguePointer>,
    dialogue_a: Option<DialoguePointer>,
    frame_dialogue_a: Option<DialoguePointer>,
    naming_press: Option<NamingPress>,
    naming_b: bool,
}

struct NamingPress {
    id: u64,
    x: f32,
    y: f32,
    cancelled: bool,
}

#[cfg(all(test,feature="click-navigation"))]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Slot(std::path::PathBuf);
    impl Drop for Slot {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }
    fn setup() -> (FireRedGame, Slot) {
        let dir = std::env::temp_dir().join(format!(
            "firered-touch-save-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        crate::storage::set_save_directory(&dir).unwrap();
        let mut g = FireRedGame::new("PalletTown_PlayersHouse_1F").unwrap();
        g.enter_map("PalletTown_PlayersHouse_1F", 4, 4);
        g.player_name = "NEW".into();
        g.different_save_file = true; // First SAVE after NewGameInitData.
        g.enable_touch_ui(true);
        g.save_dialog = Some(SaveDialog {
            stage: SaveStage::Ask,
            script_result:false,
            timer: 0,
            failed: false,
        });
        g.pending_choice = Some(ChoiceAction::SaveConfirm);
        g.dialogue = Some(Dialogue::with_choice(
            "Would you like to save the game?",
            &["YES", "NO"],
        ));
        (g, Slot(dir))
    }
    fn revision(g: &mut FireRedGame) -> u32 {
        g.touch_ui_snapshot()["revision"].as_u64().unwrap() as u32
    }

    #[test]
    fn touch_save_confirmations_default_to_cancel() {
        let (mut g, _slot) = setup();
        assert_eq!(g.touch_ui_snapshot()["focus"], 0);
        let mut confirm = InputState::new();
        confirm.press(GbButton::A);
        g.touch_save_keys(&confirm);
        assert!(g.save_dialog.is_none());
        assert!(crate::storage::read_save().is_none());

        let (mut g, _slot) = setup();
        let old = g.to_save().to_json();
        crate::storage::write_save(&old).unwrap();
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        assert_eq!(g.touch_ui_snapshot()["phase"], "overwrite");
        assert_eq!(g.touch_ui_snapshot()["focus"], 0);
        g.touch_save_keys(&confirm);
        assert!(g.save_dialog.is_none());
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), old);
    }

    #[test]
    fn touch_save_writes_once_then_dismisses_without_confirmation() {
        let (mut g, slot) = setup();
        let idle = InputState::new();
        if let Ok(path) = std::env::var("FIRERED_TOUCH_FIXTURE") {
            std::fs::write(path, g.to_save().to_json()).unwrap();
        }
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        assert!(!g.touch_ui_action(r, "save"));
        assert_eq!(g.touch_ui_snapshot()["phase"], "writing");
        assert!(!slot.0.join("save.json").exists());
        assert!(!g.click_to_move(120.0, 80.0));
        g.tick_save_dialog(&idle);
        assert_eq!(g.touch_ui_snapshot()["phase"], "writing");
        g.tick_save_dialog(&idle);
        assert_eq!(g.touch_ui_snapshot()["phase"], "success");
        let raw = crate::storage::read_save().unwrap().unwrap();
        assert_eq!(SaveState::from_json(&raw).unwrap().player_name, "NEW");
        for _ in 0..75 {
            g.tick_save_dialog(&idle);
        }
        assert!(g.touch_ui_snapshot().is_null());
        assert!(g.dialogue.is_none());
    }

    #[test]
    fn touch_save_in_a_private_session_ignores_the_platform_slot() {
        let (mut g, _slot) = setup();
        let mut player = g.to_save();
        player.player_name = "ORIGINAL".into();
        let original = player.to_json();
        crate::storage::write_save(&original).unwrap();
        g.save_slot = crate::storage::SaveSlot::Memory(None);
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        assert_eq!(g.touch_ui_snapshot()["phase"], "writing");
        let idle = InputState::new();
        g.tick_save_dialog(&idle);
        g.tick_save_dialog(&idle);
        let saved = SaveState::from_json(&g.save_slot.read().unwrap().unwrap()).unwrap();
        assert_eq!(saved.player_name, "NEW");
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), original);
    }

    #[test]
    fn touch_save_overwrite_displays_old_progress_and_rejects_old_gesture() {
        let (mut g, _slot) = setup();
        let mut old = g.to_save();
        old.player_name = "OLD".into();
        old.play_frames = 180 * 60;
        let raw = old.to_json();
        crate::storage::write_save(&raw).unwrap();
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        let model = g.touch_ui_snapshot();
        assert_eq!(model["phase"], "overwrite");
        assert_eq!(model["summary"]["player"], "OLD");
        assert_eq!(model["summary"]["time"], "0:03");
        assert!(!g.touch_ui_action(r, "overwrite"));
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), raw);
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "cancel"));
        assert!(g.touch_ui_snapshot().is_null());
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), raw);
    }

    #[test]
    fn touch_save_failure_preserves_old_slot_and_allows_retry() {
        let (mut g, slot) = setup();
        let idle = InputState::new();
        let mut old = g.to_save();
        old.player_name = "OLD".into();
        let old_raw = old.to_json();
        crate::storage::write_save(&old_raw).unwrap();
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "overwrite"));
        std::fs::create_dir(slot.0.join("save.json.tmp")).unwrap();
        g.tick_save_dialog(&idle);
        g.tick_save_dialog(&idle);
        assert_eq!(g.touch_ui_snapshot()["phase"], "failure");
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), old_raw);
        let r = revision(&mut g);
        std::fs::remove_dir(slot.0.join("save.json.tmp")).unwrap();
        assert!(g.touch_ui_action(r, "retry"));
        g.tick_save_dialog(&idle);
        g.tick_save_dialog(&idle);
        assert_eq!(g.touch_ui_snapshot()["phase"], "success");
        assert!(crate::storage::read_save().is_some());
    }

    fn frame(g: &mut FireRedGame) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        g.draw(&mut fb);
        fb
    }

    fn dialogue_game(text: &str) -> (FireRedGame, Slot) {
        let (mut g, slot) = setup();
        g.save_dialog = None;
        g.pending_choice = None;
        g.dialogue = Some(Dialogue::new(text));
        g.text_speed = 0;
        for _ in 0..8 {
            g.update(&InputState::new());
        }
        frame(&mut g);
        assert!(g.dialogue_pointer_key().is_some());
        (g, slot)
    }

    #[test]
    fn dialogue_pointer_anywhere_reveals_then_closes_without_walking() {
        let text = "This is an ordinary story dialogue.";
        let (mut tap, _slot) = dialogue_game(text);
        let (mut keyboard, _other_slot) = dialogue_game(text);
        let tile = tap.actor.tile();
        let before = tap.dialogue.as_ref().unwrap().revealed;
        tap.pointer_down(1, 3.0, 3.0); // well outside the bottom text window
        assert_eq!(tap.dialogue.as_ref().unwrap().revealed, before);
        assert!(tap.pointer_up(1, 3.0, 3.0));
        tap.update(&InputState::new());
        let mut a = InputState::new();
        a.press(GbButton::A);
        keyboard.update(&a);
        assert_eq!(
            tap.dialogue.as_ref().unwrap().revealed,
            keyboard.dialogue.as_ref().unwrap().revealed
        );
        assert!(tap.dialogue.as_ref().unwrap().finished_page());
        assert_eq!(tap.actor.tile(), tile);
        assert!(tap.navigation.target.is_none());
        for _ in 0..10 {
            tap.update(&InputState::new());
        }
        assert!(tap.dialogue.is_some(), "the tap is not held A");
        frame(&mut tap);
        tap.pointer_down(2, 238.0, 158.0);
        assert!(tap.pointer_up(2, 238.0, 158.0));
        tap.update(&InputState::new());
        assert!(tap.dialogue.is_none());
        assert_eq!(tap.actor.tile(), tile);
        assert!(tap.navigation.target.is_none());
    }

    #[test]
    fn dialogue_pointer_one_tick_does_not_spill_into_next_page_or_choice() {
        let (mut g, _slot) = dialogue_game("First page.\\pSecond page.");
        for id in [1, 2] {
            g.pointer_down(id, 120.0, 40.0);
            assert!(g.pointer_up(id, 120.0, 40.0));
        }
        g.update(&InputState::new());
        assert_eq!(g.dialogue.as_ref().unwrap().page, 0);
        assert!(!g.dialogue.as_ref().unwrap().turn_pending);
        frame(&mut g);
        g.pointer_down(3, 120.0, 40.0);
        assert!(g.pointer_up(3, 120.0, 40.0));
        // A script replaced the box before the next input tick. Even identical
        // text must not carry that old gesture into its new YES/NO question.
        g.dialogue = Some(Dialogue::with_choice("First page.", &["YES", "NO"]));
        g.pending_choice = Some(ChoiceAction::SaveConfirm);
        g.update(&InputState::new());
        assert!(matches!(g.pending_choice, Some(ChoiceAction::SaveConfirm)));
        frame(&mut g);
        g.pointer_down(4, 120.0, 40.0);
        assert!(!g.pointer_up(4, 120.0, 40.0));
        assert!(g.navigation.target.is_none());
    }

    #[test]
    fn dialogue_pointer_rejects_drags_multitouch_and_changed_boxes() {
        let (mut g, _slot) = dialogue_game("This text should remain on screen.");
        g.pointer_down(1, 100.0, 50.0);
        g.pointer_move(1, 110.0, 50.0);
        assert!(!g.pointer_up(1, 100.0, 50.0));
        g.pointer_down(2, 100.0, 50.0);
        g.pointer_down(3, 100.0, 50.0);
        assert!(!g.pointer_up(3, 100.0, 50.0));
        assert!(!g.pointer_up(2, 100.0, 50.0));
        g.pointer_down(4, 100.0, 50.0);
        g.dialogue = Some(Dialogue::new("This text should remain on screen."));
        assert!(!g.pointer_up(4, 100.0, 50.0));
        assert!(g.touch_ui.dialogue_a.is_none());
        assert!(g.navigation.target.is_none());
    }

    #[test]
    fn dialogue_pointer_is_spent_when_script_opens_a_question_in_same_tick() {
        let (mut g, _slot) = dialogue_game("Press to continue.");
        g.dialogue.as_mut().unwrap().advance();
        g.script_run = Some(ScriptRun {
            ram: Default::default(), engine:ScriptEngine::Legacy,text_pointer:None,
            label: "TwoIsland_JoyfulGameCorner_EventScript_LostellesDaddy".into(),
            owner: None,
            frames: vec![("EventScript_AskSaveGame".into(), 0)],
            last_trainer: None,
            wait: ScriptWait::Button,
            delay: 0,
        });
        frame(&mut g);
        g.pointer_down(1, 120.0, 40.0);
        assert!(g.pointer_up(1, 120.0, 40.0));
        g.update(&InputState::new());
        assert!(matches!(
            g.save_dialog.as_ref().map(|d| d.stage),
            Some(SaveStage::Ask)
        ));
        assert_eq!(
            g.dialogue.as_ref().unwrap().revealed,
            0,
            "the old gesture must not reveal or answer the new question"
        );
        assert!(crate::storage::read_save().is_none());
    }

    fn nurse_question() -> (FireRedGame, Slot) {
        let (mut g, slot) = setup();
        g.save_dialog = None;
        g.pending_choice = None;
        g.enter_map("ViridianCity_PokemonCenter_1F", 7, 4);
        let mut mon = firered_data::pokedex::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        mon.hp = 1;
        mon.status = Some(firered_data::StatusCondition::Sleep(4));
        mon.moves[0].1 = 0;
        g.party = vec![mon];
        g.last_talked_object = Some("LOCALID_VIRIDIAN_NURSE".into());
        let root = "ViridianCity_PokemonCenter_1F_EventScript_Nurse";
        let script = firered_data::object_scripts::get(root).unwrap();
        let (label, stmts) = script
            .stmts
            .iter()
            .find(|(_, stmts)| stmts.iter().any(|s| s.cmd == "multichoice"))
            .unwrap();
        let at = stmts.iter().position(|s| s.cmd == "multichoice").unwrap();
        g.script_run = Some(ScriptRun {
            ram: Default::default(), engine:ScriptEngine::Legacy,text_pointer:None,
            label: root.into(),
            owner: g.npcs.iter().position(|n| n.script == root),
            frames: vec![(label.to_string(), at)],
            last_trainer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        g.tick_script_run_budget(1);
        frame(&mut g);
        assert_eq!(g.touch_ui_snapshot()["kind"], "nurse_heal");
        (g, slot)
    }

    #[test]
    fn touch_nurse_cancel_default_and_keyboard_directions_preserve_party() {
        let (mut g, _slot) = nurse_question();
        assert_eq!(g.touch_ui_snapshot()["focus"], 0);
        let mut right = InputState::new();
        right.press(GbButton::Right);
        g.update(&right);
        assert_eq!(g.touch_ui_snapshot()["focus"], 1);
        let mut left = InputState::new();
        left.press(GbButton::Left);
        g.update(&left);
        assert_eq!(g.touch_ui_snapshot()["focus"], 0);
        let mut a = InputState::new();
        a.press(GbButton::A);
        g.update(&a);
        assert!(g.multichoice.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"), 1);
        assert_eq!(g.party[0].hp, 1);
        assert!(g.party[0].status.is_some());
        assert_eq!(g.party[0].moves[0].1, 0);
    }

    #[test]
    fn touch_nurse_heal_runs_original_animation_and_restores_party() {
        let (mut g, _slot) = nurse_question();
        if let Ok(path) = std::env::var("FIRERED_NURSE_FIXTURE") {
            std::fs::write(path, g.to_save().to_json()).unwrap();
        }
        g.pointer_down(1, 171.0, 100.0);
        assert!(g.pointer_up(1, 171.0, 100.0));
        assert_eq!(g.party[0].hp, 1, "the pointer does not directly heal");
        let mut animation = false;
        for _ in 0..1200 {
            if g.dialogue_pointer_key().is_some() {
                frame(&mut g);
                g.pointer_down(1, 5.0, 5.0);
                g.pointer_up(1, 5.0, 5.0);
            }
            g.update(&InputState::new());
            animation |= g.poke_heal.is_some();
            if g.party[0].hp == g.party[0].max_hp {
                break;
            }
        }
        assert!(animation, "the original nurse animation ran");
        assert_eq!(g.party[0].hp, g.party[0].max_hp);
        assert!(g.party[0].status.is_none());
        assert_eq!(
            g.party[0].moves[0].1,
            g.pokedex.move_("SCRATCH").unwrap().pp
        );
        assert_eq!(g.game_stats.get("GAME_STAT_USED_POKECENTER"), 1);
    }

    #[test]
    fn touch_nurse_rejects_drag_and_stale_gestures() {
        let (mut g, _slot) = nurse_question();
        g.pointer_down(1, 171.0, 100.0);
        g.pointer_move(1, 171.0, 76.0);
        assert!(!g.pointer_up(1, 171.0, 100.0));
        g.pointer_down(2, 171.0, 100.0);
        g.multichoice.as_mut().unwrap().nurse_heal_id = Some(next_ui_pointer_id());
        frame(&mut g);
        assert!(!g.pointer_up(2, 171.0, 100.0));
        g.pointer_down(3, 40.0, 100.0);
        assert!(g.pointer_up(3, 40.0, 100.0));
        g.update(&InputState::new());
        assert!(g.multichoice.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"), 1);
        assert_eq!(g.party[0].hp, 1);
    }

    #[test]
    fn touch_nurse_question_text_and_frame_stay_put_when_options_appear() {
        let (mut g, _slot) = nurse_question();
        let menu = g.multichoice.take();
        let mut dialogue = Dialogue::new("Would you like me to heal your\\nPOKéMON back to perfect health?");
        for _ in 0..8 {
            dialogue.tick_box();
        }
        dialogue.advance();
        g.dialogue = Some(dialogue);
        let before = frame(&mut g);
        g.multichoice = menu;
        let after = frame(&mut g);
        if let Ok(path) = std::env::var("FIRERED_NURSE_STACK_SCREENSHOT") {
            after.save_png(std::path::Path::new(&path)).unwrap();
        }
        for y in 120..152 {
            for x in 16..224 {
                assert_eq!(
                    before.get_pixel(x, y),
                    after.get_pixel(x, y),
                    "the original question must not jump at ({x},{y})"
                );
            }
        }
        assert_ne!(before.data, after.data, "only the action area is added");
    }

    #[test]
    fn touch_save_card_is_gba_sized_and_pointer_release_owns_one_action() {
        let (mut g, _slot) = setup();
        let before = frame(&mut g);
        assert_eq!(before.data.len(), 240 * 160 * 4);
        let layout = g.touch_ui.rendered.as_ref().unwrap();
        assert_eq!(layout.buttons.len(), 2);
        assert!(!layout.buttons[0].rect.contains(171.0, 133.0));
        g.pointer_down(1, 40.0, 133.0);
        assert_ne!(
            before.data,
            frame(&mut g).data,
            "press state is painted by Rust"
        );
        assert!(g.pointer_up(1, 40.0, 133.0));
        assert!(g.save_dialog.is_none());
        assert!(g.navigation_target().is_none());
        assert!(crate::storage::read_save().is_none());
    }

    #[test]
    fn touch_save_drag_multitouch_and_stale_rendered_question_do_not_submit() {
        let (mut g, _slot) = setup();
        frame(&mut g);
        g.pointer_down(1, 171.0, 133.0);
        g.pointer_move(1, 171.0, 110.0);
        assert!(!g.pointer_up(1, 171.0, 133.0));
        g.pointer_down(1, 171.0, 133.0);
        g.pointer_down(2, 40.0, 133.0);
        assert!(!g.pointer_up(2, 40.0, 133.0));
        assert!(!g.pointer_up(1, 171.0, 133.0));
        assert_eq!(g.touch_ui_snapshot()["phase"], "ready");
        let mut old = g.to_save();
        old.player_name = "OLD".into();
        let raw = old.to_json();
        crate::storage::write_save(&raw).unwrap();
        g.pointer_down(1, 171.0, 133.0);
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        frame(&mut g);
        assert!(!g.pointer_up(1, 171.0, 133.0));
        assert_eq!(g.touch_ui_snapshot()["phase"], "overwrite");
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), raw);
    }
}

impl Default for TouchUiState {
    fn default() -> Self {
        Self {
            enabled: false,
            key: String::new(),
            revision: 0,
            summary: None,
            rendered: None,
            press: None,
            pointers: Default::default(),
            keyboard: false,
            rendered_dialogue: None,
            dialogue_a: None,
            frame_dialogue_a: None,
            naming_press: None,
            naming_b: false,
        }
    }
}

impl FireRedGame {
    pub(super) fn pointer_controls_enabled(&self)->bool {cfg!(feature="click-navigation") && self.touch_ui.enabled}

    /// Prepare optional synthetic input before ReadKeys, keeping the ordinary host callback intact.
    pub(crate) fn prepare_pointer_input(&mut self,input:&InputState)->Option<InputState> {
        let naming_b = if input.any_just_pressed() {
            self.touch_ui.naming_b = false;
            self.touch_ui.naming_press = None;
            false
        } else {
            std::mem::take(&mut self.touch_ui.naming_b)
        };
        if !cfg!(feature="click-navigation") {
            if naming_b || self.touch_ui.naming_press.is_none() {
                self.pointer_cancel();
            } else {
                self.touch_ui.press = None;
                self.touch_ui.dialogue_a = None;
                self.touch_ui.frame_dialogue_a = None;
                self.touch_ui.rendered = None;
                self.touch_ui.rendered_dialogue = None;
                self.cancel_navigation();
            }
            if naming_b {
                let mut buttons=input.clone();
                buttons.press(GbButton::B);
                return Some(buttons);
            }
            return None;
        }
        self.touch_pointer_keys(input);
        let mut buttons=input.clone();
        if naming_b {buttons.press(GbButton::B);}
        if self.take_dialogue_pointer_a() {buttons.press(GbButton::A);}
        if self.pointer_controls_enabled() && self.save_dialog.is_some() {
            self.touch_save_keys(&buttons);buttons=InputState::new();
        }
        if input.any_held() || !self.navigation_available() {self.cancel_navigation();}
        if let Some((_,frames))=&mut self.navigation.failure {
            *frames=frames.saturating_sub(1);if *frames==0 {self.navigation.failure=None;}
        }
        if let Some(button)=self.navigation_button() {buttons.press(button);}
        Some(buttons)
    }

    pub(crate) fn finish_pointer_frame(&mut self) {
        if !cfg!(feature="click-navigation") || !self.navigation_available() {self.cancel_navigation();}
    }

    pub fn enable_touch_ui(&mut self, enabled: bool) {
        self.touch_ui.enabled = enabled && cfg!(feature="click-navigation");
        if !self.pointer_controls_enabled() { self.pointer_cancel(); }
    }

    pub fn touch_ui_snapshot(&mut self) -> Value {
        if !self.pointer_controls_enabled() {
            return Value::Null;
        }
        let key = self
            .save_dialog
            .as_ref()
            .map(|d| {
                match d.stage {
                    SaveStage::Ask => "save:ask",
                    SaveStage::Overwrite => "save:overwrite",
                    SaveStage::Saving | SaveStage::PrintResult | SaveStage::ResultPrinting => "save:writing",
                    SaveStage::Result => "save:success",
                    SaveStage::Failure => "save:failure",
                }
                .to_string()
            })
            .unwrap_or_else(|| {
                self.multichoice
                    .as_ref()
                    .and_then(|m| m.nurse_heal_id)
                    .map(|id| format!("nurse:heal:{id}"))
                    .unwrap_or_default()
            });
        if key != self.touch_ui.key {
            self.touch_ui.key = key.clone();
            self.touch_ui.summary = None;
            self.touch_ui.revision = self.touch_ui.revision.wrapping_add(1);
            // Both confirmations start on Cancel (the original NO row).
            if matches!(key.as_str(), "save:ask" | "save:overwrite") {
                if let Some(dialogue) = self.dialogue.as_mut() {
                    dialogue.cursor = 1;
                }
            }
        }
        if let Some(menu) = self
            .multichoice
            .as_ref()
            .filter(|m| m.nurse_heal_id.is_some())
        {
            return json!({"kind":"nurse_heal", "phase":"nurse_heal", "revision":self.touch_ui.revision,
                "title":"Heal your POKéMON?", "message":"Restore HP, PP and status.",
                "focus":if menu.menu.cursor == 1 { 0 } else { 1 },
                "actions":[{"id":"cancel","label":"Cancel","primary":false},
                    {"id":"heal","label":"Heal","primary":true}]});
        }
        let Some(d) = &self.save_dialog else {
            return Value::Null;
        };
        let (phase, title, message, actions) = match d.stage {
            SaveStage::Ask => (
                "ready",
                "Save your adventure?",
                "Save your location,\nparty and progress.",
                vec![("cancel", "Cancel"), ("save", "Save")],
            ),
            SaveStage::Overwrite => (
                "overwrite",
                "Replace this save?",
                "Cannot be undone.",
                vec![("cancel", "Cancel"), ("overwrite", "Replace")],
            ),
            SaveStage::Saving | SaveStage::PrintResult | SaveStage::ResultPrinting => ("writing", "Saving...", "Writing your progress...", vec![]),
            SaveStage::Result => (
                "success",
                "Game saved",
                "Your adventure has been saved.",
                vec![],
            ),
            SaveStage::Failure => (
                "failure",
                "Save failed",
                "Check storage space or\npermissions, then try again.",
                vec![("cancel", "Return"), ("retry", "Retry")],
            ),
        };
        let current = json!({"location": place_of(self.map.name()), "player": self.player_name,
            "badges": self.badge_count(), "time": format!("{}:{:02}", self.play_hours(), self.play_minutes())});
        let summary = if let Some(summary) = &self.touch_ui.summary {
            summary.clone()
        } else if d.stage == SaveStage::Overwrite {
            self.save_slot.read_state().and_then(Result::ok)
                .map(|s| json!({"location": place_of(&s.map), "player": s.player_name,
                    "time": format!("{}:{:02}", s.play_frames / (60 * 3600), s.play_frames / (60 * 60) % 60),
                    "badges": (["BROCK", "MISTY", "LT_SURGE", "ERIKA", "KOGA", "SABRINA", "BLAINE", "GIOVANNI"]
                        .iter().filter(|tid| s.defeated_trainers.iter().any(|d| d.ends_with(*tid) || d == *tid)).count())}))
                .unwrap_or_else(|| json!({"location": "Cannot read existing save", "player": "Unknown", "time": "Unknown"}))
        } else {
            current
        };
        self.touch_ui.summary = Some(summary.clone());
        json!({"kind": "save", "revision": self.touch_ui.revision, "phase": phase,
            "title": title, "message": message, "summary": summary,
            "focus": if self.dialogue.as_ref().is_some_and(|d| d.cursor == 1) { 0 } else { 1 },
            "actions": actions.into_iter().enumerate().map(|(i, (id, label))|
                json!({"id": id, "label": label, "primary": i == 1})).collect::<Vec<_>>()})
    }

    pub fn touch_ui_action(&mut self, revision: u32, action: &str) -> bool {
        if !self.pointer_controls_enabled() {return false;}
        let model = self.touch_ui_snapshot();
        if model.is_null() || self.touch_ui.revision != revision {
            return false;
        }
        if model["kind"] == "nurse_heal" {
            let Some(menu) = self
                .multichoice
                .as_mut()
                .filter(|m| m.nurse_heal_id.is_some())
            else {
                return false;
            };
            if menu.pointer_answer.is_some() {
                return false;
            }
            menu.pointer_answer = Some(match action {
                "cancel" => 1,
                "heal" => 0,
                _ => return false,
            });
            self.cancel_navigation();
            self.touch_ui.key.clear();
            self.touch_ui.revision = self.touch_ui.revision.wrapping_add(1);
            return true;
        }
        let Some(stage) = self.save_dialog.as_ref().map(|d| d.stage) else {
            return false;
        };
        let accepted = match (stage, action) {
            (SaveStage::Ask | SaveStage::Overwrite, "cancel") => {
                self.resolve_choice(None);
                true
            }
            (SaveStage::Ask, "save") | (SaveStage::Overwrite, "overwrite") => {
                self.resolve_choice(Some(0));
                true
            }
            (SaveStage::Failure, "cancel") => {
                self.save_dialog = None;
                self.dialogue = None;
                true
            }
            (SaveStage::Failure, "retry") => {
                self.save_write();
                true
            }
            _ => false,
        };
        if accepted {
            self.cancel_navigation();
            self.touch_ui.key.clear();
            self.touch_ui.revision = self.touch_ui.revision.wrapping_add(1);
        }
        accepted
    }

    pub(super) fn touch_save_keys(&mut self, input: &InputState) {
        if !self.pointer_controls_enabled() {return;}
        if [
            GbButton::Up,
            GbButton::Down,
            GbButton::Left,
            GbButton::Right,
        ]
        .iter()
        .any(|b| input.is_just_pressed(*b))
        {
            if let Some(d) = self.dialogue.as_mut() {
                d.cursor = 1 - d.cursor.min(1);
            }
        }
        let model = self.touch_ui_snapshot();
        let action = if input.is_just_pressed(GbButton::B) {
            Some("cancel")
        } else if input.is_just_pressed(GbButton::A) {
            if model["focus"] == 0 {
                Some("cancel")
            } else {
                match self.save_dialog.as_ref().map(|d| d.stage) {
                    Some(SaveStage::Ask) => Some("save"),
                    Some(SaveStage::Overwrite) => Some("overwrite"),
                    Some(SaveStage::Failure) => Some("retry"),
                    _ => None,
                }
            }
        } else {
            None
        };
        if let Some(action) = action {
            self.touch_ui_action(self.touch_ui.revision, action);
        }
    }

    pub(super) fn tick_touch_save(&mut self) -> bool {
        if !self.pointer_controls_enabled() || self.save_dialog.is_none() {
            return false;
        }
        let d = self.save_dialog.as_mut().unwrap();
        d.timer += 1;
        if d.stage == SaveStage::Saving && d.timer >= 2 {
            let state = self.to_save();
            let result = self.save_slot.write_state(&state);
            let d = self.save_dialog.as_mut().unwrap();
            d.stage = if result.is_ok() {
                SaveStage::Result
            } else {
                SaveStage::Failure
            };
            d.timer = 0;
            d.failed = result.is_err();
            self.dialogue = Some(Dialogue::new(if result.is_ok() {
                "Saved."
            } else {
                "Save failed."
            }));
            self.sfx.play(if result.is_ok() {
                firered_data::sfx::SE_SAVE
            } else {
                firered_data::sfx::SE_BOO
            });
        } else if d.stage == SaveStage::Result && d.timer >= 75 {
            self.save_dialog = None;
            self.dialogue = None;
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DialoguePointer {
    id: u64,
    page: usize,
    scroll: usize,
}

#[derive(Clone)]
enum Owner {
    Map,
    Dialogue(DialoguePointer),
    Ui {
        revision: u32,
        action: String,
        rect: crate::save_card::Rect,
    },
}
struct Press {
    id: u64,
    x: f32,
    y: f32,
    owner: Owner,
    cancelled: bool,
}

impl FireRedGame {
    fn dialogue_pointer_key(&self) -> Option<DialoguePointer> {
        if !self.pointer_controls_enabled() {return None;}
        // These screens own their own input, even when a field box is retained
        // underneath. Scripts may lock the field while showing ordinary text.
        if self.save_dialog.is_some()
            || self.menu.is_some()
            || self.shop.is_some()
            || self.pc_menu.is_some()
            || self.poke_heal.is_some()
            || self.battle.is_some()
            || self.double_battle.is_some()
            || self.intro.is_some()
            || self.new_game.is_some()
            || self.credits.is_some()
            || self.diploma.is_some()
            || self.multichoice.is_some()
            || self.notice.is_some()
            || self.name_entry.is_some()
            || self.sight_anim.is_some()
            || self.encounter_intro.is_some()
            || self.trainer_intro.is_some()
            || self.script_overlay.is_some()
            || self.evolution_scene.is_some()
            || self.egg_hatch.is_some()
            || self.slots.is_some()
            || self.fishing.is_some()
            || self.easy_chat.is_some()
            || self.profile_chat.is_some()
            || self.mail_view.is_some()
            || self.pouch.is_some()
            || self.elevator_menu.is_some()
            || self.berry_rankings
            || self.whiteout_text.is_some()
            || self.whiteout_blackout.is_some()
            || self.warp_anim.is_some()
            || !self.movements.is_empty()
        {
            return None;
        }
        let d = self.dialogue.as_ref()?;
        if d.choice.is_some() || !d.box_landed() {
            return None;
        }
        Some(DialoguePointer {
            id: d.pointer_id,
            page: d.page,
            scroll: d.scrolls_done,
        })
    }

    pub(super) fn clear_dialogue_pointer_frame(&mut self) {
        self.touch_ui.rendered_dialogue = None;
    }

    pub(super) fn record_dialogue_pointer_frame(&mut self) {
        self.touch_ui.rendered_dialogue = self.dialogue_pointer_key();
    }

    pub(super) fn take_dialogue_pointer_a(&mut self) -> bool {
        if !self.pointer_controls_enabled() {
            self.touch_ui.dialogue_a=None;self.touch_ui.frame_dialogue_a=None;return false;
        }
        self.touch_ui.frame_dialogue_a = self
            .touch_ui
            .dialogue_a
            .take()
            .filter(|key| self.dialogue_pointer_key() == Some(*key));
        self.touch_ui.frame_dialogue_a.is_some()
    }

    pub(super) fn dialogue_pointer_input_current(&self) -> bool {
        self.touch_ui
            .frame_dialogue_a
            .is_none_or(|key| self.dialogue_pointer_key() == Some(key))
    }

    pub(super) fn draw_touch_dialogue_card(&mut self, fb: &mut FrameBuffer) {
        let model = self.touch_ui_snapshot();
        if model.is_null() {
            self.touch_ui.rendered = None;
            return;
        }
        let pressed = self
            .touch_ui
            .press
            .as_ref()
            .filter(|p| !p.cancelled)
            .and_then(|p| match &p.owner {
                Owner::Ui { revision, rect, .. } if *revision == self.touch_ui.revision => {
                    Some(*rect)
                }
                _ => None,
            });
        self.touch_ui.rendered = Some(crate::save_card::draw(
            fb,
            &model,
            pressed,
            self.touch_ui.keyboard,
        ));
    }

    fn active_name_entry(&self) -> Option<(&NameEntry, bool)> {
        if let Some(intro) = &self.intro {
            if let Some(entry) = &intro.name_entry {
                return Some((entry, intro.naming_transition.is_none() && entry.keyboard_ready()));
            }
        }
        if let Some(entry) = &self.name_entry {
            return Some((entry, entry.keyboard_ready()));
        }
        if let Some(host) = &self.field_naming {
            if let Some(naming) = host.naming() {
                if let Some(entry) = naming.entry() {
                    return Some((entry, naming.input_ready() && entry.keyboard_ready()));
                }
            }
        }
        if let Some(host) = &self.caught_naming {
            if let Some(entry) = host.screen.entry() {
                return Some((entry, host.screen.input_ready() && entry.keyboard_ready()));
            }
        }
        if let Some(pc) = &self.pc_menu {
            if let Some(entry) = &pc.renaming {
                return Some((entry, entry.keyboard_ready()));
            }
        }
        None
    }

    fn naming_back_hit(&self, x: f32, y: f32) -> bool {
        self.active_name_entry().is_some_and(|(_, ready)| {
            ready && (184.0..224.0).contains(&x) && (104.0..128.0).contains(&y)
        })
    }

    /// GBA framebuffer coordinates. Hosts only translate their display scaling.
    pub fn pointer_down(&mut self, id: u64, x: f32, y: f32) {
        self.touch_ui.keyboard = false;
        if self.naming_back_hit(x, y) {
            if !self.touch_ui.pointers.insert(id) || self.touch_ui.pointers.len() != 1 {
                self.touch_ui.naming_press = None;
                self.touch_ui.press = None;
                return;
            }
            self.touch_ui.press = None;
            self.touch_ui.naming_press = Some(NamingPress {id, x, y, cancelled: false});
            return;
        }
        if !cfg!(feature="click-navigation") {self.pointer_cancel();return;}
        if !self.touch_ui.pointers.insert(id) || self.touch_ui.pointers.len() != 1 {
            self.touch_ui.naming_press = None;
            self.touch_ui.press = None;
            return;
        }
        if !x.is_finite()
            || !y.is_finite()
            || !(0.0..240.0).contains(&x)
            || !(0.0..160.0).contains(&y)
        {
            self.touch_ui.press = None;
            return;
        }
        let owner = if let Some(layout) = &self.touch_ui.rendered {
            let Some(button) = layout.buttons.iter().find(|b| b.rect.contains(x, y)) else {
                self.touch_ui.press = None;
                return;
            };
            Owner::Ui {
                revision: layout.revision,
                action: button.action.clone(),
                rect: button.rect,
            }
        } else if self.save_dialog.is_some() {
            self.touch_ui.press = None;
            return;
        } else if let Some(key) = self
            .touch_ui
            .rendered_dialogue
            .filter(|key| self.dialogue_pointer_key() == Some(*key))
        {
            Owner::Dialogue(key)
        } else if self.navigation_available() {
            Owner::Map
        } else {
            self.touch_ui.press = None;
            return;
        };
        self.touch_ui.press = Some(Press {
            id,
            x,
            y,
            owner,
            cancelled: false,
        });
    }
    pub fn pointer_move(&mut self, id: u64, x: f32, y: f32) {
        let naming_hit = self.naming_back_hit(x, y);
        if let Some(p) = self.touch_ui.naming_press.as_mut().filter(|p| p.id == id) {
            if !x.is_finite()
                || !y.is_finite()
                || (x - p.x) * (x - p.x) + (y - p.y) * (y - p.y) > 9.0
                || !naming_hit
            {
                p.cancelled = true;
            }
            return;
        }
        if !cfg!(feature="click-navigation") {return;}
        if let Some(p) = self.touch_ui.press.as_mut().filter(|p| p.id == id) {
            if !x.is_finite()
                || !y.is_finite()
                || !(0.0..240.0).contains(&x)
                || !(0.0..160.0).contains(&y)
                || (x - p.x) * (x - p.x) + (y - p.y) * (y - p.y) > 9.0
                || matches!(&p.owner, Owner::Ui {rect,..} if !rect.contains(x,y))
            {
                p.cancelled = true;
            }
        }
    }
    pub fn pointer_up(&mut self, id: u64, x: f32, y: f32) -> bool {
        if self.touch_ui.naming_press.is_some() {
            self.pointer_move(id, x, y);
            self.touch_ui.pointers.remove(&id);
            let accepted = self.touch_ui.naming_press.take().is_some_and(|p| {
                p.id == id && !p.cancelled && self.touch_ui.pointers.is_empty()
                    && self.naming_back_hit(x, y)
            });
            if accepted {
                self.touch_ui.naming_b = true;
            }
            return accepted;
        }
        if !cfg!(feature="click-navigation") {self.pointer_cancel();return false;}
        self.pointer_move(id, x, y);
        self.touch_ui.pointers.remove(&id);
        let Some(p) = self
            .touch_ui
            .press
            .take()
            .filter(|p| p.id == id && !p.cancelled && self.touch_ui.pointers.is_empty())
        else {
            return false;
        };
        match p.owner {
            Owner::Ui {
                revision, action, ..
            } => self.touch_ui_action(revision, &action),
            Owner::Dialogue(key) if self.dialogue_pointer_key() == Some(key) => {
                // One edge in the next normal update, never a held A. Multiple
                // releases before that update cannot spill into another page.
                self.touch_ui.dialogue_a = Some(key);
                self.cancel_navigation();
                true
            }
            Owner::Map if self.save_dialog.is_none() => self.click_to_move(x, y),
            _ => false,
        }
    }
    pub fn pointer_cancel(&mut self) {
        self.touch_ui.press = None;
        self.touch_ui.naming_press = None;
        self.touch_ui.naming_b = false;
        self.touch_ui.pointers.clear();
        self.touch_ui.dialogue_a = None;
        self.touch_ui.frame_dialogue_a = None;
        self.touch_ui.rendered = None;
        self.touch_ui.rendered_dialogue = None;
        self.cancel_navigation();
    }
    pub(super) fn touch_pointer_keys(&mut self, input: &InputState) {
        if input.any_just_pressed() {
            self.touch_ui.keyboard = true;
            self.touch_ui.press = None;
            self.touch_ui.naming_press = None;
            self.touch_ui.naming_b = false;
            self.touch_ui.dialogue_a = None;
        }
    }
}

#[cfg(all(test,not(feature="click-navigation")))]
mod traditional_frame_tests {
    use super::*;

    #[test]
    fn default_build_discards_stale_pointer_frames_and_render_caches() {
        let mut g=FireRedGame::new("Johto_NewBarkTown").unwrap();
        g.enter_map("Johto_NewBarkTown",8,10);
        g.text_speed=0;
        g.dialogue=Some(Dialogue::new("Traditional controls."));
        for _ in 0..200 {g.update(&InputState::new());}
        let stale=DialoguePointer{id:u64::MAX,page:0,scroll:0};
        g.touch_ui.frame_dialogue_a=Some(stale);
        g.touch_ui.dialogue_a=Some(stale);
        g.touch_ui.rendered_dialogue=Some(stale);
        g.touch_ui.rendered=Some(crate::save_card::Layout{revision:17,buttons:Vec::new()});
        let mut key=InputState::new();key.press(GbButton::A);
        g.update(&key);
        assert!(g.dialogue.is_none(),"a stale pointer frame must not mask physical A");
        assert!(g.touch_ui.frame_dialogue_a.is_none());
        assert!(g.touch_ui.dialogue_a.is_none());
        assert!(g.touch_ui.rendered_dialogue.is_none());
        assert!(g.touch_ui.rendered.is_none());
    }

    #[test]
    fn default_build_naming_back_emits_one_normal_b_input() {
        let mut g=FireRedGame::new("PalletTown").unwrap();
        g.name_entry=Some(NameEntry::new_nickname("F"));
        g.pointer_down(1,195.0,108.0);
        for _ in 0..4 {g.update(&InputState::new());}
        assert_eq!(g.name_entry.as_ref().unwrap().name(),"F");
        assert!(g.pointer_up(1,195.0,108.0));
        for _ in 0..8 {
            g.update(&InputState::new());
            if g.name_entry.as_ref().is_some_and(|entry|entry.name().is_empty()) {break;}
        }
        assert_eq!(g.name_entry.as_ref().unwrap().name(),"");
        assert!(g.touch_ui.naming_press.is_none());
        assert!(!g.touch_ui.naming_b);
    }

    #[test]
    fn default_build_naming_back_rejects_drag_and_outside_release() {
        for (x,y) in [(225.0,108.0),(195.0,130.0),(195.0,108.0)] {
            let mut g=FireRedGame::new("PalletTown").unwrap();
            g.name_entry=Some(NameEntry::new_nickname("F"));
            g.pointer_down(1,195.0,108.0);
            if (x,y)==(195.0,108.0) {g.pointer_move(1,226.0,108.0);}
            assert!(!g.pointer_up(1,x,y));
            for _ in 0..8 {g.update(&InputState::new());}
            assert_eq!(g.name_entry.as_ref().unwrap().name(),"F");
        }
    }
}
