//! Party BG/window memory for in-battle CHOOSE_MON and SEND_OUT actions.
//! The callback writes CPU buffers; VBlank and global DMA publish them. Draw
//! consumes those resources with the same native compositor as party OBJ.
use super::sprites::PartySprites;
use crate::battle_sendout::backgrounds::{Backgrounds, Window};
use crate::fade::PaletteFade;
use dotzuki_engine::render::FrameBuffer;
use firered_data::{party_menu as pm, IconDb, ItemDb, Mon};

mod boxes;
mod menus;
pub(crate) use menus::Refusal;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod menus_tests;

pub(crate) struct Video {
    backgrounds: Box<Backgrounds>,
    sprites: PartySprites,
    // Original sPartyMenuInternal->palBuffer retains the source palettes
    // even after PartyPaletteBufferCopy replaces physical BG banks 4..8.
    source_palette: [u16; 176],
    fainted: [Option<bool>; 6],
    selected: Option<usize>,
    menus: menus::Menus,
    shift_actions: bool,
    choose_or_cancel: bool,
}

impl Video {
    pub(crate) fn send_out(
        layout: pm::Layout,
        party: &[&Mon],
        selected: Option<usize>,
        icons: &IconDb,
        items: &ItemDb,
    ) -> Self {
        Self::load(layout, party, selected, icons, items, false)
    }

    pub(crate) fn summary_return(
        layout: pm::Layout,
        party: &[&Mon],
        selected: Option<usize>,
        icons: &IconDb,
        items: &ItemDb,
    ) -> Self {
        Self::load(layout, party, selected, icons, items, true)
    }

    fn load(
        layout: pm::Layout,
        party: &[&Mon],
        selected: Option<usize>,
        icons: &IconDb,
        items: &ItemDb,
        summary_return: bool,
    ) -> Self {
        let mut backgrounds = Box::<Backgrounds>::default();
        backgrounds.dispcnt = 0x1040; // OBJ_ON | OBJ_1D_MAP; planes use ShowBg.
        for (i, plane) in backgrounds.planes.iter_mut().enumerate() {
            plane.enabled = false;
            if i < 3 {
                plane.char_base = 0;
                plane.map_base = [31, 30, 28][i];
                plane.screen_size = u8::from(i == 2);
                plane.priority = [1, 2, 0][i];
                plane.show();
            }
        }
        // The existing indexed tiles/palettes also carry Studio overrides.
        // Repack nibbles, without a framebuffer or RGB palette reconstruction.
        let tiles = pm::bg_tiles();
        for (dst, pixels) in backgrounds.anim_tiles.iter_mut().zip(tiles.chunks_exact(2)) {
            *dst = pixels[0] | pixels[1] << 4;
        }
        backgrounds.queue_anim_tiles(0, tiles.len() / 2);
        for (dst, word) in backgrounds.planes[1]
            .cpu_map
            .iter_mut()
            .zip(pm::bg_map().chunks_exact(2))
        {
            *dst = u16::from_le_bytes([word[0], word[1]]);
        }
        let bases = match layout {
            pm::Layout::Single => [0x63, 0xa9, 0xdf, 0x115, 0x14b, 0x181, 0x1df],
            pm::Layout::Double => [0x63, 0xa9, 0xef, 0x125, 0x15b, 0x191, 0x1df],
        };
        for (slot, &(x, y, w, h)) in layout.windows().iter().enumerate() {
            backgrounds.windows.push(Window::new([
                if slot == 6 { 2 } else { 0 },
                x as u16,
                y as u16,
                w as u16,
                h as u16,
                if slot == 6 { 14 } else { 3 + slot as u16 },
                bases[slot],
            ]));
        }
        backgrounds
            .windows
            .push(Window::new([0, 24, 17, 6, 2, 3, 0x1c7]));
        let source_palette = std::array::from_fn(|i| {
            let [r, g, b] = crate::studio_ui::party_colour(pm::colour(i));
            u16::from(r >> 3) | u16::from(g >> 3) << 5 | u16::from(b >> 3) << 10
        });
        let mut sprites = PartySprites::with_catalog(layout, party, selected, icons, items);
        sprites.palettes().load(0, &source_palette);
        for bank in 4..=8 {
            sprites.palettes().load(bank * 16, &source_palette[48..64]);
        }
        let mut video = Self {
            backgrounds,
            sprites,
            source_palette,
            selected,
            menus: Default::default(),
            shift_actions: false,
            choose_or_cancel: party.iter().filter(|m| m.hp != 0 || m.is_egg).count() <= 1,
            fainted: std::array::from_fn(|slot| {
                party
                    .get(slot)
                    .filter(|m| !matches!(m.species_data(), "" | "NONE"))
                    .map(|m| m.hp == 0)
            }),
        };
        for slot in 0..6 {
            video.render_box(layout, slot, party.get(slot).copied());
            if video.fainted[slot].is_some() {
                video.select(Some(slot), selected == Some(slot));
            }
            video.backgrounds.put_window_map(slot);
            video.backgrounds.queue_window_tiles(slot);
        }
        let cancel = firered_data::field_text_native::literal("CANCEL").unwrap();
        let width = crate::native_menu_text::walk_text(&cancel, 0, [0, 3, 2], |_, _, _| {})
            .expect("CANCEL width");
        video.backgrounds.windows[7].print(3 + (48 - width) / 2, 1, &cancel, 0, [0, 3, 2]);
        video.backgrounds.put_window_map(7);
        video.backgrounds.queue_window_tiles(7);
        video.select(None, selected.is_none());
        // BG0/BG1 are 32x32 maps; copying 0x800 words at map base 31 would
        // overrun physical BG VRAM. BG2's second screen is still unused.
        video.backgrounds.queue_anim_map(0, 0x400);
        video.load_menu_windows(summary_return.then(|| party.len() == 1 || party[selected.unwrap()].is_egg));
        video
    }

    fn select(&mut self, slot: Option<usize>, selected: bool) {
        if let Some(slot) = slot {
            if let Some(fainted) = self.fainted[slot] {
                let first = match (selected, fainted) {
                    (true, true) => [148, 149, 150],
                    (false, true) => [84, 85, 86],
                    (true, false) => [116, 117, 118],
                    (false, false) => [52, 53, 54],
                };
                let second = if selected {
                    [97, 103, 104]
                } else if fainted {
                    [81, 87, 88]
                } else {
                    [49, 55, 56]
                };
                for (dst, src) in [4, 5, 6, 1, 7, 8]
                    .into_iter()
                    .zip(first.into_iter().chain(second))
                {
                    self.sprites
                        .palettes()
                        .load((slot + 3) * 16 + dst, &[self.source_palette[src]]);
                }
            }
        } else {
            for y in 17..19 {
                for x in 23..30 {
                    let entry = &mut self.backgrounds.planes[1].cpu_map[y * 32 + x];
                    *entry = (*entry & 0x0fff) | (if selected { 2 } else { 1 }) << 12;
                }
            }
        }
        // AnimatePartySlot schedules BG1 even when it only changes a palette.
        self.backgrounds.queue_anim_map(1, 0x400);
    }

    pub(crate) fn animate_and_build(&mut self, selected: Option<usize>) {
        if selected != self.selected {
            self.select(self.selected, false);
            self.select(selected, true);
            self.selected = selected;
        }
        self.sprites.animate_and_build(selected);
    }

    pub(crate) fn vblank(&mut self) {
        self.sprites.vblank();
        if let Some(printer) = &mut self.menus.printer {
            printer.vblank();
        }
        self.backgrounds.vblank_registers();
        self.backgrounds.global_dma_tail();
    }

    pub(crate) fn draw(&self, fb: &mut FrameBuffer, fade: Option<&PaletteFade>) {
        self.sprites.draw_composited(fb, &self.backgrounds, fade);
    }

    pub(crate) fn sprites(&self) -> &PartySprites {
        &self.sprites
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        let at = 30 * 0x800 + (17 * 32 + 23) * 2;
        serde_json::json!({
            "palette": self.sprites.bg_palette_debug(),
            "cancel": [self.backgrounds.planes[1].cpu_map[17 * 32 + 23],
                u16::from_le_bytes([self.backgrounds.vram[at], self.backgrounds.vram[at + 1]])],
            "dma_pending": self.backgrounds.dma_busy(),
            "menus": self.menu_debug(),
        })
    }
}
