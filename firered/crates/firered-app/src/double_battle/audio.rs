//! Audio for double battles.

use super::*;

/// `ShouldPlayNormalMonCry` (src/battle_gfx_sfx_util.c:1045-1061): a mon
/// with no status and better than the yellow band gets its own cry.
pub(super) fn should_play_normal(b: &DoubleBattler) -> bool {
    firered_data::cries::should_play_normal(
        b.mon.hp,
        b.mon.max_hp,
        firered_data::cries::has_major_status(b.status),
    )
}

/// `PlayCry_ReleaseDouble`'s species argument: the cry-table id, with the
/// bus's out-of-table stand-in for a species the table cannot name.
pub(super) fn cry_id(species: &str) -> u16 {
    firered_data::cries::cry(species)
        .map(|c| c.cry_id)
        .unwrap_or(crate::sfx::NO_CRY)
}

impl DoubleBattle {

    /// `HandleLowHpMusicChange` for a double battle's two player battlers
    /// (src/battle_gfx_sfx_util.c:811-832): the beep starts when a bar reaches
    /// the red band and *neither* partner is already beeping, and the doubles
    /// branch only stops it once neither partner is red — "`else if
    /// (IsDoubleBattle() && !gBattleSpritesDataPtr->battlerData[battlerId ^
    /// BIT_FLANK].lowHpSong) m4aSongNumStop(SE_LOW_HEALTH)`". The battle's end
    /// silences it either way (`BattleStopLowHpSound`, battle_main.c:1470).
    pub(super) fn sync_low_hp_sound(&mut self) {
        use firered_data::battle::HpBarLevel;
        let over = matches!(self.phase, DPhase::Done);
        for slot in 0..2 {
            let mon = &self.player[slot].mon;
            let red = !over
                && firered_data::battle::hp_bar_level(mon.hp, mon.max_hp) == HpBarLevel::Red;
            let partner = self.low_hp_song[1 - slot];
            if red {
                if !self.low_hp_song[slot] {
                    if !partner {
                        self.pending_sfx.push(crate::sfx::SfxRequest::loop_se(
                            firered_data::sfx::SE_LOW_HEALTH,
                        ));
                    }
                    self.low_hp_song[slot] = true;
                }
            } else if self.low_hp_song[slot] {
                self.low_hp_song[slot] = false;
                if !partner {
                    self.pending_sfx.push(crate::sfx::SfxRequest::stop_loop_se(
                        firered_data::sfx::SE_LOW_HEALTH,
                    ));
                }
            }
        }
    }

    /// `Task_PlayCryWhenReleasedFromBall`'s doubles half
    /// (src/pokeball.c:706-770 with `PlayCry_ReleaseDouble`,
    /// src/sound.c:349-361): each released mon cries in its doubles mode
    /// (`CRY_MODE_DOUBLES` for a healthy one, `CRY_MODE_WEAK_DOUBLES`
    /// otherwise — `ShouldPlayNormalMonCry`, src/battle_gfx_sfx_util.c:
    /// 1045-1061). Side 0 is the player's pair (pan −25), side 1 the foes'
    /// (+25), the same signs the singles send-out uses. The pair's *second*
    /// cry (the mon's own mode, once the first is through) is scheduled for
    /// [`SECOND_CRY_FRAMES`] send-out frames later.
    pub(super) fn queue_sendout_cries(&mut self, side: usize) {
        let (pair, pan) = if side == 0 {
            (&self.player, -25i8)
        } else {
            (&self.enemy, 25i8)
        };
        for battler in pair.iter() {
            let mode = match should_play_normal(&battler) {
                true => firered_data::cries::CryMode::Doubles,
                false => firered_data::cries::CryMode::WeakDoubles,
            };
            let id = self.studio_cries.clip(self.studio_cry_sources.get(&battler.mon.species).map(String::as_str).unwrap_or(&battler.mon.species)).map(|c|c.cry_id).unwrap_or(crate::sfx::NO_CRY);
            self.pending_sfx
                .push(crate::sfx::SfxRequest::cry(id, mode, pan));
        }
        self.pending_second_cry[side] = Some(SECOND_CRY_FRAMES);
    }

    /// The released pair's own cry, once the doubles cry has finished
    /// (`Task_PlayCryWhenReleasedFromBall` state 32: `CRY_MODE_NORMAL` /
    /// `CRY_MODE_WEAK`, src/pokeball.c:745-770).
    pub(super) fn queue_second_cries(&mut self, side: usize) {
        let (pair, pan) = if side == 0 {
            (&self.player, -25i8)
        } else {
            (&self.enemy, 25i8)
        };
        for battler in pair.iter() {
            let mode = match should_play_normal(&battler) {
                true => firered_data::cries::CryMode::Normal,
                false => firered_data::cries::CryMode::Weak,
            };
            let id = self.studio_cries.clip(self.studio_cry_sources.get(&battler.mon.species).map(String::as_str).unwrap_or(&battler.mon.species)).map(|c|c.cry_id).unwrap_or(crate::sfx::NO_CRY);
            self.pending_sfx
                .push(crate::sfx::SfxRequest::cry(id, mode, pan));
        }
    }

    /// The sound requests made since the last call (M554) — the game drains
    /// them into its bus.
    pub fn take_sfx_requests(&mut self) -> Vec<crate::sfx::SfxRequest> {
        std::mem::take(&mut self.pending_sfx)
    }
}
