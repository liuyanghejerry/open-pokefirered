//! The decomp's text control codes — `EXT_CTRL_CODE_*` (`include/characters.h:
//! 225-250`) and the `CHAR_*` codes around them — and the `{NAME}` tokens the
//! converted text spells them with.
//!
//! The ROM's printer (`src/text.c:638-800`) walks a byte stream: a glyph byte
//! prints, `EXT_CTRL_CODE_BEGIN` (0xFC) switches on the next byte, and each
//! code consumes its own arguments from the stream. `charmap.txt` names those
//! byte runs (`FILL_WINDOW` = `FC 0F`, `PAUSE` = `FC 08`, `FONT_MALE` =
//! `FC 06 04`, `MUS_OBTAIN_BADGE` = `04 01`), so a converted text is a token
//! stream that decodes the same way: [`GameText`](crate::font::GameText)
//! expands every `{NAME}` through the generated table and walks the bytes.
//!
//! [`CODE_TABLE`] is the whole survey: every code, its arguments, what the ROM
//! does with it (with line numbers) and what this port does.

use crate::font_gen::CHARMAP_NAMES;

/// One control code the printer ran into, with its arguments already read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// `{COLOR c}` (0x01) — the glyph body's palette index (`TEXT_COLOR_*`).
    Color(u8),
    /// `{HIGHLIGHT c}` (0x02) — the glyph background's palette index.
    Highlight(u8),
    /// `{SHADOW c}` (0x03) — the drop shadow's palette index.
    Shadow(u8),
    /// `{COLOR_HIGHLIGHT_SHADOW c h s}` (0x04) — all three at once.
    ColorHighlightShadow(u8, u8, u8),
    /// `{PALETTE c}` (0x05) — consumed and ignored, exactly as the ROM does.
    Palette(u8),
    /// `{FONT id}` (0x06) — switch the glyph set.
    Font(u8),
    /// `{RESET_FONT}` (0x07) — back to the printer's own font.
    ResetFont,
    /// `{PAUSE n}` (0x08) — hold the printer `n` frames.
    Pause(u8),
    /// `{PAUSE_UNTIL_PRESS}` (0x09) — wait for A/B (what `\p`/`\l` also do).
    PauseUntilPress,
    /// `{WAIT_SE}` (0x0A) — wait for the running SE to finish.
    WaitSe,
    /// `{PLAY_BGM}{<id>}` (0x0B + 2 bytes) — start a song.
    PlayBgm(u16),
    /// `{PLAY_SE}{<id>}` (0x10 + 2 bytes) — play an SE.
    PlaySe(u16),
    /// `{PAUSE_MUSIC}` (0x17).
    PauseMusic,
    /// `{RESUME_MUSIC}` (0x18).
    ResumeMusic,
    /// `{ESCAPE n}` (0x0C) — print `n` as an extended glyph (0x100 + n).
    Escape(u8),
    /// `{SHIFT_RIGHT n}` (0x0D) — pen x = the window's left + n.
    ShiftRight(u8),
    /// `{SHIFT_DOWN n}` (0x0E) — pen y = the window's top + n.
    ShiftDown(u8),
    /// `{FILL_WINDOW}` (0x0F) — wipe the window to the background colour.
    FillWindow,
    /// `{CLEAR n}` (0x11) — wipe the next `n` pixels of the current line.
    Clear(u8),
    /// `{SKIP n}` (0x12) — pen x = the window's left + n (same as
    /// `SHIFT_RIGHT`; the ROM kept both).
    Skip(u8),
    /// `{CLEAR_TO n}` (0x13) — wipe from the pen to the window's left + n.
    ClearTo(u8),
    /// `{MIN_LETTER_SPACING n}` (0x14) — a floor on the letter spacing.
    MinLetterSpacing(u8),
    /// `{JPN}` (0x15) — the Japanese glyph widths.
    Jpn,
    /// `{ENG}` (0x16) — back to the Latin widths.
    Eng,
}

/// What this port does with a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The dialogue printer applies it while it prints.
    Done,
    /// Parsed and carried in `Page::events`, but the port's own box does not
    /// act on it: it has no window pixel buffer to wipe, no SE drain, no
    /// letter-spacing floor — and the Latin glyph sets a `{FONT …}` can switch
    /// between are the same art, so switching is invisible by construction.
    Partial,
    /// The ROM itself does nothing with it: the code is read, its argument is
    /// thrown away, and that is the whole of its behaviour.
    Noop,
    /// Nothing to do in this port at all (no Japanese font).
    Na,
}

/// One row of the survey: a control code, its arguments, the ROM's behaviour
/// and this port's.
pub struct CodeInfo {
    /// `EXT_CTRL_CODE_*` name as `charmap.txt` spells it.
    pub name: &'static str,
    /// The code byte after `EXT_CTRL_CODE_BEGIN`.
    pub byte: u8,
    /// The arguments it consumes from the stream.
    pub args: &'static str,
    /// What the ROM does (`src/text.c` unless noted).
    pub rom: &'static str,
    /// This port's status.
    pub status: Status,
}

/// Every `EXT_CTRL_CODE_*` the decomp defines (`include/characters.h:225-250`),
/// in code order. `CODE_TABLE_*` pins the count so a new code has to be added
/// here as well.
pub static CODE_TABLE: &[CodeInfo] = &[
    CodeInfo { name: "COLOR", byte: 0x01, args: "1 colour", rom: "fgColor = arg (:675-679), regenerates the half-row lookup", status: Status::Done },
    CodeInfo { name: "HIGHLIGHT", byte: 0x02, args: "1 colour", rom: "bgColor = arg (:680-684); it is the glyph cell's own background (`sFontHalfRowLookupTable`, text_printer.c:156-173)", status: Status::Done },
    CodeInfo { name: "SHADOW", byte: 0x03, args: "1 colour", rom: "shadowColor = arg (:685-689)", status: Status::Done },
    CodeInfo { name: "COLOR_HIGHLIGHT_SHADOW", byte: 0x04, args: "3 colours", rom: "all three at once (:690-698)", status: Status::Done },
    CodeInfo { name: "PALETTE", byte: 0x05, args: "1 byte", rom: "reads the argument and throws it away (:699-701) — the port does exactly that, and `{HIGHLIGHT}` is what moves a cell background", status: Status::Noop },
    CodeInfo { name: "FONT", byte: 0x06, args: "1 font id", rom: "glyphId = arg (:702-705) — FONT_NORMAL/COPY_1/COPY_2/MALE/FEMALE/SMALL", status: Status::Done },
    CodeInfo { name: "RESET_FONT", byte: 0x07, args: "none", rom: "back to the printer's own font (:706-707)", status: Status::Done },
    CodeInfo { name: "PAUSE", byte: 0x08, args: "1 frame count", rom: "delayCounter = arg, RENDER_STATE_PAUSE (:708-712, :906-911)", status: Status::Done },
    CodeInfo { name: "PAUSE_UNTIL_PRESS", byte: 0x09, args: "none", rom: "RENDER_STATE_WAIT (:713-717) — TextPrinterWait reads A/B, no arrow", status: Status::Done },
    CodeInfo { name: "WAIT_SE", byte: 0x0A, args: "none", rom: "RENDER_STATE_WAIT_SE until !IsSEPlaying (:718-720, :902-905)", status: Status::Done },
    CodeInfo { name: "PLAY_BGM", byte: 0x0B, args: "2 bytes (song)", rom: "PlayBGM(little-endian id) (:721-728)", status: Status::Done },
    CodeInfo { name: "ESCAPE", byte: 0x0C, args: "1 byte", rom: "the next glyph is 0x100 + arg (:736-739)", status: Status::Done },
    CodeInfo { name: "SHIFT_RIGHT", byte: 0x0D, args: "1 x", rom: "currentX = window.x + arg (:740-743)", status: Status::Done },
    CodeInfo { name: "SHIFT_DOWN", byte: 0x0E, args: "1 y", rom: "currentY = window.y + arg (:744-747)", status: Status::Done },
    CodeInfo { name: "FILL_WINDOW", byte: 0x0F, args: "none", rom: "FillWindowPixelBuffer(window, bgColor) (:748-750)", status: Status::Done },
    CodeInfo { name: "PLAY_SE", byte: 0x10, args: "2 bytes (se)", rom: "PlaySE(little-endian id) (:729-735)", status: Status::Done },
    CodeInfo { name: "CLEAR", byte: 0x11, args: "1 width", rom: "wipe `width` px from the pen, pen += width (:757-766)", status: Status::Done },
    CodeInfo { name: "SKIP", byte: 0x12, args: "1 x", rom: "currentX = window.x + arg (:767-770)", status: Status::Done },
    CodeInfo { name: "CLEAR_TO", byte: 0x13, args: "1 x", rom: "wipe from the pen to window.x + arg (:771-784)", status: Status::Done },
    CodeInfo { name: "MIN_LETTER_SPACING", byte: 0x14, args: "1 spacing", rom: "minLetterSpacing = arg (:785-787)", status: Status::Done },
    CodeInfo { name: "JPN", byte: 0x15, args: "none", rom: "japanese = TRUE (:788-790) — the Japanese glyph widths", status: Status::Na },
    CodeInfo { name: "ENG", byte: 0x16, args: "none", rom: "japanese = FALSE (:791-793)", status: Status::Na },
    CodeInfo { name: "PAUSE_MUSIC", byte: 0x17, args: "none", rom: "m4aMPlayStop(&gMPlayInfo_BGM) (:751-753)", status: Status::Done },
    CodeInfo { name: "RESUME_MUSIC", byte: 0x18, args: "none", rom: "m4aMPlayContinue(&gMPlayInfo_BGM) (:754-756)", status: Status::Done },
];

/// The code byte -> row, for the parser.
fn info_of(byte: u8) -> Option<&'static CodeInfo> {
    CODE_TABLE.iter().find(|c| c.byte == byte)
}

/// The charmap's bytes for a `{NAME}` token (`None` = not a charmap name: a
/// value placeholder or a token this port drops).
pub fn name_bytes(name: &str) -> Option<&'static [u8]> {
    CHARMAP_NAMES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, bytes)| *bytes)
}

/// The value a `{NAME}` argument carries: a charmap name (`RED` = 4,
/// `MUS_OBTAIN_BADGE` = 0x0104, little-endian like the ROM's two-byte reads) or
/// a literal the text writes (`0xFE`, `254`).
pub fn arg_value(arg: &str) -> Option<i64> {
    if let Some(bytes) = name_bytes(arg) {
        return Some(
            bytes
                .iter()
                .enumerate()
                .fold(0i64, |acc, (i, b)| acc | (*b as i64) << (8 * i)),
        );
    }
    let t = arg.trim();
    match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        Some(hex) => i64::from_str_radix(hex, 16).ok(),
        None => t.parse::<i64>().ok(),
    }
}

/// How many arguments a code consumes from the stream after its own bytes
/// (`src/text.c:670-793`).
pub fn arg_count(byte: u8) -> usize {
    match byte {
        0x04 => 3,
        0x0B | 0x10 => 2,
        0x01 | 0x02 | 0x03 | 0x05 | 0x06 | 0x08 | 0x0C | 0x0D | 0x0E | 0x11 | 0x12 | 0x13
        | 0x14 => 1,
        _ => 0,
    }
}

/// A control code the text spelled, with the arguments read so far. A code can
/// be short of them: the charmap lets a value ride its own token
/// (`{PLAY_BGM}{MUS_OBTAIN_BADGE}`), and the ROM reads the value straight off
/// the stream either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedControl {
    byte: u8,
    args: Vec<u8>,
}

impl ParsedControl {
    /// Arguments the stream still owes this code.
    pub fn missing(&self) -> usize {
        arg_count(self.byte).saturating_sub(self.args.len())
    }

    /// True once it has all of them.
    pub fn complete(&self) -> bool {
        self.missing() == 0
    }

    /// Feed it the next argument, as the bytes the charmap spells it with
    /// (`{MUS_OBTAIN_BADGE}` is the pair `04 01`, `{SE_SELECT}` the pair
    /// `05 00` — the ROM's two-byte little-endian reads).
    pub fn push_bytes(&mut self, bytes: &[u8]) {
        self.args.extend_from_slice(bytes);
    }

    /// The finished control (`None` while arguments are still missing).
    pub fn control(&self) -> Option<Control> {
        if !self.complete() {
            return None;
        }
        let a = |i: usize| self.args.get(i).copied().unwrap_or(0);
        Some(match self.byte {
            0x01 => Control::Color(a(0)),
            0x02 => Control::Highlight(a(0)),
            0x03 => Control::Shadow(a(0)),
            0x04 => Control::ColorHighlightShadow(a(0), a(1), a(2)),
            0x05 => Control::Palette(a(0)),
            0x06 => Control::Font(a(0)),
            0x07 => Control::ResetFont,
            0x08 => Control::Pause(a(0)),
            0x09 => Control::PauseUntilPress,
            0x0A => Control::WaitSe,
            0x0B => Control::PlayBgm(a(0) as u16 | (a(1) as u16) << 8),
            0x0C => Control::Escape(a(0)),
            0x0D => Control::ShiftRight(a(0)),
            0x0E => Control::ShiftDown(a(0)),
            0x0F => Control::FillWindow,
            0x10 => Control::PlaySe(a(0) as u16 | (a(1) as u16) << 8),
            0x11 => Control::Clear(a(0)),
            0x12 => Control::Skip(a(0)),
            0x13 => Control::ClearTo(a(0)),
            0x14 => Control::MinLetterSpacing(a(0)),
            0x15 => Control::Jpn,
            0x16 => Control::Eng,
            0x17 => Control::PauseMusic,
            0x18 => Control::ResumeMusic,
            _ => return None,
        })
    }
}

/// Read a control out of a `{NAME [arg…]}` token the way the ROM reads its
/// byte stream: the name's own bytes carry the code — and often its argument
/// (`FONT_MALE` is `FC 06 04`) — and any words after the name in the braces are
/// further arguments (`{COLOR RED}`, `{PAUSE 0xFE}`).
///
/// `None` = the token is not a control code: a value placeholder, a bare
/// argument value (`{MUS_OBTAIN_BADGE}`), or something this port drops.
pub fn parse_token(inner: &str) -> Option<ParsedControl> {
    let mut words = inner.split_whitespace();
    let name = words.next()?;
    let bytes = name_bytes(name)?;
    if bytes.first() != Some(&0xFC) {
        return None; // a bare value, consumed by the code before it
    }
    let byte = *bytes.get(1)?;
    info_of(byte)?;
    let mut args: Vec<u8> = bytes[2..].to_vec();
    for word in words {
        args.push(arg_value(word)? as u8);
    }
    Some(ParsedControl { byte, args })
}

/// The `TEXT_COLOR_*` palette indices (`include/characters.h:246-262`).
pub mod color {
    pub const TRANSPARENT: u8 = 0x0;
    pub const WHITE: u8 = 0x1;
    pub const DARK_GRAY: u8 = 0x2;
    pub const LIGHT_GRAY: u8 = 0x3;
    pub const RED: u8 = 0x4;
    pub const LIGHT_RED: u8 = 0x5;
    pub const GREEN: u8 = 0x6;
    pub const LIGHT_GREEN: u8 = 0x7;
    pub const BLUE: u8 = 0x8;
    pub const LIGHT_BLUE: u8 = 0x9;
}

/// The dialog window's own palette — `graphics/text_window/stdpal_0.pal`, the
/// 16 colours the ROM loads into `DLG_WINDOW_PALETTE_NUM`
/// (`new_menu_helpers.c:12,460`) and the ones `TEXT_COLOR_*` index into. The
/// `.pal` is JASC (8-bit approximations of 5-bit channels); these are the
/// values the GBA itself would hand back, `(v5 << 3) | (v5 >> 2)` — the same
/// step the intro's art gets (M604), which is why the ROM's DARK_GRAY reads
/// 99 here and the DIALOGUE's RED 231.
pub const WINDOW_PALETTE: [[u8; 3]; 16] = [
    [115, 206, 165], // 0 transparent (the key colour)
    [255, 255, 255], // 1 WHITE
    [99, 99, 99],    // 2 DARK_GRAY
    [214, 214, 206], // 3 LIGHT_GRAY
    [231, 8, 8],     // 4 RED
    [255, 189, 115], // 5 LIGHT_RED
    [33, 156, 8],    // 6 GREEN
    [148, 247, 148], // 7 LIGHT_GREEN
    [49, 82, 206],   // 8 BLUE
    [165, 198, 247], // 9 LIGHT_BLUE
    [255, 255, 255], // A TEXT_DYNAMIC_COLOR_1
    [214, 231, 247], // B TEXT_DYNAMIC_COLOR_2
    [165, 214, 231], // C TEXT_DYNAMIC_COLOR_3
    [231, 247, 255], // D TEXT_DYNAMIC_COLOR_4
    [115, 165, 198], // E TEXT_DYNAMIC_COLOR_5
    [74, 115, 165],  // F TEXT_DYNAMIC_COLOR_6
];

/// The RGB of a `TEXT_COLOR_*` index (`DARK_GRAY` = 98,98,98).
pub fn text_color_rgb(index: u8) -> [u8; 3] {
    WINDOW_PALETTE[(index & 0xF) as usize]
}

/// The signpost plaque's palette — `graphics/text_window/stdpal_1.pal`, what
/// `LoadSignpostWindowFrameGfx` (:712) puts in the same slot when
/// `IsMsgSignpost()` is set. Its first ten entries are the dialogue window's
/// own (`TEXT_COLOR_*` reads the same), so only the frame's shades differ:
/// the plaque is grey (`f` = 107,115,123) over pale grey fill (`b`/`c`/`e`),
/// where the dialogue box is blue over white. Same 5-bit expansion as
/// [`WINDOW_PALETTE`].
pub const SIGNPOST_PALETTE: [[u8; 3]; 16] = [
    [115, 206, 165], // 0 transparent (the key colour)
    [255, 255, 255], // 1 WHITE
    [99, 99, 99],    // 2 DARK_GRAY
    [214, 214, 206], // 3 LIGHT_GRAY
    [231, 8, 8],     // 4 RED
    [255, 189, 115], // 5 LIGHT_RED
    [33, 156, 8],    // 6 GREEN
    [148, 247, 148], // 7 LIGHT_GREEN
    [49, 82, 206],   // 8 BLUE
    [165, 198, 247], // 9 LIGHT_BLUE
    [255, 255, 255], // A
    [206, 206, 222], // B the plaque's own fill
    [206, 206, 222], // C
    [231, 247, 255], // D
    [206, 206, 222], // E
    [107, 115, 123], // F the plaque's dark edge
];

/// Which colour a speaker's text takes — the English release's stand-in for the
/// Japanese gender fonts (`AddTextPrinterDiffStyle`, `new_menu_helpers.c:422-437`):
/// male NPCs print in BLUE, female NPCs in RED, mons and neutral text in
/// DARK_GRAY. `GetColorFromTextColorTable` (`dynamic_placeholder_text_util.c:128`)
/// picks the side of the pair table from the object's graphics id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakerColor {
    Male,
    Female,
    Neutral,
}

impl SpeakerColor {
    /// `GetColorFromTextColorTable(graphicsId)`: the table is stored as
    /// `low_nibble | high_nibble << 4` per *pair* of graphics ids, low nibble
    /// first (even id), and anything past the table is neutral (3).
    pub fn from_graphics_id(table: &[u8], graphics_id: u16) -> Self {
        let pair = (graphics_id >> 1) as usize;
        let shift = (graphics_id & 1) as u32 * 4;
        let value = match table.get(pair) {
            Some(entry) => (entry >> shift) & 0xF,
            None => 3,
        };
        match value {
            0 => SpeakerColor::Male,
            1 => SpeakerColor::Female,
            _ => SpeakerColor::Neutral,
        }
    }

    /// The `TEXT_COLOR_*` this speaker's text prints in.
    pub fn color(self) -> u8 {
        match self {
            SpeakerColor::Male => color::BLUE,
            SpeakerColor::Female => color::RED,
            SpeakerColor::Neutral => color::DARK_GRAY,
        }
    }

    /// The colour a script names with `textcolor` — `ScrCmd_textcolor`
    /// (src/scrcmd.c:1257-1262) writes the id into `VAR_TEXT_COLOR`
    /// (`gSpecialVar_TextColor`), and `ContextNpcGetTextColor`
    /// (src/field_specials.c:1548-1570) returns it while it is not
    /// `NPC_TEXT_COLOR_DEFAULT`. The ids are include/constants/vars.h:336-343:
    /// MALE 0 (blue, `FONT_MALE`), FEMALE 1 (red), MON 2 and NEUTRAL 3 (both
    /// the dark grey, `AddTextPrinterDiffStyle`, new_menu_helpers.c:422-437).
    /// `NPC_TEXT_COLOR_DEFAULT` — and anything the corpus spells oddly — means
    /// "no explicit colour": the speaker's own sprite decides (`None`).
    pub fn from_script_name(name: &str) -> Option<Self> {
        match name {
            "NPC_TEXT_COLOR_MALE" => Some(SpeakerColor::Male),
            "NPC_TEXT_COLOR_FEMALE" => Some(SpeakerColor::Female),
            "NPC_TEXT_COLOR_MON" | "NPC_TEXT_COLOR_NEUTRAL" => Some(SpeakerColor::Neutral),
            _ => None,
        }
    }
}

/// `npc_text_colors.json`: which `SpeakerColor` each `OBJ_EVENT_GFX_*` sprite
/// speaks in, straight out of `sTextColorTable` (`dynamic_placeholder_text_util.c`).
fn npc_text_colors() -> &'static std::collections::HashMap<String, SpeakerColor> {
    static TABLE: std::sync::OnceLock<std::collections::HashMap<String, SpeakerColor>> =
        std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: std::collections::HashMap<String, String> = serde_json::from_str(include_str!(
            "../../../assets/npc_text_colors.json"
        ))
        .expect("npc_text_colors.json parses");
        raw.into_iter()
            .map(|(name, color)| {
                let color = match color.as_str() {
                    "MALE" => SpeakerColor::Male,
                    "FEMALE" => SpeakerColor::Female,
                    _ => SpeakerColor::Neutral,
                };
                (name, color)
            })
            .collect()
    })
}

/// The colour an NPC's sprite speaks in (`OBJ_EVENT_GFX_LASS` -> female ->
/// TEXT_COLOR_RED). A sprite the table does not carry is neutral, exactly as
/// `GetColorFromTextColorTable`'s out-of-range branch (`:133-134`) is.
pub fn npc_text_color(graphics_id: &str) -> SpeakerColor {
    npc_text_colors()
        .get(graphics_id)
        .copied()
        .unwrap_or(SpeakerColor::Neutral)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sprite table is the ROM's own: the pairs decode to their two
    /// genders, and a sprite it does not carry is neutral.
    #[test]
    fn sprites_speak_in_their_own_colour() {
        assert_eq!(npc_text_color("youngster"), SpeakerColor::Male);
        assert_eq!(npc_text_color("lass"), SpeakerColor::Female);
        assert_eq!(npc_text_color("woman_1"), SpeakerColor::Female);
        assert_eq!(npc_text_color("little_boy"), SpeakerColor::Male);
        assert_eq!(
            npc_text_color("little_girl"),
            SpeakerColor::Female,
            "the odd twin of the pair the C table stores"
        );
        assert_eq!(npc_text_color("not_a_sprite"), SpeakerColor::Neutral);
        assert_eq!(SpeakerColor::Neutral.color(), color::DARK_GRAY);
        assert_eq!(SpeakerColor::Male.color(), color::BLUE);
        assert_eq!(SpeakerColor::Female.color(), color::RED);
        assert!(npc_text_colors().len() > 100, "the whole table came over");
    }

    /// M859: `textcolor`'s own ids (include/constants/vars.h:336-343) as the
    /// corpus spells them, with `DEFAULT` (and anything unknown) meaning "no
    /// explicit colour".
    #[test]
    fn a_script_names_the_colour_it_wants() {
        assert_eq!(
            SpeakerColor::from_script_name("NPC_TEXT_COLOR_MALE"),
            Some(SpeakerColor::Male)
        );
        assert_eq!(
            SpeakerColor::from_script_name("NPC_TEXT_COLOR_FEMALE"),
            Some(SpeakerColor::Female)
        );
        assert_eq!(
            SpeakerColor::from_script_name("NPC_TEXT_COLOR_MON"),
            Some(SpeakerColor::Neutral),
            "MON prints the same dark grey"
        );
        assert_eq!(
            SpeakerColor::from_script_name("NPC_TEXT_COLOR_NEUTRAL"),
            Some(SpeakerColor::Neutral)
        );
        assert_eq!(SpeakerColor::from_script_name("NPC_TEXT_COLOR_DEFAULT"), None);
        assert_eq!(SpeakerColor::from_script_name("nonsense"), None);
    }

    /// The palette is the dialog window's own (`stdpal_0.pal`), drawn with the
    /// hardware's 5-bit expansion (`v5 << 3 | v5 >> 2`) rather than the PNG's
    /// own `*255/31` byte: the two disagree by one on a few entries (5-bit 12
    /// is 99 here, 98 in the file), and the port's draw path owns the
    /// expansion everywhere (docs/regression-m605's `WINDOW_PALETTE`
    /// convention).
    #[test]
    fn the_window_palette_matches_the_roms() {
        assert_eq!(text_color_rgb(color::WHITE), [255, 255, 255]);
        // 5 bits of 12 expand the way the hardware does (`v5 << 3 | v5 >> 2`)
        // — 99, not the PNG's own `*255/31` byte (98). Every other entry of
        // this test agrees either way; this one is the boundary case.
        assert_eq!(text_color_rgb(color::DARK_GRAY), [99, 99, 99]);
        assert_eq!(text_color_rgb(color::LIGHT_GRAY), [214, 214, 206]);
        assert_eq!(text_color_rgb(color::RED), [231, 8, 8]);
        assert_eq!(text_color_rgb(color::BLUE), [49, 82, 206]);
        assert_eq!(text_color_rgb(color::GREEN), [33, 156, 8]);
        // The dynamic colours are the last six.
        assert_eq!(text_color_rgb(0xF), [74, 115, 165]);
    }
}
