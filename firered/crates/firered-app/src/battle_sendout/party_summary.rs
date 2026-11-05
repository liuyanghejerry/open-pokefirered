//! Draw/HidePartyStatusSummary controllers and battle_interface.c's OBJ tasks.
//! The six rows are the command packet in original party order. Sprite, task,
//! palette and blend-register lifetimes belong to the shared native host.
use super::{
    assets,
    sprites::{Slot, Subsprite},
    Controller, Host, MonHandle, Opening, SpriteFunction, TaskFunction,
};
use crate::field_tasks::Function;
use firered_data::sfx::{SE_BALL_TRAY_BALL, SE_BALL_TRAY_ENTER, SE_BALL_TRAY_EXIT};

#[derive(Clone, Copy)]
struct HpAndStatus {
    hp: u16,
    status: u32,
}
#[derive(Clone, Copy)]
struct Request {
    rows: [HpAndStatus; 6],
    switching: bool,
    intro: bool,
}
#[derive(Default)]
pub(super) struct State {
    requests: [Option<Request>; 4],
    task_ids: [u8; 4],
}

const BAR: &[u8] = include_bytes!("../../../../assets/battle_interface/party_summary_bar.4bpp");

fn subsprites(exit: bool) -> Vec<Subsprite> {
    let tiles: &[u16] = if exit {
        &[0, 4, 8, 8, 8, 12]
    } else {
        &[0, 4, 8, 12]
    };
    tiles
        .iter()
        .enumerate()
        .map(|(i, &tile_offset)| Subsprite {
            x: -96 + 32 * i as i16,
            y: 0,
            width: 32,
            height: 8,
            tile_offset,
            priority: 1,
        })
        .collect()
}

impl Host<'_> {
    pub fn command_draw_party_summary(&mut self, b: u8, flags: u8) {
        let side = self.side(b);
        let party = if side == 0 {
            &self.mons.player
        } else {
            &self.mons.enemy
        };
        let rows = std::array::from_fn(|i| {
            if let Some(mon) = party.get(i).filter(|mon| !matches!(mon.species_or_egg(), "" | "NONE" | "EGG")) {
                HpAndStatus {
                    hp: mon.hp,
                    status: self.raw_status(MonHandle {
                        side,
                        party_slot: i as u8,
                    }),
                }
            } else {
                HpAndStatus {
                    hp: 0xffff,
                    status: 0,
                }
            }
        });
        self.state.party_summary.requests[usize::from(b)] = Some(Request {
            rows,
            switching: flags & 0x7f != 0,
            intro: flags & 0x80 != 0,
        });
        self.state.active = b;
        self.state.exec_mask |= 1 << b;
        self.state.completed_mask &= !(1 << b);
        self.state.controllers[usize::from(b)] = Controller::DrawPartySummary;
        self.draw_party_summary_controller(b);
    }

    pub(super) fn draw_party_summary_controller(&mut self, b: u8) {
        let i = usize::from(b);
        let request = self.state.party_summary.requests[i].expect("party summary command packet");
        if request.switching && self.side(b) == 0 {
            self.buffer_exec_completed(b);
            return;
        }
        self.state.health[i].party_summary_shown = true;
        if self.side(b) != 0 && request.intro {
            if self.state.health[i].opponent_party_summary_delay < 2 {
                self.state.health[i].opponent_party_summary_delay += 1;
                return;
            }
            self.state.health[i].opponent_party_summary_delay = 0;
        }
        self.state.party_summary.task_ids[i] = self.create_party_summary(b, request);
        self.state.health[i].party_summary_delay = if request.intro { 93 } else { 0 };
        self.state.controllers[i] = Controller::WaitPartySummary;
    }

    pub(super) fn wait_party_summary_controller(&mut self, b: u8) {
        let timer = &mut self.state.health[usize::from(b)].party_summary_delay;
        let previous = *timer;
        *timer = timer.wrapping_add(1);
        if previous > 0x5c {
            *timer = 0;
            self.buffer_exec_completed(b);
        }
    }

    pub(super) fn request_hide_party_summary(&mut self, b: u8) {
        if self.state.health[usize::from(b)].party_summary_shown {
            self.set_task_function(
                self.state.party_summary.task_ids[usize::from(b)],
                TaskFunction::PartySummaryHide,
            );
        }
    }

    pub fn command_hide_party_summary(&mut self, b: u8) {
        self.request_hide_party_summary(b);
        self.buffer_exec_completed(b);
    }

    fn create_party_summary(&mut self, b: u8, request: Request) -> u8 {
        let opponent = self.side(b) != 0;
        let side = u16::from(opponent);
        let (x, y, x2, speed) = if opponent {
            let y = if request.switching && self.state.flags.double() && self.position(b) != 3 {
                16
            } else {
                40
            };
            (104, y, -100, 5)
        } else {
            (136, 96, 100, -5)
        };
        let bar_tiles = self
            .sheet(55052 + side)
            .unwrap_or_else(|| self.load_tagged_sheet(55052 + side, BAR));
        let ball_tiles = self.sheet(55060 + side).unwrap_or_else(|| {
            self.load_tagged_sheet(
                55060 + side,
                &assets::art("interface/healthbox_elements")[66 * 32..70 * 32],
            )
        });
        let bar_palette = self.load_palette(55056 + side, &assets::palette("interface/healthbox"));
        let ball_palette = self.load_palette(55058 + side, &assets::palette("interface/healthbar"));
        let mut bar = Slot::new(64, 32, x + if opponent { -96 } else { 96 }, y, 10);
        bar.callback = SpriteFunction::PartySummaryBar;
        bar.subsprites = subsprites(false);
        bar.x2 = x2;
        bar.data[0] = speed;
        bar.sheet_start = bar_tiles;
        bar.tile_num = bar_tiles;
        bar.palette = bar_palette;
        bar.priority = 1;
        bar.hflip = opponent;
        bar.oam_hflip = opponent;
        let bar_id = self.sprites.create(bar);
        let mut balls = [0; 6];
        for (i, id) in balls.iter_mut().enumerate() {
            let mut ball = Slot::new(8, 8, x, y - 4, 9);
            ball.callback = if request.intro {
                SpriteFunction::PartySummaryBallEnter
            } else {
                SpriteFunction::PartySummaryBallFollow
            };
            ball.sheet_start = ball_tiles;
            ball.tile_num = ball_tiles;
            ball.palette = ball_palette;
            ball.priority = 1;
            ball.data[0] = i16::from(bar_id);
            ball.data[2] = i16::from(opponent);
            if opponent {
                ball.x -= 10 * (5 - i as i16) + 24;
                ball.data[1] = (6 - i as i16) * 7 + 10;
                ball.x2 = -120;
            } else {
                ball.x += 10 * i as i16 + 24;
                ball.data[1] = i as i16 * 7 + 10;
                ball.x2 = 120;
            }
            *id = self.sprites.create_at_end(ball);
        }
        let count = request.rows.iter().filter(|row| row.hp != 0xffff).count();
        for (i, row) in request.rows.iter().enumerate() {
            let ball = self
                .sprites
                .slot_mut(balls[if opponent { 5 - i } else { i }]);
            // Non-multi uses nValidMons, including its original handling of
            // an egg/empty hole. Do not compact or reorder the command rows.
            let empty = if self.state.flags.multi() {
                row.hp == 0xffff
            } else {
                i >= count
            };
            ball.tile_num += if empty {
                1
            } else if row.hp == 0 {
                3
            } else if row.status != 0 {
                2
            } else {
                0
            };
            ball.data[7] = i16::from(empty);
        }
        let task = self.tasks.pool.create(Function::Dummy, 5);
        let data = &mut self.tasks.pool.slots[usize::from(task)].data;
        data[0] = i16::from(b);
        data[1] = i16::from(bar_id);
        for i in 0..6 {
            data[3 + i] = i16::from(balls[i]);
        }
        data[10] = i16::from(request.intro);
        self.sfx.play_panned(SE_BALL_TRAY_ENTER, 0);
        task
    }

    pub(super) fn party_summary_sprite(&mut self, id: u8) {
        use SpriteFunction::*;
        let callback = self.sprites.slot(id).callback;
        if callback == PartySummaryBallFollow {
            let bar = self.sprites.slot(self.sprites.slot(id).data[0] as u8);
            let (x2, y2) = (bar.x2, bar.y2);
            let ball = self.sprites.slot_mut(id);
            ball.x2 = x2;
            ball.y2 = y2;
            return;
        }
        let s = self.sprites.slot_mut(id);
        match callback {
            PartySummaryBar => {
                if s.x2 != 0 {
                    s.x2 = s.x2.wrapping_add(s.data[0]);
                }
            }
            PartySummaryBarExit => {
                s.data[1] = s.data[1].wrapping_add(32);
                let delta = s.data[1] >> 4;
                s.x2 =
                    s.x2.wrapping_add(if s.data[0] > 0 { delta } else { -delta });
                s.data[1] &= 15;
            }
            PartySummaryBallEnter | PartySummaryBallExit => {
                if s.data[1] > 0 {
                    s.data[1] -= 1;
                    return;
                }
                let opponent = s.data[2] != 0;
                let speed = (s.data[3] as u16).wrapping_add(56);
                s.data[3] = (speed & 0xfff0) as i16;
                let delta = (speed / 16) as i16;
                s.x2 = s.x2.wrapping_add(if opponent { delta } else { -delta });
                if callback == PartySummaryBallEnter {
                    s.x2 = if opponent { s.x2.min(0) } else { s.x2.max(0) };
                    if s.x2 == 0 {
                        self.sfx.play_panned(
                            if s.data[7] != 0 {
                                SE_BALL_TRAY_EXIT
                            } else {
                                SE_BALL_TRAY_BALL
                            },
                            if opponent { -64 } else { 63 },
                        );
                        s.callback = Dummy;
                    }
                } else if i32::from(s.x2) + i32::from(s.x) > 248
                    || i32::from(s.x2) + i32::from(s.x) < -8
                {
                    s.invisible = true;
                    s.callback = Dummy;
                }
            }
            _ => unreachable!("party summary sprite callback"),
        }
    }

    pub(super) fn party_summary_task(&mut self, id: u8, function: TaskFunction) {
        use TaskFunction::*;
        let data = self.tasks.pool.slots[usize::from(id)].data;
        match function {
            PartySummaryHide => {
                self.state.backgrounds.bldcnt = 0x3f40;
                self.state.backgrounds.bldalpha = 16;
                self.tasks.pool.slots[usize::from(id)].data[15] = 16;
                for sprite in std::iter::once(data[1]).chain(data[3..9].iter().copied()) {
                    self.sprites.slot_mut(sprite as u8).semi_transparent = true;
                }
                if data[10] != 0 {
                    let opponent = self.side(data[0] as u8) != 0;
                    for i in 0..6 {
                        let ball = self
                            .sprites
                            .slot_mut(data[3 + if opponent { 5 - i } else { i }] as u8);
                        ball.data[1] = 7 * i as i16;
                        ball.data[3] = 0;
                        ball.data[4] = 0;
                        ball.callback = SpriteFunction::PartySummaryBallExit;
                    }
                    let bar = self.sprites.slot_mut(data[1] as u8);
                    bar.data[0] /= 2;
                    bar.data[1] = 0;
                    bar.callback = SpriteFunction::PartySummaryBarExit;
                    bar.subsprites = subsprites(true);
                    self.set_task_function(id, PartySummaryIntroFade);
                } else {
                    self.set_task_function(id, PartySummaryBattleFade);
                }
            }
            PartySummaryIntroFade => {
                self.tasks.pool.slots[usize::from(id)].data[11] = data[11].wrapping_add(1);
                let mut weight = data[15];
                if data[11] % 2 == 0 {
                    weight = weight.wrapping_sub(1);
                    self.tasks.pool.slots[usize::from(id)].data[15] = weight;
                    if weight < 0 {
                        return;
                    }
                    self.state.backgrounds.bldalpha = weight as u16 | ((16 - weight) as u16) << 8;
                }
                if weight == 0 {
                    self.set_task_function(id, PartySummaryIntroFree);
                }
            }
            PartySummaryIntroFree | PartySummaryBattleFade => {
                let weight = data[15].wrapping_sub(1);
                self.tasks.pool.slots[usize::from(id)].data[15] = weight;
                if function == PartySummaryBattleFade && weight >= 0 {
                    self.state.backgrounds.bldalpha = weight as u16 | ((16 - weight) as u16) << 8;
                } else if weight == -1 {
                    let side = u16::from(self.side(data[0] as u8));
                    self.free_sheet(55052 + side);
                    self.free_palette_tag(55056 + side);
                    self.sprites.destroy(data[1] as u8);
                    self.free_sheet(55060 + side);
                    self.free_palette_tag(55058 + side);
                    for &ball in &data[3..9] {
                        self.sprites.destroy(ball as u8);
                    }
                } else if weight == -3 {
                    self.state.backgrounds.bldcnt = 0;
                    self.state.backgrounds.bldalpha = 0;
                    self.tasks.pool.destroy(id);
                }
            }
            _ => unreachable!("party summary task callback"),
        }
    }
}

impl Opening {
    /// Observation reads live sprite identities, so a freed/reused task ID
    /// cannot make a completed summary look active.
    pub fn party_summary_debug(&self) -> serde_json::Value {
        let bars: Vec<_> = self.sprites.slots.iter().enumerate().filter(|(_, s)| s.in_use && matches!(s.callback,
            SpriteFunction::PartySummaryBar | SpriteFunction::PartySummaryBarExit)).map(|(id, s)| {
            let balls: Vec<_> = self.sprites.slots.iter().enumerate().filter(|(_, ball)| ball.in_use && ball.width == 8 && ball.height == 8
                && ball.data[0] == id as i16 && ball.subpriority == 9).map(|(id, ball)| serde_json::json!({
                    "id": id, "x": ball.x, "y": ball.y, "x2": ball.x2, "tile": ball.tile_num - ball.sheet_start,
                    "hidden": ball.invisible, "blend": ball.semi_transparent,
                })).collect();
            serde_json::json!({"id":id,"x":s.x,"y":s.y,"x2":s.x2,"blend":s.semi_transparent,"balls":balls})
        }).collect();
        serde_json::json!({"bars":bars,"bldalpha":self.state.backgrounds.bldalpha,"bldcnt":self.state.backgrounds.bldcnt})
    }
}

#[cfg(test)]
mod tests;
