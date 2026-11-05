//! OpponentHandleChoosePokemon and GetMostSuitableMonToSwitchInto.
//!
//! Literal Gen III selection: fixed party slots, live (not candidate) attacker,
//! the current move in AI_CalcDmg, and the original u8 best-damage truncation.
//! The host supplies native battler IDs/positions, including absent slots.
use serde::{Deserialize, Serialize};

#[path = "opponent_switch_native.rs"]
pub mod native;
use native::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Move {
    pub id: u16,
    pub power: u8,
    pub kind: u8,
    pub effect: u8,
    pub target: u8,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct PartyMon {
    pub species: u16,
    pub hp: u16,
    pub types: [u8; 2],
    pub moves: [Move; 4],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Battler {
    pub species: u16,
    pub types: [u8; 2],
    pub ability: u8,
    pub hold_effect: u8,
    pub hold_param: u8,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Sp. Attack, Sp. Defense; native stage indices 0..12.
    pub stats: [u16; 4],
    pub stages: [u8; 4],
    pub status1: u32,
    pub status2: u32,
    pub status3: u32,
    pub flash_fire: bool,
    pub helping_hand: bool,
}
impl Default for Battler {
    fn default() -> Self {
        Self { species: 0, types: [0;2], ability: 0, hold_effect: 0, hold_param: 0,
            level: 1, hp: 0, max_hp: 1, stats: [1;4], stages: [6;4],
            status1: 0, status2: 0, status3: 0, flash_fire: false, helping_hand: false }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct State {
    pub party: [PartyMon; 6],
    pub battlers: [Battler; 4],
    /// gBattlerPositions: position of each physical battler ID.
    pub positions: [u8; 4],
    pub party_indexes: [u8; 4],
    pub pending: [u8; 4],
    pub ai_choice: [u8; 2],
    pub active: u8,
    pub absent: u8,
    pub battlers_count: u8,
    pub battle_type: u32,
    /// CountAliveMonsInBattle reads the global target, not AI_CalcDmg's argument.
    pub target: u8,
    pub weather: u16,
    pub side_status: [u16; 2],
    /// Badge 1 / 5 / 7 (native attack / defense / special stat boosts).
    pub badges: u8,
    pub current_move: Move,
    pub hitmarker: u32,
    pub damage: i32,
    pub move_power: u16,
    pub dynamic_power: u16,
    pub dynamic_type: u8,
    pub damage_multiplier: u8,
    pub critical_multiplier: u8,
    pub result_flags: u8,
    pub last_ability: u8,
}
impl Default for State {
    fn default() -> Self {
        Self { party: std::array::from_fn(|_| PartyMon::default()),
            battlers: std::array::from_fn(|_| Battler::default()), positions: [0,1,2,3],
            party_indexes: [0,0,1,1], pending: [6;4], ai_choice: [6;2],
            active: 1, absent: 12, battlers_count: 2, battle_type: BATTLE_TYPE_TRAINER,
            target: 0, weather: 0, side_status: [0;2], badges: 0,
            current_move: Move::default(), hitmarker: 0, damage: 0, move_power: 0,
            dynamic_power: 0, dynamic_type: 0, damage_multiplier: 1,
            critical_multiplier: 1, result_flags: 0, last_ability: 0 }
    }
}

impl State {
    fn at_position(&self, position: u8) -> usize {
        self.positions.iter().position(|&p|p == position).expect("native battler position")
    }
    fn double(&self) -> bool { self.battle_type & BATTLE_TYPE_DOUBLE != 0 }
    fn eligible(&self, i: usize, a: usize, b: usize) -> bool {
        self.party[i].species != 0 && self.party[i].hp != 0
            && self.party_indexes[a] as usize != i && self.party_indexes[b] as usize != i
            && self.pending[a] as usize != i && self.pending[b] as usize != i
    }

    /// Returns PARTY_SIZE (6) if the literal suitable-mon routine found none.
    pub fn suitable(&mut self, random: &mut impl FnMut() -> u16) -> u8 {
        let a = self.active as usize;
        if self.pending[a] != 6 { return self.pending[a]; }
        let (b, opponent) = if self.double() {
            let partner = self.at_position(self.positions[a] ^ 2);
            let b = if self.absent & (1 << partner) != 0 {a} else {partner};
            // The source uses bit 1, and treats its result as an ID, not position.
            let mut opponent = (random() & 2) as usize;
            if self.absent & (1 << opponent) != 0 {opponent ^= 2;}
            (b, opponent)
        } else { (a, self.at_position(0)) };
        let mut invalid = 0u8;
        while invalid != 0x3f {
            let mut best = 0u8;
            let mut pick = 6;
            for i in 0..6 {
                if self.eligible(i,a,b) && invalid & (1 << i) == 0 {
                    let mut score = 10u8;
                    // A monotyped opponent contributes BOTH native type slots.
                    for kind in self.battlers[opponent].types {
                        modulate_types(kind,self.party[i].types,&mut score);
                    }
                    if best < score {best=score;pick=i;}
                } else {invalid |= 1 << i;}
            }
            if pick == 6 {invalid=0x3f;} else {
                for mv in self.party[pick].moves {
                    if mv.id != 0 && self.type_calc(mv,a,opponent) & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                        return pick as u8;
                    }
                }
                invalid |= 1 << pick;
            }
        }
        self.dynamic_power=0; self.dynamic_type=0; self.damage_multiplier=1;
        self.result_flags=0; self.critical_multiplier=1;
        let mut best = 0u8;
        let mut pick = 6;
        for i in 0..6 {
            if !self.eligible(i,a,b) {continue;}
            for mv in self.party[i].moves {
                self.damage=0;
                // Power-zero status moves participate; only power ONE is skipped.
                if mv.id != 0 && mv.power != 1 {
                    self.ai_damage(a,opponent);
                    self.type_calc(mv,a,opponent);
                }
                if i32::from(best) < self.damage {
                    best=self.damage as u8;
                    pick=i as u8;
                }
            }
        }
        pick
    }

    /// The actual opponent controller, including the cached AI choice and
    /// its different last-resort scan (HP and active indices only).
    pub fn choose(&mut self, random: &mut impl FnMut() -> u16) -> u8 {
        let a=self.active as usize;
        let flank=(self.positions[a] >> 1) as usize;
        let mut pick=self.ai_choice[flank];
        if pick == 6 {
            pick=self.suitable(random);
            if pick == 6 {
                let l=self.at_position(1);
                let r=if self.double() {self.at_position(3)} else {l};
                pick=(0..6).find(|&i|self.party[i].hp != 0
                    && i != self.party_indexes[l] as usize && i != self.party_indexes[r] as usize)
                    .unwrap_or(6) as u8;
            }
        } else {self.ai_choice[flank]=6;}
        self.pending[a]=pick;
        pick
    }

    pub fn type_calc(&mut self, mv: Move, attacker: usize, defender: usize) -> u8 {
        self.type_calc_flags(mv, attacker, defender, 0, false)
    }

    /// Cmd_typecalc retains the script's flags between Pursuit intercepts.
    /// TypeCalc (the AI service above) instead starts with a fresh local byte.
    pub fn script_type_calc(&mut self, attacker: usize, defender: usize) {
        let mut mv = self.current_move;
        if self.dynamic_type != 0 { mv.kind = self.dynamic_type & 63; }
        self.result_flags = self.type_calc_flags(mv, attacker, defender, self.result_flags, true);
    }

    fn type_calc_flags(&mut self, mv: Move, attacker: usize, defender: usize, mut flags: u8, script: bool) -> u8 {
        if mv.id == MOVE_STRUGGLE {return if script {flags}else{0};}
        let d=&self.battlers[defender];
        if self.battlers[attacker].types.contains(&mv.kind) {
            self.damage=self.damage.wrapping_mul(15)/10;
        }
        if d.ability == ABILITY_LEVITATE && mv.kind == TYPE_GROUND {
            flags |= MOVE_RESULT_MISSED | MOVE_RESULT_DOESNT_AFFECT_FOE;
        } else {
            for &[attack,defend,multiplier] in &TYPE_EFFECTIVENESS {
                if attack == TYPE_ENDTABLE {break;}
                if attack == TYPE_FORESIGHT {
                    if d.status2 & STATUS2_FORESIGHT != 0 {break;}
                    continue;
                }
                if attack == mv.kind {
                    if defend == d.types[0] {modulate_damage(&mut self.damage,multiplier,mv.power,&mut flags);}
                    if defend == d.types[1] && d.types[0] != d.types[1] {
                        modulate_damage(&mut self.damage,multiplier,mv.power,&mut flags);
                    }
                }
            }
        }
        let charging=!(mv.effect == EFFECT_SOLAR_BEAM && self.weather & B_WEATHER_SUN != 0)
            && matches!(mv.effect,EFFECT_SKULL_BASH | EFFECT_RAZOR_WIND | EFFECT_SKY_ATTACK
                | EFFECT_SOLAR_BEAM | EFFECT_SEMI_INVULNERABLE | EFFECT_BIDE)
            && self.hitmarker & HITMARKER_CHARGING != 0;
        if d.ability == ABILITY_WONDER_GUARD && (script || flags & MOVE_RESULT_MISSED == 0) && !charging
            && (flags & MOVE_RESULT_SUPER_EFFECTIVE == 0
                || flags & (MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE)
                    == MOVE_RESULT_SUPER_EFFECTIVE | MOVE_RESULT_NOT_VERY_EFFECTIVE)
            && mv.power != 0 {flags |= MOVE_RESULT_MISSED;}
        flags
    }
}

fn modulate_types(kind:u8, types:[u8;2], score:&mut u8) {
    for &[attack,defend,multiplier] in &TYPE_EFFECTIVENESS {
        if attack == TYPE_ENDTABLE {break;}
        if attack == TYPE_FORESIGHT {continue;}
        if attack == kind {
            if defend == types[0] {*score=(u16::from(*score)*u16::from(multiplier)/10) as u8;}
            if defend == types[1] && types[0] != types[1] {*score=(u16::from(*score)*u16::from(multiplier)/10) as u8;}
        }
    }
}
fn modulate_damage(damage:&mut i32,multiplier:u8,power:u8,flags:&mut u8) {
    *damage=damage.wrapping_mul(i32::from(multiplier))/10;
    if *damage == 0 && multiplier != 0 {*damage=1;}
    match multiplier {
        0 => {*flags |= MOVE_RESULT_DOESNT_AFFECT_FOE;
            *flags &= !(MOVE_RESULT_NOT_VERY_EFFECTIVE | MOVE_RESULT_SUPER_EFFECTIVE);},
        5 | 20 if power != 0 && *flags & MOVE_RESULT_NO_EFFECT == 0 => {
            let (own,other)=if multiplier == 5 {(MOVE_RESULT_NOT_VERY_EFFECTIVE,MOVE_RESULT_SUPER_EFFECTIVE)}
                else {(MOVE_RESULT_SUPER_EFFECTIVE,MOVE_RESULT_NOT_VERY_EFFECTIVE)};
            if *flags & other != 0 {*flags &= !other;} else {*flags |= own;}
        },
        _=>{},
    }
}

#[path = "opponent_switch_damage.rs"]
mod damage;
#[cfg(test)]
#[path = "opponent_switch_tests.rs"]
mod tests;
