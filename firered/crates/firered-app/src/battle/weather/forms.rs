//! Forecast writes the battle types when its script is admitted; the visible
//! form changes only at the animation's graphics callback. Neither is saved.
use super::super::{Battle, Step};
use super::flow::Phase;
use firered_data::{
    castform::{self, Form},
    Mon,
};

#[derive(Clone, Copy, Debug)]
pub(super) struct Change {
    pub actor: usize,
    pub form: Form,
    pub previous: Form,
}

pub(in super::super) struct Runtime {
    pub(super) forms: [Form; 2],
    pub(super) party_types: [Vec<u8>; 2],
    pub(in super::super) active: Option<Effect>,
}

impl Runtime {
    pub(in super::super) fn new(player: &Mon, enemy: &Mon) -> Self {
        Self {
            forms: [Form::Normal; 2],
            party_types: [player.type_ids.clone(), enemy.type_ids.clone()],
            active: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub(super) weather: u8,
    pub(super) caption: String,
    pub(super) string_id: u16,
    pub(super) caption_wait: u8,
    pub(super) cursor: usize,
    pub(super) end: usize,
    pub(super) change: Option<Change>,
    pub(super) phase: Phase,
}

impl Effect {
    pub(super) fn scan() -> Self {
        Self {
            weather: 0,
            caption: String::new(),
            string_id: 0,
            caption_wait: 0,
            cursor: 0,
            end: 2,
            change: None,
            phase: Phase::Scan,
        }
    }
    fn one(change: Change) -> Self {
        Self {
            change: Some(change),
            cursor: 2,
            phase: Phase::FormStart,
            ..Self::scan()
        }
    }
}

impl Battle {
    pub(in super::super) fn single_form(&self, id: usize) -> Form {self.weather_forms.forms[id]}
    pub(in super::super) fn set_single_form(&mut self, id: usize, form: Form) {self.weather_forms.forms[id] = form;}
    pub(crate) fn single_weather_projection(&self) -> serde_json::Value {
        serde_json::json!({"weather":self.weather,"effective":self.eff_weather(),"turn":self.battle_turn,
            "forms":self.weather_forms.forms.map(|f| f as u8),
            "active":self.weather_forms.active.as_ref().map(|e|serde_json::json!({
                "phase":format!("{:?}",e.phase),"cursor":e.cursor,
                "actor":e.change.map(|c|c.actor),"form":e.change.map(|c|c.form as u8)}))})
    }

    pub(in super::super) fn reset_single_form(&mut self, player: bool) {
        let id = usize::from(!player);
        self.weather_forms.forms[id] = Form::Normal;
        self.weather_forms.party_types[id] = if player { &self.player } else { &self.enemy }
            .type_ids
            .clone();
    }

    pub(in super::super) fn restore_enemy_form_types(&self, mon: &mut Mon) {
        mon.type_ids.clone_from(&self.weather_forms.party_types[1]);
    }

    pub(super) fn prepare_single_castform(&mut self, id: usize) -> Option<Change> {
        let mon = if id == 0 { &self.player } else { &self.enemy };
        let first = mon.type_ids.first().copied().unwrap_or(0);
        let types = [first, mon.type_ids.get(1).copied().unwrap_or(first)];
        let weather = match self.weather {
            1 => 7,
            2 => 0x60,
            3 => 0x18,
            4 => 0x80,
            _ => 0,
        };
        let form = castform::data_change(
            mon.species == "CASTFORM" && mon.ability.as_deref() == Some("FORECAST") && mon.hp != 0,
            types,
            weather,
            self.weather_has_effect(),
        )?;
        let previous = self.weather_forms.forms[id];
        let mon = if id == 0 {
            &mut self.player
        } else {
            &mut self.enemy
        };
        mon.type_ids = vec![form.type_id(); 2];
        Some(Change {
            actor: id,
            form,
            previous,
        })
    }

    pub(super) fn next_single_castform(&mut self, effect: &mut Effect) -> Option<Change> {
        while effect.cursor < effect.end {
            let id = effect.cursor;
            effect.cursor += 1;
            if let Some(change) = self.prepare_single_castform(id) {
                return Some(change);
            }
        }
        None
    }

    pub(super) fn admit_single_entry_weather(&mut self, player: bool) -> Option<Effect> {
        if (if player {
            self.player.hp
        } else {
            self.enemy.hp
        }) == 0
        {
            return None;
        }
        if let Some(caption) = self.entry_weather_for(player) {
            return Some(Effect {
                weather: self.weather,
                caption,
                string_id: match self.weather {
                    1 => 193,
                    2 => 331,
                    _ => 308,
                },
                phase: Phase::Pause(32),
                ..Effect::scan()
            });
        }
        let ability = if player {
            self.player.ability.as_deref()
        } else {
            self.enemy.ability.as_deref()
        };
        let change = match ability {
            Some("FORECAST") => self.prepare_single_castform(usize::from(!player)),
            Some("CLOUD_NINE" | "AIR_LOCK") => {
                (0..2).find_map(|id| self.prepare_single_castform(id))
            }
            _ => None,
        }?;
        Some(Effect::one(change))
    }

    pub(in super::super) fn single_forecast_steps(&mut self, steps: &mut Vec<Step>) {
        if let Some(change) = (0..2).find_map(|id| self.prepare_single_castform(id)) {
            steps.push(Step::SingleWeather(Box::new(Effect::one(change))));
            steps.push(Step::SingleForecast);
        }
    }

    /// Synchronous rule callers share the type rule, without a second game loop.
    pub(in super::super) fn single_forecast_immediate(&mut self, steps: &mut Vec<Step>) {
        for id in 0..2 {
            if let Some(change) = self.prepare_single_castform(id) {
                self.weather_forms.forms[id] = change.form;
                steps.push(Step::ShowText(self.single_castform_caption(id)));
            }
        }
    }

    pub(super) fn single_castform_caption(&self, id: usize) -> String {
        format!(
            "{} transformed!",
            if id == 0 {
                self.player.display_name().to_string()
            } else {
                self.foe_name()
            }
        )
    }

    pub(in super::super) fn single_weather_move_caption(
        &mut self,
        caption: &str,
        steps: &mut Vec<Step>,
    ) {
        if self.live_strike_execution {
            steps.push(Step::SingleWeather(Box::new(Effect {
                caption: caption.into(),
                caption_wait: 64,
                string_id: match self.weather {
                    1 => 232,
                    2 => 240,
                    3 => 237,
                    _ => 243,
                },
                phase: Phase::WeatherCaption,
                ..Effect::scan()
            })));
        } else {
            steps.push(Step::ShowText(caption.into()));
            self.single_forecast_immediate(steps);
        }
    }

    pub(in super::super) fn single_switchin_effects(
        &mut self,
        player: bool,
        steps: &mut Vec<Step>,
    ) {
        if let Some(effect) = self.admit_single_entry_weather(player) {
            steps.push(Step::SingleWeather(Box::new(effect)));
            // Cmd_switchineffects repeats ON_SWITCHIN after each script return.
            steps.push(Step::SingleEntryEffects { player });
        } else {
            steps.extend(
                self.switchin_other_ability_texts(player)
                    .into_iter()
                    .map(Step::ShowText),
            );
            if (if player {
                self.player.ability.as_deref()
            } else {
                self.enemy.ability.as_deref()
            }) == Some("INTIMIDATE")
            {
                steps.extend(self.intimidate_drop(player).into_iter().map(Step::ShowText));
            }
            self.single_entry_items(player, steps);
            steps.push(Step::RecordSingleSwitchHp { player });
        }
    }

    pub(in super::super) fn begin_single_initial_effects(&mut self) {
        self.record_single_switch_hp();
        self.refresh_quick_claw_flags();
        let p = self.turn_order_speed(true);
        let e = self.turn_order_speed(false);
        let player_first = p > e || p == e && self.rng.next(2) == 0;
        let order = [player_first, !player_first];
        let mut steps = Vec::new();
        if self.map_weather_line.take().is_some() {
            let (string_id, caption) = match self.weather {
                1 => (272, "It is raining."),
                2 => (241, "The sunlight is strong."),
                3 => (273, "A sandstorm is raging."),
                _ => (244, "Hail continues to fall."),
            };
            steps.push(Step::SingleWeather(Box::new(Effect {
                weather: self.weather,
                caption: caption.into(),
                string_id,
                caption_wait: 64,
                cursor: 2,
                phase: Phase::WeatherCaption,
                ..Effect::scan()
            })));
            steps.push(Step::SingleInitialEntry { cursor: 0, order });
        } else {
            self.single_initial_effects(0, order, &mut steps);
        }
        if steps.is_empty() {
            self.prompt();
            self.phase = super::super::BattlePhase::Menu;
        } else {
            self.play_steps(steps);
        }
    }

    pub(in super::super) fn single_initial_effects(
        &mut self,
        mut cursor: u8,
        order: [bool; 2],
        steps: &mut Vec<Step>,
    ) {
        // TryDoEventsBeforeFirstTurn: ON_SWITCHIN in speed order (once per
        // holder), Intimidate/Trace in ID order, then items in that speed order.
        loop {
            match cursor {
                0 | 1 => {
                    if let Some(effect) = self.admit_single_entry_weather(order[cursor as usize]) {
                        steps.push(Step::SingleWeather(Box::new(effect)));
                    }
                }
                2 | 3 => {
                    let player = cursor == 2;
                    let mon = if player { &self.player } else { &self.enemy };
                    if mon.hp != 0 && mon.ability.as_deref() == Some("INTIMIDATE") {
                        steps.extend(self.intimidate_drop(player).into_iter().map(Step::ShowText));
                    }
                }
                4 | 5 => steps.extend(
                    self.switchin_other_ability_texts(cursor == 4)
                        .into_iter()
                        .map(Step::ShowText),
                ),
                6 | 7 => self.single_entry_items(order[(cursor - 6) as usize], steps),
                _ => return,
            }
            cursor += 1;
            if !steps.is_empty() {
                steps.push(Step::SingleInitialEntry { cursor, order });
                return;
            }
        }
    }
}
