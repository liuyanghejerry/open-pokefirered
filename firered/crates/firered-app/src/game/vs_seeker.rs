//! Original VS Seeker item callbacks. Rematch selection remains in rematches.rs.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    None,
    Respond,
    Message,
    Finish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    None,
    StartAnimation,
    RestoreFacing,
    Finish,
}
#[derive(Debug, Clone, Copy)]
pub(super) struct Flow {
    pub phase: u8,
    // Effect_1 (freeze) runs on creation. 0..2 are Effect_2..4; 3 is retired.
    pub effect: u8,
    pub delay: u8,
    pub beep_delay: u8,
    pub beeps: u8,
}
impl Flow {
    pub fn new() -> Self {
        Self {
            phase: 0,
            effect: 0,
            delay: 15,
            beep_delay: 0,
            beeps: 0,
        }
    }
    pub fn message() -> Self {
        Self {
            phase: 3,
            effect: 3,
            delay: 0,
            beep_delay: 0,
            beeps: 0,
        }
    }
    pub fn item(
        &mut self,
        movement_done: bool,
        response: u8,
        printer_active: bool,
    ) -> (bool, Action) {
        let mut beep = false;
        let mut action = Action::None;
        match self.phase {
            0 => {
                self.delay -= 1;
                if self.delay == 0 {
                    self.phase = 1;
                    self.beep_delay = 16;
                }
            }
            1 => {
                if self.beeps != 2 {
                    self.beep_delay -= 1;
                    if self.beep_delay == 0 {
                        beep = true;
                        self.beep_delay = 11;
                        self.beeps += 1;
                    }
                }
                if self.effect == 3 {
                    self.beep_delay = 0;
                    self.beeps = 0;
                    self.phase = 2;
                    action = Action::Respond;
                }
            }
            2 if movement_done => {
                if response == 0 {
                    self.phase = 3;
                    action = Action::Message;
                } else {
                    self.phase = 4;
                    action = Action::Finish;
                }
            }
            3 if !printer_active => {
                self.phase = 4;
                action = Action::Finish;
            }
            _ => {}
        }
        (beep, action)
    }
    pub fn effect(&mut self, overridden: bool, finished: bool) -> Effect {
        match self.effect {
            0 if !overridden || finished => {
                self.effect = 1;
                Effect::StartAnimation
            }
            1 if finished => {
                self.effect = 2;
                Effect::RestoreFacing
            }
            2 if finished => {
                self.effect = 3;
                Effect::Finish
            }
            _ => Effect::None,
        }
    }
}

pub(super) fn map_allowed(map_type: &str, name: &str) -> bool {
    matches!(
        map_type,
        "MAP_TYPE_ROUTE" | "MAP_TYPE_TOWN" | "MAP_TYPE_CITY"
    ) && !matches!(
        name,
        "ViridianForest" | "MtEmber_Exterior" | "ThreeIsland_BerryForest" | "SixIsland_PatternBush"
    )
}

pub(super) fn text(name: &str, value: &str) -> Vec<u8> {
    let raw: &[u8] = match name {
        "Battery" => include_bytes!("../../../../assets/vs_seeker_native/Battery.bin"),
        "NoRange" => include_bytes!("../../../../assets/vs_seeker_native/NoRange.bin"),
        "NoResponse" => include_bytes!("../../../../assets/vs_seeker_native/NoResponse.bin"),
        "Oak" => include_bytes!("../../../../assets/vs_seeker_native/Oak.bin"),
        _ => unreachable!("original VS Seeker message"),
    };
    let value = firered_data::quest_log::text::encode_name(value);
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == 0xfd {
            i += 2;
            out.extend(value.iter().copied().take_while(|b| *b != 255));
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    out
}

impl FireRedGame {
    pub(super) fn vs_seeker_allowed_here(&self) -> bool {
        map_allowed(self.map.instance_map_type(), self.map.name())
    }
    fn vs_seeker_message(&mut self, name: &str, value: &str) {
        self.native_item_message_load_std_frame();
        self.native_item_message_draw_and_print(
            text(name, value),
            if name == "Oak" { 4 } else { 2 },
        )
        .expect("VS Seeker text");
        self.native_item_message_copy_window()
            .expect("VS Seeker COPYWIN_FULL");
    }
    pub(super) fn begin_vs_seeker(&mut self, item: u16) {
        if self.vs_seeker_task.is_some() {
            return;
        }
        self.freeze_field_item_objects();
        self.script_lock = true;
        let visible = self.vs_seeker_visible_trainers();
        let refusal = if !self.vs_seeker_allowed_here() {
            Some(("Oak", self.player_name.clone()))
        } else if self.vs_seeker_steps as u8 != 100 {
            Some((
                "Battery",
                (100i32 - i32::from(self.vs_seeker_steps as u8)).to_string(),
            ))
        } else if !visible.iter().any(|(_, _, id)| {
            !self.defeated_trainers.contains(id) || self.rematch_response_index(id) != 0
        }) {
            Some(("NoRange", String::new()))
        } else {
            None
        };
        let mut task = VsSeekerTask {
            visible,
            gathered: Vec::new(),
            flow: Flow::new(),
            accepted: Vec::new(),
            response: 0,
            wait_slot: None,
        };
        if let Some((name, value)) = refusal {
            task.flow = Flow::message();
            self.vs_seeker_message(name, &value);
        } else {
            task.gathered = self
                .object_templates
                .slots()
                .iter()
                .take(self.events.objects.len())
                .filter_map(|t| {
                    let raw = t.bytes();
                    if !matches!(u16::from_le_bytes([raw[12], raw[13]]), 1 | 3) {
                        return None;
                    }
                    firered_data::rematches::trainer_for_native_script(t.script())
                        .map(|id| (t.local_id() as usize, id.to_owned(), t.graphics_id()))
                })
                .collect();
            let payload = firered_data::quest_log::UsedItem {
                item,
                species: 0xffff,
                param: 0xffff,
            }
            .payload();
            self.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
            if self.quest_log_state() == 1 {
                if let Some(actions) = self
                    .quest_log_recording
                    .as_mut()
                    .and_then(|r| r.actions_mut())
                {
                    actions.record_graphics(8, 89);
                }
            }
        }
        self.vs_seeker_task = Some(task);
    }
    #[cfg(test)]
    pub(super) fn use_vs_seeker(&mut self) -> String {
        self.begin_vs_seeker(self.items.index_of("VS_SEEKER").unwrap() as u16);
        String::new()
    }
    pub(super) fn tick_vs_seeker_task(&mut self) {
        use firered_data::movement::{Dir, Instruction};
        let Some(mut task) = self.vs_seeker_task.take() else {
            return;
        };
        let printer = task.phase == 3
            && self
                .native_item_message_run_printer(0)
                .expect("VS Seeker printer");
        let done = task
            .wait_slot
            .is_some_and(|channel| self.native_movement_channel_finished(channel));
        let response = task.response;
        let (beep, action) = task.flow.item(done, response, printer);
        if beep {
            self.sfx.play(94);
        }
        match action {
            Action::Respond => {
                self.vs_seeker_steps = 0;
                self.resolve_vs_seeker_responses(&mut task);
            }
            Action::Message => self.vs_seeker_message("NoResponse", ""),
            Action::Finish => {
                self.native_item_message_clear_window();
                self.finish_vs_seeker_task(&task);
                self.script_lock = false;
                return;
            }
            Action::None => {}
        }
        let held = self.held_state(ObjectSlotOwner::Player);
        match task
            .flow
            .effect(held.is_some(), held == Some(HeldMovement::Finished))
        {
            Effect::StartAnimation => {
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                let id = match (self.player_female, self.bike_riding) {
                    (false, false) => 5,
                    (false, true) => 6,
                    (true, false) => 12,
                    (true, true) => 13,
                };
                self.player_vs_seeker_graphics = Some(id);
                self.player_animation_graphics = id;
                self.player_animation = Default::default();
                self.start_player_held_movement(Instruction::StartAnimInDirection);
            }
            Effect::RestoreFacing => {
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.player_vs_seeker_graphics = None;
                self.reset_player_animation();
                let dir = match self.actor.facing() {
                    Direction::Down => Dir::Down,
                    Direction::Up => Dir::Up,
                    Direction::Left => Dir::Left,
                    Direction::Right => Dir::Right,
                };
                self.start_player_held_movement(Instruction::Face(dir));
            }
            Effect::Finish => self.clear_finished_held_owner(ObjectSlotOwner::Player),
            Effect::None => {}
        }
        self.vs_seeker_task = Some(task);
    }
}

#[cfg(test)]
mod tests;
