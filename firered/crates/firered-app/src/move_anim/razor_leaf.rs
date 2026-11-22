use firered_data::trig::sin_scaled;

/// AnimRazorLeafParticle moves the base during ascent, hands off for one
/// callback, then sways around that fixed position for eighty callbacks.
#[derive(Clone, Debug)]
pub(super) struct LeafParticle {
    rise_velocity: (i32, i32),
    rise_frames: i32,
    elapsed: i32,
    attacker_is_player: bool,
}

#[cfg(test)]
mod tests {
    use super::LeafParticle;

    #[test]
    fn rising_and_falling_leaves_follow_all_ten_retail_tracks() {
        // BPRE v1.0, Oak's lab, player Charmander at (72,98). Hash all
        // consecutive gSprites centers (x+x2,y+y2) as little-endian s16.
        for (vx, vy, rise, expected) in [
            (-3, -2, 10, 0xdbe880c1920a78efu64),
            (-1, -1, 15, 0x8ba376ec45efbdcb),
            (-4, -4, 7, 0x4c02ec15141ffe8e),
            (3, -3, 11, 0x7867a242f7554dc5),
            (-1, -6, 8, 0x164a0ec7096ecabc),
            (2, -1, 12, 0x5fa9671aaca70d21),
            (-3, -4, 13, 0x06194d12066fed20),
            (4, -5, 7, 0xe175863009300afe),
            (2, -6, 11, 0xe3fb3e717e0c07ae),
            (-3, -5, 8, 0x043679c6c9a80fcd),
        ] {
            let mut leaf = LeafParticle::new(vx, vy, rise, true);
            let mut hash = 0xcbf29ce484222325u64;
            for frame in 1..=rise + 81 {
                let (dx, dy) = leaf.offset();
                for byte in [72 + dx, 98 + dy]
                    .into_iter()
                    .flat_map(|n| (n as i16).to_le_bytes())
                {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
                assert_eq!(leaf.step(), frame < rise + 81);
            }
            assert_eq!(hash, expected, "velocity ({vx},{vy}), rise {rise}");
        }
    }
}

impl LeafParticle {
    pub(super) fn new(vx: i32, vy: i32, rise_frames: i32, attacker_is_player: bool) -> Self {
        Self {
            rise_velocity: (vx, vy),
            rise_frames,
            elapsed: 1,
            attacker_is_player,
        }
    }

    pub(super) fn step(&mut self) -> bool {
        self.elapsed += 1;
        self.elapsed <= self.rise_frames + 1 + 80
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        let (vx, vy) = self.rise_velocity;
        let rise = self.elapsed.min(self.rise_frames);
        let fall = self.elapsed - self.rise_frames - 1;
        if fall <= 0 {
            return (rise * vx, rise * vy);
        }
        let start_angle = if vy & 1 == 0 { 0 } else { 128 };
        let sway = sin_scaled((start_angle + 2 * (fall - 1)) as u8, 25);
        let x = if self.attacker_is_player { sway } else { -sway };
        (rise * vx + x, rise * vy + fall / 2)
    }
}
