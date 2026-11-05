//! Native opponent-controller choices use six stable party IDs, not bench order.
use super::*;
use crate::battle::opponent_switch::{native_battler, native_move, native_party};
use firered_data::opponent_switch::{self as native, native as n};

#[cfg(test)]
#[derive(serde::Serialize)]
pub(super) struct ChoiceTrace {
    input: native::State,
    output: native::State,
    chosen: u8,
    mode: u8,
    random: Option<u16>,
    before_rng: u32,
    after_rng: u32,
}

impl DoubleBattle {
    pub(super) fn opponent_switch_state(&self, dex: &Pokedex, slot: usize) -> native::State {
        assert_eq!(self.enemy_bench.len(), self.enemy_bench_slots.len(), "enemy party ownership");
        let mut state = native::State {
            active: battler_index(Side::Enemy, slot) as u8,
            battlers_count: 4,
            battle_type: n::BATTLE_TYPE_TRAINER | n::BATTLE_TYPE_DOUBLE,
            absent: self.native_absent.iter().enumerate().fold(0, |bits, (id, &absent)| bits | (u8::from(absent) << id)),
            target: self.native_global_target,
            party_indexes: [self.slot_party_index[0] as u8, self.enemy_party_slots[0],
                self.slot_party_index[1] as u8, self.enemy_party_slots[1]],
            pending: [6, self.enemy_switch_pending[0], 6, self.enemy_switch_pending[1]],
            ai_choice: self.enemy_ai_choice,
            current_move: native_move(dex, self.current_move.as_deref().unwrap_or("NONE")),
            hitmarker: self.native_switch_hitmarker,
            ..native::State::default()
        };
        for active in 0..2 {
            state.party[self.enemy_party_slots[active] as usize] =
                native_party(dex, &self.enemy[active].outgoing_party_mon());
        }
        for (mon, &id) in self.enemy_bench.iter().zip(&self.enemy_bench_slots) {
            state.party[id as usize] = native_party(dex, mon);
        }
        for id in 0..4 {
            let (side, flank) = battler_at(id);
            let b = self.battler(side, flank);
            let projected = &mut state.battlers[id];
            *projected = native_battler(dex, &b.mon, &b.stages, b.status);
            projected.status2 = if b.foresight { n::STATUS2_FORESIGHT } else { 0 };
            projected.status3 = if b.charge != 0 { n::STATUS3_CHARGED_UP } else { 0 }
                | if b.mud_sport { n::STATUS3_MUDSPORT } else { 0 }
                | if b.water_sport { n::STATUS3_WATERSPORT } else { 0 };
            projected.flash_fire = b.flash_fire;
            projected.helping_hand = b.helping_hand;
        }
        state.weather = match self.weather {
            1 => if self.weather_permanent { 5 } else { 1 },
            2 => if self.weather_permanent { 96 } else { 32 },
            3 => if self.weather_permanent { 24 } else { 8 },
            4 => 128,
            _ => 0,
        };
        state.side_status = std::array::from_fn(|side|
            u16::from(self.reflect[side] != 0) * n::SIDE_STATUS_REFLECT
                | u16::from(self.light_screen[side] != 0) * n::SIDE_STATUS_LIGHTSCREEN);
        state.badges = u8::from(self.badges.atk) | u8::from(self.badges.def) << 1
            | u8::from(self.badges.sp_atk) << 2;
        if !self.trick_allowed { state.battle_type |= n::BATTLE_TYPE_BATTLE_TOWER; }
        state
    }

    fn native_opponent_choice(&mut self, dex: &Pokedex, slot: usize, controller: bool) -> (native::State, u8) {
        let mut state = self.opponent_switch_state(dex, slot);
        #[cfg(test)]
        let input = state.clone();
        #[cfg(test)]
        let before_rng = self.rng.state();
        #[cfg(test)]
        let mut random = None;
        let mut draw = || {
            let value = self.rng.next(65536) as u16;
            #[cfg(test)]
            { random = Some(value); }
            value
        };
        let chosen = if controller { state.choose(&mut draw) } else { state.suitable(&mut draw) };
        #[cfg(test)]
        self.opponent_choice_trace.push(ChoiceTrace {
            input, output: state.clone(), chosen, mode: u8::from(!controller), random,
            before_rng, after_rng: self.rng.state(),
        });
        (state, chosen)
    }

    /// AI_TrySwitchOrUseItem's generic selection and its own fallback. Unlike
    /// OpponentHandleChoosePokemon's fallback, this scan excludes both pending IDs.
    pub(super) fn pick_switch_in(&mut self, dex: &Pokedex, slot: usize) -> Option<usize> {
        let (state, mut chosen) = self.native_opponent_choice(dex, slot, false);
        if chosen == 6 {
            chosen = (0..6).find(|&i| state.party[i].hp != 0
                && !self.enemy_party_slots.contains(&(i as u8))
                && !self.enemy_switch_pending.contains(&(i as u8))).unwrap_or(6) as u8;
        }
        self.enemy_bench_slots.iter().position(|&id| id == chosen)
    }

    /// The real controller consumes an AI cache or makes a fresh native choice.
    /// HasNoMonsToSwitch's admission precedes it; no chooser runs for an empty side.
    pub(super) fn choose_enemy_replacement(&mut self, dex: &Pokedex, slot: usize) -> Option<usize> {
        if !self.enemy_bench.iter().any(|m| m.hp != 0 && !m.is_egg) { return None; }
        let (state, chosen) = self.native_opponent_choice(dex, slot, true);
        self.enemy_switch_pending = [state.pending[1], state.pending[3]];
        self.enemy_ai_choice = state.ai_choice;
        self.enemy_bench_slots.iter().position(|&id| id == chosen)
    }

    /// SwitchInAnim clears pending before entry effects. Keep the outgoing row,
    /// including zero HP, so fixed party IDs and the six-ball tray remain intact.
    pub(super) fn install_enemy_from_bench(&mut self, slot: usize, offset: usize, baton: bool) {
        self.update_party_order_on_switch(super::forced_switch::Selection {
            side: Side::Enemy, slot, reserve: offset,
        });
        let outgoing = self.enemy[slot].outgoing_party_mon();
        let incoming = std::mem::replace(&mut self.enemy_bench[offset], outgoing);
        std::mem::swap(&mut self.enemy_party_slots[slot], &mut self.enemy_bench_slots[offset]);
        self.enemy_switch_pending[slot] = 6;
        self.install_battler(Side::Enemy, slot, DoubleBattler::switch_in(incoming), baton);
    }

    /// Cmd_forcerandomswitch: raw Random() % PARTY_SIZE with rejection of
    /// both occupied party IDs, empty slots, eggs and fainted records.
    fn forced_switch_party(&self, side: Side) -> ([bool; 6], [u8; 2]) {
        let usable_mon = |m: &Mon| m.hp != 0 && !m.is_egg
            && !m.species.is_empty() && m.species != "NONE";
        let mut usable = [false; 6];
        let active = match side {
            Side::Player => {
                for (i, mon) in self.player_party.iter().enumerate().take(6) {
                    usable[i] = usable_mon(mon);
                }
                self.slot_party_index.map(|i| i as u8)
            }
            Side::Enemy => {
                for (&i, mon) in self.enemy_bench_slots.iter().zip(&self.enemy_bench) {
                    usable[usize::from(i)] = usable_mon(mon);
                }
                self.enemy_party_slots
            }
        };
        // Live members override stale party HP, while bench IDs stay physical.
        for (slot, &i) in active.iter().enumerate() {
            usable[usize::from(i)] = usable_mon(&self.battler(side, slot).mon);
        }
        (usable, active)
    }

    pub(super) fn random_forced_replacement(&mut self, side: Side) -> Option<usize> {
        use firered_data::battle::forced_switch::{sample_reserve, Party};
        let (usable, active) = self.forced_switch_party(side);
        let slot = sample_reserve(Party { usable: &usable, active: &active },
            || self.rng.next(65536) as u16)?;
        self.forced_reserve_offset(side, slot)
    }

    pub(super) fn select_forced_replacement(&mut self, side: Side,
        attacker_level: u8, target_level: u8) -> Option<usize> {
        use firered_data::battle::forced_switch::{select, Outcome, Party};
        let (usable, active) = self.forced_switch_party(side);
        let result = select(attacker_level, target_level,
            Some(Party { usable: &usable, active: &active }),
            || self.rng.next(65536) as u16);
        let Outcome::Party(slot) = result else { return None; };
        self.forced_reserve_offset(side, slot)
    }

    fn forced_reserve_offset(&self, side: Side, slot: u8) -> Option<usize> {
        match side {
            Side::Player => Some(usize::from(slot)),
            Side::Enemy => self.enemy_bench_slots.iter().position(|&id| id == slot),
        }
    }

    pub(super) fn enemy_party_in_original_order(&self) -> Vec<Mon> {
        let mut party: Vec<_> = self.enemy.iter().enumerate()
            .map(|(i, b)| (self.enemy_party_slots[i], b.outgoing_party_mon()))
            .chain(self.enemy_bench_slots.iter().copied().zip(self.enemy_bench.iter().cloned())).collect();
        party.sort_by_key(|&(id, _)| id);
        party.into_iter().map(|(_, mon)| mon).collect()
    }

    /// Legacy unit-fixture admission is explicit; production never reconstructs
    /// identity from a species/name or silently repairs a mutated roster.
    #[cfg(test)]
    pub(crate) fn admit_test_enemy_bench(&mut self, mons: Vec<Mon>) {
        self.enemy_bench_slots = (0..6).filter(|i| !self.enemy_party_slots.contains(i)).take(mons.len()).collect();
        assert_eq!(self.enemy_bench_slots.len(), mons.len());
        self.enemy_bench = mons;
    }
    #[cfg(test)]
    pub(crate) fn admit_test_enemy(&mut self, mon: Mon) {
        let slot = (0..6).find(|id| !self.enemy_party_slots.contains(id) && !self.enemy_bench_slots.contains(id))
            .expect("six enemy party slots");
        self.enemy_bench.push(mon);
        self.enemy_bench_slots.push(slot);
    }
}
