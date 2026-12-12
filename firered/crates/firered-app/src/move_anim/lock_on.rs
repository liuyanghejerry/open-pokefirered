//! Lock-On's reticle and four independently translated corners.
use super::AnimCtx;

#[derive(Debug, Clone)]
pub(super) struct Reticle {
    pub corner: u8,
    tick: i32,
    blink: u8,
    pan: i32,
}

impl Reticle {
    pub fn new(corner: u8, pan: i32) -> Self {
        Self { corner, tick: 0, blink: 0, pan }
    }

    pub fn offset(&self) -> (i32, i32) {
        // Four eight-frame flights. Each new flight is prepared six
        // callbacks after the last one reached its destination.
        let mut x = -32;
        let mut y = -32;
        for (start, vx, vy) in [(24, 8, 8), (38, 0, -8), (52, -8, 8), (66, 4, -4)] {
            let t = (self.tick - start).clamp(0, 8);
            x += t * vx;
            y += t * vy;
        }
        if self.corner != 0 {
            // The final six-frame movement uses the low bit of each
            // velocity as the sign, leaving the two sides one pixel apart.
            let t = (self.tick - 88).clamp(0, 6);
            let edge = |positive| if positive { 24 - (683 * t >> 8) } else { -24 + (682 * t >> 8) };
            x += edge(self.corner >= 3);
            y += edge(self.corner % 2 == 0);
        }
        (x, y)
    }

    pub fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        self.tick += 1;
        if matches!(self.tick, 24 | 38 | 52 | 66) {
            ctx.emit_se(203, self.pan);
        }
        if self.corner == 0 && (93..=104).contains(&self.tick) {
            let k = self.tick - 92;
            let amount = if k < 6 { 3 * k } else { (16 - 3 * (k - 6)).max(0) };
            let tint = (amount != 0).then_some((amount as u8, [31; 3]));
            ctx.bg_palette_blend[1..=3].fill(tint);
            ctx.mon_palette_blend.fill(tint);
            if k == 6 {
                ctx.emit_se(185, self.pan);
            }
        }
        if self.blink != 0 || *ctx.arg7 as i16 == -1 {
            // The first wait callback hands off to the initial hidden phase.
            self.blink = if self.blink == 0 { 3 } else { self.blink + 1 };
        }
        self.blink < 24
    }

    pub fn hidden(&self) -> bool {
        self.blink / 3 & 1 != 0
    }

    pub fn locked(&self) -> bool {
        self.tick >= 98
    }
}
