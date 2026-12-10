use super::*;

/// Name-entry overlay (FRLG naming screen): three keyboard pages
/// (UPPER / LOWER / SYMBOLS) cycled by the PAGE key, plus DEL (backspace)
/// and END (OK) buttons — decomp `sKeyboardChars` / `sButtonKeyRoles`. The
/// symbols page carries the reference's own keys, the glyph-only ones
/// (`♂ ♀ … “ ” ‘ '`) included: the Latin font has always had them, and M549
/// fixed the charmap reader that kept them out of the table.
#[derive(Clone)]
pub(crate) struct NameEntry {
    /// The cursor's own position (`sX` / `sY`, src/naming_screen.c:1147): `x`
    /// runs over the page's keys 0..columnCount, and the column *count* itself
    /// is the button column; `y` is a keyboard row (0..3) on the keys, or the
    /// button (PAGE / DEL / OK) once x is the column count.
    pub(super) x: i32,
    pub(super) y: i32,
    /// `tButtonId`: the key row the cursor came from, so that a move back off
    /// the middle button returns to it (`HandleDpadMovement`, :1644-1651).
    pub(super) button_id: i32,
    pub(super) page: usize,
    pub(super) name: String,
    pub(super) rival: bool,
    pub(super) player_female: bool,
    /// Native mon icon and gender use original species/personality.
    pub(super) mon_identity: Option<(String, u32)>,
    /// NAMING_SCREEN_BOX uses the animated PC icon instead of an avatar.
    pub(super) box_name: bool,
    /// Prompt line ("YOUR NAME?" etc.).
    pub(super) title: String,
    /// Character cap (7 for player/rival names, 8 for box names).
    pub(super) max: usize,
    /// Frames since the screen came up — the entry line's sprites
    /// (`SpriteCB_InputArrow` / `SpriteCB_Underscore`) run off counters of
    /// their own, started when `NamingScreen_Init` created them.
    pub(super) frames: u32,
    /// Last idle callback of the current underline: SpriteCB_Underscore
    /// starts its ramp in the same callback that selects this text position.
    pub(super) entry_pos_frame: u32,
    /// The running page swap, if any (the input is dead while it lasts).
    pub(super) page_swap: Option<PageSwap>,
    /// `sAnims_Cursor` (:2342-2366): the outline box loops, and every
    /// character press plays the 16-frame squish — `cursor_squished.png` for
    /// eight frames, then `cursor_filled.png` for eight; END retains the
    /// last tile for one callback before SpriteCB restarts the outline.
    pub(super) cursor_anim: Option<u32>,
    /// BeginAnim consumes the press callback without advancing its age.
    pub(super) cursor_anim_beginning: bool,
    /// `STATE_MOVE_TO_OK_BUTTON` (`KeyboardKeyHandler_Character`, :1497): a
    /// full name squishes the cursor and then parks it on OK, with the input
    /// disabled until the animation ends.
    pub(super) move_to_ok: bool,
    /// `SpriteCB_Cursor`'s own clock — `sColor` / `sColorIncr` / `sColorDelay`
    /// (src/naming_screen.c:1039-1077): two a step every *two* frames, 0..16
    /// and back (a 32-frame cycle), reset to zero whenever the cursor is
    /// hidden (its column is the button column) or moves.
    pub(super) cursor_color: i32,
    pub(super) cursor_color_incr: i32,
    pub(super) cursor_color_delay: i32,
    /// SetCursorFlashing is off until the naming owner's fade-in completes.
    cursor_flashing: bool,
    /// `Task_UpdateButtonFlash`'s own state (:944-1003): the button whose
    /// ring is being blended towards white (`tButtonId`), the blend level
    /// this frame (`flash_shown`), and the ramp's own counters.
    pub(super) flash_button: i32,
    pub(super) flash_keep: bool,
    pub(super) flash_allow: bool,
    pub(super) flash_shown: i32,
    pub(super) flash_color: i32,
    pub(super) flash_incr: i32,
    pub(super) flash_delay: i32,
    pub(super) flash_delta: i32,
    /// One native SE emitted by this callback, consumed by the owning screen.
    pub(super) pending_sound: Option<u16>,
}

/// `StartPageSwapAnim`'s task (`PageSwapAnimState_1/2`, src/naming_screen.c:854-895)
/// plus the label's own slide (`PageSwapSprite_SlideOff/SlideOn`, :1293-1321):
/// pressing PAGE runs both at once, and only when the BG scroll is through does
/// the page itself advance (`MainState_WaitPageSwap`, :781).
#[derive(Clone)]
pub(super) struct PageSwap {
    /// `tFrameCount`, stepped four a frame up to 128.
    pub(super) t: i32,
    /// StartPageSwap creates and initializes the priority-0 task before stepping it.
    pub(super) initialized: bool,
    /// At 64 the two keyboard layers trade their front/back priorities
    /// (`SWAP(bg1Priority, bg2Priority)`), which is what makes the incoming
    /// page finish *in front*.
    pub(super) priorities_swapped: bool,
    /// The label sprite's `y2`: zero, down past the box (the slide-off), then
    /// back from -4 (the slide-on).
    pub(super) label_y2: i32,
    /// Whether the label already wears the *new* page's art — the swap's gfx
    /// switch happens with the slide-off, well before the page index moves.
    pub(super) label_switched: bool,
    /// The one frame the label spends hidden at `y2 = -4`.
    pub(super) label_hidden: bool,
}

/// Keyboard pages in decomp order (`sKeyboardChars`, naming_screen.c:378-392).
/// The rows are the reference's own, in its own order; no padding — a page's
/// width is `KB_PAGE_COLS`; short rows are zero-filled CHAR_SPACE keys.
/// The native __() initializer does not append an EOS byte.
pub(super) const KB_PAGES: [&[&str; 4]; 3] = [
    &["ABCDEF .", "GHIJKL ,", "MNOPQRS", "TUVWXYZ"], // letters upper
    &["abcdef .", "ghijkl ,", "mnopqrs", "tuvwxyz"], // letters lower
    &["01234", "56789", "!?♂♀/-", "…“”‘'"],           // symbols
];
/// `sPageColumnCounts` (naming_screen.c:396-403): the letter pages are eight
/// columns wide, the symbols page six.
pub(super) const KB_PAGE_COLS: [usize; 3] = [8, 8, 6];
/// `sPageColumnXPos` (naming_screen.c:405-409): where each column's key sits in
/// the keyboard window — the *cursor*'s table, used to place its cell (the
/// keys themselves are printed from strings, see [`KB_ROWS`]).
pub(super) const KB_PAGE_X: [[i32; 8]; 3] = [
    [0, 12, 24, 56, 68, 80, 92, 123], // letters upper
    [0, 12, 24, 56, 68, 80, 92, 123], // letters lower
    [0, 22, 44, 66, 88, 110, 0, 0],   // symbols
];
/// The keys as the ROM prints them (`gText_NamingScreenKeyboard_*`,
/// src/keyboard_text.c:10-21): `PrintKeyboardKeys` runs each row *string*
/// through the text printer, so a key's x is the string's own pen — the
/// `{CLEAR n}` jumps plus every glyph's width — which is why the rows' trailing
/// `.`/`,` land a pixel right of their `sPageColumnXPos` column.
pub(super) const KB_ROWS: [[&str; 4]; 3] = [
    [
        "{CLEAR 11}A{CLEAR 6}B{CLEAR 6}C{CLEAR 26}D{CLEAR 6}E{CLEAR 6}F{CLEAR 6} {CLEAR 26}.",
        "{CLEAR 11}G{CLEAR 6}H{CLEAR 6}I{CLEAR 26}J{CLEAR 6}K{CLEAR 6}L{CLEAR 6} {CLEAR 26},",
        "{CLEAR 11}M{CLEAR 6}N{CLEAR 6}O{CLEAR 26}P{CLEAR 6}Q{CLEAR 6}R{CLEAR 6}S{CLEAR 26} ",
        "{CLEAR 11}T{CLEAR 6}U{CLEAR 6}V{CLEAR 26}W{CLEAR 6}X{CLEAR 6}Y{CLEAR 6}Z{CLEAR 26} ",
    ],
    [
        "{CLEAR 11}a{CLEAR 6}b{CLEAR 6}c{CLEAR 26}d{CLEAR 6}e{CLEAR 6}f{CLEAR 6} {CLEAR 26}.",
        "{CLEAR 11}g{CLEAR 6}h{CLEAR 7}i{CLEAR 27}j{CLEAR 6}k{CLEAR 6}l{CLEAR 7} {CLEAR 26},",
        "{CLEAR 11}m{CLEAR 6}n{CLEAR 7}o{CLEAR 26}p{CLEAR 6}q{CLEAR 7}r{CLEAR 6}s{CLEAR 27} ",
        "{CLEAR 12}t{CLEAR 6}u{CLEAR 6}v{CLEAR 26}w{CLEAR 6}x{CLEAR 6}y{CLEAR 6}z{CLEAR 26} ",
    ],
    [
        "{CLEAR 11}0{CLEAR 16}1{CLEAR 16}2{CLEAR 16}3{CLEAR 16}4{CLEAR 16} ",
        "{CLEAR 11}5{CLEAR 16}6{CLEAR 16}7{CLEAR 16}8{CLEAR 16}9{CLEAR 16} ",
        "{CLEAR 11}!{CLEAR 16}?{CLEAR 16}♂{CLEAR 16}♀{CLEAR 16}/{CLEAR 16}-",
        "{CLEAR 11}…{CLEAR 16}“{CLEAR 16}”{CLEAR 18}‘{CLEAR 18}'{CLEAR 18} ",
    ],
];
/// The three buttons of the cursor's right-hand column (`sButtonKeyRoles`,
/// src/naming_screen.c:1199), in the ROM's own numbering: `BUTTON_PAGE`,
/// `BUTTON_BACK`, `BUTTON_OK`, plus `BUTTON_COUNT` — the "no button" the flash
/// task is parked on and `GetButtonPalOffset`'s last entry.
pub(super) const BUTTON_PAGE: i32 = 0;
pub(super) const BUTTON_BACK: i32 = 1;
pub(super) const BUTTON_OK: i32 = 2;
pub(super) const BUTTON_COUNT: i32 = 3;
/// `sKeyRowToButtonRow` / `sButtonRowToKeyRow` (:1627-1628): the key row a
/// right-move lands on and the key row a left-move returns to. The middle
/// button has no row of its own — it goes back to wherever the cursor came
/// from (`tButtonId`).
pub(super) const KEY_ROW_TO_BUTTON_ROW: [i32; 4] = [0, 1, 1, 2];
pub(super) const BUTTON_ROW_TO_KEY_ROW: [i32; 3] = [0, 0, 3];
/// Page indices in decomp KBPAGE_* order (upper -> lower -> symbols cycle).
#[cfg(test)]
pub(crate) const KB_PAGE_UPPER: usize = 0;
#[cfg(test)]
pub(crate) const KB_PAGE_LOWER: usize = 1;
#[cfg(test)]
pub(crate) const KB_PAGE_SYMBOLS: usize = 2;
/// FRLG name buffers: 7 characters + terminator.
pub(super) const NAME_MAX: usize = 7;

/// One keyboard page: its band art (`keyboard_N.bin`) and the four rows of
/// keys `PrintKeyboardKeys` prints into it, with the page swap's own scroll
/// applied. `v` is the ROM's `BGnVOFS`: a layer's content moves *up* by it, so
/// the art's row `y + v` lands on screen row `y` (rows past the map are the
/// zeroed tiles, i.e. nothing).
pub(super) fn draw_keyboard_layer(fb: &mut FrameBuffer, page: usize, v: i32, col: Rgba, shadow: Rgba) {
    let art = match page {
        0 => &firered_data::packed_rgba::NAMING_KEYBOARD_1_RGBA,
        1 => &firered_data::packed_rgba::NAMING_KEYBOARD_2_RGBA,
        _ => &firered_data::packed_rgba::NAMING_KEYBOARD_3_RGBA,
    };
    let top = (75 - v).max(0);
    let bottom = (151 - v).min(SCREEN_H as i32);
    if top < bottom {
        let fb_w = fb.width as usize;
        if fb_w == SCREEN_W as usize
            && fb.height as usize >= SCREEN_H as usize
            && (fb.data.as_ptr() as usize & 3) == 0
        {
            art.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                SCREEN_W as usize,
                SCREEN_H as usize,
                0,
                v,
                top as usize,
                bottom as usize,
                17,
                189,
                false,
                false,
                false,
                |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
            );
        } else {
            for py in top..bottom {
                let sy = py + v;
                if !(0..SCREEN_H as i32).contains(&sy) {
                    continue;
                }
                for x in 0..172i32 {
                    let px = 17 + x;
                    let c = art.rgba_at((sy as usize * SCREEN_W as usize) + px as usize);
                    if c[3] == 0 {
                        continue;
                    }
                    fb.set_pixel(px as u32, py as u32, Rgba::new(c[0], c[1], c[2], 255));
                }
            }
        }
    }
    // The keys themselves: `PrintKeyboardKeys` prints the four rows at pen
    // (0, i*16 + 1) with FONT_NORMAL_COPY_1 — each row is one *string*
    // ([`KB_ROWS`]), so the pen is the string's own advance: `{CLEAR n}` jumps
    // by n and every glyph by its width (the window's own left edge is at 24).
    for r in 0..KB_ROWS[page].len() {
        draw_keyboard_row_glyphs(fb, page, r, v, col, shadow);
    }
}

pub(super) fn draw_keyboard_row_glyphs(
    fb: &mut FrameBuffer,
    page: usize,
    r: usize,
    v: i32,
    col: Rgba,
    shadow: Rgba,
) {
    // The keys are printed into the layer at map rows 81 + 16r, so the
    // screen shows them `v` higher (the same shift the band art gets).
    let y = 80 + 1 + r as i32 * 16 - v;
    let mut pen = 0i32;
    let mut rest = KB_ROWS[page][r];
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix("{CLEAR ") {
            let (n, tail) = tail.split_once('}').unwrap_or(("", ""));
            pen += n.parse::<i32>().unwrap_or(0);
            rest = tail;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        rest = &rest[ch.len_utf8()..];
        let code = firered_data::LatinFont::code_char(ch);
        let mut cell = [0u8; 4];
        let glyph = if ch == ' ' { "_" } else { ch.encode_utf8(&mut cell) };
        crate::battle::draw_text_shadow_ls(
            fb,
            24 + pen,
            y,
            glyph,
            col,
            shadow,
            0,
        );
        pen += code.map(|c| firered_data::LatinFont::width(c)).unwrap_or(6) as i32;
    }
}

impl NameEntry {
    /// The "YOUR NAME?" box's own text and the entry line's sprites. All of it
    /// sits on BG3 / on priority-3 OBJs — *behind* the keyboard layers, so the
    /// page swap's scroll really does slide the band over the title and the
    /// typed name (`WIN_TEXT_ENTRY_BOX` is a BG3 window, `sSpriteTemplate_
    /// InputArrow`/`_Underscore` are created with `oam.priority = 3`).
    pub(super) fn draw_entry_text(&self, fb: &mut FrameBuffer) {
        let dark = text_window_ink();
        let light = text_window_shadow();
        crate::battle::draw_text_shadow_ls(fb, 73, 33, &self.title, dark, light, 0);
        self.draw_entry_text_dynamic(fb);
    }

    pub(super) fn draw_entry_text_dynamic(&self, fb: &mut FrameBuffer) {
        let dark = text_window_ink();
        let light = text_window_shadow();
        if let Some((species, personality)) = &self.mon_identity {
            use firered_data::pokedex::Gender;
            let symbol = match firered_data::pokedex::gender_of(species, *personality) {
                Gender::Male => Some(("♂", Rgba::rgb(165, 198, 247), Rgba::rgb(49, 82, 206))),
                Gender::Female => Some(("♀", Rgba::rgb(255, 189, 115), Rgba::rgb(231, 8, 8))),
                Gender::Genderless => None,
            };
            if let Some((glyph, ink, shadow)) = symbol {
                crate::battle::draw_text_shadow_ls(fb, 168, 49, glyph, ink, shadow, 0);
            }
        }
        let base_x = (SCREEN_W as i32 - self.max as i32 * 8) / 2 + 6;
        let arrow_x2 = [0i32, -4, -2, -1][(((self.frames.saturating_sub(1) / 8) + 1) % 4) as usize];
        blit_intro_sprite(
            fb,
            firered_data::naming_gen::INPUT_ARROW,
            8,
            8,
            base_x - 9 + arrow_x2,
            52,
            0,
            crate::fade::FadeColor::Black,
        );
        let mut char_count = 0usize;
        for (i, ch) in self.name.chars().enumerate() {
            char_count = i + 1;
            let mut cell = [0u8; 4];
            let glyph = ch.encode_utf8(&mut cell);
            crate::battle::draw_text_shadow_ls(fb, base_x + i as i32 * 8, 49, glyph, dark, light, 0);
        }
        let pos = char_count.min(self.max - 1);
        let bob = [2i32, 3, 2, 1][((self.frames.saturating_sub(self.entry_pos_frame + 1) / 9) % 4) as usize];
        for slot in 0..self.max {
            let y = 56 + if slot == pos { bob } else { 0 };
            blit_intro_sprite(
                fb,
                firered_data::naming_gen::UNDERSCORE,
                8,
                8,
                base_x - 1 + slot as i32 * 8,
                y,
                0,
                crate::fade::FadeColor::Black,
            );
        }
    }

    pub fn new(rival: bool) -> Self {
        let title = if rival { "RIVAL's NAME?" } else { "YOUR NAME?" };
        // `NamingScreen_Init`'s own line (src/naming_screen.c:493-497): the
        // copy is saved and 16 goes into the global — and nothing ever puts
        // the copy back, so every later screen repeats at 16 too.
        set_key_repeat_start_delay(16);
        Self {
            x: 0,
            y: 0,
            button_id: 0,
            page: 0,
            name: String::new(),
            rival,
            player_female: false,
            mon_identity: None,
            box_name: false,
            title: title.into(),
            max: NAME_MAX,
            frames: 0,
            entry_pos_frame: 0,
            page_swap: None,
            cursor_anim: None,
            cursor_anim_beginning: false,
            move_to_ok: false,
            cursor_color: 0,
            cursor_color_incr: 2,
            cursor_color_delay: 2,
            cursor_flashing: true,
            flash_button: BUTTON_COUNT,
            flash_keep: false,
            flash_allow: false,
            flash_shown: 0,
            flash_color: 0,
            flash_incr: 2,
            flash_delay: 0,
            flash_delta: 0,
            pending_sound: None,
        }
    }

    pub(super) fn new_player(female: bool) -> Self {
        let mut entry = Self::new(false);
        entry.player_female = female;
        entry
    }

    pub(super) fn naming_avatar(&self) -> &firered_data::SpriteSheet {
        let graphics = firered_data::object_graphics::ObjectGraphics::shared();
        let token = if self.rival { "OBJ_EVENT_GFX_BLUE" }
            else if self.player_female { "OBJ_EVENT_GFX_GREEN_NORMAL" }
            else { "OBJ_EVENT_GFX_RED_NORMAL" };
        let id = graphics.num(token).expect("naming avatar graphics");
        firered_data::object_pictures::ObjectPictures::shared()
            .get(id, &firered_data::vars::VarStore::default(), self.naming_avatar_frame() as u16).expect("naming avatar picture")
    }

    pub(super) fn naming_avatar_frame(&self) -> usize {
        let duration = if self.rival { 10 } else { 8 };
        let phase = (self.frames.saturating_sub(1) / duration) as usize % 4;
        if self.rival { [0, 3, 0, 4][phase] } else { [3, 0, 4, 0][phase] }
    }

    pub(super) fn naming_avatar_pixel(&self, x: usize, y: usize) -> Rgba {
        let frame = self.naming_avatar_frame();
        if self.rival {
            // sAnim_Rival's 0/24/0/32 tile offsets are 16x32 frames 0/3/0/4.
            let offset = (frame * 16 * 32 + y * 16 + x) * 4;
            let p = &firered_data::naming_gen::RIVAL[offset..offset + 4];
            Rgba::new(p[0], p[1], p[2], p[3])
        } else {
            // NamingScreen_CreatePlayerIcon starts ANIM_STD_GO_SOUTH.
            self.naming_avatar().pixel(0, x, y)
        }
    }

    /// Native PC-box template starts empty and caps input at eight characters.
    pub(crate) fn new_box(_initial: &str) -> Self {
        let mut e = Self::new(false);
        e.box_name = true;
        e.title = "BOX NAME?".into();
        e.max = 8;
        e
    }

    /// Pre-filled entry for test fixtures and missing-target fallback.
    /// Actual member naming uses new_mon_nickname's native empty template.
    pub(crate) fn new_nickname(current: &str) -> Self {
        let mut e = Self::new(false);
        e.title = format!("{current}'s nickname?");
        e.max = 10;
        e.name = current.chars().take(10).collect();
        e
    }

    /// NamingScreen's mon template starts empty (copyExistingString = FALSE).
    pub(crate) fn new_mon_nickname(mon: &firered_data::pokedex::Mon) -> Self {
        Self::new_mon_identity(&mon.species, mon.personality)
    }

    pub(crate) fn new_mon_identity(species: &str, personality: u32) -> Self {
        let mut e = Self::new(false);
        e.max = 10;
        e.title = format!("{}'s nickname?", firered_data::pokedex::species_display_name(species));
        e.mon_identity = Some((species.to_owned(), personality));
        e
    }

    /// Whether this entry names the rival (vs the player).
    pub fn is_rival(&self) -> bool {
        self.rival
    }

    /// Name-choice default when END is pressed on an empty input
    /// (decomp gNameChoice_Red / gNameChoice_Green).
    pub fn default_name(&self) -> &'static str {
        if self.rival { "BLUE" } else if self.player_female { "LEAF" } else { "RED" }
    }

    /// The page's own column count (`sPageColumnCounts`): the cursor's keys
    /// are `0..count`, and `count` itself is the button column.
    pub(super) fn column_count(&self) -> i32 {
        KB_PAGE_COLS[self.page] as i32
    }

    /// `HandleDpadMovement` (src/naming_screen.c:1610-1693) — one direction
    /// per frame (`RIGHT` wins over `LEFT` over `DOWN` over `UP`, the last
    /// matching `if` in the ROM's own chain), with the button column folded in.
    pub(super) fn handle_dpad(&mut self, dx: i32, dy: i32) {
        let cc = self.column_count();
        let prev_x = self.x;
        let mut x = self.x + dx;
        let mut y = self.y + dy;
        if x < 0 {
            x = cc;
        }
        if x > cc {
            x = 0;
        }
        if dx != 0 {
            if x == cc {
                // Onto the button column: remember the key row.
                self.button_id = y;
                y = KEY_ROW_TO_BUTTON_ROW[y.clamp(0, 3) as usize];
            } else if prev_x == cc {
                // Off it: the middle button returns to the remembered row.
                if y == BUTTON_COUNT / 2 {
                    y = self.button_id;
                } else {
                    y = BUTTON_ROW_TO_KEY_ROW[y.clamp(0, 2) as usize];
                }
            }
        }
        if x == cc {
            if y < 0 {
                y = BUTTON_COUNT - 1;
            }
            if y >= BUTTON_COUNT {
                y = 0;
            }
            if y == BUTTON_PAGE {
                self.button_id = BUTTON_BACK;
            } else if y == BUTTON_COUNT - 1 {
                self.button_id = BUTTON_OK;
            }
        } else {
            if y < 0 {
                y = KEY_ROW_TO_BUTTON_ROW.len() as i32 - 1;
            }
            if y >= KEY_ROW_TO_BUTTON_ROW.len() as i32 {
                y = 0;
            }
        }
        self.x = x;
        self.y = y;
    }

    /// `GetKeyRoleAtCursorPos` (:1201-1213): the button when the cursor is on
    /// the button column, the key underneath it otherwise.
    pub(super) fn button_at_cursor(&self) -> Option<i32> {
        (self.x >= self.column_count()).then_some(self.y)
    }

    /// `TryStartButtonFlash` (:924-941).
    pub(crate) fn finish_input(&mut self) {
        self.set_cursor_flashing(false);
        self.try_start_button_flash(BUTTON_COUNT, false, true);
    }

    pub(crate) fn set_cursor_flashing(&mut self, flashing: bool) {
        self.cursor_flashing = flashing;
    }

    pub(super) fn try_start_button_flash(&mut self, button: i32, keep: bool, interrupt: bool) {
        if button == self.flash_button && !interrupt {
            self.flash_keep = keep;
            self.flash_allow = true;
            return;
        }
        if button == BUTTON_COUNT && !self.flash_keep && !interrupt {
            return;
        }
        self.start_button_flash(button, keep);
    }

    /// `StartButtonFlash` (:1005-1015).
    pub(super) fn start_button_flash(&mut self, button: i32, keep: bool) {
        self.flash_button = button;
        self.flash_keep = keep;
        self.flash_allow = true;
        // RestoreButtonColor restores the old palette entry before switching.
        self.flash_shown = 0;
        self.flash_color = 4;
        self.flash_incr = 2;
        self.flash_delay = 0;
        self.flash_delta = 4;
    }

    /// `Task_UpdateButtonFlash` (:944-1003) — it writes the palette *before*
    /// stepping its ramp, so the frame shows `flash_shown` and the ramp lands
    /// on the next frame's value.
    pub(super) fn tick_button_flash(&mut self) {
        if self.flash_button == BUTTON_COUNT || !self.flash_allow {
            // No palette write: retain the last value, including BACK's
            // native one-shot residual. Restoration belongs to TryStart.
            return;
        }
        self.flash_shown = self.flash_color;
        if self.flash_delay != 0 {
            self.flash_delay -= 1;
            if self.flash_delay != 0 {
                return;
            }
        }
        self.flash_delay = 2;
        if self.flash_incr >= 0 {
            if self.flash_color < 14 {
                self.flash_color += self.flash_incr;
                self.flash_delta += self.flash_incr;
            } else {
                self.flash_color = 16;
                self.flash_delta += 1;
            }
        } else {
            self.flash_color += self.flash_incr;
            self.flash_delta += self.flash_incr;
        }
        if self.flash_color == 16 && self.flash_delta == 22 {
            self.flash_incr = -4;
        } else if self.flash_color == 0 {
            self.flash_allow = self.flash_keep;
            self.flash_incr = 2;
            self.flash_delta = 0;
        }
    }

    /// Some(()) when the name is finalised.
    pub(crate) fn update_with_sound(&mut self,input:&InputState,sfx:&mut crate::sfx::SfxBus)->Option<()> {
        let result=self.update(input);
        if let Some(id)=self.pending_sound.take() {sfx.play(id);}
        result
    }

    pub fn update(&mut self, input: &InputState) -> Option<()> {
        self.pending_sound=None;
        let (x_before, y_before) = (self.x, self.y);
        self.frames = self.frames.wrapping_add(1);
        let len_before = self.name.chars().count();
        // `MainState_MoveToOKButton`: END is read after both eight-frame
        // images; only the following task callback can observe animEnded.
        if self.move_to_ok {
            // RunTasks sees the END flag from the previous AnimateSprites.
            if self.cursor_anim.is_none() || self.cursor_anim.is_some_and(|t|t>=16) {
                self.move_to_ok = false;
                self.x = self.column_count();
                self.y = BUTTON_OK;
            }
            self.tick_cursor_animation();
            self.tick_cursor_clock(x_before, y_before);
            self.tick_button_flash();
            return None;
        }
        // The page swap owns the screen while it runs (`MainState_StartPageSwap`
        // disables the input, `MainState_WaitPageSwap` re-enables it): the BG
        // scroll steps four a frame, and the label slides with it.
        if self.page_swap.as_ref().is_some_and(|swap|!swap.initialized) {
            // STATE_START_PAGE_SWAP is a callback after the request. The
            // explicit task call runs Init only; no scroll counter is spent.
            self.try_start_button_flash(BUTTON_PAGE,false,true);
            self.pending_sound=Some(firered_data::sfx::SE_WIN_OPEN);
            self.cursor_anim=None;
            self.page_swap.as_mut().unwrap().initialized=true;
        } else if self.page_swap.as_ref().is_some_and(|swap|swap.t>=128) {
            // The priority-0 task now destroys itself before the priority-2
            // naming task observes completion. Input's priority-1 task has
            // already run disabled, so this callback accepts no key event.
            let on_button=self.x==self.column_count();
            self.page=(self.page+1)%KB_PAGES.len();
            self.x=if on_button {self.column_count()} else {self.x.min(self.column_count()-1)};
            self.page_swap=None;
            self.cursor_anim=None;
            self.tick_cursor_animation();
            self.tick_cursor_clock(x_before,y_before);
            self.tick_button_flash();
            return None;
        } else if let Some(swap)=self.page_swap.as_mut() {
            swap.t+=4;
            if swap.t>=64 {swap.priorities_swapped=true;}
        }
        if let Some(swap)=self.page_swap.as_mut() {
            // AnimateSprites follows RunTasks, including the start callback.
            if !swap.label_switched {
                swap.label_y2+=1;
                if swap.label_y2>7 {
                    swap.label_y2=-4;
                    swap.label_switched=true;
                    swap.label_hidden=true;
                }
            } else if swap.label_hidden {
                swap.label_hidden=false;
                swap.label_y2+=1;
            } else if swap.label_y2<0 {swap.label_y2+=1;}
            self.tick_cursor_animation();
            self.tick_cursor_clock(x_before,y_before);
            self.tick_button_flash();
            return None;
        }
        // Input_Enabled chooses ONE event: A, B, SELECT, START, then
        // D-pad. An A+direction press must act at the old cursor position.
        let event=[GbButton::A,GbButton::B,GbButton::Select,GbButton::Start]
            .into_iter().find(|key|input.is_just_pressed(*key));
        if event.is_none() {
            let dir=if joy_rept(GbButton::Right) {Some((1,0))}
                else if joy_rept(GbButton::Left) {Some((-1,0))}
                else if joy_rept(GbButton::Down) {Some((0,1))}
                else if joy_rept(GbButton::Up) {Some((0,-1))} else {None};
            if let Some((dx,dy))=dir {self.handle_dpad(dx,dy);}
        }
        let mut confirmed=false;
        match event {
            Some(GbButton::B)=>self.delete_character(),
            Some(GbButton::Select)=>self.start_page_swap(),
            Some(GbButton::Start)=> {self.x=self.column_count(); self.y=BUTTON_OK;}
            _=> {
                match self.button_at_cursor() {
                    Some(button)=>self.try_start_button_flash(button,true,false),
                    None=>self.try_start_button_flash(BUTTON_COUNT,false,false),
                }
                if event==Some(GbButton::A) {
                    match self.button_at_cursor() {
                        Some(BUTTON_PAGE)=>self.start_page_swap(),
                        Some(BUTTON_BACK)=>self.delete_character(),
                        Some(_)=> {
                            self.pending_sound=Some(firered_data::sfx::SE_SELECT);
                            confirmed=true;
                        },
                        None=> {
                            self.cursor_anim=Some(0);
                            self.cursor_anim_beginning=true;
                            // __() has no terminator: the C initializer's
                            // missing columns are 0x00 = CHAR_SPACE (ROM 0x3e22d0).
                            let ch=KB_PAGES[self.page][self.y.clamp(0,3) as usize]
                                .chars().nth(self.x.clamp(0,7) as usize).unwrap_or(' ');
                            self.pending_sound=Some(firered_data::sfx::SE_SELECT);
                            if self.name.chars().count()<self.max {
                                self.name.push(ch);
                                if self.name.chars().count()>=self.max {self.move_to_ok=true;}
                            }
                        }
                    }
                }
            }
        }
        // Returning from the task never skips the callback's sprite/flash
        // updates, including OK, BACK and page-button presses.
        self.tick_cursor_animation();
        self.tick_cursor_clock(x_before,y_before);
        self.tick_button_flash();
        // SpriteCB_Underscore reads the changed text position in this same
        // AnimateSprites pass. The previous callback was its last idle one.
        if self.name.chars().count()!=len_before {self.entry_pos_frame=self.frames.saturating_sub(1);}
        confirmed.then_some(())
    }

    pub(super) fn start_page_swap(&mut self) {
        self.page_swap=Some(PageSwap {t:0,initialized:false,priorities_swapped:false,label_y2:0,label_switched:false,label_hidden:false});
    }

    pub(super) fn delete_character(&mut self) {
        self.pending_sound=Some(firered_data::sfx::SE_BALL);
        self.name.pop();
        if self.button_at_cursor().is_none() || self.button_at_cursor()==Some(BUTTON_BACK) {
            self.try_start_button_flash(BUTTON_BACK,false,true);
        }
    }

    /// SpriteCB_Cursor first restarts a previously ended animation, then
    /// AnimateSprite executes BeginAnim / ContinueAnim. Age 16 is END and
    /// still displays the last tile; age 17 returns to the outline.
    pub(super) fn tick_cursor_animation(&mut self) {
        if self.cursor_anim_beginning {
            self.cursor_anim_beginning=false;
        } else if self.cursor_anim.is_some_and(|t|t>=16) {
            self.cursor_anim=None;
        } else if let Some(t)=self.cursor_anim.as_mut() {*t+=1;}
    }

    /// Confirmed naming keeps its sprite clocks, with keyboard input off.
    pub(crate) fn tick_locked(&mut self) {
        self.frames=self.frames.wrapping_add(1);
        self.tick_cursor_animation();
        self.tick_cursor_clock(self.x,self.y);
        self.tick_button_flash();
    }

    /// `SpriteCB_Cursor`'s own clock (src/naming_screen.c:1039-1077): the
    /// colour ramps two a step every *two* frames from 0 to 16 and back, and
    /// restarts whenever the cursor is hidden (its column is the button
    /// column), has just moved, or flashing is disabled during loading.
    /// The callback continues running while keyboard input is locked.
    pub(super) fn tick_cursor_clock(&mut self, x_before: i32, y_before: i32) {
        if self.button_at_cursor().is_some()
            || !self.cursor_flashing
            || self.page_swap.as_ref().is_some_and(|swap|swap.initialized)
            || (self.x,self.y)!=(x_before,y_before) {
            self.cursor_color = 0;
            self.cursor_color_incr = 2;
            self.cursor_color_delay = 2;
        }
        self.cursor_color_delay -= 1;
        if self.cursor_color_delay == 0 {
            self.cursor_color += self.cursor_color_incr;
            if self.cursor_color == 16 || self.cursor_color == 0 {
                self.cursor_color_incr = -self.cursor_color_incr;
            }
            self.cursor_color_delay = 2;
        }
    }

    /// SaveInputText tests for a non-CHAR_SPACE byte, then copies the whole
    /// buffer. Leading/trailing spaces survive; an all-space entry does not
    /// overwrite the destination. Rust trim() changes native player input.
    pub(crate) fn confirmed_name(&self, destination: &str) -> String {
        if self.name.chars().any(|ch| ch != ' ') {
            self.name.clone()
        } else {
            destination.to_string()
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn keyboard_ready(&self) -> bool {
        self.page_swap.is_none() && !self.move_to_ok
    }

    /// The CB2 owner may yield while the original synchronous text renderer
    /// prepares the next hidden page. The scroll is already at its endpoint.
    pub(crate) fn page_on_deck_to_redraw(&self) -> Option<usize> {
        self.page_swap.as_ref().filter(|swap| swap.t >= 128)
            .map(|_| (self.page + 2) % KB_PAGES.len())
    }

    /// RunTasks begins the fade; CB2_NamingScreen also calls
    /// UpdatePaletteFade after AnimateSprites in that SAME callback.
    pub(crate) fn begin_palette_fade(from: u8, to: u8) -> crate::fade::PaletteFade {
        let mut fade=crate::fade::PaletteFade::begin(0,from,to,crate::fade::FadeColor::Black,false);
        fade.tick();
        fade
    }

    pub(super) fn draw_faded_no_message(
        &self,
        fb: &mut FrameBuffer,
        fade: &crate::fade::PaletteFade,
    ) {
        debug_assert!(self.page_swap.is_none());
        let obj_c = fade.obj_coeff();
        let bg_c = fade.bg_coeff();
        if obj_c >= 16 && bg_c >= 16 {
            fb.clear(Rgba::BLACK);
            return;
        }
        let cursor = self.button_at_cursor().is_none();
        self.draw_base(fb, !cursor);
        self.apply_naming_fade_post_base(fb, fade, false, cursor);
    }

    pub(crate) fn apply_naming_fade(
        &self,
        fb: &mut FrameBuffer,
        fade: &crate::fade::PaletteFade,
        message: bool,
    ) {
        debug_assert!(self.page_swap.is_none());
        let obj_c = fade.obj_coeff();
        let bg_c = fade.bg_coeff();
        if obj_c >= 16 && bg_c >= 16 {
            fb.clear(Rgba::BLACK);
            return;
        }
        let cursor = self.button_at_cursor().is_none();
        if cursor {
            debug_assert!(!message);
            self.draw_base(fb, false);
        }
        self.apply_naming_fade_post_base(fb, fade, message, cursor);
    }

    #[inline(never)]
    fn apply_naming_fade_post_base(
        &self,
        fb: &mut FrameBuffer,
        fade: &crate::fade::PaletteFade,
        message: bool,
        cursor: bool,
    ) {
        let fb_w = fb.width as usize;
        let fb_h = fb.height as usize;
        let obj_c = fade.obj_coeff();
        let bg_c = fade.bg_coeff();
        if obj_c == 0 && bg_c == 0 {
            if cursor {
                self.draw_cursor(fb, Some(fade));
            }
            return;
        }
        if obj_c == bg_c && fb_w == 240 && fb_h == 160 {
            apply_black_fade(fb, bg_c as i32);
            if cursor {
                self.draw_cursor(fb, Some(fade));
            }
            return;
        }
        if fb_w == 240 && fb_h == 160 {
            let mut obj_bits = [0u32; 240 * 160 / 32];
            if self.mon_identity.is_none() && !self.box_name {
                let avatar_frame = self.naming_avatar_frame();
                let avatar_sheet = (!self.rival).then(|| self.naming_avatar());
                for y in 0..32usize {
                    for x in 0..16usize {
                        let a = if let Some(sheet) = avatar_sheet {
                            sheet.pixel(0, x, y).a
                        } else {
                            firered_data::naming_gen::RIVAL[(avatar_frame * 16 * 32 + y * 16 + x) * 4 + 3]
                        };
                        if a != 0 {
                            let idx = (21 + y) * 240 + (48 + x);
                            obj_bits[idx >> 5] |= 1u32 << (idx & 31);
                        }
                    }
                }
            }
            let mut mark = |art: &[u8], w: usize, h: usize, ox: usize, oy: usize| {
                for y in 0..h {
                    for x in 0..w {
                        let px = ox + x;
                        let py = oy + y;
                        if px < 240 && py < 160 && art[(y * w + x) * 4 + 3] != 0 {
                            let idx = py * 240 + px;
                            obj_bits[idx >> 5] |= 1u32 << (idx & 31);
                        }
                    }
                }
            };
            if let Some((species, pid)) = &self.mon_identity {
                if let Some(icon) = firered_data::IconDb::shared().icon_for(species, *pid) {
                    mark(icon, 32, 32, 40, 24);
                }
            } else if self.box_name {
                mark(
                    box_naming_icon::frame(self.frames),
                    box_naming_icon::WIDTH,
                    box_naming_icon::HEIGHT,
                    box_naming_icon::X,
                    box_naming_icon::Y,
                );
            }
            let base = (240 - self.max * 8) / 2 + 6;
            let dx = [0i32, -4, -2, -1][(((self.frames.saturating_sub(1) / 8) + 1) % 4) as usize];
            mark(
                firered_data::naming_gen::INPUT_ARROW,
                8,
                8,
                (base as i32 - 9 + dx) as usize,
                52,
            );
            let pos = self.name.chars().count().min(self.max - 1);
            let bob = [2usize, 3, 2, 1]
                [((self.frames.saturating_sub(self.entry_pos_frame + 1) / 9) % 4) as usize];
            for slot in 0..self.max {
                mark(
                    firered_data::naming_gen::UNDERSCORE,
                    8,
                    8,
                    base - 1 + slot * 8,
                    56 + if slot == pos { bob } else { 0 },
                );
            }
            mark(firered_data::naming_gen::SWAP_FRAME, 40, 32, 184, 72);
            mark(firered_data::naming_gen::SWAP_BUTTON, 32, 16, 188, 75);
            let label = match (self.page + 1) % 3 {
                0 => firered_data::naming_gen::SWAP_TEXT_UPPER,
                1 => firered_data::naming_gen::SWAP_TEXT,
                _ => firered_data::naming_gen::SWAP_TEXT_OTHERS,
            };
            mark(label, 40, 8, 192, 80);
            mark(firered_data::naming_gen::BACK_BUTTON, 40, 24, 184, 104);
            mark(firered_data::naming_gen::OK_BUTTON, 40, 24, 184, 128);
            if message {
                for y in 112..160usize {
                    for x in 8..232usize {
                        let idx = y * 240 + x;
                        obj_bits[idx >> 5] &= !(1u32 << (idx & 31));
                    }
                }
            }
            let obj_c = fade.obj_coeff();
            let bg_c = fade.bg_coeff();
            let obj_lut: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend_rgb(
                    Rgba::new(((v5 << 3) | (v5 >> 2)) as u8, 0, 0, 255),
                    crate::fade::FadeColor::Black,
                    obj_c,
                )
                .r
            });
            let bg_lut: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend_rgb(
                    Rgba::new(((v5 << 3) | (v5 >> 2)) as u8, 0, 0, 255),
                    crate::fade::FadeColor::Black,
                    bg_c,
                )
                .r
            });
            for (i, rgba) in fb.data.chunks_exact_mut(4).take(240 * 160).enumerate() {
                let (coeff, lut) = if (obj_bits[i >> 5] >> (i & 31)) & 1 != 0 {
                    (obj_c, &obj_lut)
                } else {
                    (bg_c, &bg_lut)
                };
                if coeff > 0 {
                    rgba[0] = lut[(rgba[0] >> 3) as usize];
                    rgba[1] = lut[(rgba[1] >> 3) as usize];
                    rgba[2] = lut[(rgba[2] >> 3) as usize];
                }
            }
            if cursor {
                self.draw_cursor(fb, Some(fade));
            }
            return;
        }
        let mut obj = vec![false; fb_w * fb_h];
        let mut mark = |art: &[u8], w: usize, h: usize, ox: usize, oy: usize| {
            for y in 0..h {
                for x in 0..w {
                    if ox + x < fb_w && oy + y < fb_h && art[(y*w+x)*4+3] != 0 {
                        obj[(oy+y)*fb_w+ox+x] = true;
                    }
                }
            }
        };
        if let Some((species, pid)) = &self.mon_identity {
            if let Some(icon) = firered_data::IconDb::shared().icon_for(species, *pid) { mark(icon, 32, 32, 40, 24); }
        } else if self.box_name {
            mark(box_naming_icon::frame(self.frames), box_naming_icon::WIDTH, box_naming_icon::HEIGHT,
                box_naming_icon::X, box_naming_icon::Y);
        } else {
            let mut art = vec![0; 16*32*4];
            for y in 0..32 { for x in 0..16 { art[(y*16+x)*4+3] = self.naming_avatar_pixel(x,y).a; } }
            mark(&art,16,32,48,21);
        }
        let base = (240-self.max*8)/2+6;
        let dx = [0i32,-4,-2,-1][(((self.frames.saturating_sub(1)/8)+1)%4) as usize];
        mark(firered_data::naming_gen::INPUT_ARROW,8,8,(base as i32-9+dx) as usize,52);
        let pos = self.name.chars().count().min(self.max-1);
        let bob = [2usize,3,2,1][((self.frames.saturating_sub(self.entry_pos_frame + 1)/9)%4) as usize];
        for slot in 0..self.max { mark(firered_data::naming_gen::UNDERSCORE,8,8,base-1+slot*8,56+if slot==pos {bob} else {0}); }
        mark(firered_data::naming_gen::SWAP_FRAME,40,32,184,72);
        mark(firered_data::naming_gen::SWAP_BUTTON,32,16,188,75);
        let label = match (self.page+1)%3 {
            0 => firered_data::naming_gen::SWAP_TEXT_UPPER,
            1 => firered_data::naming_gen::SWAP_TEXT,
            _ => firered_data::naming_gen::SWAP_TEXT_OTHERS,
        };
        mark(label,40,8,192,80);
        mark(firered_data::naming_gen::BACK_BUTTON,40,24,184,104);
        mark(firered_data::naming_gen::OK_BUTTON,40,24,184,128);
        if message { for y in 112..160 { for x in 8..232 { obj[y*fb_w+x] = false; } } }
        for (i, rgba) in fb.data.chunks_exact_mut(4).enumerate() {
            let coeff = if obj[i] { fade.obj_coeff() } else { fade.bg_coeff() };
            let c = crate::fade::blend_rgb(Rgba::new(rgba[0],rgba[1],rgba[2],rgba[3]),crate::fade::FadeColor::Black,coeff);
            rgba.copy_from_slice(&[c.r,c.g,c.b,c.a]);
        }
        if cursor { self.draw_cursor(fb, Some(fade)); }
    }

    pub(super) fn draw_cursor(&self, fb: &mut FrameBuffer, fade: Option<&crate::fade::PaletteFade>) {
        if self.page_swap.as_ref().is_some_and(|swap|swap.initialized) {return;}
        if self.button_at_cursor().is_none() {
            let key_x = 24 + KB_PAGE_X[self.page][self.x.clamp(0, KB_PAGE_COLS[self.page] as i32 - 1) as usize];
            let key_y = 80 + self.y.clamp(0, 3) * 16;
            let (cx, cy) = (key_x + 6, key_y);
            let art = match self.cursor_anim {
                Some(t) if t < 8 => firered_data::naming_gen::CURSOR_SQUISHED,
                Some(_) => firered_data::naming_gen::CURSOR_FILLED,
                None => firered_data::naming_gen::CURSOR,
            };
            for cyy in 0..16i32 {
                for cxx in 0..16i32 {
                    let o = ((cyy as usize * 16) + cxx as usize) * 4;
                    if art[o + 3] == 0 {
                        continue;
                    }
                    let (px, py) = (cx + cxx, cy + cyy);
                    let Some(under) = fb.get_pixel(px as u32, py as u32) else { continue };
                    // The cursor *flashes*: `SpriteCB_Cursor` writes
                    // `MultiplyInvertedPaletteRGBComponents(entry 1 of the
                    // cursor palette, r = sColor >> 1, g = b = sColor)` every
                    // frame, and that helper blends each 5-bit channel
                    // *towards white* — `c + ((31 - c) * component) >> 4`
                    // (src/field_effect.c:640) — not towards black.
                    let gb = self.cursor_color.max(0) as u32;
                    let r = (self.cursor_color.max(0) >> 1) as u32;
                    let inv = |c: u8, comp: u32| {
                        let c5 = (c >> 3) as u32;
                        let out = c5 + (((31 - c5) * comp) >> 4);
                        ((out << 3) | (out >> 2)) as u8
                    };
                    // Only cursor.pal entry 1 (255,8,8 in the extracted
                    // art) is written. The squish/fill's entry 3 stays dark.
                    let (sr, sg, sb) = if art[o..o + 3] == [255, 8, 8] {
                        (inv(art[o], r), inv(art[o + 1], gb), inv(art[o + 2], gb))
                    } else {
                        (art[o], art[o + 1], art[o + 2])
                    };
                    let foreground = Rgba::rgb(sr, sg, sb);
                    let foreground = fade.map_or(foreground, |f| crate::fade::blend_rgb(foreground, crate::fade::FadeColor::Black, f.obj_coeff()));
                    // BLDALPHA(12, 8), naming_screen.c:540. As in the Oak
                    // BG2 blend, mGBA expands palette RGB5 first, then mixes
                    // the displayed channels; saturate after adding targets.
                    let mix =
                        |c: u8, a: u8| {
                            (((c as u32 * 12 + a as u32 * 8) >> 4).min(255)) as u8
                        };
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::new(
                            mix(foreground.r, under.r),
                            mix(foreground.g, under.g),
                            mix(foreground.b, under.b),
                            under.a,
                        ),
                    );
                }
            }
        }
    }

    pub(crate) fn static_mode3_frame_key(&self, fade_coeffs: Option<(u8, u8)>) -> Option<u64> {
        if self.page_swap.is_some() {
            return None;
        }
        if let Some((bg, obj)) = fade_coeffs {
            if bg >= 16 && obj >= 16 {
                return Some(0xAAFF_0000_0000_0000);
            }
        }
        let avatar_frame = if self.mon_identity.is_some() {
            0usize
        } else if self.box_name {
            ((self.frames / 6) % 3) as usize
        } else {
            self.naming_avatar_frame()
        };
        let dx_idx = (((self.frames.saturating_sub(1) / 8) + 1) % 4) as u64;
        let bob_idx =
            ((self.frames.saturating_sub(self.entry_pos_frame + 1) / 9) % 4) as u64;
        let c_anim = match self.cursor_anim {
            None => 0u64,
            Some(t) if t < 8 => 1,
            Some(_) => 2,
        };
        let c_col = if self.button_at_cursor().is_none() {
            (self.cursor_color.clamp(0, 31) as u64) & 0x1F
        } else {
            0
        };
        let f_btn = ((self.flash_button + 1).clamp(0, 7) as u64) & 0x7;
        let f_shw = if self.flash_button < BUTTON_COUNT && self.flash_button >= 0 {
            (self.flash_shown.clamp(0, 31) as u64) & 0x1F
        } else {
            0
        };
        let mut h = 0xAA00_0000_0000_0001u64
            ^ ((self.page as u64 & 3) << 54)
            ^ (((self.x.clamp(0, 15) as u64) & 0xF) << 50)
            ^ (((self.y.clamp(0, 7) as u64) & 0x7) << 47)
            ^ ((avatar_frame as u64 & 7) << 44)
            ^ (dx_idx << 42)
            ^ (bob_idx << 40)
            ^ (c_anim << 38)
            ^ (c_col << 33)
            ^ (f_btn << 30)
            ^ (f_shw << 25)
            ^ (u64::from(self.rival) << 24)
            ^ (u64::from(self.player_female) << 23)
            ^ (u64::from(self.box_name) << 22)
            ^ ((self.max as u64 & 0xF) << 18);
        if let Some((bg, obj)) = fade_coeffs {
            h ^= ((u64::from(bg) & 0x1F) << 10) | ((u64::from(obj) & 0x1F) << 5) | 0x10;
        }
        let mut nh = 0xCBF2_9CE4_8422_2325u64;
        for &b in self.name.as_bytes() {
            nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
        nh = (nh ^ 0xFF).wrapping_mul(0x0100_0000_01B3);
        for &b in self.title.as_bytes() {
            nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
        if let Some((sp, pid)) = &self.mon_identity {
            for &b in sp.as_bytes() {
                nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
            }
            nh ^= u64::from(*pid).rotate_left(17);
        }
        Some(h ^ (nh & 0x0000_FFFF_FFFF_FFFF))
    }

    /// Stable base-frame key for GBA Hardware `REG_BLDY` fade-in / fade-out transitions
    /// (excludes sub-frame cursor/icon bob clocks while keyboard input is locked).
    pub(crate) fn fade_stable_mode3_key(&self) -> Option<u64> {
        if self.page_swap.is_some() {
            return None;
        }
        let h = 0xAA05_0000_0000_0001u64
            ^ ((self.page as u64 & 3) << 54)
            ^ (((self.x.clamp(0, 15) as u64) & 0xF) << 50)
            ^ (((self.y.clamp(0, 7) as u64) & 0x7) << 47)
            ^ (u64::from(self.rival) << 24)
            ^ (u64::from(self.player_female) << 23)
            ^ (u64::from(self.box_name) << 22)
            ^ ((self.max as u64 & 0xF) << 18);
        let mut nh = 0xCBF2_9CE4_8422_2325u64;
        for &b in self.name.as_bytes() {
            nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
        nh = (nh ^ 0xFF).wrapping_mul(0x0100_0000_01B3);
        for &b in self.title.as_bytes() {
            nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
        if let Some((sp, pid)) = &self.mon_identity {
            for &b in sp.as_bytes() {
                nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
            }
            nh ^= u64::from(*pid).rotate_left(17);
        }
        Some((h ^ (nh & 0x0000_FFFF_FFFF_FFFF)).max(1))
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_base(fb, true);
    }

    pub(super) fn draw_base(&self, fb: &mut FrameBuffer, cursor: bool) {
        // BG3: the naming screen's backdrop; BG2/BG1: the two keyboard pages at
        // the ROM's own blend (`BLDCNT`'s `TGT2_BG1|BG2` with `BLDALPHA(12, 8)`
        // = eight sixteenths of the front layer, src/naming_screen.c:546-547).
        blit_intro_packed_screen(fb, &firered_data::packed_rgba::NAMING_BACKGROUND_RGBA);
        if let Some((species, personality)) = &self.mon_identity {
            if let Some(icon) = firered_data::IconDb::shared().icon_for(species, *personality) {
                blit_intro_sprite(fb, icon, 32, 32, 40, 24, 0, crate::fade::FadeColor::Black);
            }
        } else if self.box_name {
            blit_intro_sprite(fb, box_naming_icon::frame(self.frames),
                box_naming_icon::WIDTH as i32, box_naming_icon::HEIGHT as i32,
                box_naming_icon::X as i32, box_naming_icon::Y as i32,
                0, crate::fade::FadeColor::Black);
        } else if self.rival {
            let frame = self.naming_avatar_frame();
            let base = frame * 16 * 32 * 4;
            blit_intro_sprite(
                fb,
                &firered_data::naming_gen::RIVAL[base..base + 16 * 32 * 4],
                16,
                32,
                48,
                21,
                0,
                crate::fade::FadeColor::Black,
            );
        } else {
            let sheet = self.naming_avatar();
            for fy in 0..32usize {
                for fx in 0..16usize {
                    let c = sheet.pixel(0, fx, fy);
                    if c.a == 0 {
                        continue;
                    }
                    fb.set_pixel((48 + fx as i32) as u32, (21 + fy as i32) as u32, c);
                }
            }
        }
        // The title window and the entry line belong to the same layer/kind of
        // OBJ as the icon, so they go here too.
        self.draw_entry_text(fb);
        let (col, shadow) = (Rgba::rgb(255, 255, 255), Rgba::rgb(99, 99, 99));
        let banner_count = 16 * (fb.width as usize);
        let banner_end = (banner_count * 4).min(fb.data.len());
        let banner_word = u32::from_le_bytes([0, 123, 198, 255]);
        let (prefix, words, suffix) = unsafe { fb.data[..banner_end].align_to_mut::<u32>() };
        if prefix.is_empty() && suffix.is_empty() {
            words.fill(banner_word);
        } else {
            for y in 0..16i32 {
                for x in 0..SCREEN_W {
                    fb.set_pixel(x as u32, y as u32, Rgba::rgb(0, 123, 198));
                }
            }
        }
        draw_keypad_icon(fb, 16, 20, 8, 8, 152, 4);
        // The chain is the string's own glyph advances: `gText_MoveOkBack` =
        // "{DPAD_ANY}MOVE {A_BUTTON}OK {B_BUTTON}BACK" is printed in one pass
        // (`PrintControls`), so the D-pad glyph's eight pixels run straight
        // into "MOVE" — no gap — and each word gap is FONT_SMALL's five-pixel
        // space.
        let mut bx = 152 + 8;
        for ch in "MOVE".chars() {
            if let Some(code) = SmallFont::code_char(ch) {
                crate::battle::draw_glyph_small(fb, bx, 0, code, col, shadow);
                bx += SmallFont::width(code) as i32;
            }
        }
        bx += 5; // the string's own space
        draw_keypad_icon(fb, 0, 4, 8, 8, bx, 4);
        bx += 8;
        for ch in "OK".chars() {
            if let Some(code) = SmallFont::code_char(ch) {
                crate::battle::draw_glyph_small(fb, bx, 0, code, col, shadow);
                bx += SmallFont::width(code) as i32;
            }
        }
        bx += 5; // the string's own space
        draw_keypad_icon(fb, 8, 4, 8, 8, bx, 4);
        bx += 8;
        for ch in "BACK".chars() {
            if let Some(code) = SmallFont::code_char(ch) {
                crate::battle::draw_glyph_small(fb, bx, 0, code, col, shadow);
                bx += SmallFont::width(code) as i32;
            }
        }

        // The keyboard window (`WIN_KB_PAGE_1/2` = bg 1/2, (3,10) 19x8 palette
        // 10) is the *opaque* half of the screen: the ROM draws it on the
        // window layer (`PrintKeyboardKeys` fills it with pixel 13 of the
        // keyboard palette and prints the four rows with FONT_NORMAL_COPY_1),
        // so neither the bevel nor the letters blend with the backdrop. The
        // extracted page art carries both, so the band is blitted straight in
        // — the ROM's own bevel (99,140,165 / 156,206,231 / 181,222,247 /
        // 74,115,140) is exactly what `keyboard_1.bin` holds
        // (docs/regression-m630).
        //
        // Two pages are on screen at once: BG1 carries the page being shown
        // and BG2 the *next* one (`MainState_FadeIn` loads upper into BG1 and
        // lower into BG2, `DrawKeyboardPageOnDeck` puts the new deck behind
        // after every swap). The page swap scrolls them past each other, so
        // both are drawn here, back to front.
        let front = self.page;
        let back = (self.page + 1) % KB_PAGES.len();
        match &self.page_swap {
            None => draw_keyboard_layer(fb, front, 0, col, shadow),
            Some(swap) => {
                // `Sin(t, 40)` for the layer coming in and `Sin(t + 128, 40)`
                // for the one going out; a positive offset lifts a layer's
                // content up (the screen shows the map `v` rows further down).
                let t = swap.t.clamp(0, 128) as u8;
                let v_reveal = crate::battle::sin_scaled(t, 40);
                let v_hide = crate::battle::sin_scaled(t.wrapping_add(128), 40);
                // `bgToReveal` starts as the *back* layer (index 0 of the
                // ROM's own offset table) with `bgToHide` the front one, and
                // the two trade priorities halfway through the scroll.
                if swap.priorities_swapped {
                    draw_keyboard_layer(fb, front, v_hide, col, shadow);
                    draw_keyboard_layer(fb, back, v_reveal, col, shadow);
                } else {
                    draw_keyboard_layer(fb, back, v_reveal, col, shadow);
                    draw_keyboard_layer(fb, front, v_hide, col, shadow);
                }
            }
        }
        // The key cursor (`SpriteCB_Cursor`'s flashing box, 16x8 frames from
        // `cursor.png`): the key's own cell, the sheet's first frame.
        // The key cursor: `CreateCursorSprite` makes a 16x16 OBJ at centre
        // (38, 88) with `oam.objMode = ST_OAM_OBJ_BLEND` — semi-transparent —
        // and `SetCursorPos` moves it to (columnX + 38, row * 16 + 88), so the
        // cell's top-left is (columnX + 30, row * 16 + 80). The sheet's top
        // 16x16 is the loaded art (`GFXTAG_CURSOR` = 0x80 bytes); the squish
        // animation shows the *next* two sheets' own 16x16 frames
        // (`sAnim_CursorSquish`'s tile offsets 4 and 8).
        if cursor { self.draw_cursor(fb, None); }
        // The right-hand buttons (`sSpriteSheets`' BACK and OK, 40x24 each):
        // their own positions, found by matching the sheets against the ROM's
        // frame — (184, 104) and (184, 128), both 100% of their opaque pixels.
        // The page-swap frame (`sSpriteTemplate_PageSwapFrame` at centre
        // (204, 88), `sSubsprites_PageSwapFrame`'s 40x32 of pieces — the sheet
        // is that whole block) and its label's art (`PageSwapText` at centre
        // (204, 84), the sheet's left 24x8 at (192, 80)).
        // The page-swap *button* (`sSpriteTemplate_PageSwapButton` at centre
        // (204, 83), `sOam_32x16`, no subsprite table): the 28x9 rounded box
        // the label sits in. Its colour is entry 13 of the palette of the page
        // it will swap *to* (`SetPageSwapButtonGfx` writes
        // `sPageSwapPalTags[page]`, src/naming_screen.c:1333) — the tan
        // (214,156,115) on the upper-case page (page_swap_lower.pal), the green
        // (148,189,107) on the lower-case one (page_swap_others.pal) and the
        // blue (123,173,198) on the symbols page (page_swap_upper.pal). The
        // sheet itself is rendered in `buttons.pal` (whose entry 13 is the
        // yellow (231,222,90)), so the fill is swapped in here.
        // The label names the page the *next* press would reach, and the swap
        // switches it to the one after that as its slide-off leaves the box
        // (`PageSwapSprite_SlideOff` re-runs `SetPageSwapButtonGfx` with
        // `sprite->sPage + 1`) — so a swap shows the incoming page one step
        // ahead of the keyboard underneath it.
        let label_page = match &self.page_swap {
            Some(swap) if swap.label_switched => (self.page + 2) % KB_PAGES.len(),
            _ => (self.page + 1) % KB_PAGES.len(),
        };
        let swap_box = match label_page {
            0 => Rgba::rgb(123, 173, 198),  // page_swap_upper.pal's blue
            1 => Rgba::rgb(214, 156, 115),  // page_swap_lower.pal's tan
            _ => Rgba::rgb(148, 189, 107),  // page_swap_others.pal's green
        };
        for y in 0..16i32 {
            for x in 0..32i32 {
                let o = ((y * 32 + x) * 4) as usize;
                let art = firered_data::naming_gen::SWAP_BUTTON;
                if art[o + 3] == 0 {
                    continue;
                }
                fb.set_pixel((188 + x) as u32, (75 + y) as u32, swap_box);
            }
        }
        // The page-swap label's sheet is 40 px wide (`page_swap_lower.png` is
        // 40x8, its ink in the left 24 columns): the source stride has to be the
        // sheet's, not the ink's. The sprite's own `y2` is the slide
        // (`PageSwapSprite_SlideOff/SlideOn`), and the single frame at -4 is
        // invisible.
        let label = match label_page {
            0 => firered_data::naming_gen::SWAP_TEXT_UPPER,
            1 => firered_data::naming_gen::SWAP_TEXT,
            _ => firered_data::naming_gen::SWAP_TEXT_OTHERS,
        };
        let label_y2 = self.page_swap.as_ref().map(|s| s.label_y2).unwrap_or(0);
        let label_hidden = self
            .page_swap
            .as_ref()
            .map(|s| s.label_hidden)
            .unwrap_or(false);
        if !label_hidden {
            blit_intro_sprite(fb, label, 40, 8, 192, 80 + label_y2, 0, crate::fade::FadeColor::Black);
        }
        // Same-priority OBJs are ordered by subpriority: the frame (0)
        // covers the sliding label (1) and button (2), including its border.
        blit_intro_sprite(fb, firered_data::naming_gen::SWAP_FRAME, 40, 32, 184, 72, 0, crate::fade::FadeColor::Black);
        blit_intro_sprite(fb, firered_data::naming_gen::BACK_BUTTON, 40, 24, 184, 104, 0, crate::fade::FadeColor::Black);
        blit_intro_sprite(fb, firered_data::naming_gen::OK_BUTTON, 40, 24, 184, 128, 0, crate::fade::FadeColor::Black);
        // The selected button's ring (`TryStartButtonFlash` paints entry 14 of
        // its palette): the sheets are drawn as-is, and the ring is laid back
        // over the button with each channel blended towards white by
        // `flash_shown`/16. A stopped one-shot retains the last written
        // palette value until TryStartButtonFlash restores that button. `BUTTON_PAGE`'s ring is the page-swap frame's
        // own (PALTAG_PAGE_SWAP), the other two their own sheets'.
        let ring = match self.flash_button {
            BUTTON_PAGE => Some((firered_data::naming_gen::SWAP_FRAME_RING, 40, 32, 184, 72)),
            BUTTON_BACK => Some((firered_data::naming_gen::BACK_BUTTON_RING, 40, 24, 184, 104)),
            BUTTON_OK => Some((firered_data::naming_gen::OK_BUTTON_RING, 40, 24, 184, 128)),
            _ => None,
        };
        if let Some((art, w, h, x0, y0)) = ring {
            let k = self.flash_shown.max(0) as u32;
            let inv = |c: u8| {
                let c5 = (c >> 3) as u32;
                let out = c5 + (((31 - c5) * k) >> 4);
                ((out << 3) | (out >> 2)) as u8
            };
            for y in 0..h {
                for x in 0..w {
                    let o = ((y * w + x) * 4) as usize;
                    if art[o + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        (x0 + x) as u32,
                        (y0 + y) as u32,
                        Rgba::rgb(inv(art[o]), inv(art[o + 1]), inv(art[o + 2])),
                    );
                }
            }
        }
    }

    fn mode3_incremental_parts(&self) -> Option<(u64, u64, u64, u64, u64)> {
        if self.page_swap.is_some() || self.box_name {
            return None;
        }
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        let mut mix = |b: u8| {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        };
        mix(self.page as u8);
        mix(u8::from(self.rival) | (u8::from(self.player_female) << 1));
        mix(self.max as u8);
        mix(0xFF);
        for &b in self.title.as_bytes() {
            mix(b);
        }
        mix(0xFE);
        if let Some((sp, pid)) = &self.mon_identity {
            for &b in sp.as_bytes() {
                mix(b);
            }
            for b in pid.to_le_bytes() {
                mix(b);
            }
        }
        let base_7 = ((h ^ (h >> 7) ^ (h >> 14) ^ (h >> 21) ^ (h >> 28)) & 0x7F).max(1);
        let mut nh = 0xCBF2_9CE4_8422_2325u64;
        for &b in self.name.as_bytes() {
            nh = (nh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
        }
        let name_5 = (((self.name.len() as u64) & 7) << 2)
            | ((nh ^ (nh >> 7) ^ (nh >> 17) ^ (nh >> 29)) & 3);
        let avatar_frame = if self.mon_identity.is_some() {
            0u64
        } else {
            self.naming_avatar_frame() as u64
        };
        let dx_idx = (((self.frames.saturating_sub(1) / 8) + 1) % 4) as u64;
        let bob_idx = ((self.frames.saturating_sub(self.entry_pos_frame + 1) / 9) % 4) as u64;
        let top_7 = ((avatar_frame & 7) << 4) | ((dx_idx & 3) << 2) | (bob_idx & 3);
        let top_12 = (name_5 << 7) | top_7;
        let crow_3 = if self.button_at_cursor().is_none() {
            (self.y.clamp(0, 3) as u64) & 7
        } else {
            4
        };
        let f_btn_3 = ((self.flash_button + 1).clamp(0, 4) as u64) & 7;
        let f_shw_5 = if (0..BUTTON_COUNT).contains(&self.flash_button) {
            (self.flash_shown.clamp(0, 16) as u64) & 0x1F
        } else {
            0
        };
        Some((base_7, top_12, crow_3, f_btn_3, f_shw_5))
    }

    pub(crate) fn mode3_underlay_key(&self) -> Option<u64> {
        let (base_7, top_12, crow_3, f_btn_3, f_shw_5) = self.mode3_incremental_parts()?;
        Some(
            0xAA10_0000_0000_0000
                | (base_7 << 39)
                | (top_12 << 27)
                | (crow_3 << 24)
                | (f_btn_3 << 21)
                | (f_shw_5 << 16)
                | (SCREEN_H as u64 & 0xFF),
        )
    }

    pub(crate) fn try_draw_mode3_incremental(
        &self,
        fb: &mut FrameBuffer,
        prev_underlay_key: Option<u64>,
    ) -> Option<u64> {
        let prev = prev_underlay_key?;
        if (prev >> 48) != 0xAA10 {
            return None;
        }
        let fb_w = fb.width as usize;
        if fb_w != SCREEN_W as usize
            || (fb.height as usize) < SCREEN_H as usize
            || (fb.data.as_ptr() as usize & 3) != 0
        {
            return None;
        }
        let (base_7, top_12, crow_3, f_btn_3, f_shw_5) = self.mode3_incremental_parts()?;
        let prev_base_7 = (prev >> 39) & 0x7F;
        if base_7 != prev_base_7 {
            return None;
        }
        let prev_top_12 = (prev >> 27) & 0xFFF;
        let prev_crow = (prev >> 24) & 7;
        let prev_f_btn = (prev >> 21) & 7;
        let prev_f_shw = (prev >> 16) & 0x1F;

        let kb_art = match self.page {
            0 => &firered_data::packed_rgba::NAMING_KEYBOARD_1_RGBA,
            1 => &firered_data::packed_rgba::NAMING_KEYBOARD_2_RGBA,
            _ => &firered_data::packed_rgba::NAMING_KEYBOARD_3_RGBA,
        };
        let mut y0: u8 = SCREEN_H as u8;
        let mut y1: u8 = 0;
        let mut mark_y = |a: u8, b: u8| {
            if a < y0 {
                y0 = a;
            }
            if b > y1 {
                y1 = b;
            }
        };

        // 1. Top box & avatar (`avatar: x=40..72, y=21..56`; `entry: x=72..188, y=48..68`):
        let top_changed = top_12 != prev_top_12;
        if top_changed {
            let avatar_changed = ((top_12 >> 4) & 7) != ((prev_top_12 >> 4) & 7);
            let entry_changed = (top_12 & !0x70) != (prev_top_12 & !0x70);
            if avatar_changed {
                firered_data::packed_rgba::NAMING_BACKGROUND_RGBA.blit_band_with_pal_lut(
                    &mut fb.data,
                    fb_w,
                    SCREEN_W as usize,
                    SCREEN_H as usize,
                    0,
                    0,
                    21,
                    56,
                    40,
                    72,
                    false,
                    false,
                    true,
                    |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
                );
                if let Some((species, personality)) = &self.mon_identity {
                    if let Some(icon) = firered_data::IconDb::shared().icon_for(species, *personality) {
                        blit_intro_sprite(fb, icon, 32, 32, 40, 24, 0, crate::fade::FadeColor::Black);
                    }
                } else if self.rival {
                    let frame = self.naming_avatar_frame();
                    let base = frame * 16 * 32 * 4;
                    blit_intro_sprite(
                        fb,
                        &firered_data::naming_gen::RIVAL[base..base + 16 * 32 * 4],
                        16,
                        32,
                        48,
                        21,
                        0,
                        crate::fade::FadeColor::Black,
                    );
                } else {
                    let sheet = self.naming_avatar();
                    let dst_base = fb.data.as_mut_ptr() as *mut u32;
                    for fy in 0..32usize {
                        let row_ptr = unsafe { dst_base.add((21 + fy) * fb_w + 48) };
                        for fx in 0..16usize {
                            let c = sheet.pixel(0, fx, fy);
                            if c.a != 0 {
                                unsafe {
                                    *row_ptr.add(fx) = u32::from_le_bytes([c.r, c.g, c.b, 255]);
                                }
                            }
                        }
                    }
                }
                mark_y(21, 56);
            }
            if entry_changed {
                firered_data::packed_rgba::NAMING_BACKGROUND_RGBA.blit_band_with_pal_lut(
                    &mut fb.data,
                    fb_w,
                    SCREEN_W as usize,
                    SCREEN_H as usize,
                    0,
                    0,
                    48,
                    68,
                    72,
                    188,
                    false,
                    false,
                    true,
                    |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
                );
                self.draw_entry_text_dynamic(fb);
                mark_y(48, 68);
            }
        }

        // 2. Keyboard cursor row(s) (`x = 24..176, y = 80 + r*16 .. 96 + r*16`):
        let restore_kb_row = |fb: &mut FrameBuffer, r: usize| {
            let ry0 = 80 + r * 16;
            let ry1 = ry0 + 16;
            firered_data::packed_rgba::NAMING_BACKGROUND_RGBA.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                SCREEN_W as usize,
                SCREEN_H as usize,
                0,
                0,
                ry0,
                ry1,
                24,
                176,
                false,
                false,
                true,
                |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
            );
            kb_art.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                SCREEN_W as usize,
                SCREEN_H as usize,
                0,
                0,
                ry0,
                ry1,
                24,
                176,
                false,
                false,
                false,
                |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
            );
            draw_keyboard_row_glyphs(
                fb,
                self.page,
                r,
                0,
                Rgba::rgb(255, 255, 255),
                Rgba::rgb(99, 99, 99),
            );
            (ry0 as u8, ry1 as u8)
        };
        if prev_crow < 4 {
            let (a, b) = restore_kb_row(fb, prev_crow as usize);
            mark_y(a, b);
        }
        if crow_3 < 4 && crow_3 != prev_crow {
            let (a, b) = restore_kb_row(fb, crow_3 as usize);
            mark_y(a, b);
        }
        if crow_3 < 4 {
            self.draw_cursor(fb, None);
        }

        // 3. Right-hand button flash (`x = 184..232, y = 72..152`):
        if (f_btn_3, f_shw_5) != (prev_f_btn, prev_f_shw) {
            let restore_btn = |fb: &mut FrameBuffer, btn_id: i32| -> (u8, u8) {
                let (by0, by1) = match btn_id {
                    BUTTON_PAGE => (72usize, 104usize),
                    BUTTON_BACK => (104usize, 128usize),
                    _ => (128usize, 152usize),
                };
                firered_data::packed_rgba::NAMING_BACKGROUND_RGBA.blit_band_with_pal_lut(
                    &mut fb.data,
                    fb_w,
                    SCREEN_W as usize,
                    SCREEN_H as usize,
                    0,
                    0,
                    by0,
                    by1,
                    184,
                    232,
                    false,
                    false,
                    true,
                    |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
                );
                let ky0 = by0.max(75);
                let ky1 = by1.min(151);
                if ky0 < ky1 {
                    kb_art.blit_band_with_pal_lut(
                        &mut fb.data,
                        fb_w,
                        SCREEN_W as usize,
                        SCREEN_H as usize,
                        0,
                        0,
                        ky0,
                        ky1,
                        184,
                        189,
                        false,
                        false,
                        false,
                        |px| u32::from_le_bytes([px[0], px[1], px[2], 255]),
                    );
                }
                match btn_id {
                    BUTTON_PAGE => {
                        let label_page = (self.page + 1) % KB_PAGES.len();
                        let swap_box = match label_page {
                            0 => Rgba::rgb(123, 173, 198),
                            1 => Rgba::rgb(214, 156, 115),
                            _ => Rgba::rgb(148, 189, 107),
                        };
                        for y in 0..16i32 {
                            for x in 0..32i32 {
                                let o = ((y * 32 + x) * 4) as usize;
                                if firered_data::naming_gen::SWAP_BUTTON[o + 3] != 0 {
                                    fb.set_pixel((188 + x) as u32, (75 + y) as u32, swap_box);
                                }
                            }
                        }
                        let label = match label_page {
                            0 => firered_data::naming_gen::SWAP_TEXT_UPPER,
                            1 => firered_data::naming_gen::SWAP_TEXT,
                            _ => firered_data::naming_gen::SWAP_TEXT_OTHERS,
                        };
                        blit_intro_sprite(
                            fb,
                            label,
                            40,
                            8,
                            192,
                            80,
                            0,
                            crate::fade::FadeColor::Black,
                        );
                        blit_intro_sprite(
                            fb,
                            firered_data::naming_gen::SWAP_FRAME,
                            40,
                            32,
                            184,
                            72,
                            0,
                            crate::fade::FadeColor::Black,
                        );
                    }
                    BUTTON_BACK => {
                        blit_intro_sprite(
                            fb,
                            firered_data::naming_gen::BACK_BUTTON,
                            40,
                            24,
                            184,
                            104,
                            0,
                            crate::fade::FadeColor::Black,
                        );
                    }
                    _ => {
                        blit_intro_sprite(
                            fb,
                            firered_data::naming_gen::OK_BUTTON,
                            40,
                            24,
                            184,
                            128,
                            0,
                            crate::fade::FadeColor::Black,
                        );
                    }
                }
                (by0 as u8, by1 as u8)
            };
            if prev_f_btn != f_btn_3 && (1..=3).contains(&prev_f_btn) {
                let (a, b) = restore_btn(fb, prev_f_btn as i32 - 1);
                mark_y(a, b);
            }
            if (1..=3).contains(&f_btn_3) {
                let (a, b) = restore_btn(fb, f_btn_3 as i32 - 1);
                mark_y(a, b);
                let ring = match self.flash_button {
                    BUTTON_PAGE => Some((firered_data::naming_gen::SWAP_FRAME_RING, 40, 32, 184, 72)),
                    BUTTON_BACK => Some((firered_data::naming_gen::BACK_BUTTON_RING, 40, 24, 184, 104)),
                    BUTTON_OK => Some((firered_data::naming_gen::OK_BUTTON_RING, 40, 24, 184, 128)),
                    _ => None,
                };
                if let Some((art, w, h, x0, y0_r)) = ring {
                    let k = self.flash_shown.max(0) as u32;
                    let inv = |c: u8| {
                        let c5 = (c >> 3) as u32;
                        let out = c5 + (((31 - c5) * k) >> 4);
                        ((out << 3) | (out >> 2)) as u8
                    };
                    for y in 0..h {
                        for x in 0..w {
                            let o = ((y * w + x) * 4) as usize;
                            if art[o + 3] != 0 {
                                fb.set_pixel(
                                    (x0 + x) as u32,
                                    (y0_r + y) as u32,
                                    Rgba::rgb(inv(art[o]), inv(art[o + 1]), inv(art[o + 2])),
                                );
                            }
                        }
                    }
                }
            }
        }

        let btn_changed = (f_btn_3, f_shw_5) != (prev_f_btn, prev_f_shw);
        let kb_changed = prev_crow < 4 || crow_3 < 4;
        let x_band: u64 = if !top_changed && !kb_changed && btn_changed {
            1 // (184, 232)
        } else if !btn_changed && !top_changed {
            2 // (24, 176)
        } else if !btn_changed {
            3 // (24, 188)
        } else {
            0 // (24, 232)
        };
        if y0 >= y1 {
            y0 = 0;
            y1 = 0;
        }
        Some(
            0xAA10_0000_0000_0000
                | (x_band << 46)
                | (base_7 << 39)
                | (top_12 << 27)
                | (crow_3 << 24)
                | (f_btn_3 << 21)
                | (f_shw_5 << 16)
                | ((y0 as u64) << 8)
                | (y1 as u64),
        )
    }
}

#[cfg(test)]
mod gba_name_entry_incremental_tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    #[test]
    fn name_entry_incremental_render_matches_full_draw_byte_for_byte() {
        for mode in 0..3 {
            let mut entry = match mode {
                0 => NameEntry::new_player(false),
                1 => NameEntry::new(true),
                _ => NameEntry::new_mon_identity("PIKACHU", 0x1234_5678),
            };
            let mut inc_fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            let mut full_fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            let mut last_static_key: Option<u64> = None;
            let mut last_underlay_key: Option<u64> = None;
            let mut inc_hits = 0usize;

            for frame in 0..220u32 {
                let mut input = InputState::new();
                input.begin_frame();
                match frame {
                    12 | 25 | 38 => input.press(GbButton::Right),
                    50 | 64 => input.press(GbButton::Down),
                    75 | 96 => input.press(GbButton::A),
                    112 => input.press(GbButton::B),
                    125 => input.press(GbButton::Select),
                    175 => input.press(GbButton::Start),
                    _ => {}
                }
                let keys = read_keys(&input);
                let _ = entry.update(&keys);

                let skey = entry.static_mode3_frame_key(None);
                if skey.is_none() || skey != last_static_key {
                    if let Some(ukey) =
                        entry.try_draw_mode3_incremental(&mut inc_fb, last_underlay_key)
                    {
                        last_underlay_key = Some(ukey);
                        inc_hits += 1;
                    } else {
                        entry.draw(&mut inc_fb);
                        last_underlay_key = entry.mode3_underlay_key();
                    }
                    last_static_key = skey;
                }

                entry.draw(&mut full_fb);
                assert_eq!(
                    inc_fb.data, full_fb.data,
                    "NameEntry incremental render diverged at mode={mode}, frame={frame}"
                );
            }
            assert!(
                inc_hits > 60,
                "expected >60 NameEntry incremental hits in mode={mode}, got {inc_hits}"
            );
        }
    }
}
