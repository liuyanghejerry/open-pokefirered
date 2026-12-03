//! SaveBlock2.mapView and SaveMapView/LoadSavedMapView (fieldmap.c:452-518).
//! Coordinates below are map-local; the virtual map adds seven on each axis.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const WIDTH: usize = 15;
pub const HEIGHT: usize = 14;
pub const USED_WORDS: usize = WIDTH * HEIGHT;
pub const WORDS: usize = 0x100;
pub const BYTES: usize = WORDS * 2;
pub const UNDEFINED: u16 = 0x03ff;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionDirection {
    North,
    South,
    West,
    East,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedMapView(Box<[u16; WORDS]>);

impl Default for SavedMapView {
    fn default() -> Self {
        Self(vec![0u16; WORDS].into_boxed_slice().try_into().unwrap_or_else(|_| unreachable!()))
    }
}

impl SavedMapView {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != BYTES {
            return None;
        }
        let mut view = Self::default();
        for (word, raw) in view.0.iter_mut().zip(bytes.chunks_exact(2)) {
            *word = u16::from_le_bytes([raw[0], raw[1]]);
        }
        Some(view)
    }

    pub fn bytes(&self) -> [u8; BYTES] {
        let mut out = [0; BYTES];
        for (raw, &word) in out.chunks_exact_mut(2).zip(self.0.iter()) {
            raw.copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    pub fn words(&self) -> &[u16; WORDS] {
        &self.0
    }

    /// SaveMapView overwrites only 210 words; the remaining 46 are untouched.
    pub fn capture(&mut self, player: (i32, i32), mut block: impl FnMut(i32, i32) -> u16) {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                self.0[y * WIDTH + x] = block(player.0 - 7 + x as i32, player.1 - 7 + y as i32);
            }
        }
    }

    /// Retail FRLG checks 512 words, accidentally reading 256 words after
    /// mapView. Supply those real adjacent words to reproduce that check;
    /// this container never invents or reads beyond its own allocation.
    pub fn should_restore(&self, adjacent_words: &[u16]) -> bool {
        self.0
            .iter()
            .chain(adjacent_words.iter().take(WORDS))
            .any(|&w| w != 0)
    }

    pub fn restore(
        &mut self,
        player: (i32, i32),
        adjacent_words: &[u16],
        mut put: impl FnMut(i32, i32, u16),
    ) -> bool {
        if !self.should_restore(adjacent_words) {
            return false;
        }
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                put(
                    player.0 - 7 + x as i32,
                    player.1 - 7 + y as i32,
                    self.0[y * WIDTH + x],
                );
            }
        }
        self.0.fill(0);
        true
    }

    /// MoveMapViewToBackup after the player has crossed a connection. Copy
    /// the overlap only: vertical crossings keep 15x13, horizontal 14x14.
    /// The newly exposed row/column stays from the new map's InitMap/OnLoad.
    pub fn move_to_connection(
        &mut self,
        player: (i32, i32),
        direction: ConnectionDirection,
        mut put: impl FnMut(i32, i32, u16),
    ) {
        let (dx, dy, sx, sy, width, height) = match direction {
            ConnectionDirection::North => (0, 1, 0, 0, 15, 13),
            ConnectionDirection::South => (0, 0, 0, 1, 15, 13),
            ConnectionDirection::West => (1, 0, 0, 0, 14, 14),
            ConnectionDirection::East => (0, 0, 1, 0, 14, 14),
        };
        for y in 0..height {
            for x in 0..width {
                put(
                    player.0 - 7 + dx + x as i32,
                    player.1 - 7 + dy + y as i32,
                    self.0[(y + sy) * WIDTH + x + sx],
                );
            }
        }
        self.0.fill(0);
    }
}

impl Serialize for SavedMapView {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SavedMapView {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let words = Vec::<u16>::deserialize(deserializer)?;
        let len = words.len();
        let words: Box<[u16; WORDS]> = words.into_boxed_slice().try_into().map_err(|_| {
            serde::de::Error::custom(format!("mapView requires 256 words, got {len}"))
        })?;
        Ok(Self(words))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_connection_directions_copy_native_overlap_and_clear_all_words() {
        use ConnectionDirection::*;
        // Each source word identifies its original row and column.
        let bytes: Vec<_> = (0..WORDS)
            .flat_map(|i| (i as u16 + 1).to_le_bytes())
            .collect();
        for (dir, count, first, last, fresh) in [
            (North, 195, (3, 14, 1), (17, 26, 195), (10, 13)),
            (South, 195, (3, 13, 16), (17, 25, 210), (10, 26)),
            (West, 196, (4, 13, 1), (17, 26, 209), (3, 20)),
            (East, 196, (3, 13, 2), (16, 26, 210), (17, 20)),
        ] {
            let mut view = SavedMapView::from_bytes(&bytes).unwrap();
            let mut writes = Vec::new();
            view.move_to_connection((10, 20), dir, |x, y, word| writes.push((x, y, word)));
            assert_eq!(writes.len(), count, "{dir:?}");
            assert_eq!(writes.first(), Some(&first), "{dir:?}");
            assert_eq!(writes.last(), Some(&last), "{dir:?}");
            assert!(
                !writes.iter().any(|&(x, y, _)| (x, y) == fresh),
                "fresh strip {dir:?}"
            );
            assert_eq!(view.words(), &[0; WORDS]);
        }
    }

    #[test]
    fn native_buffer_preserves_all_words_and_capture_only_replaces_the_rectangle() {
        let bytes: Vec<u8> = (0..BYTES).map(|i| (i * 37) as u8).collect();
        let mut view = SavedMapView::from_bytes(&bytes).unwrap();
        assert_eq!(view.bytes().as_slice(), bytes);
        let tail = view.words()[USED_WORDS..].to_vec();
        view.capture((10, 20), |x, y| ((y as u16) << 8) | x as u16);
        assert_eq!(view.words()[0], 0x0d03);
        assert_eq!(view.words()[14], 0x0d11);
        assert_eq!(view.words()[209], 0x1a11);
        assert_eq!(&view.words()[USED_WORDS..], tail);
        let json = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<SavedMapView>(&json).unwrap(), view);
        assert!(serde_json::from_str::<SavedMapView>("[1,2]").is_err());
        assert!(SavedMapView::from_bytes(&bytes[..511]).is_none());
    }

    #[test]
    fn restore_places_exact_rectangle_then_clears_the_whole_native_buffer() {
        let bytes = [0x81; BYTES];
        let mut view = SavedMapView::from_bytes(&bytes).unwrap();
        let mut writes = Vec::new();
        assert!(view.restore((0, 0), &[], |x, y, word| writes.push((x, y, word))));
        assert_eq!(writes.len(), 210);
        assert_eq!(writes.first(), Some(&(-7, -7, 0x8181)));
        assert_eq!(writes.last(), Some(&(7, 6, 0x8181)));
        assert_eq!(view.words(), &[0; WORDS]);
        assert!(!view.restore((0, 0), &[], |_, _, _| panic!("empty view")));
    }

    #[test]
    fn retail_empty_check_can_be_triggered_by_actual_adjacent_data() {
        let mut view = SavedMapView::default();
        let mut adjacent = [0; WORDS];
        adjacent[255] = 1;
        let mut writes = 0;
        assert!(view.restore((4, 5), &adjacent, |_, _, word| {
            assert_eq!(word, 0);
            writes += 1;
        }));
        assert_eq!(writes, 210);
    }
}
