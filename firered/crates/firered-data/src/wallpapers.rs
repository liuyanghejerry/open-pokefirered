//! PC-box wallpapers (graphics/pokemon_storage/wallpapers/): the 16
//! wallpaper tile sheets from the decomp, ordered per the WALLPAPER_*
//! enum (forest, city, desert, savanna, crag, volcano, snow, cave,
//! beach, seafloor, river, sky, stars, pokecenter, tiles, simple).
//! Each raster is the wallpaper's 64-wide tile sheet (RGBA), laid out
//! per its own height (32..64) — the renderer tiles it horizontally.

use std::sync::OnceLock;

const WALLPAPERS_JSON: &str = include_str!("../../../assets/wallpapers.json");
const WALLPAPERS_BIN: &[u8] = include_bytes!("../../../assets/wallpapers.bin");

/// Raster width of every wallpaper sheet (4 tile columns).
pub const WALLPAPER_W: u32 = 64;

#[derive(Debug, Clone)]
pub struct Wallpaper {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    offset: usize,
}

pub fn wallpaper(idx: u8) -> Option<&'static Wallpaper> {
    table().get(idx as usize)
}

pub fn pixels(w: &Wallpaper) -> &'static [u8] {
    WALLPAPERS_BIN.get(w.offset..w.offset + (w.w as usize) * (w.h as usize) * 4).unwrap_or(&[])
}

fn table() -> &'static Vec<Wallpaper> {
    static TABLE: OnceLock<Vec<Wallpaper>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: &'static json::Wallpapers =
            Box::leak(Box::new(serde_json::from_str(WALLPAPERS_JSON).expect("wallpapers parse")));
        raw.meta
            .iter()
            .scan(0usize, |offset, m| {
                let w = Wallpaper {
                    name: m.name.as_str(),
                    w: m.w,
                    h: m.h,
                    offset: *offset,
                };
                *offset += (m.w as usize) * (m.h as usize) * 4;
                Some(w)
            })
            .collect()
    })
}

mod json {
    use serde::Deserialize;
    #[derive(Deserialize)]
    pub struct Meta {
        pub name: String,
        pub w: u32,
        pub h: u32,
    }
    #[derive(Deserialize)]
    pub struct Wallpapers {
        pub meta: Vec<Meta>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 16 wallpapers, 64-wide, heights 32..64 — matching the decomp's
    /// WALLPAPER_* enum order and the InitPokemonStore default cycle
    /// (wallpaper = boxId % 4 covers FOREST/CITY/DESERT/SAVANNA).
    #[test]
    fn wallpapers_match_decomp_order() {
        assert_eq!(wallpaper(0).unwrap().name, "forest");
        assert_eq!(wallpaper(1).unwrap().name, "city");
        assert_eq!(wallpaper(2).unwrap().name, "desert");
        assert_eq!(wallpaper(3).unwrap().name, "savanna");
        assert_eq!(wallpaper(15).unwrap().name, "simple");
        assert!(wallpaper(16).is_none());
        for i in 0..16 {
            let w = wallpaper(i).unwrap();
            assert_eq!(w.w, WALLPAPER_W);
            assert!((32..=64).contains(&w.h));
            assert!(!pixels(w).is_empty());
        }
    }
}
