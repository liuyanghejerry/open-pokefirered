//! Native FldEff_Shadow geometry and masks. The shadow sprite uses palette
//! slot zero, index 15 (black in the player palette), with index zero transparent.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowInfo {
    pub height: u8,
    pub size: u8,
    pub y_offset: i32,
}

pub fn graphics_info(id: u8) -> ShadowInfo {
    static TABLE: OnceLock<Vec<[u8; 2]>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../assets/field_effects/shadow_metadata.json"
        ))
        .expect("native shadow metadata")
    });
    // GetObjectEventGraphicsInfo's invalid-ID fallback; variable IDs must
    // first pass through ObjectGraphics::info_id, which resolves VarGet once.
    let [height, size] = table[usize::from(if id < 152 { id } else { 16 })];
    ShadowInfo {
        height,
        size,
        y_offset: i32::from(height / 2) - if size == 3 { 16 } else { 4 },
    }
}

pub fn mask(size: u8) -> (usize, usize, &'static [u8]) {
    match size {
        0 => (
            8,
            8,
            include_bytes!("../../../assets/field_effects/shadow_small.bin"),
        ),
        1 => (
            16,
            8,
            include_bytes!("../../../assets/field_effects/shadow_medium.bin"),
        ),
        2 => (
            32,
            8,
            include_bytes!("../../../assets/field_effects/shadow_large.bin"),
        ),
        3 => (
            64,
            32,
            include_bytes!("../../../assets/field_effects/shadow_extra_large.bin"),
        ),
        _ => panic!("invalid native shadow size"),
    }
}

/// UpdateShadowFieldEffect checks grass only at currentCoords; reflective
/// and surfable terrain at both currentCoords and previousCoords.
pub fn suppressed(current: u16, previous: u16) -> bool {
    fn water_or_reflective(b: u16) -> bool {
        matches!(b, 0x10..=0x13 | 0x15 | 0x16 | 0x1a | 0x1b | 0x23 | 0x50..=0x53)
    }
    matches!(current, 0x02 | 0xd1) || water_or_reflective(current) || water_or_reflective(previous)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_graphics_geometry_and_masks_cover_all_entries() {
        assert_eq!(
            graphics_info(0),
            ShadowInfo {
                height: 32,
                size: 1,
                y_offset: 12
            }
        );
        assert_eq!(graphics_info(152), graphics_info(16));
        for id in 0..152 {
            let info = graphics_info(id);
            assert!(info.size < 4);
            let (w, h, bytes) = mask(info.size);
            assert_eq!(bytes.len(), w * h / 2);
        }
        for size in 0..4 {
            let (w, h, bytes) = mask(size);
            assert_eq!(bytes.len(), w * h / 2);
            assert!(bytes.iter().any(|b| *b != 0));
            assert!(bytes.iter().all(|b| matches!(*b, 0 | 15 | 240 | 255)));
        }
    }

    #[test]
    fn native_shadow_ground_tests_are_asymmetric_for_grass() {
        assert!(suppressed(0x02, 0));
        assert!(suppressed(0xd1, 0));
        assert!(!suppressed(0, 0x02));
        for b in [
            0x10, 0x11, 0x12, 0x13, 0x15, 0x16, 0x1a, 0x1b, 0x23, 0x50, 0x51, 0x52, 0x53,
        ] {
            assert!(suppressed(b, 0));
            assert!(suppressed(0, b));
        }
        for b in [0x03, 0x0b, 0x17, 0x19, 0x20, 0x21, 0x22] {
            assert!(!suppressed(b, b));
        }
    }
}
