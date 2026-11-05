//! Naming CB2 ownership when synchronous keyboard drawing spans VBlank.
use super::{FireRedGame, InputState, Instant};

impl FireRedGame {
    pub(super) fn pc_naming_owns_callback(&self) -> bool {
        self.pc_menu
            .as_ref()
            .and_then(|pc| pc.storage.as_ref())
            .is_some_and(|storage| storage.naming_owns_callback())
    }

    fn naming_callback_in_progress(&self) -> bool {
        self.caught_naming
            .as_ref()
            .is_some_and(|host| host.screen.callback_in_progress())
            || self
                .field_naming
                .as_ref()
                .and_then(|host| host.naming())
                .is_some_and(|naming| naming.callback_in_progress())
            || self
                .egg_hatch
                .as_ref()
                .and_then(|scene| scene.naming.as_ref())
                .is_some_and(|naming| naming.callback_in_progress())
            || self
                .pc_menu
                .as_ref()
                .and_then(|pc| pc.storage.as_ref())
                .is_some_and(|storage| storage.naming_callback_in_progress())
    }

    pub(super) fn tick_pc_naming_owner(&mut self, input: &InputState) {
        let mut pc = self.pc_menu.take().expect("PC naming owns CB2");
        let closing = pc.storage.as_mut().unwrap().tick(input, 0, self);
        debug_assert!(!closing, "naming returns to storage before LOG OFF");
        self.pc_menu = Some(pc);
    }

    pub(super) fn finish_naming_callback_frame(&mut self) {
        if self.naming_callback_in_progress() {
            self.sfx.finish_interrupted_callback_frame();
        } else {
            self.tick_play_time();
            self.sfx.finish_frame();
        }
    }

    /// Called before ReadKeys in both standalone Game and Title's game shell.
    /// No new CB1/HELP/field task runs while the old naming CB2 is unfinished.
    pub(crate) fn resume_naming_callback(&mut self) -> bool {
        if !self.naming_callback_in_progress() {
            return false;
        }
        self.advance_vblank_rng();
        self.sfx.begin_suspended_frame();
        let idle = InputState::new();
        if self.caught_naming.is_some() {
            self.tick_caught_naming(&idle);
        } else if self.field_naming.is_some() {
            self.tick_field_naming(&idle);
        } else if self.egg_hatch_owns_callback() {
            self.tick_egg_hatch_owner(&idle);
        } else {
            self.tick_pc_naming_owner(&idle);
        }
        self.finish_naming_callback_frame();
        self.refresh_help_context();
        self.last_frame = Instant::now();
        true
    }
}
