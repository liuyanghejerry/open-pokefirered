//! SaveBlock1.escapeWarp, including alignment byte 3. This stores destination
//! data; it does not decide map permission or run the escape field task.
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EscapeWarp(pub [u8; 8]);

impl EscapeWarp {
    pub const DUMMY: Self = Self([255, 255, 255, 0, 255, 255, 255, 255]);

    /// SetEscapeWarp / SetWarpData parameters have signed eight-bit width.
    /// The alignment byte is not written by either original function.
    pub fn set(&mut self, group: u8, number: u8, id: u8, x: i32, y: i32) {
        self.0[0] = group;
        self.0[1] = number;
        self.0[2] = id;
        self.0[4..6].copy_from_slice(&(x as i8 as i16).to_le_bytes());
        self.0[6..8].copy_from_slice(&(y as i8 as i16).to_le_bytes());
    }

    pub fn set_map(&mut self, name: &str, id: i8, x: i32, y: i32) -> bool {
        let Some(map) = crate::rom_maps::map_numeric_of(name) else {
            return false;
        };
        self.set((map >> 8) as u8, map as u8, id as u8, x, y);
        true
    }

    pub fn map(&self) -> Option<&'static str> {
        crate::heal_locations::LastHealWarp(self.0).map()
    }
    pub fn warp_id(&self) -> i8 {
        self.0[2] as i8
    }
    pub fn coords(&self) -> (i16, i16) {
        (
            i16::from_le_bytes([self.0[4], self.0[5]]),
            i16::from_le_bytes([self.0[6], self.0[7]]),
        )
    }

    /// Legacy tuples lost the warp ID and padding. Preserve their observed
    /// signed16 coordinates once; do not pretend to recover setter history.
    /// Missing legacy data follows the original cleared SaveBlock1 bytes.
    pub fn from_legacy(legacy: Option<&(String, i32, i32)>) -> Self {
        let Some((name, x, y)) = legacy else {
            return Self::default();
        };
        let Some(map) = crate::rom_maps::map_numeric_of(name) else {
            return Self::DUMMY;
        };
        let mut raw = Self::default();
        raw.0[0] = (map >> 8) as u8;
        raw.0[1] = map as u8;
        raw.0[2] = 255;
        raw.0[4..6].copy_from_slice(&(*x as i16).to_le_bytes());
        raw.0[6..8].copy_from_slice(&(*y as i16).to_le_bytes());
        raw
    }

    /// UpdateEscapeWarp uses map types, preserves Viridian Forest's script
    /// destination, and writes one tile south unless facing south already.
    pub fn update_entry(
        &mut self,
        source: &str,
        source_outdoor: bool,
        destination_outdoor: bool,
        facing: u8,
        x: i32,
        y: i32,
    ) -> bool {
        if !source_outdoor || destination_outdoor || source == "ViridianForest" {
            return false;
        }
        self.set_map(source, -1, x, y.wrapping_add(i32::from(facing != 1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bytes(s: &str) -> [u8; 8] {
        s.as_bytes()
            .chunks(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }
    #[test]
    fn original_setter_and_whole_destination_copy() {
        let mut count = 0;
        for row in include_str!("../../../docs/regression-escape-warp-rom/trace.csv")
            .lines()
            .skip(1)
        {
            let v: Vec<_> = row.split(',').collect();
            let mut warp = EscapeWarp(bytes(v[7]));
            if v[0] == "0" {
                warp.set(
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                    v[4].parse().unwrap(),
                    v[5].parse().unwrap(),
                    v[6].parse().unwrap(),
                );
            }
            assert_eq!(warp.0, bytes(v[8]), "{row}");
            assert_eq!(warp.0, bytes(v[9]), "original whole WarpData copy {row}");
            assert_eq!(warp.0[3], bytes(v[7])[3]);
            count += 1;
        }
        assert_eq!(count, 2112);
    }

    #[test]
    fn original_entry_gates_facing_delta_and_signed_coordinates() {
        let mut count = 0;
        for row in include_str!("../../../docs/regression-escape-warp-rom/entry.csv")
            .lines()
            .skip(1)
        {
            let v: Vec<_> = row.split(',').collect();
            let mut warp = EscapeWarp(bytes(v[5]));
            let outdoor = |name| matches!(name, "Route4" | "PalletTown" | "ViridianForest");
            warp.update_entry(
                v[0],
                outdoor(v[0]),
                outdoor(v[1]),
                v[2].parse().unwrap(),
                v[3].parse::<i32>().unwrap() - 7,
                v[4].parse::<i32>().unwrap() - 7,
            );
            assert_eq!(warp.0, bytes(v[6]), "{row}");
            assert_eq!(
                v[7], v[8],
                "native UpdateEscapeWarp retains destination cache"
            );
            count += 1;
        }
        assert_eq!(count, 400);
    }

    #[test]
    fn legacy_migration_preserves_observed_coords_without_recovering_lost_history() {
        let tuple = ("Route4".into(), 200, -300);
        let mut warp = EscapeWarp::from_legacy(Some(&tuple));
        assert_eq!(warp.coords(), (200, -300));
        assert_eq!(warp.warp_id(), -1);
        warp.set_map("Route4", -1, 200, -300);
        assert_eq!(warp.coords(), (-56, -44));
        assert_eq!(EscapeWarp::from_legacy(None).0, [0; 8]);
    }
}
