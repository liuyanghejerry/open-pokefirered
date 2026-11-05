use super::*;

impl FireRedGame {
    /// battle_setup.c counts accepted field setup, before the transition.
    /// Safari, the old-man tutorial and Trainer Tower have no such writes.
    pub(super) fn record_wild_battle_start(&mut self) {
        self.game_stats.increment("GAME_STAT_TOTAL_BATTLES");
        self.game_stats.increment("GAME_STAT_WILD_BATTLES");
    }

    pub(super) fn record_trainer_battle_start(&mut self) {
        self.game_stats.increment("GAME_STAT_TOTAL_BATTLES");
        self.game_stats.increment("GAME_STAT_TRAINER_BATTLES");
    }

    /// Generation/repel checks precede this accepted Start*Battle boundary.
    /// The later CB2_InitBattle constructor consumes it without counting again.
    pub(super) fn queue_field_wild_battle(&mut self, pair: (String, u8), counted: bool) {
        self.pending_encounter = Some(pair);
        if counted { self.record_wild_battle_start(); }
    }
}
