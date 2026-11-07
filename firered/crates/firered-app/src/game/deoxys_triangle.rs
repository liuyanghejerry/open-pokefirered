//! Birth Island's interaction task, field-effect wait and rock movement task.
//! ScriptContext runs before these tasks; only their explicit Enable resumes it.
use super::{FireRedGame, ObjectSlotOwner, ObjectTemplateWrite, ScriptEngine, ScriptWait};
use crate::deoxys_puzzle::{interact, Outcome};
use crate::field_tasks::{Function, CAPACITY};
use firered_data::object_coordinates::ObjectCoordinates;

const ROCK: &str = "LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK";

#[derive(Default)]
pub(crate) struct Triangle {
    callers: [Option<ScriptEngine>; CAPACITY],
    pending_wait: Option<ScriptEngine>,
    // FieldEffectActiveList is independent of task/resource existence.
    effect_active: bool,
}

impl Triangle {
    pub(super) fn debug(&self, tasks: &crate::field_tasks::FieldTasks) -> serde_json::Value {
        let tasks: Vec<_> = tasks
            .pool
            .slots
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.active
                    && matches!(
                        t.function,
                        Function::DeoxysInteraction | Function::DeoxysWait | Function::DeoxysMove
                    )
            })
            .map(|(id, t)| {
                serde_json::json!({"id":id,"function":format!("{:?}",t.function),
                "priority":t.priority,"data":&t.data[..10]})
            })
            .collect();
        serde_json::json!({"effect_active":self.effect_active,"tasks":tasks})
    }
    pub(super) fn moving(&self) -> bool {
        self.effect_active
    }
    pub(super) fn take_wait(&mut self, caller: ScriptEngine) -> bool {
        if self.pending_wait == Some(caller) {
            self.pending_wait = None;
            true
        } else {
            false
        }
    }
}

impl FireRedGame {
    pub(super) fn begin_deoxys_triangle(&mut self, caller: ScriptEngine) {
        let id = self
            .native_field_tasks
            .pool
            .create(Function::DeoxysInteraction, 8);
        self.deoxys_triangle.callers[usize::from(id)] = Some(caller);
        self.deoxys_triangle.pending_wait = Some(caller);
    }

    fn enable_deoxys_caller(&mut self, id: u8) {
        if let Some(caller) = self.deoxys_triangle.callers[usize::from(id)].take() {
            if let Some(run) = self.script_run.as_mut().filter(|r| r.engine == caller) {
                if run.wait == ScriptWait::DeoxysTriangle {
                    run.wait = ScriptWait::None;
                }
            }
            self.deoxys_triangle.pending_wait = None;
            self.script_lock = true;
            if caller == ScriptEngine::Native {
                self.native_script_enable();
            }
        }
    }

    pub(super) fn run_deoxys_triangle_task(&mut self, id: u8) {
        match self.native_field_tasks.pool.slots[usize::from(id)].function {
            Function::DeoxysInteraction => {
                let stage = self.vars.get("VAR_DEOXYS_INTERACTION_NUM");
                let steps = self.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER");
                let outcome = interact(stage, steps, self.has_flag("FLAG_SYS_DEOXYS_AWAKENED"));
                if outcome != Outcome::AlreadyAwake {
                    self.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", 0);
                }
                match outcome {
                    Outcome::AlreadyAwake | Outcome::Awaken => {
                        if outcome == Outcome::Awaken {
                            self.set_flag("FLAG_SYS_DEOXYS_AWAKENED");
                        }
                        self.vars.set("VAR_RESULT", outcome.result());
                        self.enable_deoxys_caller(id);
                    }
                    Outcome::Move(next) => {
                        self.move_deoxys_object(id, next);
                        self.vars.set("VAR_DEOXYS_INTERACTION_NUM", next);
                        self.vars.set("VAR_RESULT", outcome.result());
                    }
                    Outcome::Reset => {
                        self.move_deoxys_object(id, 0);
                        self.vars.set("VAR_DEOXYS_INTERACTION_NUM", 0);
                        self.vars.set("VAR_RESULT", outcome.result());
                    }
                }
                self.native_field_tasks.pool.destroy(id);
            }
            Function::DeoxysWait => {
                if !self.deoxys_triangle.effect_active {
                    self.enable_deoxys_caller(id);
                    self.native_field_tasks.pool.destroy(id);
                }
            }
            Function::DeoxysMove => self.move_deoxys_step(id),
            _ => self.note_script_gap("unexpected Deoxys triangle task"),
        }
    }

    fn move_deoxys_object(&mut self, interaction: u8, stage: u16) {
        let (x, y) = firered_data::deoxys::COORDS[usize::from(stage)];
        // The renderer reads the newly committed stage palette. Sound and
        // WaitDeoxys are created even if the field-effect object is absent.
        if let Some(sound) = self.sfx.sound_id(if stage == 0 {
            "SE_M_CONFUSE_RAY"
        } else {
            "SE_DEOXYS_MOVE"
        }) {
            self.sfx.play(sound);
        }
        let wait = self.native_field_tasks.pool.create(Function::DeoxysWait, 8);
        self.deoxys_triangle.callers[usize::from(wait)] =
            self.deoxys_triangle.callers[usize::from(interaction)].take();
        let map = firered_data::rom_maps::map_numeric_of("BirthIsland_Exterior").unwrap();
        for (key, value) in [
            (0, self.local_id_number(ROCK).unwrap()),
            (1, map & 255),
            (2, map >> 8),
            (3, x as u16),
            (4, y as u16),
            (5, if stage == 0 { 60 } else { 5 }),
        ] {
            self.field_effect_args.insert(key, value);
        }
        self.deoxys_triangle.effect_active = true;
        self.start_deoxys_move_task(x, y, if stage == 0 { 60 } else { 5 });
        self.record_template_write(ROCK, ObjectTemplateWrite::Position(x, y));
    }

    fn start_deoxys_move_task(&mut self, x: i32, y: i32, frames: i16) {
        if self.map.name() != "BirthIsland_Exterior" {
            return;
        }
        let Some(npc) = self
            .npcs
            .iter()
            .position(|n| n.active && n.local_id.as_deref() == Some(ROCK))
        else {
            return;
        };
        let owner = ObjectSlotOwner::Npc(npc);
        let (Some(slot), Some(sprite)) =
            (self.object_slot_for(owner), self.object_sprite_id(owner))
        else {
            return;
        };
        let old = ObjectCoordinates::port(self.object_coordinates[slot].current);
        self.object_coordinates[slot].set_port_pair((x, y), old);
        let id = self
            .native_field_tasks
            .pool
            .create(Function::DeoxysMove, 80);
        let data = &mut self.native_field_tasks.pool.slots[usize::from(id)].data;
        data[1] = i16::from(sprite);
        // The host stores world-space sprite positions; the constant screen
        // translation cancels from the original per-frame displacement.
        data[2] = (self.npcs[npc].px as i32 + (x - old.0) * 16) as i16;
        data[3] = (self.npcs[npc].py as i32 + (y - old.1) * 16) as i16;
        data[8] = frames;
        data[9] = slot as i16;
    }

    fn move_deoxys_step(&mut self, id: u8) {
        let data = &mut self.native_field_tasks.pool.slots[usize::from(id)].data;
        let slot = data[9] as usize;
        let Some(Some(ObjectSlotOwner::Npc(npc))) = self.object_slots.get(slot).copied() else {
            self.note_script_gap("Deoxys movement task lost its object");
            return;
        };
        let n = &mut self.npcs[npc];
        if data[0] == 0 {
            data[4] = ((n.px as i32) << 4) as i16;
            data[5] = ((n.py as i32) << 4) as i16;
            let divide = |target: i16, from: i16, time: i16| {
                if time == 0 {
                    0
                } else {
                    (((i32::from(target) << 4) - i32::from(from)) / i32::from(time)) as i16
                }
            };
            data[6] = divide(data[2], data[4], data[8]);
            data[7] = divide(data[3], data[5], data[8]);
            data[0] = 1;
        }
        if data[0] != 1 {
            return;
        }
        if data[8] != 0 {
            data[8] = data[8].wrapping_sub(1);
            data[4] = data[4].wrapping_add(data[6]);
            data[5] = data[5].wrapping_add(data[7]);
            n.px = f32::from(data[4] >> 4);
            n.py = f32::from(data[5] >> 4);
        } else {
            n.px = f32::from(data[2]);
            n.py = f32::from(data[3]);
            self.object_coordinates[slot].still();
            self.object_ground[slot].request_finish(false);
            self.deoxys_triangle.effect_active = false;
            self.native_field_tasks.pool.destroy(id);
        }
    }
}

#[cfg(test)]
mod tests;
