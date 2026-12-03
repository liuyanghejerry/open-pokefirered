//! Original HELP BG0 tile buffer and text services (help_system_util.c).
//!
//! The controller owns service ordering and DISPCNT/callback restoration.
//! Drawing reads the last committed 0x4000-byte VRAM snapshot; it never
//! advances a task, reconstructs a screen, or mutates the printer state.

use dotzuki_engine::render::{FrameBuffer, Rgba};

pub(crate) const BUFFER_SIZE: usize = 0x4000;
const TILEMAP: usize = 0x3800;
const STATIC_TILES: usize = 0x3ee0;
const BG_TILES: &[u8; 288] = include_bytes!("../../../assets/help/render_bg_tiles.bin");
const PALETTE: &[u8; 32] = include_bytes!("../../../assets/help/render_bg_palette.bin");
const NORMAL: &[u8; 32768] = include_bytes!("../../../assets/help/font_normal.bin");
const SMALL: &[u8; 16384] = include_bytes!("../../../assets/help/font_small.bin");
const FEMALE: &[u8; 32768] = include_bytes!("../../../assets/help/font_female.bin");
const NORMAL_WIDTHS: &[u8; 512] = include_bytes!("../../../assets/help/font_normal_widths.bin");
const SMALL_WIDTHS: &[u8; 512] = include_bytes!("../../../assets/help/font_small_widths.bin");
const FEMALE_WIDTHS: &[u8; 512] = include_bytes!("../../../assets/help/font_female_widths.bin");
const KEYPAD: &[u8; 2048] = include_bytes!("../../../assets/help/render_keypad_icons.bin");
const KEYPAD_SIZES: [(usize, u8, u8); 13] = [
    (0x00, 8, 12), (0x01, 8, 12), (0x02, 16, 12), (0x04, 16, 12),
    (0x06, 24, 12), (0x09, 24, 12), (0x0c, 8, 12), (0x0d, 8, 12),
    (0x0e, 8, 12), (0x0f, 8, 12), (0x20, 8, 12), (0x21, 8, 12),
    (0x22, 8, 12),
];

static ZERO_VRAM: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];

#[derive(Clone, Debug)]
struct HelpVram {
    buffer: [u8; BUFFER_SIZE],
    committed: [u8; BUFFER_SIZE],
}

#[derive(Clone, Debug)]
pub(crate) struct HelpRender {
    vram: Option<Box<HelpVram>>,
    // fg/bg/shadow are GenerateFontHalfRowLookupTable's global colors.
    text_colors: [u8; 3],
    glyph_height: u8,
    player: Vec<u8>,
    bill: Vec<u8>,
    someone: Vec<u8>,
    bill_pc_known: bool,
    commits: u64,
}

impl Default for HelpRender {
    fn default() -> Self { Self::new() }
}

impl HelpRender {
    pub(crate) fn new() -> Self {
        Self {
            vram: None,
            text_colors: [0; 3], glyph_height: 0,
            player: vec![0xff], bill: vec![0xff], someone: vec![0xff],
            bill_pc_known: false, commits: 0,
        }
    }

    #[inline]
    fn vram_mut(&mut self) -> &mut HelpVram {
        self.vram.get_or_insert_with(|| {
            let buffer: Box<[u8; BUFFER_SIZE]> = vec![0u8; BUFFER_SIZE]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!());
            let committed: Box<[u8; BUFFER_SIZE]> = vec![0u8; BUFFER_SIZE]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!());
            Box::new(HelpVram {
                buffer: *buffer,
                committed: *committed,
            })
        })
    }

    /// Source state2 copies sTiles into the decompression buffer, but does
    /// not CommitTilemap yet. The original char-block clear is controller-owned.
    pub(crate) fn load_bg_assets(&mut self) {
        self.vram_mut().buffer[STATIC_TILES..].copy_from_slice(BG_TILES);
    }

    pub(crate) fn set_vars(&mut self, player_encoded: &[u8], bill_pc_known: bool,
                           bill_encoded: &[u8], someone_encoded: &[u8]) {
        self.player.clear();
        self.player.extend_from_slice(player_encoded);
        self.bill.clear();
        self.bill.extend_from_slice(bill_encoded);
        self.someone.clear();
        self.someone.extend_from_slice(someone_encoded);
        self.bill_pc_known = bill_pc_known;
    }

    pub(crate) fn buffer(&self) -> &[u8; BUFFER_SIZE] {
        self.vram.as_ref().map_or(&ZERO_VRAM, |v| &v.buffer)
    }
    pub(crate) fn committed_buffer(&self) -> &[u8; BUFFER_SIZE] {
        self.vram.as_ref().map_or(&ZERO_VRAM, |v| &v.committed)
    }
    pub(crate) fn commit_count(&self) -> u64 { self.commits }
    pub(crate) fn glyph_height(&self) -> u8 { self.glyph_height }
    pub(crate) fn text_colors(&self) -> [u8; 3] { self.text_colors }

    /// Also permits exact seeded C raster comparisons; no implicit screen draw.
    pub(crate) fn seed_buffer(&mut self, bytes: &[u8; BUFFER_SIZE]) {
        self.vram_mut().buffer.copy_from_slice(bytes);
    }
    pub(crate) fn set_glyph_height(&mut self, height: u8) { self.glyph_height = height; }
    pub(crate) fn generate_font_half_row_lookup_table(&mut self, fg: u8, bg: u8, shadow: u8) {
        self.text_colors = [fg, bg, shadow];
    }
    pub(crate) fn commit(&mut self) {
        let v = self.vram_mut();
        v.committed.copy_from_slice(&v.buffer);
        self.commits = self.commits.wrapping_add(1);
    }

    pub(crate) fn draw_bg_tilemap_rect(&mut self, base: u16, left: u8, top: u8,
                                      width: u8, height: u8, increment: u16) {
        let mut tile = base;
        let buf = &mut self.vram_mut().buffer;
        for y in usize::from(top)..usize::from(top) + usize::from(height) {
            for x in usize::from(left)..usize::from(left) + usize::from(width) {
                let at = TILEMAP + 64 * y + 2 * x;
                buf[at..at + 2].copy_from_slice(&tile.to_le_bytes());
                tile = tile.wrapping_add(increment);
            }
        }
        self.commit();
    }

    pub(crate) fn buffer_fill_map_with_tile1ff(&mut self) {
        self.draw_bg_tilemap_rect(0x1ff, 0, 0, 30, 20, 0);
    }
    pub(crate) fn fill_panel1(&mut self) { self.vram_mut().buffer[..0x3400].fill(0xff); }
    pub(crate) fn fill_panel2(&mut self) { self.vram_mut().buffer[0x3400..0x3800].fill(0xff); }
    pub(crate) fn fill_panel3(&mut self) { self.vram_mut().buffer[0x3d00..0x3ec0].fill(0xff); }

    pub(crate) fn show_word_help(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0x1e8 } else { 0x1ff }, 1, 0, 7, 2, u16::from(show));
    }
    pub(crate) fn show_controls(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0x1a0 } else { 0x1ff }, 13, 0, 16, 2, u16::from(show));
    }
    pub(crate) fn show_main(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0 } else { 0x1ff }, 2, 3, 26, 16, u16::from(show));
    }
    pub(crate) fn main_brightness(&mut self, darker: bool) {
        self.draw_bg_tilemap_rect(if darker { 0x1fa } else { 0x1ff }, 1, 3, 28,
                                 if darker { 17 } else { 16 }, 0);
    }
    pub(crate) fn show_tooltip(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0x11e } else { 0x1ff }, 2, 14, 26, 5, u16::from(show));
    }
    pub(crate) fn show_header_footer_lines_lighter(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0x1f7 } else { 0x1ff }, 1, 2, 28, 1, 0);
        self.draw_bg_tilemap_rect(if show { 0x1f8 } else { 0x1ff }, 1, 19, 28, 1, 0);
    }
    pub(crate) fn show_header_footer_lines_darker(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0x1fb } else { 0x1ff }, 1, 2, 28, 1, 0);
        self.draw_bg_tilemap_rect(if show { 0x1fc } else { 0x1ff }, 1, 19, 28, 1, 0);
    }
    pub(crate) fn show_vertical_black_bars(&mut self, show: bool) {
        let tile = if show { 0x1f9 } else { 0x1ff };
        self.draw_bg_tilemap_rect(tile, 0, 0, 1, 20, 0);
        self.draw_bg_tilemap_rect(tile, 29, 0, 1, 20, 0);
    }
    pub(crate) fn show_header_line_darker_footer_style(&mut self, show: bool) {
        self.draw_bg_tilemap_rect(if show { 0x1fc } else { 0x1ff }, 1, 5, 28, 1, 0);
    }
    /// The original false branch clears BOTH arrows regardless of `which`.
    pub(crate) fn show_arrows(&mut self, which: u8, show: bool) {
        if !show {
            self.draw_bg_tilemap_rect(0x1ff, 28, 3, 1, 1, 0);
            self.draw_bg_tilemap_rect(0x1ff, 28, 18, 1, 1, 0);
        } else if which == 0 {
            self.draw_bg_tilemap_rect(0x1fe, 28, 3, 1, 1, 0);
        } else {
            self.draw_bg_tilemap_rect(0x1fd, 28, 18, 1, 1, 0);
        }
    }

    pub(crate) fn print_top_left(&mut self, text: &[u8]) {
        self.generate_font_half_row_lookup_table(1, 15, 2);
        self.render_text(5, 0x3d00, text, 6, 2, 7, 2);
    }
    pub(crate) fn print_right_control(&mut self, text: &[u8]) {
        let x = (124i32 - string_width(0, text)) as u8;
        self.generate_font_half_row_lookup_table(1, 15, 2);
        self.render_text(0, 0x3400, text, x, 2, 16, 2);
    }
    pub(crate) fn print_text_at(&mut self, text: &[u8], x: u8, y: u8) {
        self.generate_font_half_row_lookup_table(1, 15, 2);
        self.render_text(2, 0, text, x, y, 26, 16);
    }
    pub(crate) fn print_question_and_answer_pair(&mut self, question: &[u8], answer: &[u8]) {
        self.vram_mut().buffer[..0x3400].fill(0xee);
        self.generate_font_half_row_lookup_table(1, 14, 2);
        self.render_text(2, 0, question, 0, 0, 26, 16);
        self.render_text(2, 0x09c0, answer, 0, 0, 26, 13);
    }
    pub(crate) fn print_tooltip(&mut self, text: &[u8]) {
        self.vram_mut().buffer[0x23c0..0x3400].fill(0x11);
        self.generate_font_half_row_lookup_table(2, 1, 3);
        self.render_text(2, 0x23c0, text, 2, 6, 26, 5);
    }
    pub(crate) fn print_list_menu_items(&mut self, labels: &[&[u8]], above: usize,
                                      max: usize, left: u8, top: u8) {
        for (i, label) in labels[above..above + max].iter().enumerate() {
            self.print_text_at(label, left.wrapping_add(8), top.wrapping_add((15 * i) as u8));
        }
    }
    pub(crate) fn place_list_menu_cursor(&mut self, left: u8, top: u8,
                                       row: u8, selector_arrow: &[u8]) {
        self.print_text_at(selector_arrow, left, top.wrapping_add(row.wrapping_mul(15)));
    }
    pub(crate) fn remove_selection_cursor_at(&mut self, left: u8, top: u8, row: u8) {
        // gString_HelpSystem_ClearTo8: EXT_CTRL_CODE_CLEAR_TO 8, EOS.
        self.print_text_at(&[0xfc, 0x13, 8, 0xff], left, top.wrapping_add(row.wrapping_mul(15)));
    }

    /// Exact HelpSystemRenderText semantics; most controls intentionally
    /// consume their arguments without changing the HELP printer's state.
    pub(crate) fn render_text(&mut self, font: u8, offset: usize, text: &[u8],
                             mut x: u8, mut y: u8, width: u8, height: u8) {
        let origin = x;
        let mut at = 0usize;
        while let Some(&code) = text.get(at) {
            at += 1;
            match code {
                0xff => return,
                0xfe | 0xfa | 0xfb => {
                    x = origin;
                    y = y.wrapping_add(self.glyph_height.wrapping_add(1));
                }
                0xfd => {
                    let Some(&id) = text.get(at) else { return }; at += 1;
                    let replacement = match id {
                        1 => self.player.iter().take(10).copied().collect::<Vec<_>>(),
                        2 => if self.bill_pc_known { self.bill.clone() } else { self.someone.clone() },
                        _ => continue,
                    };
                    for c in replacement.into_iter().take_while(|c| *c != 0xff) {
                        let advance = self.blit_glyph(font, u16::from(c), offset, x, y, width, height);
                        x = x.wrapping_add(advance);
                    }
                }
                0xfc => {
                    let Some(&control) = text.get(at) else { return }; at += 1;
                    let count = match control {
                        4 => 3,
                        0x0b | 0x10 => 2,
                        1..=3 | 5 | 6 | 8 | 0x0c..=0x0e | 0x11 | 0x12 | 0x14 => 1,
                        0x13 => {
                            let Some(&target) = text.get(at) else { return }; at += 1;
                            let clear = i32::from(target) + i32::from(origin) - i32::from(x);
                            if clear > 0 {
                                self.fill_bitmap_rect(offset, width, height, x, y, clear as usize,
                                                      if font == 0 { 13 } else { 14 }, 0);
                                x = x.wrapping_add(clear as u8);
                            }
                            continue;
                        }
                        _ => 0,
                    };
                    at += count;
                }
                0xf8 => {
                    let Some(&id) = text.get(at) else { return }; at += 1;
                    let Some(&(tile, icon_width, icon_height)) = KEYPAD_SIZES.get(usize::from(id)) else { return };
                    for gy in 0..usize::from(icon_height) {
                        for gx in 0..usize::from(icon_width) {
                            let pixel = tile_index(KEYPAD, tile * 32, 16, gx, gy);
                            if pixel != 0 {
                                self.put_bitmap_pixel(offset, width, height, usize::from(x) + gx,
                                                      usize::from(y) + gy, pixel);
                            }
                        }
                    }
                    x = x.wrapping_add(icon_width);
                }
                0xf9 => {
                    let Some(&extra) = text.get(at) else { return }; at += 1;
                    let advance = self.blit_glyph(font, 0x100 + u16::from(extra), offset, x, y, width, height);
                    x = x.wrapping_add(advance);
                }
                0 => x = x.wrapping_add(if font == 0 { 5 } else { 4 }),
                _ => {
                    let advance = self.blit_glyph(font, u16::from(code), offset, x, y, width, height);
                    x = x.wrapping_add(advance);
                }
            }
        }
    }

    fn blit_glyph(&mut self, font: u8, glyph: u16, offset: usize, x: u8, y: u8,
                  width: u8, height: u8) -> u8 {
        let (data, widths, cell_width, glyph_height): (&[u8], &[u8], usize, u8) = match font {
            0 => (SMALL, SMALL_WIDTHS, 8, 13),
            5 => (FEMALE, FEMALE_WIDTHS, 16, 14),
            _ => (NORMAL, NORMAL_WIDTHS, 16, 14),
        };
        let advance = widths[usize::from(glyph)];
        self.glyph_height = glyph_height;
        for gy in 0..usize::from(glyph_height) {
            for gx in 0..usize::from(advance) {
                let shade = glyph_shade(data, glyph, cell_width, gx, gy);
                // sFontHalfRowOffsets maps original shade3 to background0.
                let color = match shade {
                    1 => self.text_colors[0], 2 => self.text_colors[2], _ => self.text_colors[1],
                };
                if color != 0 {
                    self.put_bitmap_pixel(offset, width, height, usize::from(x) + gx,
                                          usize::from(y) + gy, color);
                }
            }
        }
        advance
    }

    fn put_bitmap_pixel(&mut self, offset: usize, width: u8, height: u8,
                        x: usize, y: usize, value: u8) {
        if x >= usize::from(width) * 8 || y >= usize::from(height) * 8 { return; }
        let index = offset + (y / 8 * usize::from(width) + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
        let shift = (x & 1) * 4;
        let buf = &mut self.vram_mut().buffer;
        buf[index] = (buf[index] & !(15 << shift)) | ((value & 15) << shift);
    }
    fn fill_bitmap_rect(&mut self, offset: usize, width: u8, height: u8, x: u8,
                        y: u8, rect_width: usize, rect_height: usize, value: u8) {
        let x_end = (usize::from(x) + rect_width).min(usize::from(width) * 8);
        let y_end = (usize::from(y) + rect_height).min(usize::from(height) * 8);
        for py in usize::from(y)..y_end {
            for px in usize::from(x)..x_end {
                self.put_bitmap_pixel(offset, width, height, px, py, value);
            }
        }
    }

    pub(crate) fn blank_color() -> Rgba { palette_color(15) }
    pub(crate) fn palette_bytes() -> &'static [u8; 32] { PALETTE }

    /// BG0 text mode, charbase3/screenbase31, 4bpp. There are no HELP OBJs,
    /// blending, or viewport transforms. Palette0 is also the backdrop.
    pub(crate) fn draw_exact(&self, fb: &mut FrameBuffer) {
        assert!(fb.width >= 240 && fb.height >= 160);
        let committed = self.committed_buffer();
        for y in 0..160usize {
            for x in 0..240usize {
                let map = TILEMAP + (y / 8 * 32 + x / 8) * 2;
                let entry = u16::from_le_bytes([committed[map], committed[map + 1]]);
                let tx = if entry & 0x0400 != 0 { 7 - x % 8 } else { x % 8 };
                let ty = if entry & 0x0800 != 0 { 7 - y % 8 } else { y % 8 };
                let index = tile_index(committed, usize::from(entry & 0x03ff) * 32, 1, tx, ty);
                fb.set_pixel(x as u32, y as u32, palette_color(usize::from(index)));
            }
        }
    }
}

fn tile_index(data: &[u8], offset: usize, width_tiles: usize, x: usize, y: usize) -> u8 {
    let index = offset + (y / 8 * width_tiles + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
    (data[index] >> ((x & 1) * 4)) & 15
}

fn glyph_shade(data: &[u8], glyph: u16, cell_width: usize, x: usize, y: usize) -> u8 {
    let tiles_wide = cell_width / 8;
    let tile = y / 8 * tiles_wide + x / 8;
    let index = usize::from(glyph) * cell_width * 4 + tile * 16 + y % 8 * 2 + 1 - x % 8 / 4;
    (data[index] >> (6 - (x % 4) * 2)) & 3
}

fn palette_color(index: usize) -> Rgba {
    let color = u16::from_le_bytes([PALETTE[index * 2], PALETTE[index * 2 + 1]]);
    let expand = |c: u16| { let v = (c & 31) as u8; (v << 3) | (v >> 2) };
    Rgba::new(expand(color), expand(color >> 5), expand(color >> 10), 255)
}

/// GetStringWidth's width0/Latin path used by all original HELP controls.
/// It handles control arguments separately from HelpSystemRenderText: CLEAR,
/// SKIP, CLEAR_TO and MIN_LETTER_SPACING alter measured width but the HELP
/// raster's consumption rules remain their own. Source HELP controls have no
/// dynamic or Japanese substitutions; unsupported placeholder returns0 as C.
pub(crate) fn string_width(mut font: u8, text: &[u8]) -> i32 {
    let mut at = 0usize;
    let (mut line, mut max, mut minimum) = (0i32, 0i32, 0i32);
    while let Some(&code) = text.get(at) {
        at += 1;
        let mut width = None;
        match code {
            0xff => break,
            0xfe => { max = max.max(line); line = 0; }
            0xfa | 0xfb => {}
            0xfd | 0xf7 => return 0,
            0xfc => {
                let Some(&control) = text.get(at) else { break }; at += 1;
                match control {
                    6 => { let Some(&v) = text.get(at) else { break }; at += 1; font = v; }
                    0x11 => { let Some(&v) = text.get(at) else { break }; at += 1; line += i32::from(v); }
                    0x12 => { let Some(&v) = text.get(at) else { break }; at += 1; line = i32::from(v); }
                    0x13 => { let Some(&v) = text.get(at) else { break }; at += 1; line = line.max(i32::from(v)); }
                    0x14 => { let Some(&v) = text.get(at) else { break }; at += 1; minimum = i32::from(v); }
                    4 => at += 3,
                    0x0b | 0x10 => at += 2,
                    1..=3 | 5 | 8 | 0x0c..=0x0e => at += 1,
                    _ => {}
                }
            }
            0xf8 => {
                let Some(&id) = text.get(at) else { break }; at += 1;
                width = KEYPAD_SIZES.get(usize::from(id)).map(|s| i32::from(s.1));
            }
            0xf9 => {
                let Some(&v) = text.get(at) else { break }; at += 1;
                width = Some(font_width(font, 0x100 + usize::from(v)));
            }
            _ => width = Some(font_width(font, usize::from(code))),
        }
        if let Some(width) = width { line += width.max(minimum); }
    }
    max.max(line)
}

fn font_width(font: u8, glyph: usize) -> i32 {
    let widths = match font { 0 => SMALL_WIDTHS, 5 => FEMALE_WIDTHS, _ => NORMAL_WIDTHS };
    i32::from(widths[glyph])
}

#[cfg(test)]
#[path = "tests/help_render_tests.rs"]
mod tests;
