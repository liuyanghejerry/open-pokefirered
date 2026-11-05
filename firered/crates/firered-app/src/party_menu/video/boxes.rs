//! RenderPartyMenuBox and its native 4bpp window/palette writes.
use super::Video;
use crate::battle_sendout::backgrounds::Window;
use firered_data::{
    battle::{hp_bar_level, scaled_hp_fraction, HpBarLevel},
    party_menu as pm, Gender, Mon,
};

impl Video {
    pub(super) fn render_box(&mut self, layout: pm::Layout, slot: usize, mon: Option<&Mon>) {
        let mon = mon.filter(|m| !matches!(m.species_data(), "" | "NONE"));
        let kind = match mon {
            None => pm::SlotTilemap::WideEmpty,
            Some(m) => match (layout.is_left_column(slot), m.is_egg) {
                (true, false) => pm::SlotTilemap::Main,
                (true, true) => pm::SlotTilemap::MainNoHp,
                (false, false) => pm::SlotTilemap::Wide,
                (false, true) => pm::SlotTilemap::WideNoHp,
            },
        };
        let window = &mut self.backgrounds.windows[slot];
        blit_box(window, kind);
        let Some(mon) = mon else {
            return;
        };
        let rects = layout.info_rects(slot);
        let mut nickname = firered_data::hall_of_fame::encode_nickname(mon).to_vec();
        nickname.push(255);
        window.print(rects[0].0, rects[0].1, &nickname, 0, [0, 3, 2]);
        if mon.is_egg {
            return;
        }
        if super::super::party_status_frame(mon).is_none() {
            let mut level = vec![0xf9, 5]; // gText_Lv / CHAR_LV_2
            level.extend(firered_data::field_text_native::literal(&mon.level.to_string()).unwrap());
            window.print(rects[1].0, rects[1].1, &level, 0, [0, 3, 2]);
        }
        // Gender is calculated from species/personality, not cached `female`.
        let species = mon.species_data();
        let nidoran = matches!(species, "NIDORAN_M" | "NIDORAN_F")
            && mon.display_name() == firered_data::pokedex::species_display_name(species);
        if !nidoran {
            let gender = match mon.gender() {
                Gender::Male => Some((0xb5, [59, 60])),
                Gender::Female => Some((0xb6, [75, 76])),
                Gender::Genderless => None,
            };
            if let Some((glyph, sources)) = gender {
                for (dst, src) in [11, 12].into_iter().zip(sources) {
                    self.sprites
                        .palettes()
                        .load((slot + 3) * 16 + dst, &[self.source_palette[src]]);
                }
                window.print(rects[2].0, rects[2].1, &[glyph, 255], 0, [0, 11, 12]);
            }
        }
        for (field, text) in [
            (3, format!("{:>3}/", mon.hp)),
            (4, format!("/{:>3}", mon.max_hp)),
        ] {
            let raw = firered_data::field_text_native::literal(&text).unwrap();
            window.print(rects[field].0, rects[field].1, &raw, 0, [0, 3, 2]);
        }
        let sources = match hp_bar_level(mon.hp, mon.max_hp) {
            HpBarLevel::Full | HpBarLevel::Green => [57, 58],
            HpBarLevel::Yellow => [73, 74],
            HpBarLevel::Red | HpBarLevel::Empty => [89, 90],
        };
        for (dst, src) in [9, 10].into_iter().zip(sources) {
            self.sprites
                .palettes()
                .load((slot + 3) * 16 + dst, &[self.source_palette[src]]);
        }
        hp_bar(window, rects[5], mon.hp, mon.max_hp);
    }
}

pub(super) fn blit_box(window: &mut Window, kind: pm::SlotTilemap) {
    let (width, height) = kind.size();
    let tiles = pm::bg_tiles();
    // DrawEmptySlot blits the wide 18x3 image even in a 10x7 window;
    // ordinary clipped bitmap writes preserve the remaining empty rows.
    for y in 0..height * 8 {
        for x in 0..width * 8 {
            let tile = usize::from(kind.tiles()[(y / 8 * width + x / 8) as usize]);
            window.set_pixel(x, y, tiles[tile * 64 + (y % 8 * 8 + x % 8) as usize]);
        }
    }
}

pub(super) fn hp_bar(
    window: &mut Window,
    (x, y, width, height): (i32, i32, i32, i32),
    hp: u16,
    max_hp: u16,
) {
    let fraction = scaled_hp_fraction(hp, max_hp) as i32;
    for yy in 0..height {
        for xx in 0..width {
            let value = match (xx < fraction, yy == 0) {
                (true, true) => 10,
                (true, false) => 9,
                (false, true) => 13,
                (false, false) => 2,
            };
            window.set_pixel(x + xx, y + yy, value);
        }
    }
}
