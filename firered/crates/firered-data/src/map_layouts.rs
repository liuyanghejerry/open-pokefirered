//! Native gMapLayouts indices. Empty slots retain their original IDs.

pub struct Layout {
    pub symbol: &'static str,
    pub width: usize,
    pub height: usize,
    pub border_width: usize,
    pub border_height: usize,
    pub primary_tileset: &'static str,
    pub secondary_tileset: &'static str,
    pub graphics_map: Option<&'static str>,
    border_words: usize,
    offset: usize,
}

include!(concat!(env!("OUT_DIR"), "/static_map_layouts.rs"));

pub fn get(id: u16) -> Option<&'static Layout> {
    STATIC_MAP_LAYOUTS.get(id.checked_sub(1)? as usize)?.as_ref()
}

pub fn id_of(symbol: &str) -> Option<u16> {
    STATIC_MAP_LAYOUTS
        .iter()
        .position(|l| l.as_ref().is_some_and(|l| l.symbol == symbol))
        .map(|i| (i + 1) as u16)
}

pub fn default_id(map: &str) -> Option<u16> {
    STATIC_MAP_DEFAULT_LAYOUTS
        .binary_search_by_key(&map, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_MAP_DEFAULT_LAYOUTS[i].1)
}

impl Layout {
    fn words(&self, offset: usize, count: usize) -> impl Iterator<Item = u16> {
        include_bytes!("../../../assets/map_layouts/blocks.bin")[offset..offset + count * 2]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
    }
    pub fn border(&self) -> impl Iterator<Item = u16> {
        self.words(self.offset, self.border_words)
    }
    pub fn blocks(&self) -> impl Iterator<Item = u16> {
        self.words(
            self.offset + self.border_words * 2,
            self.width * self.height,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_indices_include_holes_and_every_embedded_maps_default() {
        assert_eq!(STATIC_MAP_LAYOUTS.len(), 383);
        assert_eq!(STATIC_MAP_LAYOUTS.iter().filter(|x| x.is_some()).count(), 365);
        assert_eq!(STATIC_MAP_DEFAULT_LAYOUTS.len(), 425);
        let available = crate::GameMap::available();
        for &(name, _) in STATIC_MAP_DEFAULT_LAYOUTS {
            assert!(available.contains(&name), "original map remains available: {name}");
            let id = default_id(name).unwrap();
            let layout = get(id).unwrap();
            assert_eq!(id_of(layout.symbol), Some(id));
            let map = crate::GameMap::load(name).unwrap();
            assert_eq!(map.layout_id(), id);
            assert_eq!(
                (map.map_width(), map.map_height()),
                (layout.width, layout.height),
                "{name}"
            );
            let blocks: Vec<_> = layout.blocks().collect();
            for y in 0..layout.height {
                for x in 0..layout.width {
                    assert_eq!(
                        map.backup_block_at(x as i32, y as i32),
                        Some(blocks[y * layout.width + x]),
                        "{name} at {x},{y}"
                    );
                }
            }
            let border: Vec<_> = layout.border().collect();
            // Native GetBorderBlockAt wraps local coordinates by this layout's
            // actual dimensions, including the seven 3x2 map headers.
            for y in -(layout.border_height as i32)..0 {
                for x in -(layout.border_width as i32)..0 {
                    let bx = x.rem_euclid(layout.border_width as i32) as usize;
                    let by = y.rem_euclid(layout.border_height as i32) as usize;
                    assert_eq!(map.block_at(x, y), border[by * layout.border_width + bx], "{name} border at {x},{y}");
                }
            }
            assert!(
                layout.graphics_map.is_some(),
                "every map header has available graphics: {name}"
            );
            assert!(
                layout.border_width > 0 && layout.border_height > 0,
                "{name}"
            );
        }
        assert!(get(0).is_none());
        assert!(get(384).is_none());
        for (i, row) in STATIC_MAP_LAYOUTS.iter().enumerate() {
            if row.is_none() {
                assert!(get((i + 1) as u16).is_none());
            }
        }
    }
}
