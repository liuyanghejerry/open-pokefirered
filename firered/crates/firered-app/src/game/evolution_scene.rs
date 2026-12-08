use super::*;

/// An overworld NPC spawned from an object event. `home` keeps the spawn tile.
/// The evolution cutscene (decomp `Task_EvolutionScene`,
/// src/evolution_scene.c:634-1049): the port runs the ROM's own `EVOSTATE_*`
/// chain, with an optional pre-text page for legacy callers. Native Rare
/// Candy shows its level/stat pages in Party and enters at `EVO_FADE_IN`.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum EvolutionLearnStage { Intro1, Intro2, DeleteText, DeleteChoice, SummaryFadeOut, SummaryLoad, SummaryFadeInStart, SummaryFadeIn, Summary, SummaryExitStart, SummaryExitFade, SummaryReturnLoad, SummaryReturnFade, HmWarning, RetrySummary, StopText, StopChoice, Skipped, Poof, Forgot, And, Learned, Next, TryNext, StartLearned }

pub struct EvolutionScene {
    /// Party index of the evolving mon.
    pub idx: usize,
    pub from: String,
    pub to: String,
    /// wForceEvolution: stone evolutions cannot be cancelled.
    pub force: bool,
    /// Bag item consumed when the cutscene confirms.
    pub consume_item: Option<String>,
    /// Optional message shown before "What? ... is evolving!".
    pub pre_text: Option<String>,
    /// The state ([`EVO_PRE_TEXT`] … [`EVO_END`]).
    pub phase: u8,
    pub t: u32,
    /// The page's own line ("Congratulations! Your {nick}\nevolved into
    /// {species}!", battle_message.c:1275's `gText_CongratsPkmnEvolved` with
    /// the nickname `gStringVar1` and the new species `gStringVar2`), set when
    /// the species swap happens and empty before it.
    pub congrats: String,
    /// `gPaletteFade`'s walk for this state, with
    /// `gPaletteFade_selectedPalettes`'s mask (which palettes it covers — the
    /// scene runs several: all of them for the open and the close, only the
    /// terrain's three for the mid-scene dip, only the two mon palettes for
    /// the white).
    pub(super) fade: Option<(crate::fade::PaletteFade, u32)>,
    /// The animation's own tasks (moving background, sparkles, silhouette
    /// cycle) — `crates/firered-app/src/evolution.rs`.
    pub(super) anim: crate::evolution::Anim,
    /// The box's printed line and the printer's own clock (`typed` counts the
    /// frames since the message landed).
    pub(super) text: String,
    pub(super) typed: u32,
    /// The glyphs on screen. The congrats line is the **battle box's** printer
    /// (`BattlePutTextOnWindow(gStringVar4, B_WIN_MSG)`, src/evolution_scene.c:
    /// 776), so it keeps the shared beat's two rules *and* the window's own
    /// one-frame lag: the message's window fill lands on its own frame, the
    /// first glyph a frame later (the tilemap reaches VRAM in the next VBlank
    /// — the same lag the field box and the intro measure), a glyph every
    /// `CONGRATS_FRAMES_PER_CHAR` frames, and `per - 1` extra frames at the
    /// `\n` (docs/regression-m907 §1: the ROM's first line's last glyph sits
    /// on 23538, the second line's first on 23545 — seven frames on).
    pub(super) revealed: usize,
    /// The frames the beat has counted towards the next glyph.
    pub(super) type_acc: u32,
    /// The frames the `\n` still owes (the shared `line_break_frames`).
    pub(super) break_wait: u32,
    pub(super) learn_stage:EvolutionLearnStage,
    pub(super) learn_cursor:usize,
    pub(super) learn_pause:u8,
    pub(super) learn_forgot:String,
    pub(super) learn_control:usize,
    pub(super) learn_wait:u8,
    pub(super) learn_music_restored:bool,
    pub(super) cancelled:bool,
    pub(super) dex_locked:bool,
    pub(super) summary_setup:u8,
    pub(super) summary_substep:u8,
    pub(super) summary_answer:Option<(usize,Option<usize>)>,
}

// ── the ROM's `EVOSTATE_*` chain (src/evolution_scene.c:588-612) ──────
/// The port's own leading page (the Rare Candy's "grew to LV. N!", which the
/// ROM prints in the party menu instead).
pub const EVO_PRE_TEXT: u8 = 0;
/// `EVOSTATE_FADE_IN`: the battle screen fades up over 16 frames.
pub const EVO_FADE_IN: u8 = 1;
/// `EVOSTATE_INTRO_MSG`: "What? {mon} is evolving!" is printed.
pub const EVO_INTRO_MSG: u8 = 2;
/// `EVOSTATE_INTRO_MON_ANIM`: the old form's cry.
pub const EVO_INTRO_MON_ANIM: u8 = 3;
/// `EVOSTATE_INTRO_SOUND`: `MUS_EVOLUTION_INTRO`.
pub const EVO_INTRO_SOUND: u8 = 4;
/// `EVOSTATE_START_MUSIC`: `MUS_EVOLUTION` + the dip to black.
pub const EVO_START_MUSIC: u8 = 5;
/// `EVOSTATE_START_BG_AND_SPARKLE_SPIRAL`.
pub const EVO_BG_AND_SPIRAL: u8 = 6;
/// `EVOSTATE_SPARKLE_ARC`.
pub const EVO_SPARKLE_ARC: u8 = 7;
/// `EVOSTATE_CYCLE_MON_SPRITE`.
pub const EVO_CYCLE_MON: u8 = 8;
/// `EVOSTATE_WAIT_CYCLE_MON_SPRITE`: the B-cancel window.
pub const EVO_WAIT_CYCLE_MON: u8 = 9;
/// `EVOSTATE_SPARKLE_CIRCLE`.
pub const EVO_SPARKLE_CIRCLE: u8 = 10;
/// `EVOSTATE_SPARKLE_SPRAY`: the sparkle spray and the white flash.
pub const EVO_SPARKLE_SPRAY: u8 = 11;
/// `EVOSTATE_EVO_SOUND`: `SE_EXP`.
pub const EVO_EVO_SOUND: u8 = 12;
/// `EVOSTATE_RESTORE_SCREEN`: the terrain comes back and fades up.
pub const EVO_RESTORE_SCREEN: u8 = 13;
/// `EVOSTATE_EVO_MON_ANIM`: the new form's cry.
pub const EVO_EVO_MON_ANIM: u8 = 14;
/// `EVOSTATE_SET_MON_EVOLVED`: the species swap and the Congratulations page.
pub const EVO_SET_MON_EVOLVED: u8 = 15;
/// `EVOSTATE_END`: the fade to black that hands the field back.
pub const EVO_END: u8 = 16;
/// New-form move learning still belongs to the evolution callback.
pub const EVO_LEARN_MOVES: u8 = 17;
pub const EVO_CANCEL: u8 = 18;
pub const EVO_CANCEL_MON_ANIM: u8 = 19;
pub const EVO_CANCEL_MSG: u8 = 20;
pub const EVO_CANCEL_TEXT: u8 = 21;

/// The palettes every fade's mask names (`PALETTES_ALL`).
pub const PALETTES_ALL: u32 = 0xFFFF_FFFF;
/// `0x1C`: the terrain's own three banks (BG palettes 2, 3, 4).
pub const PALETTES_TERRAIN: u32 = 0x1C;
/// `3 << 17`: the two mon sprites' OBJ palettes (1 and 2).
pub const PALETTES_MON_OBJ: u32 = 3 << 17;
/// `0xFFF90F1C`: the white flash covers the terrain, the moving background's
/// palette and every OBJ palette except the two the mons are on.
pub const PALETTES_FLASH_OUT: u32 = 0xFFF9_0F1C;
/// `0xFFFF0F1C`: …and its way back.
pub const PALETTES_FLASH_IN: u32 = 0xFFFF_0F1C;

/// `IsCryFinished()` / `IsSEPlaying()` hold *past* the cue's own sample
/// length: the m4a player keeps its track bit set while the last note's
/// release rings out, so the ROM's gates are a little longer than
/// `seconds × 60`.  Measured against the ROM's own frames (M878,
/// docs/regression-m878): the evolution scene's post-evolution cry runs 43
/// frames where the asset's length is 42, and `MUS_EVOLUTION_INTRO`'s SE
/// holds 12 frames past its 60-frame song.  Only this scene's gates use them
/// — the battle animations' `IsSEPlaying` (M876) is calibrated separately.
pub(super) const EVO_CRY_RELEASE: u32 = 1;
pub(super) const EVO_SE_RELEASE: u32 = 12;

/// The scene's own SEs (their ids in the ROM's `gSongTable`, which
/// `assets/sfx/index.json` carries): `PlaySE(SE_M_MEGA_KICK)` opens the
/// spiral (evolution_graphics.c:275), `SE_M_BUBBLE_BEAM2` the arc (:316),
/// `SE_M_PETAL_DANCE` the spray (:403).
pub(super) const SE_M_MEGA_KICK: u16 = 133;
pub(super) const SE_M_BUBBLE_BEAM2: u16 = 176;
pub(super) const SE_M_PETAL_DANCE: u16 = 195;

impl EvolutionScene {
    /// A scene opening on its pre-text page.
    pub fn new(
        idx: usize,
        from: String,
        to: String,
        force: bool,
        consume_item: Option<String>,
        pre_text: Option<String>,
    ) -> Self {
        Self {
            idx,
            from,
            to,
            force,
            consume_item,
            pre_text,
            phase: EVO_PRE_TEXT,
            t: 0,
            congrats: String::new(),
            fade: None,
            anim: crate::evolution::Anim::new(),
            text: String::new(),
            typed: 0,
            revealed: 0,
            type_acc: 0,
            break_wait: 0,
            learn_stage:EvolutionLearnStage::Intro1,
            learn_cursor:0,
            learn_pause:0,
            learn_forgot:String::new(),
            learn_control:0,
            learn_wait:0,
            learn_music_restored:false,
            cancelled:false,
            dex_locked:false,
            summary_setup:0,summary_substep:0,summary_answer:None,
        }
    }

    /// `BeginNormalPaletteFade(selectedPalettes, delay, y, target, color)`:
    /// the walk the state opens. `obj_first` is the global toggle's standing
    /// phase, pinned per fade from the ROM's own frames (M864).
    pub(super) fn begin_fade(
        &mut self,
        delay: i32,
        y: u8,
        target: u8,
        color: crate::fade::FadeColor,
        palettes: u32,
        obj_first: bool,
    ) {
        self.fade = Some((
            crate::fade::PaletteFade::begin(delay, y, target, color, obj_first),
            palettes,
        ));
    }

    /// One `UpdatePaletteFade` call.
    pub(super) fn tick_fade(&mut self) {
        if let Some((fade, _)) = self.fade.as_mut() {
            fade.tick();
        }
    }

    /// `!gPaletteFade.active`.
    pub(super) fn fade_done(&self) -> bool {
        self.fade.as_ref().map(|(f, _)| !f.active()).unwrap_or(true)
    }

    /// The coefficient a BG palette carries right now (`BlendPalette` runs
    /// only over the palettes `gPaletteFade_selectedPalettes` names).
    pub(super) fn bg_coeff(&self, palette: u8) -> u8 {
        match self.fade.as_ref() {
            Some((f, mask)) if mask & (1 << palette) != 0 => f.bg_coeff(),
            _ => 0,
        }
    }

    /// The same for an OBJ palette.
    pub(super) fn obj_coeff(&self, palette: u8) -> u8 {
        match self.fade.as_ref() {
            Some((f, mask)) if mask & (1 << (16 + palette)) != 0 => f.obj_coeff(),
            _ => 0,
        }
    }

    /// The colour the fade leaves a palette entry at.
    pub(super) fn fade_colour(&self, c: Rgba, palette: u8, obj: bool) -> Rgba {
        let (coeff, color) = match self.fade.as_ref() {
            Some((f, _)) => (if obj { self.obj_coeff(palette) } else { self.bg_coeff(palette) }, f.color()),
            None => (0, crate::fade::FadeColor::Black),
        };
        crate::fade::blend_rgb(c, color, coeff)
    }

    /// How many glyphs the box has revealed (see the field's own comment).
    pub(super) fn revealed(&self) -> usize {
        self.revealed
    }

    /// The printed line, cut where the printer has reached.
    pub(super) fn shown_text(&self) -> String {
        let mut left = self.revealed();
        let mut out = String::new();
        for (i, line) in self.text.split('\n').enumerate() {
            if i > 0 {
                if left == 0 {
                    break;
                }
                out.push('\n');
            }
            let take = left.min(line.chars().count());
            out.extend(line.chars().take(take));
            left = left.saturating_sub(line.chars().count());
        }
        out
    }

    /// Whether the printer is parked on its waiting cursor: `\p` is the
    /// congrats line's last control code (battle_message.c:1275), and the page
    /// waits for A from there.
    pub fn congrats_waiting(&self) -> bool {
        if self.phase != EVO_SET_MON_EVOLVED || self.text.is_empty() {
            return false;
        }
        // The printer caps `typed` at the line's own length, so the wait is
        // "the line is out" plus the printer's own delay, counted on the
        // state's clock (the arrow's bob rides the same clock). The line's
        // own length is the beat's: the first glyph a frame after the message
        // landed, the rest `per` frames apart, the `\n`'s `per - 1` on top
        // (docs/regression-m907).
        let typed = self.total_frames();
        self.typed >= typed && self.t >= typed + 8
    }

    /// The frames the message takes: the first glyph a frame after the window
    /// fill, `per` frames a glyph after that, and `per - 1` extra at each
    /// `\n` — the shared printer beat the battle box runs
    /// (`BattlePutTextOnWindow`, docs/regression-m907 §1).
    pub(super) fn total_frames(&self) -> u32 {
        let per = CONGRATS_FRAMES_PER_CHAR;
        let chars = self.text.chars().count().max(1) as u32;
        let breaks = self.text.split('\n').count().saturating_sub(1) as u32;
        1 + (chars - 1) * per + breaks * (per - 1)
    }

    /// How many glyphs the closing page has revealed: the printer runs one
    /// glyph every [`CONGRATS_FRAMES_PER_CHAR`] frames.
    pub fn congrats_revealed(&self) -> usize {
        self.revealed()
    }

    /// The page's printed line, cut where the printer has reached.
    pub fn congrats_shown(&self) -> String {
        self.shown_text()
    }

    /// The box's own line for the state: the intro page prints
    /// `gText_PkmnIsEvolving` ("What?\n{STR_VAR_1} is evolving!"), the closing
    /// page `gText_CongratsPkmnEvolved`.
    pub(super) fn page_text(&self) -> String {
        self.text.clone()
    }
}

/// One egg-shell shard in flight (decomp `SpriteCB_EggShard`): the sprite's
/// s16 `data[1..3]` hold the Q8.8 velocities (`data[3]` the per-frame
/// gravity), `data[4..5]` accumulate the offsets the shard is drawn at.
#[derive(Clone, Debug)]
pub struct EggShard {
    pub(super) slot: u8,
    pub(super) vx: i32,
    pub(super) vy: i32,
    pub(super) gravity: i32,
    pub(super) px: i32,
    pub(super) py: i32,
    /// `StartSpriteAnim`'s tile index (`Random() % 4`).
    pub(super) anim: usize,
}

/// `sEggShardVelocities` (daycare.c:329): 19 Q8.8 (x, y) rows handed out in
/// order by `CreateRandomEggShardSprite`. The scene spawns exactly 19 — one
/// at the first crack, two at the second, four on each of the flash's four
/// frames — so the table never wraps.
pub(super) const EGG_SHARD_VELOCITIES: [(i32, i32); 19] = [
    (-384, -960),
    (-1280, -768),
    (896, -768),
    (-1024, -960),
    (512, -384),
    (-128, -1728),
    (1280, -576),
    (-384, -960),
    (1152, -384),
    (-256, -1728),
    (1024, -576),
    (-896, -960),
    (256, -384),
    (-900, -1728),
    (1152, -576),
    (-128, -1920),
    (256, -1152),
    (-640, -576),
    (640, -1920),
];

/// The egg sprite's own callback chain (`SpriteCB_Egg_0..5`): each callback
/// is a small counter driving the shake, the crack, the shatter and the
/// hand-over to the reveal.
#[derive(Clone, Debug)]
pub struct EggSprite {
    /// Which `SpriteCB_Egg_N` runs; 6 is the dummy callback that ends it.
    pub(super) cb: u8,
    /// `data[0]`: the callback's own frame counter.
    pub(super) data0: u8,
    /// `data[1]`: the shake phase fed to `Sin` (stepped 20 a frame).
    pub(super) data1: u8,
    /// `data[2]`: the settle counter `Egg_1`/`Egg_2` wait out first.
    pub(super) data2: u8,
    /// `x2`: this frame's jitter.
    pub(super) x2: i32,
    /// The frame `StartSpriteAnim` selected (the four 16-tile eggs).
    pub(super) anim: u8,
}

/// The egg-hatch cutscene (decomp `CB2_EggHatch_0`/`CB2_EggHatch_1`): the
/// egg shakes itself apart over the shrouded trade-cable backdrop, the
/// white flash scatters its shell, and the hatched mon fades in above the
/// message box.
pub struct EggHatchScene {
    pub(super) flow: super::egg_hatch_flow::Flow,
    /// Party index of the egg that hatched.
    pub idx: usize,
    /// The hatched species (the message's `{STR_VAR_1}`).
    pub species: String,
    /// The original CB2_EggHatch_1 state, 0..12.
    pub phase: u8,
    /// CB2_PalCounter, incremented only in state 2.
    pub t: u32,
    pub(super) palette: Option<crate::fade::PaletteFade>,
    pub(super) video: EggHatchVideo,
    pub(super) bgm_counter: Option<u8>,
    pub(super) message: Option<crate::mail_message::MailMessage>,
    pub(super) egg_visible: bool,
    pub egg: EggSprite,
    pub shards: Vec<EggShard>,
    /// `sEggHatchData->eggShardVelocityID`.
    pub shard_vel: usize,
    /// The mon's sprite is shown (set when the flash completes).
    pub mon_visible: bool,
    /// Frames since the mon's reveal — `Egg_5`'s own `data[0]` ends with
    /// the egg's callback chain, while the mon's emerge affine anim and its
    /// ten-pixel rise keep running.
    pub mon_t: u32,
    /// The YES/NO row's cursor (0 = YES, 1 = NO).
    pub choice_cursor: usize,
    /// State 10's DoNamingScreen owns its loader, empty keyboard, fade and
    /// return callback; the party is committed only by EggHatchSetMonNickname.
    pub(super) naming: Option<Box<crate::naming_screen::NamingScreen>>,
    /// `gMonFrontPicCoords[species].y_offset`, loaded at the `Egg_2`
    /// hand-over.
    pub mon_y2: i32,
    pub(super) mon_y: i32,
}

/// OAM/palette projection published at VBlank; drawing never runs callbacks.
pub(super) struct EggHatchVideo {
    pub ready: bool,
    pub egg: Option<EggSprite>,
    pub shards: Vec<EggShard>,
    /// Persistent gSpriteOrder, including free slots, for equal-Y ties after
    /// CreateSprite reuses a destroyed shard's slot.
    pub shard_order: [u8; 64],
    pub mon: Option<(i32, i32)>,
    pub choice: Option<usize>,
    pub palette: (u8, u8, crate::fade::FadeColor),
}
impl Default for EggHatchVideo {
    fn default() -> Self {
        Self { ready: false, egg: None, shards: Vec::new(),
            shard_order: std::array::from_fn(|i| i as u8), mon: None,
            choice: None, palette: (16, 16, crate::fade::FadeColor::Black) }
    }
}

/// The profile template's own shape (`sEasyChatScreenTemplates`'s
/// `EASY_CHAT_TYPE_PROFILE` row, src/easy_chat_2.c:310-320): two columns by two
/// rows — the same numbers `EC_WORDS_COUNT` (`numColumns * numRows`, :429) and
/// the trainer card's `TRAINER_CARD_PROFILE_LENGTH` agree on.
pub(super) const PROFILE_COLUMNS: usize = 2;
pub(super) const PROFILE_ROWS: usize = 2;

/// `ConvertEasyChatWordsToString` (src/easy_chat.c:188): one row per line, a
/// space after each word of a row except the last, and an undefined word
/// contributes neither text nor a space. The profile's four words therefore
/// read back as `"W1 W2\nW3 W4"`.
pub(super) fn easy_chat_message(words: &[String], columns: usize, rows: usize) -> String {
    let mut out = String::new();
    for row in 0..rows {
        for col in 0..columns {
            let Some(word) = words.get(row * columns + col) else {
                continue;
            };
            out.push_str(word);
            if !word.is_empty() && col + 1 < columns {
                out.push(' ');
            }
        }
        if row + 1 < rows {
            out.push('\n');
        }
    }
    out
}

/// `CompareProfileResponseWithPassphrase` (src/easy_chat_2.c:288-295): the
/// screen's closing words against the Mystery Event passphrase
/// (`sECPhrase_MysteryEventIsExciting`) — the woman's script takes
/// `EventScript_GaveSpecialProfile` when they are the same.
pub(super) fn profile_matches_passphrase(words: &[u16;9]) -> bool {
    // Native EC_WORD_MYSTERY/EVENT/IS/EXCITING from the original constants.
    // Unresolved legacy spellings remain FFFF; they do not invent identity.
    words[..4] == [0x143a,0x1817,0x100b,0x200f]
}

/// The item's id in the ROM's own table — the port's item list *is* the ROM's
/// order (NONE 0, MASTER_BALL 1, …), so a name's index is its item id. The std
/// item scripts hand `VAR_0x8000` to `additem`/`checkitemspace`/
/// `bufferitemnameplural`, all of which read it through `VarGet` (M745).
pub(super) fn item_id_of(items: &firered_data::ItemDb, name: &str) -> u16 {
    items
        .iter()
        .position(|d| d.name == name)
        .unwrap_or(0) as u16
}

/// The berry range's item ids (`FIRST_BERRY_INDEX` / `LAST_BERRY_INDEX`,
/// include/constants/items.h:181-182 — the port's item table is the ROM's own
/// order, so a name's index *is* its item id).
pub(super) use firered_data::items::{BERRY_FIRST_ITEM_ID, BERRY_LAST_ITEM_ID};

/// `ScrCmd_bufferitemnameplural` (src/scrcmd.c:1637-1658): the item's name,
/// with an "S" after a POKé BALL stack of two or more and the last letter of a
/// berry's name swapped for "IES" — no count is printed. Everything else keeps
/// its name whatever the count.
pub(super) fn item_name_plural(db: &firered_data::ItemDb, name: &str, qty: u16) -> String {
    let display = db.display_name(name);
    if qty < 2 {
        return display;
    }
    if name == "POKE_BALL" {
        return format!("{display}S");
    }
    let is_berry = db
        .iter()
        .position(|d| d.name == name)
        .is_some_and(|id| (BERRY_FIRST_ITEM_ID..=BERRY_LAST_ITEM_ID).contains(&id));
    if is_berry {
        let mut stem = display;
        stem.pop();
        return format!("{stem}IES");
    }
    display
}

/// Cut a window line where the window's own width runs out: the ROM's
/// `CopyGlyphToWindow` clips each glyph at `window.width * 8` pixels (the
/// pen keeps advancing, so nothing past the edge is drawn — the nickname
/// prompt's first line is longer than the hatch window's 26 tiles and shows
/// up cut exactly here).
pub(super) fn clip_to_window_line(text: &str, width_px: i32) -> &str {
    let mut pen = 0i32;
    for (i, ch) in text.char_indices() {
        let Some(code) = LatinFont::code_char(ch) else {
            continue;
        };
        pen += LatinFont::width(code) as i32 + 1;
        if pen > width_px {
            return &text[..i];
        }
    }
    text
}

/// One 4bpp pixel of a sheet that is `sheet_w` pixels wide, the leftmost
/// pixel in the high nibble (gbagfx's order).
pub(super) fn sheet_pixel(sheet: &[u8], sheet_w: usize, x: usize, y: usize) -> u8 {
    let byte = sheet[y * (sheet_w / 2) + x / 2];
    if x % 2 == 0 { byte >> 4 } else { byte & 0xF }
}

/// The `std` window frame every `DrawStdFrameWithCustomTileAndPalette` /
/// `DrawTextBorderOuter` box uses (`LoadStdWindowTiles` over
/// `gStdTextWindow_Gfx`, `std.png` as nine tiles — src/menu.c:130): the eight
/// tiles around the window's own rect (tile 4, the one the layout skips, is
/// never used) and the white `FillWindowPixelBuffer` field inside it.
/// `(wx, wy, ww, wh)` is the window *content* rect; the palette is
/// `GetTextWindowPalette(3)` (stdpal_3), whose only four used indices are 0
/// transparent, 1 white, 11 the light ring (206,214,214) and 13 the dark one
/// (99,115,123). The map-name popup and the save stats window both draw
/// through this (docs/regression-m628).
pub(crate) fn draw_std_tiles_window(fb: &mut FrameBuffer, wx: i32, wy: i32, ww: i32, wh: i32) {
    let (sheet, palette) = firered_data::studio_window_art::standard();
    let mut put = |tile: usize, x0: i32, y0: i32| {
        for y in 0..8i32 {
            for x in 0..8i32 {
                let v = sheet_pixel(sheet, 24, (tile % 3) * 8 + x as usize, (tile / 3) * 8 + y as usize);
                if v == 0 {
                    continue;
                }
                let c = palette[v as usize];
                let (px, py) = (x0 + x, y0 + y);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(px as u32, py as u32, Rgba::rgb(c[0], c[1], c[2]));
                }
            }
        }
    };
    for i in 0..(ww / 8) {
        put(1, wx + i * 8, wy - 8);
        put(7, wx + i * 8, wy + wh);
    }
    for i in 0..(wh / 8) {
        put(3, wx - 8, wy + i * 8);
        put(5, wx + ww, wy + i * 8);
    }
    put(0, wx - 8, wy - 8);
    put(2, wx + ww, wy - 8);
    put(6, wx - 8, wy + wh);
    put(8, wx + ww, wy + wh);
    // `FillWindowPixelBuffer(windowId, PIXEL_FILL(1))`.
    for y in 0..wh {
        for x in 0..ww {
            let (px, py) = (wx + x, wy + y);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(255, 255, 255));
            }
        }
    }
}

/// The map-name popup's settled box: the std frame around (8, 0) 112x16 with
/// the name centred at pen y = 2 (`MapNamePopupPrintMapNameOnWindow`,
/// src/map_name_popup.c:186: `xpos = (112 - GetStringWidth(FONT_NORMAL, name,
/// -1)) / 2` — the sum of the glyph widths, no letter spacing).
pub(super) fn draw_map_name_banner(fb: &mut FrameBuffer, wx: i32, wy: i32, text: &str, window_width:i32, text_area:i32) {
    draw_std_tiles_window(fb, wx, wy, window_width, BANNER_WINDOW_H);
    let (ink, shadow) = (text_window_ink(), text_window_shadow());
    let width: i32 = firered_data::font::LatinFont::expand_codes(text)
        .iter()
        .map(|c| firered_data::font::LatinFont::width(*c) as i32)
        .sum();
    crate::battle::draw_text_shadow_ls(
        fb,
        wx + (text_area - width) / 2,
        wy + 2,
        text,
        ink,
        shadow,
        0,
    );
}

/// The field message box's frame — `WindowFunc_DrawDialogueFrame`
/// (src/new_menu_helpers.c:520) over `sStandardTextBox_WindowTemplates[0]`
/// (:34, the 26x4-tile window at tilemap (2,15)). `signpost` picks the two
/// variants the frame function has:
///
///   false  the ordinary dialogue box: `menu_message` tiles
///          (`LoadStdWindowFrameGfx`, :450) in `WINDOW_PALETTE`.
///   true   the plaque `LoadSignpostWindowFrameGfx` (:712) loads instead once
///          `IsMsgSignpost()` is set (the player pressed A facing a sign
///          metatile, src/field_control_avatar.c:509): `signpost` tiles in
///          `SIGNPOST_PALETTE`, *and* the two straight side tiles on the
///          window's last row with the tapered ones on the row above — the
///          frame's two branches differ only in those two rows.
///
/// Index 0 is the frame's transparent key: the map shows through (a window
/// frame is a *border*, the window's own buffer paints the inside).
///
/// Tile placement was matched pixel-for-pixel against the field oracle scenes:
/// two rounded 2x2-tile corners at either end of a full-width bar (tiles
/// 1/2/3, mirrored for the bottom row with V-flips at rows 0 and 19), the two
/// side columns (tiles 5/6/8/9 tapering, 10..13 straight) on the window's four
/// rows.
/// The field's standard message window (`sStandardTextBox_WindowTemplates[0]`
/// + `DrawDialogueFrame`).  `pub(crate)` since M927: the battle's own box
/// swaps to it when the ROM has erased the battle message window.
pub(crate) fn draw_field_message_frame(fb: &mut FrameBuffer, signpost: bool) {
    draw_field_message_frame_at(fb,signpost,112,None);
}
pub(super) fn draw_field_message_frame_at(fb:&mut FrameBuffer,signpost:bool,origin_y:i32,colors:Option<&[[u8;3];16]>) {
    draw_field_message_frame_rect_at(fb,signpost,0,14,30,6,origin_y,colors);
}
pub(crate) fn draw_field_message_frame_rect(fb:&mut FrameBuffer,signpost:bool,left:i32,top:i32,width:i32,height:i32) {
    draw_field_message_frame_rect_at(fb,signpost,left,top,width,height,112,None);
}
pub(super) fn draw_field_message_frame_rect_at(fb:&mut FrameBuffer,signpost:bool,left:i32,top:i32,width:i32,height:i32,origin_y:i32,colors:Option<&[[u8;3];16]>) {
    let (sheet, sheet_w, palette) = firered_data::studio_window_art::field(signpost);
    let palette=colors.unwrap_or(palette);
    let tiles_per_row = sheet_w / 8;
    let pal_u32: [u32; 16] = std::array::from_fn(|i| {
        if i == 0 {
            0
        } else {
            let c = palette[i];
            u32::from_le_bytes([c[0], c[1], c[2], 255])
        }
    });
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    let fast_fb = (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= fb_w * fb_h * 4;
    let y_bias = origin_y - 112;
    let mut put = |tile: usize, vflip: bool, col: i32, row: i32| {
        let dst_x0 = col * 8;
        let dst_y0 = row * 8 + y_bias;
        let sx0 = (tile % tiles_per_row) * 8;
        let sy_base = (tile / tiles_per_row) * 8;
        if fast_fb && dst_x0 >= 0 && dst_x0 + 8 <= fb_w as i32 && dst_y0 >= 0 && dst_y0 + 8 <= fb_h as i32 {
            let dst_u32 = fb.data.as_mut_ptr() as *mut u32;
            for y in 0..8usize {
                let sy = sy_base + if vflip { 7 - y } else { y };
                let row_ptr = unsafe { dst_u32.add((dst_y0 as usize + y) * fb_w + dst_x0 as usize) };
                let s_off = (sy * sheet_w + sx0) >> 1;
                for pair in 0..4usize {
                    let b = sheet[s_off + pair];
                    if b == 0 {
                        continue;
                    }
                    let v0 = (b >> 4) as usize;
                    let v1 = (b & 0xF) as usize;
                    if v0 != 0 {
                        unsafe { *row_ptr.add(pair * 2) = pal_u32[v0]; }
                    }
                    if v1 != 0 {
                        unsafe { *row_ptr.add(pair * 2 + 1) = pal_u32[v1]; }
                    }
                }
            }
            return;
        }
        for y in 0..8usize {
            for x in 0..8usize {
                let sx = sx0 + x;
                let sy = sy_base + if vflip { 7 - y } else { y };
                let v = sheet_pixel(sheet, sheet_w, sx, sy);
                if v == 0 {
                    continue;
                }
                let c = palette[v as usize];
                fb.set_pixel(
                    (dst_x0 + x as i32) as u32,
                    (dst_y0 + y as i32) as u32,
                    Rgba::rgb(c[0], c[1], c[2]),
                );
            }
        }
    };
    for x in left + 2..left + width - 2 {
        put(2, false, x, top);
        put(2, true, x, top + height - 1);
    }
    // The bar's four end pieces. Tiles 0/4 are blank in `menu_message`, but
    // the plaque's art has its corner taper in them.
    for (tile, col) in [(0usize, left), (1, left + 1), (3, left + width - 2), (4, left + width - 1)] {
        put(tile, false, col, top);
        put(tile, true, col, top + height - 1);
    }
    // The dialogue box draws the tapered tiles on the window's last row (its
    // own branch, :541-544); the plaque draws them one row higher (:566-573).
    // Both flip the tiles on the window's last two rows only.
    let taper_row = top + height - if signpost { 3 } else { 2 };
    for row in top + 1..top + height - 1 {
        let taper = row == top + 1 || row == taper_row;
        let (tile_a, tile_b, tile_c, tile_d) = if taper {
            (5, 6, 8, 9)
        } else {
            (10, 11, 12, 13)
        };
        let vflip = row >= top + height / 2;
        put(tile_a, vflip, left, row);
        put(tile_b, vflip, left + 1, row);
        put(tile_c, vflip, left + width - 2, row);
        put(tile_d, vflip, left + width - 1, row);
    }
}

/// The storage system's root menu (`Task_PCMainMenu`, M889) over the field:
/// the 17x10-tile window `sWindowTemplate_MainMenu` puts at tilemap (1, 1) —
/// px (8, 8), 136x80 — drawn in the player's own window frame
/// (`LoadStdWindowFrameGfx` → `DrawStdWindowFrame`; the default frame is the
/// blue-ringed one), its five rows and the message box under the cursor.
///
/// Row `i`'s text sits at pen (16, 10 + 16i): `PrintTextArray` (:454) prints
/// each action at `left = GetMenuCursorDimensionByFont(FONT_NORMAL)` = 8 and
/// `lineHeight * i + top = 16i + 2` *inside* the window, and the glyphs' own
/// three-pixel top padding lands their first ink on the ROM's frame at
/// (16, 13 + 16i) — the measured rows start at 13, 29, 45, 61 and 77.  The
/// cursor is the text glyph `gText_SelectorArrow2` ("▶"), which
/// `Menu_RedrawCursor` (:296) prints at (0, 2 + 16i) of the window: the same
/// 10-row triangle the item PC's list uses, at px (9, 12 + 16i).
///
/// The box below is the field's own message window — `DrawDialogueFrame(0,
/// FALSE)` over `sStandardTextBox_WindowTemplates[0]` — with the row's
/// description printed from pen (16, 121), its lines 15 px apart, exactly as
/// `draw_dialogue` prints an NPC's page.
pub(super) fn draw_pc_main_menu(fb: &mut FrameBuffer, cursor: usize) {
    crate::battle::draw_user_window(fb, 8, 8, 17 * 8, 10 * 8);
    let (ink, shadow) = (text_window_ink(), text_window_shadow());
    for (i, (label, _)) in PC_MAIN_MENU.iter().enumerate() {
        crate::battle::draw_text_shadow_ls(fb, 16, 10 + 16 * i as i32, label, ink, shadow, 0);
    }
    crate::battle::draw_list_cursor(fb, 9, 12 + 16 * cursor.min(PC_MAIN_MENU.len() - 1) as i32);
    draw_pc_field_box(
        fb,
        &PC_MAIN_MENU[cursor.min(PC_MAIN_MENU.len() - 1)].1,
    );
}

/// The field's own message window under the terminal's screens — window 0,
/// `sStandardTextBox_WindowTemplates[0]`, white inside, lines 15 px apart from
/// pen (16, 121).  Three things print into it: M889's per-row description,
/// M890's "Which PC should be accessed?", and M891's `msgbox` pages (the boot
/// line and the "Accessed…" ones), which is exactly how the ROM uses it —
/// `DrawDialogueFrame(0, TRUE)` + `AddTextPrinterParameterized2(…, 0, …)`
/// whose printer pen is (0, 1) of the window.
pub(super) fn draw_pc_field_box(fb: &mut FrameBuffer, text: &str) {
    draw_field_message_frame(fb, false);
    for y in 0..4 * 8i32 {
        for x in 0..26 * 8i32 {
            fb.set_pixel((16 + x) as u32, (120 + y) as u32, Rgba::rgb(255, 255, 255));
        }
    }
    let (ink, shadow) = (text_window_ink(), text_window_shadow());
    for (i, line) in text.split('\n').enumerate() {
        crate::battle::draw_text_shadow_ls(fb, 16, 121 + 15 * i as i32, line, ink, shadow, 0);
    }
}

/// The printer's waiting cursor (`TextPrinterDrawDownArrow`, src/text.c:471):
/// a 10x12 rect of `down_arrows.png` at source x = `sDownArrowYCoords[idx]`
/// (:35 — 0, 16, 32, 16). Each draw arms `CURSOR_DELAY` = 8,
/// then eight decrement callbacks precede the next draw: nine frames per step.
/// blitted at the printer's pen with index 0 transparent.
pub(super) fn draw_down_arrow(fb: &mut FrameBuffer, pen_x: i32, pen_y: i32, wait_frames: u32) {
    draw_down_arrow_palette(fb,pen_x,pen_y,wait_frames,&firered_data::text_codes::WINDOW_PALETTE);
}
pub(super) fn draw_down_arrow_palette(fb:&mut FrameBuffer,pen_x:i32,pen_y:i32,wait_frames:u32,palette:&[[u8;3];16]) {
    const SHEET: &[u8] = firered_data::text_window_gen::DOWN_ARROW_TILES;
    // `down_arrows.png` is 128 px across.
    const SHEET_W: usize = 128;
    let src_x = [0usize, 16, 32, 16][((wait_frames / 9) % 4) as usize];
    for dy in 0..12usize {
        for dx in 0..10usize {
            let v = sheet_pixel(SHEET, SHEET_W, src_x + dx, dy);
            if v == 0 {
                continue;
            }
            let c = palette[v as usize];
            fb.set_pixel(
                (pen_x + dx as i32) as u32,
                (pen_y + dy as i32) as u32,
                Rgba::rgb(c[0], c[1], c[2]),
            );
        }
    }
}

/// `TEXT_COLOR_DARK_GRAY` / `TEXT_COLOR_LIGHT_GRAY` — `stdpal_0` entries 2 and
/// 3, the dialogue box's ink and shadow in the values the GBA would hand back
/// (M605: the tables used the `.pal`'s JASC 8-bit approximations, one low).
pub(crate) fn text_window_ink() -> Rgba {
    let c = firered_data::text_codes::WINDOW_PALETTE[2];
    Rgba::rgb(c[0], c[1], c[2])
}

pub(crate) fn text_window_shadow() -> Rgba {
    let c = firered_data::text_codes::WINDOW_PALETTE[3];
    Rgba::rgb(c[0], c[1], c[2])
}

/// `SpriteCB_TextCursor` — the sprite's callback (src/text.c:1284-1311):
/// unlike the *tile* arrow, the cursor sprite never changes frames, it *bobs*.
/// `CreateTextCursorSprite` sets `sDelay = CURSOR_DELAY` = 8 (:11, :1321), and
/// the callback only *steps* `y2` once that countdown has run out — the counter
/// is refilled *when* it steps, so a step is the sprite's 9th callback and the
/// next one its 18th. The first step writes 0 (where `y2` already is), the
/// second lifts it to 1; from there `y2` runs 1, 2, 1, 0 on a 36-frame cycle.
///
/// `frames` 是**光标自己的钟**（`IntroScene::cursor_frames`）：创建那一帧起
/// 0，一帧一格 —— 与 `guide_frames`/`pika_frames` 是两台，后者推的是皮卡丘那
/// 三块精灵的 `SpriteAnim`（M900 的 notes §6.5、M604 量过）。
///
/// 真机逐帧读数（`docs/regression-m904/probes/cursor_clock.py`，直接读
/// `gSprites[]` 的 `data[0]`/`data[1]`/`y2`，不受淡入淡出遮挡）：菜单那条路上
/// 那颗光标是 case 7 建的（`CreateTextCursorSprite`，src/oak_speech.c:779）、
/// 第一次看得见的抬起（`y2` 0 → 1）落在它之后第 **17** 帧，与源码数的
/// 9 拍 + 8 拍一致；M853 量到的那一帧（label 1923 上 ink 抬到 149-154）就是它。
pub(super) fn text_cursor_y2(frames: u32) -> i32 {
    if frames < 17 {
        return 0;
    }
    [1, 2, 1, 0][(((frames - 17) / 9) % 4) as usize]
}

/// A sprite `CreateTextCursorSprite` makes (src/text.c:1313-1323): sheet 0 is
/// `sDoubleArrowTiles1` = graphics/fonts/down_arrow_3.4bpp (:53), a 16x16 cell
/// whose arrow fills rows 3-8, red over its dark-grey shadow, and the palette
/// `sSpritePalettes_TextCursor[0]` is `gStandardMenuPalette`
/// (src/new_menu_helpers.c:25) — the port's `WINDOW_PALETTE`, index 0
/// transparent. `(box_x, box_y)` is the cell's top-left: `CreateSprite` is
/// handed the centre (`x + 3, y + 4`) so the box is that less the 16x16 half —
/// (225,145) for the guide's `(0, 230, 149, 0, 0)`, (221,141) for the Pikachu
/// pages' `(0, 226, 145, 0, 0)` — and `y2` slides it down a pixel at a time.
///
/// `pika_fade`/`entry` are the fade coefficients the *sprite's* palette carries
/// this frame: the OBJ half of a palette fade runs a frame behind the BG half
/// (`gPaletteFade.objPaletteToggle`, src/palette.c:393-440), so the caller
/// hands over what the background was drawn with a frame ago. Both are applied
/// the way `IntroScene::draw` dims the whole screen, in the same order and in
/// 5-bit space (`<< 3 | >> 2` back out), so a pixel here is the pixel the
/// post-pass would leave if the sprite really had its own palette.
pub(super) fn draw_text_cursor(
    fb: &mut FrameBuffer,
    box_x: i32,
    box_y: i32,
    y2: i32,
    pika_fade: u8,
    target5: [i32; 3],
    entry: u8,
) {
    const SHEET: &[u8] = firered_data::text_window_gen::TEXT_CURSOR_TILES;
    // `down_arrow_3.png` is one 16x16 cell.
    const SHEET_W: usize = 16;
    let pal = firered_data::text_codes::WINDOW_PALETTE;
    let coeff = pika_fade;
    for dy in 0..16usize {
        for dx in 0..16usize {
            let v = sheet_pixel(SHEET, SHEET_W, dx, dy);
            if v == 0 {
                continue;
            }
            let c = pal[v as usize];
            let mut rgb = [0u8; 3];
            for i in 0..3 {
                // 两趟都在 5 位域里：先那趟 fade 往 `target5`（`BlendPalette` 的
                // 算式，`crate::fade::blend5` 同一条），再入场那趟往黑。
                let v5 = (c[i] as i32) >> 3;
                let n5 = v5 + (((target5[i] - v5) * coeff as i32) >> 4);
                let n5 = blend_entry(n5 as u16, 0, entry as i32);
                rgb[i] = ((n5 << 3) | (n5 >> 2)) as u8;
            }
            fb.set_pixel(
                (box_x + dx as i32) as u32,
                (box_y + y2 + dy as i32) as u32,
                Rgba::rgb(rgb[0], rgb[1], rgb[2]),
            );
        }
    }
}

/// One keypad icon cell from the sheet (`DrawKeypadIcon`): `(ox, oy)` is the
/// sheet's pixel origin, `(w, h)` the cell's size. `DrawKeypadIcon` blits the
/// sheet's raw 4bpp pixels into the window, so its values are indices of the
/// window's own palette (`GetTextWindowPalette`, `BG_PLTT_ID(15)`) — the same
/// `WINDOW_PALETTE` the text colours read: 0 transparent, 1 body (white),
/// 2 dark grey, 3 light grey and 4 the red the D-pad icons' arrow tips carry
/// (the OPTION bar's own frame shows all four, docs/regression-m636).
pub(crate) fn draw_keypad_icon(
    fb: &mut FrameBuffer,
    ox: usize,
    oy: usize,
    w: usize,
    h: usize,
    x: i32,
    y: i32,
) {
    let pal = firered_data::text_codes::WINDOW_PALETTE;
    for dy in 0..h {
        for dx in 0..w {
            let (sx, sy) = (ox + dx, oy + dy);
            let b = firered_data::font::KEYPAD_ICONS[sy * 64 + sx / 2];
            let v = if sx % 2 == 0 { b >> 4 } else { b & 0xF };
            if v == 0 {
                continue;
            }
            let c = pal[v as usize];
            let (px, py) = (x + dx as i32, y + dy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(c[0], c[1], c[2]));
            }
        }
    }
}

/// The `{TOKEN}` cells this bar string can name, as sheet pixel origins —
/// `sKeypadIcons`' tile offsets, in the sheet's own 16-tiles-a-row layout,
/// with the four blank rows on top of each icon skipped (the icons are 8x12
/// and their ink is in the lower eight).
pub(super) fn keypad_icon_cell(token: &str) -> Option<(usize, usize)> {
    match token {
        "A_BUTTON" => Some((0, 4)),          // tile 0x00
        "B_BUTTON" => Some((8, 4)),          // tile 0x01
        "DPAD_UPDOWN" => Some((0, 20)),      // tile 0x20
        "DPAD_LEFTRIGHT" => Some((8, 20)),   // tile 0x21
        "DPAD_ANY" => Some((16, 20)),        // tile 0x22 (CHAR_DPAD_NONE)
        _ => None,
    }
}

/// One `FONT_SMALL` control-bar string — `{DPAD_UPDOWN}`-style keypad tokens
/// plus plain text — laid out from `(x, y)` and returning its own width. The
/// ROM prints the whole string in one pass, `DrawKeypadIcon` returning the
/// icon's width as the token's advance (:1335), so the icons ride the same
/// chain as the letters; `y` is the *text* pen and the icons' 8 ink rows sit
/// four rows lower (the ROM's 12-row box is blank above them).
pub(crate) fn draw_small_icon_text(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
) -> i32 {
    use firered_data::SmallFont;
    let mut pen = x;
    let mut rest = s;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix('{') {
            if let Some(end) = tail.find('}') {
                if let Some((ox, oy)) = keypad_icon_cell(&tail[..end]) {
                    draw_keypad_icon(fb, ox, oy, 8, 8, pen, y + 4);
                    pen += 8;
                    rest = &tail[end + 1..];
                    continue;
                }
            }
        }
        let ch = rest.chars().next().unwrap();
        match SmallFont::code_char(ch) {
            Some(code) => {
                crate::battle::draw_glyph_small(fb, pen, y, code, ink, shadow);
                pen += SmallFont::width(code) as i32;
            }
            None => pen += 6,
        }
        rest = &rest[ch.len_utf8()..];
    }
    pen - x
}

/// The width [`draw_small_icon_text`] would lay out, for right-aligned bars
/// (`x = margin - GetStringWidth(FONT_SMALL, str, 0)` — the naming screen's
/// margin is `DISPLAY_WIDTH - 4`, the OPTION bar's 0xE4).
pub(crate) fn small_icon_text_width(s: &str) -> i32 {
    use firered_data::SmallFont;
    let mut pen = 0;
    let mut rest = s;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix('{') {
            if let Some(end) = tail.find('}') {
                if keypad_icon_cell(&tail[..end]).is_some() {
                    pen += 8;
                    rest = &tail[end + 1..];
                    continue;
                }
            }
        }
        let ch = rest.chars().next().unwrap();
        pen += match SmallFont::code_char(ch) {
            Some(code) => SmallFont::width(code) as i32,
            None => 6,
        };
        rest = &rest[ch.len_utf8()..];
    }
    pen
}

/// One 240x160 RGBA screen mixed into the framebuffer at `weight` sixteenths
/// (the ROM's own alpha blend between two BG layers, `BLDALPHA`).
pub(super) fn blend_screen(fb: &mut FrameBuffer, screen: &[u8], weight: u32) {
    for y in 0..SCREEN_H as usize {
        for x in 0..SCREEN_W as usize {
            let o = (y * SCREEN_W as usize + x) * 4;
            if screen[o + 3] == 0 {
                continue;
            }
            let Some(p) = fb.get_pixel(x as u32, y as u32) else { continue };
            let mix = |c: u8, a: u8| ((c as u32 * weight + a as u32 * (16 - weight)) / 16) as u8;
            fb.set_pixel(
                x as u32,
                y as u32,
                Rgba::new(
                    mix(screen[o], p.r),
                    mix(screen[o + 1], p.g),
                    mix(screen[o + 2], p.b),
                    p.a,
                ),
            );
        }
    }
}

/// One frame of an OBJ sheet. `tile_offset` is a command's `imageValue`, a
/// tile offset into the sheet; tiles sit in the sheet in row-major tile order
/// (`gbagfx`'s raster), so the frame's origin is `(tile_offset * 8) % sheet_w`
/// across and `(tile_offset * 8) / sheet_w * 8` down. `sheet_w` is the *sheet's*
/// own width, not the frame's: the eye sheet is 32 px across with its two 16x8
/// frames side by side (the body's 32x32 frames stack in a 32x64 sheet).
#[cfg(all(target_os = "none", target_arch = "arm"))]
#[inline(never)]
unsafe fn copy_opaque_screen_iwram(dst: *mut u32, src: *const u8, words: usize) {
    if (src as usize & 3) == 0 {
        let src_u32 = src as *const u32;
        let mut i = 0usize;
        while i + 4 <= words {
            unsafe {
                *dst.add(i) = *src_u32.add(i) | 0xFF00_0000;
                *dst.add(i + 1) = *src_u32.add(i + 1) | 0xFF00_0000;
                *dst.add(i + 2) = *src_u32.add(i + 2) | 0xFF00_0000;
                *dst.add(i + 3) = *src_u32.add(i + 3) | 0xFF00_0000;
            }
            i += 4;
        }
        while i < words {
            unsafe {
                *dst.add(i) = *src_u32.add(i) | 0xFF00_0000;
            }
            i += 1;
        }
    } else {
        let mut i = 0usize;
        while i < words {
            let p = unsafe { src.add(i * 4) };
            let w = unsafe {
                (*p as u32)
                    | ((*p.add(1) as u32) << 8)
                    | ((*p.add(2) as u32) << 16)
                    | 0xFF00_0000
            };
            unsafe {
                *dst.add(i) = w;
            }
            i += 1;
        }
    }
}

pub(super) fn blit_intro_sprite_frame(
    fb: &mut FrameBuffer,
    sheet: &[u8],
    sheet_w: i32,
    fw: i32,
    fh: i32,
    tile_offset: i16,
    x0: i32,
    y0: i32,
    mix: u8,
) {
    let off = (tile_offset.max(0) as i32) * 8;
    let (sx, sy) = (off % sheet_w, off / sheet_w * 8);
    let stride = sheet_w * 4;
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    let lut: [u8; 32] = if mix > 0 {
        std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, 0, mix))
    } else {
        [0; 32]
    };
    let aligned = (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= fb_h * fb_w * 4;
    for y in 0..fh {
        let py = y0 + y;
        if py < 0 || py as usize >= fb_h {
            continue;
        }
        let dst_row = py as usize * fb_w;
        if aligned {
            let dst_u32 = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(dst_row) };
            for x in 0..fw {
                let px = x0 + x;
                if px < 0 || px as usize >= fb_w {
                    continue;
                }
                let o = ((sy + y) * stride + (sx + x) * 4) as usize;
                if o + 3 >= sheet.len() || sheet[o + 3] == 0 {
                    continue;
                }
                let w = if mix == 0 {
                    u32::from_le_bytes([sheet[o], sheet[o + 1], sheet[o + 2], 255])
                } else {
                    u32::from_le_bytes([
                        lut[(sheet[o] >> 3) as usize],
                        lut[(sheet[o + 1] >> 3) as usize],
                        lut[(sheet[o + 2] >> 3) as usize],
                        255,
                    ])
                };
                unsafe {
                    *dst_u32.add(px as usize) = w;
                }
            }
        } else {
            for x in 0..fw {
                let px = x0 + x;
                if px < 0 || px as usize >= fb_w {
                    continue;
                }
                let o = ((sy + y) * stride + (sx + x) * 4) as usize;
                if o + 3 >= sheet.len() || sheet[o + 3] == 0 {
                    continue;
                }
                let (r, g, b) = if mix == 0 {
                    (sheet[o], sheet[o + 1], sheet[o + 2])
                } else {
                    (
                        lut[(sheet[o] >> 3) as usize],
                        lut[(sheet[o + 1] >> 3) as usize],
                        lut[(sheet[o + 2] >> 3) as usize],
                    )
                };
                let di = (dst_row + px as usize) * 4;
                fb.data[di] = r;
                fb.data[di + 1] = g;
                fb.data[di + 2] = b;
                fb.data[di + 3] = 255;
            }
        }
    }
}

/// One 240x160 RGBA screen (the intro's backdrops are pre-composed).
pub(super) fn blit_intro_packed_screen(fb: &mut FrameBuffer, screen: &firered_data::PackedRgba) {
    if fb.width == SCREEN_W as u32
        && fb.height == SCREEN_H as u32
        && screen.pixel_count() == (SCREEN_W as usize) * (SCREEN_H as usize)
        && screen.blit_opaque_screen_to_fb(&mut fb.data)
    {
        return;
    }
    blit_intro_screen(fb, screen);
}

/// Unpack a 240x160 intro backdrop with pre-faded 5-bit palette LUT in a single pass.
pub(super) fn blit_intro_packed_screen_faded(
    fb: &mut FrameBuffer,
    screen: &firered_data::PackedRgba,
    y: i32,
    color: crate::fade::FadeColor,
) {
    if y <= 0 {
        blit_intro_packed_screen(fb, screen);
        return;
    }
    let yc = y.min(16) as u32;
    if yc >= 16 && (color == crate::fade::FadeColor::Black || color == crate::fade::FadeColor::White)
    {
        let fill_c = if color == crate::fade::FadeColor::Black {
            Rgba::BLACK
        } else {
            Rgba::WHITE
        };
        let fill_w = u32::from_le_bytes([fill_c.r, fill_c.g, fill_c.b, 255]);
        let (pre, words, post) = unsafe { fb.data.align_to_mut::<u32>() };
        if pre.is_empty() && post.is_empty() {
            words.fill(fill_w);
        } else {
            fb.clear(fill_c);
        }
        return;
    }
    let lut: [u8; 32] = if color == crate::fade::FadeColor::Black {
        std::array::from_fn(|v5| {
            let v5 = v5 as u32;
            let n5 = v5 - (v5 * yc + 15) / 16;
            ((n5 << 3) | (n5 >> 2)) as u8
        })
    } else {
        std::array::from_fn(|v5| {
            let v5 = v5 as u32;
            let n5 = v5 + (((31 - v5) * yc) >> 4);
            ((n5 << 3) | (n5 >> 2)) as u8
        })
    };
    if fb.width == SCREEN_W as u32
        && fb.height == SCREEN_H as u32
        && screen.pixel_count() == (SCREEN_W as usize) * (SCREEN_H as usize)
        && screen.blit_opaque_screen_with_map(&mut fb.data, |r, g, b| {
            u32::from_le_bytes([
                lut[(r >> 3) as usize],
                lut[(g >> 3) as usize],
                lut[(b >> 3) as usize],
                255,
            ])
        })
    {
        return;
    }
    blit_intro_packed_screen(fb, screen);
    apply_fade(fb, y, color);
}

pub(super) fn blit_intro_screen(fb: &mut FrameBuffer, screen: &[u8]) {
    let total_words = (SCREEN_W as usize) * (SCREEN_H as usize);
    let total_bytes = total_words * 4;
    if fb.width == SCREEN_W as u32
        && fb.height == SCREEN_H as u32
        && fb.data.len() >= total_bytes
        && screen.len() >= total_bytes
    {
        let dst_ptr = fb.data.as_mut_ptr();
        if (dst_ptr as usize & 3) == 0 {
            #[cfg(all(target_os = "none", target_arch = "arm"))]
            unsafe {
                copy_opaque_screen_iwram(dst_ptr as *mut u32, screen.as_ptr(), total_words);
                return;
            }
            #[cfg(not(all(target_os = "none", target_arch = "arm")))]
            {
                let dst_u32 = unsafe { core::slice::from_raw_parts_mut(dst_ptr as *mut u32, total_words) };
                for (d, chunk) in dst_u32.iter_mut().zip(screen[..total_bytes].chunks_exact(4)) {
                    *d = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], 255]);
                }
                return;
            }
        }
    }
    for y in 0..SCREEN_H as usize {
        for x in 0..SCREEN_W as usize {
            let o = (y * SCREEN_W as usize + x) * 4;
            fb.set_pixel(
                x as u32,
                y as u32,
                Rgba::new(screen[o], screen[o + 1], screen[o + 2], 255),
            );
        }
    }
}

#[cfg(all(target_os = "none", target_arch = "arm"))]
#[instruction_set(arm::a32)]
#[link_section = ".iwram"]
#[optimize(size)]
#[inline(never)]
unsafe fn blit_rgba_fade_span_iwram(
    mut src: *const u8,
    mut dst: *mut u32,
    mut count: usize,
    lut_r: *const u8,
    lut_g: *const u8,
    lut_b: *const u8,
    solid_u32: u32,
    mode: u8,
) {
    if mode >= 2 {
        if (src as usize & 3) == 0 {
            let mut s32 = src as *const u32;
            while count > 0 {
                unsafe {
                    if (*s32 >> 24) != 0 {
                        *dst = solid_u32;
                    }
                    s32 = s32.add(1);
                    dst = dst.add(1);
                }
                count -= 1;
            }
        } else {
            while count > 0 {
                unsafe {
                    if *src.add(3) != 0 {
                        *dst = solid_u32;
                    }
                    src = src.add(4);
                    dst = dst.add(1);
                }
                count -= 1;
            }
        }
        return;
    }
    if (src as usize & 3) == 0 {
        let mut s32 = src as *const u32;
        while count > 0 {
            unsafe {
                let px = *s32;
                if (px >> 24) != 0 {
                    let r = *lut_r.add(((px >> 3) & 31) as usize) as u32;
                    let g = *lut_g.add(((px >> 11) & 31) as usize) as u32;
                    let b = *lut_b.add(((px >> 19) & 31) as usize) as u32;
                    *dst = r | (g << 8) | (b << 16) | 0xFF00_0000;
                }
                s32 = s32.add(1);
                dst = dst.add(1);
            }
            count -= 1;
        }
    } else {
        while count > 0 {
            unsafe {
                if *src.add(3) != 0 {
                    let r = *lut_r.add((*src >> 3) as usize) as u32;
                    let g = *lut_g.add((*src.add(1) >> 3) as usize) as u32;
                    let b = *lut_b.add((*src.add(2) >> 3) as usize) as u32;
                    *dst = r | (g << 8) | (b << 16) | 0xFF00_0000;
                }
                src = src.add(4);
                dst = dst.add(1);
            }
            count -= 1;
        }
    }
}

/// One RGBA sprite of `w`x`h` at `(x0, y0)`; alpha 0 is the sprite's own
/// transparent key (`OBJ`-style). `mix` is the palette fade's OBJ coefficient
/// when the sprite is drawn under one and `color` the blend it walks toward
/// (`BlendPalette`; the离场链's fades go to black, M910's white flash to white,
/// 0 = no mix either way).
pub(super) fn blit_intro_sprite(
    fb: &mut FrameBuffer,
    sprite: &[u8],
    w: i32,
    h: i32,
    x0: i32,
    y0: i32,
    mix: u8,
    color: crate::fade::FadeColor,
) {
    let fb_w = fb.width as i32;
    let fb_h = fb.height as i32;
    let y_min = 0.max(-y0);
    let y_max = h.min(fb_h - y0);
    let x_min = 0.max(-x0);
    let x_max = w.min(fb_w - x0);
    if y_min >= y_max || x_min >= x_max {
        return;
    }
    if mix == 0 && sprite.len() >= (h as usize) * (w as usize) * 4 {
        crate::battle::blit_rgba(fb, sprite, w, h, x0, y0);
        return;
    }
    let fb_wu = fb_w as usize;
    let aligned = (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= (fb_h as usize) * fb_wu * 4;
    let mode = if mix == 0 {
        0u8
    } else if mix >= 16 {
        2u8
    } else {
        1u8
    };
    let (lut_r, lut_g, lut_b, solid_u32) = if mix == 0 {
        ([0u8; 32], [0u8; 32], [0u8; 32], 0u32)
    } else {
        let t5 = color.target5();
        let lr: [u8; 32] = std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, t5[0], mix));
        let lg: [u8; 32] = std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, t5[1], mix));
        let lb: [u8; 32] = std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, t5[2], mix));
        let su = u32::from_le_bytes([lr[0], lg[0], lb[0], 255]);
        (lr, lg, lb, su)
    };
    #[cfg(all(target_os = "none", target_arch = "arm"))]
    if aligned && sprite.len() >= (h as usize) * (w as usize) * 4 {
        let span = (x_max - x_min) as usize;
        unsafe {
            let dst_base = fb.data.as_mut_ptr() as *mut u32;
            for y in y_min..y_max {
                let dst_off = (y0 + y) as usize * fb_wu + (x0 + x_min) as usize;
                let src_off = ((y * w) as usize + x_min as usize) * 4;
                blit_rgba_fade_span_iwram(
                    sprite.as_ptr().add(src_off),
                    dst_base.add(dst_off),
                    span,
                    lut_r.as_ptr(),
                    lut_g.as_ptr(),
                    lut_b.as_ptr(),
                    solid_u32,
                    mode,
                );
            }
        }
        return;
    }
    let src_aligned = (sprite.as_ptr() as usize & 3) == 0 && sprite.len() >= (h as usize) * (w as usize) * 4;
    for y in y_min..y_max {
        let dst_row = (y0 + y) as usize * fb_wu;
        let src_row = (y * w) as usize;
        if mix == 0 {
            if aligned && src_aligned {
                let dst_u32 = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(dst_row) };
                let src_u32 = unsafe { (sprite.as_ptr() as *const u32).add(src_row) };
                for x in x_min..x_max {
                    let px = unsafe { *src_u32.add(x as usize) };
                    if (px >> 24) != 0 {
                        unsafe {
                            *dst_u32.add((x0 + x) as usize) = px | 0xFF00_0000;
                        }
                    }
                }
            } else {
                for x in x_min..x_max {
                    let o = (src_row + x as usize) * 4;
                    if sprite[o + 3] != 0 {
                        let di = (dst_row + (x0 + x) as usize) * 4;
                        fb.data[di] = sprite[o];
                        fb.data[di + 1] = sprite[o + 1];
                        fb.data[di + 2] = sprite[o + 2];
                        fb.data[di + 3] = 255;
                    }
                }
            }
        } else if aligned && src_aligned {
            let dst_u32 = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(dst_row) };
            let src_u32 = unsafe { (sprite.as_ptr() as *const u32).add(src_row) };
            if mix >= 16 {
                for x in x_min..x_max {
                    let px = unsafe { *src_u32.add(x as usize) };
                    if (px >> 24) != 0 {
                        unsafe {
                            *dst_u32.add((x0 + x) as usize) = solid_u32;
                        }
                    }
                }
            } else {
                for x in x_min..x_max {
                    let px = unsafe { *src_u32.add(x as usize) };
                    if (px >> 24) == 0 {
                        continue;
                    }
                    unsafe {
                        *dst_u32.add((x0 + x) as usize) = u32::from_le_bytes([
                            lut_r[((px >> 3) & 31) as usize],
                            lut_g[((px >> 11) & 31) as usize],
                            lut_b[((px >> 19) & 31) as usize],
                            255,
                        ]);
                    }
                }
            }
        } else if aligned {
            let dst_u32 = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(dst_row) };
            for x in x_min..x_max {
                let o = (src_row + x as usize) * 4;
                if sprite[o + 3] == 0 {
                    continue;
                }
                unsafe {
                    *dst_u32.add((x0 + x) as usize) = u32::from_le_bytes([
                        lut_r[(sprite[o] >> 3) as usize],
                        lut_g[(sprite[o + 1] >> 3) as usize],
                        lut_b[(sprite[o + 2] >> 3) as usize],
                        255,
                    ]);
                }
            }
        } else {
            for x in x_min..x_max {
                let o = (src_row + x as usize) * 4;
                if sprite[o + 3] == 0 {
                    continue;
                }
                let di = (dst_row + (x0 + x) as usize) * 4;
                fb.data[di] = lut_r[(sprite[o] >> 3) as usize];
                fb.data[di + 1] = lut_g[(sprite[o + 1] >> 3) as usize];
                fb.data[di + 2] = lut_b[(sprite[o + 2] >> 3) as usize];
                fb.data[di + 3] = 255;
            }
        }
    }
}

/// 整屏那一遍淡（`palette.c` 的 `UpdateNormalPaletteFade` 把 BG 调色板那一半
/// 按 `gPaletteFade.y` 混一遍）：`color` 是那一趟的底色 —— 离场链那两趟往黑
/// （`apply_black_fade`）、M910 的 NidoranF 白闪往白（`apply_white_fade`）。
pub(super) fn apply_fade(fb: &mut FrameBuffer, y: i32, color: crate::fade::FadeColor) {
    if color == crate::fade::FadeColor::Black {
        apply_black_fade(fb, y);
    } else {
        apply_white_fade(fb, y);
    }
}

/// The 6x4-tile YES/NO window (`CreateYesNoMenu` over `sYesNo_WindowTemplate`,
/// new_menu_helpers.c:48/648): the frame-0 user window at (21, 9) = (168, 72)
/// with its 48x32 field, `gText_YesNo` on `maxLetterHeight + lineSpacing` =
/// 14-px rows at the pen `GetMenuCursorDimensionByFont(FONT_NORMAL, 0) + left`
/// = (8, 2), and the pick arrow — the printer's own `gText_SelectorArrow2` —
/// at the window's (0, 2), 14 px per row. Every number here is off the ROM's
/// own starter-confirm frame (docs/regression-m626).
pub(super) fn draw_yes_no_window(fb: &mut FrameBuffer, labels: &[&str], cursor: usize) {
    draw_yes_no_window_at(fb,labels,cursor,72);
}
pub(super) fn draw_yes_no_window_at(fb:&mut FrameBuffer,labels:&[&str],cursor:usize,wy:i32) {
    let wx=168i32;
    crate::battle::draw_user_window(fb, wx, wy, 48, 32);
    // The window's palette: FONT_NORMAL's foreground/shadow — the dark grey
    // ink and the light grey drop shadow the frame's own tiles carry.
    let (ink, shadow) = (text_window_ink(), text_window_shadow());
    for (i, label) in labels.iter().enumerate() {
        let row = wy + 2 + i as i32 * 14;
        crate::battle::draw_text_shadow_ls(fb, wx + 8, row, label, ink, shadow, 0);
        if i == cursor {
            crate::battle::draw_text_shadow_ls(fb, wx, row, "▶", ink, shadow, 0);
        }
    }
}
