//! Audio for single battles and field menus.

use super::*;

impl Battle {

    /// The sound requests this battle made since the last call, in the
    /// game's own event shape (M511) — the game feeds them to its `SfxBus`.
    pub fn take_sfx_requests(&mut self) -> Vec<crate::sfx::SfxRequest> {
        std::mem::take(&mut self.pending_sfx)
    }

    /// `HandleLowHpMusicChange` (src/battle_gfx_sfx_util.c:811-832): the
    /// *player's* own mon beeps while its healthbar sits in the red band, and
    /// the beep stops when the bar climbs back out — or when the battle ends
    /// (`BattleStopLowHpSound`, src/battle_main.c:1470, :3937). Only the red
    /// band beeps: a fainted mon's bar is *empty* (`HP_BAR_EMPTY`, a separate
    /// reading), so a faint never starts it. The enemy's side never beeps:
    /// the ROM only runs this from the player's controller.
    pub(super) fn sync_low_hp_sound(&mut self) {
        let red = firered_data::battle::hp_bar_level(self.player.hp, self.player.max_hp)
            == firered_data::battle::HpBarLevel::Red;
        if red && self.outcome.is_none() && !self.victory_music_started {
            if !self.low_hp_song {
                self.low_hp_song = true;
                self.pending_sfx
                    .push(crate::sfx::SfxRequest::loop_se(firered_data::sfx::SE_LOW_HEALTH));
            }
        } else if self.low_hp_song {
            self.low_hp_song = false;
            self.pending_sfx
                .push(crate::sfx::SfxRequest::stop_loop_se(firered_data::sfx::SE_LOW_HEALTH));
        }
    }

    pub(super) fn start_victory_music(&mut self, song: u16) {
        if self.victory_music_started { return; }
        self.victory_music_started=true;
        self.sync_low_hp_sound();
        self.pending_sfx.push(crate::sfx::SfxRequest::bgm(song));
    }

    /// The tray's exit cue. The ROM plays it *per ball*, when that ball's
    /// slide-off finishes (`Task_HidePartyStatusSummary` →
    /// `SpriteCB_SummaryBallIcon`, src/battle_interface.c:1428-1432, with pan
    /// `isOpponent ? SOUND_PAN_ATTACKER : SOUND_PAN_TARGET`); the port fires
    /// one per side as the slide starts — a documented approximation.
    pub(super) fn queue_tray_exit_se(&mut self, side: usize) {
        self.pending_sfx.push(crate::sfx::SfxRequest::panned(
            firered_data::sfx::SE_BALL_TRAY_EXIT,
            if side == 1 {
                crate::sfx::SOUND_PAN_ATTACKER
            } else {
                crate::sfx::SOUND_PAN_TARGET
            },
            crate::sfx::SfxSource::Battle,
        ));
    }

    /// `PlayCry_ByMode(species, pan, mode)` for the mon that side sent out
    /// (or lost): pushed onto the same queue the game drains into its bus.
    pub(super) fn queue_cry(&mut self, species: &str, mode: firered_data::cries::CryMode, pan: i8) {
        let source=self.studio_cry_sources.get(species).map(String::as_str).unwrap_or(species);
        let id = self.studio_cries.clip(source).map(|c| c.cry_id).unwrap_or(crate::sfx::NO_CRY);
        self.pending_sfx
            .push(crate::sfx::SfxRequest::cry(id, mode, pan));
    }

    /// `PlaySE12WithPanning(SE_FAINT, …)`: the faint cue pans to the side
    /// that went down (`SOUND_PAN_ATTACKER` = the player's, `…_TARGET` = the
    /// foe's; src/battle_controller_player.c:2263,
    /// src/battle_controller_opponent.c:1206).
    pub(super) fn queue_faint_se(&mut self, player_side: bool) {
        self.pending_sfx.push(crate::sfx::SfxRequest::panned(
            firered_data::sfx::SE_FAINT,
            if player_side {
                crate::sfx::SOUND_PAN_ATTACKER
            } else {
                crate::sfx::SOUND_PAN_TARGET
            },
            crate::sfx::SfxSource::Battle,
        ));
    }
}
