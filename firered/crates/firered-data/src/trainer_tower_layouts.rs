//! InitTrainerTowerFloor's sFloorLayouts selector. Mixed runs select each
//! floor's own challenge type; they have no fourth kind of floor layout.

use std::{collections::BTreeMap, sync::OnceLock};

#[derive(serde::Deserialize)]
pub struct FloorLayout {
    pub width: usize,
    pub height: usize,
    pub border_width: usize,
    pub border_height: usize,
    pub primary_tileset: String,
    pub secondary_tileset: String,
    /// Complete native block words, including collision and elevation bits.
    pub blocks: Vec<u16>,
    pub border: Vec<u16>,
}
#[derive(serde::Deserialize)]
struct Tables {
    floors: [[String; 3]; 8],
    layouts: BTreeMap<String, FloorLayout>,
}
fn tables() -> &'static Tables {
    static TABLE: OnceLock<Tables> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/trainer_tower_layouts.json"))
            .expect("native tower layout table parses")
    })
}
/// One-based floor and SINGLE/DOUBLE/KNOCKOUT from CURR_FLOOR.challengeType.
/// MIXED is a run mode, never a layout selector.
pub fn floor_layout_symbol(floor: usize, challenge: &str) -> Option<&'static str> {
    let col = match challenge {
        "SINGLE" => 0,
        "DOUBLE" => 1,
        "KNOCKOUT" => 2,
        _ => return None,
    };
    Some(
        tables()
            .floors
            .get(floor.checked_sub(1)?)?
            .get(col)?
            .as_str(),
    )
}

pub fn floor_layout(floor: usize, challenge: &str) -> Option<&'static FloorLayout> {
    tables().layouts.get(floor_layout_symbol(floor, challenge)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::GameMap;

    #[test]
    fn layouts_keep_all_raw_grid_bits_and_native_borders() {
        for floor in 1..=8 {
            let mut map = GameMap::load(&format!("TrainerTower_{floor}F")).unwrap();
            for challenge in ["SINGLE", "DOUBLE", "KNOCKOUT"] {
                let l = floor_layout(floor, challenge).unwrap();
                assert_eq!(l.blocks.len(), l.width * l.height);
                assert_eq!(l.border.len(), l.border_width * l.border_height);
                assert!(map.apply_trainer_tower_layout(floor, challenge));
                for y in 0..l.height {
                    for x in 0..l.width {
                        assert_eq!(map.block_at(x as i32, y as i32), l.blocks[y * l.width + x]);
                    }
                }
                for y in -4i32..0 {
                    for x in -4i32..0 {
                        let i = y.rem_euclid(l.border_height as i32) as usize * l.border_width
                            + x.rem_euclid(l.border_width as i32) as usize;
                        assert_eq!(map.block_at(x, y), l.border[i]);
                    }
                }
            }
        }
        for (floor, challenge) in [(0, "SINGLE"), (9, "SINGLE"), (1, "MIXED")] {
            assert!(floor_layout(floor, challenge).is_none());
        }
    }

    #[test]
    fn layout_swap_is_a_new_baseline_for_runtime_metatile_edits() {
        let mut map = GameMap::load("TrainerTower_1F").unwrap();
        let default = map.block_at(7, 11);
        map.set_block(7, 11, 0);
        assert!(map.apply_trainer_tower_layout(1, "DOUBLE"));
        let double = map.block_at(7, 11);
        assert_ne!(
            default, double,
            "the doubles aisle differs from the singles room"
        );
        map.set_block(7, 11, 0);
        map.restore_blocks();
        assert_eq!(map.block_at(7, 11), double);
        assert!(map.apply_trainer_tower_layout(1, "SINGLE"));
        assert_eq!(map.block_at(7, 11), default);
        let mut outside = GameMap::load("PalletTown").unwrap();
        assert!(!outside.apply_trainer_tower_layout(1, "DOUBLE"));
    }
}
