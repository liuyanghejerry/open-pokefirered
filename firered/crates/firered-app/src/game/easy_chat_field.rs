//! Script Easy Chat, its saved callback and the continuing field script.
//! Common_ShowEasyChatScreen has no waitstate: the following fadescreen runs
//! inline, then its native predicate is suspended while Easy Chat owns CB2.
use super::field_party_return::FieldReturn;
use super::{FireRedGame, ScriptEngine, ScriptWait};
use crate::easy_chat::{EasyChat, Template};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;

enum Scene {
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
            Scene::Editing => "Editing", Scene::ReturnCallback => "ReturnCallback",
            Scene::FieldReturn(_) => "FieldReturn",
        }.into();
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
        // DoEasyChatScreen retires the old field tasks immediately. The
        // EasyChat owner drives its own task/resources while CB2 is suspended.
        self.native_field_tasks.reset();
        self.profile_chat = Some(FieldEasyChat {screen:chat,caller,scene:Scene::Editing});
    }

    pub(super) fn easy_chat_return_palette_active(&self) -> Option<bool> {
        match &self.profile_chat.as_ref()?.scene {
            Scene::FieldReturn(r) => Some(r.fade.as_ref().is_some_and(|f|f.active())),
            _ => None,
        }
    }

    pub(super) fn tick_field_easy_chat(&mut self, input: &InputState) {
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
            Scene::Editing => {
                let keep=host.screen.main_callback_with_repeated_keys(input,super::repeated_keys());
                for sound in host.screen.take_sounds() {self.sfx.play(sound);}
                if host.screen.native_type()==14 {
                    self.apply_questionnaire_chat_result(&host.screen,keep);
                } else {
                    if host.screen.has_copied_words() {
                        self.easy_chat_profile=host.screen.committed();
                        let hints=host.screen.committed_native_hints();
                        self.easy_chat_profile_native_hints=Some(std::array::from_fn(|i|hints[i]));
                    }
                    if !keep {
                        self.vars.set("VAR_RESULT",u16::from(host.screen.wrote));
                        self.set_flag("FLAG_SYS_SET_TRAINER_CARD_PROFILE");
                        self.vars.set("VAR_0x8004",u16::from(!super::profile_matches_passphrase(
                            &host.screen.edited_native_words())));
                    }
                }
                if !keep {host.scene=Scene::ReturnCallback;}
            }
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
            Scene::Editing|Scene::ReturnCallback => host.screen.vblank(),
            Scene::FieldReturn(r) => r.vblank(self),
        }
        self.profile_chat=Some(host);
    }

    pub(super) fn draw_field_easy_chat(&mut self, fb:&mut FrameBuffer)->bool {
        let Some(host)=self.profile_chat.take() else {return false;};
        match &host.scene {
            Scene::Editing|Scene::ReturnCallback => crate::easy_chat::draw(fb,&host.screen),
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
