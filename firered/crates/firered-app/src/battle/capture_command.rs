//! Live stock-ball calculation bridge. Printer/controller/Special animation
//! ownership is still separate; this does not certify the legacy movie.
use super::*;

impl Battle {
    pub(super) fn native_ball_outcome(&mut self, dex: &Pokedex, item: u16) -> firered_data::CatchOutcome {
        use firered_data::capture_native::{self, Input, Script};
        let first_type = self.enemy.type_ids.first().copied().unwrap_or(0);
        let status = match self.enemy_status {
            StatusCondition::None | StatusCondition::Confusion(_) => 0,
            StatusCondition::Sleep(n) => u32::from(n & 7),
            StatusCondition::Poison => if self.enemy_toxic_turns > 0 { 0x80 } else { 8 },
            StatusCondition::Burn => 0x10,
            StatusCondition::Freeze => 0x20,
            StatusCondition::Paralysis => 0x40,
        };
        // These existing call sites admit a normal wild/Safari throw. Ghost,
        // trainer and tutorial entries retain their separate owners. The live
        // prefix/global controller publication is not replaced by this bridge.
        let input = Input {
            item, flags: if self.safari { 0x80 } else { 0 }, exec: 0,
            attacker: 0, party_index: 0, party_count: self.party.len(),
            catch_rate: self.enemy_catch_rate_for(dex),
            safari_factor: self.safari_catch_factor as u8,
            level: self.enemy.level,
            types: [first_type, self.enemy.type_ids.get(1).copied().unwrap_or(first_type)],
            // FireRed has no MAP_TYPE_UNDERWATER. The portable command also
            // covers that admitted native query result independently.
            map_type: 0,
            caught: self.caught_species.iter().any(|s| s == &self.enemy.species),
            turn: self.battle_turn.saturating_sub(1).min(255) as u8,
            max_hp: self.enemy.max_hp, hp: self.enemy.hp, status,
        };
        let command = capture_native::execute(input, &mut self.native_capture_results, &mut self.rng)
            .expect("admitted stock ball calculation");
        match command.script {
            Script::Success => firered_data::CatchOutcome::Caught,
            Script::Shake => firered_data::CatchOutcome::BrokeOut(command.packet[1]),
            _ => unreachable!("special entry has its own controller owner"),
        }
    }
}
