//! Weather for single battles and field menus.

use super::*;

mod forms;
mod flow;
mod pictures;
pub(super) use forms::{Effect, Runtime};

#[cfg(test)]
mod tests;

/// Ability damage modifiers not covered inside calc_damage_ctx (which
/// already handles GUTS and the pinch family): HUGE_POWER/PURE_POWER ×2
/// attack, HUSTLE ×1.5 attack (its -20 accuracy is applied at the roll),
/// THICK_FAT halves fire/ice hits, MARVEL_SCALE ×1.5 defense while statused.
/// The line the field pass prints each turn the weather holds
/// (`gRainContinuesStringIds` / `gSandstormHailContinuesStringIds`,
/// src/battle_message.c:922-946, and `BattleScript_SunlightContinues`).
pub(crate) fn weather_continues_line(weather: u8) -> Option<&'static str> {
    match weather {
        1 => Some("Rain continues to fall."),
        2 => Some("The sunlight is strong."),
        3 => Some("The sandstorm rages."),
        4 => Some("Hail continues to fall."),
        _ => None,
    }
}

/// The weather's own farewell (`gSandstormHailEndStringIds`, src/battle_message.c:
/// 931-935, `BattleScript_RainContinuesOrEnds` and `BattleScript_SunlightFaded`).
pub(crate) fn weather_ended_line(weather: u8) -> &'static str {
    match weather {
        1 => "The rain stopped.",
        2 => "The sunlight faded.",
        3 => "The sandstorm subsided.",
        4 => "The hail stopped.",
        _ => "The weather cleared out!",
    }
}

impl Battle {

    /// `WEATHER_HAS_EFFECT` (include/battle_util.h:49): CLOUD_NINE / AIR_LOCK
    /// on *either* side of the field switches every weather effect off.
    pub(super) fn weather_has_effect(&self) -> bool {
        !(self.player.hp!=0&&abilities::suppresses_weather(self.player.ability.as_deref()))
            && !(self.enemy.hp!=0&&abilities::suppresses_weather(self.enemy.ability.as_deref()))
    }

    /// The weather as the *effects* read it: zeroed while a suppressive
    /// ability holds the field. The raw state and its timer are untouched, so
    /// the weather comes back the moment the suppressor leaves.
    pub(super) fn eff_weather(&self) -> u8 {
        if self.weather_has_effect() {
            self.weather
        } else {
            0
        }
    }

    /// ABILITYEFFECT_ON_SWITCHIN, the weather half (battle_util.c:1748-1774):
    /// DRIZZLE / SAND_STREAM / DROUGHT fill the field and stay — the ROM arms
    /// no timer for the B_WEATHER_*_PERMANENT bits. Returns the announcement.
    pub(super) fn entry_weather_for(&mut self, is_player: bool) -> Option<String> {
        let mon = if is_player { &self.player } else { &self.enemy };
        if let Some((weather, turns, line)) = firered_data::studio_abilities::entry_weather(mon) {
            // Re-entered switchineffects must not restart an authored timed
            // weather that this same callback just installed.
            if self.weather == weather && (self.weather_permanent || self.weather_turns == turns) { return None; }
            self.weather = weather;
            self.weather_turns = turns;
            self.weather_permanent = turns == 0;
            return Some(line);
        }
        let (ability, name) = if is_player {
            (self.player.ability.clone(), self.player.display_name().to_string())
        } else {
            (self.enemy.ability.clone(), self.foe_name())
        };
        let w = abilities::entry_weather(ability.as_deref());
        // The ROM only asks for the PERMANENT bit: an already-permanent sky is
        // left alone, while a timed one (a RAIN_DANCE earlier) is upgraded —
        // the timer is dropped in favour of the permanent flag.
        if w == 0 || (self.weather == w && self.weather_permanent) {
            return None;
        }
        self.weather = w;
        self.weather_turns = 0;
        self.weather_permanent = true;
        Some(match w {
            1 => format!("{name}'s DRIZZLE made it rain!"),
            2 => format!("{name}'s DROUGHT intensified the sun's rays!"),
            _ => format!("{name}'s SAND STREAM whipped up a sandstorm!"),
        })
    }

    /// Current battle weather, before weather-suppressing abilities are applied.
    pub fn current_weather(&self) -> u8 { self.weather }

    /// Set environmental weather before the opening abilities run.
    pub fn set_map_weather(&mut self, weather: u8) {
        if !(1..=4).contains(&weather) { return; }
        self.weather = weather;
        self.weather_turns = 0;
        self.weather_permanent = true;
        self.map_weather_line = weather_continues_line(weather).map(str::to_string);
    }

    /// ENDTURN_ABILITIES — RAIN_DISH has no animation in its script.
    pub(super) fn ent_rain_dish(&mut self,player:bool,steps:&mut Vec<Step>) {
        steps.extend(self.authored_turn_end_steps(player));
        let mon = if player { &mut self.player } else { &mut self.enemy };
        if let Some(t) = firered_data::studio_abilities::heal_event_with_status(mon, "turn_end_heal",Some(if player { self.player_status } else { self.enemy_status })) {
            steps.push(Step::ShowText(t));
        }
        let stages = if player { &mut self.player_stages } else { &mut self.enemy_stages };
        for text in firered_data::studio_abilities::stat_event(mon, stages, "turn_end_stat") {
            steps.push(Step::StatChange { is_player_target: player, text });
        }
        let mon=if player {&self.player}else {&self.enemy};
        let heal=abilities::rain_dish_heal(mon.ability.as_deref(),self.eff_weather(),mon.max_hp);
        self.queue_endturn_heal(player,heal,1,steps);
    }

    /// ENDTURN_RAIN / SANDSTORM / SUN / HAIL (battle_util.c:626-700): a
    /// *timed* weather counts down; DRIZZLE / SAND_STREAM / DROUGHT carry the
    /// PERMANENT bit and skip the timer entirely.
    pub(super) fn ent_weather_timer(&mut self, steps: &mut Vec<Step>) {
        let push_continues = |this: &Self, line: &'static str, steps: &mut Vec<Step>| {
            if this.live_endturn_execution {
                steps.push(Step::ArmSingleEndTurnWeather {
                    weather: this.weather,
                    caption: line,
                });
            } else {
                steps.push(Step::ShowText(line.into()));
            }
        };
        if self.weather_permanent {
            // Permanent weather never ticks down, but the field pass still
            // announces it (battle_util.c:640-652 is the branch outside the
            // duration check).
            if let Some(line) = weather_continues_line(self.weather) {
                push_continues(self, line, steps);
            }
            return;
        }
        if self.weather_turns > 0 {
            self.weather_turns -= 1;
            if self.weather_turns == 0 {
                let line = weather_ended_line(self.weather);
                self.weather = 0;
                steps.push(Step::ShowText(line.into()));
            } else if let Some(line) = weather_continues_line(self.weather) {
                push_continues(self, line, steps);
            }
        }
    }

    /// The damaging weathers under WEATHER_HAS_EFFECT — the ROM's
    /// BattleScript_DamagingWeatherContinues (data/battle_scripts_1.s:3158-3180)
    /// walks gBattlerByTurnOrder, so one call per battler in strike order does
    /// the same.
    pub(super) fn ent_weather_chip(&mut self, pokedex: &Pokedex, is_player: bool, steps: &mut Vec<Step>) {
        if !is_player && self.ghost_concealed { return; }
        if matches!(self.eff_weather(), 3 | 4) {
    let (hp, max_hp, type_ids, ability) = if is_player {
        (self.player.hp, self.player.max_hp, self.player.type_ids.clone(),
         self.player.ability.clone())
    } else {
        (self.enemy.hp, self.enemy.max_hp, self.enemy.type_ids.clone(),
         self.enemy.ability.clone())
    };
    let weather = self.eff_weather();
    let immune = weather == 3
        && (type_ids.iter().any(|t| {
            matches!(pokedex.type_name(*t), Some("TYPE_ROCK" | "TYPE_GROUND" | "TYPE_STEEL"))
        })
            // `Cmd_weatherdamage`'s SAND_VEIL arm (:7225): the ability's bearer
            // shrugs the sandstorm off whatever its types are.
            || ability.as_deref() == Some("SAND_VEIL"))
        || weather == 4
            && type_ids.iter().any(|t| pokedex.type_name(*t) == Some("TYPE_ICE"));
    if hp > 0 && !immune {
        let dmg = (max_hp / 16).max(1);
        let new_hp = hp.saturating_sub(dmg);
        if is_player {
            self.player.hp = new_hp;
        } else {
            self.enemy.hp = new_hp;
        }
        // `BattleScript_DamagingWeatherLoop`'s `datahpupdate BS_ATTACKER`
        // (:3172-3173).
        // SKIP_DMG_TRACK: this residual does not fill Bide.
        // STRINGID_PKMNBUFFETEDBYSANDSTORM / STRINGID_PKMNPELTEDBYHAIL
        // (src/battle_message.c:156-157): the weather's own line, not the
        // seed's — this used to read "is felled by the seed!".
        steps.push(Step::Chip {
            is_player,
            damage: dmg,
            text: if weather == 4 {
                "is pelted by HAIL!".into()
            } else {
                "is buffeted by the sandstorm!".into()
            },
        });
        if new_hp == 0 {
            steps.push(Step::Faint { enemy_fainted: !is_player });
        }
    }
        }
    }
}
