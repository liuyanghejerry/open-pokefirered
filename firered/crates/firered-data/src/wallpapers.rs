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
pub const NAMES: [&str; 16] = ["forest","city","desert","savanna","crag","volcano","snow","cave","beach","seafloor","river","sky","stars","pokecenter","tiles","simple"];
const PLANES: [&[u8];16] = [
    include_bytes!("../../../assets/pokemon_storage/wallpapers/forest.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/city.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/desert.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/savanna.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/crag.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/volcano.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/snow.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/cave.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/beach.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/seafloor.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/river.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/sky.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/stars.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/pokecenter.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/tiles.bin"),
    include_bytes!("../../../assets/pokemon_storage/wallpapers/simple.bin"),
];

/// Complete 20x18 tilemap plane; indexed atlas geometry stays separate.
pub fn plane(index:u8)->&'static [u8]{
    let index=if index<16{index as usize}else{0};
    crate::studio_screen_art::layer(&format!("storage_wallpaper_{}",NAMES[index])).unwrap_or(PLANES[index])
}

/// Global full-screen overrides retain priority over per-wallpaper artwork.
pub fn background(index:u8)->&'static [u8]{
    if let Some(global)=crate::studio_screen_art::layer("storage_bg"){return global}
    static BACKGROUNDS:[OnceLock<Vec<u8>>;16]=[const {OnceLock::new()};16];
    let index=if index<16{index as usize}else{0};
    BACKGROUNDS[index].get_or_init(||{
        let mut output=vec![0;240*160*4];let wall=plane(index as u8);
        for y in 0..144{for x in 0..160{let src=(y*160+x)*4;let dst=((y+16)*240+x+80)*4;if wall[src+3]!=0{output[dst..dst+4].copy_from_slice(&wall[src..src+4]);}}}
        let interface=include_bytes!("../../../assets/pokemon_storage/interface_base.bin");
        for (dst,src) in output.chunks_exact_mut(4).zip(interface.chunks_exact(4)){if src[3]!=0{dst.copy_from_slice(src);}}
        output
    })
}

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
    #[test]
    fn complete_native_planes_and_default_screen_are_preserved() {
        let canonical=|raw:&[u8]|raw.chunks_exact(4).flat_map(|p|if p[3]==0{[0,0,0,0]}else{[p[0],p[1],p[2],p[3]]}).collect::<Vec<_>>();
        let native=include_bytes!("../../../assets/pokemon_storage/screen_base.bin");
        assert_eq!(canonical(background(0)),canonical(native));
        let mut screens=std::collections::HashSet::new();
        for index in 0..16 {assert_eq!(plane(index).len(),160*144*4);assert_eq!(background(index).len(),240*160*4);assert!(screens.insert(canonical(background(index))),"wallpaper {index} must be distinct");}
        assert_eq!(background(255),background(0));assert_eq!(plane(255),plane(0));
    }
}
