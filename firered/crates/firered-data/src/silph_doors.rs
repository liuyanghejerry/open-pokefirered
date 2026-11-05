//! Silph Co CARD KEY doors (data/scripts/silphco_doors.inc -> assets/
//! silph_doors.json).
//!
//! Each locked door is a set of bg-event tiles with a Close/Open script pair.
//! The decomp writes `metatile_id | MAPGRID_COLLISION_MASK` while locked and
//! the bare id when unlocked; any door requires `FLAG_HIDE_SILPH_CO_5F_CARD_KEY`
//! to open. The original scripts execute the edits and persist each door's
//! own numeric `FLAG_SILPH_<F>F_DOOR*`; this table supplies reference metadata.

use serde::Deserialize;

const SILPH_DOORS_JSON: &str = include_str!("../../../assets/silph_doors.json");

/// Collision-bits mask for a locked tile (MAPGRID_COLLISION_MASK).
pub const DOOR_COLLISION_MASK: u16 = 0xC00;

#[derive(Deserialize, Debug, Clone)]
pub struct DoorTile {
    pub x: i32,
    pub y: i32,
    /// Metatile label (e.g. `METATILE_SilphCo_HorizontalBarrier_TopLeft`).
    pub meta: String,
    /// Metatile id (0 when the label is unknown — the tile edit is skipped).
    pub id: u16,
    /// 1 = locked tile (collision mask set), 0 = floor.
    pub imp: u8,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SilphDoor {
    pub map: String,
    /// Door flag (`FLAG_SILPH_*F_DOOR*`), set by SetHiddenItemFlag after opening.
    pub flag: String,
    /// The bg-event script that locks the door (`SilphCo_*F_EventScript_Door*`).
    pub lock_script: String,
    /// Tile edits applied when locked (entering the map with the flag unset).
    pub close: Vec<DoorTile>,
    /// Tile edits applied when unlocked (the decomp's Open script).
    pub open: Vec<DoorTile>,
}

impl SilphDoor {
    /// Lower block bits for this source setmetatile. Open tables can retain
    /// impassable wall tiles; the command's own imp argument is authoritative.
    /// The map setter preserves the existing elevation separately.
    pub fn block(&self, tile: &DoorTile) -> u16 {
        if tile.imp != 0 {
            tile.id | DOOR_COLLISION_MASK
        } else {
            tile.id
        }
    }
}

/// All Silph Co doors, from the asset table.
pub fn doors() -> Vec<SilphDoor> {
    serde_json::from_str(SILPH_DOORS_JSON).expect("silph doors parse")
}

/// Door by its bg-event script name (one script per door).
pub fn door_by_script(script: &str) -> Option<SilphDoor> {
    doors().into_iter().find(|d| d.lock_script == script)
}

/// Door for `(map, flag)` pair.
pub fn door_by_flag(map: &str, flag: &str) -> Option<SilphDoor> {
    doors().into_iter().find(|d| d.map == map && d.flag == flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silph_doors_table_imported() {
        let ds = doors();
        assert_eq!(ds.len(), 20, "2F..11F doors");
        // 2F door 1: two barrier tiles with collision + a floor-shade.
        let d1 = door_by_script("SilphCo_2F_EventScript_Door1").expect("2F door1");
        assert_eq!(d1.map, "SilphCo_2F");
        let closed = d1.close[0].clone();
        assert_eq!(closed.imp, 1);
        assert!(d1.block(&closed) & DOOR_COLLISION_MASK != 0);
        assert_eq!(d1.block(&closed) & 0x3FF, closed.id);
        // Open tiles are plain floor (imp 0).
        let open_tile = &d1.open[0];
        assert_eq!(d1.block(open_tile), open_tile.id);
        // Open3FDoor1 retains two impassable wall-edge tiles (silphco_doors.inc).
        let vertical = door_by_script("SilphCo_3F_EventScript_Door1").unwrap();
        assert_eq!(vertical.block(&vertical.open[0]), 839 | 0xC00);
        assert_eq!(vertical.block(&vertical.open[2]), 821);
    }

    #[test]
    fn door_lookup_helpers() {
        assert!(door_by_script("SilphCo_9F_EventScript_Door4").is_some());
        assert!(door_by_script("SilphCo_2F_EventScript_Door3").is_none());
        assert!(door_by_flag("SilphCo_11F", "FLAG_SILPH_11F_DOOR").is_some());
        assert!(door_by_flag("SilphCo_2F", "FLAG_SILPH_2F_DOOR_2").is_some());
    }
}
