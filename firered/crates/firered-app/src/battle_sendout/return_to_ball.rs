//! Player/OpponentHandleReturnMonToBall(FALSE) and its special scripts.
//! The script counts real visual tasks; the controller waits for its bit.
use super::{ball, Controller, Host, Kind, TaskFunction};
use ball::Services;

#[cfg(test)]
#[path = "return_to_ball_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Substitute,
    Recall,
    Release,
}

pub struct Special {
    battler: u8,
    label: &'static str,
    pc: usize,
    wait: Option<i16>,
    visual: u8,
    sound_wait: u8,
}

impl Special {
    pub fn projection(&self) -> serde_json::Value {
        serde_json::json!({"battler":self.battler,"label":self.label,"pc":self.pc,
            "wait":self.wait,"visual":self.visual})
    }
}

impl Host<'_> {
    /// Ordinary recall does not honor the move-animation OFF option.
    pub fn command_return_to_ball(&mut self, b: u8) {
        self.state.active = b;
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.controllers[usize::from(b)] = Controller::ReturnToBall(Phase::Substitute);
    }

    pub(super) fn step_return_to_ball(&mut self, b: u8, phase: Phase) {
        let i = usize::from(b);
        match phase {
            Phase::Substitute => {
                if self.state.behind_substitute[i] {
                    self.start_recall_special(b, "Special_SubstituteToMon");
                }
                self.state.controllers[i] = Controller::ReturnToBall(Phase::Recall);
            }
            Phase::Recall if !self.state.health[i].special_active => {
                self.start_recall_special(
                    b,
                    if self.state.kinds[i] == Kind::Player {
                        "Special_SwitchOutPlayerMon"
                    } else {
                        "Special_SwitchOutOpponentMon"
                    },
                );
                self.state.controllers[i] = Controller::ReturnToBall(Phase::Release);
            }
            Phase::Release if !self.state.health[i].special_active => {
                self.command_return_to_ball_immediate(b);
            }
            _ => {}
        }
    }

    pub(super) fn start_recall_special(&mut self, b: u8, label: &'static str) {
        assert!(
            self.state.recall.is_none(),
            "one original animation script owner"
        );
        self.begin_nonmove_animation_resources();
        self.state.health[usize::from(b)].special_active = true;
        self.state.battle_animation_active = true;
        self.state.recall = Some(Special {
            battler: b,
            label,
            pc: 0,
            wait: None,
            visual: 0,
            sound_wait: 0,
        });
        self.create_task(TaskFunction::RecallScript, 10);
    }

    pub(super) fn recall_script(&mut self, task: u8) {
        let mut r = self.state.recall.take().expect("recall script owner");
        if let Some(n) = r.wait {
            r.wait = if n <= 0 { None } else { Some(n - 1) };
            self.state.recall = Some(r);
            return;
        }
        let stream = firered_data::move_anims::MoveAnimsDb::shared()
            .label(r.label)
            .expect("imported original special script");
        loop {
            let cmd = &stream[r.pc];
            match cmd.op() {
                "createvisualtask" => {
                    let function = match cmd.args()[0].sym().unwrap() {
                        "AnimTask_SwitchOutBallEffect" => TaskFunction::RecallBallEffect,
                        "AnimTask_SwitchOutShrinkMon" => TaskFunction::RecallShrink,
                        "AnimTask_SwapMonSpriteToFromSubstitute" => TaskFunction::RecallSubstitute,
                        name => panic!("unadmitted recall task {name}"),
                    };
                    let id = self.create_task(function, cmd.arg(1) as u8);
                    // Argument 0 is latched by the substitute task's first call.
                    let argument = if function == TaskFunction::RecallSubstitute {
                        cmd.arg(2) != 0
                    } else {
                        false
                    };
                    self.recall_visual(id, function, r.battler, argument);
                    r.visual += 1;
                    r.pc += 1;
                }
                "delay" => {
                    r.wait = Some(if cmd.arg(0) == 0 {
                        -1
                    } else {
                        cmd.arg(0) as i16
                    });
                    r.pc += 1;
                    break;
                }
                "end" => {
                    if r.visual != 0 {
                        r.sound_wait = 0;
                        break;
                    }
                    if self.sfx.native_se_playing() {
                        r.sound_wait += 1;
                        if r.sound_wait <= 90 {
                            break;
                        }
                        self.sfx.request(crate::sfx::SfxRequest::stop_se_players());
                    }
                    self.end_animation_resources();
                    self.state.health[usize::from(r.battler)].special_active = false;
                    self.state.battle_animation_active = false;
                    self.tasks.pool.destroy(task);
                    return;
                }
                op => panic!("unadmitted recall opcode {op}"),
            }
        }
        self.state.recall = Some(r);
    }

    pub(super) fn recall_task(&mut self, task: u8, function: TaskFunction) {
        let b = self
            .state
            .recall
            .as_ref()
            .expect("special visual parent")
            .battler;
        // The argument is only read on the immediate first call above.
        self.recall_visual(task, function, b, false);
    }

    fn finish_recall_visual(&mut self, task: u8) {
        self.tasks.pool.destroy(task);
        self.state.recall.as_mut().unwrap().visual -= 1;
    }

    fn recall_visual(&mut self, task: u8, function: TaskFunction, b: u8, argument: bool) {
        let d = self.tasks.pool.slots[usize::from(task)].data;
        let id = self.state.mon_sprites[usize::from(b)];
        match function {
            TaskFunction::RecallBallEffect => match d[0] {
                0 => {
                    let item = self.battler_ball_item(b);
                    let ball = self.ball_id(item);
                    let x = self.coord(b, ball::Coord::X) as u8;
                    let y = (self.coord(b, ball::Coord::Y) as u8).wrapping_add(32);
                    let s = self.sprites.slot(id);
                    let particles =
                        self.animate_ball_open_particles(x, y, s.priority, s.subpriority, ball);
                    let fade = self.launch_ball_fade(false, b, 0xe, ball);
                    let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                    d[0] = 1;
                    d[10] = i16::from(particles);
                    d[11] = i16::from(fade);
                }
                _ => {
                    if !self.tasks.pool.slots[d[10] as usize].active
                        && !self.tasks.pool.slots[d[11] as usize].active
                    {
                        self.finish_recall_visual(task);
                    }
                }
            },
            TaskFunction::RecallShrink => match d[0] {
                0 => {
                    let visible =
                        !self.state.absent[usize::from(b)] && self.mon(self.party_mon(b)).hp != 0;
                    let s = self.sprites.slot_mut(id);
                    if visible {
                        s.invisible = false;
                    }
                    s.semi_transparent = false;
                    s.affine.as_mut().expect("mon affine owner").paused = true;
                    s.set_affine_double(true);
                    let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                    d[10] = 256;
                    d[0] = 1;
                }
                1 => {
                    let scale = d[10].wrapping_add(0x30);
                    let matrix = self.sprites.slot(id).matrix.unwrap() as usize;
                    self.sprites.matrices[matrix] = [scale, 0, 0, scale];
                    // GetBattlerYDeltaFromSpriteId uses the base species table,
                    // even for Unown/Castform; it does not use form-specific Y.
                    let transformed = self.state.transform_species[usize::from(b)];
                    let name = if transformed != 0 {
                        self.state.species_name(transformed)
                    } else {
                        self.mon(self.party_mon(b)).species_data()
                    };
                    let coords =
                        firered_data::battle_bg::mon_coords(self.state.graphics_source(name)).0;
                    let offset = if self.side(b) == 0 {
                        coords.back_y
                    } else {
                        coords.front_y
                    };
                    let height = 64 - i32::from(offset) * 2;
                    self.sprites.slot_mut(id).y2 =
                        ((height - ((height << 8) / i32::from(scale)).min(128)) / 2) as i16;
                    let d = &mut self.tasks.pool.slots[usize::from(task)].data;
                    d[10] = scale;
                    if scale >= 0x2d0 {
                        d[0] = 2;
                    }
                }
                _ => {
                    let matrix = self.sprites.slot(id).matrix.unwrap() as usize;
                    self.sprites.matrices[matrix] = [256, 0, 0, 256];
                    let s = self.sprites.slot_mut(id);
                    s.set_affine_double(false);
                    s.semi_transparent = false;
                    s.affine.as_mut().unwrap().paused = false;
                    s.invisible = true;
                    self.finish_recall_visual(task);
                }
            },
            TaskFunction::RecallSubstitute => match d[10] {
                0 | 2 => {
                    let delta = d[0].wrapping_add(0x500);
                    let side = self.side(b);
                    let s = self.sprites.slot_mut(id);
                    let step = if (side == 0) == (d[10] == 0) {
                        -(delta >> 8)
                    } else {
                        delta >> 8
                    };
                    s.x2 = s.x2.wrapping_add(step);
                    let outside = i32::from(s.x.wrapping_add(s.x2).wrapping_add(32)) as u32 > 304;
                    let done = if side == 0 { s.x2 >= 0 } else { s.x2 <= 0 };
                    if d[10] == 2 && done {
                        s.x2 = 0;
                    }
                    let live = &mut self.tasks.pool.slots[usize::from(task)].data;
                    live[0] = delta & 0xff;
                    if d[10] == 0 {
                        live[11] = i16::from(argument || d[11] != 0);
                        if outside {
                            live[10] = 1;
                        }
                    } else if done {
                        self.finish_recall_visual(task);
                    }
                }
                1 => {
                    if d[11] != 0 {
                        let picture = self.state.pictures[usize::from(b)]
                            .clone().expect("outgoing picture identity");
                        self.replace_battler_picture(b, picture);
                    } else {
                        self.replace_battler_with_substitute(b);
                    }
                    self.tasks.pool.slots[usize::from(task)].data[10] = 2;
                }
                _ => unreachable!(),
            },
            _ => unreachable!("recall visual task"),
        }
    }
}
