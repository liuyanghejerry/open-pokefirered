//! `AnimConversion2`, its stored translation callback and alpha task.
//! Native callbacks select their next callback; installing Destroy is not
//! destruction. Image/affine clocks remain the VM's `AnimateSprite` owners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Callback {
    Wait,
    Start,
    Linear,
    Destroy,
}
#[derive(Clone, Debug)]
pub(super) struct Sprite {
    pub position: [i16; 2],
    pub offset: [i16; 2],
    pub data: [i16; 6],
    pub paused: bool,
    pub callback: Callback,
    pub alive: bool,
}
impl Sprite {
    /// Called after `InitSpritePosToAnimTarget(FALSE)` places the sprite.
    pub fn new(position: [i16; 2], delay: i16) -> Self {
        let mut data = [0; 6];
        data[0] = delay;
        Self {
            position,
            offset: [0; 2],
            data,
            paused: true,
            callback: Callback::Wait,
            alive: true,
        }
    }
    pub fn step(&mut self, destination: [i16; 2]) -> bool {
        match self.callback {
            Callback::Wait => {
                if self.data[0] != 0 {
                    self.data[0] = self.data[0].wrapping_sub(1);
                } else {
                    self.paused = false;
                    self.data[0] = 30;
                    self.data[2] = destination[0];
                    self.data[4] = destination[1];
                    self.callback = Callback::Start;
                }
            }
            Callback::Start => {
                self.data[1] = self.position[0];
                self.data[3] = self.position[1];
                let dx = i32::from(self.data[2]) - i32::from(self.data[1]);
                let dy = i32::from(self.data[4]) - i32::from(self.data[3]);
                // InitAnimLinearTranslation truncates to u16 before division.
                let mut vx = ((dx.abs() << 8) as u16) / self.data[0] as u16;
                let mut vy = ((dy.abs() << 8) as u16) / self.data[0] as u16;
                vx = if dx < 0 { vx | 1 } else { vx & !1 };
                vy = if dy < 0 { vy | 1 } else { vy & !1 };
                self.data[1] = vx as i16;
                self.data[2] = vy as i16;
                self.data[3] = 0;
                self.data[4] = 0;
                self.callback = Callback::Linear;
                self.translate(); // StartAnimLinearTranslation calls the new callback now.
            }
            Callback::Linear => self.translate(),
            Callback::Destroy => self.alive = false,
        }
        self.alive
    }
    fn translate(&mut self) {
        if self.data[0] == 0 {
            self.callback = Callback::Destroy;
            return;
        }
        for axis in 0..2 {
            let velocity = self.data[1 + axis] as u16;
            let accumulated = (self.data[3 + axis] as u16).wrapping_add(velocity);
            self.offset[axis] = if velocity & 1 != 0 {
                -((accumulated >> 8) as i16)
            } else {
                (accumulated >> 8) as i16
            };
            self.data[3 + axis] = accumulated as i16;
        }
        self.data[0] = self.data[0].wrapping_sub(1);
    }
}
#[derive(Clone, Debug, Default)]
pub(super) struct Alpha {
    pub counter: i16,
    pub eva: i16,
    pub finished: bool,
}
impl Alpha {
    /// One actual AnimTask_Conversion2AlphaBlend invocation, including init.
    pub fn step(&mut self) -> Option<(u8, u8)> {
        self.counter = self.counter.wrapping_add(1);
        if self.counter != 4 {
            return None;
        }
        self.counter = 0;
        self.eva = self.eva.wrapping_add(1);
        self.finished = self.eva == 16;
        Some((self.eva as u8, (16 - self.eva) as u8))
    }
}
