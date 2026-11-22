//! AnimCuttingSlice and AnimSlice_Step in battle_anim_effects_1.c.

#[derive(Clone, Debug)]
pub(super) struct Slice {
    pub(super) init: (i16, i16),
    pub(super) ticks: u8,
    position: [i16; 2],
    velocity: [i16; 2],
    accel_x: i16,
}

impl Slice {
    pub(super) fn new(init: (i16, i16), direction: i32) -> Self {
        Self {
            init,
            ticks: 0,
            position: [0; 2],
            velocity: [if direction == 1 { 0x400 } else { -0x400 }, 0x400],
            accel_x: if direction == 0 { 0x18 } else { -0x18 },
        }
    }

    pub(super) fn step(&mut self) -> bool {
        if self.ticks < 20 {
            self.position[0] += self.velocity[0];
            self.position[1] += self.velocity[1];
            self.velocity[0] += self.accel_x;
            self.velocity[1] -= 0x18;
        }
        self.ticks += 1;
        // WaitAnimForDuration counts from three to zero, then installs DestroyAnimSprite.
        self.ticks < 25
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (i32::from(self.position[0] >> 8), i32::from(self.position[1] >> 8))
    }
}
