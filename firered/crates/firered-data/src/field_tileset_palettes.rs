//! Original 16-bank tileset palette arrays. Colour-zero words are retained;
//! the RGBA map renderer's transparency conversion is not a palette source.

pub struct TilesetPalette {
    pub symbol: &'static str,
    pub key: &'static str,
    pub secondary: bool,
    pub colors: [u16; 256],
}

include!(concat!(env!("OUT_DIR"), "/static_tileset_palettes.rs"));

#[inline]
pub fn sets() -> &'static [TilesetPalette] {
    STATIC_TILESET_PALETTES
}

pub fn for_symbol(symbol:&str) -> Option<&'static TilesetPalette> {
    sets().iter().find(|set|set.symbol==symbol)
}

/// GameMap::tileset_keys preserves the actual loaded tileset identity, also
/// when SetCurrentMapLayout replaces a trainer-tower layout's graphics.
pub fn for_key(key:&str) -> Option<&'static TilesetPalette> {
    sets().iter().find(|set|set.key==key)
}

#[cfg(test)]
#[path = "tests/field_tileset_palettes_tests.rs"]
mod tests;
