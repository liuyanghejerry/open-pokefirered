//! Original 16-bank tileset palette arrays. Colour-zero words are retained;
//! the RGBA map renderer's transparency conversion is not a palette source.
use std::sync::OnceLock;

pub struct TilesetPalette {
    pub symbol: String,
    pub key: String,
    pub secondary: bool,
    pub colors: [u16; 256],
}

#[derive(serde::Deserialize)]
struct Index { sets: Vec<Entry> }
#[derive(serde::Deserialize)]
struct Entry { symbol:String, key:String, secondary:bool, offset:usize, words:usize }

pub fn sets() -> &'static [TilesetPalette] {
    static TABLE: OnceLock<Vec<TilesetPalette>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let bytes = include_bytes!("../../../assets/field_tileset_palettes_native/palettes.bin");
        let index:Index = serde_json::from_str(include_str!("../../../assets/field_tileset_palettes_native/index.json"))
            .expect("original tileset palette index");
        index.sets.into_iter().map(|row| {
            assert_eq!(row.words,256,"whole original tileset palette table");
            let raw = &bytes[row.offset..row.offset + row.words * 2];
            let colors = std::array::from_fn(|i|u16::from_le_bytes([raw[i*2],raw[i*2+1]]));
            TilesetPalette {symbol:row.symbol,key:row.key,secondary:row.secondary,colors}
        }).collect()
    })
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
#[path = "../../../../assets/recreation-navel-rock/tests/field_tileset_palette_native_001.rs"]
mod tests;
