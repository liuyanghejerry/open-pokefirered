//! Sendout for single battles and field menus.

use super::*;

/// Which of the party-summary ball's four tiles a slot shows
/// (CreatePartyStatusSummarySprites adds 0..3 to the gfx pointer): the plain
/// ball, the empty slot, the statused ball and the fainted ball.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrayBall {
    Plain,
    Empty,
    Status,
    Fainted,
}

impl TrayBall {
    /// Tile index inside `ball_party_summary`.
    pub fn tile(self) -> usize {
        match self {
            TrayBall::Plain => 0,
            TrayBall::Empty => 1,
            TrayBall::Status => 2,
            TrayBall::Fainted => 3,
        }
    }
}

/// One party slot as the tray shows it: an empty slot past the party end is
/// `Empty` (HP_EMPTY_SLOT), 0 HP the fainted ball, a status the status ball.
pub(super) fn tray_ball(hp: u16, status: Option<&firered_data::StatusCondition>) -> TrayBall {
    if hp == 0 {
        TrayBall::Fainted
    } else if status.is_some_and(|s| !matches!(s, firered_data::StatusCondition::None)) {
        TrayBall::Status
    } else {
        TrayBall::Plain
    }
}

/// The six tray balls for a party (Cmd_drawpartystatussummary fills the
/// HpAndStatus array the tray reads).
pub(crate) fn tray_balls(party: &[firered_data::Mon]) -> Vec<TrayBall> {
    (0..6)
        .map(|i| match party.get(i) {
            Some(m) => tray_ball(m.hp, m.status.as_ref()),
            None => TrayBall::Empty,
        })
        .collect()
}

/// The battle-start party tray (battle_interface.c
/// CreatePartyStatusSummarySprites with isBattleStart): trainer battles open
/// with both sides' party balls sliding onto a tray — the balls from ±120 px
/// after 10 + 7*i frames, at 3, 6, 9, ... px/frame
/// (SpriteCB_PartySummaryBall_OnBattleStart), the tray itself from ±100 px at
/// 5 px/frame — then the intro ends and everything fades out over 32 frames
/// while sliding off (Task_HidePartyStatusSummary's BLDALPHA 16 -> 0 blend,
/// SpriteCB_PartySummaryBall_Exit).
pub struct PartyTray {
    /// The foe's tray row: 40 normally, **16** for a double battle's
    /// switch-in by the left foe (`CreatePartyStatusSummarySprites`,
    /// battle_interface.c:1096-1113: `if (!isSwitchingMons || !IsDoubleBattle())
    /// x = 104, y = 40; else x = 104, y = 16;` — the right-hand foe's own
    /// tray stays at 40).
    pub foe_bar_y: i32,
    /// Frames since the tray was created; the ROM's sprite timers count these.
    pub t: u32,
    /// Frame each side's hide started (the ROM hides a side's tray when that
    /// side's own send-out begins: `PlayerHandleIntroTrainerBallThrow` /
    /// `OpponentHandleIntroTrainerBallThrow` both call Task_HidePartyStatusSummary
    /// for the battler throwing, docs/regression-m449). 0 = player, 1 = foe.
    pub(super) hide_at: [Option<u32>; 2],
    /// Party slot → ball art, in slot order (the ROM reads gPlayerParty /
    /// gEnemyParty).
    pub player: Vec<TrayBall>,
    pub enemy: Vec<TrayBall>,
}

/// The intro's lead-in: the ROM draws the battler sprites first (both trainer
/// pictures slide in over 120 frames, `SpriteCB_TrainerSlideIn`) and only then
/// the party tray, the healthboxes and the greeting — the ROM's own frames have
/// the pictures settled at (48,48)/(144,8) the moment the tray appears
/// (docs/regression-m415). Our port compresses that into one timeline, so the
/// tray and the message wait this many frames.
pub(super) const INTRO_LEAD_FRAMES: u32 = 120;

/// The hide's blend runs 16 steps of two frames (BattleStart_1).
pub(super) const TRAY_FADE_FRAMES: u32 = 32;

/// The send-out's timeline (frames since the "Go! <mon>!" box went up), read
/// off the ROM's own frames one frame at a time (docs/regression-m420/449):
/// the trainer's back picture walks out over fifty frames (see
/// [`SEND_OUT_TRAINER_OUT`]), the ball leaves his hand and accelerates down onto
/// the mon's spot, pops open, the mon rises out of it in silhouette, the burst
/// whitens the field for ten frames, the mon materialises — blending from the
/// silhouette into its own colours over ten frames — and the intro fades to the
/// dark stage one step every six frames.
///
/// `PlayerHandleIntroTrainerBallThrow` (src/battle_controller_player.c:2709-2733)
/// snaps the portrait's own `x2` into `x` and hands it
/// `PlayerThrowBall_StartAnimLinearTranslation`: **Speed 50 frames**,
/// `sTransl_DestX = -40`. A 64x64 sprite's x is its centre, so that is a walk
/// from the portrait's (48) to fully off the left edge (-72) — 120 px at 2.4 a
/// frame — and `SpriteCB_FreePlayerSpriteLoadMonSprite` destroys the sprite when
/// the walk runs out. The ROM's own frames have it crossing the left edge
/// between t≈4 and 28 (M915), which is what this replaces: the port's own
/// 2 px x 32 frames reached only -64 and left the portrait half on screen for
/// the whole send-out.
pub(super) const SEND_OUT_TRAINER_OUT: u32 = 50;

/// The width that walk covers (see [`SEND_OUT_TRAINER_OUT`]).
pub(super) const SEND_OUT_TRAINER_WALK: i32 = 120;

/// The ball leaves the trainer's hand at (48, 70) — `SpriteCB_PlayerMonSendOut_1`
/// sets those before `InitAnimArcTranslation` — and lands on the aim point
/// [`sendout_ball_dest`] reads out of the battler coordinates, a few frames
/// before the release pops it open. The ROM's own frames have it in the air for
/// **43** frames (M913: the release's anchors — the white burst 14 frames later
/// and the mon's pink silhouette at s0401 — put the port's clock on s = t + 334,
/// and the ball's first frame is s0355).
pub(crate) const SEND_OUT_BALL_START: u32 = 34;

pub(crate) const SEND_OUT_BALL_END: u32 = 77;

/// The hand the ball leaves, straight off `Task_DoPokeballSendOutAnim`'s own
/// `x = 48; y = 70;` for `POKEBALL_PLAYER_SENDOUT` (src/pokeball.c:397-398).
pub(super) const SEND_OUT_BALL_FROM: (i32, i32) = (48, 70);

/// Where `SpriteCB_PlayerMonSendOut_1` aims the ball (src/pokeball.c:912-919):
/// `data[2] = GetBattlerSpriteCoord(sBattler, BATTLER_COORD_X_2)` and
/// `data[4] = GetBattlerSpriteCoord(sBattler, BATTLER_COORD_Y_PIC_OFFSET) + 24`.
/// X_2 is the player's own battler slot (`sBattlerCoords`, single battle,
/// src/battle_anim_mons.c:34) and `GetBattlerSpriteFinal_Y` is that slot's y
/// plus the species' back-picture `y_offset` plus the player side's own 8,
/// capped at the 64-tall picture's ceiling (src/battle_anim_mons.c:233-256).
/// M970's own frames pin it: the ROM's ball is upright and pixel-exact at
/// (48, 70) (48, 68) (49, 66) ... (54, 61) over f33..f40 — this aim point,
/// not the (68, 111) a blob read of the settled ball gave (M913).
pub(super) fn sendout_ball_dest(player_species: &str) -> (i32, i32) {
    let (coords, _) = firered_data::battle_bg::mon_coords(player_species);
    let centre_y = firered_data::battle_bg::PLAYER_LEFT_CENTER.1 + coords.back_y as i32 + 8;
    (
        firered_data::battle_bg::PLAYER_LEFT_CENTER.0,
        centre_y.min(SCREEN_H as i32 - firered_data::battle_bg::MON_CANVAS + 8) + 24,
    )
}

/// One frame of the send-out's ball through its own OAM matrix.
///
/// The ball's OAM is `ST_OAM_AFFINE_DOUBLE` (`sBallOamData`,
/// src/pokeball.c:91-106), so its 16x16 art turns about the sprite's own centre;
/// `ApplyAffineAnimFrameRelativeAndUpdateMatrix` accumulates the anim's rotation
/// in 8.8 and hands it to `ObjAffineSet`, whose matrix is `[cos, -sin; sin, cos]`
/// (src/sprite.c:1292-1302). The hardware samples the *source* texel at
/// `((A*dx + B*dy) >> 8, (C*dx + D*dy) >> 8)` about that centre, arithmetic
/// shift — the sampler M970 reproduced the ROM's own ball pixels with.
pub(super) fn draw_rolling_ball(
    fb: &mut FrameBuffer,
    cx: i32,
    cy: i32,
    kind: crate::ball_anim::BallKind,
    frame: usize,
    turns: u8,
    y_limit: i32,
) {
    use dotzuki_engine::render::Rgba;
    let art = firered_data::battle_balls::frame(kind.art_name(), frame);
    let w = firered_data::battle_balls::FRAME_W as i32;
    let y_lim = y_limit.min(SCREEN_H as i32);
    let cos = cos_scaled(turns, 256);
    let sin = sin_scaled(turns, 256);
    let (a, b, c) = (cos, -sin, sin);
    for j in -w / 2..w / 2 {
        let py = cy + j;
        if !(0..y_lim).contains(&py) {
            continue;
        }
        let mut u_acc = -(w / 2) * a + b * j;
        let mut v_acc = -(w / 2) * c + a * j;
        for i in -w / 2..w / 2 {
            let u = (u_acc >> 8) + w / 2;
            let v = (v_acc >> 8) + w / 2;
            u_acc += a;
            v_acc += c;
            if !(0..w).contains(&u) || !(0..w).contains(&v) {
                continue;
            }
            let o = ((v * w + u) * 4) as usize;
            if art[o + 3] == 0 {
                continue;
            }
            let px = cx + i;
            if (0..SCREEN_W as i32).contains(&px) {
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::new(art[o], art[o + 1], art[o + 2], 255),
                );
            }
        }
    }
}

/// The frame the player's throw itself sounds (`AnimTask_ThrowBallSpecial_PlaySfx`,
/// src/battle_anim_special.c:790-799): `PlaySE12WithPanning(SE_BALL_THROW, 0)`
/// fires once the trainer sprite's `animCmdIndex == 1` — the second command of
/// `sAnimCmd_Red_1`, i.e. the throw pose's own first hold. `BattleMainCB2`
/// animates the sprites before it runs the tasks (src/battle_main.c:1449-1453),
/// so that is the *same* frame the portrait shows the second pose — and M970
/// moved the portrait's own schedule one frame on (`t = 1` is the ROM's throw
/// frame), which moves this cue with it. A unit test pins the two together.
pub(super) const SEND_OUT_THROW_SE: u32 = 21;

/// `SpriteCB_PlayerMonSendOut_1`'s own `data[0] = 25`: the walk's frame count,
/// which `InitAnimArcTranslation` also turns into the phase step
/// (`data[6] = 0x8000 / 25`) — the arc's half turn is spread over exactly those
/// frames, and the three-fold slow motion stretches the wall clock to 43.
pub(crate) const SEND_OUT_BALL_SPEED: u32 = 25;

/// Where the ball lands (the mon's own spot) and pops open
/// (`SpriteCB_ReleaseMonFromBall`): the ROM's frames have it reach the spot
/// at t=63 and the release's open frame play from t=67 (docs/regression-m449).
///
/// **This is the frame the mon shows on, not the ROM's release frame**: the mon
/// only becomes visible on the release's *next* frame — `HandleBallAnimEnd`'s
/// first run clears its `invisible` (src/pokeball.c:846-862) — and the burst's
/// own task and the mon's climb are both anchored on the release frame itself,
/// which M971 pinned one frame earlier, at [`SEND_OUT_BALL_OPEN`].
pub(crate) const SEND_OUT_RELEASE: u32 = 80;

/// The ROM's own release frame: `SpriteCB_ReleaseMonFromBall` runs the ball's
/// opening anim, `AnimateBallOpenParticles` and `LaunchBallFadeMonTask` in one
/// callback (src/pokeball.c:763-771), and the mon's own appear-and-climb is
/// anchored here rather than on the frame the mon shows.
///
/// M971 measured it off the ROM's own frames: the mon's first visible frame
/// carries the accumulator `0x28 + 0x12*2` and `y2 = 14`, i.e. the climb's
/// counter starts on the release frame itself and the affine accumulator one
/// step further on (see [`sendout_emergence`] and [`SEND_OUT_EMERGE_LEAD`]) —
/// so the release is exactly one frame before the mon's first frame, which the
/// port's own clock calls [`SEND_OUT_RELEASE`]. The burst's own task is
/// anchored here too, but the ROM's machine holds its sprite layer for one
/// frame right after it, so the port keeps that call one frame late (see the
/// call site in `draw`).
pub(crate) const SEND_OUT_BALL_OPEN: u32 = SEND_OUT_RELEASE - 1;

/// The wash's *plateau*: M928 counted the ROM's pure-white pixels frame by
/// frame and they run **f93..f101** (nine frames), which is also where the
/// silhouette's blend first moves (M930: the two are adjacent).
pub(crate) const SEND_OUT_FLASH: u32 = 94;

/// The send-out's white wash is a *palette fade*, not a paint: M928 read the
/// ROM's own frames and the field's pixels step 1 (5-bit) every ~2 frames for
/// about sixteen, hold at white for nine, then step back. The anchors below
/// are the measured ones (the fade factor 0..16): 0 at t=78, 16 on t=93..101,
/// 0 again at t=114.
pub(super) const BURST_UP: (u32, u32) = (79, 94);

pub(super) const BURST_HOLD: (u32, u32) = (94, 102);

pub(super) const BURST_DOWN: (u32, u32) = (102, 116);

/// The white wash's blend factor (0..16) at `t` of the send-out clock, `None`
/// while it is not up at all.
/// M963: the ROM's coefficient moves **two units every two frames**, not one a
/// frame.  Solved frame by frame off the battle field's own stripes (rows 1..3
/// read 5-bit 22 before the wash, rows 5..7 read 24: the per-pixel sets of `y`
/// that reproduce `c + (31-c)*y/16` intersect to a single value): the ROM reads
/// 2,2,4,4,...,14,14 over its t=80..93, holds 16 for the nine white frames
/// (M928's count, t=94..102), then 14,14,12,12,...,2,2 (t=103..116).  The old
/// 1-a-frame ramps sit one step off on every other frame of both ramps
/// (docs/regression-m963).
pub(super) fn burst_fade(t: u32) -> Option<u32> {
    if t < BURST_UP.0 || t > BURST_DOWN.1 {
        return None;
    }
    if t <= BURST_UP.1 {
        return Some(((t - BURST_UP.0 + 1) / 2) * 2);
    }
    if t <= BURST_HOLD.1 {
        return Some(16);
    }
    Some(((BURST_DOWN.1 + 2 - t) / 2) * 2)
}

/// One BG pixel through the wash: the ROM's `c + (target - c) * y / 16` in the
/// 5-bit domain, truncated (`BeginNormalPaletteFade` toward `RGB_WHITE`).
pub(super) fn burst_pixel(v: u8, y: u32) -> u8 {
    let c5 = (v >> 3) as u32;
    let n5 = c5 + ((31 - c5) * y) / 16;
    ((n5 << 3) | (n5 >> 2)) as u8
}

pub(crate) const SEND_OUT_FLASH_LEN: u32 = 9;

/// The healthboxes start sliding in while the burst is still up — the ROM's
/// leading edge covers 5 px a frame from t=84 (docs/regression-m421).
pub(super) const SEND_OUT_BOX_IN: u32 = 95;

/// The silhouette→colours blend (`LaunchBallFadeMonTask`'s pink followed by
/// `Task_FadeMon_ToNormal`): M930 read a body pixel of the player's mon frame
/// by frame and the blend runs **sixteen** frames — 1/16 at f102 through 16/16
/// at f117 — not the ten this had. `SEND_OUT_MATERIALIZE` is the frame *before*
/// the first step (the blend is `(t - start) * 16 / LEN`).
pub(crate) const SEND_OUT_MATERIALIZE: u32 = 102;

pub(crate) const SEND_OUT_MATERIALIZE_LEN: u32 = 16;

/// The one frame the ROM's *display* repeats: the whole screen is byte-identical
/// across its f93 and f94 (measured twice, M965 and again for M1005), and a
/// sprite-table probe reads every sprite's x/y, x2/y2, callback and invisibility
/// bit unchanged across it while the task-driven healthbox slide starts on it —
/// so the sprite layer's own clock steps one frame *late* from there on. Its
/// cause is only suspected in the ROM's code (a graphics load overrunning the
/// frame budget: the healthbox's own art, whose slide `SEND_OUT_BOX_IN` starts
/// one frame later — the same shape as the invisible f77/f78 duplicate right
/// before the ball's opening frame is loaded), which is why M965/M971 left the
/// port's clocks alone. The port's other sprite animations are read off the
/// ROM's *displayed* frames, so they already carry the skip; the burst's
/// particles are the one clock derived from the ROM's code, and they take it
/// here.
///
/// The value is in **this clock** (`sendout_t`), which runs one past the ROM's
/// own frame index throughout the send-out (the scene's captures put
/// `sendout_t = i + 1` on the ROM's `f{i}`, measured with a `sendout_t` read at
/// every capture — `/tmp/m1005/probe/sendout_t.py`): the ROM's f93 and f94 are
/// the port's t=94 and t=95, so 95 is where the clock stops advancing.
///
/// M1005 re-measured both halves against the ROM's own frames: the particles'
/// code anchor ([`SEND_OUT_RELEASE`]) with this hold is 0 px on **every** frame
/// they show on, f79 through f118 — where either half alone is 1745 px
/// (f94..f118) or 226 px (f87..f93) out.
pub(super) const SEND_OUT_DISPLAY_HOLD: u32 = 95;

/// The burst's own clock at `t` of the send-out: the ROM's machine repeats one
/// frame at [`SEND_OUT_DISPLAY_HOLD`], so the particles' step for it never
/// happens (see that constant).
pub(super) fn sendout_sprite_clock(t: u32) -> u32 {
    if t >= SEND_OUT_DISPLAY_HOLD {
        t - 1
    } else {
        t
    }
}

/// The intro's fade to the dark stage. M925 re-read the ROM's own frames
/// against the port's whole send-out (docs/regression-m921's per-frame shots):
/// the first step is *seen* on the ROM's f129 and each of the **four** steps
/// holds **six** frames. Mating the BG's own step (the backdrop, which is what
/// a whole-framebuffer wash lands on) puts the constant at 123; the OBJ half
/// runs one frame behind it (`SEND_OUT_DARK_OBJ_LAG`), the same rule the
/// registration screen's fade documents at the top of `draw`.
pub(super) const SEND_OUT_DARK_START: u32 = 123;

pub(super) const SEND_OUT_DARK_STEP: u32 = 6;

pub(super) const SEND_OUT_DARK_STEPS: u32 = 4;

/// How many frames the OBJ half trails the BG half by (M925's own frame-by-frame
/// read: the BG patches step on 128/134/140/146, a sprite pixel on
/// 129/135/141/147 — the same "BG first" order the Nidoran flash's banks show,
/// docs/regression-m910).
pub(super) const SEND_OUT_DARK_OBJ_LAG: u32 = 1;

/// The frame the ROM erases its battle message window on. M927 measured it
/// off the port's own whole-timeline shots: the frames change from the gold
/// battle box to the field's standard window (light-blue frame, white fill,
/// none of the line's text) on **f154**, six frames before the action menu's
/// own window — the window graphic is being swapped, and the message window's
/// palette (the one the dark stage leaves alone) is gone with it.
pub(super) const SEND_OUT_BOX_CLEAR: u32 = 155;

/// The battle textbox's own top edge: the dark stage leaves the box's palette
/// alone (the ROM fades *every* palette but the message window's), so the wash
/// covers the play area's 0..112 rows only.
pub(super) const SEND_OUT_DARK_ROWS: u32 = 112;

/// The first battle's voiceover line: `gText_ForPetesSake`'s opening page
/// (src/battle_message.c:507), which the ROM's `BATTLE_TYPE_FIRST_BATTLE`
/// controller puts on its window the frame that window's graphic appears
/// (`PrintOakText_ForPetesSake` state 1 draws the frame,
/// `BtlCtrl_DrawVoiceoverMessageFrame`, src/battle_controller_oak_old_man.c:
/// 2238; state 2 prints this string, :652-653).
pub(super) const VOICEOVER_LINES: [&str; 2] = ["OAK: Oh, for Pete's sake…", "So pushy, as always."];

/// Oak's first-battle controller replaces the battle message window with
/// `B_WIN_OAK_OLD_MAN` after its dark stage. Ordinary battle openings retain
/// their battle window; callers must pass the encounter's tutorial gate.
pub(crate) fn intro_box_cleared(sendout_t: Option<u32>, tutorial_intro: bool) -> bool {
    tutorial_intro && sendout_t.is_some_and(|t| t >= SEND_OUT_BOX_CLEAR)
}

/// How much of the voiceover page is on screen `t` send-out frames in.
///
/// The line's first character reaches the screen on the same frame as the
/// window's own graphic (the ROM's `PrintOakText_ForPetesSake` draws the frame
/// and then puts the string on the window in two consecutive states, :643-653,
/// and both land together in the frame the port's swap is pinned to), and one
/// more character follows every `per_char` frames — measured off the ROM's own
/// frames of this send-out: "O" on f154 (the swap frame, M927's own), "OA" on
/// f158, "OAK" on f162, "OAK:" on f166, and "OAK: O" on f174, the two beats
/// between the last two being the invisible space and the "O" after it. The
/// port's `glyphs_revealed` counts one character per
/// `per_char` frames *after* its message is set, so this counter starts
/// `per_char` frames in.
pub(super) fn voiceover_revealed(t: u32, per: u32) -> usize {
    let lines: [String; 2] = [VOICEOVER_LINES[0].into(), VOICEOVER_LINES[1].into()];
    crate::game::glyphs_revealed(
        &lines,
        per + t.saturating_sub(SEND_OUT_BOX_CLEAR),
        per,
    )
}

/// Oak's tutorial-intro darkening: `8` means unfaded. The BG half (`bank` 0)
/// leads the OBJ half (`bank` 1) by `SEND_OUT_DARK_OBJ_LAG` frames.
pub(super) fn dark_stage_keep(sendout_t: Option<u32>, tutorial_intro: bool, bank: u32) -> u32 {
    if !tutorial_intro {
        return 8;
    }
    let Some(t) = sendout_t else { return 8 };
    let start = SEND_OUT_DARK_START + bank * SEND_OUT_DARK_OBJ_LAG;
    if t < start {
        return 8;
    }
    let step = ((t - start) / SEND_OUT_DARK_STEP).min(SEND_OUT_DARK_STEPS);
    8 - step
}

/// One pixel through the dark stage: `c * keep / 8` in the ROM's 5-bit domain
/// (the GBA's `(c << 3) | (c >> 2)` round trip), *truncated* like the hardware —
/// M925's four steps take a 5-bit 10/13/11 pixel to 8/11/9, 7/9/8, 6/8/6 and
/// 5/6/5, which only truncation reproduces.
pub(super) fn darken_pixel(v: u8, keep: u32) -> u8 {
    let c5 = (v >> 3) as u32;
    let n5 = c5 * keep / 8;
    ((n5 << 3) | (n5 >> 2)) as u8
}

/// The dark stage's BG half over the play area's `rows` rows.
pub(super) fn darken_play_area(fb: &mut FrameBuffer, rows: u32, keep: u32) {
    for y in 0..rows {
        for x in 0..SCREEN_W as u32 {
            if let Some(c) = fb.get_pixel(x, y) {
                fb.set_pixel(
                    x,
                    y,
                    Rgba::new(
                        darken_pixel(c.r, keep),
                        darken_pixel(c.g, keep),
                        darken_pixel(c.b, keep),
                        255,
                    ),
                );
            }
        }
    }
}

/// The timeline is done: the next press opens the action menu.
pub(crate) const SEND_OUT_LEN: u32 = 160;

/// "Go! <mon>!" types out first: the ROM's script starts the throw about
/// **eighteen** frames after the last character lands (its box is full and
/// still for ~18 frames before the trainer moves).
///
/// M921 checked this against the whole send-out, frame by frame, and it is the
/// knob that places the port's *animation start*: with 18, the trainer's band
/// first changes on the same absolute frame as the ROM's (measured by shooting
/// both sides' frames from 40 before the throw; docs/regression-m921 §2), and
/// every frame after that is content-identical. The ROM's own beat from its
/// last typed character to its first moving frame is *six* — its "Go! <mon>!"
/// is prepared by the battle script, not by the player's press, so the port's
/// bigger lead here stands in for the frames the port's press-driven line
/// spends waiting (see docs/regression-m920 §3, M922).
pub(crate) const SEND_OUT_LEAD: u32 = 18;

/// The foe's send-out is the ROM's *other* path (`SpriteCB_OpponentMonSendOut`,
/// src/pokeball.c): no throw at all. Its ball appears on the mon's spot two
/// frames into the throw, holds closed for sixteen frames, plays the sheet's
/// opening frame and then the lid-off shell, and the mon rises out of it —
/// the ROM's frames run the same release-to-flash cadence as the player's
/// (docs/regression-m449): the burst takes over fourteen frames later and the
/// colours come in twenty-four frames later.
pub(crate) const FOE_BALL_APPEAR: u32 = 2;

pub(crate) const FOE_BALL_OPEN: u32 = 18;

/// The first frame the ball is **gone** (`SpriteCB_ReleasedMonFlyOut`'s
/// `invisible = TRUE`): the release animation's two frames hold five and *six*
/// frames — `ANIMCMD_END` leaves the last art up for the frame it is read on,
/// and the callback runs before `AnimateSprite`, so the lid-off shell shows
/// through `FOE_BALL_OPEN + 10` = 28. The ROM's own frames read 38 reds there
/// and 0 at 29 (M912, docs/regression-m912).
pub(crate) const FOE_BALL_GONE: u32 = 29;

pub(crate) const FOE_FLASH: u32 = 33;

pub(crate) const FOE_FLASH_LEN: u32 = 10;

pub(crate) const FOE_MATERIALIZE: u32 = 42;

/// The foe's box slides in during its burst, like the player's (t=39 of the
/// ROM's frames, docs/regression-m449).
pub(super) const FOE_BOX_IN: u32 = 39;

/// The mon's emergence from the ball (`SpriteCB_ReleaseMonFromBall`'s
/// `BATTLER_AFFINE_EMERGE` plus the 0x1000 y2 climb): `(scale, pixels low)`
/// for a frame `t` of a throw whose **release** — the ball's own open frame —
/// is `release`. The ROM starts the mon at 40/256 of its size sixteen pixels
/// below its place and grows it 18/256 a frame for twelve frames while it
/// climbs 288/256 px a frame.
///
/// (`release` is the ROM's `SpriteCB_ReleaseMonFromBall` frame, src/pokeball.c:
/// 763-771 — not the frame the mon itself shows on: the climb's `y2` starts
/// ticking in `HandleBallAnimEnd`, whose first run is the frame after, where it
/// also clears the mon's `invisible` (`y2 = (0x1000 - 288) >> 8 = 14`, src/
/// pokeball.c:846-862). `BATTLER_AFFINE_EMERGE`'s accumulator reads one step
/// further on than this climb — see `SEND_OUT_EMERGE_LEAD`.)
pub(crate) fn sendout_emergence(t: u32, release: u32) -> Option<(f32, i32)> {
    let f = t.checked_sub(release)?;
    let scale = (40 + 18 * f.min(12)) as f32 / 256.0;
    let rise = (0x1000i32 - 288 * f as i32).max(0) / 256;
    Some((scale, rise))
}

/// The player's send-out ball's own flight (`InitAnimArcTranslation` +
/// `TranslateAnimHorizontalArc`, src/battle_anim_mons.c:757-782, driven by
/// `SpriteCB_PlayerMonSendOut_2`, src/pokeball.c:912-965): a **linear**
/// sub-pixel walk from the trainer's hand to the mon's spot with a half-sine
/// arc laid on top of it (`data[5] = -30`), plus a three-fold **slow motion**
/// while the phase's high byte is in `[35, 80)`.
///
/// The walk's direction rides in bit 0 of each step (`InitAnimLinearTranslation`
/// ORs 1 in for a negative delta) and `AnimTranslateLinear` re-derives `x2`/`y2`
/// from the accumulator every frame, so the arc is an *offset*, not a velocity.
/// `data[6] = 0x8000 / Speed` is both the phase step and — because
/// `#define sBattler data[6]` (src/pokeball.c:347) — the `sBattler` the slow
/// motion advances the phase by. `frame` counts the frames since the ball
/// appeared; the walk is finished once its counter runs out (the ROM's own
/// flight is 42 frames, M913).
pub(crate) fn ball_throw_pos(
    start: (i32, i32),
    dest: (i32, i32),
    speed: u32,
    frame: u32,
) -> (i32, i32) {
    ball_throw_pose(start, dest, speed, frame).0
}

/// The same walk, with the ball's own **spin** — `(centre, rotation)`, the
/// rotation in 256ths of a turn.
///
/// `SpriteCB_PlayerMonSendOut_2` starts `sAffineAnim_BallRotate_4`
/// (`AFFINEANIMCMD_FRAME(0, 0, 25, 1)` + `JUMP(0)`, src/pokeball.c:187-191, a
/// turn of 25/256 every frame, forever) inside its slow-motion branch, behind
/// the gate `(sprite->oam.affineParam & 0xFF00) == 0` — true on the hang's
/// *first* frame and never again, since each frame of the hang adds `0x100` to
/// that counter (src/pokeball.c:926-947). So the ball leaves the hand upright
/// and turns from the moment the phase's high byte reaches 35: the ROM's own
/// frames read 0 through f40, then 25, 50, 75, ... wrapped at 256, from f41 —
/// the hang's first frame (M970 reproduced every one of those frames' ball
/// pixels exactly, spin included).
pub(super) fn ball_throw_pose(
    start: (i32, i32),
    dest: (i32, i32),
    speed: u32,
    frame: u32,
) -> ((i32, i32), u8) {
    let speed = speed.max(1) as i32;
    let step = |delta: i32| {
        let d = (delta.abs() << 8) / speed;
        if delta < 0 {
            d | 1
        } else {
            d & !1
        }
    };
    let (mut vx, mut vy) = (step(dest.0 - start.0), step(dest.1 - start.1));
    let (mut ax, mut ay) = (0i32, 0i32);
    let mut left = speed;
    let phase_step = 0x8000 / speed;
    let mut phase = 0i32;
    let mut slow = 0i32;
    let mut spinning = false;
    let mut spin = 0u32;
    let mut pos = start;
    for _ in 0..frame {
        if left <= 0 {
            break;
        }
        let idx = ((phase >> 8) & 0xFF) as u8;
        let hang = (35..80).contains(&idx);
        // the gate: the anim starts on the hang's first frame
        // (`BeginAffineAnim` applies its first command as it starts,
        // src/sprite.c:1218-1237, so that frame's own 25 lands with it) and
        // then turns every frame, hang or no hang (M970's frames read 25 a
        // frame all the way to the landing at f74)
        spinning |= hang;
        if spinning {
            spin += 1;
        }
        if hang {
            if slow == 0 {
                vx = ((vx / 3) & !1) | (vx & 1);
                vy = ((vy / 3) & !1) | (vy & 1);
            }
            let keep = left;
            ax += vx;
            ay += vy;
            let x2 = if vx & 1 != 0 { -(ax >> 8) } else { ax >> 8 };
            let mut y2 = if vy & 1 != 0 { -(ay >> 8) } else { ay >> 8 };
            phase += phase_step / 3;
            y2 += sin_scaled(((phase >> 8) & 0xFF) as u8, -30);
            slow += 1;
            left = if slow % 3 != 0 { keep } else { keep - 1 };
            if ((phase >> 8) & 0xFF) >= 80 {
                vx = ((vx * 3) & !1) | (vx & 1);
                vy = ((vy * 3) & !1) | (vy & 1);
            }
            pos = (start.0 + x2, start.1 + y2);
        } else {
            ax += vx;
            ay += vy;
            let x2 = if vx & 1 != 0 { -(ax >> 8) } else { ax >> 8 };
            let mut y2 = if vy & 1 != 0 { -(ay >> 8) } else { ay >> 8 };
            phase += phase_step;
            y2 += sin_scaled(((phase >> 8) & 0xFF) as u8, -30);
            left -= 1;
            pos = (start.0 + x2, start.1 + y2);
        }
    }
    (pos, ((25 * spin) % 256) as u8)
}

/// `sendout_emergence`'s scale as the affine accumulator's own integer
/// (`sAffineAnimStates`' `xScale`) — the value `ConvertScaleParam` turns into
/// the OAM matrix `0x10000 / m`.
///
/// `sAffineAnim_Battler_Emerge` (`AFFINEANIMCMD_FRAME(0x28, 0x28, 0, 0)` then
/// `(0x12, 0x12, 0, 12)`, src/data.c:124-129) puts `0x28` up when the anim
/// starts and adds `0x12` a frame for twelve — the twelve steps land exactly on
/// `0x100`. `t = release` is the frame the accumulator holds that opening
/// `0x28`; the ROM's own frames read one step further on than that (see
/// [`SEND_OUT_EMERGE_LEAD`]).
pub(crate) fn sendout_emerge_scale(t: u32, release: u32) -> Option<i32> {
    let f = t.checked_sub(release)?;
    Some(0x28 + 0x12 * f.min(12) as i32)
}

/// `BATTLER_AFFINE_EMERGE`'s accumulator runs one step **ahead** of the climb
/// `sendout_emergence` gives (`0x28` where the climb is still at its opening
/// value), and the ROM's own frames say so directly: on the mon's first visible
/// frame — the release's next — the accumulator reads `0x28 + 0x12*2`, not
/// `0x28 + 0x12` (M971: the silhouette fitted against the mon's own art through
/// the hardware's affine box, pixel-exact on f79..f86 and the only candidate
/// that fits). The release frame itself is where the extra step comes from:
/// `SpriteCB_ReleaseMonFromBall` both starts the anim and then runs an
/// `AnimateSprite` on the mon (src/pokeball.c:824-825), so that frame applies
/// the opening absolute value *and* the first relative one, while the climb's
/// own counter only starts on the frame after it (src/pokeball.c:846-862).
/// The ROM's own sprite table says the two land in that order: a dump of
/// `gSprites` at the release (a sprite-table probe over mgba's Lua) has the
/// ball's slot one **below** the mon's — 5 and 6, with the 16 burst particles
/// from 7 up — so the ball's callback, which starts the anim and calls
/// `AnimateSprite` once itself, runs before the mon's own pass in that frame.
///
/// The single battle's player's send-out reads its scale through this lead; the
/// foe's own path (and the double battle's copy of it, whose test pins the
/// un-led curve) is not covered by any captured scene yet, so it is left on
/// `sendout_emerge_scale` as it is.
pub(super) const SEND_OUT_EMERGE_LEAD: u32 = 1;

/// One affine-scaled 64x64 mon picture, sampled the way the hardware does:
/// with the OAM matrix at `pa = 0x10000 / m` (`ConvertScaleParam`), every screen
/// pixel of the sprite's (double-size) box reads
/// `((px - centre) * pa >> 8) + 32` — the arithmetic shift floors, negatives
/// included, and the box is 128 wide with the source's own centre (32) at its
/// middle. `m` is the accumulator in 256ths (0x100 is 1:1). `paint` turns one
/// art texel into its screen colour: the battle's silhouette/materialise mix
/// and the intro's white flash differ, the geometry does not.
///
/// The naive `size = 64 * m / 256` + `px / scale` resample this replaces is
/// **off by a column** (the hardware shows `floor(8192 / pa) + ceil(8192 / pa)`
/// of them, which is not `floor(64 * m / 256)`) and reads a half texel either
/// side — measured against the ROM's own frames in docs/regression-m910.
///
/// `rot` is `SetSpriteRotScale`'s own rotation (the ROM's 1/65536 turn, the
/// high byte the only part the hardware reads) when a move script has tilted
/// this picture — the matrix is then the rotation composed with the scale,
/// both in 8.8 ([`mon_affine_matrix`]); `None` is the diagonal scale alone, the
/// matrix this has always drawn (M1029).
#[derive(Clone, Copy)]
pub(crate) enum MonArt<'a> {
    Rgba(&'a [u8]),
    Packed(&'a firered_data::packed_rgba::PackedRgba),
    FaintRows(&'a firered_data::packed_rgba::PackedRgba, usize),
}

impl MonArt<'_> {
    #[inline(always)]
    pub(crate) fn pixel_at(self, u: usize, v: usize) -> [u8; 4] {
        let idx = v * 64 + u;
        match self {
            Self::Rgba(art) => {
                let i = idx * 4;
                [art[i], art[i + 1], art[i + 2], art[i + 3]]
            }
            Self::Packed(packed) => packed.rgba_at(idx),
            Self::FaintRows(packed, max_y) => {
                if v >= max_y {
                    [0, 0, 0, 0]
                } else {
                    packed.rgba_at(idx)
                }
            }
        }
    }
}

pub(crate) fn blit_affine_mon(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: i32,
    rot: Option<i32>,
    art: &[u8],
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    blit_affine_mon_src(fb, cx, cy, m, rot, MonArt::Rgba(art), paint);
}

pub(crate) fn blit_affine_mon_src(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: i32,
    rot: Option<i32>,
    art: MonArt<'_>,
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    let pa = 65_536 / m.max(1);
    let matrix = rot.map_or((pa, 0, 0, pa), |rot| mon_affine_matrix(m, rot as u16));
    blit_affine_mon_matrix_src(fb, cx, cy, matrix, art, paint);
}

/// The same box sampled through a **full** OAM matrix `(a, b, c, d)` in 8.8
/// rather than the diagonal scale alone — what `SetSpriteRotScale`'s rotation
/// asks the hardware for.  A screen pixel at `(dx, dy)` from the box's centre
/// reads the sheet at `((a*dx + b*dy) >> 8) + 32` / `((c*dx + d*dy) >> 8) + 32`
/// (the arithmetic shift floors, negatives included) — the sampling
/// `draw_anim_sprite_blended` already uses for a sprite's own rotation, here on
/// the double-size box a battler's picture gets (M1029).
pub(crate) fn blit_affine_mon_alpha(
    fb:&mut dotzuki_engine::render::FrameBuffer,cx:i32,cy:i32,m:i32,rot:Option<i32>,art:&[u8],alpha:u8,
    paint:impl Fn(u8,u8,u8)->Rgba,
) {
    blit_affine_mon_alpha_src(fb, cx, cy, m, rot, MonArt::Rgba(art), alpha, paint);
}

pub(crate) fn blit_affine_mon_alpha_src(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: i32,
    rot: Option<i32>,
    art: MonArt<'_>,
    alpha: u8,
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    let pa = 65_536 / m.max(1);
    let matrix = rot.map_or((pa, 0, 0, pa), |r| mon_affine_matrix(m, r as u16));
    blit_affine_mon_matrix_alpha_src(fb, cx, cy, matrix, art, alpha, paint);
}

pub(crate) fn blit_affine_mon_matrix(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: (i32, i32, i32, i32),
    art: &[u8],
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    blit_affine_mon_matrix_src(fb, cx, cy, m, MonArt::Rgba(art), paint);
}

pub(crate) fn blit_affine_mon_matrix_src(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: (i32, i32, i32, i32),
    art: MonArt<'_>,
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    blit_affine_mon_matrix_alpha_src(fb, cx, cy, m, art, 16, paint);
}

pub(crate) fn blit_affine_mon_matrix_alpha(
    fb:&mut dotzuki_engine::render::FrameBuffer,cx:i32,cy:i32,m:(i32,i32,i32,i32),art:&[u8],alpha:u8,
    paint:impl Fn(u8,u8,u8)->Rgba,
) {
    blit_affine_mon_matrix_alpha_src(fb, cx, cy, m, MonArt::Rgba(art), alpha, paint);
}

pub(crate) fn blit_affine_mon_matrix_alpha_src(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: (i32, i32, i32, i32),
    art: MonArt<'_>,
    alpha: u8,
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    blit_affine_mon_matrix_alpha_src_clipped(fb, cx, cy, m, art, alpha, SCREEN_H, paint);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn blit_affine_mon_matrix_alpha_src_clipped(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: (i32, i32, i32, i32),
    art: MonArt<'_>,
    alpha: u8,
    y_limit: i32,
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    blit_affine_mon_blended(fb, cx, cy, m, art, (alpha.min(16), 16u8.saturating_sub(alpha)), y_limit, paint);
}

/// BLDALPHA stores two independent coefficients. During Dream Eater the
/// last scaled frame uses 12/8 over a moving copy of the same battler.
#[allow(clippy::too_many_arguments)]
pub(crate) fn blit_affine_mon_blended(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    m: (i32, i32, i32, i32),
    art: MonArt<'_>,
    (alpha, background): (u8, u8),
    y_limit: i32,
    paint: impl Fn(u8, u8, u8) -> Rgba,
) {
    if (alpha == 0 && background == 16) || y_limit <= 0 {
        return;
    }
    let y_max = y_limit.min(fb.height as i32).min(SCREEN_H);
    let fb_w = fb.width as usize;
    let opaque = alpha >= 16 && background == 0;
    let fast_direct = fb_w == SCREEN_W as usize && fb.height >= y_max as u32 && opaque;
    if fast_direct {
        match art {
            MonArt::Packed(packed) => {
                if packed.blit_affine_64x64_to_fb(
                    &mut fb.data,
                    fb_w,
                    y_max,
                    cx,
                    cy,
                    m,
                    64,
                    |px| {
                        let fg = paint(px[0], px[1], px[2]);
                        u32::from_le_bytes([fg.r, fg.g, fg.b, 255])
                    },
                ) {
                    return;
                }
            }
            MonArt::FaintRows(packed, max_y) => {
                if max_y == 0 {
                    return;
                }
                if packed.blit_affine_64x64_to_fb(
                    &mut fb.data,
                    fb_w,
                    y_max,
                    cx,
                    cy,
                    m,
                    max_y,
                    |px| {
                        let fg = paint(px[0], px[1], px[2]);
                        u32::from_le_bytes([fg.r, fg.g, fg.b, 255])
                    },
                ) {
                    return;
                }
            }
            MonArt::Rgba(_) => {}
        }
    }
    for dy in -64..64 {
        let y = cy + dy;
        if y < 0 || y >= y_max {
            continue;
        }
        for dx in -64..64 {
            let x = cx + dx;
            if !(0..SCREEN_W).contains(&x) {
                continue;
            }
            let u = ((m.0 * dx + m.1 * dy) >> 8) + 32;
            if !(0..64).contains(&u) {
                continue;
            }
            let v = ((m.2 * dx + m.3 * dy) >> 8) + 32;
            if !(0..64).contains(&v) {
                continue;
            }
            let px = art.pixel_at(u as usize, v as usize);
            if px[3] == 0 {
                continue;
            }
            let fg = paint(px[0], px[1], px[2]);
            if fast_direct {
                let d = (y as usize * fb_w + x as usize) * 4;
                fb.data[d..d + 4].copy_from_slice(&[fg.r, fg.g, fg.b, 255]);
            } else {
                let color = if opaque {
                    fg
                } else {
                    let bg = fb.get_pixel(x as u32, y as u32).unwrap_or(Rgba::BLACK);
                    // Affine battlers and animation OBJs pass through the
                    // same hardware blend, including the 5-bit expansion.
                    let fg = super::animation_render::expand5(fg);
                    let bg = super::animation_render::expand5(bg);
                    let mix = |a, b| super::animation_render::blend_alpha(
                        a, b, u32::from(alpha), u32::from(background));
                    Rgba::rgb(mix(fg.r, bg.r), mix(fg.g, bg.g), mix(fg.b, bg.b))
                };
                fb.set_pixel(x as u32, y as u32, color);
            }
        }
    }
}

/// The silhouette colour the mon blends out of — the ROM's frames read
/// (255,181,247) while the mon rises out of the ball, and the materialise
/// blends on from there (docs/regression-m449).
pub(crate) const SEND_OUT_PINK: (u8, u8, u8) = (255, 181, 247);

impl PartyTray {
    pub(crate) fn new(player: Vec<TrayBall>, enemy: Vec<TrayBall>) -> Self {
        Self::with_foe_row(player, enemy, 40)
    }

    /// A tray with the foe's row placed explicitly: the double battle's
    /// switch-in puts it 24 px higher (`foe_bar_y`).
    pub(crate) fn with_foe_row(player: Vec<TrayBall>, enemy: Vec<TrayBall>, foe_bar_y: i32) -> Self {
        Self { t: 0, hide_at: [None, None], player, enemy, foe_bar_y }
    }

    /// Start one side's fade-out (idempotent): 0 = the player's tray, 1 = the
    /// foe's.
    pub fn hide(&mut self, side: usize) {
        if self.hide_at[side].is_none() {
            self.hide_at[side] = Some(self.t);
        }
    }

    /// A side's blend weight: 16 while its tray is up, then the ROM's own
    /// fade — `Task_HidePartyStatusSummary_BattleStart_1` (src/battle_interface.c)
    /// steps the blend weight **every other frame**
    /// (`if ((gTasks[taskId].tTimer++ % 2) == 0)`) from 16 down to 0 with
    /// `BLDALPHA_BLEND(w, 16 - w)`, so each step is *held for two frames* and
    /// the whole fade is 16 steps x 2 = the same 32 frames. M921 measured the
    /// port's old per-frame ramp as ~340 px of residual on every odd frame of
    /// the send-out's first twenty (docs/regression-m921 §4).
    ///
    /// M970 solved the weight out of the ROM's own tray pixels frame by frame
    /// (the sets that fit the whole row intersect to one value): 16, 15, 15,
    /// 14, 14, … from f0 on — this `(over + 1) / 2`, with `over` the frames
    /// since the hide.
    pub fn weight(&self, side: usize) -> u32 {
        match self.hide_at[side] {
            None => 16,
            Some(h) => 16u32.saturating_sub((self.t.saturating_sub(h) + 1) / 2),
        }
    }

    /// The same weight as the fraction the tray's own sprites are mixed with.
    pub fn alpha(&self, side: usize) -> f32 {
        self.weight(side) as f32 / 16.0
    }

    /// The tray is dropped once both sides' fades have run out.
    pub fn finished(&self) -> bool {
        self.hide_at
            .iter()
            .all(|h| h.is_some_and(|h| self.t.saturating_sub(h) >= TRAY_FADE_FRAMES + 2))
    }
}

/// One ball's sub-pixel offset (sprite x2) while sliding in: the ROM's
/// OnBattleStart callback holds for `delay` frames, then adds 56/frame to the
/// speed and moves by speed>>4 (3, 6, 9, ... px), clamped once it lands. The
/// balls start 120 px off the tray's edge — to the right on the player's side,
/// to the left on the foe's (CreatePartyStatusSummarySprites' `x2 = 120`).
pub(super) fn tray_ball_x2(t: u32, delay: u32, is_opponent: bool) -> i32 {
    let (mut x2, step) = if is_opponent { (-120, 1) } else { (120, -1) };
    if t <= delay {
        return x2;
    }
    let mut speed: u32 = 0;
    for _ in 0..(t - delay) {
        speed = (speed + 56) & 0xFFF0;
        x2 += step * (speed as i32 / 16);
        if step > 0 {
            x2 = x2.min(0);
        } else {
            x2 = x2.max(0);
        }
        if x2 == 0 {
            break;
        }
    }
    x2
}

/// One ball's offset while sliding off (SpriteCB_PartySummaryBall_Exit): same
/// acceleration, but the speed starts over and never clamps, and the ball
/// keeps drifting the way it came in.
pub(super) fn tray_ball_exit_x2(steps: u32, is_opponent: bool) -> i32 {
    let step = if is_opponent { 1 } else { -1 };
    let mut x2 = 0;
    let mut speed: u32 = 0;
    for _ in 0..steps {
        speed = (speed + 56) & 0xFFF0;
        x2 += step * (speed as i32 / 16);
    }
    x2
}

/// The tray's own offset: 5 px/frame in from 100 px off (SpriteCB_PartySummaryBar),
/// then 2 px/frame further out during the exit (the ROM halves sEnterSpeed and
/// swaps in the _Exit callback).
pub(super) fn tray_bar_x2(t: u32, hide_at: Option<u32>, is_opponent: bool) -> i32 {
    let (mut x2, step) = if is_opponent { (-100, 1) } else { (100, -1) };
    x2 += step * 5 * t.min(20) as i32;
    if let Some(h) = hide_at {
        x2 += step * 2 * t.saturating_sub(h) as i32;
    }
    x2
}

/// The ROM's per-ball timers: the player's slot i is sprite i (10 + 7*i), the
/// opponent's slot s is sprite 5 - s ((6 - i)*7 + 10).
pub(super) fn tray_ball_delay(slot: usize, is_opponent: bool) -> u32 {
    if is_opponent {
        (6 - (5 - slot)) as u32 * 7 + 10
    } else {
        slot as u32 * 7 + 10
    }
}

/// The exit's timers (Task_HidePartyStatusSummary). The ROM's loop is written
/// per sprite index — the player's sprite i (slot i) leaves after 7*i frames,
/// the opponent's sprite 5 - i, which is slot i, after 7*i as well — so both
/// sides stagger by slot.
pub(super) fn tray_ball_exit_delay(slot: usize) -> u32 {
    slot as u32 * 7
}

/// Draw one side's battle-start party tray (CreatePartyStatusSummarySprites):
/// the tray art, then its six balls. Runs before the healthbox blits — the
/// ROM's OAM sort keeps the boxes (subpriority 1) in front of the balls (9)
/// and the tray (10).
///
/// `under` is the frame's own background, the layer the tray's semi-transparent
/// sprites mix with (see [`blend_pixel`] and the snapshot in `Battle::draw`);
/// `None` mixes with the framebuffer itself, which is what this call did before
/// M1005 and is only right where no sprite is under the tray.
pub(crate) fn draw_party_tray(
    fb: &mut FrameBuffer,
    tray: &PartyTray,
    is_opponent: bool,
    under: Option<&[u8]>,
) {
    let side = usize::from(is_opponent);
    let weight = tray.weight(side);
    if weight == 0 {
        return;
    }
    let hide_at = tray.hide_at[side];

    // The tray: the sprite sits at (136, 96) / (104, 40), shifted +-96 so its
    // OAM anchor is at 232 / 8, and its subsprites put the art between
    // baseX - 96 and baseX + 96 — mirrored by the foe's H-flip, which lands
    // the art between baseX - 32 and baseX + 96.
    let bar_x2 = tray_bar_x2(tray.t, hide_at, is_opponent);
    let (bar_x, bar_y) = if is_opponent { (8, tray.foe_bar_y) } else { (232, 96) };
    let left = if is_opponent { bar_x + bar_x2 - 32 } else { bar_x + bar_x2 - 96 };
    let art = firered_data::battle_bg::party_summary_bar();
    let w = firered_data::battle_bg::PARTY_SUMMARY_BAR_W as i32;
    // Which of the ROM's two subsprite tables the bar carries:
    // `CreatePartyStatusSummarySprites` builds it with
    // `sStatusSummaryBar_SubspriteTable_Enter` and only
    // `Task_HidePartyStatusSummary` swaps in the Exit one
    // (src/battle_interface.c:271-361, :1132, :1298). That task runs
    // *after* the frame's `AnimateSprites`/`BuildOamBuffer` (`BattleMainCB2`,
    // src/battle_main.c:1449-1453), so the frame the hide starts still draws
    // the Enter table and the Exit layout first shows up the frame after —
    // which is what the ROM's own f000 shows (M972).
    let exiting = hide_at.is_some_and(|h| tray.t > h);
    // Enter is one pass over the sheet's 128 px: four 32x8 pieces at x = -96,
    // -64, -32, 0 with tile offsets 0, 4, 8, 12. Exit is **192** px: six
    // pieces at x = -96, -64, -32, 0, 32, 64 with tile offsets 0, 4, 8, 8, 8,
    // 12, so the sheet's *third* 32-px chunk is drawn three times (the pips at
    // the far end stay put while the bar slides out) and the art closes with
    // the sheet's last chunk. M970: the port's 128-px strip leaves a gap at
    // the right end from the moment the bar starts moving.
    // The foe's own bar stays on the sheet's 128: its sprite is the same table
    // H-flipped, and where that mirroring lands the repeated chunks is not
    // pinned by any measured scene yet.
    let bar_w = if is_opponent || !exiting { w } else { w * 3 / 2 };
    for py in 0..firered_data::battle_bg::PARTY_SUMMARY_BAR_H as i32 {
        for px in 0..bar_w {
            let sx = if is_opponent {
                w - 1 - px
            } else if !exiting || px < 96 {
                px
            } else if px < 128 {
                px - 32
            } else {
                px - 64
            };
            let i = ((py * w + sx) as usize) * 4;
            if art[i + 3] == 0 {
                continue;
            }
            blend_pixel(
                fb,
                left + px,
                bar_y + py,
                Rgba::new(art[i], art[i + 1], art[i + 2], 255),
                weight,
                under,
            );
        }
    }

    // The balls: the player's slot i is sprite i (160 + 10*i), the foe's is
    // sprite 5 - i (30 + 10*i), four pixels above/below the tray line.
    let balls = if is_opponent { &tray.enemy } else { &tray.player };
    let Some(element) = firered_data::battle_bg::element("ball_party_summary") else { return };
    for slot in 0..6usize {
        let ball = balls.get(slot).copied().unwrap_or(TrayBall::Empty);
        let sprite = if is_opponent { 5 - slot } else { slot };
        let (x, y) = if is_opponent {
            (30 + 10 * sprite as i32, 36)
        } else {
            (160 + 10 * sprite as i32, 92)
        };
        let mut x2 = tray_ball_x2(tray.t, tray_ball_delay(slot, is_opponent), is_opponent);
        if let Some(h) = hide_at {
            let steps = tray.t.saturating_sub(h).saturating_sub(tray_ball_exit_delay(slot));
            x2 += tray_ball_exit_x2(steps, is_opponent);
        }
        let tile = element.tile(ball.tile());
        for py in 0..8i32 {
            for px in 0..8i32 {
                let i = ((py * 8 + px) as usize) * 4;
                if tile[i + 3] == 0 {
                    continue;
                }
                blend_pixel(
                    fb,
                    x + x2 - 4 + px,
                    y - 4 + py,
                    Rgba::new(tile[i], tile[i + 1], tile[i + 2], 255),
                    weight,
                    under,
                );
            }
        }
    }
}
