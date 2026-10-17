//! Native CameraObject_1 / CameraUpdate grid stepping (BPRE rev0).
//!
//! The map grid origin is independent of a followed sprite's position.
//! CameraObjectReset1 changes the sprite baseline without resetting the grid
//! or its signed sub-tile remainder. This model consumes main sprite x/y, not
//! x2/y2 jump offsets. Map connections must apply their transformed grid origin
//! separately; this is not yet the Game runtime's camera controller.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraGrid {
    position: (i16, i16),
    remainder: (i32, i32),
    followed_position: (i16, i16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraStep {
    /// Native invisible helper's signed data[2]/data[3].
    pub speed: (i16, i16),
    /// CameraMove / UpdateObjectEventsForCameraUpdate tile delta.
    pub tile_delta: (i16, i16),
}

impl CameraGrid {
    pub fn new(position: (i16, i16), followed_position: (i16, i16)) -> Self {
        Self {
            position,
            remainder: (0, 0),
            followed_position,
        }
    }

    pub fn position(&self) -> (i16, i16) {
        self.position
    }
    pub fn remainder(&self) -> (i32, i32) {
        self.remainder
    }

    /// CameraObjectReset1 -> CameraObject_0: replace the baseline; do not
    /// teleport the grid or discard partial movement from the old sprite.
    pub fn follow(&mut self, sprite_position: (i16, i16)) {
        self.followed_position = sprite_position;
    }

    /// CameraMove can replace the origin when crossing a map connection.
    /// Sprite sampling and sub-tile state survive that coordinate transform.
    pub fn set_position(&mut self, position: (i16, i16)) {
        self.position = position;
    }

    /// AnimateSprites visits physical sprite IDs in ascending order. A
    /// helper samples the followed sprite after its callback only when that
    /// sprite is earlier in the pass. The two positions must bracket the
    /// object's sprite callback, not the ScriptMovement task registration.
    pub fn sample_sprite_pass(
        &mut self,
        helper_sprite_id: u8,
        followed_sprite_id: u8,
        before: (i16, i16),
        after: (i16, i16),
    ) -> Option<CameraStep> {
        if helper_sprite_id >= 64 || followed_sprite_id >= 64 {
            return None;
        }
        let position = if followed_sprite_id < helper_sprite_id {
            after
        } else {
            before
        };
        Some(self.sample(position))
    }

    pub fn sample(&mut self, sprite_position: (i16, i16)) -> CameraStep {
        let speed = (
            sprite_position.0.wrapping_sub(self.followed_position.0),
            sprite_position.1.wrapping_sub(self.followed_position.1),
        );
        self.followed_position = sprite_position;
        let (vx, vy) = (i32::from(speed.0), i32::from(speed.1));
        let (x, y) = self.remainder;
        let (mut dx, mut dy) = (0, 0);
        if x == 0 && vx != 0 {
            dx = vx.signum() as i16;
        }
        if y == 0 && vy != 0 {
            dy = vy.signum() as i16;
        }
        if x != 0 && x == -vx {
            dx = vx.signum() as i16;
        }
        // Retail CameraUpdate writes deltaX in this Y return branch. Preserve
        // the original quirk; the native CPU fixture confirms both directions.
        if y != 0 && y == -vy {
            dx = vy.signum() as i16;
        }
        // C signed division truncates toward zero: negative remainders stay
        // negative. rem_euclid would change reversal boundaries.
        self.remainder = ((x + vx) % 16, (y + vy) % 16);
        self.position.0 = self.position.0.wrapping_add(dx);
        self.position.1 = self.position.1.wrapping_add(dy);
        CameraStep {
            speed,
            tile_delta: (dx, dy),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_retarget_match_original_cpu_sprite_stream() {
        let mut rows = include_str!("../../../docs/regression-camera-grid-rom/timeline.csv")
            .lines()
            .skip(1)
            .map(|line| {
                line.split(',')
                    .map(|v| v.parse::<i32>().unwrap())
                    .collect::<Vec<_>>()
            });
        let initial = rows.next().unwrap();
        let mut grid = CameraGrid::new(
            (initial[11] as i16, initial[12] as i16),
            (initial[5] as i16, initial[6] as i16),
        );
        let mut samples = 0;
        for row in rows {
            let sprite = (row[5] as i16, row[6] as i16);
            let previous = grid.position();
            if row[2] == 1 {
                grid.follow(sprite);
            }
            let step = grid.sample(sprite);
            assert_eq!(
                step.speed,
                (row[7] as i16, row[8] as i16),
                "frame {} speed",
                row[0]
            );
            assert_eq!(
                grid.remainder(),
                (row[9], row[10]),
                "frame {} remainder",
                row[0]
            );
            assert_eq!(
                grid.position(),
                (row[11] as i16, row[12] as i16),
                "frame {} grid",
                row[0]
            );
            assert_eq!(
                step.tile_delta,
                (row[11] as i16 - previous.0, row[12] as i16 - previous.1),
                "frame {} delta",
                row[0]
            );
            samples += 1;
        }
        assert_eq!(samples, 52);
    }

    #[test]
    fn real_oak_walk_camera_sampling_matches_both_native_sprite_orders() {
        for csv in [
            include_str!("../../../docs/regression-camera-grid-rom/late-sprite.csv"),
            include_str!("../../../docs/regression-camera-grid-rom/early-sprite.csv"),
        ] {
            let rows = csv.lines().skip(1).map(|line| {
                line.split(',')
                    .map(|v| v.parse::<i32>().unwrap())
                    .collect::<Vec<_>>()
            });
            let mut before = (248, 224);
            let mut grid = CameraGrid::new((6, 8), before);
            let mut count = 0;
            for row in rows {
                let after = (row[3] as i16, row[4] as i16);
                let previous = grid.position();
                let step = grid
                    .sample_sprite_pass(2, row[2] as u8, before, after)
                    .unwrap();
                assert_eq!(
                    step.speed,
                    (row[7] as i16, row[8] as i16),
                    "frame {} speed",
                    row[0]
                );
                assert_eq!(
                    grid.remainder(),
                    (row[9], row[10]),
                    "frame {} remainder",
                    row[0]
                );
                assert_eq!(
                    grid.position(),
                    (row[11] as i16, row[12] as i16),
                    "frame {} grid",
                    row[0]
                );
                assert_eq!(
                    step.tile_delta,
                    (row[11] as i16 - previous.0, row[12] as i16 - previous.1),
                    "frame {} delta",
                    row[0]
                );
                before = after;
                count += 1;
            }
            assert_eq!(count, 248);
        }
    }

    #[test]
    fn sprite_and_grid_short_coordinates_wrap_like_native_fields() {
        let mut grid = CameraGrid::new((i16::MAX, i16::MIN), (i16::MAX, i16::MIN));
        let step = grid.sample((i16::MIN, i16::MAX));
        assert_eq!(step.speed, (1, -1));
        assert_eq!(step.tile_delta, (1, -1));
        assert_eq!(grid.position(), (i16::MIN, i16::MAX));
        assert_eq!(grid.remainder(), (1, -1));
        // A connection transform changes only grid coordinates; subsequent
        // movement still returns to the old sub-tile boundary.
        grid.set_position((7, 9));
        let step = grid.sample((i16::MAX, i16::MIN));
        assert_eq!(step.speed, (-1, 1));
        assert_eq!(grid.remainder(), (0, 0));
        assert_eq!(step.tile_delta, (1, 0));
        assert_eq!(grid.position(), (8, 9));
    }
}
