//! CalcWhetherObjectIsOffscreen uses signed 16-bit sprite arithmetic and
//! graphics-info dimensions, independently of the ObjectEvent invisible bit.
use crate::object_events::{Flag, ObjectEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteBounds {
    pub position: (i16, i16),
    pub offset: (i16, i16),
    pub corner: (i8, i8),
    pub camera_offset: Option<(i16, i16)>,
    pub dimensions: (u16, u16),
    /// Current map is SSAnne_Exterior and object local ID is 1. Graphics ID
    /// and object's home map do not gate this original special case.
    pub ss_anne_departure: bool,
}
impl SpriteBounds {
    pub fn origin(self) -> (i16, i16) {
        let (cx, cy) = self.camera_offset.unwrap_or((0, 0));
        (
            self.position
                .0
                .wrapping_add(self.offset.0)
                .wrapping_add(i16::from(self.corner.0))
                .wrapping_add(cx),
            self.position
                .1
                .wrapping_add(self.offset.1)
                .wrapping_add(i16::from(self.corner.1))
                .wrapping_add(cy),
        )
    }
    pub fn offscreen(self) -> bool {
        let (x, y) = self.origin();
        let right = x.wrapping_add(self.dimensions.0 as i16);
        let bottom = y.wrapping_add(self.dimensions.1 as i16);
        x >= 256
            || right < if self.ss_anne_departure { -32 } else { -16 }
            || y >= 176
            || bottom < -16
    }
}
impl ObjectEvent {
    /// UpdateObjectEventVisibility resets offScreen each callback and writes
    /// Sprite.invisible as invisible || offScreen. Other ObjectEvent bits stay.
    pub fn update_visibility(&mut self, bounds: SpriteBounds) -> bool {
        self.set_flag(Flag::OffScreen, bounds.offscreen());
        self.has_flag(Flag::Invisible) || self.has_flag(Flag::OffScreen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_visibility_matches_all_original_signed_edges_offsets_and_ship_cases() {
        let graphics = crate::object_graphics::ObjectGraphics::shared();
        let vars = crate::vars::VarStore::new();
        let csv = include_str!("../../../docs/regression-object-visibility-rom/visibility.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<i64> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let bounds = SpriteBounds {
                position: (r[1] as i16, r[2] as i16),
                offset: (31, -23),
                corner: (-8, -16),
                camera_offset: if r[3] != 0 { Some((87, -63)) } else { None },
                dimensions: graphics.dimensions(r[0] as u8, &vars),
                ss_anne_departure: r[4] != 0,
            };
            let mut event = ObjectEvent::default();
            let flags = 0xa5000001 | ((r[5] as u32) << 13) | ((r[6] as u32) << 14);
            let mut raw = event.bytes();
            raw[..4].copy_from_slice(&flags.to_le_bytes());
            event = ObjectEvent::from_bytes(raw);
            let invisible = event.update_visibility(bounds);
            assert_eq!(event.flags(), r[7] as u32, "native row {count}");
            assert_eq!(
                0xa1 | ((r[3] as u8) << 1) | if invisible { 4 } else { 0 },
                r[8] as u8,
                "sprite row {count}"
            );
            count += 1;
        }
        assert_eq!(count, 24960);
    }
    #[test]
    fn all_graphics_info_dimensions_match_original_pointer_lookup() {
        let graphics = crate::object_graphics::ObjectGraphics::shared();
        let mut vars = crate::vars::VarStore::new();
        let csv = include_str!("../../../docs/regression-object-visibility-rom/dimensions.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<u16> = line.split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(graphics.dimensions(r[0] as u8, &vars), (r[1], r[2]));
            count += 1;
        }
        assert_eq!(count, 152);
        vars.set("VAR_0x4010", 151);
        assert_eq!(graphics.dimensions(240, &vars), (128, 64));
        vars.set("VAR_0x4010", 241);
        assert_eq!(graphics.dimensions(240, &vars), (16, 16));
        assert_eq!(graphics.dimensions(200, &vars), (16, 16));
    }
}
