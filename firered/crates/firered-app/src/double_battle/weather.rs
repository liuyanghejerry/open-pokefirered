//! Weather callbacks and Forecast share the actual battle banks. Entry,
//! weather moves and HandleFaintedMonActions each retain their own return.
use super::{
    battler_at, battler_index, Action, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side,
};
use crate::{game::BattleLearnPage, move_anim::MoveAnim};
use firered_data::{
    castform::{self, Form},
    MoveData,
};

mod flow;
mod pictures;

#[derive(Clone, Copy)]
struct Change {
    actor: usize,
    form: Form,
    previous: Form,
}

pub(super) struct WeatherEffect {
    holder: usize,
    weather: u8,
    caption: String,
    cursor: usize,
    end: usize,
    change: Option<Change>,
    phase: flow::Phase,
    after_entry: Option<(Side, usize)>,
    pub(super) finish_move: bool,
    move_name: Option<String>,
    substitute: bool,
}

impl WeatherEffect {
    fn scan(holder: usize) -> Self {
        Self {
            holder,
            weather: 0,
            caption: String::new(),
            cursor: 0,
            end: 4,
            change: None,
            phase: flow::Phase::Scan,
            after_entry: None,
            finish_move: false,
            move_name: None,
            substitute: false,
        }
    }
    fn one(change: Change) -> Self {
        Self {
            change: Some(change),
            cursor: 4,
            phase: flow::Phase::FormStart,
            ..Self::scan(change.actor)
        }
    }
}

impl DoubleBattle {
    fn prepare_castform(&mut self, id: usize) -> Option<Change> {
        let (side, slot) = battler_at(id);
        let b = self.battler(side, slot);
        let first = b.mon.type_ids.first().copied().unwrap_or(0);
        let types = [first, b.mon.type_ids.get(1).copied().unwrap_or(first)];
        let weather = match self.weather {
            1 => 7,
            2 => 0x60,
            3 => 0x18,
            4 => 0x80,
            _ => 0,
        };
        let form = castform::data_change(
            b.mon.species == "CASTFORM"
                && b.mon.ability.as_deref() == Some("FORECAST")
                && b.mon.hp != 0,
            types,
            weather,
            self.weather_has_effect(),
        )?;
        let previous = b.castform_form;
        self.battler_mut(side, slot).mon.type_ids = vec![form.type_id(); 2];
        Some(Change {
            actor: id,
            form,
            previous,
        })
    }

    fn next_castform(&mut self, effect: &mut WeatherEffect) -> Option<Change> {
        while effect.cursor < effect.end {
            let id = effect.cursor;
            effect.cursor += 1;
            if let Some(change) = self.prepare_castform(id) {
                return Some(change);
            }
        }
        None
    }

    fn admit_entry_weather(&mut self, side: Side, slot: usize) -> Option<WeatherEffect> {
        if !self.battler(side, slot).alive() {
            return None;
        }
        let before = self.messages.len();
        self.set_entry_weather(side, slot);
        if self.messages.len() > before {
            let caption = self.messages.split_off(before).join("\n");
            return Some(WeatherEffect {
                weather: self.weather,
                caption,
                phase: flow::Phase::Pause(32),
                ..WeatherEffect::scan(battler_index(side, slot))
            });
        }
        let ability = self.battler(side, slot).mon.ability.as_deref();
        let change = match ability {
            Some("FORECAST") => self.prepare_castform(battler_index(side, slot)),
            Some("CLOUD_NINE" | "AIR_LOCK") => (0..4).find_map(|id| self.prepare_castform(id)),
            _ => None,
        }?;
        Some(WeatherEffect::one(change))
    }

    /// Synchronous rule callers use the same scan; real Game owns the pages.
    pub(super) fn entry_weather(&mut self, side: Side, slot: usize) {
        if let Some(effect) = self.admit_entry_weather(side, slot) {
            self.apply_weather_immediate(effect);
        }
    }

    pub(super) fn start_weather_on_entry(
        &mut self,
        side: Side,
        slot: usize,
        resume_entry: bool,
    ) -> bool {
        if !self.live_action_callbacks {
            self.entry_weather(side, slot);
            return false;
        }
        let Some(mut effect) = self.admit_entry_weather(side, slot) else {
            return false;
        };
        effect.after_entry = resume_entry.then_some((side, slot));
        self.start_weather_page(effect, None);
        true
    }

    pub(super) fn poll_forecast(&mut self) -> bool {
        while let Some(change) = (0..4).find_map(|id| self.prepare_castform(id)) {
            let effect = WeatherEffect::one(change);
            if self.live_action_callbacks {
                self.start_weather_page(effect, None);
                return false;
            }
            self.apply_weather_immediate(effect);
        }
        true
    }

    pub(super) fn start_weather_move(&mut self, action: &Action, mv: &MoveData, text: &str) {
        if !self.live_action_callbacks {
            self.queue_move_animation(action, action.side, action.slot, mv);
            self.messages.push(text.into());
            self.apply_weather_immediate(WeatherEffect::scan(battler_index(
                action.side,
                action.slot,
            )));
            return;
        }
        let position = self
            .messages
            .len()
            .checked_sub(1)
            .expect("weather move attack string");
        let effect = WeatherEffect {
            weather: self.weather,
            caption: text.into(),
            phase: flow::Phase::AttackText,
            move_name: Some(mv.name.clone()),
            ..WeatherEffect::scan(battler_index(action.side, action.slot))
        };
        self.start_weather_page(effect, Some(position));
    }

    fn start_weather_page(&mut self, effect: WeatherEffect, position: Option<usize>) {
        assert!(self.live_strike.is_none(), "weather callback parent");
        self.release_fainted_replacement();
        let position = position.unwrap_or_else(|| {
            self.messages.push(String::new());
            self.messages.len() - 1
        });
        let printer = BattleLearnPage::new_script_wait(
            &self.messages[position].replace('\n', "\\n"),
            1,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::Weather;
        page.weather_effect = Some(effect);
        self.live_strike = Some(page);
    }

    fn apply_weather_immediate(&mut self, mut effect: WeatherEffect) {
        if !effect.caption.is_empty() {
            self.messages.push(effect.caption.clone());
        }
        loop {
            let Some(change) = effect
                .change
                .take()
                .or_else(|| self.next_castform(&mut effect))
            else {
                break;
            };
            let (side, slot) = battler_at(change.actor);
            self.battler_mut(side, slot).castform_form = change.form;
            self.messages.push(self.castform_caption(change.actor));
        }
    }

    fn castform_caption(&self, id: usize) -> String {
        let (side, slot) = battler_at(id);
        format!("{} transformed!", self.prefixed_battler_name(side, slot))
    }

    pub(super) fn bind_weather_animation(&self, anim: &mut MoveAnim<'static>, actor: usize) {
        anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
        anim.bind_double_participants(
            actor,
            actor,
            std::array::from_fn(|id| {
                let (side, slot) = battler_at(id);
                self.battler(side, slot).mon.species.clone()
            }),
        );
        anim.bind_battler_visibility(std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            let b = self.battler(side, slot);
            !self.faint_hidden[id] && b.alive() && b.semi_move().is_none()
        }));
        anim.bind_substitute_pictures(std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            self.battler(side, slot).sub_hp > 0
        }));
    }

    pub(crate) fn weather_effect_projection(&self) -> serde_json::Value {
        serde_json::json!({"weather":self.weather,"effective":self.eff_weather(),
            "forms":(0..4).map(|id|{let(s,i)=battler_at(id);self.battler(s,i).castform_form as u8}).collect::<Vec<_>>(),
            "active":self.live_strike.as_ref().and_then(|p|p.weather_effect.as_ref()).map(|e|
                serde_json::json!({"holder":e.holder,"phase":format!("{:?}",e.phase),"cursor":e.cursor,
                    "change":e.change.map(|c|serde_json::json!({"actor":c.actor,"form":c.form as u8}))}))})
    }
}

#[cfg(test)]
mod tests;
