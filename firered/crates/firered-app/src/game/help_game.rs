//! HELP integration with the portable callbacks and original scene owners.
use super::*;
use crate::help_content::{self as content, ProgressFacts};
use crate::help_system::{Effect, Facts};

include!("help_game/center_map_ids.rs");

#[derive(Clone, Debug)]
pub(crate) struct HelpStartupSave {
    pub player_name: String,
    pub progress: ProgressFacts,
    pub known_bill: bool,
    pub seen_intro: bool,
}

impl FireRedGame {
    pub(crate) fn debug_help_owner(&self) -> serde_json::Value {
        let seen = self.help_startup_save.as_deref().map_or_else(
            || self.has_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO"),
            |save| save.seen_intro);
        serde_json::json!({"key":self.help_owner_key,"seen_intro_flag":seen,
            "startup_save_loaded":self.help_save_globals_loaded,"startup_owner":self.help_startup_save.is_some()})
    }
    pub(crate) fn load_cold_help_save_globals_once(&mut self) {
        if self.help_save_globals_loaded { return; }
        let save = self.save_slot.read_state_boxed();
        self.import_help_save_globals_ref(save.as_ref().map(|r| r.as_deref().map_err(String::as_str)));
    }

    pub(crate) fn import_help_save_globals(&mut self, save: Option<&Result<SaveState, String>>) {
        self.import_help_save_globals_ref(save.map(|r| r.as_ref().map_err(String::as_str)));
    }

    pub(crate) fn import_help_save_globals_ref(&mut self, save: Option<Result<&SaveState, &str>>) {
        self.help_save_globals_loaded = true;
        self.help.save_status = match save { None => 0, Some(Ok(_)) => 1, Some(Err(_)) => 2 };
        if let Some(Ok(save)) = save {
            self.text_speed = save.text_speed;
            self.frame_type = save.frame_type;
            self.button_mode = save.button_mode;
            self.battle_anim = save.battle_anim;
            self.battle_style_set = save.battle_style_set;
            self.sfx.set_sound_stereo(save.sound_stereo);
            let caught = self
                .pokedex
                .species_names_iter()
                .skip(1)
                .take(151)
                .filter(|name| save.dex_caught.iter().any(|c| c == *name))
                .count() as u16;
            let progress = ProgressFacts::from_flags(
                |flag| save.has_flag(flag),
                save.bag.count("TOWN_MAP") != 0,
                caught,
            );
            let known_bill = save.has_flag("FLAG_SYS_NOT_SOMEONES_PC");
            let seen_intro = save.has_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
            self.help_startup_save = Some(Box::new(HelpStartupSave {
                player_name: save.player_name.clone(),
                progress,
                known_bill,
                seen_intro,
            }));
        } else {
            self.help_startup_save = None;
            // `Sav2_ClearSetDefault()` (`src/save.c` / `src/title_screen.c:731`):
            // empty or corrupt save resets SaveBlock2 options to defaults.
            self.text_speed = 1;
            self.frame_type = 0;
            self.button_mode = 0;
            self.battle_anim = true;
            self.battle_style_set = false;
            self.sfx.set_sound_stereo(false);
        }
        crate::battle::set_user_frame_type(self.frame_type);
    }

    pub(crate) fn leave_help_startup_owner(&mut self) { self.help_startup_save = None; }

    #[cfg(target_os = "none")]
    pub(crate) fn release_title_cold_map_buffers(&mut self) {
        self.registry.prune_except(&[]);
    }

    pub(crate) fn enable_help_for_current_playback(&mut self) {
        // Recap callbacks retain HELP exclusion through the final palette
        // reveal, including the interval after gQuestLogState returns to0.
        self.help.enable(self.quest_log_playback.is_some());
    }
    /// The global hook runs after ReadKeys and before either game callback.
    /// The normal owner consumes this sound frame; suspended callbacks still
    /// execute MapMusicMain/SoundMain, but never advance RunTasks clocks.
    pub(crate) fn process_help_callback(&mut self, input: &InputState) -> bool {
        self.process_help_callback_with_play_time(input, true)
    }

    pub(crate) fn process_help_callback_with_play_time(&mut self, input: &InputState,
        play_time_running: bool) -> bool {
        let mut help_pressed = input.pressed_mask();
        if self.link.handshake.as_ref().is_some_and(|h| {
            h.kind == crate::link_session::HandshakeKind::UnionRoomDialog && h.frames >= 8
        }) {
            // In `UnionRoomDialog`, R/L initiates Union Room Chat instead of opening HELP.
            help_pressed &= !0x0300;
        }
        if self.help.video_state == 0 && (help_pressed & 0x0300) == 0 {
            self.help.in_help = 0;
            self.sfx.suspend_tasks(false);
            self.sfx.begin_frame();
            self.help_outer_sound_frame_started = true;
            if !self.pending_help_effects.is_empty() {
                self.apply_pending_help_effects();
            }
            return false;
        }
        let (progress, player_name, known_bill, saved_seen_intro): (ProgressFacts, &str, bool, bool) =
            if let Some(startup) = self.help_startup_save.as_deref() {
                (
                    startup.progress,
                    startup.player_name.as_str(),
                    startup.known_bill,
                    startup.seen_intro,
                )
            } else {
                let caught = self
                    .pokedex
                    .species_names_iter()
                    .skip(1)
                    .take(151)
                    .filter(|name| self.dex_caught.iter().any(|c| c == *name))
                    .count() as u16;
                let progress = ProgressFacts::from_flags(
                    |flag| self.has_flag(flag),
                    self.bag.count("TOWN_MAP") != 0,
                    caught,
                );
                (
                    progress,
                    self.player_name.as_str(),
                    self.has_flag("FLAG_SYS_NOT_SOMEONES_PC"),
                    self.has_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO"),
                )
            };
        let mut player_buf = [0xffu8; 32];
        let mut player_len = 0usize;
        let mut player_vec: Option<Vec<u8>> = None;
        for code in player_name
            .chars()
            .filter_map(LatinFont::code_char)
            .filter_map(|code| u8::try_from(code).ok())
        {
            if let Some(v) = &mut player_vec {
                v.push(code);
            } else if player_len + 1 < player_buf.len() {
                player_buf[player_len] = code;
                player_len += 1;
            } else {
                let mut v = player_buf[..player_len].to_vec();
                v.push(code);
                player_vec = Some(v);
            }
        }
        let player: &[u8] = if let Some(v) = &mut player_vec {
            v.push(0xff);
            v.as_slice()
        } else {
            player_buf[player_len] = 0xff;
            &player_buf[..=player_len]
        };
        self.help.renderer.set_vars(player, known_bill,
            content::common_text("gString_Bill").expect("HELP BILL label").encoded,
            content::common_text("gString_Someone").expect("HELP SOMEONE label").encoded);
        let remote_link_players = u8::from(self.link.owns_callback() || self.link.union_room_active);
        let facts = Facts { button_mode: self.button_mode, remote_link_players,
            suppress_volume_reduction: u8::from(self.sfx.help_volume_reduction_disabled()),
            save_status: self.help.save_status,
            saved_seen_intro, progress: &progress };
        let effects = self.help.callback(help_pressed, repeated_keys(), &facts);
        self.pending_help_effects.extend(effects);
        let suspended = self.help.video_state != 0;
        self.sfx.suspend_tasks(suspended);
        if suspended { self.sfx.begin_suspended_frame(); }
        else { self.sfx.begin_frame(); self.help_outer_sound_frame_started = true; }
        self.apply_pending_help_effects();
        if suspended {
            // PlayTimeCounter_Update and VBlank remain outside CallCallbacks.
            if play_time_running { self.tick_play_time(); }
            self.sfx.finish_suspended_frame();
        }
        suspended
    }

    pub(crate) fn finish_outer_sound_frame_if_unconsumed(&mut self) {
        if self.help_outer_sound_frame_started {
            self.help_outer_sound_frame_started = false;
            self.sfx.finish_frame();
        }
    }

    pub(super) fn apply_pending_help_effects(&mut self) {
        for effect in std::mem::take(&mut self.pending_help_effects) {
            self.native_fame_checker_help_effect(effect);
            match effect {
                Effect::StopSePlayer(player) => { self.sfx.stop_player(player); }
                Effect::PlaySe(song) => { self.sfx.play(song); }
                Effect::BgmVolume(volume) => self.sfx.set_bgm_volume(volume),
                Effect::SetSeenIntroFlag => {
                    let flag = "FLAG_SYS_SAW_HELP_SYSTEM_INTRO";
                    self.set_flag(flag);
                    if let Some(save) = &mut self.help_startup_save {
                        save.seen_intro = true;
                    }
                }
                // Fame consumes these video services above. Other owners
                // still use the independent HELP tile/text renderer below.
                // The software renderer owns independent HELP tile/text
                // state. Callback exclusion and the exact last underlay
                // implement restoration of portable display ownership;
                // these events are not a fabricated hardware register file.
                Effect::SaveCallbacks | Effect::SaveMapTiles | Effect::SaveMapGpuRegs
                | Effect::SaveMapTextColors | Effect::LoadHelpGraphics | Effect::EnableHelpDisplay
                | Effect::RestoreMapTiles | Effect::FillPalettesWithHelpBackdrop
                | Effect::RestoreMapTextColors | Effect::RestoreGpuRegs | Effect::RestoreCallbacks => {}
            }
        }
        self.native_fame_checker_help_commit();
    }

    fn field_help_context(&self) -> u8 {
        let name = self.map.name();
        let center = CENTER_MAP_IDS.iter().any(|id| GameMap::name_of_map_id(id) == Some(name));
        let indoors = matches!(GameMap::map_type(name), "MAP_TYPE_INDOOR" | "MAP_TYPE_SECRET_BASE");
        content::map_context(name, self.surfing, indoors, center,
            self.has_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS")) as u8
    }

    pub(super) fn set_help_context_for_map(&mut self) {
        self.help.r_toggle_disabled = 0;
        self.help.set_context(self.field_help_context());
    }

    /// Follow the current callback's context at the callback boundary, not
    /// every ReadKeys poll. Explicit script context overrides survive until
    /// a real scene/map transition or its explicit RestoreHelpContext.
    pub(crate) fn refresh_help_context(&mut self) {
        // HOF sets PC_MISC explicitly. ReturnToFieldLocal then sets the map
        // context; RestoreHelpContext runs after the rebuilt selector's reply.
        if self.native_fame_checker.is_some() || self.native_mail_view.is_some() || self.native_party_bag_parent.is_some() || self.native_mailbox_field_owned() || self.teachy_tv.is_some() || self.hall_of_fame_pc.is_some() || self.pc_menu.as_ref().is_some_and(|pc| pc.hof_return_wait)
            || self.pokedex_screen.is_some() || self.pokedex_return.is_some()
            || self.trainer_card.is_some() || self.trainer_card_return.is_some()
            || matches!(self.link.screen, Some(crate::link_session::LinkScreen::UnionRoomChat(_) | crate::link_session::LinkScreen::WirelessStatus(_)))
            || self.slot_machine_script_suspended() { return; }
        let plain_map_owner = self.new_game.is_none()
            && self.intro.is_none()
            && self.battle.is_none()
            && self.double_battle.is_none()
            && self.pc_menu.is_none()
            && self.menu.is_none()
            && self.name_entry.is_none()
            && self.caught_naming.is_none()
            && self.field_naming.is_none()
            && self.egg_hatch.is_none()
            && self.save_dialog.is_none();
        if plain_map_owner {
            let surf_suffix = if self.surfing { ":true" } else { ":false" };
            if self.help_owner_key.as_deref().is_some_and(|existing| {
                existing
                    .strip_prefix("map:")
                    .and_then(|rest| rest.strip_suffix(surf_suffix))
                    == Some(self.map.name())
            }) {
                return;
            }
        }
        let mut static_key: Option<&'static str> = None;
        let mut requested: Option<u8> = None;
        if self.new_game.is_some() || self.intro.is_some() {
            requested = Some(2);
            static_key = Some("new_game");
        }
        if let Some(battle) = &self.battle {
            let r = if battle.safari { 26 } else if battle.trainer_id.is_some() { 24 } else { 23 };
            requested = Some(r);
            static_key = Some(match r {
                26 => "battle:26",
                24 => "battle:24",
                _ => "battle:23",
            });
        }
        if self.double_battle.is_some() {
            requested = Some(25);
            static_key = Some("battle:25");
        }
        let mut dynamic_key: Option<String> = None;
        if let Some(pc) = &self.pc_menu {
            let bedroom = pc.kind == PcKind::Bedroom && !pc.nested;
            let r = if let Some(context) = pc.storage.as_ref().and_then(|storage| storage.help_owner_context()) { context }
                else if pc.summary { 6 }
                else if pc.page == 1 || (pc.kind == PcKind::Field && !pc.selecting) { 28 }
                else if pc.page == 2 { if bedroom { 33 } else { 29 } }
                else if bedroom { 32 } else { 27 };
            requested = Some(r);
            static_key = match r {
                3 => Some("naming"),
                6 => Some("pc:6"),
                11 => Some("pc:11"),
                27 => Some("pc:27"),
                28 => Some("pc:28"),
                29 => Some("pc:29"),
                30 => Some("pc:30"),
                31 => Some("pc:31"),
                32 => Some("pc:32"),
                33 => Some("pc:33"),
                _ => {
                    dynamic_key = Some(format!("pc:{r}"));
                    None
                }
            };
        }
        if let Some(menu) = &self.menu {
            use crate::battle::MenuState;
            let context = match menu.state {
                MenuState::Root => None,
                MenuState::Party | MenuState::MonMenu | MenuState::MailMenu { .. } | MenuState::ItemMenu { .. } => Some(5),
                MenuState::MoveChoice if menu.move_choice_list.is_empty() => Some(5),
                MenuState::Summary => Some(match menu.summary_page {
                    crate::summary::Page::Info => 6,
                    crate::summary::Page::Skills => 7,
                    crate::summary::Page::Moves | crate::summary::Page::MovesInfo => 8,
                }),
                MenuState::Bag | MenuState::PartyItem => Some(9),
                MenuState::Dex | MenuState::DexDetail | MenuState::DexArea | MenuState::DexCategory => Some(4),
                MenuState::Player => Some(10),
                MenuState::Option => Some(13),
                // These item/field overlays do not call SetHelpContext in
                // their original implementation; retain their caller.
                MenuState::TownMap => {
                    static_key = Some("retained:TownMap");
                    dynamic_key = None;
                    None
                }
                MenuState::Fame => {
                    static_key = Some("retained:Fame");
                    dynamic_key = None;
                    None
                }
                MenuState::MoveChoice => {
                    static_key = Some("retained:MoveChoice");
                    dynamic_key = None;
                    None
                }
            };
            if let Some(context) = context {
                requested = Some(context);
                dynamic_key = None;
                static_key = Some(match context {
                    4 => "menu:4",
                    5 => "menu:5",
                    6 => "menu:6",
                    7 => "menu:7",
                    8 => "menu:8",
                    9 => "menu:9",
                    10 => "menu:10",
                    _ => "menu:13",
                });
            }
        }
        let intro_naming = self.intro.as_ref().is_some_and(|intro| {
            intro.name_entry.is_some()
                && !matches!(intro.naming_transition, Some(IntroNamingTransition::Load { .. }))
        });
        if self.name_entry.is_some() || intro_naming
            || self.caught_naming.as_ref().and_then(|host| host.screen.help_context()).is_some()
            || self.field_naming.as_ref().and_then(|host| host.naming())
                .and_then(|naming| naming.help_context()).is_some()
            || self.egg_hatch.as_ref().and_then(|hatch| hatch.naming.as_ref())
                .and_then(|naming| naming.help_context()).is_some()
            || self.pc_menu.as_ref().is_some_and(|pc| pc.renaming.is_some()) {
            requested = Some(3);
            dynamic_key = None;
            static_key = Some("naming");
        }
        if self.save_dialog.is_some() {
            requested = Some(12);
            dynamic_key = None;
            static_key = Some("save");
        }
        if let Some(ks) = static_key {
            if self.help_owner_key.as_deref() == Some(ks) {
                return;
            }
        } else if dynamic_key.is_none() {
            let surf_suffix = if self.surfing { ":true" } else { ":false" };
            if self.help_owner_key.as_deref().is_some_and(|existing| {
                existing
                    .strip_prefix("map:")
                    .and_then(|rest| rest.strip_suffix(surf_suffix))
                    == Some(self.map.name())
            }) {
                return;
            }
        }
        let requested = requested.unwrap_or_else(|| self.field_help_context());
        let key = if let Some(ks) = static_key {
            ks.to_string()
        } else if let Some(dk) = dynamic_key {
            if self.help_owner_key.as_deref() == Some(dk.as_str()) {
                return;
            }
            dk
        } else {
            format!("map:{}:{}", self.map.name(), self.surfing)
        };
        if self.help_owner_key.as_deref() == Some(&key) { return; }
        let previous = self.help_owner_key.replace(key.clone());
        if previous.as_deref() == Some("menu:4") && key != "menu:4" {
            self.sfx.bgm_volume_max_enable_help_system_reduction();
        }
        if key == "menu:4" && previous.as_deref() != Some("menu:4") {
            self.sfx.set_bgm_volume_suppress_help_system_reduction(128);
        }
        if matches!(previous.as_deref(), Some("naming" | "save")) && !matches!(key.as_str(), "naming" | "save") {
            self.help.restore_context();
        } else {
            if matches!(key.as_str(), "naming" | "save") && self.help.context != u16::from(requested) {
                self.help.backup_context();
            }
            if key.starts_with("map:") { self.set_help_context_for_map(); }
            else if !key.starts_with("retained:") { self.help.set_context(requested); }
        }
    }
}

#[cfg(all(test, feature = "debug-server"))]
#[path = "../tests/help_game_integration_tests.rs"]
mod integration_tests;
