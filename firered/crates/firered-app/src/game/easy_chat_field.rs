//! Script Easy Chat, its saved callback and the continuing field script.
//! Common_ShowEasyChatScreen has no waitstate: the following fadescreen runs
//! inline, then its native predicate is suspended while Easy Chat owns CB2.
use super::field_party_return::{reset_field_palette_projection, FieldReturn};
use super::{FireRedGame, ScriptEngine, ScriptWait};
use crate::easy_chat::{EasyChat, Template};
use crate::field_tasks::Function;
use dotzuki_engine::render::{FrameBuffer, Rgba};

enum Scene {
    Opening,
    Editing,
    ReturnCallback,
    FieldReturn(FieldReturn),
}

#[cfg(test)]
mod tests;

pub(crate) struct FieldEasyChat {
    screen: EasyChat,
    caller: ScriptEngine,
    scene: Scene,
    task: u8,
}

// Existing read-only editor observations retain their screen API. Mutations
// and the saved return callback belong exclusively to this field owner.
impl std::ops::Deref for FieldEasyChat {
    type Target = EasyChat;
    fn deref(&self) -> &EasyChat { &self.screen }
}

impl FieldEasyChat {
    pub(crate) fn ready_for_input(&self) -> bool {
        matches!(self.scene, Scene::Editing) && self.screen.ready_for_input()
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        let mut value = self.screen.debug_snapshot();
        value["field_scene"] = match self.scene {
            Scene::Opening => "Opening",
            Scene::Editing => "Editing", Scene::ReturnCallback => "ReturnCallback",
            Scene::FieldReturn(_) => "FieldReturn",
        }.into();
        value["field_task"] = self.task.into();
        if let Scene::FieldReturn(r) = &self.scene {
            value["field_return"] = serde_json::json!({"stage":r.state,
                "weather_active":r.weather_fading_in,
                "palette_active":r.fade.as_ref().is_some_and(|f|f.active()),
                "visible":r.visible, "continue_task":r.continue_script_task_id()});
        }
        value
    }
}

impl FireRedGame {
    pub(super) fn open_field_easy_chat(&mut self, caller: ScriptEngine) {
        let kind = self.vars.get("VAR_0x8004");
        let mut chat = EasyChat::new(&self.dex_seen,
            self.has_flag("FLAG_SYS_GAME_CLEAR"), self.national_dex_enabled())
            .with_frame_type(self.frame_type);
        match kind {
            0 => {
                let hints = self.easy_chat_profile_native_hints.map(|saved|
                    std::array::from_fn(|i|saved.get(i).copied().flatten()));
                chat = chat.with_words_and_native_hints(&self.easy_chat_profile,hints.as_ref())
                    .with_count(self.profile_count);
            }
            14 => {
                let words = self.mystery_gift.get_or_insert_with(
                    firered_data::mystery_gift_native::MysteryGiftSave876::cleared)
                    .questionnaire_words();
                let mut fields = [0xffff;9]; fields[..4].copy_from_slice(&words);
                chat = chat.with_native_words(&fields).with_template(Template::Questionnaire);
            }
            _ => return,
        }
        // DoEasyChatScreen runs in ScriptContext, before the old field CB2's
        // RunTasks. Its newly created priority-zero Init task runs that pass.
        self.native_field_tasks.reset();
        let task = self.native_field_tasks.pool.create(Function::InitEasyChat, 0);
        chat.enter_native_task();
        self.profile_chat = Some(Box::new(FieldEasyChat {screen:chat,caller,scene:Scene::Opening,task}));
    }

    pub(super) fn field_easy_chat_opening(&self) -> bool {
        self.profile_chat.as_ref().is_some_and(|h| matches!(h.scene, Scene::Opening))
    }

    pub(super) fn run_field_easy_chat_task(&mut self, id: u8) {
        let Some(mut host) = self.profile_chat.take() else {
            self.note_script_gap("Easy Chat task lost its field owner");
            return;
        };
        let task = &self.native_field_tasks.pool.slots[usize::from(id)];
        if host.task != id || !task.active
            || !matches!(task.function, Function::InitEasyChat | Function::RunEasyChat)
            || !matches!(host.scene, Scene::Opening | Scene::Editing) {
            self.note_script_gap("Easy Chat callback does not own this live task");
            self.profile_chat = Some(host);
            return;
        }
        if !host.screen.initialization_started() {
            // Init state0 retires the field sprites and the just-started
            // fadescreen projection before graphics initialization can wait.
            self.reset_field_sprites();
            reset_field_palette_projection(self);
        }
        let keep = host.screen.run_native_task(
            self.native_field_message_keys().pressed_mask(),
            self.native_field_message_repeated_keys());
        if !host.screen.initializing() {
            self.native_field_tasks.pool.slots[usize::from(id)].function = Function::RunEasyChat;
        }
        for sound in host.screen.take_sounds() { self.sfx.play(sound); }
        if host.screen.native_type() == 14 {
            self.apply_questionnaire_chat_result(&host.screen, keep);
        } else {
            if host.screen.has_copied_words() {
                self.easy_chat_profile = host.screen.committed();
                let hints = host.screen.committed_native_hints();
                self.easy_chat_profile_native_hints = Some(std::array::from_fn(|i| hints[i]));
            }
            if !keep {
                self.vars.set("VAR_RESULT", u16::from(host.screen.wrote));
                self.set_flag("FLAG_SYS_SET_TRAINER_CARD_PROFILE");
                self.vars.set("VAR_0x8004", u16::from(!super::profile_matches_passphrase(
                    &host.screen.edited_native_words())));
            }
        }
        if !keep { host.scene = Scene::ReturnCallback; }
        self.profile_chat = Some(host);
    }

    /// Finish the old Overworld callback only after Init returns. Its sprite
    /// pool now belongs to Easy Chat; the retired field objects cannot move.
    pub(super) fn finish_field_easy_chat_entry(&mut self) -> bool {
        if !self.field_easy_chat_opening() { return false; }
        let host = self.profile_chat.as_mut().unwrap();
        if host.screen.initializing() {
            self.sfx.finish_interrupted_callback_frame();
        } else {
            host.screen.finish_native_callback();
            host.scene = Scene::Editing;
            self.tick_tileset_anims();
            self.record_field_arrival();
            self.finish_quest_log_frame();
            self.tick_play_time();
            self.sfx.finish_frame();
        }
        true
    }

    /// The nonlink Init task can spin across VBlank on actual graphics DMA.
    /// Resume it before ReadKeys/HELP in both Game and Title; the old field
    /// callback, script PC and input snapshot remain in flight.
    pub(crate) fn resume_field_easy_chat_callback(&mut self) -> bool {
        if !self.field_easy_chat_opening() { return false; }
        let id = self.profile_chat.as_ref().unwrap().task;
        self.advance_vblank_rng();
        self.sfx.begin_suspended_frame();
        self.run_field_easy_chat_task(id);
        self.finish_field_easy_chat_entry();
        self.refresh_help_context();
        self.last_frame = super::Instant::now();
        true
    }

    pub(super) fn easy_chat_return_palette_active(&self) -> Option<bool> {
        match &self.profile_chat.as_ref()?.scene {
            Scene::FieldReturn(r) => Some(r.fade.as_ref().is_some_and(|f|f.active())),
            _ => None,
        }
    }

    pub(super) fn tick_field_easy_chat(&mut self) {
        if self.profile_chat.as_ref().is_some_and(|h| matches!(h.scene, Scene::Editing)) {
            self.tick_native_field_tasks();
            if let Some(host) = &mut self.profile_chat {
                // Even teardown completes this CB2's sprite/palette tail.
                host.screen.finish_native_callback();
            }
            return;
        }
        if self.profile_chat.as_ref().is_some_and(|h|
            matches!(&h.scene, Scene::FieldReturn(r) if r.state>=5)) {
            // OverworldBasic polls the still-running script before RunTasks.
            // A successful native predicate yields, even on Legacy's bridge.
            if self.script_run.as_ref().is_some_and(|r|
                r.engine==ScriptEngine::Legacy && r.wait==ScriptWait::Fade) {
                if self.easy_chat_return_palette_active()==Some(false) {
                    self.script_run.as_mut().unwrap().wait=ScriptWait::None;
                }
            } else { self.tick_script_run(); }
        }
        let Some(mut host)=self.profile_chat.take() else {return;};
        match &mut host.scene {
            Scene::Opening | Scene::Editing => unreachable!("Easy Chat task callback owns this phase"),
            Scene::ReturnCallback => {
                // The saved CB2 clears VBlank and installs Local; it does not
                // recursively execute the map loader or restart map music.
                host.scene=Scene::FieldReturn(FieldReturn::continue_script_without_music(host.caller));
            }
            Scene::FieldReturn(returning) => {
                if returning.step(self) {return;}
            }
        }
        self.profile_chat=Some(host);
    }

    pub(super) fn field_easy_chat_vblank(&mut self) {
        let Some(mut host)=self.profile_chat.take() else {return;};
        match &mut host.scene {
            Scene::Opening|Scene::Editing|Scene::ReturnCallback => host.screen.vblank(),
            Scene::FieldReturn(r) => r.vblank(self),
        }
        self.profile_chat=Some(host);
    }

    pub(super) fn draw_field_easy_chat(&mut self, fb:&mut FrameBuffer)->bool {
        let Some(host)=self.profile_chat.take() else {return false;};
        match &host.scene {
            Scene::Opening|Scene::Editing|Scene::ReturnCallback => crate::easy_chat::draw(fb,&host.screen),
            Scene::FieldReturn(r) => {
                if r.state<5 {fb.clear(Rgba::BLACK);}
                else {self.draw(fb);super::field_tutor_game::blend_field(fb,r.visible);}
            }
        }
        self.profile_chat=Some(host);
        true
    }

    pub(super) fn show_easy_chat_profile_message(&mut self, caller:ScriptEngine) {
        if self.vars.get("VAR_0x8004")!=0 {return;}
        let result=(|| {
            let hints=self.easy_chat_profile_native_hints.unwrap_or([None;4]);
            let unresolved=hints.iter().enumerate().any(|(i,h)|h.is_none()
                && self.easy_chat_profile.get(i).is_some_and(|s|!s.is_empty()));
            if unresolved {return Err("profile readback contains unresolved legacy word IDs".into());}
            let words=hints.map(|h|h.unwrap_or(firered_data::native_easy_chat::UNDEFINED));
            let raw=firered_data::native_easy_chat::convert(&words,2,2)
                .map_err(|error|format!("profile word conversion: {error:?}"))?;
            let display=super::easy_chat_message(&self.easy_chat_profile,2,2);
            self.legacy_set_buffer4_native(raw.clone(),display)?;
            self.show_script_field_message(raw,true,caller,Some("gStringVar4".into()))?;
            Ok::<(),String>(())
        })();
        if let Err(error)=result {self.script_field_engine_fault(Some(caller),error);}
    }
}
