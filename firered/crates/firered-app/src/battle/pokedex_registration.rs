//! Pokedex registration for single battles and field menus.

use super::*;

/// One category page's own layout: the four slots' plate and name-plate tile
/// coordinates (`sPageIconCoords_{1,2,3,4}Mons`, src/pokedex_screen.c:773-794)
/// — (plate x, plate y, name x, name y) in tiles.
pub(crate) fn page_icon_coords(num_slots: usize, slot: usize) -> (usize, usize, usize, usize) {
    const ONE: [(usize, usize, usize, usize); 1] = [(11, 3, 11, 11)];
    const TWO: [(usize, usize, usize, usize); 2] =
        [(3, 3, 11, 3), (18, 9, 10, 11)];
    const THREE: [(usize, usize, usize, usize); 3] =
        [(1, 2, 9, 2), (11, 9, 3, 11), (21, 3, 21, 11)];
    const FOUR: [(usize, usize, usize, usize); 4] =
        [(0, 2, 6, 3), (7, 10, 0, 12), (15, 10, 22, 11), (22, 2, 15, 4)];
    let table: &[(usize, usize, usize, usize)] = match num_slots {
        1 => &ONE,
        2 => &TWO,
        3 => &THREE,
        _ => &FOUR,
    };
    table[slot.min(table.len() - 1)]
}

/// The Pokédex's own registration screen (`DexScreen_RegisterMonToPokedex` →
/// `Task_DexScreen_RegisterMonToPokedex`, src/pokedex_screen.c:3306-3432): the
/// page the catch chain puts up for a species the dex had never seen. The
/// battle whites out, the habitat page carrying the new plate fades in from
/// white with its selection cursor on that plate, then the mon's own page
/// zooms open out of the plate and the page waits for A or B — either one
/// closes the whole screen (`case 11`, no data/area detour).
///
/// The frames are the ROM's own, measured off a real ROM run of the whole
/// catch chain (`tools/mgba/dex_registration_capture.lua`; the table and the
/// captured frames are in docs/regression-m846/notes.md). `t` counts from the
/// frame `Cmd_displaydexinfo` case 0 starts the fade toward white on:
///
/// | t | ROM |
/// |---|---|
/// | 0..16 | `Cmd_displaydexinfo` case 0's `BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_WHITE)`: the first frame starts the fade (`y` 0), sixteen steps land, the last already white |
/// | 17..37 | held white: the dex screen loads its own resources (`DexScreen_LoadResources` behind `CB2_PokedexScreen`) |
/// | 38..51 | `case 4`'s `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0xffff)` back in — fourteen of the ROM's sixteen steps land visibly before the page is at its own colours |
/// | 52..68 | `case 5`'s cursor (`data[0] = 30`) — visible from the frame the page is unblended on (the ROM's own thirty frames start running *under* the fade: `CB2_PokedexScreen` lets tasks through while a DMA copy is in flight) |
/// | 82 | `case 8`'s `DexScreen_DrawMonDexPage(TRUE)`: only window 1 shows through the box, i.e. the `{A}NEXT` band |
/// | 83 | `case 9`'s frame (`data[0] = 0`, `data[1] = 0`, the fallthrough's first `data[0]--`): nothing moves |
/// | 84..89 | `case 10`'s `DexScreen_DexPageZoomEffectFrame(0, 0..5)` scales |
/// | 90 | `case 10`'s tail: the box cleared and `PlayCry_NormalNoDucking` |
///
/// `case 11` takes A or B from the frame after that (the ROM's `ReadKeys` an
/// edge of the frame it runs on), so every button before it is swallowed —
/// the frames a driver mashing A has to wait out.
pub(crate) struct DexRegistration {
    /// The habitat (`sPokedexScreenData->category`) and page the new plate is
    /// on, and its slot in that page.
    pub category: usize,
    pub page: usize,
    pub slot: usize,
    /// The species being registered (`sPokedexScreenData->dexSpecies`).
    pub species: String,
    /// Frames since the dex screen took the frame over — the task's own clock,
    /// 0 on the frame the white-out is started on.
    pub t: u32,
}

impl DexRegistration {
    /// The fade toward white's own sixteen steps (`case 0`).
    pub const WHITE_OUT: u32 = 16;
    /// Held white: the dex screen's resource load (`DexScreen_LoadResources`).
    pub const WHITE_HOLD: u32 = 21;
    /// `case 4`'s fade back in, as far as the page's own colours: the ROM's
    /// fade is sixteen steps of `y` and the first two leave the screen white,
    /// so fourteen land visibly.
    pub const FADE_IN: u32 = 14;
    /// Frames the cursor's outline is *visible* for. The ROM's own count is
    /// thirty (`case 5`'s `data[0] = 30`), but its first fourteen run while
    /// the page is still white or still blending.
    pub const CURSOR_VISIBLE: u32 = 17;
    /// `case 10`'s six zoom scales.
    pub const ZOOM: u32 = 6;

    /// The frame the page itself first shows under the fade (`case 3/4` draws
    /// it while the screen is still white).
    pub const PAGE_AT: u32 = Self::WHITE_OUT + Self::WHITE_HOLD + 1;
    /// The frame the page's own colours arrive on: the cursor's first frame.
    pub const FADE_IN_END: u32 = Self::PAGE_AT + Self::FADE_IN;
    /// The last frame the cursor's outline is up on; `case 6`'s own removal
    /// frame takes it down.
    pub const CURSOR_END: u32 = Self::FADE_IN_END + Self::CURSOR_VISIBLE;
    /// The frame `case 8` draws the mon page on (still under the box).
    pub const MON_PAGE_AT: u32 = 82;
    /// The frame `case 10`'s first scale lands on (`case 9` is the one
    /// between, with nothing to show for it).
    pub const ZOOM_AT: u32 = Self::MON_PAGE_AT + 2;
    /// The frame the box is cleared, the cry plays and input comes alive.
    pub const CRY_AT: u32 = Self::ZOOM_AT + Self::ZOOM;

    /// The blend toward white this frame's screen carries, 0..=16 with 16 the
    /// whole screen white (`gPaletteFade.y`): the fade is *started* on frame 0
    /// (so it still shows the screen it was started over), sixteen steps land,
    /// the white holds while the dex screen loads, and the sixteen steps back
    /// run down to the page's own colours.
    pub fn white(&self) -> u8 {
        let t = self.t;
        if t <= Self::WHITE_OUT {
            t as u8
        } else if t <= Self::WHITE_OUT + Self::WHITE_HOLD {
            16
        } else if t < Self::FADE_IN_END {
            (Self::FADE_IN_END - t) as u8
        } else {
            0
        }
    }

    /// The zoom's own scale for this frame, if the box is up: `case 10` draws
    /// one scale a frame, 0 first.
    pub fn zoom(&self) -> Option<u8> {
        self.t
            .checked_sub(Self::ZOOM_AT)
            .filter(|s| *s < Self::ZOOM)
            .map(|s| s as u8)
    }

    /// Whether the mon page has been *drawn* (`case 8`; all of it but the
    /// control band is hidden under the growing box until `case 10` clears it).
    pub fn mon_page(&self) -> bool {
        self.t >= Self::MON_PAGE_AT
    }

    /// Whether the mon page is what the screen *shows*: the box's own frame
    /// (`case 10`'s tail) clears it and the pane comes out.
    pub fn mon_page_shown(&self) -> bool {
        self.t >= Self::CRY_AT
    }

    /// Whether the page takes input yet. `case 11` is entered on `case 10`'s
    /// own frame (the one the box is cleared and the cry plays on) and the
    /// task only reads the keys the frame *after* that, so the frame the mon
    /// page first shows swallows its buttons too — the ROM's `ReadKeys` an
    /// edge of the frame it runs on.
    pub fn ready(&self) -> bool {
        self.t > Self::CRY_AT
    }

    /// Whether the cursor object is up: `case 5` adds it and `case 6` takes it
    /// down, both under the fade's own tail.
    pub fn cursor_up(&self) -> bool {
        self.t >= Self::FADE_IN_END && self.t < Self::CURSOR_END
    }

    /// The pulse's own phase: `DexScreen_CreateCategoryPageSelectionCursor`
    /// reads `categoryPageSelectionCursorTimer >> 2`, and the ROM's own
    /// palette changes land on t 53, 57, 61 and 65 — so the timer is at 15
    /// (pair 3) on the page's first frame, walks 0, 1, 2 and back to 3 four
    /// frames at a time, and *stops* there: `case 6` takes the cursor down on
    /// t 69 and the plate keeps the pair its last write left, which is what
    /// the ROM's capture shows from then on.
    pub fn cursor_pal(&self) -> usize {
        let tick = self.t.saturating_sub(Self::FADE_IN_END) as usize;
        if tick == 0 {
            3
        } else if tick < Self::CURSOR_VISIBLE as usize {
            ((tick - 1) / 4) % 4
        } else {
            3
        }
    }
}

/// `Cmd_displaydexinfo`'s own state machine (src/battle_script_commands.c:
/// 9662-9723) for the frames the port spends on the registration page (M861).
/// The page is laid **over the battle**: case 0 fades the battle toward white,
/// case 1 starts the page, and the close — `DoClosePokedex` (src/pokedex_screen.c:
/// 949-975: a fade to black, then the screen's own data and buffers go) and
/// cases 2/3/4 — clears the screen (`CpuFill32(0, VRAM, VRAM_SIZE)`), rebuilds
/// the battle's own video (`InitBattleBgsVideo` + `LoadBattleTextboxAndBackground`
/// + the mon pic sprite) and fades it back in from black. Case 5 lets the
/// script run on, so the whole catch stays one battle from "Gotcha!" to the
/// last line.
pub struct DexInfo {
    /// The page's own beats ([`DexRegistration`]).
    pub screen: DexRegistration,
    /// The palette fade the current beat is running (`displaydexinfo` case 0
    /// toward white, case 4 back from it, `DoClosePokedex`'s toward black and
    /// case 4's second one back from that). M862: the ROM's own walk, with the
    /// two banks a frame apart — the BG half covers this screen's backdrop and
    /// its windows, the OBJ half the sprites and both healthboxes.
    pub fade: crate::fade::PaletteFade,
    /// The close's own clock, from the frame A or B took the page: `None`
    /// while the page is up. The three runs are the ROM's own frames around
    /// the A the capture presses at t0+95 — the page dimming to black
    /// (39910..39923), the cleared screen (39924..39936) and the rebuilt
    /// battle coming back (39937..39951) — see docs/regression-m861/notes.md.
    pub close: Option<u32>,
    /// The original one-task non-Kanto branch; Kanto keeps its existing
    /// source-qualified registration page and timing unchanged.
    pub(super) gate: Option<Box<crate::pokedex_registration_gate::RegistrationGate>>,
    /// Cmd_displaydexinfo case0->1 is owned by the visible white fade above.
    /// Later resource/page/zoom stages retain the existing renderer.
    pub(super) registration_pending: bool,
}

impl DexInfo {
    /// Identifies the non-Kanto pre-National disposable task owner; the
    /// ordinary page separately waits for its visible white fade to finish.
    pub(crate) fn uses_registration_gate(&self) -> bool {
        self.gate.is_some()
    }

    /// The page's fade to black: a step every two frames, like every other
    /// palette fade (`DoClosePokedex` case 0 starts it with `y` 0, so the
    /// frame the button is taken still shows the page).
    pub const DIM: u32 = 14;
    /// The cleared screen: `case 2`'s `CpuFill32` and `case 3`'s
    /// `InitBattleBgsVideo` + `LoadBattleTextboxAndBackground`.
    pub const BLACK: u32 = 13;
    /// `case 4`'s fade back in (`y` 16 → 0).
    pub const BACK_IN: u32 = 15;
    /// The close's last frame.
    pub const CLOSE_END: u32 = Self::DIM + Self::BLACK + Self::BACK_IN;

    /// The registration a species needs: the habitat page that carries its
    /// plate and the slot on that page — `DexScreen_RegisterMonToPokedex`'s
    /// own lookup (src/pokedex_screen.c:3306-3324).
    pub fn for_species(species: &str) -> Option<DexInfo> {
        Self::for_species_in(species,&firered_data::dex_habitats::DexHabitats::shared())
    }
    pub fn for_species_in(species:&str,habitats:&firered_data::dex_habitats::DexHabitats)->Option<DexInfo>{
        let (category,page,slot)=habitats.locate(species)?;
        let mut fade = crate::fade::PaletteFade::begin(
            0, 0, 16, crate::fade::FadeColor::White, false,
        );
        // The creation callback runs Cmd state0 and BattleMainCB2's palette
        // tail, as the independently C-tested pre-National gate does.
        fade.tick();
        Some(DexInfo {
            screen: DexRegistration {
                category,
                page,
                slot,
                species: species.to_string(),
                t: 0,
            },
            // `displaydexinfo` case 0's own fade
            // (`BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_WHITE)`):
            // begun here, so its first call is this frame's and the frame
            // still shows the battle it was started over. The capture's own
            // frames open it on the BG half (the OBJ bank catches up a frame
            // later), which is the `false`.
            fade,
            close: None,
            gate: None,
            registration_pending: true,
        })
    }

    /// The fade's BG half: the page's own dimming (`DoClosePokedex` case 0's
    /// `BeginNormalPaletteFade(…, RGB_BLACK)`) and the backdrop's coming back.
    pub fn bg_coeff(&self) -> u8 {
        if let Some(gate) = &self.gate { return gate.bg_coeff(); }
        self.fade.bg_coeff()
    }

    /// The fade's OBJ half: one step behind on the frames the BG half has just
    /// taken (`PaletteFade::obj_coeff`).
    pub fn obj_coeff(&self) -> u8 {
        if let Some(gate) = &self.gate { return gate.obj_coeff(); }
        self.fade.obj_coeff()
    }

    /// What the fade walks toward this frame.
    pub fn fade_color(&self) -> crate::fade::FadeColor {
        if let Some(gate) = &self.gate { return gate.color(); }
        self.fade.color()
    }

    /// Whether the frame is the *rebuilt* battle: `case 4` on, so the battle
    /// screen is what the fade back in is over.
    pub fn rebuilt(&self) -> bool {
        if let Some(gate) = &self.gate { return gate.rebuilt(); }
        matches!(self.close, Some(c) if c > Self::DIM + Self::BLACK)
    }
}

impl Battle {
    pub(crate) fn take_dex_registration_request(&mut self) -> Option<DexFlagRequest> {
        self.dex_registration_request.take()
    }

    /// Only the new pre-National disposable registration gate owns this
    /// transfer. The existing Kanto registration page keeps its old clock.
    pub(crate) fn dex_registration_vblank(&mut self) {
        if let Some(text)=&mut self.native_text {text.vblank();}
        if let Some(gate) = self.dex_info.as_mut().and_then(|info| info.gate.as_mut()) {
            gate.vblank();
        }
    }

    pub fn dex_registration_gate_state(&self) -> Option<serde_json::Value> {
        self.dex_info.as_ref().and_then(|info| info.gate.as_ref()).map(|gate| gate.debug_state())
    }
}

/// `DexScreen_DexPageZoomEffectFrame` (src/pokedex_screen.c:2607-2670): the
/// dex page's panel — the box the mon page's own pane is, drawn on BG0 in
/// `DexScreen_DrawMonDexPage` at scale 6 and *grown* out of the newly
/// registered plate's name plate by `Task_DexScreen_RegisterMonToPokedex`'s
/// `case 10`. The plate's own tile position comes in, the box's width/height
/// and left/top are the decomp's own arithmetic (4 tiles wide and 2 tall a
/// scale, the interior's divider half way down, everything clamped to the
/// bands), and the eleven edge/interior tiles are `sKantoDexTiles` 4/5/6/7/8/
/// 9/10/11 with 1 and 2 for the interior's two halves.
pub(super) fn draw_dex_page_zoom(fb: &mut FrameBuffer, scale: u8, tile_left: usize, tile_top: usize) {
    let scale = scale as i32;
    let mut width = 6 + scale * 4;
    let mut height = 3 + scale * 2;
    if width >= 28 {
        width = 28;
    }
    if height >= 14 {
        height = 14;
    }
    let mut left = tile_left as i32 - (scale * 4) / 2;
    let mut top = tile_top as i32 - (scale * 2) / 2;
    if left + width + 2 >= 30 {
        left -= (left + width + 2) - 30;
    } else if left < 0 {
        left = 0;
    }
    if top + height + 2 >= 18 {
        top -= (top + height + 2) - 18;
    } else if top < 2 {
        top = 2;
    }
    let div_y = (top + 1) + ((height / 2) + 1);
    let (l, t, w, h) = (left as usize, top as usize, width as usize, height as usize);
    let d = div_y as usize;
    // Top edge: 4, a run of 5, then a mirrored 4.
    blit_dex_tile(fb, 4, l, t, false);
    for x in l + 1..l + 1 + w {
        blit_dex_tile(fb, 5, x, t, false);
    }
    blit_dex_tile(fb, 4, l + 1 + w, t, true);
    // Bottom edge: 10 / 11 / mirrored 10.
    blit_dex_tile(fb, 10, l, t + 1 + h, false);
    for x in l + 1..l + 1 + w {
        blit_dex_tile(fb, 11, x, t + 1 + h, false);
    }
    blit_dex_tile(fb, 10, l + 1 + w, t + 1 + h, true);
    // Left edge: 6 above the divider, 7 at it, 9 below.
    for y in t + 1..d {
        blit_dex_tile(fb, 6, l, y, false);
    }
    blit_dex_tile(fb, 7, l, d, false);
    for y in d + 1..=t + h {
        blit_dex_tile(fb, 9, l, y, false);
    }
    // Right edge: the same three, mirrored.
    for y in t + 1..d {
        blit_dex_tile(fb, 6, l + 1 + w, y, true);
    }
    blit_dex_tile(fb, 7, l + 1 + w, d, true);
    for y in d + 1..=t + h {
        blit_dex_tile(fb, 9, l + 1 + w, y, true);
    }
    // Interior: the panel's two halves (1 above the divider, 2 below) with the
    // divider row itself (8) between them.
    for x in l + 1..l + 1 + w {
        for y in t + 1..d {
            blit_dex_tile(fb, 1, x, y, false);
        }
        blit_dex_tile(fb, 8, x, d, false);
        for y in d + 1..=t + h {
            blit_dex_tile(fb, 2, x, y, false);
        }
    }
}

/// `BlendPalette(color, coeff)`'s own mix toward `RGB_WHITE` with the 5-bit
/// arithmetic the ROM's `gPaletteFade` uses (`y` of 16 = every palette entry
/// white): what the registration screen's white-out, hold and fade back in
/// are. The port draws its frames as pixels, so the blend runs over the
/// finished picture — the ROM blends the palettes under it.
pub(super) fn blend_toward_white(fb: &mut FrameBuffer, y: u8) {
    blend_frame(fb, crate::fade::FadeColor::White, y)
}

/// One bank's blend over whatever the frame already carries — `BlendPalette`
/// through [`crate::fade::blend_rgb`], the model's own arithmetic (M862).
pub(crate) fn blend_frame(fb: &mut FrameBuffer, color: crate::fade::FadeColor, coeff: u8) {
    if coeff == 0 {
        return;
    }
    for py in 0..SCREEN_H as u32 {
        for px in 0..SCREEN_W as u32 {
            let Some(c) = fb.get_pixel(px, py) else { continue };
            fb.set_pixel(px, py, crate::fade::blend_rgb(c, color, coeff));
        }
    }
}

/// `BlendPalette(color, coeff)`'s own mix toward black — the same 5-bit
/// arithmetic as [`blend_toward_white`] with `y` of 16 every palette entry
/// black. `DoClosePokedex`'s fade (`case 0`'s `BeginNormalPaletteFade` with
/// `RGB_BLACK`) and `case 4`'s fade back in are these two.
pub(super) fn blend_toward_black(fb: &mut FrameBuffer, y: u8) {
    blend_frame(fb, crate::fade::FadeColor::Black, y)
}

/// The registration page's overlay while the catch script is on it (M861):
/// the page over the battle it was faded out of, the cleared black screen, and
/// the rebuilt battle fading back in. The battle underneath is the battle's
/// own draw — this runs after it, `Cmd_displaydexinfo`'s cases in order.
pub fn draw_dex_info_overlay(
    fb: &mut FrameBuffer,
    info: &DexInfo,
    dex_seen: &[String],
    dex_caught: &[String],
    dex_personalities: firered_data::save::DexPersonalities,
    dex_entries: &firered_data::DexEntries,
    footprints: &firered_data::Footprints,
    icons: &firered_data::IconDb,
) {
    draw_dex_info_overlay_with_catalog(Pokedex::shared(),fb,info,dex_seen,dex_caught,dex_personalities,dex_entries,footprints,icons);
}

pub fn draw_dex_info_overlay_with_catalog(
    dex: &Pokedex,
    fb: &mut FrameBuffer,
    info: &DexInfo,
    dex_seen: &[String],
    dex_caught: &[String],
    dex_personalities: firered_data::save::DexPersonalities,
    dex_entries: &firered_data::DexEntries,
    footprints: &firered_data::Footprints,
    icons: &firered_data::IconDb,
) {
    if let Some(gate) = &info.gate {
        // VRAM cleared under the completed white fade, then InitBattleBgsVideo
        // disables the BGs until the black fade starts. No dex page exists.
        if gate.cleared_frame() { fb.clear(Rgba::WHITE); }
        return;
    }
    // The cleared screen (`case 2`'s `CpuFill32(0, VRAM, VRAM_SIZE)`) and the
    // rebuilt one (`case 3/4`) are the *battle's* own frames now: the draw
    // blends each of its layers with its own bank of the fade (M862), so a
    // `y` of 16 lands black on its own and the overlay adds only the page.
    // The page only exists from `case 3/4` on (`PAGE_AT`): before it the
    // battle is what the white-out is over — and the battle's own draw has
    // already blended each of its layers with its own bank (M862), so nothing
    // else may touch those pixels.
    if info.screen.t >= DexRegistration::PAGE_AT && !info.rebuilt() {
        draw_dex_registration_with_catalog(
            dex,
            fb,
            &info.screen,
            info.fade_color(),
            info.bg_coeff(),
            dex_seen,
            dex_caught,
            dex_personalities,
            dex_entries,
            footprints,
            icons,
        );
    }
}

/// The registration screen's picture over the beats of [`DexRegistration`]
/// (M846): the habitat page carrying the new plate (with the selection cursor
/// from `case 5` on), the mon page (`case 8`) and — between them — the panel
/// box growing out of the new plate's name plate (`case 10`'s six
/// `DexScreen_DexPageZoomEffectFrame(0, 0..5)` scales). The white of the
/// opening beats goes over whatever the frame already carries: the ROM blends
/// the *battle* away under it, the port the scene the catch left behind.
pub(super) fn draw_dex_registration(
    fb: &mut FrameBuffer,
    reg: &DexRegistration,
    fade_color: crate::fade::FadeColor,
    bg_coeff: u8,
    dex_seen: &[String],
    dex_caught: &[String],
    dex_personalities: firered_data::save::DexPersonalities,
    dex_entries: &firered_data::DexEntries,
    footprints: &firered_data::Footprints,
    icons: &firered_data::IconDb,
) {
    draw_dex_registration_with_catalog(Pokedex::shared(),fb,reg,fade_color,bg_coeff,dex_seen,dex_caught,dex_personalities,dex_entries,footprints,icons);
}

pub(crate) fn draw_dex_registration_with_catalog(
    dex: &Pokedex,
    fb: &mut FrameBuffer,
    reg: &DexRegistration,
    fade_color: crate::fade::FadeColor,
    bg_coeff: u8,
    dex_seen: &[String],
    dex_caught: &[String],
    dex_personalities: firered_data::save::DexPersonalities,
    dex_entries: &firered_data::DexEntries,
    footprints: &firered_data::Footprints,
    icons: &firered_data::IconDb,
) {
    let label = firered_data::dex_categories_gen::DEX_CATEGORIES
        .get(reg.category)
        .map(|(label, _)| *label)
        .unwrap_or("");
    let header = format!("{} POKéMON", label);
    // `case 8` draws the mon page on BG3 while BG0 still carries the habitat
    // page's own surface, and the growing box hides the pane until `case 10`
    // clears it — so the *picture* only becomes the mon page once the box is
    // gone, and until then the habitat page (and its cursor) stays up.
    let show_mon = reg.mon_page_shown();
    if reg.t >= DexRegistration::PAGE_AT {
        if show_mon {
            // RegisterMonToPokedex has already set the caught flag.
            let caught = true;
            let front = icons.front_for(&reg.species,dex_personalities.get(&reg.species));
            draw_dex_mon_page_with_catalog(
                dex,
                fb,
                &reg.species,
                dex
                    .national_no(&reg.species)
                    .unwrap_or(0),
                caught,
                dex_entries.get(&reg.species),
                footprints.get(&reg.species),
                front.as_deref(),
                &header,
                true,
            );
        } else {
            let mut slots =
                dex.habitats().slots(reg.category, reg.page, dex_seen, dex_caught);
            for (species,caught) in &mut slots {
                if species == &reg.species { *caught = true; }
            }
            draw_dex_category_with_catalog(
                dex,
                fb,
                &DexCategoryPage {
                    label,
                    page: reg.page,
                    page_count: 1,
                    slots: &slots,
                    cursor: slots.iter().position(|(name,_)|name==&reg.species).unwrap_or(0),
                    // `case 3`'s `DexScreen_CreateCategoryPageSelectionCursor
                    // (0xFF)` leaves every plate unselected until the page's
                    // own colours arrive; from then on the selected plate
                    // carries the cursor's pair — and it *keeps* it after
                    // `case 6` takes the cursor's object down, because the
                    // palette the last write left is what stays loaded.
                    show_cursor: reg.t >= DexRegistration::FADE_IN_END,
                    outline: reg.cursor_up(),
                    // The pulse's own phase: `cursor_pal` is the palette pair
                    // the ROM's `categoryPageSelectionCursorTimer >> 2` picks,
                    // and the helper reads `tick / 4 % 4`.
                    tick: reg.cursor_pal() as u32 * 4,
                    // The registration page has no scroll arrows and prints no
                    // page counter (`AddScrollIndicatorArrowPair` is never
                    // called for it).
                    first_page: None,
                    last_page: 0,
                    just_registered: true,
                },
                icons,
                dex_personalities,
            );
            // Window 1 is the *same* window the mon page prints into, and the
            // ROM's `case 8` changes it the frame it draws the pane — so the
            // `{A}NEXT` band is up two frames before the box starts growing.
            if reg.mon_page() {
                draw_dex_mon_page_band(fb, true);
            }
        }
    }
    if let Some(scale) = reg.zoom() {
        // `case 10`'s box: it grows out of the *name plate's* own tiles
        // (`sPageIconCoords_*[cursorPosInPage][2..3]`), which is how the mon
        // page's pane appears to unfold out of the plate.
        let slots = dex.habitats().slots(reg.category, reg.page, dex_seen, dex_caught);
        let (_, _, ix, iy) = page_icon_coords(slots.len().max(1), slots.iter().position(|(name,_)|name==&reg.species).unwrap_or(0));
        draw_dex_page_zoom(fb, scale, ix, iy);
    }
    // The page is a BG surface: the fade's BG half covers it (the ROM blends
    // the palettes it is drawn from).
    blend_frame(fb, fade_color, bg_coeff);
}
