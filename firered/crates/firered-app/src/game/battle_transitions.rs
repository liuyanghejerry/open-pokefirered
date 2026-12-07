use super::*;

/// FreeResetData observes the prior CB2's palette status, then installs
/// ReturnFromBattleToOverworld for the following CB1 callback.
#[derive(Clone, Copy, Debug)]
pub struct BattleExitFade {
    pub(super) fade: crate::fade::FastBlackFade,
    pub(super) ready_to_return: bool,
    pub(super) party_synced: bool,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum BattleEvolutionResume {Learn,Wait,TryNext,Return}

pub(super) struct BattleEvolutionReturn {
    pub(super) battle: Box<crate::battle::Battle>,
    pub(super) resume:BattleEvolutionResume,
}

/// The wild encounter's opening transition (M723): the pending encounter plus
/// the body `firered_data::battle_transition`'s tables picked for this map.
/// `Slice` (M723) and `ClockwiseWipe` (M727) play the ROM's own rule; the other
/// bodies are still the port's old gray blink (a recorded gap).
pub(crate) struct BattleIntro {
    pub(super) pair: (String, u8),
    pub(super) transition: firered_data::battle_transition::Transition,
    /// The intro's own frame counter: the first `INTRO_BLINK_FRAMES` are
    /// `Task_Intro`, the rest the body.
    pub(super) frame: u32,
    pub(super) slice: firered_data::battle_transition::SliceState,
    pub(super) wipe: Option<Box<firered_data::battle_transition::ClockwiseWipeState>>,
    /// `B_TRANSITION_WHITE_BARS_FADE`'s own clock — the wild NORMAL row's
    /// second body, which a wild mon at or above the lead's level gets (M731).
    pub(super) bars: Option<Box<firered_data::battle_transition::WhiteBarsFadeState>>,
    /// `B_TRANSITION_GRID_SQUARES`' own clock (M732) — the CAVE and FLASH
    /// rows' second body, the one a cave's low-level lead gets.
    pub(super) grid: Option<Box<firered_data::battle_transition::GridSquaresState>>,
    /// `B_TRANSITION_WAVE`'s own clock (M733) — the WATER row's first body.
    pub(super) wave: Option<Box<firered_data::battle_transition::WaveState>>,
    /// `B_TRANSITION_RIPPLE`'s own clock (M733) — the WATER row's second.
    pub(super) ripple: Option<Box<firered_data::battle_transition::RippleState>>,
    /// `B_TRANSITION_BLUR`'s own clock (M735) — the FLASH row's first body on
    /// both sides, the one a darkened cave takes.
    pub(super) blur: Option<Box<firered_data::battle_transition::BlurState>>,
}

/// `Task_Intro`'s own length: `CreateIntroTask(0, 0, 2, 2, 2)` steps `tBlend`
/// 2 a frame up to 16 and 2 back down, twice — 8 + 8 + 8 + 8 frames. Every
/// transition plays it before its body (`Transition_WaitForIntro`), so a wild
/// battle's first 32 frames are the two gray blinks even when the body is not
/// implemented yet.
pub(crate) const INTRO_BLINK_FRAMES: u32 = 32;

/// The frames between the blinks' last visible one and the body's first:
/// `TransitionIntro_FadeFromGray` destroys the fade sub-task on the frame its
/// blend reaches zero, `Task_Intro` sees `IsIntroTaskDone` on the next one and
/// destroys itself, and `Transition_StartMain` (`Task_BattleTransition`) issues
/// the body task — priority 0, so `InsertTask` puts it *ahead* of the running
/// task and `RunTasks`' walk never reaches it that frame: the body's `Init`
/// runs on the frame after that. Nothing is drawn differently on any of them
/// (the blend is already back at zero), but the body's own clock starts one
/// frame later for it — the ROM's frames put the white bars' first write one
/// frame past where the blink's 32 frames alone would (docs/regression-m1006
/// §1.3). The trainer side plays the same chain (`Task_BattleTransition`'s four
/// states are shared).
pub(crate) const INTRO_HANDOVER_FRAMES: u32 = 1;

/// A trainer battle's own opening (M728): `CreateBattleStartTask(
/// GetTrainerBattleTransition(), 0)` (`src/battle_setup.c:296`) plays the same
/// `Task_Intro` blinks the wild encounters do, then the body the trainer row
/// picked, then `FadeScreenBlack` hands the frame to the battle.
pub(crate) struct TrainerIntro {
    /// The body `sBattleTransitionTable_Trainer`'s row (or the trainer class's
    /// own scene) picked.
    pub(super) transition: firered_data::battle_transition::Transition,
    /// The intro's own frame counter: the first `INTRO_BLINK_FRAMES` are
    /// `Task_Intro`, the rest the body.
    pub(super) frame: u32,
    /// `B_TRANSITION_POKEBALLS_TRAIL`'s own clock, when that is the body the
    /// row picked (M729).
    pub(super) trail: Option<Box<firered_data::battle_transition::PokeballsTrailState>>,
    /// `B_TRANSITION_ANGLED_WIPES`' own clock (M730) — the NORMAL row's second
    /// body, which is what a trainer stronger than the player's lead gets.
    pub(super) angled: Option<Box<firered_data::battle_transition::AngledWipesState>>,
    /// The trainer rows' *other* bodies (M734), the ones the wild side already
    /// plays: `CAVE`'s SHUFFLE, `WATER`'s SWIRL / RIPPLE and `FLASH`'s
    /// GRID_SQUARES.
    pub(super) shuffle: Option<Box<firered_data::battle_transition::ShuffleState>>,
    pub(super) swirl: Option<Box<firered_data::battle_transition::SwirlState>>,
    pub(super) ripple: Option<Box<firered_data::battle_transition::RippleState>>,
    pub(super) grid: Option<Box<firered_data::battle_transition::GridSquaresState>>,
    /// `B_TRANSITION_BLUR`'s own clock (M735) — the FLASH row's first body.
    pub(super) blur: Option<Box<firered_data::battle_transition::BlurState>>,
    /// `B_TRANSITION_BIG_POKEBALL`'s own clock (M736) — the CAVE row's second
    /// body, the last of the trainer table.
    pub(super) big: Option<Box<firered_data::battle_transition::BigPokeballState>>,
    /// The body is over and `FadeScreenBlack` has run: this frame is the black
    /// one, the next clears it and hands the frame to the battle.
    pub(super) faded: bool,
}

impl FireRedGame {
    pub(super) fn begin_trainer_transition(&mut self, transition: firered_data::battle_transition::Transition) {
        // Main chooses the side after Init, through the shared field RNG.
        let trail = if transition == firered_data::battle_transition::Transition::PokeballsTrail {
            Some(Box::new(firered_data::battle_transition::PokeballsTrailState::new(0)))
        } else {
            None
        };
        let angled = if transition == firered_data::battle_transition::Transition::AngledWipes {
            Some(Box::new(firered_data::battle_transition::AngledWipesState::new()))
        } else {
            None
        };
        // The trainer rows' other bodies are the wild ones over again
        // (`sBattleTransitionTable_Trainer`: CAVE = SHUFFLE/BIG_POKEBALL,
        // WATER = SWIRL/RIPPLE, FLASH = BLUR/GRID_SQUARES).
        use firered_data::battle_transition::Transition as T;
        let shuffle = (transition == T::Shuffle)
            .then(|| Box::new(firered_data::battle_transition::ShuffleState::new()));
        let swirl = (transition == T::Swirl)
            .then(|| Box::new(firered_data::battle_transition::SwirlState::new()));
        let ripple = (transition == T::Ripple)
            .then(|| Box::new(firered_data::battle_transition::RippleState::new()));
        let grid = (transition == T::GridSquares)
            .then(|| Box::new(firered_data::battle_transition::GridSquaresState::new()));
        let blur = (transition == T::Blur)
            .then(|| Box::new(firered_data::battle_transition::BlurState::new()));
        let big = (transition == T::BigPokeball)
            .then(|| Box::new(firered_data::battle_transition::BigPokeballState::new()));
        if !self.native_field_tasks.poison_active() { self.help.disable(); }
        self.trainer_intro = Some(Box::new(TrainerIntro {
            transition,
            frame: 0,
            trail,
            angled,
            shuffle,
            swirl,
            ripple,
            grid,
            blur,
            big,
            faded: false,
        }));
    }
}

/// `BLDCNT`-less `BlendPalette(_, 16, y, RGB_BLACK)` over a whole frame: the
/// 5-bit signed blend the ROM's software fade applies (`c - ceil(c * y / 16)`),
/// then the GBA's own 5-bit-to-8-bit expansion.
///
/// `HBlankCB_Slice` (src/battle_transition.c:2380-2387): every odd row is
/// scrolled `x` pixels to the right and every even row `x` to the left, and
/// the band the row slid away from is left black (the ROM's window hides every
/// layer there). Screen row `y` (`y >= 1`) reads buffer row `y - 1`: `Slice_
/// Main` writes buffer 0, the VBlank's `DmaCopy16` moves it to buffer 1, and
/// the HBlank callback's write lands *after* its own row has been drawn (M1012
/// §1.2 — the same one-row lag `scanline_effect.c`'s comments spell out).
///
/// The ROM writes `BG1/2/3HOFS` only: the **OBJ layer does not move** (the
/// player and the tall-grass rustle keep their OAM positions all through the
/// push). The port has no layer stack, so `draw_field` paints both metatile
/// passes of the map back to back, calls this, and only then draws the sprites.
pub(super) fn slice_shift_rows(fb: &mut FrameBuffer, x: i32, rows: std::ops::Range<i32>) {
    let w = fb.width() as i32;
    let black = [0u8, 0, 0, 0xFF];
    let x = x.min(w);
    let need = w as usize * 4;
    let mut stack_row = [0u8; 240 * 4];
    let mut heap_row;
    let row: &mut [u8] = if need <= stack_row.len() {
        &mut stack_row[..need]
    } else {
        heap_row = vec![0u8; need];
        &mut heap_row
    };
    for y in rows {
        let Some(src) = fb.row_slice(y as u32) else { continue };
        row.copy_from_slice(src);
        let Some(dst) = fb.row_slice_mut(y as u32) else { continue };
        let shift_px = if y & 1 != 0 { x } else { -x };
        for px in 0..w {
            // The source pixel that lands on `px` after the row's shift.
            let from = px - shift_px;
            let slot = (px as usize) * 4;
            if (0..w).contains(&from) {
                let i = (from as usize) * 4;
                dst[slot..slot + 4].copy_from_slice(&row[i..i + 4]);
            } else {
                dst[slot..slot + 4].copy_from_slice(&black);
            }
        }
    }
}

/// `Slice`'s window (`winIn = WININ_WIN0_ALL`, `winOut = 0`: content inside the
/// window, the black backdrop outside) — painted over the **finished** frame,
/// after the sprites, because the ROM's band shows nothing at all (the window
/// hides every layer, OBJ included).
///
/// Screen row `y` (`y >= 1`) reads buffer row `y - 1`, so the band sits on the
/// left of the odd rows (`[0, x)`) and on the right of the even ones
/// (`[W - x, W)`); row 0 keeps the frame before's row-159 window, which is
/// `row0_window` — measured pixel-exact over the body's 37 frames (M1012 §1.3:
/// `b1[k-1][319]`, 0 px of disagreement).
pub(super) fn slice_window(fb: &mut FrameBuffer, x: i32, row0_window: i32) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    let black = [0u8, 0, 0, 0xFF];
    if x > 0 {
        let x = x.min(w);
        for y in 1..h {
            let Some(row) = fb.row_slice_mut(y as u32) else { continue };
            let (a, b) = if y & 1 != 0 { (0, x) } else { (w - x, w) };
            for px in a.max(0)..b.min(w) {
                let slot = px as usize * 4;
                row[slot..slot + 4].copy_from_slice(&black);
            }
        }
    }
    if let Some(row) = fb.row_slice_mut(0) {
        for px in row0_window.max(0).min(w)..w {
            let slot = px as usize * 4;
            row[slot..slot + 4].copy_from_slice(&black);
        }
    }
}

/// `B_TRANSITION_CLOCKWISE_WIPE`'s own frame (M727, src/battle_transition.c:
/// 1207-1405): `Task_ClockwiseWipe` writes one window per scanline into
/// `gScanlineEffectRegBuffers[1]`, and the field's rows read it back through
/// the hardware window — every layer is hidden inside `WIN0` (`winIn = 0`,
/// `winOut = WINOUT_WIN01_ALL`), so the window's pixels show the black
/// backdrop. The port has no scanline hardware, so this is a post-pass over the
/// field's own pixels, taken before the overlays and the dialogue, exactly like
/// `slice_transition`.
pub(super) fn clockwise_wipe(fb: &mut FrameBuffer, wipe: &firered_data::battle_transition::ClockwiseWipeState) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    let black = [0u8, 0, 0, 0xFF];
    for y in 0..h {
        let Some((x1, x2)) = wipe.black_span(y as usize) else { continue };
        let Some(row) = fb.row_slice_mut(y as u32) else { continue };
        for px in x1.max(0)..x2.min(w) {
            let slot = (px as usize) * 4;
            row[slot..slot + 4].copy_from_slice(&black);
        }
    }
}

/// `B_TRANSITION_POKEBALLS_TRAIL`'s own frame (M729, src/battle_transition.c:
/// 1100-1200): the five balls of [`firered_data::battle_transition::PokeballsTrailState`]
/// and the black bars they leave. The ROM writes those bars into its own BG0
/// layer as 4-tile-high columns (`SET_TILE(ptr, posY - 2, posX, 1)`, palette 15's
/// black) as each ball enters a new tile column, and the balls themselves are
/// 32x32 OBJ sprites spinning in the side's own direction
/// (`sSpriteAffineAnim_Pokeball1/2`). The port has no layer stack, so this is a
/// post-pass over the field's own pixels like `slice_transition`.
pub(super) fn pokeballs_trail(fb: &mut FrameBuffer, trail: &firered_data::battle_transition::PokeballsTrailState) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    let black = [0u8, 0, 0, 0xFF];
    for ball in trail.balls() {
        if !ball.active {
            continue;
        }
        if let Some((x0, x1)) = ball.black {
            let (y0, y1) = ball.band();
            for y in y0.max(0)..y1.min(h) {
                let Some(row) = fb.row_slice_mut(y as u32) else { continue };
                for px in x0.max(0)..x1.min(w) {
                    let slot = (px as usize) * 4;
                    row[slot..slot + 4].copy_from_slice(&black);
                }
            }
        }
    }
    for ball in trail.balls() {
        if !ball.active {
            continue;
        }
        blit_rotated(
            fb,
            firered_data::battle_transition::SLIDING_POKEBALL,
            firered_data::battle_transition::SLIDING_POKEBALL_SIZE,
            ball.x,
            ball.y,
            ball.rot,
        );
    }
}

/// A nearest-neighbour blit of a square sprite around its own centre with the
/// OBJ affine rotation (`rot` counts 1/65536 turns, `src/sprite.c:1298`).
/// Palette index 0 is the sprite's transparency, so alpha-0 pixels are skipped.
pub(super) fn blit_rotated(fb: &mut FrameBuffer, art: &[u8], size: i32, cx: i32, cy: i32, rot: u32) {
    let table = firered_data::trig::sine_table();
    let idx = ((rot >> 8) & 0xFF) as usize;
    let sin_q8 = i32::from(table[idx]);
    let cos_q8 = i32::from(table[(idx + 64) & 0xFF]);
    let half_q8 = size << 7;
    // ceil(size * sqrt(2) / 2): 363 / 512 >= sqrt(2) / 2 (0.70898 > 0.70711).
    let reach = (size * 363 + 511) >> 9;
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    for dy in -reach..=reach {
        let py = cy + dy;
        if !(0..h).contains(&py) {
            continue;
        }
        for dx in -reach..=reach {
            let px = cx + dx;
            if !(0..w).contains(&px) {
                continue;
            }
            // The destination pixel, rotated back into the art's own space.
            let sx = (cos_q8 * dx + sin_q8 * dy + half_q8) >> 8;
            let sy = (-sin_q8 * dx + cos_q8 * dy + half_q8) >> 8;
            if !(0..size).contains(&sx) || !(0..size).contains(&sy) {
                continue;
            }
            let o = ((sy * size + sx) * 4) as usize;
            if art[o + 3] == 0 {
                continue;
            }
            let slot = ((py * w + px) as usize) * 4;
            fb.data[slot..slot + 4].copy_from_slice(&art[o..o + 4]);
        }
    }
}

/// `B_TRANSITION_ANGLED_WIPES`' own frame (M730, src/battle_transition.c:
/// 2639-2745): seven diagonal sweeps, each narrowing every scanline's own
/// window from its side. `AngledWipes_Init` sets `winIn = WININ_WIN0_ALL` and
/// `winOut = 0` — the window is what *shows* (`AngledWipes_DoWipe` writes the
/// visible pair) — so the port paints everything *outside* the row's span
/// black over the field's own pixels.
pub(super) fn angled_wipes(fb: &mut FrameBuffer, wipes: &firered_data::battle_transition::AngledWipesState) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    let black = [0u8, 0, 0, 0xFF];
    for y in 0..h {
        let span = wipes.visible(y as usize);
        let Some(row) = fb.row_slice_mut(y as u32) else { continue };
        for px in 0..w {
            if span.is_some_and(|(x1, x2)| px >= x1 && px < x2) {
                continue;
            }
            let slot = (px as usize) * 4;
            row[slot..slot + 4].copy_from_slice(&black);
        }
    }
}

/// `B_TRANSITION_WHITE_BARS_FADE`'s own frame (M731, src/battle_transition.c:
/// 2415-2475): the six bars light their rows toward white as they sweep
/// (`BLDCNT_EFFECT_LIGHTEN` with the per-scanline `BLDY` the HBlank callback
/// feeds), then `WhiteBarsFade_WaitBars` blends the whole palette to white and
/// `WhiteBarsFade_End` darkens it to black. The port has no per-scanline blend
/// registers, so both passes are done here.
///
/// The arithmetic is the *display*'s, not the palette walk's: the brightness
/// registers mix the palette's colour expanded to eight bits and the frame is
/// read back in the 5-bit buckets the GBA's own screen would put on it
/// (`crate::fade`'s `BlendPalette` — `apply_black_fade` — is the *palette*
/// walk the two screen fades at the end of the transition use, and it lives in
/// 5-bit). `blend_byte` is that register walk byte by byte, the way the
/// oracle's renderer (mGBA's 32-bit build) computes it.
#[allow(clippy::needless_range_loop)]
pub(super) fn white_bars_fade(fb: &mut FrameBuffer, bars: &firered_data::battle_transition::WhiteBarsFadeState) {
    let h = fb.height() as i32;
    for y in 0..h {
        let light = bars.lighten(y as usize) as u32;
        let dark = bars.darkness() as u32;
        if light == 0 && dark == 0 {
            continue;
        }
        let Some(row) = fb.row_slice_mut(y as u32) else { continue };
        for px in row.chunks_exact_mut(4) {
            for c in 0..3 {
                // The art carries gbagfx's `v * 255 / 31`; the register mixes
                // the palette's own `(v << 3) | (v >> 2)` expansion (M866's
                // convention).
                let v5 = (px[c] as u32) >> 3;
                let mut v = (v5 << 3) | (v5 >> 2);
                // The end of the body has *both* passes: the palette-wide
                // white the last bar leaves behind (`lighten` = 16) and then
                // `WhiteBarsFade_End`'s darkening on top of it.
                if light > 0 {
                    v = blend_byte(v, 8 * c as u32, true, light);
                }
                if dark > 0 {
                    v = blend_byte(v, 8 * c as u32, false, dark);
                }
                px[c] = v as u8;
            }
        }
    }
}

pub(super) use crate::fade::blend_byte;

/// `B_TRANSITION_GRID_SQUARES`' own frame (M732, src/battle_transition.c:
/// 2590-2630): BG0's whole tilemap is one tile, and `GridSquares_Main` swaps
/// that tile's own art for the next stage of the shrinking square every three
/// frames. The port paints the same 8x8 tile over the whole screen (its index
/// 0 is transparent, so the field shows through the gaps) until the end's
/// fade to black.
pub(super) fn grid_squares(fb: &mut FrameBuffer, grid: &firered_data::battle_transition::GridSquaresState) {
    let tile = grid.tile();
    let (w, h) = (fb.width() as i32, fb.height() as i32);
    for y in 0..h {
        let ty = (y % 8) as usize * 8;
        let Some(row) = fb.row_slice_mut(y as u32) else { continue };
        for x in 0..w {
            let o = (ty + (x % 8) as usize) * 4;
            if tile[o + 3] == 0 {
                continue;
            }
            let slot = (x as usize) * 4;
            row[slot..slot + 4].copy_from_slice(&tile[o..o + 4]);
        }
    }
}

/// `B_TRANSITION_WAVE`'s own frame (M733, src/battle_transition.c:1440-1490):
/// every scanline's window is `[tX + Sin(...), 240)`, and the window is what
/// *shows*, so the port blackens everything left of the row's own edge.
pub(super) fn wave_transition(fb: &mut FrameBuffer, wave: &firered_data::battle_transition::WaveState) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    let black = [0u8, 0, 0, 0xFF];
    for y in 0..h {
        let edge = match wave.visible(y as usize) {
            Some((x1, _)) => x1,
            // A row with no window left is entirely backdrop.
            None => w,
        };
        let Some(row) = fb.row_slice_mut(y as u32) else { continue };
        for px in 0..edge.min(w) {
            let slot = (px as usize) * 4;
            row[slot..slot + 4].copy_from_slice(&black);
        }
    }
}

/// The per-row vertical scrollers of the water and cave rows (M733/M734):
/// `RIPPLE` and `SHUFFLE` both write `BG1VOFS`… a row (`HBlankCB_Ripple` /
/// `HBlankCB_Shuffle`), so the port copies each row from its own offset and
/// leaves the palette fade to the game's `fade_level`.
///
/// The per-row offset a body hands the port.
pub(super) trait VerticalRows {
    fn offset(&self, y: usize) -> i32;
}

impl VerticalRows for firered_data::battle_transition::RippleState {
    fn offset(&self, y: usize) -> i32 {
        firered_data::battle_transition::RippleState::offset(self, y)
    }
}

impl VerticalRows for firered_data::battle_transition::ShuffleState {
    fn offset(&self, y: usize) -> i32 {
        firered_data::battle_transition::ShuffleState::offset(self, y)
    }
}

/// `B_TRANSITION_SWIRL`'s own frame (M734, src/battle_transition.c:1600-1640):
/// `HBlankCB_Swirl` writes `BG1HOFS`… a row and `SetSinWave` gives them
/// `cameraX + Sin(index, 2, amplitude)`, so the port shifts each row
/// horizontally by its own offset, with the vacated edge black like
/// `slice_transition`.
pub(super) fn swirl_transition(fb: &mut FrameBuffer, swirl: &firered_data::battle_transition::SwirlState) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    let black = [0u8, 0, 0, 0xFF];
    let need = w as usize * 4;
    let mut stack_row = [0u8; 240 * 4];
    let mut heap_row;
    let row: &mut [u8] = if need <= stack_row.len() {
        &mut stack_row[..need]
    } else {
        heap_row = vec![0u8; need];
        &mut heap_row
    };
    for y in 0..h {
        let Some(src) = fb.row_slice(y as u32) else { continue };
        row.copy_from_slice(src);
        let Some(dst) = fb.row_slice_mut(y as u32) else { continue };
        let shift = swirl.offset(y as usize);
        for px in 0..w {
            let from = px - shift;
            let slot = (px as usize) * 4;
            if (0..w).contains(&from) {
                let i = (from as usize) * 4;
                dst[slot..slot + 4].copy_from_slice(&row[i..i + 4]);
            } else {
                dst[slot..slot + 4].copy_from_slice(&black);
            }
        }
    }
}

pub(super) fn row_offsets(fb: &mut FrameBuffer, rows: &impl VerticalRows) {
    let h = fb.height() as i32;
    let w = fb.width() as usize;
    let need = w * 4;
    let mut stack_row = [0u8; 240 * 4];
    let mut heap_row;
    let row: &mut [u8] = if need <= stack_row.len() {
        &mut stack_row[..need]
    } else {
        heap_row = vec![0u8; need];
        &mut heap_row
    };
    for y in 0..h {
        let from = (y + rows.offset(y as usize)).clamp(0, h - 1);
        if from == y {
            continue;
        }
        let Some(src) = fb.row_slice(from as u32) else { continue };
        row.copy_from_slice(src);
        let Some(dst) = fb.row_slice_mut(y as u32) else { continue };
        dst.copy_from_slice(row);
    }
}

/// `B_TRANSITION_BLUR`'s own frame (M735, src/battle_transition.c:1300-1330):
/// `Blur_Main` grows `REG_MOSAIC`'s block size one step every three frames, and
/// the GBA's mosaic shows one pixel per block — sampled at the block's own
/// origin — stretched over it. The port has no mosaic register, so each pixel
/// takes the one at its block's corner; the palette fade rides the game's own
/// `fade_level`.
pub(super) fn blur_transition(fb: &mut FrameBuffer, blur: &firered_data::battle_transition::BlurState) {
    let size = blur.mosaic().max(1) as i32;
    if size <= 1 {
        return;
    }
    let (w, h) = (fb.width() as i32, fb.height() as i32);
    let need = w as usize * 4;
    let mut stack_row = [0u8; 240 * 4];
    let mut heap_row;
    let row: &mut [u8] = if need <= stack_row.len() {
        &mut stack_row[..need]
    } else {
        heap_row = vec![0u8; need];
        &mut heap_row
    };
    for y in 0..h {
        let from = (y / size) * size;
        let Some(src) = fb.row_slice(from as u32) else { continue };
        row.copy_from_slice(src);
        let Some(dst) = fb.row_slice_mut(y as u32) else { continue };
        for x in 0..w {
            let sx = ((x / size) * size) as usize;
            let slot = (x as usize) * 4;
            dst[slot..slot + 4].copy_from_slice(&row[sx * 4..sx * 4 + 4]);
        }
    }
}

/// `B_TRANSITION_BIG_POKEBALL`'s own frame (M736, src/battle_transition.c:
/// 905-1000): the ball's own tiles laid over the screen with the ROM's tilemap,
/// cross-faded with the field (`BLDALPHA_BLEND(blend2, blend1)`), its rows
/// shimmered horizontally (`SetSinWave(…, 132, amplitude, 160)` into
/// `REG_BG0HOFS`) and, at the end, everything outside the closing circle
/// blacked out (`SetCircularMask`).
///
/// Both per-scanline effects carry the one-row account M1008 measured on the
/// ROM's own frames: the shimmer of screen row `y` is the buffer's row `y - 1`
/// ([`firered_data::battle_transition::BigPokeballState::weave_shift`], 3.9 px
/// mean edge error against 36.4 px for row `y`) and the circle of row `y` is
/// the buffer's row `y - 1` too
/// ([`firered_data::battle_transition::BigPokeballState::circle_visible`],
/// 0.00 px against 0.52 px). Nothing is blacked out before the circle runs:
/// the DMA only starts feeding `REG_WIN0H` in `PatternWeave_CircularMask`, and
/// the ROM's own shimmer frames show the field (`masking`).
pub(super) fn big_pokeball(fb: &mut FrameBuffer, ball: &firered_data::battle_transition::BigPokeballState) {
    use firered_data::battle_transition as bt;
    let (eva, evb) = ball.alpha();
    let (w, h) = (fb.width() as i32, fb.height() as i32);
    let masking = ball.masking();
    let need = w as usize * 4;
    let mut stack_row = [0u8; 240 * 4];
    let mut heap_row;
    let row: &mut [u8] = if need <= stack_row.len() {
        &mut stack_row[..need]
    } else {
        heap_row = vec![0u8; need];
        &mut heap_row
    };
    for y in 0..h {
        // The shimmer is a per-row horizontal offset for the ball's own layer.
        let shift = ball.weave_shift(y as usize);
        // The circle's own window on this row (`SetCircularMask`'s chords),
        // and `None` — the whole row is the backdrop — outside it.
        let span = if masking { ball.circle_visible(y as usize) } else { None };
        let Some(src) = fb.row_slice(y as u32) else { continue };
        row.copy_from_slice(src);
        let Some(dst) = fb.row_slice_mut(y as u32) else { continue };
        for x in 0..w {
            let slot = (x as usize) * 4;
            if masking && !span.is_some_and(|(x1, x2)| x >= x1 && x < x2) {
                dst[slot..slot + 4].copy_from_slice(&[0, 0, 0, 0xFF]);
                continue;
            }
            // The ball's own pixel, its row shifted by the shimmer.
            let sx = x - shift;
            let mut ball_px = None;
            if (0..w).contains(&sx) {
                let cell = bt::big_pokeball_cell((sx / 8) as usize, (y / 8) as usize);
                if cell != 0 {
                    let tile = bt::big_pokeball_tile(cell);
                    let o = (((y % 8) * 8 + (sx % 8)) * 4) as usize;
                    if tile[o + 3] > 0 {
                        ball_px = Some([tile[o], tile[o + 1], tile[o + 2]]);
                    }
                }
            }
            // `BLDALPHA_BLEND(blend2, blend1)`: the ball's own coefficient
            // against the field's.
            let ball_px = ball_px.unwrap_or([0, 0, 0]);
            for c in 0..3 {
                let v = (ball_px[c] as i32 * eva + row[slot + c] as i32 * evb) / 16;
                dst[slot + c] = v.clamp(0, 255) as u8;
            }
            dst[slot + 3] = 0xFF;
        }
    }
}
