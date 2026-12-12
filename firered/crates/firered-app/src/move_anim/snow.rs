//! Powder Snow and Blizzard launch particles from beyond the screen edge.
use super::{LinearFlight, DISPLAY_HEIGHT, DISPLAY_WIDTH};
use firered_data::trig::{cos_scaled, sin_scaled};

#[derive(Clone, Copy, Debug)]
enum Path {
    Drift { amplitude: i32, phase: u8, step: u8 },
    Approach,
    Orbit(u8),
    Exit,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Snow {
    base: (i32, i32),
    origin: (i32, i32),
    flight: LinearFlight,
    path: Path,
}

fn in_bounds((x, y): (i32, i32), swirl: bool) -> bool {
    // Icy Wind stops the reverse search at the bottom edge of the
    // display. Blizzard and Powder Snow allow one more sprite height.
    let bottom = if swirl { DISPLAY_HEIGHT } else { DISPLAY_HEIGHT + 16 };
    (-16..=DISPLAY_WIDTH + 16).contains(&x) && (-16..=bottom).contains(&y)
}

fn fast_flight(start: (i32, i32), end: (i32, i32), speed: i32) -> LinearFlight {
    let frames = ((end.0 - start.0).abs() << 4) / speed.max(1);
    LinearFlight::with_fractional_bits(frames.max(1), start, end, 4)
}

impl Snow {
    pub(super) fn new(
        anchor: (i32, i32),
        start: (i32, i32),
        target: (i32, i32),
        speed: i32,
        drift: Option<(i32, u8)>,
    ) -> Self {
        let mut flight = fast_flight(start, target, speed);
        // Reverse the direction bits *before* accumulating. Negating the
        // rounded screen offsets instead shifts the entry point by pixels.
        let mut reverse = flight;
        reverse.dx ^= 1;
        reverse.dy ^= 1;
        let mut origin = start;
        while in_bounds(origin, drift.is_none()) && (reverse.dx != 0 || reverse.dy != 0) {
            reverse.advance();
            origin = (start.0 + reverse.x2, start.1 + reverse.y2);
        }
        let path = if let Some((amplitude, step)) = drift {
            Path::Drift {
                amplitude,
                phase: 0,
                step,
            }
        } else {
            // Only the orbiting snowballs recalculate arrival from the edge.
            flight = fast_flight(origin, target, speed);
            Path::Approach
        };
        flight.init = ((origin.0 - anchor.0) as i16, (origin.1 - anchor.1) as i16);
        Self {
            base: origin,
            origin,
            flight,
            path,
        }
    }

    pub(super) fn initial(&self) -> (i16, i16) {
        self.flight.init
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (
            self.origin.0 - self.base.0 + self.flight.x2,
            self.origin.1 - self.base.1 + self.flight.y2,
        )
    }

    fn rebase(&mut self) {
        self.origin.0 += self.flight.x2;
        self.origin.1 += self.flight.y2;
        self.flight.x2 = 0;
        self.flight.y2 = 0;
        self.flight.acc_x = 0;
        self.flight.acc_y = 0;
    }

    pub(super) fn step(&mut self) -> bool {
        if matches!(self.path, Path::Approach) {
            if self.flight.step() {
                return true;
            }
            self.rebase();
            self.path = Path::Orbit(0);
        }
        match &mut self.path {
            Path::Orbit(32) => {
                self.rebase();
                self.path = Path::Exit;
                return true;
            }
            Path::Orbit(tick) => {
                let angle = 128u8.wrapping_add(tick.wrapping_mul(16));
                self.flight.x2 = sin_scaled(angle, -20);
                self.flight.y2 = cos_scaled(angle, 15) + 15;
                *tick += 1;
                return true;
            }
            Path::Drift {
                amplitude,
                phase,
                step,
            } => {
                self.flight.advance();
                self.flight.y2 += sin_scaled(*phase, *amplitude);
                *phase = phase.wrapping_add(*step);
            }
            Path::Exit => self.flight.advance(),
            Path::Approach => unreachable!(),
        }
        in_bounds((
            self.origin.0 + self.flight.x2,
            self.origin.1 + self.flight.y2,
        ), matches!(self.path, Path::Exit))
    }
}
