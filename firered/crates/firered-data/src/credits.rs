//! The end-credits roll (src/credits.c `DoCredits`): the (role, staff)
//! pages shown after each Hall of Fame entry. The table is
//! `sCreditsTexts` with its strings resolved from strings.c (42 default
//! pages; the terminator is dropped). Studio can author a different list. Scene backgrounds and the
//! THE END art retain native fallbacks and optional Studio artwork bindings.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const CREDITS_JSON: &str = include_str!("../../../assets/credits.json");

fn authored(name:&str)->Option<&'static [u8]>{
    static ART:OnceLock<std::collections::HashMap<String,Vec<u8>>>=OnceLock::new();
    ART.get_or_init(||{
        let mut dimensions:Vec<(String,usize,usize)>=vec![("credits_circle".into(),160,160),("credits_the_end".into(),240,160),("credits_copyright".into(),240,160)];
        for n in ["city","dirt","grass"]{dimensions.push((format!("credits_ground_{n}"),64,256));}
        let scenes:std::collections::BTreeMap<String,serde_json::Value>=serde_json::from_str(include_str!("../../../assets/credits_scenes.json")).expect("credits scenes");
        for (n,e) in scenes{dimensions.push((format!("credits_scene_{n}"),e["w"].as_u64().unwrap()as usize,e["h"].as_u64().unwrap()as usize));}
        let mut result=std::collections::HashMap::new();
        for (name,w,h) in dimensions{if let Some(padded)=crate::studio_screen_art::layer(&name){
            let stride=w.div_ceil(16)*16;let mut pixels=Vec::with_capacity(w*h*4);
            for y in 0..h{pixels.extend_from_slice(&padded[y*stride*4..(y*stride+w)*4]);}
            result.insert(name,pixels);
        }}result
    }).get(name).map(Vec::as_slice)
}

fn native_closing(name:&str)->&'static [u8]{
    static IMAGES:OnceLock<std::collections::HashMap<&'static str,Vec<u8>>>=OnceLock::new();
    IMAGES.get_or_init(||{
        let mut result=std::collections::HashMap::new();
        for (name,w,atlas,map) in [
            ("credits_the_end",112usize,include_bytes!("../../../assets/credits_the_end.bin").as_slice(),include_bytes!("../../../assets/credits_the_end_map.bin").as_slice()),
            ("credits_copyright",88usize,include_bytes!("../../../assets/credits_copyright.bin").as_slice(),include_bytes!("../../../assets/credits_copyright_map.bin").as_slice())]{
            let mut pixels=Vec::with_capacity(240*160*4);
            for y in 0..160{for x in 0..240{let k=(y/8*32+x/8)*2;let e=u16::from_le_bytes([map[k],map[k+1]])as usize;
                let t=e&1023;let sx=if e&1024!=0{7-x%8}else{x%8};let sy=if e&2048!=0{7-y%8}else{y%8};
                let src=((t/(w/8)*8+sy)*w+t%(w/8)*8+sx)*4;pixels.extend_from_slice(&atlas[src..src+4]);
            }}result.insert(name,pixels);
        }result
    })[name].as_slice()
}

/// One credits page: the role title and the staff names under it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreditsPage {
    #[serde(default)]
    pub id: String,
    pub title: String,
    pub names: String,
}

/// All credits pages in roll order.
pub fn pages() -> &'static Vec<CreditsPage> {
    static PAGES: OnceLock<Vec<CreditsPage>> = OnceLock::new();
    PAGES.get_or_init(|| {
        let mut pages:Vec<CreditsPage>=serde_json::from_str(CREDITS_JSON).expect("credits parse");
        for (index,page) in pages.iter_mut().enumerate(){if page.id.is_empty(){page.id=format!("native_{index:03}");}}
        pages
    })
}

/// Stable timeline lookup, independent of display order.
pub fn page_by_id(id:&str)->Option<&'static CreditsPage>{pages().iter().find(|page|page.id==id)}

/// Logical affine ring. New artwork binds the composed 160x160 canvas;
/// legacy atlas bindings are composed through the original one-byte tilemap.
pub fn circle() -> (u32,u32,&'static [u8]) {
    if let Some(pixels)=authored("credits_circle") { return (160,160,pixels); }
    static LEGACY:OnceLock<Option<Vec<u8>>> = OnceLock::new();
    let legacy=LEGACY.get_or_init(||authored("credits_scene_white_circle").map(|atlas|{
        let map=include_bytes!("../../../assets/credits_circle_map.bin");
        let mut pixels=Vec::with_capacity(160*160*4);
        for y in 48..208 {for x in 48..208 {
            let tile=map[y/8*32+x/8] as usize;
            let i=((tile/8*8+y%8)*64+tile%8*8+x%8)*4;
            pixels.extend_from_slice(&atlas[i..i+4]);
        }}pixels
    }));
    (160,160,legacy.as_deref().unwrap_or_else(|| crate::packed_rgba::CREDITS_CIRCLE_PACKED.as_static_slice()))
}

/// Editable presentation sequence; staff content remains in credits.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreditsScene {
    pub sprite: String,
    pub ground: String,
    pub halo: bool,
    pub pages: usize,
    pub x: i32,
    pub y: i32,
    pub frame_ticks: u32,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreditsPlayback {
    pub page_frames: u32,
    pub copyright_frames: u32,
    pub scroll_speed: u32,
    pub scenes: Vec<CreditsScene>,
}
pub fn playback() -> &'static CreditsPlayback {
    static VALUE: OnceLock<CreditsPlayback> = OnceLock::new();
    VALUE.get_or_init(||serde_json::from_str(include_str!("../../../assets/credits_playback.json")).expect("credits playback"))
}
impl CreditsPlayback {
    /// Global scene ordinal preserves ground cycling when the sequence repeats.
    pub fn scene(&self, page: usize) -> Option<(&CreditsScene, usize)> {
        let total: usize = self.scenes.iter().map(|s|s.pages).sum();
        if total == 0 { return None; }
        let mut remaining = page % total;
        for (index, scene) in self.scenes.iter().enumerate() {
            if remaining < scene.pages { return Some((scene, page / total * self.scenes.len() + index)); }
            remaining -= scene.pages;
        }
        None
    }
}

/// A credits closing screen (the_end / copyright), composed RGBA, 240×160.
pub struct CreditsImage {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    pub pixels: &'static [u8],
}

/// Native atlas tiles composed through the original credits tilemaps.
pub fn credits_image(name: &str) -> Option<&'static CreditsImage> {
    static TABLE: OnceLock<Vec<CreditsImage>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        vec![
            CreditsImage {
                name: "credits_the_end",
                w: 240,
                h: 160,
                pixels: authored("credits_the_end").unwrap_or_else(||native_closing("credits_the_end")),
            },
            CreditsImage {
                name: "credits_copyright",
                w: 240,
                h: 160,
                pixels: authored("credits_copyright").unwrap_or_else(||native_closing("credits_copyright")),
            },
        ]
    });
    table.iter().find(|i| i.name == name)
}

/// Ground sprite sheets: eight 64x32 poses, vertically stacked (64x256).
pub struct CreditsGround {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    pub pixels: &'static [u8],
}

/// The three ground sheets, in scene-cycle order.
pub fn grounds() -> &'static Vec<CreditsGround> {
    #[cfg(target_os = "none")]
    {
        struct SyncGrounds(core::cell::UnsafeCell<Vec<CreditsGround>>);
        unsafe impl Sync for SyncGrounds {}
        static SLOT: SyncGrounds = SyncGrounds(core::cell::UnsafeCell::new(Vec::new()));
        let p0 = authored("credits_ground_city").unwrap_or_else(|| crate::packed_rgba::CREDITS_GROUNDS_PACKED[0].as_static_slice());
        let p1 = authored("credits_ground_dirt").unwrap_or_else(|| crate::packed_rgba::CREDITS_GROUNDS_PACKED[1].as_static_slice());
        let p2 = authored("credits_ground_grass").unwrap_or_else(|| crate::packed_rgba::CREDITS_GROUNDS_PACKED[2].as_static_slice());
        unsafe {
            let v = &mut *SLOT.0.get();
            v.clear();
            v.push(CreditsGround { name: "ground_city", w: 64, h: 256, pixels: p0 });
            v.push(CreditsGround { name: "ground_dirt", w: 64, h: 256, pixels: p1 });
            v.push(CreditsGround { name: "ground_grass", w: 64, h: 256, pixels: p2 });
            v
        }
    }
    #[cfg(not(target_os = "none"))]
    {
        static TABLE: OnceLock<Vec<CreditsGround>> = OnceLock::new();
        TABLE.get_or_init(|| {
            vec![
                CreditsGround { name: "ground_city", w: 64, h: 256, pixels: authored("credits_ground_city").unwrap_or_else(|| crate::packed_rgba::CREDITS_GROUNDS_PACKED[0].as_static_slice()) },
                CreditsGround { name: "ground_dirt", w: 64, h: 256, pixels: authored("credits_ground_dirt").unwrap_or_else(|| crate::packed_rgba::CREDITS_GROUNDS_PACKED[1].as_static_slice()) },
                CreditsGround { name: "ground_grass", w: 64, h: 256, pixels: authored("credits_ground_grass").unwrap_or_else(|| crate::packed_rgba::CREDITS_GROUNDS_PACKED[2].as_static_slice()) },
            ]
        })
    }
}

pub fn scene_sprite(name: &str) -> Option<(u32, u32, &'static [u8])> {
    let &(n, w, h, ref packed) = crate::packed_rgba::CREDITS_SCENES_PACKED
        .iter()
        .find(|(scene_name, ..)| *scene_name == name)?;
    let _ = n;
    Some((
        w,
        h,
        authored(&format!("credits_scene_{name}")).unwrap_or_else(|| packed.as_static_slice()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staff_page_ids_are_unique_and_resolve_without_array_indices() {
        let mut ids=std::collections::HashSet::new();
        for page in pages(){assert!(!page.id.is_empty());assert!(ids.insert(&page.id));assert_eq!(page_by_id(&page.id),Some(page));}
    }

    #[test]
    fn credits_table_matches_decomp() {
        let pages = pages();
        assert_eq!(pages.len(), 42, "42 staff pages in sCreditsTexts");
        assert_eq!(pages[0].names.trim(), "Junichi Masuda", "Director first");
        assert_eq!(pages[0].title.trim(), "Director");
        // Executive Producer pages include Satoru Iwata and Tsunekazu
        // Ishihara (decomp rows 29-30).
        let all = pages
            .iter()
            .map(|p| format!("{} {}", p.title, p.names))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(all.contains("Satoru Iwata"));
        // The decomp spells it "Tsunekaz" — kept byte-authentic.
        assert!(all.contains("Tsunekaz Ishihara"));
        assert!(all.contains("Ken Sugimori"), "art director credited");
        assert!(all.contains("Satoshi Tajiri"));
    }
}
