//! START Pokédex handoff and CB2_ReturnToFieldWithOpenMenu.
use super::*;
use crate::fade::{FadeColor, PaletteFade as NativeFade};

pub(super) struct PokedexFieldReturn {
    pub state: i8,
    pub drawing_menu: bool,
    pub fade: Option<NativeFade>,
    pub visible: (u8, u8),
}

impl FireRedGame {
    pub(super) fn begin_pokedex_screen(&mut self) {
        use firered_data::{pokedex_screen::{Snapshot, DexFlags}, pokedex_area::AreaContext};
        self.pokedex_entry = None;
        self.game_stats.increment("GAME_STAT_CHECKED_POKEDEX");
        // The field callback cleans its windows before changing CB2. The
        // screen's own LoadResources runs on the following callback.
        self.dialogue = None;
        self.multichoice = None;
        if let Some(menu) = &mut self.menu {
            menu.state = crate::battle::MenuState::Dex;
            menu.menu_entry = None;
        }
        let unlocked_sevii = ["ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN"]
            .iter().enumerate().fold(0, |mask, (bit, name)| {
                mask | (u8::from(self.has_flag(&format!("FLAG_WORLD_MAP_{name}_ISLAND"))) << bit)
            });
        let starter = starter_species_by_id(self.vars.get("VAR_STARTER_MON")).unwrap_or("BULBASAUR");
        self.pokedex_screen = Some(Box::new(crate::pokedex_screen::PokedexScreen::new(Snapshot {
            flags: DexFlags::from_names(&self.dex_seen, &self.dex_caught),
            national: self.national_dex_enabled(),
            personalities: self.dex_personalities,
            female: self.player_female,
            button_mode: self.button_mode,
            areas: AreaContext {
                unlocked_sevii,
                altering_cave: self.vars.get("VAR_ALTERING_CAVE_WILD_SET"),
                starter_species: self.pokedex.native_species_id(starter).unwrap_or(1),
                roamer_map_section: self.roamer.as_ref().filter(|r| r.active)
                    .and_then(|r| firered_data::quest_log::native_map_section(&r.location)),
            },
        })));
    }

    pub(super) fn pokedex_callback_owned(&self) -> bool {
        self.pokedex_screen.is_some()
            || self.pokedex_return.as_ref().is_some_and(|returning| returning.state < 5)
    }

    pub(super) fn tick_pokedex_owner(&mut self, input: &InputState) {
        if self.pokedex_return.is_some() {
            self.tick_pokedex_return();
            return;
        }
        let Some(mut card) = self.pokedex_screen.take() else { return; };
        card.tick(input);
        let mut closed = false;
        for effect in card.take_effects() {
            match effect {
                crate::pokedex_screen::Effect::HelpContext(context) => self.help.set_context(context),
                crate::pokedex_screen::Effect::PlaySe(song) => { self.sfx.play(song); }
                crate::pokedex_screen::Effect::Cry(species) => { self.sfx.cry_no_ducking_rs(&species, 0); }
                crate::pokedex_screen::Effect::BgmVolume { volume, suppress_help_reduction } => {
                    if suppress_help_reduction {
                        self.sfx.set_bgm_volume_suppress_help_system_reduction(volume);
                    } else {
                        self.sfx.bgm_volume_max_enable_help_system_reduction();
                    }
                }
                crate::pokedex_screen::Effect::ReturnToField => {
                    self.pokedex_return = Some(PokedexFieldReturn {
                        state: -1, drawing_menu: false, fade: None, visible: (16, 16),
                    });
                    closed = true;
                }
            }
        }
        if !closed { self.pokedex_screen = Some(card); }
    }

    pub(super) fn pokedex_vblank(&mut self) {
        if let Some(card) = &mut self.pokedex_screen { card.vblank(); }
        if let Some(fade) = &self.pokedex_entry {
            self.pokedex_entry_visible = (fade.bg_coeff(), fade.obj_coeff());
        }
        if let Some(returning) = &mut self.pokedex_return {
            if let Some(fade) = &returning.fade {
                returning.visible = (fade.bg_coeff(), fade.obj_coeff());
            }
        }
    }

    fn tick_pokedex_return(&mut self) {
        let Some(mut returning) = self.pokedex_return.take() else { return; };
        match returning.state {
            0 => {
                let map = self.map.name().to_string();
                self.reset_field_sprites();
                self.run_map_script_now(&map, "on_resume");
                self.recreate_field_object_sprites();
                self.run_map_script_now(&map, "on_return_to_field");
                self.init_field_camera_helper();
                self.seed_return_ground_effects();
                self.camera_locked = false;
                self.center_camera();
                self.camera.update(0.0);
            }
            2 => {
                self.tileset_anim_counters.clear();
                self.set_help_context_for_map();
            }
            3 if !returning.drawing_menu => {
                // FieldCB_ReturnToFieldOpenStartMenu returns FALSE and replaces
                // gFieldCallback2; DoDrawStartMenu begins next callback.
                if let Some(menu) = &mut self.menu { menu.begin_pokedex_return(); }
                returning.drawing_menu = true;
                self.pokedex_return = Some(returning);
                return;
            }
            3 => {
                let ready = self.menu.as_mut().is_some_and(|menu| menu.trainer_card_return_draw_step());
                if !ready {
                    self.pokedex_return = Some(returning);
                    return;
                }
                if let Some(menu) = &mut self.menu { menu.finish_trainer_card_return_draw(); }
                returning.fade = Some(NativeFade::begin(0, 16, 0, FadeColor::Black, false));
                // BeginNormalPaletteFade's first transfer is immediate.
                returning.visible = (16, 16);
            }
            _ => {}
        }
        returning.state += 1;
        self.pokedex_return = Some(returning);
    }

    pub(super) fn pokedex_field_coeffs(&self) -> Option<(u8, u8)> {
        if self.pokedex_entry.is_some() { return Some(self.pokedex_entry_visible); }
        self.pokedex_return.as_ref().map(|returning| returning.visible)
    }

    pub(super) fn pokedex_return_input_locked(&self) -> bool {
        self.pokedex_return.as_ref().is_some_and(|returning| returning.state >= 5)
    }

    pub(super) fn tick_pokedex_field_fade(&mut self) {
        if let Some(fade) = &mut self.pokedex_entry { fade.tick(); }
        if let Some(returning) = &mut self.pokedex_return {
            if returning.state == 5 {
                if returning.fade.as_ref().is_none_or(|fade| !fade.active()) {
                    // Task_WaitFadeAndCreateStartMenuTask checks BEFORE the
                    // field's palette update, then recreates task80. Its new
                    // state0 is another callback which does not read input.
                    returning.state = 6;
                } else if let Some(fade) = &mut returning.fade {
                    fade.tick();
                }
            } else if returning.state == 6 {
                self.pokedex_return = None;
            }
        }
    }

    pub(super) fn debug_pokedex_screen(&self) -> serde_json::Value {
        serde_json::json!({
            "entry": self.pokedex_entry.as_ref().map(|f| serde_json::json!({
                "bg": f.bg_coeff(), "obj": f.obj_coeff(), "active": f.active(),
                "visible_bg": self.pokedex_entry_visible.0,
                "visible_obj": self.pokedex_entry_visible.1})),
            "national_magic": self.national_dex_magic,
            "national_enabled": self.national_dex_enabled(),
            "dex_personalities": {
                "unown": self.dex_personalities.unown,
                "spinda": self.dex_personalities.spinda,
            },
            "screen": self.pokedex_screen.as_ref().map(|s| s.debug_state()),
            "return": self.pokedex_return.as_ref().map(|r| serde_json::json!({
                "state": r.state, "drawing_menu": r.drawing_menu,
                "visible_bg": r.visible.0, "visible_obj": r.visible.1,
                "fade": r.fade.as_ref().map(|f| serde_json::json!({
                    "bg": f.bg_coeff(), "obj": f.obj_coeff(), "active": f.active()}))})),
        })
    }
}

#[cfg(test)]
#[path = "../tests/pokedex_game_tests.rs"]
mod tests;
