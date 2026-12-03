//! START-menu card CB2 ownership and CB2_ReturnToFieldWithOpenMenu.
use super::*;
use crate::fade::{FadeColor, PaletteFade as NativeFade};
use crate::trainer_card_data::{CardData, CardInput, CardStats, PlayTime};

pub(super) struct TrainerCardFieldReturn {
    /// -1: dispatch, 0..4: Local, 5: fade/wait task, 6: new menu task state0.
    pub state: i8,
    pub drawing_menu: bool,
    pub fade: Option<NativeFade>,
}

impl FireRedGame {
    /// field_specials.c:UpdateTrainerCardPhotoIcons. Capture the party now;
    /// future party changes must not alter the printed six-icon photograph.
    pub(super) fn update_trainer_card_photo_icons(&mut self) {
        for slot in 0..6 {
            let species = self.party.get(slot).map_or(0, |mon| {
                let species = if mon.species_or_egg() == "EGG" { 412 }
                    else { self.pokedex.native_species_id(&mon.species).unwrap_or(0) };
                if species == 201 {
                    let pid = mon.personality;
                    let letter = (((pid & 0x0300_0000) >> 18)
                        | ((pid & 0x0003_0000) >> 12)
                        | ((pid & 0x0000_0300) >> 6) | (pid & 3)) % 28;
                    30_000 + letter as u16
                } else { species }
            });
            self.vars.set(&format!("VAR_TRAINER_CARD_MON_ICON_{}", slot + 1), species);
        }
        self.vars.set("VAR_TRAINER_CARD_MON_ICON_TINT_IDX", self.vars.get("VAR_0x8004"));
    }

    /// StickerManGetBragFlags writes three scratch variables as well as its
    /// return value. HOF/wins truncate to u16; only the egg count is capped.
    pub(super) fn sticker_man_brag_flags(&mut self) -> u16 {
        let values = [self.game_stats.get("GAME_STAT_ENTERED_HOF") as u16,
            self.game_stats.get("GAME_STAT_HATCHED_EGGS").min(65_535) as u16,
            self.game_stats.get("GAME_STAT_LINK_BATTLE_WINS") as u16];
        for (slot, value) in values.iter().enumerate() {
            self.vars.set(&format!("VAR_0x800{}", slot + 4), *value);
        }
        values.iter().enumerate().fold(0, |flags, (bit, &value)| flags | (u16::from(value != 0) << bit))
    }

    /// ShowPlayerTrainerCard snapshots the card at the field handoff, not
    /// when A initially starts the field fade. Local TIME is read separately.
    pub(crate) fn generated_trainer_card(&self) -> CardData {
        let caught = firered_data::pokedex_screen::DexFlags::from_names(&self.dex_seen, &self.dex_caught).caught;
        CardData::generate(CardInput {
            player_name: self.player_name.clone(),
            female: self.player_female,
            trainer_id: self.trainer_id,
            money: self.money,
            play_time: PlayTime::from_frames(self.play_frames),
            has_pokedex: self.has_flag("FLAG_SYS_POKEDEX_GET"),
            national_dex_enabled: self.national_dex_enabled(),
            caught_national: caught,
            badges: std::array::from_fn(|i| {
                // trainer_card.c reads FlagGet, independently of the trainer
                // defeat bit. Retain old spellings of this same flag without
                // inferring an award from defeated leaders.
                let flag = format!("FLAG_BADGE{:02}_GET", i + 1);
                let lower = format!("badge{:02}_get", i + 1);
                let hidden = format!("hidden:{flag}");
                self.flags.get(&flag) == Some(true)
                    || self.story_flags.iter().any(|value| value == &flag || value == &lower || value == &hidden)
            }),
            stats: CardStats {
                entered_hof: self.game_stats.get("GAME_STAT_ENTERED_HOF"),
                first_hof_play_time: self.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME"),
                link_battle_wins: self.game_stats.get("GAME_STAT_LINK_BATTLE_WINS"),
                link_battle_losses: self.game_stats.get("GAME_STAT_LINK_BATTLE_LOSSES"),
                pokemon_trades: self.game_stats.get("GAME_STAT_POKEMON_TRADES"),
                berry_crush_points: self.game_stats.get("GAME_STAT_BERRY_CRUSH_POINTS"),
                union_room_battles: self.game_stats.get("GAME_STAT_NUM_UNION_ROOM_BATTLES"),
            },
            easy_chat_profile: std::array::from_fn(|i| self.easy_chat_profile.get(i).cloned().unwrap_or_default()),
            stickers: ["VAR_HOF_BRAG_STATE", "VAR_EGG_BRAG_STATE", "VAR_LINK_WIN_BRAG_STATE"].map(|name| self.vars.get(name)),
            mon_icon_tint: self.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"),
            mon_species: std::array::from_fn(|i| self.vars.get(&format!("VAR_TRAINER_CARD_MON_ICON_{}", i + 1))),
            berries_picked: self.berry_picking_best,
            jumps_in_row: self.pokemon_jump_best,
        })
        .with_stamps(
            if self.saved_wonder_card_valid() {
                self.mystery_gift
                    .as_ref()
                    .map(|g| g.stamps())
                    .unwrap_or_default()
            } else {
                Vec::new()
            },
            if self.saved_wonder_card_valid() {
                self.mystery_gift
                    .as_ref()
                    .filter(|g| {
                        g.card().card_type()
                            == firered_data::mystery_gift_native::CARD_TYPE_STAMP
                    })
                    .map(|g| g.card().max_stamps())
                    .unwrap_or(0)
            } else {
                0
            },
        )
    }

    pub(super) fn begin_trainer_card(&mut self) {
        self.trainer_card_entry = None;
        if let Some(menu) = &mut self.menu {
            menu.state = crate::battle::MenuState::Player;
            menu.menu_entry = None;
        }
        self.trainer_card = Some(Box::new(crate::trainer_card::TrainerCard::new(self.generated_trainer_card())));
    }

    pub(super) fn trainer_card_callback_owned(&self) -> bool {
        self.trainer_card.is_some()
            || self.trainer_card_return.as_ref().is_some_and(|returning| returning.state < 5)
    }

    pub(super) fn tick_trainer_card_owner(&mut self, input: &InputState) {
        if self.trainer_card_return.is_some() {
            self.tick_trainer_card_return();
            return;
        }
        let Some(mut card) = self.trainer_card.take() else { return; };
        card.tick(input, self.play_frames);
        let mut closed = false;
        for effect in card.take_effects() {
            match effect {
                crate::trainer_card::Effect::HelpContext(context) => self.help.set_context(context as u8),
                crate::trainer_card::Effect::PlaySe(song) => { self.sfx.play(song); }
                crate::trainer_card::Effect::ReturnToField => {
                    self.trainer_card_return = Some(TrainerCardFieldReturn { state: -1, drawing_menu: false, fade: None });
                    closed = true;
                }
            }
        }
        if !closed { self.trainer_card = Some(card); }
    }

    pub(super) fn trainer_card_vblank(&mut self) {
        if let Some(card) = &mut self.trainer_card { card.vblank(); }
    }

    fn tick_trainer_card_return(&mut self) {
        let Some(mut returning) = self.trainer_card_return.take() else { return; };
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
                if let Some(menu) = &mut self.menu { menu.begin_trainer_card_return(); }
                returning.drawing_menu = true;
                self.trainer_card_return = Some(returning);
                return;
            }
            3 => {
                let ready = self.menu.as_mut().map_or(true, |menu| menu.trainer_card_return_draw_step());
                if !ready {
                    self.trainer_card_return = Some(returning);
                    return;
                }
                if let Some(menu) = &mut self.menu { menu.finish_trainer_card_return_draw(); }
                returning.fade = Some(NativeFade::begin(0, 16, 0, FadeColor::Black, false));
            }
            _ => {}
        }
        returning.state += 1;
        self.trainer_card_return = Some(returning);
    }

    pub(super) fn trainer_card_field_coeffs(&self) -> Option<(u8, u8)> {
        self.trainer_card_entry.as_ref().or_else(|| self.trainer_card_return.as_ref().and_then(|returning| returning.fade.as_ref()))
            .map(|fade| (fade.bg_coeff(), fade.obj_coeff()))
    }

    pub(super) fn trainer_card_return_input_locked(&self) -> bool {
        self.trainer_card_return.as_ref().is_some_and(|returning| returning.state >= 5)
    }

    pub(super) fn tick_trainer_card_field_fade(&mut self) {
        if let Some(fade) = &mut self.trainer_card_entry { fade.tick(); }
        if let Some(returning) = &mut self.trainer_card_return {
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
                self.trainer_card_return = None;
            }
        }
    }
}

#[cfg(test)]
#[path = "trainer_card_game/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "trainer_card_game/customization_tests.rs"]
mod customization_tests;
