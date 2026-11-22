/// AnimTask_CreateSurfWave and its priority+1 scanline task share BG1.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SurfWave {
    pub opponent: bool,
    pub muddy: bool,
    /// Number of Step1 callbacks already executed.
    pub age: u8,
}

impl SurfWave {
    pub fn scroll(self) -> (i32, i32) {
        let age = i32::from(self.age);
        if self.opponent { (-224 + 2 * age, 256 - age) } else { (-2 * age, -48 + age) }
    }

    pub fn alpha(self) -> u8 {
        // data[6] starts at one. On alternate callbacks the parent ramps
        // EVA to 13, holds through counter 54, then decreases it to zero.
        let counter = self.age.div_ceil(2);
        counter.min(13).min(67u8.saturating_sub(counter))
    }

    pub fn rows(self) -> std::ops::Range<i32> {
        // The first child callback initializes both HBlank DMA buffers.
        let steps = i32::from(self.age.saturating_sub(1));
        if self.opponent { 0..steps.min(112) } else { (48 - steps).max(0)..112 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_scanline_and_palette_counters_follow_both_attacker_sides() {
        for (age, alpha, player_top, opponent_bottom) in [
            (1, 1, 48, 0), (2, 1, 47, 1), (25, 13, 24, 24), (49, 13, 0, 48),
            (108, 13, 0, 107), (109, 12, 0, 108), (133, 0, 0, 112),
        ] {
            for opponent in [false, true] {
                let wave = SurfWave { opponent, muddy: false, age };
                assert_eq!(wave.alpha(), alpha);
                assert_eq!(wave.rows(), if opponent { 0..opponent_bottom } else { player_top..112 });
                let step = i32::from(age);
                assert_eq!(wave.scroll(), if opponent { (-224 + 2 * step, 256 - step) } else { (-2 * step, step - 48) });
            }
        }
    }
}
