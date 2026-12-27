//! Item-use tasks and the saved callbacks around the native Fame Checker.
use super::{field_party_return::FieldReturn, FireRedGame};
use crate::{
    fade::{FadeColor, PaletteFade},
    fame_checker_scene::Scene,
    fame_checker_video::Video,
    mail_message::Sound,
};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;

enum Phase {
    FieldEntry(PaletteFade),
    Active(Box<Scene>),
    ReturnCallback { video: Box<Video>, from_bag: bool },
    ReturnBagLoader(Box<Video>),
    FieldReturn(FieldReturn),
}

pub(super) struct FameOwner {
    phase: Phase,
    visible: (u8, u8),
}
impl FameOwner {
    pub(super) fn debug(&self) -> serde_json::Value {
        match &self.phase {
            Phase::Active(scene) => scene.debug(),
            Phase::FieldEntry(fade) => serde_json::json!({"task":"FieldEntry",
                "fade_active":fade.active(),"visible":[self.visible.0,self.visible.1]}),
            Phase::ReturnCallback { video, from_bag } => serde_json::json!({
                "task":"ReturnCallback","from_bag":from_bag,"video":video.debug()}),
            Phase::ReturnBagLoader(video) => serde_json::json!({
                "task":"ReturnBagLoader","video":video.debug()}),
            Phase::FieldReturn(returning) => serde_json::json!({"task":"FieldReturn",
                "state":returning.state,"weather_fading_in":returning.weather_fading_in,
                "visible":[returning.visible.0,returning.visible.1]}),
        }
    }
    /// The field has already been drawn with separate BG/OBJ coefficients.
    /// Only the Fame callback replaces it with its own video output.
    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        match &self.phase {
            Phase::Active(scene) => scene.draw(fb),
            Phase::ReturnCallback { video, .. } | Phase::ReturnBagLoader(video) => video.draw(fb),
            _ => (),
        }
    }
    #[cfg(test)]
    pub(super) fn exit_snapshot(&self) -> Option<serde_json::Value> {
        match &self.phase {
            Phase::ReturnCallback { video, .. } | Phase::ReturnBagLoader(video) => {
                Some(video.exit_snapshot())
            }
            _ => None,
        }
    }
}

impl FireRedGame {
    pub(super) fn record_fame_checker_use(&mut self) {
        let item = self
            .items
            .index_of("FAME_CHECKER")
            .expect("FAME CHECKER item") as u16;
        let payload = firered_data::quest_log::UsedItem {
            item,
            species: 0xffff,
            param: 0xffff,
        }
        .payload();
        self.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
    }
    fn load_fame_checker_scene(&mut self, from_bag: bool) -> Box<Scene> {
        let context = firered_data::field_text_native::Context {
            player: firered_data::field_text_native::literal_buffer(&self.player_name)
                .expect("player name encoding"),
            rival: firered_data::field_text_native::literal_buffer(&self.rival_name)
                .expect("rival name encoding"),
            female: self.player_female,
            strings: [vec![255], vec![255], vec![255]],
        };
        let mut scene = Box::new(Scene::new(
            (*self.fame_checker_bank).clone(),
            context,
            self.text_speed,
            from_bag,
            self.defeated_trainers
                .iter()
                .any(|t| t == "LEADER_GIOVANNI"),
            self.native_text_flags(),
        ));
        self.fame_checker_sounds(&mut scene);
        scene
    }
    pub(super) fn begin_native_fame_checker(&mut self) {
        if self.native_fame_checker.is_some() {
            return;
        }
        let from_bag = self.menu.is_some() || self.native_party_bag_parent.is_some();
        if from_bag {
            self.record_fame_checker_use();
            self.begin_native_fame_checker_from_bag();
            return;
        }
        // UseRegisteredKeyItemOnField (CB1), then FieldUseFunc_FameChecker
        // (priority8 task in CB2). No scene assets/SE are loaded yet.
        self.reset_map_name_popup();
        self.script_lock = true;
        self.freeze_field_item_objects();
        self.native_enforced_player_look();
        self.native_stop_player_avatar();
        self.record_fame_checker_use();
        self.league_lighting = None;
        let phase = Phase::FieldEntry(PaletteFade::begin(0, 0, 16, FadeColor::Black, false));
        self.native_fame_checker = Some(Box::new(FameOwner {
            phase,
            visible: (0, 0),
        }));
    }
    pub(super) fn begin_native_fame_checker_from_bag(&mut self) {
        // Called after the native Bag has recorded the use and finished its
        // exit fade. Its host is temporarily taken out of Game while ticking.
        if let Some(menu) = &mut self.menu {
            menu.state = crate::battle::MenuState::Fame;
        }
        let phase = Phase::Active(self.load_fame_checker_scene(true));
        self.native_fame_checker = Some(Box::new(FameOwner {
            phase,
            visible: (16, 16),
        }));
    }
    fn fame_checker_sounds(&mut self, scene: &mut Scene) {
        for sound in scene.take_sounds() {
            match sound {
                Sound::Se(id) => {
                    self.sfx.play(id);
                }
                Sound::Bgm(id) => {
                    self.sfx.bgm(id);
                }
                Sound::PauseMusic => {
                    self.sfx.pause_bgm();
                }
                Sound::ResumeMusic => {
                    self.sfx.resume_bgm();
                }
            }
        }
    }
    pub(super) fn tick_native_fame_checker(&mut self, input: &InputState) {
        let Some(mut owner) = self.native_fame_checker.take() else {
            return;
        };
        owner.phase = match owner.phase {
            Phase::FieldEntry(mut fade) => {
                // Task_UseFameCheckerFromField observes the previous active
                // flag before the field callback's UpdatePaletteFade tail.
                let finished = !fade.active();
                if finished {
                    self.native_free_field_message_windows();
                }
                self.tick_restored_field_sprites();
                fade.tick();
                self.queue_return_field_tileset_copies();
                if finished {
                    Phase::Active(self.load_fame_checker_scene(false))
                } else {
                    Phase::FieldEntry(fade)
                }
            }
            Phase::Active(mut scene) => {
                let keep = match scene.frame(
                    input,
                    super::repeated_keys(),
                    self.sfx.native_se_playing(),
                ) {
                    Ok(keep) => keep,
                    Err(error) => {
                        scene.error = Some(error);
                        true
                    }
                };
                self.fame_checker_sounds(&mut scene);
                if !keep {
                    let from_bag = scene.from_bag();
                    owner.visible = (16, 16);
                    Phase::ReturnCallback {
                        video: scene.into_exit_video(),
                        from_bag,
                    }
                } else {
                    Phase::Active(scene)
                }
            }
            Phase::ReturnCallback {
                video,
                from_bag: true,
            } => {
                // CB2_BagMenuFromStartMenu only schedules CB2_OpenBagMenu.
                // Keep Fame's VBlank for one more interrupt, including HELP
                // that can suspend either of these saved main callbacks.
                if let Some(menu) = &mut self.menu {
                    menu.state = crate::battle::MenuState::Root;
                }
                self.tick_native_party_bag(input);
                Phase::ReturnBagLoader(video)
            }
            Phase::ReturnBagLoader(_) => {
                // LoadBagMenuGraphics case0 clears the inherited callback.
                self.tick_native_party_bag(input);
                return;
            }
            Phase::ReturnCallback {
                from_bag: false, ..
            } => {
                // CB2_ReturnToField clears the old field VBlank/HBlank, then
                // installs CB2_ReturnToFieldLocal for the NEXT main callback.
                self.menu = None;
                Phase::FieldReturn(FieldReturn::new())
            }
            Phase::FieldReturn(mut returning) => {
                if returning.step_item(self) {
                    return;
                }
                Phase::FieldReturn(returning)
            }
        };
        self.native_fame_checker = Some(owner);
    }
    pub(super) fn native_fame_checker_vblank(&mut self) {
        let Some(mut owner) = self.native_fame_checker.take() else {
            return;
        };
        let callback_enabled = self.help.video_state == 0;
        match &mut owner.phase {
            Phase::Active(scene) => scene.vblank(callback_enabled),
            Phase::ReturnCallback { video, .. } | Phase::ReturnBagLoader(video) => {
                if callback_enabled {
                    video.scene_vblank(16, 16);
                }
                video.global_vblank();
            }
            Phase::FieldEntry(fade) if callback_enabled => {
                self.publish_return_field_tileset_copies();
                owner.visible = (fade.bg_coeff(), fade.obj_coeff());
            }
            Phase::FieldReturn(returning) if callback_enabled => returning.vblank(self),
            _ => (),
        }
        self.native_fame_checker = Some(owner);
    }
    pub(super) fn native_fame_checker_help_effect(&mut self, effect: crate::help_system::Effect) {
        if let Some(owner) = &mut self.native_fame_checker {
            match &mut owner.phase {
                Phase::Active(scene) => scene.help_effect(effect, &self.help.renderer),
                Phase::ReturnCallback { video, .. } | Phase::ReturnBagLoader(video) => {
                    video.help_effect(effect, &self.help.renderer)
                }
                _ => (),
            }
        }
    }
    pub(super) fn native_fame_checker_help_commit(&mut self) {
        if self.help.video_state == 0 {
            return;
        }
        if let Some(owner) = &mut self.native_fame_checker {
            match &mut owner.phase {
                Phase::Active(scene) => scene.help_commit(&self.help.renderer),
                Phase::ReturnCallback { video, .. } | Phase::ReturnBagLoader(video) => {
                    video.help_commit(&self.help.renderer)
                }
                _ => (),
            }
        }
    }
    pub(super) fn draw_native_fame_checker_help(&self, fb: &mut FrameBuffer) -> bool {
        if self.help.video_state != 0 {
            if let Some(owner) = &self.native_fame_checker {
                if self.native_fame_checker_owns_video() {
                    owner.draw(fb);
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn native_fame_checker_owns_video(&self) -> bool {
        self.native_fame_checker.as_ref().is_some_and(|owner| {
            matches!(
                &owner.phase,
                Phase::Active(_) | Phase::ReturnCallback { .. } | Phase::ReturnBagLoader(_)
            )
        })
    }
    pub(super) fn fame_checker_field_coeffs(&self) -> Option<(u8, u8)> {
        match &self.native_fame_checker.as_ref()?.phase {
            Phase::Active(_) => None,
            Phase::FieldReturn(returning) => Some(returning.visible),
            _ => Some(self.native_fame_checker.as_ref()?.visible),
        }
    }
}
