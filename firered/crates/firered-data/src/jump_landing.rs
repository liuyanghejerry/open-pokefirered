//! Original GetGroundEffectFlags_JumpLanding, including FireRed's disabled
//! long-grass predicate. Current metatile behavior is the native u8 value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpImpact {
    Dust,
    TallGrass,
    BigSplash,
    SmallSplash,
    LongGrass,
}
impl JumpImpact {
    pub fn select(behavior: u8, landing: bool, disabled: bool) -> Option<Self> {
        if !landing || disabled {
            return None;
        }
        Some(match behavior {
            0x02 | 0xd1 => Self::TallGrass,
            0x16 | 0x17 => Self::SmallSplash,
            0x10 | 0x11 | 0x12 | 0x13 | 0x15 | 0x1a | 0x1b | 0x50 | 0x51 | 0x52 | 0x53 | 0xf1 => {
                Self::BigSplash
            }
            _ => Self::Dust,
        })
    }
    pub fn flag(self) -> u32 {
        match self {
            Self::TallGrass => 1 << 12,
            Self::LongGrass => 1 << 13,
            Self::SmallSplash => 1 << 14,
            Self::BigSplash => 1 << 15,
            Self::Dust => 1 << 16,
        }
    }
    /// Native helper sets sprite centre to tile+(8,12) for 16x8 impacts,
    /// tile+(8,8) for 16x16. Return the draw origin relative to tile top-left.
    pub fn geometry(self) -> (i32, i32, i32, i32) {
        match self {
            Self::BigSplash | Self::LongGrass => (0, 0, 16, 16),
            _ => (0, 8, 16, 8),
        }
    }
    pub fn animation(self) -> crate::field_animation::FieldAnimation {
        use crate::field_animation::FieldAnimation as A;
        match self {
            Self::Dust => A::dust(),
            Self::TallGrass => A::jump_grass(),
            Self::BigSplash => A::jump_big_splash(),
            Self::SmallSplash => A::jump_small_splash(),
            Self::LongGrass => A::jump_long_grass(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_matches_original_cpu_all_256_behaviors_and_landing_disable_pairs() {
        let csv = include_str!("../../../docs/regression-jump-landing-rom/selection.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let effect =
                JumpImpact::select(r[0] as u8, r[1] != 0, r[2] != 0).map_or(0, JumpImpact::flag);
            assert_eq!(
                0x804 | effect,
                r[3],
                "original behavior {}, land {}, disable {}",
                r[0],
                r[1],
                r[2]
            );
            assert_eq!(r[4], 0x80000001 | (r[1] << 5) | (r[2] << 25));
            count += 1;
        }
        assert_eq!(count, 1024);
    }
    #[test]
    fn all_five_impact_clocks_match_original_animate_sprite_including_long_grass_short_beats() {
        let kinds = [
            JumpImpact::Dust,
            JumpImpact::TallGrass,
            JumpImpact::BigSplash,
            JumpImpact::SmallSplash,
            JumpImpact::LongGrass,
        ];
        let csv = include_str!("../../../docs/regression-jump-landing-rom/animations.csv");
        let mut clock = kinds[0].animation();
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<u8> = line.split(',').map(|v| v.parse().unwrap()).collect();
            if r[1] == 0 {
                clock = kinds[usize::from(r[0])].animation();
            } else {
                clock.advance();
            }
            assert_eq!(
                [
                    clock.command(),
                    clock.delay(),
                    u8::from(clock.beginning()),
                    u8::from(clock.ended())
                ],
                r[2..],
                "native kind {} frame {}",
                r[0],
                r[1]
            );
            count += 1;
        }
        assert_eq!(count, 405);
    }
}
