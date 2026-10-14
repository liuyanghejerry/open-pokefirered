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
}

#[cfg(test)]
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
        g.enable_touch_ui(true);
        g.save_dialog = Some(SaveDialog {
            stage: SaveStage::Ask,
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
        if let Ok(path) = std::env::var("FIRERED_TOUCH_FIXTURE") {
            std::fs::write(path, g.to_save().to_json()).unwrap();
        }
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        assert!(!g.touch_ui_action(r, "save"));
        assert_eq!(g.touch_ui_snapshot()["phase"], "writing");
        assert!(!slot.0.join("save.json").exists());
        assert!(!g.click_to_move(120.0, 80.0));
        g.tick_save_dialog();
        assert_eq!(g.touch_ui_snapshot()["phase"], "writing");
        g.tick_save_dialog();
        assert_eq!(g.touch_ui_snapshot()["phase"], "success");
        let raw = crate::storage::read_save().unwrap().unwrap();
        assert_eq!(SaveState::from_json(&raw).unwrap().player_name, "NEW");
        for _ in 0..75 {
            g.tick_save_dialog();
        }
        assert!(g.touch_ui_snapshot().is_null());
        assert!(g.dialogue.is_none());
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
        let mut old = g.to_save();
        old.player_name = "OLD".into();
        let old_raw = old.to_json();
        crate::storage::write_save(&old_raw).unwrap();
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "save"));
        let r = revision(&mut g);
        assert!(g.touch_ui_action(r, "overwrite"));
        std::fs::create_dir(slot.0.join("save.json.tmp")).unwrap();
        g.tick_save_dialog();
        g.tick_save_dialog();
        assert_eq!(g.touch_ui_snapshot()["phase"], "failure");
        assert_eq!(crate::storage::read_save().unwrap().unwrap(), old_raw);
        let r = revision(&mut g);
        std::fs::remove_dir(slot.0.join("save.json.tmp")).unwrap();
        assert!(g.touch_ui_action(r, "retry"));
        g.tick_save_dialog();
        g.tick_save_dialog();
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
            enabled: cfg!(target_arch = "wasm32"),
            key: String::new(),
            revision: 0,
            summary: None,
            rendered: None,
            press: None,
            pointers: Default::default(),
            keyboard: false,
        }
    }
}

impl FireRedGame {
    pub fn enable_touch_ui(&mut self, enabled: bool) {
        self.touch_ui.enabled = enabled;
    }

    pub fn touch_ui_snapshot(&mut self) -> Value {
        if !self.touch_ui.enabled {
            return Value::Null;
        }
        let key = self
            .save_dialog
            .as_ref()
            .map(|d| match d.stage {
                SaveStage::Ask => "save:ask",
                SaveStage::Overwrite => "save:overwrite",
                SaveStage::Saving => "save:writing",
                SaveStage::Result => "save:success",
                SaveStage::Failure => "save:failure",
            })
            .unwrap_or("");
        if key != self.touch_ui.key {
            self.touch_ui.key = key.into();
            self.touch_ui.summary = None;
            self.touch_ui.revision = self.touch_ui.revision.wrapping_add(1);
            // Both confirmations start on Cancel (the original NO row).
            if matches!(key, "save:ask" | "save:overwrite") {
                if let Some(dialogue) = self.dialogue.as_mut() {
                    dialogue.cursor = 1;
                }
            }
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
            SaveStage::Saving => ("writing", "Saving...", "Writing your progress...", vec![]),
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
            crate::storage::read_save().and_then(Result::ok).and_then(|raw| SaveState::from_json(&raw).ok())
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
        let model = self.touch_ui_snapshot();
        if model.is_null() || self.touch_ui.revision != revision {
            return false;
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
        if !self.touch_ui.enabled || self.save_dialog.is_none() {
            return false;
        }
        let d = self.save_dialog.as_mut().unwrap();
        d.timer += 1;
        if d.stage == SaveStage::Saving && d.timer >= 2 {
            let result = crate::storage::write_save(&self.to_save().to_json());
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

#[derive(Clone)]
enum Owner {
    Map,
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
    pub(super) fn draw_touch_save_card(&mut self, fb: &mut FrameBuffer) {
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

    /// GBA framebuffer coordinates. Hosts only translate their display scaling.
    pub fn pointer_down(&mut self, id: u64, x: f32, y: f32) {
        self.touch_ui.keyboard = false;
        if !self.touch_ui.pointers.insert(id) || self.touch_ui.pointers.len() != 1 {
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
        } else {
            Owner::Map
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
        if let Some(p) = self.touch_ui.press.as_mut().filter(|p| p.id == id) {
            if !x.is_finite()
                || !y.is_finite()
                || (x - p.x).hypot(y - p.y) > 3.0
                || matches!(&p.owner, Owner::Ui {rect,..} if !rect.contains(x,y))
            {
                p.cancelled = true;
            }
        }
    }
    pub fn pointer_up(&mut self, id: u64, x: f32, y: f32) -> bool {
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
            Owner::Map if self.save_dialog.is_none() => self.click_to_move(x, y),
            _ => false,
        }
    }
    pub fn pointer_cancel(&mut self) {
        self.touch_ui.press = None;
        self.touch_ui.pointers.clear();
        self.cancel_navigation();
    }
    pub(super) fn touch_pointer_keys(&mut self, input: &InputState) {
        if input.any_just_pressed() {
            self.touch_ui.keyboard = true;
            self.touch_ui.press = None;
        }
    }
}
