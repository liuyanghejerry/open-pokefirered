//! The end-credits roll (src/credits.c `DoCredits`): the (role, staff)
//! pages shown after each Hall of Fame entry. The table is
//! `sCreditsTexts` with its strings resolved from strings.c (42 pages;
//! the trailing terminator row is dropped). Scene backgrounds and the
//! THE END art are a display-layer挂账 — this module carries the text.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const CREDITS_JSON: &str = include_str!("../../../assets/credits.json");

/// One credits page: the role title and the staff names under it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreditsPage {
    pub title: String,
    pub names: String,
}

/// All credits pages in roll order.
pub fn pages() -> &'static Vec<CreditsPage> {
    static PAGES: OnceLock<Vec<CreditsPage>> = OnceLock::new();
    PAGES.get_or_init(|| serde_json::from_str(CREDITS_JSON).expect("credits parse"))
}

/// A credits scene raster (the_end / copyright), RGBA, 112×8 or 88×56.
pub struct CreditsImage {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    pub pixels: &'static [u8],
}

/// graphics/credits/ art extracted M336-style: the_end.png (112×8) and
/// copyright.png (88×56).
pub fn credits_image(name: &str) -> Option<&'static CreditsImage> {
    static TABLE: OnceLock<Vec<CreditsImage>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        vec![
            CreditsImage {
                name: "credits_the_end",
                w: 112,
                h: 8,
                pixels: include_bytes!("../../../assets/credits_the_end.bin"),
            },
            CreditsImage {
                name: "credits_copyright",
                w: 88,
                h: 56,
                pixels: include_bytes!("../../../assets/credits_copyright.bin"),
            },
        ]
    });
    table.iter().find(|i| i.name == name)
}

/// Credits scene ground sheets (graphics/credits/ground_city|dirt|
/// ground_grass.png): 64×256 vertical-scroll backdrops behind the staff
/// pages (decomp credits scene grounds).
pub struct CreditsGround {
    pub name: &'static str,
    pub w: u32,
    pub h: u32,
    pub pixels: &'static [u8],
}

/// The three ground sheets, in scene-cycle order.
pub fn grounds() -> &'static Vec<CreditsGround> {
    static TABLE: OnceLock<Vec<CreditsGround>> = OnceLock::new();
    TABLE.get_or_init(|| {
        vec![
            CreditsGround { name: "ground_city", w: 64, h: 256, pixels: include_bytes!("../../../assets/credits_ground_city.bin") },
            CreditsGround { name: "ground_dirt", w: 64, h: 256, pixels: include_bytes!("../../../assets/credits_ground_dirt.bin") },
            CreditsGround { name: "ground_grass", w: 64, h: 256, pixels: include_bytes!("../../../assets/credits_ground_grass.bin") },
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
