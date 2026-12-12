//! Gust and Wing Attack callbacks from battle_anim_flying.c.
use super::LinearFlight;

#[derive(Clone, Debug)]
pub(super) enum Gust {
    Orbit { init: (i16, i16), ticks: u16, angle: u8, offset: (i32, i32) },
    ToTarget { flight: LinearFlight, translating: bool },
}

impl Gust {
    pub(super) fn orbit(init: (i16, i16), combined: bool) -> Self {
        let mut gust = Self::Orbit { init, ticks: 0, angle: 191, offset: (0, 0) };
        // AnimEllipticalGust calls its step from the initializer.
        gust.step(false);
        if combined { gust.step(false); }
        gust
    }

    pub(super) fn step(&mut self, affine_ended: bool) -> bool {
        match self {
            Self::Orbit { ticks, angle, offset, .. } => {
                let sine = firered_data::trig::sine_table();
                *offset = (i32::from(sine[usize::from(*angle)]) * 32 >> 8,
                    i32::from(sine[usize::from(angle.wrapping_add(64))]) * 8 >> 8);
                *angle = angle.wrapping_add(5);
                *ticks += 1;
                *ticks != 71
            }
            Self::ToTarget { flight, translating } => {
                if *translating { flight.step_direct() } else {
                    // RunStoredCallbackWhenAffineAnimEnds installs the movement
                    // callback. Its first translation is on the next pass.
                    *translating = affine_ended;
                    true
                }
            }
        }
    }

    pub(super) fn initial(&self) -> (i16, i16) {
        match self {
            Self::Orbit { init, .. } => *init,
            Self::ToTarget { flight, .. } => flight.init,
        }
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        match self {
            Self::Orbit { offset, .. } => *offset,
            Self::ToTarget { flight, .. } => (flight.x2, flight.y2),
        }
    }
}
