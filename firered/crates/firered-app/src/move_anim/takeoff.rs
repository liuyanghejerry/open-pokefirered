//! Flying, bouncing and diving all replace the attacker with a round OBJ.
//! Only Dive keeps its velocity for the return from above the screen.

#[derive(Clone, Debug)]
pub(super) struct Ball {
    pub init: (i16, i16),
    pub dy: i32,
    origin: i32,
    delay: i32,
    accel: i32,
    speed: i32,
    dive: bool,
    pause: u8,
}

impl Ball {
    pub fn hidden(&self) -> bool { self.pause > 0 && self.origin + self.dy <= -32 }

    pub fn new(init: (i16, i16), origin: i32, delay: i32, accel: i32, dive: bool) -> Self {
        Self { init, dy: 0, origin, delay, accel, speed: 0, dive, pause: 0 }
    }

    pub fn step(&mut self) -> bool {
        if self.delay > 0 {
            self.delay -= 1;
        } else if self.pause == 22 {
            self.dy += self.speed >> 8;
            return self.dy <= 0;
        } else if self.dive && self.origin + self.dy <= -32 {
            self.pause += 1;
        } else {
            self.speed += self.accel;
            self.dy -= self.speed >> 8;
            return self.dive || self.origin + self.dy >= -32;
        }
        true
    }
}

#[derive(Clone, Debug)]
pub(super) struct Tornado {
    pub init: (i16, i16),
    pub radius: (i32, i32),
    pub angle: u8,
    pub step: u8,
    pub remaining: i32,
}

impl Tornado {
    pub fn advance(&mut self) -> bool {
        if self.remaining == 0 { return false; }
        self.remaining -= 1;
        if self.remaining != 0 { self.angle = self.angle.wrapping_add(self.step); }
        true
    }
}
