//! Frame-accurate Gen III move-animation interpreter — the FRLG counterpart
//! of the open-pokered PR #78 shared battle-anim driver.
//!
//! The command streams come from firered-data `move_anims` (generated from
//! the decomp's data/battle_anim_scripts.s).  The interpreter reproduces the
//! decomp's src/battle_anim.c scheduling exactly, including the timing
//! details that cannot be reconstructed from a command-level API after the
//! fact (the same class of detail PR #78 restored for Gen I):
//!
//! - zero-time commands run within one display frame
//!   (`RunAnimScriptCommand`'s do-while on `sAnimFramesToWait == 0`);
//! - `loadspritegfx`/`delay` switch the per-frame callback to
//!   `WaitAnimFrameCount`, which decrements *before* testing and hands back
//!   to `RunAnimScriptCommand` only on the next call — so `delay N` issued
//!   on frame T resumes on T+N+2 (`delay 0` stores -1 and resumes on T+2),
//!   and `loadspritegfx` eats its VRAM upload frame the same way;
//! - `waitforvisualfinish` and `end` do *not* switch the callback: they
//!   re-execute every frame while `sAnimFramesToWait` is 1 (one-frame
//!   polling of `gAnimVisualTaskCount`, which counts both live visual
//!   tasks and live anim sprites — sprites decrement it via
//!   `DestroyAnimSprite`);
//! - `end` keeps running until every visual *and* sound task finished
//!   (the SE-drain wait ≤90 frames is not modelled: the audio backend is
//!   not wired, matching ball_anim.rs);
//! - `loopsewithpan` plays immediately. The same CB2 counts toward the
//!   second play, and later plays are separated by wait+1 callbacks;
//! - `waitplaysewithpan` counts its first RunTasks callback on the Main command frame;
//! - panning follows BattleAnimAdjustPanning for the single-battle layout:
//!   attacker-on-left keeps the operand, enemy-side attackers flip it.
//!
//! Sprite/task lifetimes are not constants: sprites and tasks are destroyed
//! by their own callbacks, and the high-frequency callbacks are ported as
//! step machines driven by the script args (gBattleAnimArgs at spawn):
//!
//! - the software palette-fade singleton (`gPaletteFade`, palette.c
//!   BeginNormalPaletteFade/UpdateNormalPaletteFade) — bound sprites
//!   (AnimSimplePaletteBlend) live while it is active, the complex blend
//!   toggles against it, and BlendColorCycle drives it per cycle;
//! - Task_FadeToBg (fadetobg/restorebg) is *not* counted in
//!   gAnimVisualTaskCount: it never blocks `waitforvisualfinish`/`end`,
//!   only `waitbgfadeout`/`waitbgfadein` poll it;
//! - WaitAnimForDuration / StartAnimLinearTranslation /
//!   TranslateSpriteLinear* families: `data[0] = args[k]` countdown;
//! - DoHorizontalLunge/DoVerticalDip: `args[0]` frames out, reversed, back;
//! - SlideMonToOffset / …AndBack / …ToOriginalPos: the battler's `x2`/`y2`
//!   walked by `TranslateSpriteLinearByIdFixedPoint`'s accumulators;
//! - affine-anim-terminated templates (hit splats, ice crystals, anger
//!   mark, poison bubble …) use their affine/anim table durations read off
//!   the decomp data;
//! - BlendBattleAnimPal / BlendBattleAnimPalExclude / BlendParticle /
//!   BlendColorCycle / ScaleMonAndRestore / SwayMon / RotateMonSpriteToSide /
//!   BlendMonInAndOut / ShakeTargetBasedOnMovePower
//!   OrDmg / ShakeTargetInPattern / MetallicShine / GrowAndShrink /
//!   DeepInhale / StretchTargetUp / WindUpLunge / PainSplitMovement /
//!   StatusClearedEffect / MoveSeismicTossBg are args-driven counters;
//!   self-destroying helpers (SetPsychicBackground, StartSlidingBg,
//!   SetGrayscaleOrOriginalPal, the music-note rainbow blends,
//!   RemoveSpotlight, SetAllNonAttackersInvisiblity,
//!   CopyPalUnfadedFromBackup, InvertScreenColor, the backup-pal buffer
//!   alloc/free pair, IsTargetPlayerSide, IsContest) never block;
//! - the long tail (273 sprite templates, 157 visual tasks after the M571
//!   round) falls back to declared default lifetimes — a documented gap,
//!   ordered by covered frames in `--move-anim-lifetime-audit`.

mod conversion2;
mod cutting_slice;
mod mon_trace;
pub(crate) use mon_trace::{PictureLayer, TracePicture};
mod baton_pass;
mod trick_bag;
mod battle_palette;
mod ball_throw;
mod safari;
mod form_change;
mod razor_leaf;
mod gust;
mod battler_affine;
mod metallic_shine;
pub(crate) use metallic_shine::PictureWindow;
use metallic_shine::{CureBubbles, MetallicShine};
mod surf_wave;
mod sound_pan;
use surf_wave::SurfWave;
mod eruption;
pub(crate) use form_change::State as MonMosaicChange;
mod picture_anchors;
#[cfg(test)]
mod safari_tests;
#[cfg(test)]
mod conversion2_tests;

use firered_data::move_anims::{AnimCmd, MoveAnimsDb};

pub const ANIM_ATTACKER: i32 = 0;
pub const ANIM_TARGET: i32 = 1;
const ARG_RET_ID: usize = 7;

/// `ANIMSPRITE_IS_TARGET` (include/constants/battle_anim.h:404): the top bit
/// of a `createsprite`'s flags byte, set by the macro when the script names
/// `ANIM_TARGET` (`asm/macros/battle_anim_script.inc:13-21`).
pub const ANIMSPRITE_IS_TARGET: i32 = 1 << 7;
/// The two battler pictures' `subpriority`, `GetBattlerSpriteSubpriority`
/// (src/battle_anim_mons.c:1908-1922) for a single battle: B_POSITION_PLAYER_LEFT
/// reads 30 and B_POSITION_OPPONENT_LEFT 40, and
/// `InitPrioritiesForVisibleBattlers` (:1894-1906) hands both `oam.priority = 2`.
/// The M1040 probe reads exactly that off the ROM's `gSprites` for both
/// pictures (docs/regression-m1040 §1).
pub const PLAYER_PIC_SUBPRIORITY: i32 = 30;
pub const FOE_PIC_SUBPRIORITY: i32 = 40;
/// The OAM priority those two pictures carry (`InitPrioritiesForVisibleBattlers`),
/// and the one every animation template with graphics does
/// (`src/data/battle_anim.h`: 72 of 72 `.priority = 2`).
pub const ANIM_OAM_PRIORITY: i32 = 2;
/// The two pictures' whole `SortSprites` key (`src/sprite.c:363-372`):
/// `subpriority | (oam.priority << 8)`, smaller being nearer the front.
pub const PLAYER_PIC_RANK: i32 = PLAYER_PIC_SUBPRIORITY | (ANIM_OAM_PRIORITY << 8);
pub const FOE_PIC_RANK: i32 = FOE_PIC_SUBPRIORITY | (ANIM_OAM_PRIORITY << 8);

/// `Cmd_createsprite`'s subpriority, battle_anim.c:372-393.
///
/// `offset` is the script's `subpriority_offset` operand (bits 0-6 of the flags
/// byte), `target` is whether it named `ANIM_TARGET` (bit 7).  The delta's sign
/// rides bit 6 of the operand: `0..63` means `-v` and `64..127` means `v - 64`,
/// so `createsprite …, ANIM_TARGET, 2` lands two ranks *in front of* the target's
/// picture (38) while `…, ANIM_TARGET, 66` lands two behind it (42).  The result
/// is clamped at 3 (`if (subpriority < 3) subpriority = 3;`).
pub fn createsprite_subpriority(offset: i32, target: bool, attacker_sub: i32, target_sub: i32) -> i32 {
    let byte = (offset & 0x7F) | if target { ANIMSPRITE_IS_TARGET } else { 0 };
    let mut arg_var = byte;
    let base = if arg_var & ANIMSPRITE_IS_TARGET != 0 {
        arg_var ^= ANIMSPRITE_IS_TARGET;
        target_sub
    } else {
        attacker_sub
    };
    let delta = if arg_var >= 64 { arg_var - 64 } else { -arg_var };
    (base + delta).max(3)
}

/// Cmd_attackanimation always emits the two picture-changing moves.
pub(crate) fn move_animation_enabled(scene_on: bool, name: &str) -> bool {
    scene_on || matches!(name, "TRANSFORM" | "SUBSTITUTE")
}

/// Cmd_playanimation emits these fixed general IDs even with Battle Scene off.
pub(crate) fn general_animation_enabled(scene_on: bool, label: &str) -> bool {
    scene_on || matches!(label, "General_StatsChange" | "General_SnatchMove"
        | "General_SubstituteFade" | "General_SilphScoped")
}

/// TryHandleLaunchBattleTableAnimation checks the controller's own Substitute.
pub(crate) fn general_animation_skipped_behind_substitute(label: &str, behind: bool) -> bool {
    behind && label.starts_with("General_") && !matches!(label,
        "General_SubstituteFade" | "General_Rain" | "General_Sun" |
        "General_Sandstorm" | "General_Hail" | "General_SnatchMove")
}

/// AnimTask_GetTrappedMoveAnimId: original MOVE_* and TRAP_ANIM_* IDs.
fn trapped_move_animation_id(id:u16)->i32 {match id {83=>1,250=>2,128=>3,328=>4,_=>0}}

/// `DOUBLE_CRY_ROAR` / `DOUBLE_CRY_GROWL` (include/constants/sound.h:34-35):
/// `SoundTask_PlayDoubleCry`'s second argument picks the mode pair.
const DOUBLE_CRY_ROAR: i32 = 2;
const DOUBLE_CRY_GROWL: i32 = 255;
const SOUND_PAN_ATTACKER: i32 = -64;
const SOUND_PAN_TARGET: i32 = 63;

/// How many runs of the `clearmonbg`-created `Task_ClearMonBg` pass before it
/// releases the side's `sMonAnimTaskIdArray[]` entry — i.e. how long after
/// the `clearmonbg` command the `monbg` copy stops holding `Cmd_end`.  The
/// source's `data[1] != 1` test (`src/battle_anim.c:794-813`) alone gives one
/// run, but M1023's per-frame probe of the ROM measures the array clearing
/// three frames after the command's frame (POUND `clearmonbg` on f15 → the
/// array 0xFF from f18, TACKLE f23 → f26, WATER_GUN f119 → f122), which is
/// what the port follows.
const CLEAR_MON_BG_RUNS: u32 = 3;

/// The frame between the m4a player's own last tick and the `Cmd_end` that
/// sees its track bit gone (M1026).  The player clears
/// `MUSICPLAYER_STATUS_TRACK` in the frame *after* the one whose tick reads the
/// sequence's `FINE`, and the script's `Cmd_end` runs later in that same frame
/// (the sound driver runs before the game logic), so a cue holds the gate for
/// `track_frames + 1` frames from its play frame.  M1026's probe reads exactly
/// that: `se_m_comet_punch`'s 24 ticks are walked over f13–f37 and TACKLE's
/// `end` releases on f38, `se_m_vital_throw2`'s 24 ticks at 220 BPM over
/// f11–f27 with QUICK_ATTACK's release on f28.
const SE_CLEAR_FRAME: u32 = 1;

/// Declared default lifetime for sprite/task callbacks without a ported
/// state machine.  Documented gap: per-callback exactness for the long tail
/// of the 327 sprite templates / ~100 visual tasks is future work.
const DEFAULT_SPRITE_LIFETIME: u32 = 25;
const HIT_SPLAT_LIFETIME: u32 = 8;
const MON_MOVE_LIFETIME: u32 = 9;

/// A sound effect the animation produced (frame-stamped; the audio backend
/// is not wired — the differential harness pins these to frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfxEvent {
    pub frame: u32,
    pub song: i32,
    pub pan: i32,
}

impl SfxEvent {
    fn request(&self) -> crate::sfx::SfxRequest {
        crate::sfx::SfxRequest::panned(self.song as u16, self.pan as i8, crate::sfx::SfxSource::MoveAnim)
    }
}

/// A cry the animation asked for (M554): the move scripts' `SoundTask_*`
/// (`createvisualtask SoundTask_PlayCryHighPitch` / `…PlayDoubleCry` /
/// `…PlayCryWithEcho` in data/battle_anim_scripts.s, implemented by
/// src/battle_anim_sound_tasks.c:126-300). The animation knows the *side*
/// (`ANIM_ATTACKER` / `ANIM_TARGET`), the battle resolves the species.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CryCue {
    pub frame: u32,
    pub mode: firered_data::cries::CryMode,
    /// The task's own first argument: `ANIM_ATTACKER` (0) or `ANIM_TARGET`
    /// (1).
    pub side: i32,
}

/// How long the double-cry / echo tasks wait before their second call: the
/// ROM polls `IsCryPlaying` (src/battle_anim_sound_tasks.c:201-300), the port
/// uses a typical cry's length (0.75 s) as the stand-in.
const CRY_HOLD_FRAMES: u32 = 45;

/// Visual choreography events the renderer consumes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FxKind {
    /// AnimTask_ShakeMon* state: the side shakes by amp while active.
    ShakeMon {
        side: u8,
        amp_x: i16,
        amp_y: i16,
        on: bool,
    },
    MonBg(i32),
    ClearMonBg(i32),
    SetAlpha(u32),
    BlendOff,
    FadeToBg(i32),
    RestoreBg,
    Invisible(i32),
    Visible(i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxEvent {
    pub frame: u32,
    pub kind: FxKind,
}

/// What the renderer draws for a live sprite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteKind {
    /// gBasicHitSplatSpriteTemplate family — star burst on the victim.
    HitSplat,
    /// Tile-carrying particle; rendered as a coloured mote keyed by tag.
    Particle,
    /// Mon-movement sprite: no pixels, moves the battler itself.
    MonMove,
}

/// `sAffineAnimStates[matrixNum]` plus the `struct Sprite` flags the runner
/// reads (`affineAnimBeginning` / `affineAnimEnded` / `affineAnimPaused`,
/// src/sprite.c:899-903, 1053-1210).
///
/// The ROM keeps the scales as Q8.8 (`0x100` = 1.0) and the rotation in 8.8
/// units of a 1/256 turn; the runner walks the command list one command a
/// frame, honouring each frame's `duration`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffineAnim {
    pub anim_num: usize,
    ops: Vec<firered_data::move_anim_gfx::AffineOp>,
    cmd_index: i32,
    delay: i32,
    loop_counter: i32,
    pub x_scale: i32,
    pub y_scale: i32,
    pub rotation: i32,
    beginning: bool,
    pub ended: bool,
    pub paused: bool,
}

impl AffineAnim {
    /// A sprite created by `CreateSprite` carries `affineAnimBeginning =
    /// TRUE` (src/sprite.c:540), so its first `AnimateSprite` runs
    /// `BeginAffineAnim` against variant 0.
    pub fn new(ops: Vec<firered_data::move_anim_gfx::AffineOp>) -> Self {
        Self {
            anim_num: 0,
            ops,
            cmd_index: 0,
            delay: 0,
            loop_counter: 0,
            x_scale: 0x100,
            y_scale: 0x100,
            rotation: 0,
            beginning: true,
            ended: false,
            paused: false,
        }
    }

    /// The sprite is created already beginning `anim_num` — what
    /// `AnimHitSplatBasic`'s `StartSpriteAffineAnim(sprite, args[3])`
    /// (battle_anim_normal.c:911-919) leaves behind, with the chained
    /// `AnimateSprite` still to run (`cmd_createsprite` does that tick itself).
    pub fn new_variant(ops: Vec<firered_data::move_anim_gfx::AffineOp>, anim_num: usize) -> Self {
        let mut anim = Self::new(ops);
        anim.anim_num = anim_num;
        anim
    }

    /// `StartSpriteAffineAnim(sprite, animNum)` (:1363-1369):
    /// `AffineAnimStateStartAnim` resets the cursor, the counters and the
    /// three accumulated values, and the sprite is marked as beginning.
    pub fn start(&mut self, ops: Vec<firered_data::move_anim_gfx::AffineOp>, anim_num: usize) {
        self.ops = ops;
        self.anim_num = anim_num;
        self.cmd_index = 0;
        self.delay = 0;
        self.loop_counter = 0;
        self.x_scale = 0x100;
        self.y_scale = 0x100;
        self.rotation = 0;
        self.beginning = true;
        self.ended = false;
    }

    fn op(&self, index: i32) -> Option<firered_data::move_anim_gfx::AffineOp> {
        if index < 0 {
            return None;
        }
        self.ops.get(index as usize).copied()
    }

    /// `ApplyAffineAnimFrame` (:1327-1340): a frame with a duration *adds*
    /// its scales (and rotation), a duration-less one *sets* them and then
    /// re-derives the matrix.
    fn apply_frame(&mut self, cmd: firered_data::move_anim_gfx::AffineOp) {
        use firered_data::move_anim_gfx::AffineOp;
        let AffineOp::Frame { x, y, rot, dur } = cmd else {
            return;
        };
        if dur != 0 {
            // `ApplyAffineAnimFrame` decrements its own copy of the duration
            // and hands that *decremented* value to `delayCounter`: the frame
            // is applied once here and once a frame for the rest of its
            // duration (src/sprite.c:1327-1340, `AffineAnimCmd_frame`:1172-1178).
            self.add_relative(x, y, rot);
            self.delay = dur - 1;
        } else {
            self.x_scale = x;
            self.y_scale = y;
            self.rotation = rot << 8;
            self.delay = 0;
        }
    }

    /// `ApplyAffineAnimFrameRelativeAndUpdateMatrix` (:1289-1310): the scales
    /// add, the rotation adds in the 8.8 domain with the low byte masked off,
    /// and the matrix follows from `ConvertScaleParam`.
    fn add_relative(&mut self, x: i32, y: i32, rot: i32) {
        self.x_scale += x;
        self.y_scale += y;
        self.rotation = (self.rotation + (rot << 8)) & !0xFF;
    }

    /// `BeginAffineAnim` (:1053-1073).
    fn begin(&mut self) {
        self.cmd_index = 0;
        self.delay = 0;
        self.loop_counter = 0;
        let Some(cmd) = self.op(0) else {
            self.beginning = false;
            self.ended = true;
            return;
        };
        self.beginning = false;
        self.ended = false;
        self.apply_frame(cmd);
    }

    /// `ContinueAffineAnim` (:1075-1099) plus the three command handlers.
    fn step(&mut self) {
        if self.delay != 0 {
            // `AffineAnimDelay` (:1101-1110): every delay frame steps the
            // frame's own deltas (that is the interpolation) while the
            // counter runs down; a paused sprite does neither.
            if !self.paused {
                self.delay -= 1;
                if let Some(firered_data::move_anim_gfx::AffineOp::Frame { x, y, rot, .. }) =
                    self.op(self.cmd_index)
                {
                    self.add_relative(x, y, rot);
                }
            }
            return;
        }
        if self.paused {
            return;
        }
        self.cmd_index += 1;
        match self.op(self.cmd_index) {
            // `AffineAnimCmd_frame` (:1172-1178).  The delay counter is the
            // *decremented* duration `ApplyAffineAnimFrame` hands back — the
            // frame is applied on arrival and then once a frame for the rest
            // of its duration, `dur` in all (`apply_frame` arms it; arming the
            // raw `dur` here would add a seventh step to every six-frame
            // frame, which is the bug the droplet's own sequence test caught).
            Some(cmd @ firered_data::move_anim_gfx::AffineOp::Frame { .. }) => {
                self.apply_frame(cmd);
            }
            // `AffineAnimCmd_jump` (:1159-1168): the cursor moves, then the
            // frame it lands on is applied and its own duration armed.
            Some(firered_data::move_anim_gfx::AffineOp::Jump { target }) => {
                self.cmd_index = target;
                if let Some(cmd @ firered_data::move_anim_gfx::AffineOp::Frame { .. }) =
                    self.op(self.cmd_index)
                {
                    self.apply_frame(cmd);
                }
            }
            // `AffineAnimCmd_loop` (:1113-1157): the first pass arms the
            // counter, later passes count down; either way the cursor jumps
            // back to the matching loop command.
            Some(firered_data::move_anim_gfx::AffineOp::Loop { count }) => {
                if self.loop_counter != 0 {
                    self.loop_counter -= 1;
                } else {
                    self.loop_counter = count;
                }
                self.jump_to_top_of_loop();
                self.step();
            }
            // `AffineAnimCmd_end` (:1170): the table stops where it stands.
            Some(firered_data::move_anim_gfx::AffineOp::End) | None => {
                self.ended = true;
                self.cmd_index -= 1;
            }
        }
    }

    /// `JumpToTopOfAffineAnimLoop` (:1144-1157): walk back to the *matching*
    /// loop command (the previous `AFFINEANIMCMDTYPE_LOOP`, 0x7FFD) and stop
    /// just before it — the `step` that follows moves on past it.
    fn jump_to_top_of_loop(&mut self) {
        use firered_data::move_anim_gfx::AffineOp;
        if self.loop_counter == 0 {
            return;
        }
        self.cmd_index -= 1;
        while self.cmd_index > 0 {
            match self.op(self.cmd_index - 1) {
                Some(AffineOp::Loop { .. }) | None => break,
                _ => self.cmd_index -= 1,
            }
        }
        self.cmd_index -= 1;
    }

    /// Advance the actual sprite matrix owner during AnimateSprite.
    pub(crate) fn native_tick(&mut self) { self.tick(); }

    /// ChangeSpriteAffineAnim keeps accumulated scale/rotation; Start resets
    /// them. Both restart the command cursor on the next AnimateSprite pass.
    pub(crate) fn native_change(&mut self, ops: Vec<firered_data::move_anim_gfx::AffineOp>, number: usize) {
        self.ops = ops;
        self.anim_num = number;
        self.beginning = true;
        self.ended = false;
    }
    pub(crate) fn native_tick_writes_matrix(&mut self) -> bool {
        let writes = self.beginning || !self.paused;
        self.tick();
        writes
    }

    fn tick(&mut self) {
        if self.beginning {
            self.begin();
        } else {
            self.step();
        }
    }

    /// The OAM matrix the sprite's box is sampled through
    /// (`ConvertScaleParam` + the BIOS's `ObjAffineSet`, :1218, :1289-1310):
    /// the scales are Q8.8 and turn into `0x10000 / scale`, the rotation is
    /// applied through the sine table a 1/256 turn a step.
    pub fn matrix(&self) -> (i32, i32, i32, i32) {
        let table = firered_data::trig::sine_table();
        let index = (self.rotation >> 8) as usize & 0xFF;
        let sin = table[index] as i32;
        let cos = table[(index + 64) & 0xFF] as i32;
        let sx = if self.x_scale != 0 { 0x10000 / self.x_scale } else { 0 };
        let sy = if self.y_scale != 0 { 0x10000 / self.y_scale } else { 0 };
        (
            (cos * sx) >> 8,
            (-sin * sx) >> 8,
            (sin * sy) >> 8,
            (cos * sy) >> 8,
        )
    }
}

#[derive(Debug, Clone)]
pub struct AnimSprite {
    pub template: String,
    pub kind: SpriteKind,
    /// ANIM_ATTACKER / ANIM_TARGET anchor.
    pub side: i32,
    /// Offset from the anchor battler's sprite (decomp args[0..1]).
    pub x: i16,
    pub y: i16,
    /// Many templates (hit splats) re-anchor to ANIM_ATTACKER/ANIM_TARGET
    /// from args[3] inside their callbacks; captured here for the renderer.
    pub anchor_override: Option<i32>,
    /// Graphics tag of the most recent loadspritegfx (colour keying).
    pub tag: i32,
    /// Which entry of the template's anim table the sprite plays (most use
    /// the first; `StartSpriteAnim` in a callback picks another).
    pub variant: usize,
    /// `sprite->hFlip` / `vFlip` the *sprite* carries on top of its frame's.
    pub flip: (bool, bool),
    /// `sprite->subpriority`: where the sprite sits in the OAM order the
    /// battler pictures are ranked in too — `Cmd_createsprite`'s flags byte
    /// ([`createsprite_subpriority`]) or the constant a spawning callback hands
    /// `CreateSpriteAndAnimate`.  Smaller is nearer the front (M1040).
    pub subpriority: i32,
    /// `sprite->oam.priority` — the other half of `SortSprites`' key
    /// (`src/sprite.c:363-372`).
    pub oam_priority: i32,
    /// Previous front-to-back OAM position for stable equal-priority, equal-Y ties.
    oam_order: usize,
    pub(crate) gust_palette_rotation: u8,
    pub age: u32,
    /// Destroy-decision state machine (decomp sprite callback port).
    machine: SpriteMachine,
    /// This sprite's lifetime came from the declared fallback constants
    /// rather than a ported callback (M571's audit ranks those).
    default_lifetime: bool,
    /// `affineAnims`: the sprite's own scale/rotation runner (M866). `None`
    /// for the templates whose table is the dummy one — those sprites never
    /// change their OAM matrix (their sheet is drawn square, or a callback
    /// like `AnimTranslateStinger` sets a fixed rotation through
    /// `TrySetSpriteRotScale` instead).
    pub affine: Option<AffineAnim>,
    /// Whether `Cmd_createsprite` made this sprite, i.e. whether it added one
    /// to `gAnimVisualTaskCount`.  A sprite a *callback* or task made with
    /// `CreateSpriteAndAnimate` never does — `AnimWishStar_Step`'s mini
    /// twinkling stars — so `waitforvisualfinish`/`end` cannot see them.
    counted: bool,
}

impl AnimSprite {
    fn uses_buffered_oam(&self) -> bool {
        matches!(self.template.as_str(), "gScratchSpriteTemplate"
            | "gAssistPawprintSpriteTemplate" | "gBatonPassPokeballSpriteTemplate"
            | "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate"
            | "gAngerMarkSpriteTemplate" | "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate"
            | "gWaterGunProjectileSpriteTemplate" | "gWaterGunDropletSpriteTemplate") || matches!(self.machine,
            SpriteMachine::FallingAngerMark { .. } | SpriteMachine::LinearFixedPoint { .. } | SpriteMachine::WebThread { .. } | SpriteMachine::StringWrap { .. } | SpriteMachine::CuttingSlice(_)
            | SpriteMachine::SineWaveProjectile { .. } | SpriteMachine::LeafParticle(_)
            | SpriteMachine::SpitUpOrb { .. } | SpriteMachine::SwallowOrb { .. }
            | SpriteMachine::Recycle { .. } | SpriteMachine::TrickBag(_) | SpriteMachine::PresentOnMon { .. }
            | SpriteMachine::ThunderWave { .. } | SpriteMachine::ElectricBoltSegment { .. }
            | SpriteMachine::Gust(_) | SpriteMachine::FlashingSpark(_) | SpriteMachine::StaticSpark { .. } | SpriteMachine::ElectricOrb { .. }
            | SpriteMachine::Electricity { .. } | SpriteMachine::EruptionRock(_) | SpriteMachine::FallingRock(_))
    }

    /// This sprite's `SortSprites` key (`src/sprite.c:363-372`) — smaller is
    /// nearer the front, the two battler pictures sitting at
    /// [`PLAYER_PIC_RANK`] / [`FOE_PIC_RANK`] in the same order.
    pub fn rank(&self) -> i32 {
        (self.subpriority & 0xFF) | ((self.oam_priority & 0xFF) << 8)
    }
}

/// Which stretch of the animation layer's rank order a sprite belongs to
/// (M1040).  The ROM has one ordered list; the port's painter needs the two
/// battler pictures as split points, so a sprite's side of each picture *is*
/// its band.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnimBand {
    /// Ranked behind the foe's front picture and the player's back one.
    BehindBoth,
    /// Between them — in front of the foe, behind the player.
    Between,
    /// In front of both.
    InFront,
}

impl AnimBand {
    /// The band a rank falls in, against the two pictures' ranks.  A sprite
    /// whose rank *equals* a picture's takes the band after it (so a tie keeps
    /// the port's old "sprites over the picture they share a rank with").
    pub fn of(rank: i32) -> AnimBand {
        if rank > FOE_PIC_RANK {
            AnimBand::BehindBoth
        } else if rank > PLAYER_PIC_RANK {
            AnimBand::Between
        } else {
            AnimBand::InFront
        }
    }
}

/// One entry of the spawn log the lifetime audit reads (M571): what was
/// created and whether its lifetime was guessed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnRecord {
    /// "sprite" or "task".
    pub kind: &'static str,
    pub name: String,
    pub default_lifetime: bool,
}

/// `F_PAL_*` (include/constants/battle_anim.h:423-431): the selector a
/// script's `AnimSimplePaletteBlend` / `AnimTask_BlendColorCycle` hands
/// `UnpackSelectedBattlePalettes`.  The two partner bits are listed for the
/// record only — a single battle never selects anything with them.
pub const F_PAL_BG: i32 = 1 << 0;
pub const F_PAL_ATTACKER: i32 = 1 << 1;
pub const F_PAL_TARGET: i32 = 1 << 2;
pub const F_PAL_ATK_PARTNER: i32 = 1 << 3;
pub const F_PAL_DEF_PARTNER: i32 = 1 << 4;
pub const F_PAL_ANIM_1: i32 = 1 << 5;
pub const F_PAL_ANIM_2: i32 = 1 << 6;

/// The anim background plates' own BG palettes (battle_anim_mons.c:865-866).
const BG_ANIM_PAL_1: u32 = 8;
const BG_ANIM_PAL_2: u32 = 9;

/// `UnpackSelectedBattlePalettes` (battle_anim_normal.c:320-330) on top of
/// `GetBattlePalettesMask` (battle_anim_mons.c:1315-1355): the selector's
/// bits name BG palettes 1-3, each battler's own OBJ palette, and the two
/// anim background plates' BG palettes 8/9.  The partner bits ask
/// `IsBattlerSpriteVisible` about a partner who does not exist in a single
/// battle. Doubles remap these roles, including partners, in `script_fade`.
pub fn unpack_selected_palettes(selector: i32, attacker: u8, target: u8) -> u32 {
    let mut mask = 0u32;
    if selector & F_PAL_BG != 0 {
        // "Palettes 1, 2, and 3"
        mask |= 0xE;
    }
    if selector & F_PAL_ATTACKER != 0 {
        mask |= 1 << (16 + attacker as u32);
    }
    if selector & F_PAL_TARGET != 0 {
        mask |= 1 << (16 + target as u32);
    }
    if selector & F_PAL_ANIM_1 != 0 {
        mask |= 1 << BG_ANIM_PAL_1;
    }
    if selector & F_PAL_ANIM_2 != 0 {
        mask |= 1 << BG_ANIM_PAL_2;
    }
    mask
}

/// A script's `blendColor` as the 5-bit channels `BlendPalette` mixes toward:
/// `gPaletteFade.blendColor` is a raw RGB555 word, the scripts' own
/// `RGB_BLACK` / `RGB_WHITE` and everything between.
fn rgb555_target(color: i32) -> [i32; 3] {
    let c = color as u32 & 0x7FFF;
    [
        (c & 0x1F) as i32,
        ((c >> 5) & 0x1F) as i32,
        ((c >> 10) & 0x1F) as i32,
    ]
}

/// The animation scripts' own `gPaletteFade` (M875): M862's walk — the two
/// banks a frame apart, which is what a renderer reads — plus the two things
/// only a *script's* `BeginNormalPaletteFade` carries, the palette mask
/// `UnpackSelectedBattlePalettes` unpacked from the sprite's arg 0 and the
/// RGB555 `blendColor` of its arg 4.
#[derive(Clone, Copy, Debug)]
pub struct ScriptFade {
    walk: crate::fade::PaletteFade,
    /// `gPaletteFade_selectedPalettes`: bits 0-15 are the BG palettes, bits
    /// 16+ the OBJ ones (`GetBattlePalettesMask`).
    mask: u32,
    /// The raw `blendColor` as 5-bit channels.
    target5: [i32; 3],
    /// The `F_PAL_*` selector itself, for the debug state and the notes.
    pub selector: i32,
    pending_initial: Option<crate::fade::FadePass>,
}

impl ScriptFade {
    fn begin(
        selector: i32,
        delay: i32,
        start: i32,
        target: i32,
        color: i32,
        obj_first: bool,
        attacker: u8,
        target_battler: u8,
        double: bool,
    ) -> ScriptFade {
        let target5 = rgb555_target(color);
        ScriptFade {
            walk: crate::fade::PaletteFade::begin_target5(
                delay,
                start.clamp(0, 16) as u8,
                target.clamp(0, 16) as u8,
                target5,
                obj_first,
            ),
            mask: unpack_selected_palettes(selector, attacker, target_battler)
                | if double {
                    (if selector & F_PAL_ATK_PARTNER != 0 {1 << (16 + (attacker ^ 2))} else {0})
                    | (if selector & F_PAL_DEF_PARTNER != 0 {1 << (16 + (target_battler ^ 2))} else {0})
                } else {0},
            target5,
            selector,
            pending_initial: Some((if obj_first {crate::fade::FadeBank::Obj}else{crate::fade::FadeBank::Bg},start.clamp(0,16) as u8)),
        }
    }

    fn active(&self) -> bool {
        self.walk.active()
    }

    /// What the **battle background**'s own palettes carry (BG 1-3, the `0xE`
    /// `F_PAL_BG` selects); 0 when the script did not name them.
    pub fn field_coeff(&self) -> u8 {
        if self.mask & 0xE != 0 {
            self.walk.bg_coeff()
        } else {
            0
        }
    }

    /// What the **anim background plates** carry (BG palettes 8/9, the
    /// `F_PAL_ANIM_1` / `F_PAL_ANIM_2` bits).
    pub fn plates_coeff(&self) -> u8 {
        if self.mask & ((1 << BG_ANIM_PAL_1) | (1 << BG_ANIM_PAL_2)) != 0 {
            self.walk.bg_coeff()
        } else {
            0
        }
    }

    /// What a **battler's own mon picture** carries: OBJ palette 16 + the
    /// battler's id (0 = the player's, 1 = the foe's).
    pub fn battler_coeff(&self, battler: usize) -> u8 {
        if self.mask & (1 << (16 + battler.min(3) as u32)) != 0 {
            self.walk.obj_coeff()
        } else {
            0
        }
    }

    pub(crate) fn palette_coeff(&self,palette:usize)->u8 {
        if self.mask & (1<<palette)!=0 {self.walk.bg_coeff()} else {0}
    }

    /// The 5-bit colour the fade mixes toward.
    pub fn target5(&self) -> [i32; 3] {
        self.target5
    }
}

type RawBgPalettes = [Option<[u16;16]>;16];
fn sync_raw_palette(bank:usize,value:Option<(u8,[i32;3])>,base:&RawBgPalettes,faded:&mut RawBgPalettes) {
    if let Some(palette)=base[bank] {
        faded[bank]=Some(palette.map(|color| {
            let Some((amount,target))=value else {return color;};
            let mut result=0;
            for shift in [0,5,10] {
                let channel=((color>>shift)&31) as i32;
                let goal=target[shift/5];
                let channel=channel+(((goal-channel)*amount as i32)>>4);
                result|=(channel as u16&31)<<shift;
            }
            result
        }));
    }
}

fn apply_fade_pass(fade:ScriptFade,pass:crate::fade::FadePass,
    mon:&mut [Option<(u8,[i32;3])>;4],bg:&mut [Option<(u8,[i32;3])>;16],base:&RawBgPalettes,faded:&mut RawBgPalettes) {
    let (bank,amount)=pass;
    let value=Some((amount,fade.target5));
    match bank {
        crate::fade::FadeBank::Bg=>{for index in 0..16 {if fade.mask&(1<<index)!=0 {bg[index]=value;sync_raw_palette(index,value,base,faded);}}}
        crate::fade::FadeBank::Obj=>{for index in 0..4 {if fade.mask&(1<<(16+index))!=0 {mon[index]=value;}}}
    }
}

/// Script roles resolve to native battler ids; bit 1 selects the partner.
fn role_slot(role: i32, attacker: usize, target: usize) -> usize {
    match role { 1 => target, 2 => attacker ^ 2, 3 => target ^ 2, _ => attacker }
}

/// The scripts' `BeginNormalPaletteFade`: an active singleton rejects a new fade.
fn begin_script_fade(
    slot: &mut Option<ScriptFade>,
    selector: i32,
    delay: i32,
    start: i32,
    target: i32,
    color: i32,
    attacker: usize,
    target_battler: usize,
    double: bool,
) {
    if slot.as_ref().is_some_and(|f| f.active()) {
        return;
    }
    // `gPaletteFade.objPaletteToggle` is a ROM-wide singleton: a fade that
    // begins after an earlier one is done opens on the half that one's last
    // pass left (`PaletteFade::next_is_bg`).  The animation's *first* fade
    // opens on the BG half — the ROM's own String Shot frames say so (the
    // field takes its first step on the BG pass, docs/regression-m875 §3).
    let obj_first = slot.is_some_and(|f| !f.walk.next_is_bg());
    *slot = Some(ScriptFade::begin(
        selector,
        delay,
        start,
        target,
        color,
        obj_first,
        attacker as u8,
        target_battler as u8,
        double,
    ));
}

/// Task_FadeToBg: a hardware fade to black (16 units), the bg swap, a fade
/// back.  The task is created outside gAnimVisualTaskCount — it never
/// blocks `waitforvisualfinish`/`end`; `waitbgfadeout` polls until the
/// out-leg completes (sAnimBackgroundFadeState == 2) and `waitbgfadein`
/// until the whole task is gone (state == 0).
struct BgFade {
    out_done: u32,
    in_done: u32,
    target: Option<u8>,
    loaded: bool,
}

/// The hardware fade (`gPaletteFade` with `mode == HARDWARE_FADE`,
/// palette.c BeginHardwarePaletteFade/UpdateHardwarePaletteFade/
/// UpdateBlendRegisters): BLDCNT/BLDY rather than a palette blend, so its
/// stepping is its own — `y` walks one unit every `delay`+1 frames and the
/// frame *after* the one that overshoots the target is what clears
/// `active` (UpdateBlendRegisters runs from TransferPlttBuffer in VBlank,
/// ahead of the frame's UpdatePaletteFade).
#[derive(Debug, Clone, Copy)]
pub(crate) struct HwFade {
    delay: i32,
    delay_counter: i32,
    y: i32,
    target: i32,
    /// y walks down to the target (y0 >= targetY).
    y_dec: bool,
    /// The overshoot happened; the next blend-register pass ends the fade.
    finishing: bool,
    active: bool,
}

impl HwFade {
    /// BeginHardwarePaletteFade (palette.c:684-699); the `blendCnt` and
    /// `shouldResetBlendRegisters` operands only touch BLDCNT/BLDY.
    pub(crate) fn begin(delay: i32, y: i32, target: i32) -> HwFade {
        HwFade {
            delay,
            delay_counter: delay,
            y,
            target,
            y_dec: y >= target,
            finishing: false,
            active: true,
        }
    }

    pub(crate) fn coefficient(&self)->u8 {self.y.clamp(0,16) as u8}
    pub(crate) fn active(&self)->bool {self.active}

    /// One frame: TransferPlttBuffer's UpdateBlendRegisters (VBlank, ahead
    /// of the callback), then UpdatePaletteFade's
    /// UpdateHardwarePaletteFade.
    pub(crate) fn tick(&mut self) {
        if self.finishing {
            self.finishing = false;
            self.y = 0;
            self.active = false;
        }
        if !self.active {
            return;
        }
        if self.delay_counter < self.delay {
            self.delay_counter += 1;
            return;
        }
        self.delay_counter = 0;
        if !self.y_dec {
            self.y += 1;
            if self.y > self.target {
                self.finishing = true;
                self.y -= 1;
            }
        } else {
            let old = self.y;
            self.y -= 1;
            if old - 1 < self.target {
                self.finishing = true;
                self.y += 1;
            }
        }
    }
}

#[cfg(test)]
impl HwFade {
    /// Updates until the fade reports inactive — the update count the task's
    /// lifetime is built on (it destroys on the frame after).
    fn run_out(&mut self) -> u32 {
        let mut frames = 0;
        while self.active {
            self.tick();
            frames += 1;
        }
        frames
    }
}

/// M572 anchor model — one battler sprite (`gBattlerSpriteIds[...]`).
/// `x`/`y` are `sBattlerCoords[FALSE]`'s centre for the side's position;
/// `x2`/`y2` are the sprite's own offsets, which `TranslateSpriteLinearById`
/// (DoHorizontalLunge/DoVerticalDip) and several tasks accumulate.  The
/// battler sprite is a 64x64 OAM (`gOamData_BattlerPlayer` /
/// `gOamData_BattlerOpponent`), so `CalcCenterToCornerVec` lands on the
/// sCenterToCornerVecTable square/64x64 entry (-32, -32).
#[derive(Debug, Clone, Copy, Default)]
pub struct BattlerAnchor {
    pub x: i32,
    pub y: i32,
    pub x2: i32,
    pub y2: i32,
}

/// sCenterToCornerVecTable[SPRITE_SHAPE(64x64)][SPRITE_SIZE(64x64)][1].
const BATTLE_MON_CENTER_TO_CORNER_Y: i32 = -32;
/// `GetBattlerSpriteFinal_Y`'s clamp: DISPLAY_HEIGHT - MON_PIC_HEIGHT + 8.
const MON_PIC_BOTTOM_CAP: i32 = 104;
const DISPLAY_WIDTH: i32 = 240;
const DISPLAY_HEIGHT: i32 = 160;

impl BattlerAnchor {
    /// `BATTLER_COORD_X` / `BATTLER_COORD_X_2`: the sprite's centre x.
    pub fn coord_x(&self) -> i32 {
        self.x
    }

    /// `GetBattlerYDelta` — the mon's own picture offset, `front_y` for the
    /// enemy's front picture and `back_y` for the player's back one
    /// (battle_anim_mons.c:150-185).  An unknown species is a zero offset,
    /// which is what the port's placeholder mons carry.
    fn pic_y_delta(&self, species: &str, is_player: bool) -> i32 {
        if species.is_empty() {
            return 0;
        }
        let (c, elevation) = firered_data::battle_bg::mon_coords(species);
        if is_player {
            c.back_y as i32
        } else {
            c.front_y as i32 - elevation as i32
        }
    }

    /// `BATTLER_COORD_Y`.
    pub fn coord_y(&self) -> i32 {
        self.y
    }

    /// `BATTLER_COORD_Y_PIC_OFFSET` — `GetBattlerSpriteFinal_Y(battler,
    /// species, TRUE)`: the centre plus the picture offset, +8 for the
    /// player's back pic and clamped to 104.  M583 wired the picture offset:
    /// it needs the mon's species (`front_y`/`back_y` and the enemy's
    /// elevation), which the caller passes in.
    pub fn pic_offset_y_of(&self, species: &str, is_player: bool) -> i32 {
        let y = self.y
            + self.pic_y_delta(species, is_player)
            + if is_player { 8 } else { 0 };
        y.min(MON_PIC_BOTTOM_CAP)
    }

    /// `BATTLER_COORD_Y_PIC_OFFSET_DEFAULT` (`a3` FALSE: no +8, no clamp).
    pub fn pic_offset_y_default_of(&self, species: &str, is_player: bool) -> i32 {
        self.y + self.pic_y_delta(species, is_player)
    }

    /// The same two without a species (an unknown mon: zero offset).
    pub fn pic_offset_y(&self, is_player: bool) -> i32 {
        self.pic_offset_y_of("", is_player)
    }

    /// `gSprites[..].y + y2 + centerToCornerVecY` — the picture's top edge
    /// (GetEruptionLaunchRockInitialYPos).
    pub fn pic_top_y(&self) -> i32 {
        self.y + self.y2 + BATTLE_MON_CENTER_TO_CORNER_Y
    }
}

/// What a callback may touch besides its own data: the palette-fade
/// singleton, the two battler anchors, and the sprite list a task creates
/// into (decomp tasks call `CreateSprite` mid-life).
#[derive(Clone, Debug)]
pub(crate) struct MonBgCopy {
    pub id: usize, pub bank: usize, pub x: i32, pub y: i32,
    pub offset: [i32; 2],
    pub follow: bool, palette: Option<(u8,[i32;3])>, task_serial: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RolePlaySilhouette {
    pub species: String, pub back: bool, pub x: i32, pub y: i32,
    pub priority: i32, pub alpha: u8, pub x_scale: i32, pub y_scale: i32,
    pub double_size: bool,
}

struct AnimCtx<'a> {
    trainer_ball: &'a Option<ball_throw::State>,
    safari: &'a mut Option<safari::State>,
    fade: &'a mut Option<ScriptFade>,
    /// The hardware fade singleton (a second slot: no animation drives both
    /// at once, and the decomp's `mode` field would be the only difference).
    hw_fade: &'a mut Option<HwFade>,
    battlers: &'a mut [BattlerAnchor; 4],
    /// Per-battler `x2`/`y2` as the `ShakeMon` family leaves them.
    /// Native ids interleave the player and enemy at each flank.
    /// The ROM keeps one field per sprite (`gSprites[].x2`) and every shake
    /// task reads-modifies-writes *that*, which is what makes
    /// `ShakeMonInPlace`'s relative walk and two tasks on one mon compose.
    shakes: &'a mut [[i32; 2]; 4],
    /// The rotation each battler sprite's own matrix holds — the port's
    /// `gOamMatrices`, the field `SetSpriteRotScale` leaves behind and the one
    /// the picture is drawn through a frame later ([`MoveAnim::sprite_rot`]).
    /// A property of the *sprite* rather than of the task that wrote it: a
    /// `RotateMon*` task that destroys itself without resetting (mode 0) hands
    /// the tilt to whoever reads it next.
    sprite_rot: &'a mut [Option<i32>; 4],
    substitute_picture: &'a mut [Option<bool>; 4],
    picture_alpha: &'a mut [u8;4],
    picture_matrix: &'a mut [Option<(i32,i32,i32,i32)>;4],
    mon_palette_blend: &'a mut [Option<(u8, [i32; 3])>; 4],
    role_play: &'a mut Option<RolePlaySilhouette>,
    bg_palette_blend: &'a mut [Option<(u8,[i32;3])>;16],
    mon_bg_copies: &'a mut [Option<MonBgCopy>;2],
    drawn_mon_palette_blend: &'a mut [Option<(u8,[i32;3])>;4],
    drawn_bg_palette_blend: &'a mut [Option<(u8,[i32;3])>;16],
    gust_palette_rotation: &'a mut u8,
    raw_bg_base: &'a mut RawBgPalettes, raw_bg_faded: &'a mut RawBgPalettes, drawn_raw_bg: &'a mut RawBgPalettes,
    minimize:&'a mut Option<MinimizeAnimation>,
    stat_change: &'a mut Option<StatChangeMask>,
    metal: &'a mut Option<MetallicShine>,
    cure: &'a mut Option<CureBubbles>,
    surf: &'a mut Option<SurfWave>,
    gray: &'a mut [bool; 4],
    video_work: &'a mut Option<VideoWork>,
    form_change: &'a mut Option<form_change::State>,
    frame:u32,sfx: &'a mut Vec<SfxEvent>,
    arg7: i32,
    bg_scroll: &'a mut [i16;2],
    bg_small_screen: &'a mut bool,
    blend_eva: &'a mut Option<u8>, blend_evb: &'a mut Option<u8>,
    spawned: &'a mut Vec<AnimSprite>,
    /// The rank of the sprite whose callback is running (`sprite->subpriority`)
    /// — the value `AnimWishStar_Step` reads to make its starlets at
    /// `sprite->subpriority + 1` (battle_anim_effects_3.c:2103-2107).  The
    /// tick loop writes it before every sprite's callback; a *task* machine
    /// (which owns no sprite) sees whatever the last one left.
    sprite_subpriority: i32,
    /// Sprites a task is waiting on (the decomp's per-task counters):
    /// `AnimEruptionLaunchRock` and `AnimVoltTackleBolt` decrement it as they
    /// go (decomp `gTasks[..].data[idx]--`).  One such task runs at a time.
    awaited: &'a mut i32,
    /// Where the script's attacker / target live in `battlers`.
    attacker_slot: usize,
    target_slot: usize,
    battler_count: usize,
    /// The global `Random()` stream, shared with the script side: a sprite
    /// callback that draws random numbers moves the same LCG the scripts do.
    rng: &'a mut u32,
    rng_calls: &'a mut u64,
}

impl AnimCtx<'_> {
    fn flush_initial_fade(&mut self) {
        let pending=self.fade.as_mut().and_then(|f|f.pending_initial.take().map(|pass|(*f,pass)));
        if let Some((fade,pass))=pending {
            apply_fade_pass(fade,pass,self.mon_palette_blend,self.bg_palette_blend,self.raw_bg_base,self.raw_bg_faded);
            // BeginNormalPaletteFade immediately CpuCopy32s the entire faded
            // palette buffer to PLTT, including other pending palette writes.
            *self.drawn_mon_palette_blend=*self.mon_palette_blend;
            *self.drawn_bg_palette_blend=*self.bg_palette_blend;
            *self.drawn_raw_bg=*self.raw_bg_faded;
        }
    }
    fn update_fade(&mut self) {
        let update=self.fade.as_mut().and_then(|f|f.walk.tick().map(|pass|(*f,pass)));
        if let Some((fade,pass))=update {apply_fade_pass(fade,pass,self.mon_palette_blend,self.bg_palette_blend,self.raw_bg_base,self.raw_bg_faded);}
        if let Some(f)=self.hw_fade.as_mut() {f.tick();}
    }

    fn fade_active(&self) -> bool {
        self.fade.as_ref().is_some_and(|f| f.active())
    }

    /// `Random()` — see `lcg_random`.
    fn random(&mut self) -> i32 {
        *self.rng_calls+=1;
        lcg_random(self.rng)
    }

    /// The anchor a script-side id names (ANIM_ATTACKER / ANIM_TARGET).
    fn anchor_mut(&mut self, side: i32) -> &mut BattlerAnchor {
        let slot = role_slot(side, self.attacker_slot, self.target_slot);
        &mut self.battlers[slot]
    }

    fn anchor(&self, side: i32) -> &BattlerAnchor {
        let slot = role_slot(side, self.attacker_slot, self.target_slot);
        &self.battlers[slot]
    }
}

/// AnimWavyMusicNotes_CalcVelocity (battle_anim_effects_1.c:5365-5379):
/// `xSpeedFactor` frames' worth of travel `time`, then the per-frame
/// velocities in sixteenths of a pixel.
fn wavy_note_velocity(dx: i32, dy: i32, speed_factor: i32) -> (i32, i32) {
    let factor = if dx < 0 { -speed_factor } else { speed_factor };
    let x2 = dx * 256;
    let mut time = x2 / factor;
    if time == 0 {
        time = 1;
    }
    (x2 / time, (dy * 256) / time)
}

/// `ArcTan2Neg(a, b)` (battle_anim_mons.c:1281-1285): the BIOS's `ArcTan2` —
/// the vector's own angle in the hardware's 1/65536 turns, screen-down
/// positive — with the sign flipped.  The port takes the angle in floating
/// point because the only consumer is the OAM rotation, and the hardware reads
/// that through `rot >> 8`: 256 buckets of 1.4°, so the bucket is the whole
/// requirement (M857 checked it against the ROM's own needle frame).
fn arc_tan2_neg(dx: i32, dy: i32) -> u16 {
    if dx == 0 && dy == 0 {
        return 0;
    }
    let turns = (dy as f64).atan2(dx as f64) / std::f64::consts::TAU;
    (-(turns * 65536.0).round() as i32) as u16
}

/// The decomp's shared linear-translation state (`sTransl_*` on `data[0..4]`,
/// include/battle_anim.h:70-76): `data[0]` is the speed, counted down a call,
/// `data[1]`/`data[2]` are the per-frame deltas of `InitAnimLinearTranslation`
/// (8.8, with bit 0 carrying the direction) and `data[3]`/`data[4]` the
/// accumulators whose `>> 8` is what `x2`/`y2` show.  `AnimTranslateStinger`
/// and `AnimWaterGunDroplet` both hand their flight to
/// `StartAnimLinearTranslation`; `AnimThrowProjectile` adds the arc on top.
#[derive(Debug, Clone, Copy, Default)]
struct LinearFlight {
    /// The fast translation callback uses four fractional bits; the normal one uses eight.
    fractional_bits: u8,
    /// The sprite's own anchor-relative x/y *after* its init callback placed
    /// it: `InitSpritePosToAnimAttacker`/`…Target` + `SetAnimSpriteInitialXOffset`.
    /// The renderer adds this to the anchor instead of the raw createsprite
    /// argv (the two differ whenever the attacker sits right of its target).
    init: (i16, i16),
    /// data[0]: the speed, which is also the flight's own length.
    left: i32,
    /// data[1]/data[2]: the per-frame deltas (`|d| << 8 / speed`, bit 0 = sign).
    dx: i32,
    dy: i32,
    /// data[3]/data[4]: the accumulators (`x2 = ±(data[3] >> 8)`).
    acc_x: i32,
    acc_y: i32,
    /// The live `sprite->x2`/`y2` the renderer reads.
    x2: i32,
    y2: i32,
    /// The sprite's OAM rotation, for the one callback that sets one by hand
    /// (`TrySetSpriteRotScale` in AnimTranslateStinger); the renderer samples
    /// the sheet through the hardware's affine matrix instead of blitting it
    /// square.
    rot: Option<u16>,
}

impl LinearFlight {
    /// InitAnimLinearTranslation (battle_anim_mons.c:988-1014): the deltas are
    /// `(|destination - start| << 8) / speed`, both truncations the ROM's own
    /// (the shifted value is a u16 and the quotient lands back in one), and the
    /// accumulator halves start empty.  `start` is where the sprite's init
    /// callback left it.
    fn new(speed: i32, start: (i32, i32), dest: (i32, i32)) -> LinearFlight {
        Self::with_fractional_bits(speed, start, dest, 8)
    }

    fn with_fractional_bits(speed: i32, start: (i32, i32), dest: (i32, i32), fractional_bits: u8) -> Self {
        let speed = (speed as i16) as i32;
        Self {
            left: speed,
            fractional_bits,
            dx: linear_delta(dest.0 - start.0, speed, fractional_bits),
            dy: linear_delta(dest.1 - start.1, speed, fractional_bits),
            ..Default::default()
        }
    }

    /// The moving half of `AnimTranslateLinear`: the accumulators take the
    /// deltas, x2/y2 follow their `>> 8`, and the speed counts down.
    fn advance(&mut self) {
        self.acc_x = (self.acc_x + self.dx) & 0xFFFF;
        self.acc_y = (self.acc_y + self.dy) & 0xFFFF;
        self.x2 = if self.dx & 1 != 0 {
            -(self.acc_x >> self.fractional_bits)
        } else {
            self.acc_x >> self.fractional_bits
        };
        self.y2 = if self.dy & 1 != 0 {
            -(self.acc_y >> self.fractional_bits)
        } else {
            self.acc_y >> self.fractional_bits
        };
        self.left -= 1;
    }

    /// `AnimTranslateLinear_WithFollowup`'s call — what
    /// `StartAnimLinearTranslation` installs: the call that finds data[0]
    /// empty only swaps the callback stored in data[6] in
    /// (`SetCallbackToStoredInData6`), so the sprite is still on screen for
    /// that frame and the destroy lands on the *next* call.  The ROM's own
    /// needle dump shows it: data[0] reads 0 for two frames, x2/y2 frozen
    /// (docs/regression-m857).
    fn step(&mut self) -> bool {
        if self.left < 0 {
            return false;
        }
        if self.left == 0 {
            self.left = -1;
            return true;
        }
        self.advance();
        true
    }

    /// The same call from a caller that destroys the sprite itself
    /// (`TranslateAnimHorizontalArc`): there is no stored callback, so the
    /// call that finds data[0] empty is already the last one.
    fn step_direct(&mut self) -> bool {
        if self.left <= 0 {
            return false;
        }
        self.advance();
        true
    }

    /// The sprite's placement plus the spawn frame's chained callback call:
    /// `CreateSpriteAndAnimate` runs the init callback and then one
    /// `AnimateSprite`, which is the call that lands on
    /// `StartAnimLinearTranslation` and its own immediate step
    /// (src/sprite.c:598-601).
    fn spawned(mut self, init: (i16, i16)) -> LinearFlight {
        self.init = init;
        self.step();
        self
    }
}

#[derive(Clone, Copy, Debug)]
struct FlashingSpark {
    init: (i16, i16),
    left: i32,
    radius: i32,
    angle: u8,
    increment: u8,
    blink_divisor: u16,
    tile: i32,
    offset: (i32, i32),
    hidden: bool,
}

impl FlashingSpark {
    fn step(&mut self) -> bool {
        self.offset = (firered_data::trig::sin_scaled(self.angle, self.radius),
                       firered_data::trig::cos_scaled(self.angle, self.radius));
        self.angle = self.angle.wrapping_add(self.increment);
        // The retail signed remainder helper returns zero on division by zero.
        if self.blink_divisor == 0 || u16::from(self.angle) % self.blink_divisor == 0 {
            self.hidden = !self.hidden;
        }
        self.left -= 1;
        self.left >= 0
    }
}

/// AnimThrowProjectile's state (battle_anim_mons.c:1463-1480): the linear
/// flight plus `TranslateAnimHorizontalArc`'s own angle and sine.
#[derive(Debug, Clone, Copy, Default)]
struct ArcFlight {
    flight: LinearFlight,
    /// data[5]: the arc's amplitude in pixels (negative arcs upward).
    amplitude: i32,
    /// data[6]: `0x8000 / speed`, the per-call angle advance.
    angle_step: i32,
    /// data[7]: the running angle, s16 like the ROM's own field.
    angle: i32,
}

impl ArcFlight {
    fn new(
        speed: i32,
        init: (i16, i16),
        start: (i32, i32),
        dest: (i32, i32),
        amplitude: i32,
    ) -> ArcFlight {
        let flight = LinearFlight::new(speed, start, dest);
        ArcFlight {
            flight,
            amplitude,
            angle_step: 0x8000 / speed.max(1),
            angle: 0,
        }
        .spawned(init)
    }

    /// InitAnimArcTranslation's own two words (`data[6] = 0x8000 / speed`,
    /// `data[7] = 0`) hold from the start: `AnimThrowProjectile` sets them
    /// before the spawn frame's chained step runs.
    fn spawned(mut self, init: (i16, i16)) -> ArcFlight {
        self.flight.init = init;
        self.step();
        self
    }

    /// One `AnimThrowProjectile_Step` call: `TranslateAnimHorizontalArc` runs
    /// the linear half first — whose "done" destroys the sprite with no arc
    /// update — then advances the angle and adds the sine to y2.
    fn step(&mut self) -> bool {
        if !self.flight.step_direct() {
            return false;
        }
        self.angle = (self.angle as i16).wrapping_add(self.angle_step as i16) as i32;
        let sine = firered_data::trig::sin_scaled((self.angle >> 8) as u8, self.amplitude);
        self.flight.y2 = (self.flight.y2 as i16).wrapping_add(sine as i16) as i32;
        true
    }
}

/// `AnimSlidingKick` / `AnimSlidingKick_Step` (battle_anim_fight.c:547-577):
/// LOW KICK's and ROLLING KICK's foot.  Unlike the `SlideMon` family — whose
/// sprites are invisible utilities that push a *battler* around — this one flies
/// itself: the init lays an `InitAnimLinearTranslation` walk over the sprite's
/// own `x` (`data[1]` is `sprite->x` and `data[2]` `sprite->x + args[2]`, while
/// `data[3]` and `data[4]` are *both* `sprite->y`, so the flight is horizontal
/// only) and every step then waves the sprite's `y2` by
/// `Sin(data[7] >> 8, args[5])`, the phase advancing `args[4]` a call.
#[derive(Debug, Clone, Copy, Default)]
struct SlidingKick {
    flight: LinearFlight,
    /// data[5]: the wave's amplitude (`args[5]`; both call sites pass 0).
    amplitude: i32,
    /// data[6]: the phase's per-call step (`args[4]`).
    wave: i32,
    /// data[7]: the running phase, s16 like the ROM's own field.
    angle: i32,
    /// This call's `Sin(data[7] >> 8, data[5])`, which the ROM *adds* to the
    /// `y2` the walk has just written (`sprite->y2 += …`, not an assignment).
    /// The walk leaves 0 there — its y delta is empty — so what rides the
    /// sprite is this term alone, but it is still an add on top of the walk.
    sine: i32,
}

impl SlidingKick {
    fn new(flight: LinearFlight, amplitude: i32, wave: i32) -> SlidingKick {
        SlidingKick {
            flight,
            amplitude,
            wave,
            angle: 0,
            sine: 0,
        }
    }

    /// The placement plus the creation frame's own callback call:
    /// `CreateSpriteAndAnimate` runs one `AnimateSprite` right after the init
    /// callback, which is why the ROM's dump has the foot at `x2 = 5` (its
    /// first write of LOW KICK's 40 px) on the very frame it is made, with
    /// `data[0]` already 7 and `data[7]` already 160 (M1032 §1).
    fn spawned(mut self, init: (i16, i16)) -> SlidingKick {
        self.flight.init = init;
        self.call();
        self
    }

    /// One `AnimSlidingKick_Step` call.  The ROM's order is the walk first —
    /// `AnimTranslateLinear` writes `x2`/`y2` and decrements `data[0]`, and
    /// returns TRUE when `data[0]` was already empty, with no write at all —
    /// and only *then* the wave, so the call that destroys the sprite is also
    /// the one that does not touch `y2` or the phase.
    fn call(&mut self) -> bool {
        if self.flight.left <= 0 {
            return false;
        }
        self.flight.advance();
        // `data[7] >> 8` is an arithmetic shift on the ROM's *s16* field; the
        // table index is the low byte of that, like `sprite_rot`'s own read.
        let index = ((self.angle as i16) >> 8) as u8;
        let sine = firered_data::trig::sin_scaled(index, self.amplitude);
        self.sine = (self.flight.y2 as i16).wrapping_add(sine as i16) as i32;
        self.angle = (self.angle as i16).wrapping_add(self.wave as i16) as i32;
        true
    }
}

/// C's integer division on s16 sprite data: it truncates toward zero, where
/// Rust's `/` floors.  `AnimSleepLetterZ_Step`'s `data[4] / 10` is the ported
/// caller (a foe attacker's Z walks `data[4]` down through the negatives).
fn div_trunc(a: i32, b: i32) -> i32 {
    let q = a.abs() / b.abs();
    if (a < 0) == (b < 0) {
        q
    } else {
        -q
    }
}

/// `Random()` (src/random.c:10-14): the global LCG's high halfword.  Both the
/// script side (`MoveAnim::random`) and the sprite callbacks (`AnimMiniTwinkling
/// Star`'s two draws) take it from the same stream, so the state is shared —
/// `AnimCtx::random` reaches the same word.
fn lcg_random(state: &mut u32) -> i32 {
    *state = state.wrapping_mul(1_103_515_245).wrapping_add(24_691);
    ((*state >> 16) & 0xFFFF) as i32
}

/// `InitAnimLinearTranslation`'s `u16 xDelta = abs(x) << 8; xDelta /= speed;`
/// then `if (movingLeft) xDelta |= 1` (battle_anim_mons.c:994-1008) — both
/// truncations matter, the low bit is the direction, not precision.
fn linear_delta(delta: i32, speed: i32, fractional_bits: u8) -> i32 {
    let shifted = ((delta.abs() << fractional_bits) as u16) as i32;
    let quotient = if speed == 0 { 0 } else { shifted / speed };
    let quotient = (quotient as u16) as i32;
    if delta < 0 {
        quotient | 1
    } else {
        quotient & !1
    }
}

/// `InitSpriteDataForLinearTranslation`'s own quotient
/// (battle_anim_mons.c:977-987): `s16 x = (dest - start) << 8;` then
/// `data[1] = x / data[0]`.  Both truncations are the ROM's — the *s16* on the
/// shifted difference and C's division toward zero — and both show up in the
/// real machine: SLAM's foe leg ((32 << 8) / 3 = 2730) lands on 31 px after
/// three calls, and MUD_SLAP's ((-10 << 8) / 3 = -853) floors its way back
/// (-4, -7, -10) because `>> 8` rounds *down* while the quotient rounds toward
/// zero (M1031 §1).
fn linear_step(delta: i32, frames: i32) -> i32 {
    let quotient = ((delta << 8) as i16 as i32) / frames.max(1);
    (quotient as i16) as i32
}

/// One `TranslateSpriteLinearByIdFixedPoint` call's accumulator half
/// (battle_anim_mons.c:635-649): `data[3] += data[1]` in the ROM's own *s16*
/// `data[]`, and the value written onto the mon is `data[3] >> 8` — an
/// arithmetic shift, so a negative accumulator rounds down (that is what makes
/// DOUBLE_EDGE's `y2` walk 9, 7, 4, 2, 0 rather than 10, 8, 5, 3, 0).
fn slide_accumulate(acc_x: &mut i32, acc_y: &mut i32, dx: i32, dy: i32) -> (i32, i32) {
    *acc_x = (*acc_x + dx) as i16 as i32;
    *acc_y = (*acc_y + dy) as i16 as i32;
    (*acc_x >> 8, *acc_y >> 8)
}

/// What a [`SpriteMachine::SlideMon`] sprite does once its `data[0]` runs out
/// — the three members of the family differ here (and only here and in the
/// accumulator's seed).
#[derive(Debug, Clone, Copy)]
enum SlideEnd {
    /// `SlideMonToOffset` (:525): `StoreSpriteCallbackInData6(sprite,
    /// DestroyAnimSprite)`, so the call that finds `data[0]` empty only
    /// installs it (no write, the mon stays where the walk left it) and the
    /// one after it destroys the sprite.
    Offset,
    /// `SlideMonToOffsetAndBack` (:555-558): the same two calls, the second
    /// of them `SlideMonToOffsetAndBack_End` — which snaps the mon's sub-pixel
    /// back to zero, but only when `args[5]` asked for it (`data[6]`).
    Back { back: bool },
    /// `SlideMonToOriginalPos_Step` (:470-490): its own callback clears the
    /// axes `args[1]` names (`data[7]`'s low byte: 0 both, 1 x only, 2 y
    /// only) and destroys the sprite on the *same* call.
    OriginalPos { dir: i32 },
}

/// AnimGreenStar's three native sprites share only visibility and the final
/// join. Parent/children still receive independent callbacks in sprite order.
#[derive(Debug,Clone,Copy)]
struct GreenStarParticle {left:i16,frac:i16,y2:i16,hidden:bool,dummy:bool}
impl GreenStarParticle {
    fn advance(&mut self,speed:i16) {
        let delta=self.frac.wrapping_add(speed);
        self.y2=self.y2.wrapping_sub(delta>>8);
        self.frac=delta&0xff;
        self.left=self.left.wrapping_sub(1);
        if self.left == -1 {self.hidden=true;self.dummy=true;}
    }
}
#[derive(Debug,Clone)]
struct GreenStarGroup {parts:[GreenStarParticle;3],speed:i16,revealed:u8,waiting:bool,freed:bool}
impl GreenStarGroup {
    fn new(left:i16,speed:i16)->Self {
        let p=GreenStarParticle {left,frac:0,y2:0,hidden:true,dummy:false};
        let mut parts=[p;3];parts[0].hidden=false;
        Self {parts,speed,revealed:0,waiting:false,freed:false}
    }
    fn step(&mut self,part:usize)->bool {
        if self.freed {return false;}
        if part==0 {
            if self.waiting {
                if self.parts[1].dummy&&self.parts[2].dummy {self.freed=true;return false;}
            } else {
                self.parts[0].advance(self.speed);
                if self.revealed==0&&self.parts[0].y2 < -8 {self.parts[1].hidden=false;self.revealed=1;}
                if self.revealed==1&&self.parts[0].y2 < -16 {self.parts[2].hidden=false;self.revealed=2;}
                self.waiting=self.parts[0].dummy;
            }
        } else if !self.parts[part].hidden&&!self.parts[part].dummy {
            self.parts[part].advance(self.speed);
        }
        true
    }
}

/// The native image runner for the finite image tables used by PRESENT.
/// The extracted frame words are the original ANIMCMD_FRAME operands;
/// ObjectAnimation preserves BeginAnim/ContinueAnim's previous-frame END flag.
#[derive(Debug, Clone)]
struct SpriteImage {
    state: firered_data::object_animation::ObjectAnimation,
    commands: Vec<[i16; 2]>,
}
impl SpriteImage {
    fn new(template: &str) -> Self {
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared()
            .template(template).expect("native sprite template");
        let mut commands: Vec<_> = gfx.variants[0].iter().map(|f|
            [f.off as i16, (f.dur | (i32::from(f.hf) << 6) | (i32::from(f.vf) << 7)) as i16]
        ).collect();
        commands.push([if gfx.loops { -2 } else { -1 }, 0]);
        let mut image = Self {state: Default::default(), commands};
        // CreateSpriteAndAnimate calls the initializer, then AnimateSprite.
        image.advance();
        image
    }
    fn advance(&mut self) {
        self.state.advance(&self.commands, false).expect("native sprite image program");
    }
}

/// Item bag callbacks from battle_anim_effects_1.c:3009-3103. The path's
/// packed bytes, truncating signed division, and last (59/60) position are
/// observable; a generic linear flight does not have these semantics.
#[derive(Debug, Clone)]
struct PresentBag {
    data: [i16; 8],
    position: (i16, i16),
    origin: (i16, i16),
    y2: i16,
    landed: bool,
    restart_affine: bool,
    init: (i16, i16),
}
impl PresentBag {
    fn new(start: (i16, i16), target: (i16, i16), partner: bool, init: (i16, i16)) -> Self {
        let mut data = [0; 8];
        data[3] = if partner {1} else {3};
        data[4] = 60;
        data[5] = ((i32::from(start.0) << 8) | i32::from(start.1)) as i16;
        data[6] = ((i32::from(target.0) << 8) | i32::from(target.1)) as i16;
        data[7] = 60 << 8;
        Self {data,position:start,origin:start,y2:0,landed:false,restart_affine:false,init}
    }
    fn step(&mut self) -> bool {
        self.restart_affine = false;
        if self.landed {
            // AnimItemSteal_Step2 starts the second affine table before ++.
            self.restart_affine = self.data[0] == 10;
            self.data[0] += 1;
            return self.data[0] <= 50;
        }
        self.data[0] += self.data[3] * 128 / self.data[4];
        if self.data[0] >= 128 {self.data[1] += 1; self.data[0] = 0;}
        self.y2 = firered_data::trig::sin_scaled((self.data[0] + 128) as u8, i32::from(30 - self.data[1] * 8)) as i16;
        let start_x = i32::from((self.data[5] >> 8) as u8);
        let start_y = i32::from(self.data[5] as u8);
        let end_x = match (self.data[6] >> 8) as u8 {0 => -32, 255 => DISPLAY_WIDTH + 32, x => i32::from(x)};
        let end_y = i32::from(self.data[6] as u8);
        let total = self.data[7] >> 8;
        let current = self.data[7] & 255;
        self.position = (((end_x-start_x) as i16 as i32 * i32::from(current) / i32::from(total) + start_x) as i16,
            ((end_y-start_y) as i16 as i32 * i32::from(current) / i32::from(total) + start_y) as i16);
        if current + 1 == total {
            self.y2 = 0; self.data[0] = 0; self.landed = true;
        } else {self.data[7] = (total << 8) | (current + 1);}
        true
    }
}

/// Sprite destroy-decision machines (decomp sprite callback ports).
/// `step()` is one callback invocation; it runs once per frame starting the
/// frame after spawn (CreateSpriteAndAnimate runs the init callback and
/// `immediate` machines one first step on the spawn frame itself).
#[derive(Debug, Clone)]
enum SpriteMachine {
    SpitUpOrb { delta: (i16, i16), age: i16, duration: i16 },
    SwallowOrb { init: (i16, i16), velocity: i16, y2: i16 },
    Recycle { age: u8, top_offset: i16 },
    TrickBag(trick_bag::Bag),
    CuttingSlice(cutting_slice::Slice),
    BatonPass(baton_pass::Ball),
    SafariProjectile(safari::Projectile),
    AffineOnMon { init: (i16, i16), store_destroy: bool },
    FallingAngerMark { init: (i16, i16), wait: u8, falling: u8, y2: i16, direction: i16 },
    Conversion2 { sprite: conversion2::Sprite, image: SpriteImage, init: (i16, i16), actor_pic_delta: i16 },
    PresentBag(PresentBag),
    /// AnimPresentHealParticle's init is itself its first upward callback.
    PresentHeal {count:i16,velocity:i16,y2:i16,image:SpriteImage,init:(i16,i16)},
    /// AnimSpriteOnMonPos, used by PRESENT's explosion and blue-star tails.
    PresentOnMon {image:SpriteImage,init:(i16,i16)},
    /// effects_3.c:2405-2492. One counted parent, two uncounted children;
    /// children skip the random initializer and wait for the parent reveals.
    GreenStar {group:std::sync::Arc<std::sync::Mutex<GreenStarGroup>>,part:usize,init:(i16,i16)},
    ConstrictBinding {released:bool,repeats:i32,restart:bool,init:(i16,i16)},
    /// Countdown in data[0]: WaitAnimForDuration (BasicFistOrFoot,
    /// Electricity), TranslateSpriteLinear* (FireSpread),
    /// StartAnimLinearTranslation (DirtScatter, TealAlert,
    /// WeatherBallDown — its init chains the first step on the spawn
    /// frame), AnimBlackSmoke.  Destroyed on the first step finding the
    /// counter 0.
    Countdown { left: i32 },
    /// DoHorizontalLunge/DoVerticalDip: TranslateSpriteLinearById adds vel
    /// to the anchor mon's x2/y2 for `leg` frames, then the
    /// Reverse*Direction callback flips vel and mirrors back.
    Lunge {
        leg: i32,
        left: i32,
        reversed: bool,
        stored_callback: bool,
        vel: i32,
        vertical: bool,
        /// Which mon the decomp moves: attacker for Lunge, args[2] for Dip.
        target_side: i32,
    },
    /// AnimWavyMusicNotes_Step: a note flies from the attacker's anchor at a
    /// fixed velocity (sixteenths of a pixel a frame) and dies once it leaves
    /// the screen — x outside [-16, 256], y outside [-16, 128]
    /// (battle_anim_effects_1.c:5381-5410).
    MusicNote { x: i32, y: i32, vx: i32, vy: i32 },
    /// Affine/anim-table terminated templates (RunStoredCallbackWhenAffine
    /// AnimEnds / AnimSpriteOnMonPos) — fixed table durations.
    Fixed { total: u32, age: u32 },
    /// AnimFlatterConfetti: data[3] hits 31.
    Confetti { count: u32 },
    /// AnimSimplePaletteBlend: invisible sprite destroyed by its step the
    /// first frame it observes !gPaletteFade.active.
    FadeBound,
    /// AnimComplexPaletteBlend: args[1] frames between args[2] palette
    /// toggles, then Step2 waits for the fade singleton to go idle.
    ComplexBlend(battle_palette::ComplexBlend),
    /// AnimEruptionLaunchRock: the launched rock, destroyed once it leaves
    /// the screen (battle_anim_fire.c:862-970).  EruptionLaunchRocks spawns
    /// these from its task.
    EruptionRock(eruption::Rock),
    FallingRock(eruption::FallingRock),
    /// Task-created Skill Swap orb: no init-time translation callback.
    SkillSwapOrb(ArcFlight),
    /// AnimVoltTackleBolt (battle_anim_electric.c:1078-1086): the bolt lives
    /// thirteen callbacks and then frees its slot in the task's live count.
    VoltBolt { left: u32 },
    /// AnimRoarNoiseLine (battle_anim_effects_3.c:1036-1054): the roar/growl
    /// noise line drifts `data[0]`/256 px a frame in x and `data[1]`/256 in y
    /// from the attacker's own coordinates, and is destroyed when its
    /// fourteen-frame counter runs out (`if (++data[5] == 14)`).
    NoiseLine {
        frac_x: i32,
        frac_y: i32,
        vx: i32,
        vy: i32,
        x2: i32,
        y2: i32,
        left: u32,
    },
    /// `StartAnimLinearTranslation`'s own flight (AnimTranslateStinger,
    /// AnimWaterGunDroplet): the sprite walks `data[0]` calls of its deltas
    /// to the destination its init callback parked in data[2]/data[4] and
    /// then runs the callback stored in data[6] (`DestroyAnimSprite`).
    LinearFlight(LinearFlight),
    ElectricBoltSegment { tile: i32, wide: bool, ticks: u8 },
    ThunderWave { ticks: u8, right_half: bool },
    Electricity { init: (i16, i16), tile: i32, remaining: i32 },
    ElectricOrb { init: (i16, i16), left: i32, period: i32, blink: i32, hidden: bool },
    FlashingSpark(FlashingSpark),
    StaticSpark { init: (i16, i16), rotation: u8, remaining: i32 },
    Gust(gust::Gust),
    LeafParticle(razor_leaf::LeafParticle),
    WebThread { flight: LinearFlight, angle: u8, amplitude: i32 },
    SineWaveProjectile {
        arc: ArcFlight, origin: (i32, i32), same_side: bool, blink: u8, hidden: bool,
    },
    /// AnimCrossChopHand / `AnimCrossChopHand_Step`
    /// (battle_anim_fight.c:512-536): the hand starts on the *target* (every
    /// anim sprite is created there, src/battle_anim.c:395-399), sets off 20 px
    /// to the side args[2] picks (`sprite->hFlip = 1` for the second one) and
    /// 20 up, flies that leg over thirty callbacks, holds eleven, and then
    /// flies the last eight across to the *mirror* of where it started:
    /// `AnimCrossChopHand_Step` lays the second flight from `x + x2` to
    /// `x - x2`, so it covers `-2 * x2` and swings the hand over the mon to
    /// its far side, with `DestroyAnimSprite` stored behind it.
    CrossChop {
        /// 0 = the flight out, 1 = the eleven-call hold, 2 = the flight across.
        phase: u8,
        /// Phase 1's own `++data[5] == 11` counter.
        hold: i32,
        flight: LinearFlight,
        /// Where the first leg left the *base*: `AnimCrossChopHand_Step` folds
        /// `sprite->x2` into `sprite->x` before laying the second leg, and the
        /// port's renderer keeps the creation-time base, so the move has to ride
        /// here (the sprite's `x` is a snapshot).
        carry: (i16, i16),
    },
    /// `gSlidingKickSpriteTemplate` — AnimSlidingKick / `_Step`
    /// (battle_anim_fight.c:547-577): LOW KICK's and ROLLING KICK's foot rides
    /// the target (the sprite is created on its X_2/Y_PIC_OFFSET and
    /// `InitSpritePosToAnimTarget(sprite, TRUE)` only adds args[0]/args[1]) and
    /// slides *itself* `args[2]` px over `args[3]` calls, `args[2]` negated for
    /// a foe attacker, with its `y2` waving on `Sin(data[7] >> 8, args[5])`.
    SlidingKick(SlidingKick),
    /// AnimFistOrFootRandomPos / `…_Step` (battle_anim_fight.c:457-510): the
    /// fist or foot lands somewhere inside args[0]'s battler picture (the
    /// random draw plus args[2]'s anim frame, which is `Random() % 5` when the
    /// script passes a negative) and counts args[1] callbacks down before
    /// destroying itself.  The `gBasicHitSplatSpriteTemplate` it also creates
    /// (data[7]) is not in `gAnimVisualTaskCount` — it cannot hold a
    /// `waitforvisualfinish` — and it sits behind the fist
    /// (`subpriority + 1`), where the ROM's own frames show no ink of its
    /// own; the port draws the fist only.
    FistFootRandomPos {
        left: i32,
        /// The placement's random x/y jitter (`x2`/`y2` on the ROM's sprite).
        jitter: (i16, i16),
    },
    /// AnimThrowProjectile (battle_anim_mons.c:1463-1480): the linear flight
    /// above plus `TranslateAnimHorizontalArc`'s own sine.
    ArcFlight(ArcFlight),
    /// AnimEndureEnergy_Step (battle_anim_effects_1.c:4827-4840): the Endure
    /// spark sits on its battler and rises — `data[0]` counts frames, resets
    /// once it passes `data[1]` (= args[3]) and drops the base a pixel, and
    /// the sprite dies once its own anim table has ended (24 frames plus the
    /// `ANIMCMD_END` call, :1652-1659).  `dy` is the pixels it has risen (the
    /// ROM moves `sprite->y`).
    Endure {
        count: i32,
        period: i32,
        dy: i32,
        anim_left: u32,
        /// The placement its init callback left (`sprite->x/y`).
        init: (i16, i16),
    },
    /// The `SlideMonToOffset*` / `SlideMonToOriginalPos` family: an invisible
    /// utility sprite walks its *battler* along
    /// `TranslateSpriteLinearByIdFixedPoint` (battle_anim_mons.c:635-649) —
    /// `data[0]` calls of the `data[1]`/`data[2]` sub-pixel deltas that
    /// `InitSpriteDataForLinearTranslation` (:977-987) computed, each of them
    /// writing the accumulator's high half onto the mon's `x2`/`y2`.
    ///
    /// One machine covers all three templates because the ROM's own bodies are
    /// the same walk with two knobs: where the accumulator starts (0 for
    /// `...ToOffset`, the mon's `x2 << 8` for `...AndBack` — which is why the
    /// two agree frame for frame on the *step* and disagree on where they
    /// begin) and what `data[0]` running out does.  `...ToOriginalPos` is the
    /// third shape: its accumulator starts at 0 too, but its own `_Step` adds
    /// the mon's starting `x2`/`y2` back on (`data[5]`/`data[6]`) and clears
    /// the axes `args[1]` names instead of installing a stored callback.
    SlideMon {
        /// Which of the script's two sprites slides (ANIM_ATTACKER/…_TARGET).
        side: i32,
        /// data[0]: the calls left before the end call (see [`SlideEnd`]).
        left: i32,
        /// data[1]/data[2]: `InitSpriteDataForLinearTranslation`'s per-call
        /// deltas (its s16 quotient).
        dx: i32,
        dy: i32,
        /// data[3]/data[4]: the sub-pixel accumulators, s16 like the ROM's.
        acc_x: i32,
        acc_y: i32,
        /// data[5]/data[6]: what `...ToOriginalPos` adds back onto the
        /// accumulator's high half — the mon's own `x2`/`y2` as they stood
        /// when the sprite was made.  Zero for the other two, whose walk is
        /// absolute.
        base_x: i32,
        base_y: i32,
        end: SlideEnd,
    },
    /// AnimFlyingSandCrescent (battle_anim_rock.c:484-523): the crescent
    /// crosses the screen at args[1]/256 px a frame (dropping args[2]/256)
    /// and dies at x + x2 outside [-32, DISPLAY_WIDTH + 32].
    FlyingSand {
        x: i32,
        x2: i32,
        frac_x: i32,
        frac_y: i32,
        vx: i32,
        vy: i32,
        /// data[5]: the sprite flies right (dies off x = 272) or, for an
        /// enemy attacker's flipped copy, left (dies off x = -32).
        leftward: bool,
    },
    /// `RunStoredCallbackWhenAffineAnimEnds` (battle_anim_mons.c:701-705) with
    /// a stored destroy: the hit-splat family's four affine-driven callbacks
    /// (battle_anim_normal.c:911-969) leave the sprite's life to its own affine
    /// animation, whose variant an argument picked at creation.  The call that
    /// finds `affineAnimEnded` only installs the stored callback, so the
    /// destroy lands one call later — or `timer` calls later for
    /// `AnimHitSplatPersistent`'s `DestroyAnimSpriteAfterTimer`.
    SplatAffine {
        swapped: bool,
        /// `InitSpritePosToAnimAttacker`/`…Target`'s placement (args[0]
        /// through `SetAnimSpriteInitialXOffset`, args[1] on top) relative to
        /// the anchor the sprite renders from.
        init: (i16, i16),
        /// `AnimHitSplatRandom`'s own `x2`/`y2` (`Random() % 48 - 24` and
        /// `Random() % 24 - 12`): the sprite's `offset()`.  Zero for the other
        /// three.
        jitter: (i16, i16),
        /// `AnimHitSplatPersistent`'s `data[0]` (`args[4]`): with the timer
        /// stored, `DestroyAnimSpriteAfterTimer` (battle_anim_flying.c:533-545)
        /// destroys on the call that finds it `<= 0`.
        timer: Option<i32>,
    },
    /// AnimCrossImpact (battle_anim_normal.c:971-981): the cross-impact art is
    /// placed like a splat and then hands the sprite to `WaitAnimForDuration`
    /// with `data[0] = args[3]` — destroyed on the call that finds the counter
    /// 0, like `Countdown`, but it carries the placement its own init callback
    /// left.
    CrossImpact {
        left: i32,
        init: (i16, i16),
    },
    /// `AnimMovePowderParticle` / `_Step` (battle_anim_effects_1.c:2227-2261):
    /// Sleep Powder, Stun Spore and Poison Powder share this one particle.  It
    /// keeps the position `Cmd_createsprite` gave it (the target's own origin)
    /// plus args[0]/args[1], falls by `data[2] >> 8` a call while `data[2]`
    /// takes args[3] (a sub-pixel speed, s16 like the ROM's own `data[]`), and
    /// waves on `Sin(data[5], args[4])` with the angle advancing args[5] a call
    /// (`& 0xFF`) — the amplitude goes *negative* when the attacker is on the
    /// enemy side.  `data[0] = args[2]` counts the calls down; the call that
    /// finds it 0 destroys the sprite.
    PowderParticle {
        left: i32,
        speed: i32,
        /// data[2]: the sub-pixel y accumulator (s16).
        acc: i32,
        /// data[3]: `args[4]`, mirrored by the attacker's side.
        amplitude: i32,
        /// data[4]: the per-call angle step (`args[5]`).
        wave: i32,
        /// data[5]: the running angle, 0..255.
        angle: i32,
        /// The last reported `sprite->x2` / `sprite->y2` (the ROM writes both
        /// *before* stepping their own state).
        x2: i32,
        y2: i32,
    },
    /// `AnimStringWrap` / `_Step` (battle_anim_bug.c:283-307): String Shot's
    /// string ball sits on the target (`SetAverageBattlerPositions(target, 0,
    /// …)`, i.e. `BATTLER_COORD_X`/`Y` — the *centre* — with args[0] mirrored
    /// by the attacker's side, args[1] and 8 more for a player target), blinks
    /// (every third call flips `invisible`) and dies on its 51st call.
    StringWrap {
        /// data[0]: the blink counter (`++ … == 3`).
        blink: i32,
        /// data[1]: the call counter (`++ … == 51` destroys).
        age: i32,
        hidden: bool,
        init: (i16, i16),
    },
    /// `TranslateSpriteLinearFixedPoint` (battle_anim_mons.c:576-590) with the
    /// state `AnimGrantingStars` leaves it (battle_anim_effects_1.c:4159-4171):
    /// the star walks by a *constant* per-call delta — the delta came from
    /// args[3]/args[4] into `data[1]`/`data[2]` (eighths of a pixel), so Cosmic
    /// Power's two stars (`…, 0, 0, 32, 60`) only rise 1px every eight calls —
    /// for `data[0]` = args[5] calls.  The call that finds the counter empty
    /// installs the destroy `AnimGrantingStars` stored in `data[6]` and the one
    /// after it runs: the sprite is on screen for one more call, the same
    /// two-call tail `LinearFlight` has.
    LinearFixedPoint {
        image: SpriteImage,
        /// data[0]: the calls left before the stored callback is installed.
        left: i32,
        /// data[1]/data[2]: the per-call deltas (s16, like the ROM's `data[]`).
        vx: i32,
        vy: i32,
        /// data[3]/data[4]: the sub-pixel accumulators.
        acc_x: i32,
        acc_y: i32,
        swapped: bool,
        x2: i32,
        y2: i32,
        init: (i16, i16),
    },
    /// `AnimVoltTackleOrbSlide` / `_Step` (battle_anim_electric.c:900-926): Volt
    /// Tackle's orb lands on the attacker (`BATTLER_COORD_X_2` /
    /// `Y_PIC_OFFSET`) and grows in place — `case 0`'s `++data[1] > 40` — and
    /// then slides `data[7]` = ±16px a call (the attacker's *own mon sprite*
    /// slides with it, which the port carries as the anchor's `x2`), destroyed
    /// the call `(u16)(x + 80) > 400`: the player's orb leaves the right edge at
    /// +320, a foe's the left at -80.
    VoltOrbSlide {
        /// data[0]: 0 while the orb grows, 1 while it slides.
        state: i32,
        /// data[1]: the growth's counter.
        gate: i32,
        /// data[7]: the slide's step, negative for a foe attacker.
        step: i32,
        /// The orb's live x, starting on the attacker's `X_2`.
        x: i32,
        /// That starting x — the anchor the renderer adds to the sprite's own
        /// offsets, so the drift is measured from here.
        start_x: i32,
    },
    /// `AnimSleepLetterZ` / `_Step` (battle_anim_effects_1.c:4242-4273): REST's
    /// letter Z is planted on the attacker (args[0] to the right for a player
    /// attacker, to the left for a foe's, args[1] down) and drifts: `y2 =
    /// -(data[0] / 40)` with `data[0]` accumulating `data[1]` = 1, 2, 3 … a call
    /// (the Z rises, ever faster) and `x2 = data[4] / 10` with `data[4]` taking
    /// `data[3] * 2` a call — +1 for a player attacker, -1 for a foe's, whose
    /// copy also starts the mirrored affine anim.  `++data[1] > 60` destroys
    /// the sprite on its 61st call.
    SleepLetterZ {
        /// data[0]: the rise accumulator (the call numbers' own run-sum).
        rise: i32,
        /// data[1]: the call counter.
        age: i32,
        /// data[3]: +1 (player attacker) or -1 (foe), the drift's direction.
        drift: i32,
        /// data[4]: the drift accumulator.
        acc: i32,
        x2: i32,
        y2: i32,
        /// `SetSpriteCoordsToAnimAttackerCoords` + args[0]/args[1]: the anchor
        /// offset the two of them leave (args[0] flips for a foe attacker).
        init: (i16, i16),
    },
    /// `AnimYawnCloud` / `_Step` (battle_anim_effects_3.c:3459-3486) over its
    /// two position helpers (:3441-3457): the cloud starts on the *attacker*
    /// and walks to the *target* — the spot `Cmd_createsprite` planted it on —
    /// over a fixed 64 calls with `x`/`y` read back from the sixteenths-of-a-
    /// pixel accumulators, while `y2 = Sin(angle, 8)` waves it (`angle =
    /// data[0] * 8 & 0xFF`, an eight-pixel wave with a 32-call period).  Past
    /// its 58th call it flashes: every second call bumps `data[2]`, sets
    /// `invisible = data[2] & 1`, and the call that takes it past 3 destroys
    /// the sprite.
    YawnCloud {
        /// data[0]: the call counter.
        age: i32,
        /// data[1]: the two-call gate the flash runs on.
        flash: i32,
        /// data[2]: the flash counter.
        count: i32,
        /// data[4]/data[5]: the position accumulators (1/16 px).
        acc_x: i32,
        acc_y: i32,
        /// data[6]/data[7]: the per-call steps (`(dest - start) << 4 / 64`).
        step_x: i32,
        step_y: i32,
        /// `sprite->x` / `y` as `UpdateYawnCloudPosition` leaves them.
        x: i32,
        y: i32,
        y2: i32,
        hidden: bool,
        /// `InitYawnCloudPosition`'s startX/startY (the attacker's own coords),
        /// the origin the renderer's anchor-relative placement is measured from.
        start: (i16, i16),
        /// The anchor-relative placement that start leaves (`start` minus the
        /// anchor the sprite renders from).
        init: (i16, i16),
    },
    /// `AnimWishStar` / `_Step` (battle_anim_effects_3.c:2077-2113): the star
    /// enters from the edge *opposite* the attacker — `x = -16` for a foe
    /// attacker, `DISPLAY_WIDTH + 16` for the player's — at y = 0, then flies
    /// by `data[0] += 72` → `x2 = ∓(data[0] >> 4)` and `data[1] += 16` →
    /// `y2 += data[1] >> 8`, dropping a mini twinkling star every third call,
    /// and dies once `x + x2 + 32` leaves the screen.  That test is on a `u32`,
    /// so the player's star — whose `x2` walks *past* the left edge — is
    /// destroyed the call the sum goes negative, while a foe's crosses
    /// `DISPLAY_WIDTH + 64` the ordinary way.
    WishStar {
        /// data[0]: the x accumulator (72 a call).
        acc_x: i32,
        /// data[1]: the y accumulator (16 a call).
        acc_y: i32,
        /// data[2]: the call counter (a mini star every third).
        age: i32,
        x2: i32,
        y2: i32,
        /// The sprite's own absolute x/y (`AnimWishStar`'s edge, and 0).
        x: i32,
        y: i32,
        /// A foe attacker's star walks `x2` *positive* (in from the left
        /// edge); the player's walks it negative, in from the right one.
        mirrored: bool,
        /// What the mini stars are born from: this sprite's own anchor-relative
        /// placement, its side, and its sheet tag.
        init: (i16, i16),
        side: i32,
        tag: i32,
    },
    /// `AnimMiniTwinklingStar` / `_Step` (battle_anim_effects_3.c:2115-2160):
    /// the starlets `AnimWishStar_Step` drops every third call.  Their init
    /// draws one of the gold-stars sheet's two 8x8 bottom tiles (`oam.tileNum
    /// += 4`, or 5 unless `Random() & 3 == 0`) and sets `y2` to `Random() & 7`,
    /// negated when that is above 3; the step blinks them every second call for
    /// their first 30, flips the blink the other way through 30-60, and
    /// `DestroySprite` — not `DestroyAnimSprite`: `CreateSpriteAndAnimate` never
    /// counted them in `gAnimVisualTaskCount` — ends it on the 61st call.
    MiniStar {
        /// data[0]: the call counter.
        age: i32,
        /// data[1]: the blink's own counter.
        blink: i32,
        hidden: bool,
        /// The `Random() & 7` (negated above 3) `AnimMiniTwinklingStar` parks
        /// in `sprite->y2`.
        y2: i32,
    },
    /// `AnimRockTomb` / `AnimRockTomb_Step` (battle_anim_rock.c:715-744): ROCK
    /// TOMB's four falling rocks.  `Cmd_createsprite` plants each of them on
    /// the target's own `X_2`/`Y_PIC_OFFSET` (src/battle_anim.c:397-400) and
    /// the init callback only writes `x2` = args[0]; args[1] is *not* a
    /// placement — the ROM parks it in `data[2]` as the parabola's base y,
    /// `data[3]` launches from `-args[2]`, `data[0]` accelerates it by 3, 4,
    /// 5 … a call and `data[1]` = args[3] is how many calls the landed rock
    /// then stays up.  The creation frame's own call (`CreateSpriteAndAnimate`
    /// chains an `AnimateSprite` behind the init) already runs the first
    /// `…_Step`, so `sprite_machine` seeds the state one call in.
    RockTomb {
        /// data[2]: the base y the parabola rides on (args[1]).
        base: i32,
        /// data[3]: the running offset — `y2 = base + acc` while it is *not*
        /// zero (s16 like the ROM's own `data[]`).
        acc: i32,
        /// data[0]: the per-call acceleration, `++`'d every parabola call.
        accel: i32,
        /// data[1]: the frames counted down once `acc` has been clamped to 0;
        /// the call that takes it to 0 destroys the sprite.
        hold: i32,
        /// `sprite->y2` as the last parabola call left it (the hold leaves it
        /// where the clamp put it).
        y2: i32,
        /// The placement the init callback leaves: `sprite->x` is the raw
        /// `X_2` the renderer's anchor already supplies, `sprite->y` the raw
        /// `Y_PIC_OFFSET` — with args[0] riding `x2` and args[1] only entering
        /// through `y2`, i.e. `(args[0], 0)` here.
        init: (i16, i16),
    },
    /// `AnimRedX` / `AnimRedX_Step` (src/battle_anim_psychic.c:781-800):
    /// `gRedXSpriteTemplate`, the red X IMPRISON stamps on its user and ROCK
    /// TOMB leaves over its target.  The init callback only re-places the
    /// sprite when args[0] is 0 (the attacker's own `X_2`/`Y_PIC_OFFSET`;
    /// `Cmd_createsprite` plants every sprite on the *animation target*,
    /// src/battle_anim.c:397-400) and parks args[1] in `data[0]`; the step then
    /// blinks `invisible` on `data[1] & 1` over the last ten calls and destroys
    /// the sprite when `data[1] == data[0]`, so it is on screen `args[1]` frames
    /// and the call after them destroys it (M1051).
    RedX {
        /// data[0]: args[1], the call the sprite dies on.
        timer: i32,
        /// data[1]: the call counter, 0 on the creation frame's own call.
        age: i32,
        /// `sprite->invisible` as the last step left it.
        hidden: bool,
    },
}

impl SpriteMachine {
    /// Runs one callback step; returns false when DestroyAnimSprite fired.
    /// `affine_ended` is the sprite's own affine runner's flag as of the *start*
    /// of this frame (the ROM's `AnimateSprites` calls the callback before
    /// `AnimateSprite`, so a callback only ever sees the previous frame's
    /// result).
    fn step(&mut self, ctx: &mut AnimCtx, affine_ended: bool) -> bool {
        match self {
            Self::SpitUpOrb { age, duration, .. } => {
                *age += 1;
                *age <= *duration
            }
            Self::SwallowOrb { init, velocity, y2 } => {
                *y2 -= *velocity >> 8;
                *velocity -= 96;
                i32::from(init.1) + i32::from(*y2) <= 0
            }
            Self::Recycle { age, .. } => {
                *age += 1;
                // AnimRecycle_Step changes one coefficient every two callbacks.
                // Each fade takes 64 callbacks, with ten at full opacity between them.
                let (eva, evb) = match *age {
                    1..=64 => {
                        let change = *age / 2;
                        (change.div_ceil(2), 16 - change / 2)
                    }
                    65..=74 => (16, 0),
                    75..=138 => {
                        let change = (*age - 74) / 2;
                        (16 - change.div_ceil(2), change / 2)
                    }
                    _ => return false,
                };
                *ctx.blend_eva = Some(eva);
                *ctx.blend_evb = Some(evb);
                true
            }
            SpriteMachine::BatonPass(ball) =>
                ball.step(&mut ctx.picture_matrix[ctx.attacker_slot], &mut ctx.picture_alpha[ctx.attacker_slot]),
            SpriteMachine::TrickBag(bag) => bag.step(affine_ended),
            SpriteMachine::SafariProjectile(projectile) => projectile.step(ctx.safari.as_mut().expect("Safari projectile owner")),
            // RunStoredCallbackWhenAffineAnimEnds installs DestroySpriteAndMatrix.
            // AnimSpriteOnMonPos calls it directly on the first END observation.
            SpriteMachine::AffineOnMon {store_destroy,..} => !affine_ended || std::mem::take(store_destroy),
            SpriteMachine::FallingAngerMark { wait, falling, y2, .. } => {
                if *wait != 0 {
                    *wait -= 1;
                } else {
                    *falling += 1;
                    *y2 += i16::from(*falling) * 128 >> 8;
                }
                *y2 <= 64
            }
            SpriteMachine::Conversion2 {sprite,image,actor_pic_delta,..} => {
                let actor = &ctx.battlers[ctx.attacker_slot];
                let alive = sprite.step([actor.coord_x() as i16, (actor.coord_y() as i16).wrapping_add(*actor_pic_delta)]);
                if alive {
                    image.state.paused = sprite.paused;
                    image.state.advance(&image.commands, true).expect("native Conversion 2 image program");
                }
                alive
            }
            SpriteMachine::PresentBag(bag) => bag.step(),
            SpriteMachine::PresentHeal {count,velocity,y2,image,..} => {
                *count = count.wrapping_add(1);
                *y2 = velocity.wrapping_mul(*count);
                if image.state.ended {false} else {image.advance(); true}
            }
            SpriteMachine::PresentOnMon {image,..} => {
                if image.state.ended || affine_ended {false} else {image.advance(); true}
            }
            SpriteMachine::GreenStar {group,part,..}=>group.lock().unwrap().step(*part),
            SpriteMachine::Countdown { left } => {
                if *left > 0 {
                    *left -= 1;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::Lunge {
                leg,
                left,
                reversed,
                stored_callback,
                vel,
                vertical,
                target_side,
            } => {
                if *left > 0 {
                    *left -= 1;
                    let anchor = ctx.anchor_mut(*target_side);
                    if *vertical {
                        anchor.y2 += *vel;
                    } else {
                        anchor.x2 += *vel;
                    }
                    true
                } else if !*stored_callback {
                    // TranslateSpriteLinearById installs the stored callback;
                    // ReverseHorizontalLungeDirection or Destroy runs next time.
                    *stored_callback = true;
                    true
                } else if !*reversed {
                    *reversed = true;
                    *stored_callback = false;
                    *left = *leg;
                    *vel = -*vel;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::Endure {
                count,
                period,
                dy,
                anim_left,
                ..
            } => {
                *count += 1;
                if *count > *period {
                    *count = 0;
                    *dy -= 1;
                }
                *dy -= *count;
                *anim_left = anim_left.saturating_sub(1);
                *anim_left > 0
            }
            SpriteMachine::SlideMon {
                side,
                left,
                dx,
                dy,
                acc_x,
                acc_y,
                base_x,
                base_y,
                end,
            } => {
                if *left > 0 {
                    *left -= 1;
                    let (x, y) = slide_accumulate(acc_x, acc_y, *dx, *dy);
                    let anchor = ctx.anchor_mut(*side);
                    anchor.x2 = x + *base_x;
                    anchor.y2 = y + *base_y;
                    true
                } else {
                    match end {
                        // SlideMonToOriginalPos_Step's own `data[0] == 0` half:
                        // the same call clears the axes args[1] picked and
                        // destroys the sprite.
                        SlideEnd::OriginalPos { dir } => {
                            let anchor = ctx.anchor_mut(*side);
                            if *dir == 0 || *dir == 1 {
                                anchor.x2 = 0;
                            }
                            if *dir == 0 || *dir == 2 {
                                anchor.y2 = 0;
                            }
                            false
                        }
                        SlideEnd::Offset | SlideEnd::Back { .. } => {
                            if *left == 0 {
                                // TranslateSpriteLinearByIdFixedPoint's own
                                // else branch: the call that finds data[0]
                                // empty only installs the stored callback
                                // (`SetCallbackToStoredInData6`), so the destroy
                                // still waits a frame.
                                *left = -1;
                                true
                            } else {
                                if let SlideEnd::Back { back: true } = end {
                                    // SlideMonToOffsetAndBack_End: the battler
                                    // returns to its resting sub-pixel.
                                    let anchor = ctx.anchor_mut(*side);
                                    anchor.x2 = 0;
                                    anchor.y2 = 0;
                                }
                                false
                            }
                        }
                    }
                }
            }
            SpriteMachine::SplatAffine { swapped, timer, .. } => {
                if *swapped {
                    // The stored callback is in place: `DestroyAnimSprite`
                    // (Basic/Random/OnMonEdge) or `DestroyAnimSpriteAfterTimer`
                    // (Persistent — `if (sprite->data[0]-- <= 0)`), whose
                    // post-decrement means the call that finds the counter 0 is
                    // the one that destroys the sprite.
                    return match timer {
                        None => false,
                        Some(left) => {
                            if *left <= 0 {
                                false
                            } else {
                                *left -= 1;
                                true
                            }
                        }
                    };
                }
                if affine_ended {
                    // RunStoredCallbackWhenAffineAnimEnds: install the stored
                    // callback and stay up this frame.
                    *swapped = true;
                }
                true
            }
            // AnimCrossImpact: `WaitAnimForDuration` with `data[0] = args[3]`,
            // destroyed on the call that finds the counter 0 — the same
            // machine as `Countdown`, but its init callback left the sprite at
            // `InitSpritePosToAnim…(sprite, TRUE)`'s placement.
            SpriteMachine::CrossImpact { left, .. } => {
                if *left > 0 {
                    *left -= 1;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::PowderParticle {
                left,
                speed,
                acc,
                amplitude,
                wave,
                angle,
                x2,
                y2,
            } => {
                if *left > 0 {
                    *left -= 1;
                    // The ROM writes the two offsets *first*, from the state as
                    // it stands, and only then advances the accumulator and the
                    // angle (`data[2] += data[1]`, `data[5] = (data[5] +
                    // data[4]) & 0xFF`).
                    *y2 = ((*acc as i16) >> 8) as i32;
                    *acc = (*acc as i16).wrapping_add(*speed as i16) as i32;
                    *x2 = firered_data::trig::sin_scaled((*angle & 0xFF) as u8, *amplitude);
                    *angle = (*angle + *wave) & 0xFF;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::StringWrap {
                blink,
                age,
                hidden,
                ..
            } => {
                *blink += 1;
                if *blink == 3 {
                    *blink = 0;
                    *hidden = !*hidden;
                }
                *age += 1;
                *age != 51
            }
            SpriteMachine::LinearFixedPoint {
                image, left,
                vx,
                vy,
                acc_x,
                acc_y,
                swapped,
                x2,
                y2,
                ..
            } => {
                image.advance();
                if *left > 0 {
                    *left -= 1;
                    // `data[3] += data[1]` on s16 fields, then `>> 8`: the
                    // accumulators wrap like the ROM's own `data[]`.
                    *acc_x = (*acc_x as i16).wrapping_add(*vx as i16) as i32;
                    *acc_y = (*acc_y as i16).wrapping_add(*vy as i16) as i32;
                    *x2 = *acc_x >> 8;
                    *y2 = *acc_y >> 8;
                    true
                } else if !*swapped {
                    // SetCallbackToStoredInData6 — the stored destroy runs on
                    // the next call, so this one keeps the sprite up.
                    *swapped = true;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::VoltOrbSlide {
                state,
                gate,
                step,
                x,
                ..
            } => match *state {
                0 => {
                    *gate += 1;
                    if *gate > 40 {
                        *state += 1;
                    }
                    true
                }
                _ => {
                    *x += *step;
                    ctx.anchor_mut(ANIM_ATTACKER).x2 += *step;
                    // `(u16)(sprite->x + 80) > 400`: the sum is truncated to a
                    // u16 *before* the compare, so a foe's orb, whose x runs
                    // negative, trips it on the wrap like the player's does on
                    // the far edge.
                    ((*x + 80) as u16) <= 400
                }
            },
            SpriteMachine::SleepLetterZ {
                rise,
                age,
                drift,
                acc,
                x2,
                y2,
                ..
            } => {
                // The ROM assigns both offsets from the state as it stands and
                // only then advances it, and the divisions truncate toward zero
                // (C's `/`, unlike Rust's `/` for negatives — `drift` is -1 for
                // a foe attacker's Z).
                *y2 = -div_trunc(*rise, 0x28);
                *x2 = div_trunc(*acc, 10);
                *acc += *drift * 2;
                *rise += *age;
                *age += 1;
                *age <= 60
            }
            SpriteMachine::YawnCloud {
                age,
                flash,
                count,
                acc_x,
                acc_y,
                step_x,
                step_y,
                x,
                y,
                y2,
                hidden,
                ..
            } => {
                *age += 1;
                let angle = (*age * 8) & 0xFF;
                *acc_x = (*acc_x as i16).wrapping_add(*step_x as i16) as i32;
                *acc_y = (*acc_y as i16).wrapping_add(*step_y as i16) as i32;
                *x = *acc_x >> 4;
                *y = *acc_y >> 4;
                *y2 = firered_data::trig::sin_scaled(angle as u8, 8);
                if *age > 58 {
                    *flash += 1;
                    if *flash > 1 {
                        *flash = 0;
                        *count += 1;
                        *hidden = *count & 1 == 1;
                        if *count > 3 {
                            return false;
                        }
                    }
                }
                true
            }
            SpriteMachine::WishStar {
                acc_x,
                acc_y,
                age,
                x2,
                y2,
                x,
                y,
                mirrored,
                init,
                side,
                tag,
            } => {
                *acc_x += 72;
                *x2 = if *mirrored { *acc_x >> 4 } else { -(*acc_x >> 4) };
                *acc_y += 16;
                *y2 = (*y2 as i16).wrapping_add((*acc_y >> 8) as i16) as i32;
                *age += 1;
                if *age % 3 == 0 {
                    // CreateSpriteAndAnimate(&gMiniTwinklingStarSpriteTemplate,
                    // x + x2, y + y2, subpriority + 1) — the starlet is drawn
                    // from the same anchor as this sprite, so its own
                    // placement is this one's plus the drift, and its rank is
                    // one behind the parent's (battle_anim_effects_3.c:2103-2107).
                    let rand = ctx.random() & 3;
                    let mut y_jitter = ctx.random() & 7;
                    if y_jitter > 3 {
                        y_jitter = -y_jitter;
                    }
                    ctx.spawned.push(AnimSprite {
                        template: "gMiniTwinklingStarSpriteTemplate".to_string(),
                        kind: SpriteKind::Particle,
                        side: *side,
                        x: init.0 + *x2 as i16,
                        y: init.1 + *y2 as i16,
                        anchor_override: None,
                        tag: *tag,
                        // `oam.tileNum += 4`, or 5 unless `Random() & 3 == 0`
                        // drew the first of the sheet's two 8x8 bottom tiles.
                        variant: usize::from(rand != 0),
                        flip: (false, false),
                        subpriority: ctx.sprite_subpriority + 1,
                        oam_priority: ANIM_OAM_PRIORITY,
                        oam_order: usize::MAX, gust_palette_rotation: 0,
                        age: 0,
                        machine: SpriteMachine::MiniStar {
                            age: 0,
                            blink: 0,
                            hidden: false,
                            y2: y_jitter,
                        },
                        default_lifetime: false,
                        affine: None,
                        // `CreateSpriteAndAnimate` adds nothing to
                        // `gAnimVisualTaskCount`, so no `waitforvisualfinish`
                        // can see the starlets.
                        counted: false,
                    });
                }
                (*x + *x2 + 32) as u32 <= (DISPLAY_WIDTH + 64) as u32
            }
            SpriteMachine::MiniStar { age, blink, hidden, .. } => {
                *age += 1;
                if *age < 30 {
                    *blink += 1;
                    if *blink == 2 {
                        *hidden = !*hidden;
                        *blink = 0;
                    }
                } else {
                    if *blink == 2 {
                        *hidden = false;
                    }
                    if *blink == 3 {
                        *hidden = true;
                        *blink = -1;
                    }
                    *blink += 1;
                }
                *age <= 60
            }
            SpriteMachine::RedX { timer, age, hidden } => red_x_step(timer, age, hidden),
            SpriteMachine::ConstrictBinding {released,repeats,restart,..} => {
                *restart=false;
                if !*released {if ctx.arg7 as u16==0xffff {*released=true;}return true;}
                if affine_ended {*repeats-=1;if *repeats<=0 {return false;}*restart=true;}
                true
            }
            SpriteMachine::CuttingSlice(slice) => slice.step(),
            SpriteMachine::Fixed { total, age } => {
                *age += 1;
                *age < *total
            }
            SpriteMachine::Confetti { count } => {
                *count += 1;
                *count < 31
            }
            SpriteMachine::FadeBound => ctx.fade_active(),
            SpriteMachine::ComplexBlend(blend) => {
                let (alive, write) = blend.step(ctx.fade_active());
                if let Some(write) = write {
                    write.apply(ctx.bg_palette_blend, ctx.mon_palette_blend, ctx.raw_bg_base, ctx.raw_bg_faded);
                }
                alive
            }
            SpriteMachine::NoiseLine {
                frac_x,
                frac_y,
                vx,
                vy,
                x2,
                y2,
                left,
            } => {
                if *left > 0 {
                    *left -= 1;
                }
                *frac_x += *vx;
                *frac_y += *vy;
                *x2 = *frac_x >> 8;
                *y2 = *frac_y >> 8;
                *left != 0
            }
            SpriteMachine::MusicNote { x, y, vx, vy } => {
                *x += *vx;
                *y += *vy;
                let (sx, sy) = (*x >> 4, *y >> 4);
                sx >= -16
                    && sx <= DISPLAY_WIDTH + 16
                    && sy >= -16
                    && sy <= DISPLAY_HEIGHT - 32
            }
            SpriteMachine::EruptionRock(rock) => rock.step(),
            SpriteMachine::FallingRock(rock) => rock.step(),
            SpriteMachine::FlyingSand {
                x,
                x2,
                frac_x,
                frac_y,
                vx,
                vy,
                leftward,
            } => {
                *frac_x += *vx;
                *frac_y += *vy;
                *x2 += *frac_x >> 8;
                *frac_x &= 0xFF;
                *frac_y &= 0xFF;
                let px = *x + *x2;
                // Only the far edge is tested, per the flight's direction.
                if *leftward {
                    px >= -32
                } else {
                    px <= DISPLAY_WIDTH + 32
                }
            }
            SpriteMachine::LinearFlight(flight) => flight.step(),
            SpriteMachine::ElectricOrb { left, period, blink, hidden, .. } => {
                *blink -= 1;
                if *blink == -1 {
                    *hidden = !*hidden;
                    *blink = *period;
                }
                *left -= 1;
                *left >= 0
            }
            SpriteMachine::FlashingSpark(spark) => spark.step(),
            SpriteMachine::LeafParticle(leaf) => leaf.step(),
            SpriteMachine::Gust(gust) => gust.step(affine_ended),
            SpriteMachine::ElectricBoltSegment { ticks, .. } => {
                *ticks += 1;
                *ticks < 15
            }
            SpriteMachine::ThunderWave { ticks, .. } => {
                *ticks += 1;
                *ticks < 51
            }
            SpriteMachine::StaticSpark { remaining, .. } | SpriteMachine::Electricity { remaining, .. } => {
                *remaining -= 1;
                *remaining >= 0
            }
            SpriteMachine::SineWaveProjectile { arc, origin, same_side, blink, hidden } => {
                // AnimTranslateLinearSingleSineWave_Step renews the linear counter
                // every call. Stars and leaves fly past the target to the screen edge.
                let previous = arc.angle;
                arc.flight.left = 1;
                arc.step();
                if *same_side && *blink == 0 && previous > 200 && arc.angle < 56 {
                    *blink = 1;
                }
                if *blink > 0 {
                    *hidden = !*hidden;
                    *blink += 1;
                }
                let x = origin.0 + arc.flight.x2;
                let y = origin.1 + arc.flight.y2;
                *blink < 30 && (-16..=DISPLAY_WIDTH + 16).contains(&x) && (-16..=DISPLAY_HEIGHT).contains(&y)
            }
            SpriteMachine::WebThread { flight, angle, amplitude } => {
                if !flight.step_direct() {
                    return false;
                }
                flight.x2 += firered_data::trig::sin_scaled(*angle, *amplitude);
                *angle = angle.wrapping_add(13);
                true
            }
            SpriteMachine::ArcFlight(arc) | SpriteMachine::SkillSwapOrb(arc) => arc.step(),
            // AnimSlidingKick_Step's own walk: unlike `LinearFlight`'s, the
            // call that finds `data[0]` empty is the `DestroyAnimSprite` one
            // itself (there is no stored callback to install first).
            SpriteMachine::SlidingKick(kick) => kick.call(),
            SpriteMachine::CrossChop { phase, hold, flight, carry } => match *phase {
                // The thirty-call flight out.  Its swap frame (the call that
                // finds data[0] empty and parks the stored
                // `AnimCrossChopHand_Step`) is the one that moves the machine
                // on; `LinearFlight::step`'s own two-stage tail is exactly
                // that, so phase 0 only has to watch for it.
                0 => {
                    let alive = flight.step();
                    if flight.left < 0 {
                        *phase = 1;
                        *hold = 11;
                    }
                    alive
                }
                // `AnimCrossChopHand_Step`'s `++data[5] == 11`: eleven calls
                // with the hand parked, the last one laying the flight across
                // — data[2]/data[4] = `x - x2` / `y - y2` with `x += x2`
                // first, i.e. from where the hand is to the mirror of the
                // base it started from, `-2 * x2` in all (:530-536).
                1 => {
                    *hold -= 1;
                    if *hold == 0 {
                        let (x2, y2) = (flight.x2, flight.y2);
                        let start = (flight.init.0 as i32 + x2, flight.init.1 as i32 + y2);
                        let dest = (flight.init.0 as i32 - x2, flight.init.1 as i32 - y2);
                        let mut across = LinearFlight::new(8, start, dest);
                        across.init = flight.init;
                        *flight = across;
                        // `sprite->x += sprite->x2` — the base moves under the
                        // sprite, which the renderer's fixed `x` cannot, so the
                        // offset carries it from here on.
                        *carry = (
                            carry.0.wrapping_add(x2 as i16),
                            carry.1.wrapping_add(y2 as i16),
                        );
                        *phase = 2;
                    }
                    true
                }
                // The eight-call flight across, `DestroyAnimSprite` behind it.
                _ => flight.step(),
            },
            // AnimFistOrFootRandomPos_Step (:495-510): data[0] counts down and
            // the call that finds it empty destroys the fist (the ROM frees the
            // splat it made in data[7] from the same callback; the port does not
            // draw that one — see `FistFootRandomPos` above).
            SpriteMachine::FistFootRandomPos { left, .. } => {
                if *left > 0 {
                    *left -= 1;
                    true
                } else {
                    false
                }
            }
            SpriteMachine::VoltBolt { left } => {
                if *left > 0 {
                    *left -= 1;
                }
                if *left == 0 {
                    *ctx.awaited -= 1;
                    false
                } else {
                    true
                }
            }
            // AnimRockTomb_Step: the parabola while `data[3]` is non-zero
            // (each call writes `y2` and then steps the accumulator by the
            // acceleration, which itself grows), the hold's countdown after
            // it has been clamped.
            SpriteMachine::RockTomb { base, acc, accel, hold, y2, .. } => {
                if *acc != 0 {
                    *y2 = *base + *acc;
                    *acc += *accel;
                    *accel += 1;
                    if *acc > 0 {
                        *acc = 0;
                    }
                    true
                } else {
                    *hold -= 1;
                    *hold != 0
                }
            }
        }
    }

    /// The sprite's own anchor-relative x/y when its init callback re-places
    /// it (`SetAnimSpriteInitialXOffset` / `InitSpritePosToAnimTarget`): the
    /// raw createsprite argv are only the *caller's* offsets, and the ROM's
    /// `sprite->x` is what the flight and the renderer both start from.
    /// None = the argv already are the placement.
    fn init_offsets(&self) -> Option<(i16, i16)> {
        match self {
            SpriteMachine::CuttingSlice(slice) => Some(slice.init),
            SpriteMachine::BatonPass(_) => Some((0, 0)),
            SpriteMachine::SafariProjectile(projectile) => Some(projectile.init),
            SpriteMachine::AffineOnMon {init,..} | SpriteMachine::FallingAngerMark {init,..} => Some(*init),
            SpriteMachine::Conversion2 {init,..} | SpriteMachine::SwallowOrb {init,..} => Some(*init),
            SpriteMachine::SpitUpOrb { .. } => Some((0, 0)),
            SpriteMachine::Recycle { top_offset, .. } => Some((0, *top_offset)),
            SpriteMachine::TrickBag(bag) => Some(bag.init),
            SpriteMachine::PresentBag(bag) => Some(bag.init),
            SpriteMachine::PresentHeal {init,..} | SpriteMachine::PresentOnMon {init,..} => Some(*init),
            SpriteMachine::GreenStar {init,..}=>Some(*init),
            SpriteMachine::ConstrictBinding {init,..}=>Some(*init),
            SpriteMachine::ElectricOrb { init, .. } => Some(*init),
            SpriteMachine::FlashingSpark(spark) => Some(spark.init),
            SpriteMachine::FallingRock(rock) => Some(rock.init),
            SpriteMachine::LeafParticle(_) => Some((0, 0)),
            SpriteMachine::Gust(gust) => Some(gust.initial()),
            SpriteMachine::StaticSpark { init, .. } | SpriteMachine::Electricity { init, .. } => Some(*init),
            SpriteMachine::LinearFlight(flight) | SpriteMachine::WebThread { flight, .. } => Some(flight.init),
            SpriteMachine::ArcFlight(arc) | SpriteMachine::SineWaveProjectile { arc, .. } => Some(arc.flight.init),
            // `InitSpritePosToAnimTarget(sprite, TRUE)` leaves the foot on the
            // target's own origin plus args[0]/args[1].
            SpriteMachine::SlidingKick(kick) => Some(kick.flight.init),
            SpriteMachine::CrossChop { flight, .. } => Some(flight.init),
            // `AnimFistOrFootRandomPos` writes `sprite->x/y` outright onto
            // args[0]'s battler (:466-481), so the sprite's base *is* that
            // anchor and the random spot rides in `offset()`.
            SpriteMachine::FistFootRandomPos { .. } => Some((0, 0)),
            SpriteMachine::Endure { init, .. } => Some(*init),
            SpriteMachine::SplatAffine { init, .. } => Some(*init),
            SpriteMachine::CrossImpact { init, .. } => Some(*init),
            SpriteMachine::StringWrap { init, .. } => Some(*init),
            SpriteMachine::LinearFixedPoint { init, .. } => Some(*init),
            SpriteMachine::SleepLetterZ { init, .. } => Some(*init),
            SpriteMachine::YawnCloud { init, .. } => Some(*init),
            SpriteMachine::WishStar { init, .. } => Some(*init),
            // The rock keeps the raw createsprite placement (the target's
            // `X_2`/`Y_PIC_OFFSET`) with args[0] on top and args[1] kept out —
            // it is the parabola's base, not a y offset.
            SpriteMachine::RockTomb { init, .. } => Some(*init),
            // `AnimRedX` writes neither of the argv into the placement: it
            // either keeps the createsprite one (the target's own `X_2`/
            // `Y_PIC_OFFSET`) or moves the sprite onto the *attacker's*, both
            // of which are pure anchor choices here (the `anchor_override`
            // below), leaving no offset of its own.
            SpriteMachine::RedX { .. } => Some((0, 0)),
            _ => None,
        }
    }
}

/// Which of the three "shake a battler's picture" tasks this is.  They share
/// the first five argument slots but differ in *what* the write puts in
/// `x2`/`y2` — M1017's probe read the three of them apart on the ROM:
///
/// * [`ShakeKind::Mon`] (`AnimTask_ShakeMon`, src/battle_anim_mon_movement.c:
///   94-137) flips the sprite's offset between **0 and +amp**: the "half
///   wave".  The init writes +amp and the first step — which the ROM runs
///   *again in the same frame*, `RunTasks` following the battle's own callback
///   in `AgbMain`'s loop — flips it straight back to 0, so on the screen the
///   half wave reads `0 0 amp amp 0 0 amp amp …` with a 2·(interval+1) period.
/// * [`ShakeKind::Mon2`] (`AnimTask_ShakeMon2`, :146-196) is the **full
///   square wave**: `x2` alternates between +amp and −amp, compared against
///   `x2 == amp` rather than against 0.  It also resolves the anim battler by
///   *position* for the ids 4..8 and aborts when that battler's sprite is not
///   visible, which in a single battle kills every partner-side task on the
///   spot (that is how GROWL's second task behaves on the ROM).
/// * [`ShakeKind::InPlace`] (`AnimTask_ShakeMonInPlace`, :198-250) is
///   *relative*: the init adds amp once and every later write moves ±2·amp
///   (by the parity of its own counter, not by the value in the sprite), and
///   the destroy hands back a ±amp half step — so it walks `-amp`, `+amp`,
///   `-amp`, … around wherever the sprite already was.
///
/// All three write the same field — `gSprites[gBattlerSpriteIds[side]].x2/y2`
/// — so the port keeps one signed offset per side and has the tasks read and
/// write *that*, exactly like the ROM's shared sprite field.  (The port used
/// to run one machine for all three names, which gave ShakeMon2 a half wave
/// and read ShakeMonInPlace's absolute offset as if it were an amplitude.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShakeKind {
    Mon,
    Mon2,
    InPlace,
}

/// One of the three shake tasks above.
struct ShakeMon {
    kind: ShakeKind,
    /// The battler whose sprite the task writes — the ROM's
    /// `gBattlerSpriteIds[GetAnimBattlerSpriteId(args[0])]`, which is `None`
    /// (SPRITE_NONE, or ShakeMon2's invisible-battler abort) when the anim
    /// battler names a partner and there is none in a single battle: the task
    /// then destroys itself on the frame it was created and nothing moves.
    slot: Option<usize>,
    /// `data[4]`/`data[5]`: the signed amplitude the writes compare against.
    amp_x: i32,
    amp_y: i32,
    /// `data[1]`: for Mon/Mon2 the shakes left, for InPlace the parity
    /// counter the ±2·amp write is chosen by.
    data1: i32,
    /// `data[2]`: for Mon/Mon2 the frames between writes, for InPlace the
    /// number of shakes to run.
    data2: i32,
    /// `data[3]`: frames left before the next write.
    data3: i32,
    /// `data[4]`: InPlace's own `interval` (Mon/Mon2 keep the interval in
    /// `data2`, and their `data[4]` is the amplitude above).
    data4: i32,
    /// `DestroyAnimVisualTask` already went off (the creation frame's first
    /// or second body call, or a later one): the ROM's task is off `gTasks`,
    /// so no further call reaches it.
    dead: bool,
}

impl ShakeMon {
    /// The three inits, each followed by the decomp's own immediate
    /// `func(taskId)` call.  `args` is the script's operand list starting at
    /// the anim battler: `[side, amp_x, amp_y, repeats, delay]`.
    fn new(
        kind: ShakeKind,
        slot: Option<usize>,
        args: &[i32],
        off: &mut [[i32; 2]; 4],
    ) -> ShakeMon {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        let (amp_x, amp_y) = (g(1), g(2));
        let mut s = ShakeMon {
            kind,
            slot,
            amp_x,
            amp_y,
            data1: match kind {
                ShakeKind::InPlace => 0,
                _ => g(3),
            },
            data2: match kind {
                ShakeKind::InPlace => g(3),
                _ => g(4),
            },
            data3: match kind {
                ShakeKind::InPlace => 0,
                _ => g(4),
            },
            data4: match kind {
                ShakeKind::InPlace => g(4),
                _ => amp_x,
            },
            dead: false,
        };
        // The init's own write: ShakeMon/2 set the offset outright,
        // ShakeMonInPlace adds to whatever the sprite already carries.
        if let Some(slot) = slot {
            match kind {
                ShakeKind::InPlace => {
                    off[slot][0] += amp_x;
                    off[slot][1] += amp_y;
                }
                _ => {
                    off[slot][0] = amp_x;
                    off[slot][1] = amp_y;
                }
            }
        }
        // …and every one of the three inits ends with `func(taskId)`, so the
        // body also runs once right here.  (`Cmd_createvisualtask` runs it a
        // second time on the same frame — see the dispatch.)
        s.step(off);
        s
    }

    /// One `_Step` call; returns true while still alive.
    fn step(&mut self, shakes: &mut [[i32; 2]; 4]) -> bool {
        if self.dead {
            return false;
        }
        if self.data3 != 0 {
            self.data3 -= 1;
            return true;
        }
        let Some(slot) = self.slot else {
            // SPRITE_NONE / the aborting branch: the task destroys itself
            // before its first write.
            self.dead = true;
            return false;
        };
        match self.kind {
            ShakeKind::Mon => {
                let o = &mut shakes[slot];
                o[0] = if o[0] == 0 { self.amp_x } else { 0 };
                o[1] = if o[1] == 0 { self.amp_y } else { 0 };
                self.data3 = self.data2;
                self.data1 -= 1;
                if self.data1 == 0 {
                    *o = [0, 0];
                    self.dead = true;
                    return false;
                }
                true
            }
            ShakeKind::Mon2 => {
                let o = &mut shakes[slot];
                o[0] = if o[0] == self.amp_x { -self.amp_x } else { self.amp_x };
                o[1] = if o[1] == self.amp_y { -self.amp_y } else { self.amp_y };
                self.data3 = self.data2;
                self.data1 -= 1;
                if self.data1 == 0 {
                    *o = [0, 0];
                    self.dead = true;
                    return false;
                }
                true
            }
            ShakeKind::InPlace => {
                let d5 = self.amp_x * 2;
                let d6 = self.amp_y * 2;
                let o = &mut shakes[slot];
                if self.data1 & 1 != 0 {
                    o[0] += d5;
                    o[1] += d6;
                } else {
                    o[0] -= d5;
                    o[1] -= d6;
                }
                self.data3 = self.data4;
                self.data1 += 1;
                if self.data1 >= self.data2 {
                    if self.data1 & 1 != 0 {
                        o[0] += d5 / 2;
                        o[1] += d6 / 2;
                    } else {
                        o[0] -= d5 / 2;
                        o[1] -= d6 / 2;
                    }
                    self.dead = true;
                    return false;
                }
                true
            }
        }
    }
}

/// `AnimTask_Splash` (src/battle_anim_effects_2.c:2161-2232): MUD_SPORT's hop.
/// The script passes `[animBattler, hops]`; a zero hop count destroys the task
/// inside its own init, so nothing is ever queued.
///
/// One hop is four chunks of `sSplashEffectAffineAnimCmds` (:525-531, three
/// `AFFINEANIMCMD_FRAME`s of eight frames each) whose `RunAffineAnimFromTaskData`
/// calls — and the y2 writes in between — run the mon's own sprite through
/// `+3, +6, … +24` (case 0, eight frames), a flat `+24` (case 1, eight), a
/// twelve-write `-2` walk back down (case 2, thirteen frames — the last one is
/// the bare case switch), and finally the affine table's own `END` (case 3,
/// nine frames), which zeroes y2 (`RunAffineAnimFromTaskData`,
/// src/battle_anim_mons.c:1741-1746) and either re-prepares the animation for
/// the next hop or destroys the task.  Thirty-eight frames a hop, so MUD_SPORT's
/// six hops are 228.
///
/// `y2` is the very field the `ShakeMon` family writes, so the hop rides the
/// port's shared per-sprite offset — the renderer adds it to the battler's
/// sprite like the ROM's OAM build does.  One term of the ROM's y2 is *not*
/// modelled: cases 0, 1 and 3 call `RunAffineAnimFromTaskData`, whose
/// `SetBattlerSpriteYOffsetFromYScale` (src/battle_anim_mons.c:1218-1228) *sets*
/// y2 from the affine scale before the `+=` lands on top of it — so the ROM's
/// series is the hop's value plus a compensation of a few pixels (M1020's
/// probe of the real ROM: the attacker's y2 walks `3 7 10 13 17 20 23 26 | 26
/// 25 24 24 23 22 21 19 | 17 … -5 | -5 … 0` over the 38-frame cycle).  The port
/// does not scale a battler's picture at all, so that compensation reads as 0
/// and the port's series is the hop alone: within 5 px of the ROM's everywhere.
struct SplashMon {
    /// The sprite the hop moves — `GetAnimBattlerSpriteId(args[0])`.  `None`
    /// is the ROM's SPRITE_NONE (a partner id in a single battle), where the
    /// ROM writes `gSprites[255]`'s y2; the port drops the write and keeps the
    /// task's own 228-frame life.
    slot: Option<usize>,
    /// data[2]: hops left.
    hops: i32,
    /// data[1]: which chunk of the hop the body is in (0..3).
    case: i32,
    /// data[3]: the eight-frame counter cases 0 and 1 bump.
    tick: i32,
    /// data[4]: the value cases 0 and 1 add and case 2 walks down by two.
    vel: i32,
    /// The affine runner's own cursor: `sSplashEffectAffineAnimCmds` has three
    /// eight-frame commands, and its `END` is the cursor at 3.
    aff_cmd: usize,
    aff_frame: i32,
    /// `DestroyAnimVisualTask` already fired (the last hop's `END`).
    out: bool,
}

impl SplashMon {
    /// The init (`gBattleAnimArgs[1] != 0` branch): data[0..4] and
    /// `PrepareAffineAnimInTaskData`, whose scale the port only needs as its
    /// frame count.
    fn new(slot: Option<usize>, hops: i32) -> SplashMon {
        SplashMon {
            slot,
            hops,
            case: 0,
            tick: 0,
            vel: 0,
            aff_cmd: 0,
            aff_frame: 0,
            out: false,
        }
    }

    /// `RunAffineAnimFromTaskData`'s cursor for this table: eight calls a
    /// command, then the `END`.  Returns true on the call that *is* the END
    /// (the decomp's `FALSE` return).
    fn run_affine(&mut self) -> bool {
        if self.aff_cmd == 3 {
            return true;
        }
        self.aff_frame += 1;
        if self.aff_frame >= 8 {
            self.aff_frame = 0;
            self.aff_cmd += 1;
        }
        false
    }

    /// One `AnimTask_Splash_Step`; false once the task destroyed itself.
    fn step(&mut self, shakes: &mut [[i32; 2]; 4]) -> bool {
        if self.out {
            return false;
        }
        let write = |shakes: &mut [[i32; 2]; 4], slot: Option<usize>, y: i32| {
            if let Some(slot) = slot {
                shakes[slot][1] = y;
            }
        };
        match self.case {
            0 | 1 => {
                self.run_affine();
                let y = if self.case == 0 {
                    self.vel += 3;
                    self.vel
                } else {
                    self.vel
                };
                write(shakes, self.slot, y);
                self.tick += 1;
                if self.tick > 7 {
                    self.tick = 0;
                    self.case += 1;
                }
            }
            2 => {
                if self.vel != 0 {
                    if let Some(slot) = self.slot {
                        shakes[slot][1] -= 2;
                    }
                    self.vel -= 2;
                } else {
                    self.case = 3;
                }
            }
            _ => {
                // Case 3 runs the affine animation, which *sets* y2 from the
                // scale — the unmodelled compensation reads as 0 here.
                write(shakes, self.slot, 0);
                if self.run_affine() {
                    self.hops -= 1;
                    if self.hops == 0 {
                        self.out = true;
                        return false;
                    }
                    self.aff_cmd = 0;
                    self.aff_frame = 0;
                    self.case = 0;
                }
            }
        }
        true
    }

    /// The frames the task is alive: `hops` × the 38 calls above.
    fn lifetime(&self) -> u32 {
        (self.hops.max(0) as u32) * 38
    }
}

/// `AnimTask_TranslateMonElliptical` / `...RespectSide`
/// (src/battle_anim_mon_movement.c:330-380): the mon's picture walks an
/// ellipse that begins and ends at its origin — the hop QUICK_ATTACK, AGILITY,
/// TAIL_WHIP, WRAP and fifteen more moves lead with (M1022 counts 19 call
/// sites, every one of them with a non-zero height).
///
/// The body writes the sprite's **`x2` and `y2`** outright, both axes on the
/// same call: `x2 = Sin(data[5], width)`, `y2 = -Cos(data[5], height) +
/// height` (a *rise* above the origin, so it starts and ends at 0).  The angle
/// is a `u8` wheel — `data[5] = (data[5] + 2^clamp(args[4], 5)) & 0xFF`, one
/// lap a wrap, `data[3]` laps in all — and the lap that empties `data[3]`
/// clears both axes and destroys the task **in the same call as that lap's
/// last write**, so the write itself is never visible.
///
/// M1022's `monsprites` probe of the ROM (QUICK_ATTACK: width 24, height 6,
/// one lap, speed 5 → a 32-unit step, an eight-call lap) read the attacker's
/// sprite walking `(x2, y2)` = `(16, 2) (24, 6) (16, 11) (0, 12) (-17, 11)
/// (-24, 6) (0, 0)` — with the first two of the lap's eight calls on the
/// creation frame (the init's own `func(taskId)` plus the frame's `RunTasks`
/// pass, the `ShakeMon` family's rule) and one a frame after that.  So the
/// opening `(0, 0)` call is invisible and the eight calls span seven frames.
struct Elliptical {
    /// `GetAnimBattlerSpriteId(args[0])` as `battlers`' index: the sprite both
    /// writes land on.  `None` is the ROM's partner id in a single battle —
    /// the write goes to a sprite the port does not have, but the task still
    /// runs its laps (`AnimTask_TranslateMonElliptical` has no `SPRITE_NONE`
    /// abort, unlike the shake tasks).
    slot: Option<usize>,
    /// data[1]: the ellipse's half-width.  `...RespectSide` negates it for a
    /// non-player attacker, which mirrors the whole path.
    width: i32,
    /// data[2]: the ellipse's half-height.
    height: i32,
    /// data[3]: laps left (`u8` on the ROM, decremented once a wrap).
    laps: i32,
    /// data[4]: `2^speed`, the angle units a call adds.
    period: i32,
    /// data[5]: the angle, a `u8` the body wraps.
    angle: i32,
    /// The body calls from the init's own onward: `laps` trips round a
    /// 256-unit wheel at `period` a call (the lifetime estimate).
    calls: u32,
    /// `DestroyAnimVisualTask` already fired.
    dead: bool,
}

impl Elliptical {
    /// The init, followed by the decomp's own immediate `func(taskId)` call.
    /// `args` is the script's operand list starting at the anim battler:
    /// `[side, width, height, laps, speed]`.
    fn new(slot: Option<usize>, args: &[i32], off: &mut [[i32; 2]; 4]) -> Elliptical {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        let period = 1 << g(4).clamp(0, 5);
        let mut e = Elliptical {
            slot,
            width: g(1),
            height: g(2),
            laps: g(3),
            period,
            angle: 0,
            calls: g(3).max(0) as u32 * (256 / period as u32),
            dead: false,
        };
        e.step(off);
        e
    }

    /// One `_Step` call; returns true while still alive.
    fn step(&mut self, shakes: &mut [[i32; 2]; 4]) -> bool {
        if self.dead {
            return false;
        }
        let angle = self.angle as u8;
        if let Some(slot) = self.slot {
            shakes[slot][0] = firered_data::trig::sin_scaled(angle, self.width);
            shakes[slot][1] = -firered_data::trig::cos_scaled(angle, self.height) + self.height;
        }
        self.angle = (self.angle + self.period) & 0xFF;
        if self.angle == 0 {
            self.laps -= 1;
        }
        if self.laps == 0 {
            if let Some(slot) = self.slot {
                shakes[slot] = [0, 0];
            }
            self.dead = true;
            return false;
        }
        true
    }

    /// The frames the task holds `gAnimVisualTaskCount`: the two calls of the
    /// creation frame plus one a frame, less the call that destroys it.
    fn lifetime(&self) -> u32 {
        self.calls.saturating_sub(1)
    }
}

/// `AnimTask_SmokescreenImpact` (src/battle_anim_effects_3.c:1199-1207) calls
/// `SmokescreenImpact` (src/battle_anim_smokescreen.c:131-197): four
/// sixteen-by-sixteen quadrants at `(x ± 16, y ± 16)` around the target's
/// centre +8/+8, each playing the template's three four-frame steps and
/// destroying itself from its own callback once `sprite->animEnded` — thirteen
/// callbacks, the last one being the observation — under an invisible
/// bookkeeping sprite that frees the sheet and then goes too.  None of the five
/// is in `gAnimVisualTaskCount` (`CreateInvisibleSpriteWithCallback` and
/// `CreateSprite` both skip it), and `TAG_SMOKESCREEN`'s sheet is loaded on
/// demand from outside `gBattleAnimPicTable`, so the port has no tiles for the
/// quadrants: M1020 left them unborn (four placeholder motes for thirteen
/// frames measured +152 px of the move's diff) — see the task's dispatch arm.
///
/// CreateVoltTackleBolt (src/battle_anim_electric.c:1058-1076): a bolt
/// sprite at the head's current x, the head advanced 16px along `sign`, the
/// animation phase cycling 0..3, and the task's live-bolt count bumped.
/// Returns TRUE once the head has crossed the target.
fn create_volt_tackle_bolt(
    ctx: &mut AnimCtx,
    sign: i32,
    x3: &mut i32,
    x4: i32,
    y: i32,
    phase: &mut i32,
) -> bool {
    let x = *x3;
    *ctx.awaited += 1;
    ctx.spawned.push(AnimSprite {
        template: "gVoltTackleBoltSpriteTemplate".to_string(),
        kind: SpriteKind::Particle,
        side: ANIM_ATTACKER,
        x: x as i16,
        y: y as i16,
        anchor_override: None,
        tag: 0,
        variant: 0,
        flip: (false, false),
        // `CreateSprite(&gVoltTackleBoltSpriteTemplate, …, 35)`
        // (battle_anim_electric.c:1057).
        subpriority: 35,
        oam_priority: ANIM_OAM_PRIORITY,
        oam_order: usize::MAX, gust_palette_rotation: 0,
        age: 0,
        machine: SpriteMachine::VoltBolt { left: 13 },
        default_lifetime: false,
        affine: None,
        // See the eruption rocks above: the spawning task holds the wait.
        counted: true,
    });
    *phase += sign;
    if *phase < 0 {
        *phase = 3;
    } else if *phase > 3 {
        *phase = 0;
    }
    *x3 += sign * 16;
    (sign == 1 && *x3 >= x4) || (sign == -1 && *x3 <= x4)
}

/// Visual-task machines.  `Fixed` covers args-derived counters whose whole
/// `AnimTask_HorizontalShake` (battle_anim_ground.c:555-640): shakes the
/// battle terrain (BG3) or the battler sprites back and forth horizontally.
///
/// The init reads three arguments: `args[0]` picks *what* shakes
/// (`MAX_BATTLERS_COUNT + 1` = 5 the terrain, `MAX_BATTLERS_COUNT` = 4 every
/// visible battler, 0-3 one battler — 2/3 name a partner `GetAnimBattlerSpriteId`
/// cannot find in a single battle, and the ROM destroys the task on the spot),
/// `args[1]` the amplitude (`args[1] + 3` pixels, or `gAnimMovePower / 10 + 3`
/// when the script passes 0), and `args[2]` the opening phase's length.
///
/// Both halves then run the *same* state machine
/// (`AnimTask_ShakeTerrain` :598 / `AnimTask_ShakeBattlers` :645): state 0
/// writes the shake every second frame for `tMaxTime` writes, state 1 keeps
/// writing in 4-write phases while `tHorizOffset` drops by one each phase, and
/// state 2 puts the shaken thing back and destroys the task.  Only the writer
/// differs — `gBattle_BG3_X` at the full amplitude for the terrain, each
/// battler sprite's `x2` at half of it for the battlers.
#[derive(Clone, Copy, Debug)]
struct HorizontalShake {
    kind: HShakeKind,
    /// `tState`.
    state: u8,
    /// `tDelay` / `tTimer`: the every-second-frame gate and the phase counter.
    delay: i32,
    timer: i32,
    /// `tHorizOffset` / `tInitHorizOffset`, in pixels.
    offset: i32,
    init_offset: i32,
    /// `tMaxTime`: how many writes the opening phase lasts.
    max_time: i32,
    /// `tInitialX`: the scroll the terrain is put back to at the end.
    initial_x: i32,
    /// `gBattle_BG3_X` as this task left it (the terrain mode's own reading;
    /// the ROM's is the global the BG3 layer scrolls by).
    bg3_x: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HShakeKind {
    /// `MAX_BATTLERS_COUNT + 1`: `gBattle_BG3_X`.
    Terrain,
    /// `MAX_BATTLERS_COUNT` (every visible battler) or a single 0-3 argument.
    Battlers { all: bool, side: i32 },
}

impl HorizontalShake {
    /// The init (`AnimTask_HorizontalShake`): `CreateTask` does *not* run the
    /// step function this frame — `Cmd_createvisualtask` only calls the init —
    /// so the first write lands two frames later (`++tDelay > 1`).
    fn new(kind: HShakeKind, initial_x: i32, amplitude: i32, max_time: i32) -> HorizontalShake {
        HorizontalShake {
            kind,
            state: 0,
            delay: 0,
            timer: 0,
            offset: amplitude,
            init_offset: amplitude,
            max_time,
            initial_x,
            bg3_x: initial_x,
        }
    }

    /// The pixels the shaken thing is displaced by *this* frame — the terrain's
    /// full amplitude, a battler's half (`SetBattlersXOffsetForShake`'s own
    /// rounding: `(offset / 2) + (offset & 1)` on the even writes, the plain
    /// half negated on the odd ones).
    fn battler_offset(&self) -> i32 {
        if self.timer & 1 == 0 {
            (self.offset / 2) + (self.offset & 1)
        } else {
            -(self.offset / 2)
        }
    }

    /// `tHorizOffset` the phase uses: the opening phase holds the initial
    /// amplitude, the run-down phases the current one.
    fn phase_offset(&self) -> i32 {
        if self.state == 0 {
            self.init_offset
        } else {
            self.offset
        }
    }

    /// The terrain writer: `gBattle_BG3_X = tInitialX ± offset`.
    fn terrain_x(&self) -> i32 {
        let d = self.phase_offset();
        if self.timer & 1 == 0 {
            self.initial_x + d
        } else {
            self.initial_x - d
        }
    }

    /// `AnimTask_ShakeTerrain` / `AnimTask_ShakeBattlers`: one step, `false`
    /// when the task destroys itself.
    fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        match self.state {
            0 => {
                self.delay += 1;
                if self.delay > 1 {
                    self.delay = 0;
                    self.write(ctx);
                    self.timer += 1;
                    if self.timer == self.max_time {
                        self.timer = 0;
                        self.offset -= 1;
                        self.state = 1;
                    }
                }
                true
            }
            1 => {
                self.delay += 1;
                if self.delay > 1 {
                    self.delay = 0;
                    self.write(ctx);
                    self.timer += 1;
                    if self.timer == 4 {
                        self.timer = 0;
                        self.offset -= 1;
                        if self.offset == 0 {
                            self.state = 2;
                        }
                    }
                }
                true
            }
            _ => {
                self.restore(ctx);
                false
            }
        }
    }

    fn write(&mut self, ctx: &mut AnimCtx) {
        match self.kind {
            HShakeKind::Terrain => {
                let x = self.terrain_x();
                self.bg3_x = x;
            }
            HShakeKind::Battlers { all, side } => {
                let x = self.battler_offset() as i16;
                if all {
                    for slot in 0..ctx.battler_count {
                        ctx.battlers[slot].x2 = x as i32;
                    }
                } else {
                    ctx.anchor_mut(side).x2 = x as i32;
                }
            }
        }
    }

    fn restore(&mut self, ctx: &mut AnimCtx) {
        match self.kind {
            HShakeKind::Terrain => self.bg3_x = self.initial_x,
            HShakeKind::Battlers { all, side } => {
                if all {
                    for slot in 0..ctx.battler_count {
                        ctx.battlers[slot].x2 = 0;
                    }
                } else {
                    ctx.anchor_mut(side).x2 = 0;
                }
            }
        }
    }

    /// How many frames the task lives (`tMaxTime` writes every second frame,
    /// then `tHorizOffset - 1` four-write phases, then the restoring frame) —
    /// the audit's lifetime estimate.
    fn lifetime(&self) -> u32 {
        let writes = self.max_time.max(0) as u32 * 2;
        let phases = (self.offset.max(1) as u32 - 1) * 8;
        writes + phases + 1
    }
}

/// `AnimTask_ShakeBattleTerrain` (src/battle_anim_normal.c:863-905): the
/// *terrain-only* shake — ROCK_TOMB, BLAST_BURN and HYPER_VOICE use it where
/// Earthquake/Fissure/Magnitude use `AnimTask_HorizontalShake`'s terrain mode.
/// The script passes `[xOffset, yOffset, numShakes, shakeDelay]`; the task
/// writes the two offsets straight into `gBattle_BG3_X`/`gBattle_BG3_Y` (the
/// registers the BG3 layer scrolls by, so they are up the frame they are
/// written — unlike the battlers' `x2`/`y2`), then toggles them once every
/// `shakeDelay + 1` calls:
///
/// * `X` alternates between `+xOffset` (where the init left it) and
///   `-xOffset`;
/// * `Y` goes to `-yOffset` on the opening toggle and *stays* there until the
///   task dies — the ROM's own comparison cannot clear it (see `step`);
/// * the toggle that takes `numShakes` to zero puts both back to 0 and destroys
///   the task, so the screen is back where the move found it.
///
/// The init ends with its own `gTasks[taskId].func(taskId)` call, so the
/// creation frame spends two body calls (the same "init + the frame's task
/// pass" pair `AnimTask_ShakeMon` gets): the first only walks `tTimer` down
/// from `shakeDelay`, the second is the opening toggle.
///
/// Both registers are on the screen (M1034): `gBattle_BG3_X` through the
/// terrain asset's horizontal margin (M881) and `gBattle_BG3_Y` through the
/// vertical one (`assets/battle_terrain/index.json`'s height — four rows of
/// the map above and below the 240x160 view). [`MoveAnim::terrain_x`] and
/// [`MoveAnim::terrain_y`] are the numbers `battle.rs`'s field blit reads.
#[derive(Clone, Copy, Debug)]
struct ShakeBattleTerrain {
    /// `tXOffset` / `tYOffset`.
    x_offset: i32,
    y_offset: i32,
    /// `tNumShakes`: toggles left, counted down by the writes.
    num_shakes: i32,
    /// `tTimer`: frames of quiet before the next toggle.
    timer: i32,
    /// `tShakeDelay`: what `tTimer` is reloaded with.
    shake_delay: i32,
    /// `gBattle_BG3_X` / `gBattle_BG3_Y` as this task left them.
    bg3_x: i32,
    bg3_y: i32,
}

impl ShakeBattleTerrain {
    /// The init: the four arguments and the two opening register writes, then
    /// the decomp's own `func(taskId)` call — which, unlike
    /// `AnimTask_HorizontalShake`'s init, this one *has*, so the creation frame
    /// runs the body twice (`cmd_createvisualtask` runs the second).
    fn new(args: &[i32]) -> ShakeBattleTerrain {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        let mut t = ShakeBattleTerrain {
            x_offset: g(0),
            y_offset: g(1),
            num_shakes: g(2),
            timer: g(3),
            shake_delay: g(3),
            bg3_x: g(0),
            bg3_y: g(1),
        };
        t.step();
        t
    }

    /// One `AnimTask_ShakeBattleTerrain_Step`; false once it destroyed itself.
    fn step(&mut self) -> bool {
        if self.timer != 0 {
            self.timer -= 1;
            return true;
        }
        self.bg3_x = if self.bg3_x == self.x_offset {
            -self.x_offset
        } else {
            self.x_offset
        };
        // `gBattle_BG3_Y == -tYOffset` is the ROM's own comparison of a **u16**
        // global against a negative `int`: the unsigned side promotes and the
        // two can never be equal for a positive offset, so this branch only
        // ever takes the `else` and the register holds `-tYOffset` until the
        // destroying toggle's reset below. That is measured, not theory: the
        // ROM's own `gBattle_BG3_Y` (0x02022982, found by scanning EWRAM for
        // the value) sits at 0xFFFE for **four** frames per ROCK_TOMB group
        // while the task's `tNumShakes` walks 3→2→1 (0x080BA4D1's `data[2]`
        // in the gate dump) — a middle `0` is never written. `yOffset = 0`
        // (BLAST_BURN, HYPER_VOICE) is the same value either way.
        self.bg3_y = -self.y_offset;
        self.timer = self.shake_delay;
        self.num_shakes -= 1;
        if self.num_shakes == 0 {
            self.bg3_x = 0;
            self.bg3_y = 0;
            return false;
        }
        true
    }

    /// The frames the task is still on `gVisualTasks` after its creation
    /// frame: `shakeDelay + 1` calls a shake, the creation frame spending two
    /// of the first one's.
    fn lifetime(&self) -> u32 {
        (self.num_shakes.max(1) as u32 - 1) * (self.shake_delay.max(0) as u32 + 1)
    }
}

/// `AnimTask_RotateMonToSideAndRestore` / `AnimTask_RotateMonSpriteToSide`
/// (src/battle_anim_mon_movement.c:778-860): "tilt the mon, then put it back".
/// PECK drives the first, DOUBLE_EDGE / FURY_ATTACK / LOW_KICK / SKULL_BASH /
/// ARM_THRUST the second — the same `_Step` body behind two inits (M1030).
/// The script passes `[frames, rotation, animBattler, mode]`; the init prepares
/// the battler's sprite for rot/scale (`PrepareBattlerSpriteForRotScale`, which
/// is where the sprite borrows the healthbox's OAM matrix) and leaves the two
/// numbers the body walks on:
///
/// * `data[4]` the per-frame rotation.  `...AndRestore` mirrors `args[1]` when
///   the named battler is not on the player's side and then negates it
///   unconditionally (`data[7] = 1`); `...SpriteToSide` mirrors nothing and
///   negates when the named battler *is* the player's (`data[7] = 1`, whose
///   other job is the y compensation below) — the same sign either way, which
///   is why the two inits share this struct ([`RotateMonToSide::and_restore`] /
///   [`RotateMonToSide::to_side`]);
/// * `data[3]` the starting rotation: 0 unless `mode == 1`, in which case
///   `args[0] * args[1]` — the far end of the leg a *previous* task left the
///   sprite on, which is what makes DOUBLE_EDGE's second task (mode 1, `8,
///   -256`) carry on from where its first (mode 0) stopped.
///
/// The body adds `data[4]` to the rotation every call, hands it to
/// `SetSpriteRotScale(sprite, 0x100, 0x100, rot)` and, while `data[7]` is set,
/// writes the compensation `SetBattlerSpriteYOffsetFromRotation`
/// (src/battle_anim_mons.c:1233-1242) puts on the sprite: `y2 = |matrix.c| >> 3`,
/// and `matrix.c` is `-(scale * sin(rot)) >> 8` with the scale at 0x100 — so
/// `y2` is the 8.8 sine of `data[3]` over eight.  Each leg runs `args[0]`
/// calls; the first (mode 2) leg flips the step and hands over to the
/// unwinding leg (mode 1), whose last call resets the sprite's rot/scale and
/// destroys the task.  A mode 0 leg destroys the task **without** the reset:
/// the sprite keeps the matrix (and the `y2`) it stopped on — PECK's own
/// arguments (`3, -768, ANIM_TARGET, 2`) walk the rotation `-768 -1536 -2304
/// -1536 -768` and back to 0, which M1027's ROM probe read as `y2 = 2 4 7 4 2`
/// over five frames and then 0; FURY_ATTACK's (`4, 256, ANIM_ATTACKER, 2`) walk
/// `-256 … -1024 … -256`, `0` — M1030 read that one off the ROM's own sprite
/// row as `y2 = 1 2 3 2 1`, with the matrix `(255,6,-6,255) … (254,25,-25,254)
/// …` two frames behind it.
///
/// The rotation the port's `battle.rs` draws the battler's picture with is this
/// task's own write one frame on ([`MoveAnim::drawn_mon_rotation`]) — and the
/// matrix belongs to the *sprite*, not to the task, which is why it outlives it
/// into the next one ([`MoveAnim::sprite_rot`], the port's `gOamMatrices`).
#[derive(Clone, Copy, Debug)]
struct RotateMonToSide {
    /// `data[5]`: the sprite `GetAnimBattlerSpriteId(args[2])` resolved.
    slot: Option<usize>,
    /// `data[1]`: calls this leg has run.
    frame: i32,
    /// `data[2]`: calls a leg lasts (`args[0]`).
    frames: i32,
    /// `data[3]`: the rotation (`SetSpriteRotScale`'s own unit, 1/65536 turn).
    rotation: i32,
    /// `data[4]`: added to the rotation every call.
    step: i32,
    /// `data[6]`: 2 on the winding leg, 1 on the unwinding one.
    mode: i32,
    /// `data[7]`'s second job: whether `SetBattlerSpriteYOffsetFromRotation`
    /// runs on this task's sprite.  Hard-wired to 1 by `...AndRestore`;
    /// `...SpriteToSide` only compensates a mon on the *player's* side (the
    /// side that faces the camera).
    compensate_y: bool,
    out: bool,
}

impl RotateMonToSide {
    /// `AnimTask_RotateMonToSideAndRestore`'s init: `data[7]` is 1 whatever the
    /// side, so the sprite is always compensated.
    fn and_restore(args: &[i32], slot: Option<usize>, side_is_player: bool) -> RotateMonToSide {
        RotateMonToSide::new(args, slot, side_is_player, true)
    }

    /// `AnimTask_RotateMonSpriteToSide`'s init: `data[7] = IsContest() ? 1 :
    /// the named battler's side == the player's`, which both selects the y
    /// compensation and (with the decomp's `&& !IsContest()`) the negation the
    /// `...AndRestore` init reaches through its own mirror of `args[1]`.  The
    /// port has no contests, so the battle branch is the one modelled here.
    fn to_side(args: &[i32], slot: Option<usize>, side_is_player: bool) -> RotateMonToSide {
        RotateMonToSide::new(args, slot, side_is_player, side_is_player)
    }

    /// The two inits' shared arithmetic: `args` is the script's operand list
    /// `[frames, rotation, animBattler, mode]`, `side_is_player` the named
    /// battler's own `GetBattlerSide(...) == B_SIDE_PLAYER`.
    fn new(
        args: &[i32],
        slot: Option<usize>,
        side_is_player: bool,
        compensate_y: bool,
    ) -> RotateMonToSide {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        // The named battler on the player's side mirrors both writes: PECK's
        // init through the `args[1]` mirror its `data[7] == 1` negation follows,
        // the sprite-to-side init through that negation alone.
        let sign = if side_is_player { -1 } else { 1 };
        let step = sign * g(1);
        // `data[3] = args[3] != 1 ? 0 : args[0] * args[1]`, after the mirror.
        let rotation = if g(3) != 1 { 0 } else { sign * g(0) * g(1) };
        RotateMonToSide {
            slot,
            frame: 0,
            frames: g(0),
            rotation,
            step,
            mode: g(3),
            compensate_y,
            out: false,
        }
    }

    /// `SetBattlerSpriteYOffsetFromRotation`: `|c| >> 3` with
    /// `c = -(0x100 * sin(rotation)) >> 8`.
    fn y_offset(&self) -> i32 {
        firered_data::trig::sin_scaled((self.rotation >> 8) as u8, 0x100).abs() >> 3
    }

    /// One `AnimTask_RotateMonSpriteToSide_Step`; false once the task
    /// destroyed itself.  `rots` is the port's `gOamMatrices`: the sprite's own
    /// matrix, which a mode 0 leg leaves standing for whoever writes it next.
    fn step(&mut self, shakes: &mut [[i32; 2]; 4], rots: &mut [Option<i32>; 4]) -> bool {
        if self.out {
            return false;
        }
        self.rotation += self.step;
        if let Some(slot) = self.slot {
            rots[slot] = Some(self.rotation);
            if self.compensate_y {
                let y = self.y_offset();
                shakes[slot][1] = y;
            }
        }
        self.frame += 1;
        if self.frame >= self.frames {
            match self.mode {
                0 => {
                    self.out = true;
                    return false;
                }
                1 => {
                    // `ResetSpriteRotScale`: `SetSpriteRotScale(sprite, 0x100,
                    // 0x100, 0)` — an identity matrix, so the sprite draws
                    // square again.  The ROM leaves `y2` at the last
                    // `SetBattlerSpriteYOffsetFromRotation` write there; the
                    // port clears it with the rotation, because the sprite that
                    // takes it back down on the ROM (`gSlideMonToOriginalPos…`,
                    // DOUBLE_EDGE's tail) is still a bare countdown here
                    // (§M1030 notes).
                    if let Some(slot) = self.slot {
                        rots[slot] = Some(0);
                        shakes[slot][1] = 0;
                    }
                    self.rotation = 0;
                    self.out = true;
                    return false;
                }
                _ => {
                    self.frame = 0;
                    self.step = -self.step;
                    self.mode = 1;
                }
            }
        }
        true
    }

    /// The frames the task is still on `gVisualTasks` after its creation
    /// frame: one call a frame, `max(args[0], 1) * legs` calls in all, the
    /// first of them the creation frame's own.
    fn lifetime(&self) -> u32 {
        let legs = if self.mode == 2 { 2 } else { 1 };
        (self.frames.max(1) as u32) * legs - 1
    }
}

/// AnimTask_ElectricBolt emits an uncounted segment on alternate callbacks.
#[derive(Clone, Copy, Debug)]
struct ElectricBolt {
    state: u8,
    x: i16,
    y: i16,
    wide: bool,
}

impl ElectricBolt {
    fn step(&mut self, sprites: &mut Vec<AnimSprite>) -> bool {
        if self.state == 10 { return false; }
        if self.state % 2 == 0 {
            let index = self.state / 2;
            let pattern = i32::from(index % 4);
            let tile = if self.wide { 8 + pattern * 4 } else { pattern };
            sprites.push(AnimSprite {
                template: "sElectricBoltSegmentSpriteTemplate".into(), kind: SpriteKind::Particle,
                side: ANIM_TARGET, anchor_override: None, x: self.x,
                y: self.y + 16 * (i16::from(index) + 1),
                age: 0, subpriority: 2, oam_priority: ANIM_OAM_PRIORITY, oam_order: usize::MAX, gust_palette_rotation: 0,
                tag: 0, variant: 0, flip: (false, false), affine: None,
                machine: SpriteMachine::ElectricBoltSegment { tile, wide: self.wide, ticks: 1 },
                counted: false, default_lifetime: false,
            });
        }
        self.state += 1;
        true
    }
}

/// life is known at spawn (BlendBattleAnimPal, ScaleMonAndRestore, SwayMon,
/// RotateMonSpriteToSide, BlendMonInAndOut) plus the
/// fallback default; `ColorCycle` drives the fade singleton per cycle.
#[derive(Clone,Debug)]
pub(crate) struct MinimizeClone {pub matrix:i32,pub offset:[i32;2],pub subpriority:i32,pub remaining:u8,pub serial:u32}
#[derive(Clone,Debug)]
pub(crate) struct MinimizeAnimation {pub actor:usize,pub matrix:i32,pub clones:Vec<MinimizeClone>,pub phase:u8,pub counter:u8,pub cycles:u8,pub born:u32,height:i32,base_subpriority:i32}
impl MinimizeAnimation {
    fn children(&mut self) {self.clones.retain_mut(|c|{c.remaining-=1;c.remaining!=0});}
    fn scale(&mut self,b:&mut BattlerAnchor,value:i32) {self.matrix=value;let displayed=((self.height<<8)/value).min(128);b.y2=(self.height-displayed)/2;}
    fn step(&mut self,b:&mut BattlerAnchor)->bool {
        match self.phase {
            0=>{
                if matches!(self.counter,0|3|6) {
                    self.clones.push(MinimizeClone {matrix:self.matrix,offset:[b.x2,b.y2],subpriority:self.base_subpriority-(self.counter/3) as i32,remaining:16,serial:self.born});self.born+=1;
                }
                self.counter+=1;self.scale(b,self.matrix+40);
                if self.counter==32 {self.cycles+=1;self.phase=1;}
            }
            1=>{if self.clones.is_empty() {self.counter=0;if self.cycles==3 {self.phase=3;}else{self.scale(b,256);self.phase=2;}}},
            2=>self.phase=0,
            3=>{self.counter+=1;if self.counter>32 {self.counter=0;self.phase=4;}},
            4=>{self.counter+=2;self.scale(b,self.matrix-80);if self.counter==32 {self.counter=0;self.phase=5;}},
            _=>return false,
        }
        true
    }
}

#[derive(Clone,Copy,Debug)]
pub(crate) struct StatChangeMask {pub actor:usize,pub higher_partner:Option<usize>,pub down:bool,pub stat:u8,pub sharp:bool,pub enabled:bool,pub scroll:[i16;2],pub alpha:u8}

#[derive(Clone, Copy)]
enum VideoWork {
    LoadWindow { resume: u32 },
    /// CB1 has finished uploading the 512×256 wave; its CB2 tail runs after VBlank.
    FinishWaveLoad { frame: u32 },
    ClearWindow { resume: u32 },
}

enum TaskMachine {
    MonTrace(mon_trace::MonTrace),
    TrainerBallWait,
    Sway(safari::Sway),
    Conversion2Alpha(conversion2::Alpha),
    Castform,
    Minimize,
    StatsChange {phase:u8,counter:u16,held:u16},
    MetallicShine,
    CureBubbles,
    SurfWave,
    BattlerAffine(battler_affine::Scaling),
    PsychicPalette { counter:u8, rotate_base:bool },
    SlidingBg { velocity:[i16;2], accumulator:[i16;2], stop:i16 },
    BattlePal(battle_palette::BattlePaletteTask),
    GustPalette(gust::PaletteCycle),
    RolePlay { phase: u8, counter: u16, distortions: u8 },
    /// battle_anim_psychic.c:847: twelve emissions, seven callbacks apart;
    /// then eighteen callbacks holding the last orb's uncounted sprite life.
    SkillSwap { counter: i16, emitted: usize, tail: bool, role: i32,
        start: (i32, i32), dest: (i32, i32), origin: (i32, i32), amplitude: i32 },
    /// battle_anim_mons.c:1628: ++counter >= delay (not delay+1).
    BlendMon(battle_palette::MonBlend),
    SubstituteFade {state:u8,counter:u8,amount:u8},
    SubstituteSwap {state:u8,load_mon:bool,player:bool},
    MonToSubstitute {phase:u8,count:u8,xscale:i32,yscale:i32,velocity:i32},
    Shake(ShakeMon),
    /// `AnimTask_Splash`: the MUD_SPORT hop (see [`SplashMon`]).
    Splash(SplashMon),
    /// `AnimTask_TranslateMonElliptical*`: the mon's picture on an ellipse
    /// (see [`Elliptical`]).
    Elliptical(Elliptical),
    /// AnimTask_HorizontalShake: the terrain / battler shake (M877).
    HorizontalShake(HorizontalShake),
    /// `AnimTask_ShakeBattleTerrain`: ROCK_TOMB/BLAST_BURN/HYPER_VOICE's
    /// terrain-only shake (see [`ShakeBattleTerrain`]).
    ShakeBattleTerrain(ShakeBattleTerrain),
    /// `AnimTask_RotateMonToSideAndRestore`: PECK's tilt (see
    /// [`RotateMonToSide`]).
    RotateMonToSide(RotateMonToSide),
    /// `AnimTask_ElectricBolt`: THUNDER_SHOCK/THUNDER_WAVE/THUNDER_BOLT's
    /// falling bolt (see [`ElectricBolt`]).
    ElectricBolt(ElectricBolt),
    /// AnimTask_BlendColorCycle family: the init Begin(0→target) already
    /// ran; `cycles_left` loop begins alternate initial/target, the last
    /// one targeting 0 (tNumBlends == 1).
    ColorCycle {
        cycles_left: u32,
        restore: bool,
        initial: i32,
        target: i32,
        delay: i32,
        /// The `F_PAL_*` selector and `blendColor` every cycle's
        /// `BeginNormalPaletteFade` carries (M875).
        selector: i32,
        color: i32,
    },
    Fixed { total: u32, age: u32 },
    /// AnimTask_SlideOffScreen: slides args[0]'s battler by `speed` px a
    /// frame (writing its x2) and destroys the task once the sprite leaves
    /// the screen — x + x2 outside [-32, DISPLAY_WIDTH + 32]
    /// (battle_anim_mon_movement.c:626-672).
    SlideOffScreen { side: i32, speed: i32 },
    /// AnimTask_EruptionLaunchRocks (src/battle_anim_fire.c:754-875): the
    /// attacker squashes up (32 frames), holds (5), narrows (6), launches
    /// seven rocks, shakes (24) and squashes back (8), then waits for every
    /// rock to leave the screen.  `side` is the attacker's B_SIDE_PLAYER.
    EruptionLaunchRocks(eruption::Launch),
    /// AnimTask_HardwarePaletteFade: the init arms the hardware fade
    /// singleton, and the task destroys itself on the first step that finds
    /// it idle (battle_anim_utility_funcs.c:213-227).
    HardwareFade,
    /// AnimTask_VoltTackleBolt (battle_anim_electric.c:985-1056): fires a
    /// pair of bolts a frame along the attacker→target axis until the head
    /// crosses the target, then waits for the live bolts to die.
    VoltTackleBolt {
        state: u8,
        /// data[1]: +1 / -1, which way the head advances.
        sign: i32,
        /// data[2]: the "one pair a frame" gate.
        gate: i32,
        /// data[3]: the bolt head's x, data[4] the target x, data[5] the y.
        x3: i32,
        x4: i32,
        x5: i32,
        /// data[6]: the bolt's animation phase, cycling 0..3.
        x6: i32,
    },
}

impl TaskMachine {
    /// One task run; returns false when DestroyAnimVisualTask fired.
    fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        match self {
            TaskMachine::TrainerBallWait => ctx.trainer_ball.as_ref().is_some_and(|b| b.wait_task()),
            TaskMachine::Sway(sway) => {
                let mon = &mut ctx.battlers[sway.slot];
                let alive = sway.step(mon);
                if let Some(state) = ctx.safari.as_mut() {state.last_sway = Some(sway.projection(mon, alive));}
                alive
            }
            TaskMachine::Conversion2Alpha(alpha) => {
                if let Some((eva,evb)) = alpha.step() {
                    *ctx.blend_eva = Some(eva); *ctx.blend_evb = Some(evb);
                }
                !alpha.finished
            }
            TaskMachine::MetallicShine => {
                let metal = ctx.metal.as_mut().expect("metallic BG1 task");
                metal.age += 1;
                if metal.age == 64 {
                    if metal.restore {
                        ctx.gray[metal.actor] = false;
                        ctx.mon_palette_blend[metal.actor] = None;
                    }
                    // InitBattleAnimBg clears both tile and map VRAM. Two
                    // refreshes interrupt this callback before RunTasks returns.
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 3 });
                }
                if metal.age == 96 {
                    *ctx.metal = None;
                    return false;
                }
                true
            }
            TaskMachine::BattlerAffine(task) => {
                let id = task.slot;
                task.step(&mut ctx.battlers[id], &mut ctx.picture_matrix[id], &mut ctx.shakes[id])
            }
            TaskMachine::SurfWave => {
                let wave = ctx.surf.as_mut().expect("surf BG1 owner");
                match wave.age {
                    133 => {
                        // Step2 clears BG1 and BG2 with InitBattleAnimBg. The
                        // two clears hold four VBlanks before its final callback.
                        wave.age += 1;
                        *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 5 });
                    }
                    134 => { *ctx.surf = None; return false; }
                    _ => wave.age += 1,
                }
                true
            }
            TaskMachine::CureBubbles => {
                let mask = ctx.cure.as_mut().expect("scrolling BG1 task");
                if mask.age == 90 {
                    *ctx.cure = None;
                    return false;
                }
                mask.age += 1;
                if mask.age == 90 {
                    // ResetBattleAnimBg runs across two VBlanks before the
                    // original callback releases its OBJ windows and task count.
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 2 });
                }
                true
            }
            TaskMachine::MonTrace(trace) => trace.step(ctx.battlers, ctx.shakes),
            TaskMachine::Minimize=>{
                let view=ctx.minimize.as_mut().expect("minimize owner");let actor=view.actor;
                if !view.step(&mut ctx.battlers[actor]) {*ctx.minimize=None;return false;}true
            }
            TaskMachine::Castform => ctx.form_change.as_mut().expect("Castform graphics task").step(),
            TaskMachine::StatsChange {phase,counter,held} => {
                let mask=ctx.stat_change.as_mut().expect("stat change mask owner");
                if *phase==1 {*phase=2;return true;}
                if *phase==2 {
                    mask.enabled=true;mask.scroll=[if mask.down {64}else{0},0];
                    let palette=firered_data::battle_bg::stat_change_mask_palette(mask.stat);
                    ctx.raw_bg_base[8]=Some(palette);ctx.raw_bg_faded[8]=Some(palette);ctx.bg_palette_blend[8]=None;
                    ctx.sfx.push(SfxEvent {frame:ctx.frame,song:if mask.down {238}else{232},pan:if mask.actor&1==0 {-64}else{64}});
                    *phase=3;return true;
                }
                mask.scroll[1]=mask.scroll[1].wrapping_add(if mask.down {-3}else{3});
                match *phase {
                    3=>{let old=*counter;*counter+=1;if old>0 {*counter=0;mask.alpha+=1;if mask.alpha==if mask.sharp {13}else{10} {*phase=4;}}},
                    4=>{*held+=1;if *held==if mask.sharp {30}else{20} {*phase=5;}},
                    5=>{let old=*counter;*counter+=1;if old>0 {*counter=0;mask.alpha-=1;if mask.alpha==0 {mask.enabled=false;*phase=6;}}},
                    _=>{*ctx.stat_change=None;return false;}
                }
                true
            }
            TaskMachine::SlidingBg {velocity,accumulator,stop} => {
                for axis in 0..2 {
                    accumulator[axis]=accumulator[axis].wrapping_add(velocity[axis]);
                    ctx.bg_scroll[axis]=ctx.bg_scroll[axis].wrapping_add(accumulator[axis]>>8);
                    accumulator[axis]&=0xFF;
                }
                if ctx.arg7 as i16==*stop {
                    *ctx.bg_scroll=[0;2];*ctx.bg_small_screen=false;return false;
                }
                true
            }
            TaskMachine::PsychicPalette {counter,rotate_base} => {
                *counter+=1;
                if *counter==4 {
                    *counter=0;
                    if let Some(palette)=ctx.raw_bg_faded[2].as_mut() {palette[1..12].rotate_right(1);}
                    if *rotate_base {if let Some(palette)=ctx.raw_bg_base[2].as_mut() {palette[1..12].rotate_right(1);}}
                }
                (ctx.arg7 as u16)!=0xFFFF
            }
            TaskMachine::GustPalette(cycle) => cycle.step(ctx.gust_palette_rotation),
            TaskMachine::BattlePal(task) => task.step(ctx.bg_palette_blend, ctx.mon_palette_blend,
                                                      ctx.raw_bg_base, ctx.raw_bg_faded),
            TaskMachine::RolePlay { phase, counter, distortions } => {
                if *phase == 2 {
                    *ctx.role_play = None; *ctx.blend_eva = None; *ctx.blend_evb = None;
                    return false;
                }
                if let Some(picture) = ctx.role_play.as_mut() {
                    if *phase == 0 {
                        let old = *counter; *counter += 1;
                        if old > 1 {
                            *counter = 0; picture.alpha += 1;
                            *ctx.blend_eva = Some(picture.alpha); *ctx.blend_evb = Some(16-picture.alpha);
                            if picture.alpha == 10 { *phase = 1; }
                        }
                    } else {
                        picture.x_scale -= 16; picture.y_scale += 128;
                        picture.double_size = true; *distortions += 1;
                        if *distortions == 9 { *ctx.role_play = None; *phase = 2; }
                    }
                }
                true
            }
            TaskMachine::SkillSwap { counter, emitted, tail, role, start, dest, origin, amplitude } => {
                *counter = counter.wrapping_add(1);
                if *tail { return *counter <= 17; }
                if *counter > 6 {
                    *counter = 0;
                    let variant = *emitted & 3;
                    let template = "sSkillSwapOrbSpriteTemplate";
        let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                        .template(template).and_then(|t| t.affine.as_ref())
                        .and_then(|table| table.variants.get(variant))
                        .map(|ops| AffineAnim::new_variant(ops.clone(), variant));
                    ctx.spawned.push(AnimSprite {
                        template: template.into(), kind: SpriteKind::Particle, side: *role,
                        x: (start.0-origin.0) as i16, y: (start.1-origin.1) as i16,
                        anchor_override: None, tag: 0, variant: 0, flip: (false, false),
                        subpriority: 0, oam_priority: ANIM_OAM_PRIORITY, oam_order: usize::MAX, gust_palette_rotation: 0, age: 0,
                        machine: SpriteMachine::SkillSwapOrb(ArcFlight {
                            flight: LinearFlight::new(16, *start, *dest),
                            amplitude: *amplitude, angle_step: 0x8000/16, angle: 0,
                        }),
                        default_lifetime: false, affine, counted: false,
                    });
                    *emitted += 1;
                    if *emitted == 12 { *tail = true; }
                }
                true
            }
            TaskMachine::BlendMon(blend) => blend.step(ctx.mon_palette_blend),
            TaskMachine::MonToSubstitute {phase,count,xscale,yscale,velocity}=>{
                let id=ctx.attacker_slot;let a=&mut ctx.battlers[id];
                match *phase {
                    0=>{*xscale=256;*yscale=256;*phase=1;}
                    1=>{
                        *xscale+=0x60;*yscale-=0xD;ctx.picture_matrix[id]=Some((*xscale,0,0,*yscale));
                        *count+=1;if *count==9 {ctx.picture_matrix[id]=None;ctx.picture_alpha[id]=0;*phase=2;}
                    }
                    2=>{ctx.substitute_picture[id]=Some(true);*velocity=0;*phase=3;}
                    3=>{a.y2=-200;a.x2=200;ctx.picture_alpha[id]=16;*phase=4;}
                    4=>{
                        *velocity+=112;a.y2+=*velocity>>8;
                        if a.y+if id&1==0 {17}else{16}+a.y2>=-32 {a.x2=0;}
                        a.y2=a.y2.min(0);
                        if a.y2==0 {
                            ctx.sfx.push(SfxEvent {frame:ctx.frame,song:118,pan:if id&1==0 {-64}else{63}});
                            *velocity-=0x800;*phase=5;
                        }
                    }
                    5=>{*velocity=(*velocity-112).max(0);a.y2-=*velocity>>8;if *velocity==0 {*phase=6;}}
                    _=>{
                        *velocity+=112;a.y2=(a.y2+(*velocity>>8)).min(0);
                        if a.y2==0 {ctx.sfx.push(SfxEvent {frame:ctx.frame,song:118,pan:if id&1==0 {-64}else{63}});return false;}
                    }
                }
                true
            }
            TaskMachine::SubstituteFade {state,counter,amount}=>{
                let id=ctx.attacker_slot;
                match *state {
                    0=>{ctx.picture_alpha[id]=16;*state=1;true}
                    1=>{
                        let old=*counter;*counter+=1;
                        if old>1 {*counter=0;*amount+=1;ctx.picture_alpha[id]=16-*amount;if *amount==16 {*state=2;}}
                        true
                    }
                    _=>{ctx.picture_alpha[id]=0;false}
                }
            }
            TaskMachine::SubstituteSwap {state,load_mon,player} => {
                let id=ctx.attacker_slot;
                match *state {
                    0=>{
                        let a=&mut ctx.battlers[id];a.x2+=if *player {-5} else {5};
                        // Native x is u32: the negative player boundary wraps.
                        if (a.x+a.x2+32) as u32>304 {*state=1;}
                        true
                    }
                    1=>{ctx.substitute_picture[id]=Some(!*load_mon);ctx.picture_alpha[id]=16;*state=2;true}
                    _=>{
                        let a=&mut ctx.battlers[id];a.x2+=if *player {5} else {-5};
                        if (*player && a.x2>=0) || (!*player && a.x2<=0) {a.x2=0;false} else {true}
                    }
                }
            }
            TaskMachine::Shake(shake) => shake.step(ctx.shakes),
            TaskMachine::Splash(splash) => splash.step(ctx.shakes),
            TaskMachine::Elliptical(ellipse) => ellipse.step(ctx.shakes),
            TaskMachine::HorizontalShake(shake) => shake.step(ctx),
            TaskMachine::ShakeBattleTerrain(shake) => shake.step(),
            TaskMachine::RotateMonToSide(rot) => rot.step(ctx.shakes, ctx.sprite_rot),
            TaskMachine::ElectricBolt(bolt) => bolt.step(ctx.spawned),
            TaskMachine::EruptionLaunchRocks(task) => task.step(ctx),
            TaskMachine::VoltTackleBolt {
                state,
                sign,
                gate,
                x3,
                x4,
                x5,
                x6,
            } => {
                if *state == 1 {
                    *gate += 1;
                    if *gate > 0 {
                        *gate = 0;
                        // CreateVoltTackleBolt twice: the head advances 16px
                        // a call and the pair stops as soon as it crosses.
                        if create_volt_tackle_bolt(ctx, *sign, x3, *x4, *x5, x6) {
                            *state = 2;
                        } else {
                            create_volt_tackle_bolt(ctx, *sign, x3, *x4, *x5, x6);
                        }
                    }
                } else if *ctx.awaited == 0 {
                    return false;
                }
                true
            }
            TaskMachine::Fixed { total, age } => {
                *age += 1;
                *age < *total
            }
            TaskMachine::HardwareFade => ctx
                .hw_fade
                .as_ref()
                .is_some_and(|f| f.active),
            TaskMachine::SlideOffScreen { side, speed } => {
                let anchor = ctx.anchor_mut(*side);
                anchor.x2 += *speed;
                let x = anchor.x + anchor.x2;
                x >= -32 && x <= DISPLAY_WIDTH + 32
            }
            TaskMachine::ColorCycle {
                cycles_left,
                restore,
                initial,
                target,
                delay,
                selector,
                color,
            } => {
                if ctx.fade_active() {
                    return true;
                }
                if *cycles_left == 0 {
                    return false;
                }
                let (from, to) = if *restore {
                    (*target, *initial)
                } else {
                    (*initial, *target)
                };
                let to = if *cycles_left == 1 { 0 } else { to };
                begin_script_fade(
                    ctx.fade,
                    *selector,
                    *delay,
                    from,
                    to,
                    *color,
                    ctx.attacker_slot,
                    ctx.target_slot,
                    ctx.battler_count == 4,
                );
                *restore = !*restore;
                *cycles_left -= 1;
                true
            }
        }
    }
}

struct LiveTask {
    counted: bool,
    priority: u8,
    serial: u64,
    machine: TaskMachine,
    /// Counted lifetime estimate (observability; `Fixed` machines only).
    lifetime: u32,
    /// The `createvisualtask` symbol this task came from.
    name: String,
    /// Its lifetime came from the declared fallback constant.
    default_lifetime: bool,
}

/// Sound-task model: emits its remaining events on schedule, then destroys
/// itself (decrementing gAnimSoundTaskCount — what `waitsound`/`end` watch).
enum SoundTask {
    Play(TimedSound),
    Pan(sound_pan::Slide),
}

struct TimedSound {
    ticks_to_play: u8,
    wait: u8,
    remaining: u32,
    song: i32,
    pan: i32,
}

impl TimedSound {
    fn done(&self) -> bool {
        self.remaining == 0
    }
}

/// The decomp's gAnimScriptCallback function pointer, as a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Callback {
    /// RunAnimScriptCommand.
    Run,
    /// WaitAnimFrameCount.
    WaitFrames,
}

/// One frame's worth of the counters the script's own gates read.  It is both
/// the *view* [`MoveAnim::gate_view`] hands the script (the live lists plus the
/// deaths the frame's own callbacks have just applied, which the script must
/// not see yet — see [`MoveAnim::deferred_deaths`]) and the tally of those
/// deferred deaths itself, so the two can be added apart.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct GateCounters {
    /// `gAnimVisualTaskCount`'s task half.
    pub visual_tasks: usize,
    /// The same counter's sprite half (the `createsprite` sprites).
    pub counted_sprites: usize,
    /// `gAnimSoundTaskCount`.
    pub sound_tasks: usize,
    /// `sMonAnimTaskIdArray[0..1]`'s "still live" bits (`monbg`).
    pub mon_bg: [bool; 2],
}

/// Interpreter over one move's animation command stream.
pub struct MoveAnim<'a> {
    trainer_ball: Option<ball_throw::State>,
    safari: Option<safari::State>,
    db: &'a MoveAnimsDb,
    entry: std::borrow::Cow<'a,[AnimCmd]>,
    owned_db: Option<std::sync::Arc<MoveAnimsDb>>,
    pub(crate) preview_icons:Option<std::sync::Arc<firered_data::IconDb>>,
    pub(crate) preview_sprites: Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>,
    /// Name of the current label stream (fall-through lookups).
    entry_name: String,
    pc: usize,
    /// Call frames: the *label name* and the return pc. The name is what the
    /// linear fall-through needs when a called label runs off its end
    /// (`entry_name` must follow `entry`, docs/regression-m458).
    stack: Vec<(String, usize)>,
    /// sAnimFramesToWait (negative = resume next frame, per `delay 0`).
    wait: i32,
    /// gAnimScriptCallback (RunAnimScriptCommand / WaitAnimFrameCount).
    callback: Callback,
    active: bool,
    /// gBattleAnimArgs (setarg writes, createsprite overwrites, jumpargeq reads).
    args: [i32; 16],
    /// gAnimMoveTurn (choosetwoturnanim / jumpifmoveturn).
    turn: u32,
    /// Active Random state: live battle callbacks adopt their owner via
    /// tick_shared; standalone animation fixtures retain a fixed script seed.
    rng: u32,
    rng_calls: u64,
    attacker_is_player: bool,
    target_is_player: bool,
    /// Most recent loadspritegfx tag (sprite colour keying).
    cur_tag: i32,
    /// The gPaletteFade singleton; software blends bind to it (and, from
    /// M875, the battle's draw reads its mask and coefficient off it).
    palette_fade: Option<ScriptFade>,
    /// `gPaletteFade` with mode HARDWARE_FADE (AnimTask_HardwarePaletteFade).
    pub hw_fade: Option<HwFade>,
    /// The battler sprite offsets as the screen shows them — see
    /// [`MoveAnim::drawn_mon_sprite_offsets`].
    drawn_offsets: (i32, i32, i32, i32),
    /// The two battler sprites' own `x2`/`y2` as the `ShakeMon` family leaves
    /// them, `[slot][axis]` — one shared field per sprite, like the ROM's
    /// `gSprites[gBattlerSpriteIds[..]].x2` — read by
    /// [`MoveAnim::mon_shake`] and written by the shake tasks in place.
    shakes: [[i32; 2]; 4],
    /// The same field as the screen shows it: the ROM builds the OAM buffer a
    /// frame after the write, so a shake's offset lands one frame late (the
    /// `drawn_offsets` above, for the tasks' own channel).
    drawn_shakes: [[i32; 2]; 4],
    drawn_battler_offsets: [[i32; 2]; 4],
    /// BG3 is copied by VBlankCB_Battle. RunTasks writes battler x2 after
    /// BuildOamBuffer, so that write crosses one additional display boundary.
    uploaded_shake_bg3: Option<i32>,
    gust_palette_rotation: u8,
    queued_shake_oam_x: [Option<i32>; 4],
    queued_task_oam: [Option<[i32; 2]>; 4],
    scaling_oam: [Option<battler_affine::Oam>; 4],
    substitute_picture: [Option<bool>;4],
    drawn_substitute_picture: [Option<bool>;4],
    picture_alpha:[u8;4],drawn_picture_alpha:[u8;4],
    picture_matrix:[Option<(i32,i32,i32,i32)>;4],drawn_picture_matrix:[Option<(i32,i32,i32,i32)>;4],
    mon_palette_blend: [Option<(u8, [i32; 3])>; 4],
    drawn_mon_palette_blend: [Option<(u8, [i32; 3])>; 4],
    role_play: Option<RolePlaySilhouette>, drawn_role_play: Option<RolePlaySilhouette>,
    bg_palette_blend: [Option<(u8,[i32;3])>;16], drawn_bg_palette_blend: [Option<(u8,[i32;3])>;16],
    mon_bg_copies: [Option<MonBgCopy>;2], drawn_mon_bg_copies: [Option<MonBgCopy>;2],
    mon_bg_hidden: [bool;4], drawn_mon_bg_hidden: [bool;4],
    next_task_serial: u64, current_task_priority: u8,
    minimize:Option<MinimizeAnimation>,drawn_minimize:Option<MinimizeAnimation>,
    buffered_traces: Vec<TracePicture>,
    drawn_traces: Vec<TracePicture>,
    battle_animation_arg:u16,battler_visible:[bool;4],stat_change:Option<StatChangeMask>,drawn_stat_change:Option<StatChangeMask>,
    metal: Option<MetallicShine>,
    drawn_metal: Option<MetallicShine>,
    cure: Option<CureBubbles>,
    drawn_cure: Option<CureBubbles>,
    surf: Option<SurfWave>,
    drawn_surf: Option<SurfWave>,
    gray: [bool; 4],
    drawn_gray: [bool; 4],
    video_work: Option<VideoWork>,
    form_change:Option<form_change::State>,drawn_form_change:Option<form_change::State>,
    picture_forms: [firered_data::castform::Form; 4],
    bg_scroll:[i16;2], drawn_bg_scroll:[i16;2], bg_small_screen:bool, drawn_bg_small_screen:bool,
    raw_bg_base: Box<RawBgPalettes>, raw_bg_faded: Box<RawBgPalettes>, drawn_raw_bg: Box<RawBgPalettes>,
    /// Each battler sprite's own rotation, `[slot]` indexed 0 the player's
    /// sprite and 1 the enemy's — the `RotateMon*` tasks' `SetSpriteRotScale`
    /// writes, which the picture samples through (see
    /// [`MoveAnim::mon_rotation`]).  One field per *sprite*, like the shake
    /// offsets above and the ROM's own OAM matrix: a task that walks away
    /// without resetting leaves it standing for the next one (DOUBLE_EDGE and
    /// ARM_THRUST pair a mode 0 leg with a mode 1 leg that carries on from it).
    sprite_rot: [Option<i32>; 4],
    /// The same as the screen shows it — see
    /// [`MoveAnim::drawn_mon_rotation`].  It rides the same one-frame OAM lag
    /// as the offsets above: the matrix a tile is sampled through reaches the
    /// OAM a frame after the write.
    drawn_rotation: [Option<i32>; 4],
    /// The two battlers' species, [player, enemy] — what the anchor model's
    /// picture offsets need (`GetBattlerSpriteFinal_Y`'s `GetBattlerYDelta`).
    /// Empty until the battle tells us (M583).
    pub species: [String; 2],
    double_participants: Option<(usize, usize, [String; 4])>,
    /// `gAnimMovePower`: the running move's own power, which
    /// `AnimTask_HorizontalShake` falls back to for its amplitude when a
    /// script passes 0 (battle_anim_ground.c:560-563).  The battle fills it in
    /// with the move's table entry (M877).
    pub move_power: u8,
    pub(crate) friendship: [u8; 4],
    /// Attacker's disable-struct counter in the move-animation packet.
    pub(crate) fury_cutter_count: u8,
    /// gAnimMoveDmg decoded by the actual move-animation controller.
    pub move_damage: i32,
    /// Task_FadeToBg state (fadetobg/restorebg; polled by waitbgfade*).
    bg_fade: Option<BgFade>,

    pub frame: u32,
    pub sfx_log: Vec<SfxEvent>,
    /// Cries the animation produced this tick (M554) — the battle drains it
    /// the same way it drains `sfx_log`.
    pub cry_log: Vec<CryCue>,
    /// Cues scheduled for a later frame (the double-cry / echo tasks' second
    /// call).
    pending_cries: Vec<(u32, CryCue)>,
    pub fx_log: Vec<FxEvent>,
    /// The blend registers' EVA while a `setalpha` is in force (None after
    /// `blendoff`): the animation layer mixes with the frame at eva/16
    /// (src/battle_anim.c Cmd_setalpha sets BLDCNT/BLDALPHA outright).
    /// `setalpha`'s BLDALPHA pair: the sprite's own weight and the
    /// background's. The hardware blends `(src * EVA + dst * EVB) / 16`, so
    /// the destination's weight is EVB — *not* `16 - EVA` (they only coincide
    /// when the two add up to 16, and `setalpha 12, 8` does not).
    blend_eva: Option<u8>,
    blend_evb: Option<u8>,
    /// `invisible`/`visible` on a battler's own sprite, indexed
    /// [enemy, player] (the script names ANIM_ATTACKER/ANIM_TARGET and the
    /// battle's target side factors in).
    hidden: [bool; 4],
    /// M572 anchor model: the two battler sprites' geometry, indexed
    /// [player, enemy].  Single-battle `sBattlerCoords` only.
    pub battlers: [BattlerAnchor; 4],
    /// Sprites a task spawned and is waiting on (Eruption's
    /// tActiveSprites, Volt Tackle's live-bolt count).
    awaited: i32,
    /// The effect background `changebg`/`fadetobg` switched to (an index into
    /// gBattleAnimBackgroundTable); None while the field's own background is
    /// up (also after `restorebg`).
    bg: Option<u8>,
    pub sprites: Vec<AnimSprite>,
    displayed_projectiles: Vec<AnimSprite>,
    visual_tasks: Vec<LiveTask>,
    sound_tasks: Vec<SoundTask>,
    /// Ordered against the play requests in sfx_log; never counted as a new song.
    pan_writes: Vec<(usize, i8)>,
    sound_paused_through: u32,
    /// What the script's own gates see this frame — the counters as of the
    /// **end of the previous one**.
    ///
    /// The ROM runs the two halves of a frame in two different callbacks:
    /// the anim script in `gMain.callback1` (`BattleMainCB1` →
    /// `gBattleMainFunc` + the battler controllers → `gAnimScriptCallback`,
    /// src/battle_main.c:2204-2209, battle_controller_player.c:2355) and
    /// every sprite/task callback in `callback2` (`BattleMainCB2` →
    /// `AnimateSprites` + `RunTasks`, :1447-1455; `main.c` calls callback1
    /// before callback2).  So `gAnimVisualTaskCount` / `gAnimSoundTaskCount`
    /// are read by the script a frame *before* the death it gates on has
    /// happened in that same frame — M1035 measured it on ROCK_TOMB: the
    /// terrain task's last body call runs in frame 25 (`gAnimVisualTaskCount`
    /// 1 → 0 across that frame) and the script's `waitforvisualfinish` only
    /// lets go on frame 26.  The port used to hand the script the counts the
    /// same frame's `tick_tasks` had just left, which released every counted
    /// gate one frame early.  What the counters gain *this* frame is still
    /// visible (the script's own `createvisualtask`/`createsprite` bump them
    /// in place), so only the callbacks' deaths are deferred — see
    /// [`MoveAnim::gate_view`].
    deferred_deaths: GateCounters,
    /// A native Main CB1 script callback and its following CB2 tail share
    /// one animation frame. Legacy tick never opens this split callback.
    native_frame_open: bool,
    electric_oam_hold: Option<u32>,
    main_move_controller: bool,
    /// `gMPlayInfo_SE1` / `gMPlayInfo_SE2` (`IsSEPlaying`, src/sound.c:612-619):
    /// the frame each player's current cue runs out of *sequence*. The port
    /// reads a cue's own pattern off the rendered SE table
    /// (`assets/sfx/index.json`'s `track_frames`, M1026 — not the WAV's
    /// `seconds`, which stops at the audible tail); a *looping* cue never runs
    /// out, which is what the ROM's 90-frame halt is for
    /// (src/battle_anim.c:479-490).
    se_until: [u32; 2],
    /// `sSoundAnimFramesToWait`: how many `end`/`waitsound` calls have found
    /// an SE still playing. The ROM resets it whenever the task counts are up
    /// again and halts both players once it passes 90.
    se_wait: u32,
    /// `sMonAnimTaskIdArray[0]` / `[1]` (src/battle_anim.c:36, written by
    /// `Cmd_monbg` :580/:611): whether each side's `monbg` copy still has its
    /// live `Task_InitUpdateMonBg`.  `Cmd_end` (:470) refuses to clear
    /// `gAnimScriptActive` while either is set, so the copy's *whole*
    /// lifetime — not just the `monbg` command — is part of the animation
    /// (M1023: 174 of the 356 move scripts call `monbg`).
    mon_bg_task: [bool; 2],
    /// Display frame that launched Task_ClearMonBg with a live BG copy.
    clear_mon_bg: Option<u32>,
    /// Every sprite/task spawned so far with its lifetime provenance — the
    /// M571 lifetime audit's input.
    pub spawn_log: Vec<SpawnRecord>,
    /// M571 audit knock: treat every un-ported lifetime as 0 (the
    /// "no guessed defaults" counterfactual).
    pub zero_all_defaults: bool,
    /// M571 audit knock: treat these named templates/tasks as if their
    /// lifetime were 0, everything else unchanged (per-template attribution).
    pub zeroed: Vec<String>,
    /// Set by `sprite_machine` when it fell through to the declared default.
    last_sprite_default: bool,
    /// The sprite the machine factory just built should start on (the anim
    /// table's variant index — `StartSpriteAnim(sprite, 1)` in
    /// `AnimRoarNoiseLine_Init` is the sheet's second half), and whether its
    /// art is flipped (`sprite->hFlip` / `vFlip`).
    last_sprite_variant: usize,
    last_sprite_flip: (bool, bool),
    /// Set by `cmd_createvisualtask`'s final branch — the ported `else if`
    /// arms in front of it share the same tail, so they say so explicitly.
    last_task_default: bool,
}

impl<'a> MoveAnim<'a> {
    /// Own a preview script database without leaking it into a static table.
    pub fn from_owned(db:std::sync::Arc<MoveAnimsDb>,move_name:&str,attacker:bool,target:bool,turn:u32)->Option<Self>{
        let entry=db.script_for(move_name)?.to_vec();let label=db.moves.get(move_name)?.entry.clone();
        let mut anim=Self::from_entry(MoveAnimsDb::shared(),&[],label,move_name,attacker,target,turn);
        anim.entry=std::borrow::Cow::Owned(entry);anim.owned_db=Some(db);Some(anim)
    }
    fn label_stream(&self,label:&str)->Option<std::borrow::Cow<'a,[AnimCmd]>>{
        match &self.owned_db {
            Some(db)=>db.label(label).map(|rows|std::borrow::Cow::Owned(rows.to_vec())),
            None=>self.db.label(label).map(std::borrow::Cow::Borrowed),
        }
    }
    pub fn new(
        db: &'a MoveAnimsDb,
        move_name: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<MoveAnim<'a>> {
        let entry = db.script_for(move_name)?;
        let entry_name = db.moves.get(move_name).map(|m| m.entry.clone()).unwrap_or_default();
        Some(Self::from_entry(
            db,
            entry,
            entry_name,
            move_name,
            attacker_is_player,
            target_is_player,
            turn,
        ))
    }

    /// The same interpreter over a **label** of the general animation table
    /// (M1072): the `General_*` scripts `playanimation` names
    /// (`data/battle_anim_scripts.s:10804-10822` for the delayed-hit pair),
    /// which have no `moves` entry — `script_for` only resolves moves, the
    /// general table's ids are reached by their own label.
    ///
    /// `target_is_player` is the script's `gAnimTarget` *after* the
    /// `AnimTask_SetAnimTargetToBattlerTarget` redirect the scripts open
    /// with: the general table launches with attacker == target
    /// (`battle_gfx_sfx_util.c:230-231`, one battler for all three operands
    /// in `playanimation`, `battle_controller_player.c:2833`), and the task
    /// rewrites `gBattleAnimTarget = gBattlerTarget`
    /// (`battle_anim_utility_funcs.c:935-939`) — the caller passes the
    /// landing's own target here because the port has no such global.
    pub fn from_label(
        db: &'a MoveAnimsDb,
        label: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<MoveAnim<'a>> {
        let entry = db.label(label)?;
        let mut anim = Self::from_entry(
            db,
            entry,
            label.to_string(),
            label,
            attacker_is_player,
            target_is_player,
            turn,
        );
        // General/status scripts are polled by a RunTasks callback in CB2.
        anim.main_move_controller = false;
        Some(anim)
    }

    /// Native battler ids: player left, enemy left, player right, enemy right.
    /// Bind before the first callback; roles can also name a same-side target.
    pub(crate) fn bind_double_participants(&mut self, attacker: usize, target: usize, species: [String; 4]) {
        assert!(attacker < 4 && target < 4);
        self.attacker_is_player = attacker & 1 == 0;
        self.target_is_player = target & 1 == 0;
        self.double_participants = Some((attacker, target, species));
        for (anchor, (x, y)) in self.battlers.iter_mut().zip([(32,80),(200,40),(90,88),(152,32)]) {
            anchor.x = x; anchor.y = y;
        }
    }

    #[cfg(test)]
    fn bind_double_pair(&mut self, player_right: bool, enemy_right: bool) {
        let player = usize::from(player_right) * 2;
        let enemy = usize::from(enemy_right) * 2 + 1;
        let attacker = if self.attacker_is_player { player } else { enemy };
        let target = if self.target_is_player { player } else { enemy };
        self.bind_double_participants(attacker, target, std::array::from_fn(|id| self.species[id & 1].clone()));
    }

    pub(crate) fn bind_substitute_pictures(&mut self,pictures:[bool;4]) {
        self.substitute_picture=pictures.map(Some);self.drawn_substitute_picture=self.substitute_picture;
    }
    /// OBJ palette entries 1..15 are tinted; index 0 stays transparent.
    pub(crate) fn mon_palette_pixel(&self, color: dotzuki_engine::render::Rgba, id: usize) -> dotzuki_engine::render::Rgba {
        if let Some((amount, target)) = self.drawn_mon_palette_blend[id] {
            crate::fade::blend_rgb_target(color, target, amount)
        } else if self.drawn_gray[id] {
            let c = ((color.r >> 3) + (color.g >> 3) + (color.b >> 3)) / 3;
            let c = c << 3 | c >> 2;
            dotzuki_engine::render::Rgba::rgb(c, c, c)
        } else { color }
    }
    pub(crate) fn drawn_role_play(&self) -> Option<&RolePlaySilhouette> { self.drawn_role_play.as_ref() }
    pub(crate) fn drawn_picture_matrix(&self,id:usize)->Option<(i32,i32,i32,i32)> {self.drawn_picture_matrix[id]}
    pub(crate) fn drawn_picture_alpha(&self,id:usize)->u8 {self.drawn_picture_alpha[id]}
    pub(crate) fn drawn_substitute_picture(&self,id:usize)->Option<bool> {self.drawn_substitute_picture[id]}

    pub(crate) fn battler_hidden(&self, id: usize) -> bool { self.hidden[id] || self.drawn_mon_bg_hidden[id] }
    pub(crate) fn drawn_mon_bg_copies(&self) -> impl Iterator<Item=&MonBgCopy> {
        self.drawn_mon_bg_copies.iter().flatten()
    }
    pub(crate) fn mon_bg_pixel(&self,color:dotzuki_engine::render::Rgba,copy:&MonBgCopy)->dotzuki_engine::render::Rgba {
        // This is one shared faded BG bank: the last writer wins, including
        // a copy callback that restores the source's unblended colours.
        let value=self.drawn_bg_palette_blend[copy.bank];
        value.map_or(color,|(a,c)|crate::fade::blend_rgb_target(color,c,a))
    }
    fn flush_initial_fade(&mut self) -> bool {
        let pending=self.palette_fade.as_mut().and_then(|f|f.pending_initial.take().map(|pass|(*f,pass)));
        if let Some((fade,pass))=pending {
            apply_fade_pass(fade,pass,&mut self.mon_palette_blend,&mut self.bg_palette_blend,&self.raw_bg_base,&mut self.raw_bg_faded);
            self.drawn_mon_palette_blend=self.mon_palette_blend;
            self.drawn_bg_palette_blend=self.bg_palette_blend;
            *self.drawn_raw_bg=*self.raw_bg_faded;
            return true;
        }
        false
    }
    fn flush_command_fade(&mut self) {
        if self.flush_initial_fade() {
            // CB1 creates the fade before CB2's UpdatePaletteFade on the same
            // frame. The script stream is normalized after callbacks here,
            // like the shake factories: account for that birth-frame pass.
            let update=self.palette_fade.as_mut().and_then(|f|f.walk.tick().map(|pass|(*f,pass)));
            if let Some((fade,pass))=update {apply_fade_pass(fade,pass,&mut self.mon_palette_blend,&mut self.bg_palette_blend,&self.raw_bg_base,&mut self.raw_bg_faded);}
        }
    }
    pub(crate) fn drawn_minimize(&self)->Option<&MinimizeAnimation> {self.drawn_minimize.as_ref()}
    pub(crate) fn drawn_battler_matrix(&self,id:usize)->i32 {self.drawn_minimize.as_ref().filter(|m|m.actor==id).map_or(256,|m|m.matrix)}
    pub(crate) fn bind_battle_animation_arg(&mut self,arg:u16) {self.battle_animation_arg=arg;}
    pub(crate) fn bind_battler_visibility(&mut self,visible:[bool;4]) {self.battler_visible=visible;}
    fn visible_anim_battler(&self, id: usize) -> bool {
        (id < 2 || self.double_participants.is_some()) && self.battler_visible[id] && !self.hidden[id]
    }
    fn selected_palette_mask(&self, selector: i32) -> u32 {
        let attacker = self.battler_slot_of(ANIM_ATTACKER);
        let target = self.battler_slot_of(ANIM_TARGET);
        let mut mask = unpack_selected_palettes(selector, attacker as u8, target as u8);
        for (bit, id) in [(F_PAL_ATK_PARTNER, attacker ^ 2), (F_PAL_DEF_PARTNER, target ^ 2)] {
            if selector & bit != 0 && self.visible_anim_battler(id) {
                mask |= 1 << (16 + id);
            }
        }
        mask
    }
    pub(crate) fn drawn_stat_change(&self)->Option<&StatChangeMask> {self.drawn_stat_change.as_ref()}
    pub(crate) fn surf_wave(&self) -> Option<SurfWave> { self.drawn_surf }

    pub(crate) fn picture_window(&self) -> Option<PictureWindow> {
        self.drawn_metal.filter(|metal| metal.age < 64).map(PictureWindow::Metal)
            .or_else(|| self.drawn_cure.filter(|m| m.alpha() != 0).map(PictureWindow::Cure))
            .or_else(|| self.drawn_stat_change.filter(|m| m.enabled).map(PictureWindow::Stats))
    }
    pub(crate) fn stat_mask_color(&self,mask:&StatChangeMask,x:i32,y:i32)->Option<dotzuki_engine::render::Rgba> {
        let index=firered_data::battle_bg::stat_change_mask_index(mask.down,(x+mask.scroll[0] as i32).rem_euclid(256) as usize,(y+mask.scroll[1] as i32).rem_euclid(256) as usize);
        if index==0 {return None;}
        let palette=self.drawn_raw_bg[8].unwrap_or_else(||firered_data::battle_bg::stat_change_mask_palette(mask.stat));let c=palette[index as usize];
        let ch=|shift:u32|{let v=((c>>shift)&31u16) as u8;(v<<3)|(v>>2)};
        Some(dotzuki_engine::render::Rgba::rgb(ch(0),ch(5),ch(10)))
    }
    pub(crate) fn drawn_bg_scroll_state(&self)->([i16;2],bool) {(self.drawn_bg_scroll,self.drawn_bg_small_screen)}
    pub(crate) fn effect_background_pixel(&self,image:&firered_data::battle_bg::MoveAnimBg,x:usize,y:usize)->Option<dotzuki_engine::render::Rgba> {
        let offset=y*image.width+x;
        let (index,bank)=if self.drawn_bg_small_screen && !image.screen.is_empty() {
            let sx=(x as i32+self.drawn_bg_scroll[0] as i32).rem_euclid(256) as usize;
            let sy=(y as i32+self.drawn_bg_scroll[1] as i32).rem_euclid(256) as usize;
            let pixel=image.screen[sy*256+sx];((pixel&15) as usize,pixel>>4)
        } else {(image.indices[offset] as usize,image.palette_bank)};
        if index==0 {return None;}
        // Native sliding scripts only expose bank 2: the other bank cells
        // are padding below the horizontal-only backgrounds' playfield.
        if bank!=image.palette_bank {return None;}
        if let Some(palette)=self.drawn_raw_bg[image.palette_bank as usize] {
            let color=palette[index];let channel=|shift:u32|{let c=((color>>shift)&31u16) as u8;(c<<3)|(c>>2)};
            Some(dotzuki_engine::render::Rgba::rgb(channel(0),channel(5),channel(10)))
        } else {
            let p=offset*4;Some(self.bg_palette_pixel(dotzuki_engine::render::Rgba::rgb(image.pixels[p],image.pixels[p+1],image.pixels[p+2]),image.palette_bank))
        }
    }
    pub(crate) fn bg_palette_pixel(&self,color:dotzuki_engine::render::Rgba,bank:u8)->dotzuki_engine::render::Rgba {
        self.drawn_bg_palette_blend[bank as usize].map_or(color,|(a,c)|crate::fade::blend_rgb_target(color,c,a))
    }
    fn load_background(&mut self,id:Option<u8>) {
        self.bg=id;
        // LoadCompressedPalette writes both buffers; LoadDefaultBg reloads
        // the normal field banks instead of inheriting an earlier blend.
        if let Some(id)=id {
            self.bg_palette_blend[2]=None;
            let palette=firered_data::battle_bg::move_anim_bg(id).map(|image|image.palette);
            self.raw_bg_base[2]=palette;self.raw_bg_faded[2]=palette;
        } else {for bank in 1..=3 {self.bg_palette_blend[bank]=None;self.raw_bg_base[bank]=None;self.raw_bg_faded[bank]=None;}}
    }
    pub(crate) fn field_palette_pixel(&self,color:dotzuki_engine::render::Rgba)->dotzuki_engine::render::Rgba {
        self.drawn_bg_palette_blend[1].map_or(color,|(a,c)|crate::fade::blend_rgb_target(color,c,a))
    }
    fn install_mon_bg(&mut self,role:i32,follow:bool) {
        let attacker=role==0||role==2;
        let primary=self.battler_slot_of(if attacker {0}else{1});
        for (slot,id) in [primary,primary^2].into_iter().enumerate() {
            if (self.double_participants.is_none() && id>=2) || self.hidden[id] {continue;}
            let (coords,_)=firered_data::battle_bg::mon_coords(self.species_at(id));
            let y=self.battlers[id].y+if id&1==0 {coords.back_y as i32}else{coords.front_y as i32};
            let bank=if id==1||id==2 {8}else{9};
            self.next_task_serial+=1;
            self.mon_bg_copies[slot]=Some(MonBgCopy {id,bank,
                x:self.battlers[id].x,y,
                offset:[self.battlers[id].x2+self.shakes[id][0],self.battlers[id].y2+self.shakes[id][1]],
                follow,palette:None,task_serial:self.next_task_serial});
            // MoveBattlerSpriteToBG loads the unfaded OBJ palette initially.
            self.bg_palette_blend[bank]=None;
            self.mon_bg_hidden[id]=true;
            self.mon_bg_task[slot]=follow;
        }
    }



    pub(crate) fn drawn_battler_offset(&self, id: usize) -> (i32, i32) {
        self.drawn_battler_offsets.get(id).zip(self.drawn_shakes.get(id))
            .map_or((0, 0), |(offset, shake)| (offset[0] + shake[0], offset[1] + shake[1]))
    }

    pub(crate) fn set_table_arguments(&mut self, args: &[i32]) {
        self.args.fill(0);
        for (slot,value) in self.args.iter_mut().zip(args) {*slot=*value;}
    }

    /// Shared body of `new`/`from_label`; `seed_src` is what the RNG seed
    /// hashes (the move's name, or the label for a table animation).
    fn from_entry(
        db: &'a MoveAnimsDb,
        entry: &'a [AnimCmd],
        entry_name: String,
        seed_src: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> MoveAnim<'a> {
        MoveAnim {
            trainer_ball: None,
            safari: None,
            db,
            entry: std::borrow::Cow::Borrowed(entry),
            owned_db: None,
            preview_icons:None,
            preview_sprites: None,
            entry_name,
            pc: 0,
            stack: Vec::new(),
            wait: 0,
            callback: Callback::Run,
            active: true,
            args: [0; 16],
            turn,
            rng: {
                // A fixed seed mixed with the animation's own name (the move,
                // or the general table's label): deterministic (scenes replay
                // identically) and different per script.
                let mut seed = 0x9E37_79B9u32 ^ turn.wrapping_mul(2_654_435_761);
                for b in seed_src.bytes() {
                    seed = seed.wrapping_mul(31).wrapping_add(b as u32);
                }
                seed
            },
            rng_calls: 0,
            attacker_is_player,
            target_is_player,
            cur_tag: 0,
            palette_fade: None,
            hw_fade: None,
            drawn_offsets: (0, 0, 0, 0),
            shakes: [[0, 0]; 4],
            drawn_shakes: [[0, 0]; 4],
            drawn_battler_offsets: [[0, 0]; 4],
            uploaded_shake_bg3: None,
            gust_palette_rotation: 0,
            queued_shake_oam_x: [None; 4],
            queued_task_oam: [None; 4],
            scaling_oam: [None; 4],
            substitute_picture:[None;4],drawn_substitute_picture:[None;4],picture_alpha:[16;4],drawn_picture_alpha:[16;4],picture_matrix:[None;4],drawn_picture_matrix:[None;4],
            mon_palette_blend: [None; 4], drawn_mon_palette_blend: [None; 4],
            role_play: None, drawn_role_play: None,
            bg_palette_blend: [None;16], drawn_bg_palette_blend: [None;16],
            mon_bg_copies: [None,None], drawn_mon_bg_copies: [None,None],
            mon_bg_hidden: [false;4], drawn_mon_bg_hidden: [false;4],
            next_task_serial: 0, current_task_priority: 0,
            minimize:None,drawn_minimize:None,
            buffered_traces: Vec::new(),
            drawn_traces: Vec::new(),
            battle_animation_arg:0,battler_visible:[true;4],stat_change:None,drawn_stat_change:None,
            metal: None, drawn_metal: None, cure: None, drawn_cure: None, surf: None, drawn_surf: None, gray: [false; 4], drawn_gray: [false; 4], video_work: None,
            form_change:None,drawn_form_change:None,
            picture_forms: [firered_data::castform::Form::Normal; 4],
            bg_scroll:[0;2],drawn_bg_scroll:[0;2],bg_small_screen:false,drawn_bg_small_screen:false,
            raw_bg_base:Box::new([None;16]),raw_bg_faded:Box::new([None;16]),drawn_raw_bg:Box::new([None;16]),
            sprite_rot: [None; 4],
            drawn_rotation: [None; 4],
            species: [String::new(), String::new()],
            double_participants: None,
            move_power: 0,
            friendship: [0; 4],
            fury_cutter_count: 0,
            move_damage: 0,
            bg_fade: None,
            frame: 0,
            sfx_log: Vec::new(),
            cry_log: Vec::new(),
            pending_cries: Vec::new(),
            fx_log: Vec::new(),
            blend_eva: None,
            blend_evb: None,
            hidden: [false; 4],
            battlers: [
                BattlerAnchor {
                    x: firered_data::battle_bg::PLAYER_LEFT_CENTER.0,
                    y: firered_data::battle_bg::PLAYER_LEFT_CENTER.1,
                    ..Default::default()
                },
                BattlerAnchor {
                    x: firered_data::battle_bg::OPPONENT_LEFT_CENTER.0,
                    y: firered_data::battle_bg::OPPONENT_LEFT_CENTER.1,
                    ..Default::default()
                },
                BattlerAnchor { x: 48, y: 40, ..Default::default() },
                BattlerAnchor { x: 112, y: 80, ..Default::default() },
            ],
            bg: None,
            awaited: 0,
            sprites: Vec::new(),
            displayed_projectiles: Vec::new(),
            visual_tasks: Vec::new(),
            sound_tasks: Vec::new(), pan_writes: Vec::new(), sound_paused_through: 0,
            deferred_deaths: GateCounters::default(),
            native_frame_open: false,
            electric_oam_hold: None,
            main_move_controller: true,
            se_until: [0, 0],
            se_wait: 0,
            mon_bg_task: [false, false],
            clear_mon_bg: None,
            spawn_log: Vec::new(),
            zero_all_defaults: false,
            zeroed: Vec::new(),
            last_sprite_default: false,
            last_sprite_variant: 0,
            last_sprite_flip: (false, false),
            last_task_default: false,
        }
    }

    pub fn is_done(&self) -> bool {
        !self.active
    }

    /// Ordinary PlayerHandleBallThrowAnim's BALL_TRAINER_BLOCK context.
    /// Bind before launching the real Special_BallThrow command stream.
    pub(crate) fn bind_trainer_ball(&mut self, kind: crate::ball_anim::BallKind) {
        assert_eq!(self.frame, 0, "ball context precedes the animation callback");
        self.trainer_ball = Some(ball_throw::State::new(kind));
    }
    pub(crate) fn trainer_ball_doing(&self) -> bool {
        self.trainer_ball.as_ref().is_some_and(|b| b.doing)
    }
    pub(crate) fn drawn_trainer_ball(&self) -> Option<(crate::ball_anim::BallKind, i32, i32)> {
        self.trainer_ball.as_ref().and_then(|b| b.drawn.map(|(x,y)| (b.kind,x,y)))
    }
    pub(crate) fn trainer_ball_projection(&self) -> Option<serde_json::Value> {
        self.trainer_ball.as_ref().map(ball_throw::State::projection)
    }

    /// General Safari scripts receive the controller's actual battler roles;
    /// the DecideAnimSides task changes them on the command that owns it.
    pub(crate) fn bind_safari(&mut self, reaction: u8) {
        assert_eq!(self.frame, 0, "Safari context precedes the animation callback");
        self.safari = Some(safari::State::new(reaction));
    }
    pub(crate) fn safari_animation_projection(&self) -> Option<serde_json::Value> {
        self.safari.as_ref().map(safari::State::projection)
    }
    pub(crate) fn drawn_safari_player_pose(&self) -> Option<(usize, i32)> {
        self.safari.as_ref().map(|state| state.drawn_player)
    }

    /// Whether the enemy side is the animation's attacker (single battles).
    pub fn enemy_is_attacker(&self) -> bool {
        !self.attacker_is_player
    }

    /// Whether ANIM_ATTACKER (as opposed to ANIM_TARGET) is the player's side —
    /// what a `cry_log` cue's `side` resolves against.
    /// Configure all four physical anchors before the first interpreter tick.
    pub fn set_doubles(&mut self, attacker:usize, target:usize, species:[String;4]) {
        self.configure_doubles(attacker,target,species).expect("valid doubles participants before playback");
    }

    pub fn battler_draw_state(&self,id:usize)->(i32,i32,bool,Option<i32>) {
        let (x,y)=self.drawn_battler_offset(id);
        (x,y,self.battler_hidden(id),self.drawn_battler_rotation(id))
    }

    pub fn attacker_is_player(&self) -> bool {
        self.attacker_is_player
    }

    /// The battle terrain's horizontal scroll (`gBattle_BG3_X`) as the running
    /// `AnimTask_HorizontalShake` left it: nonzero while the terrain half of
    /// Earthquake/Fissure/Magnitude's shake is in its write states, and back to
    /// the value the init captured at the end (M877).  The port's terrain
    /// assets carry the margin a scroll needs (M881), so this is the number of
    /// pixels the field is shifted by — on the frame it is written: the ROM's
    /// own frames show this half leading the battlers' `x2` by one (see
    /// [`MoveAnim::drawn_mon_sprite_offsets`] for that lag).
    ///
    /// `AnimTask_ShakeBattleTerrain` writes the same global (`±xOffset`), so
    /// whichever of the two tasks is on the list last is what the field
    /// scrolls by — the ROM's single global, one writer at a time.
    pub fn terrain_x(&self) -> i32 {
        self.uploaded_shake_bg3.unwrap_or_else(|| self.cpu_terrain_x())
    }

    pub(crate) fn cpu_terrain_x(&self) -> i32 {
        let mut x = 0;
        for t in &self.visual_tasks {
            match &t.machine {
                TaskMachine::HorizontalShake(shake) => {
                    if shake.kind == HShakeKind::Terrain {
                        x = shake.bg3_x;
                    }
                }
                TaskMachine::ShakeBattleTerrain(shake) => x = shake.bg3_x,
                _ => {}
            }
        }
        x
    }

    /// The battle terrain's vertical scroll (`gBattle_BG3_Y`) as
    /// `AnimTask_ShakeBattleTerrain` left it — ROCK_TOMB, BLAST_BURN and
    /// HYPER_VOICE's half of the shake, `-yOffset` on its write frames and 0
    /// once the task dies (M1027 pinned the numbers; M1034 renders them: the
    /// terrain assets carry `BATTLE_VMARGIN` rows of the map above and below
    /// the view, so `battle.rs`'s field blit shows the shifted window).  Like
    /// [`MoveAnim::terrain_x`] this is the value the draw uses on the frame it
    /// is written — the BG registers go up the frame they are set.
    pub fn terrain_y(&self) -> i32 {
        let mut y = 0;
        for t in &self.visual_tasks {
            if let TaskMachine::ShakeBattleTerrain(shake) = &t.machine {
                y = shake.bg3_y;
            }
        }
        y
    }

    /// The rotation each battler sprite's own matrix holds as the *tasks* last
    /// handed it to `SetSpriteRotScale` — `(enemy, player)`, like
    /// [`MoveAnim::mon_sprite_offsets`]; `None` on a side no `RotateMon*` task
    /// has written (or one whose sprite the task could not find).  The ROM unit
    /// is 1/65536 of a turn (the hardware only ever reads the high byte).
    /// This is the tasks' own write, one frame *ahead* of the screen; a probe
    /// comparing against the ROM's `gSprites`/`gOamMatrices` reads it, and the
    /// renderer reads [`MoveAnim::drawn_mon_rotation`] instead.
    pub fn mon_rotation(&self) -> (Option<i32>, Option<i32>) {
        (self.sprite_rot[1], self.sprite_rot[0])
    }

    /// The same rotation **as the screen shows it**: the write of the frame
    /// before, exactly like [`MoveAnim::drawn_mon_sprite_offsets`] and
    /// [`MoveAnim::mon_shake`] carry the `x2`/`y2` half.  `SetSpriteRotScale`
    /// leaves the matrix in the OAM's own matrix area, and the display samples
    /// through it a frame later — the port's `battle.rs` draws the battler
    /// picture with this value, so a scene that pins the tilt pins the lag
    /// with it too.
    pub fn drawn_mon_rotation(&self) -> (Option<i32>, Option<i32>) {
        (self.drawn_rotation[1], self.drawn_rotation[0])
    }

    /// Current ShakeMon offsets: (enemy_dx, enemy_dy, player_dx, player_dy)
    /// for the frames where a mirror polarity is active.
    /// The live BLDALPHA EVA coefficient while a `setalpha` blend is in force.
    pub fn alpha_blend(&self) -> Option<(u8, u8)> {
        self.blend_eva.map(|eva| (eva, self.blend_evb.unwrap_or(16 - eva)))
    }

    /// The effect background currently up (gBattleAnimBackgroundTable index),
    /// and the hardware fade's 0..16 progress — the field darkens to black by
    /// `out_done`, the new background takes over, and light returns by
    /// `in_done` (Task_FadeToBg).
    pub fn bg_state(&self) -> (Option<u8>, u32) {
        let level = match &self.bg_fade {
            None => 0,
            Some(f) if self.frame < f.out_done => {
                (self.frame.saturating_sub(f.out_done.saturating_sub(18))) * 16 / 18
            }
            Some(f) => {
                let back = self.frame.saturating_sub(f.out_done);
                let total = f.in_done.saturating_sub(f.out_done).max(1);
                16 - (back * 16 / total).min(16)
            }
        };
        (self.bg, level.min(16))
    }

    /// `invisible`/`visible` state per battler: (enemy, player).
    pub fn mon_hidden(&self) -> (bool, bool) {
        (self.battler_hidden(1), self.battler_hidden(0))
    }



    pub fn drawn_battler_rotation(&self, position: usize) -> Option<i32> {
        self.drawn_rotation.get(position).copied().flatten()
    }

    fn set_battler_hidden(&mut self,role:i32,hidden:bool) {
        let slot=self.battler_slot_of(role);self.hidden[slot]=hidden;
    }

    /// The animation's own palette fade while a script has one up (M875):
    /// the battle draw reads the mask and the two banks' coefficients off it
    /// (`ScriptFade::field_coeff` / `plates_coeff` / `battler_coeff`).  The
    /// fade stays up — and keeps the last coefficient the walk carried —
    /// until the script begins another one, exactly as `gPlttBufferFaded`
    /// does in the ROM.
    pub fn script_fade(&self) -> Option<ScriptFade> {
        self.palette_fade.map(|mut fade| {
            if let Some([attacker, target]) = self.double_participants.as_ref().map(|(a,t,_)| [*a,*t]) {
                fade.mask = unpack_selected_palettes(fade.selector, attacker as u8, target as u8);
                if fade.selector & F_PAL_ATK_PARTNER != 0 {
                    fade.mask |= 1 << (16 + (attacker ^ 2));
                }
                if fade.selector & F_PAL_DEF_PARTNER != 0 {
                    fade.mask |= 1 << (16 + (target ^ 2));
                }
            }
            fade
        })
    }

    /// Start one SE the way `PlaySE` / `PlaySE12WithPanning` do: on the player
    /// its cue belongs to (`assets/sfx/index.json`'s `player` — 1 and 2 are
    /// `gMPlayInfo_SE1`/`SE2`, the two `IsSEPlaying` watches; SE3 and the BGM
    /// player's ids are outside it, src/sound.c:612-619) and for the cue's own
    /// *sequence*, not its waveform: `track_frames` is what the m4a player
    /// spends walking the pattern and [`SE_CLEAR_FRAME`] the frame on which the
    /// cleared `MUSICPLAYER_STATUS_TRACK` reaches `Cmd_end`. A *looping* cue
    /// (the low-HP beep's kind) never runs out: only `stopsound` or the ROM's
    /// 90-frame halt ends it.
    fn play_se(&mut self, id: i32, frame: u32) {
        let Some(se) = firered_data::sfx::se_for(id as u16) else {
            // A cue the converter did not render (any of the move sounds it
            // skipped) has no length to hold the animation for and is silent
            // in the port either way.
            return;
        };
        let slot = match se.player {
            1 => 0,
            2 => 1,
            _ => return,
        };
        let len = if se.loops {
            u32::MAX
        } else {
            se.track_frames + SE_CLEAR_FRAME
        };
        self.se_until[slot] = frame.saturating_add(len);
    }

    /// `IsSEPlaying()`: either player still has a cue's sequence left.
    fn se_playing(&self) -> bool {
        self.se_until.iter().any(|&until| until > self.frame)
    }

    /// One `Cmd_end` / `Cmd_waitsound` call's decision (src/battle_anim.c:
    /// 466-494 and :1526-1553): `true` = wait another frame with the command
    /// re-run. `tasks_done` is the caller's own "the counts are zero" test —
    /// `end` watches the visual tasks *and* the sound ones, `waitsound` only
    /// the sound ones — and while they are not, the SE countdown is reset.
    /// Once they are, a playing SE holds the script for up to 90 calls; the
    /// 91st halts both players outright ("Wait 90 frames, then halt the sound
    /// effect") and the command falls through the same call.
    fn se_wait_step(&mut self, tasks_done: bool) -> bool {
        if !tasks_done {
            self.se_wait = 0;
            return true;
        }
        if self.se_playing() {
            self.se_wait += 1;
            if self.se_wait <= 90 {
                return true;
            }
            // m4aMPlayStop(&gMPlayInfo_SE1 / SE2).
            self.se_until = [0, 0];
        }
        self.se_wait = 0;
        false
    }

    /// Whether an `invisible`/`visible` argument (ANIM_ATTACKER/ANIM_TARGET)
    /// names the player's side.
    /// The shake tasks' displacement of the two battler sprites **as this
    /// frame draws it** — `(enemy_dx, enemy_dy, player_dx, player_dy)`, one
    /// frame behind the tasks' own writes (the ROM's OAM lag; M1017 pinned it
    /// frame for frame: the ROM's `x2 = 3` writes sit on the frame *before*
    /// the screenshot that carries the shift, so its own `battle_turn` window
    /// pairs the two sides 1:1).
    pub fn mon_shake(&self) -> (i32, i32, i32, i32) {
        (
            self.drawn_shakes[1][0],
            self.drawn_shakes[1][1],
            self.drawn_shakes[0][0],
            self.drawn_shakes[0][1],
        )
    }

    /// Per-position displacement for the doubles renderer, including the
    /// same one-frame OAM delay as the legacy single-battle accessors.


    /// The tasks' own offset this frame, before the OAM lag — what a probe
    /// compares against the ROM's `gSprites[].x2` dump (M1017's `monsprites`).
    pub fn live_mon_shake(&self) -> (i32, i32, i32, i32) {
        (
            self.shakes[1][0],
            self.shakes[1][1],
            self.shakes[0][0],
            self.shakes[0][1],
        )
    }

    /// Current mon displacement — the two battler anchors' own x2/y2, which
    /// TranslateSpriteLinearById (Lunge/Dip) and the screen-slide tasks
    /// write: (enemy_dx, enemy_dy, player_dx, player_dy).  `battlers[0]` is
    /// the player, `[1]` the enemy.
    pub fn mon_sprite_offsets(&self) -> (i32, i32, i32, i32) {
        (
            self.battlers[1].x2,
            self.battlers[1].y2,
            self.battlers[0].x2,
            self.battlers[0].y2,
        )
    }

    /// The same offsets **as the screen shows them**: the tasks write
    /// `gSprites[].x2` and the OAM buffer is built in the next VBlank, so a
    /// write lands a frame later — which is why the ROM's own frames show the
    /// battlers' half of Earthquake's shake one frame *behind* the terrain's
    /// (M881), the terrain's scroll being written straight into its register.
    /// The renderer reads this; the drivers read the live values above.
    pub fn drawn_mon_sprite_offsets(&self) -> (i32, i32, i32, i32) {
        self.drawn_offsets
    }

    /// `sprite->invisible` for the templates whose own callback flips it
    /// (`AnimStringWrap_Step`'s blink): the renderer skips those sprites, while
    /// the ROM keeps them in `gSprites` all the same — so the lifetime and the
    /// `waitforvisualfinish` count do not change.
    pub fn sprite_hidden(sp: &AnimSprite) -> bool {
        if let SpriteMachine::ThunderWave { ticks, .. } = sp.machine { return ticks / 3 % 2 != 0; }
        if let SpriteMachine::GreenStar {group,part,..}=&sp.machine {return group.lock().unwrap().parts[*part].hidden;}
        if let SpriteMachine::SafariProjectile(projectile) = &sp.machine {return projectile.invisible;}
        if let SpriteMachine::TrickBag(bag) = &sp.machine { return bag.invisible; }
        matches!(
            &sp.machine,
            SpriteMachine::ElectricOrb { hidden: true, .. }
                | SpriteMachine::FlashingSpark(FlashingSpark { hidden: true, .. })
                | SpriteMachine::SineWaveProjectile { hidden: true, .. }
                | SpriteMachine::StringWrap { hidden: true, .. }
                | SpriteMachine::YawnCloud { hidden: true, .. }
                | SpriteMachine::MiniStar { hidden: true, .. }
                | SpriteMachine::RedX { hidden: true, .. }
        )
    }

    /// The running script's label (the move's own, e.g. `Move_SCRATCH`).
    pub fn script_label(&self) -> &str {
        &self.entry_name
    }

    #[cfg(test)]
    pub(crate) fn debug_script_pc(&self) -> usize { self.pc }

    /// `BATTLER_COORD_Y_PIC_OFFSET` for a script side, with the party
    /// species' own picture offset (the anim callbacks' `respectMonPicOffsets`
    /// path).
    pub fn pic_offset_y_side(&self, side: i32) -> i32 {
        let slot=self.battler_slot_of(side);
        (self.battlers[slot].y + self.picture_y_delta(slot, true) + if slot & 1 == 0 {8} else {0}).min(MON_PIC_BOTTOM_CAP)
    }

    /// Native picture attributes come from the named battler, including
    /// self-targeted animations whose target is on the attacker's side.
    pub fn mon_pic_size_side(&self, side: i32) -> (i32, i32) {
        let slot=self.battler_slot_of(side);
        if slot & 1 != 0 && self.species_at(slot) == "CASTFORM" {
            return [(32,32),(48,48),(32,48),(64,48)][self.picture_form(slot) as usize];
        }
        let (c,_)=firered_data::battle_bg::mon_coords(self.species_at(slot));
        if slot & 1==0 {(c.back_w as i32,c.back_h as i32)} else {(c.front_w as i32,c.front_h as i32)}
    }

    fn projectile_target(&self, average: bool) -> (i32, i32) {
        if average { self.average_target_position(true) }
        else { (self.anchor(ANIM_TARGET).coord_x(), self.pic_offset_y_side(ANIM_TARGET)) }
    }

    /// SetAverageBattlerPositions uses both target-side positions in a double battle.
    fn average_target_position(&self, picture_offsets: bool) -> (i32, i32) {
        let coord = |role| {
            let anchor = self.anchor(role);
            (anchor.coord_x(), if picture_offsets { self.pic_offset_y_side(role) } else { anchor.coord_y() })
        };
        let target = coord(ANIM_TARGET);
        if self.double_participants.is_none() {
            return target;
        }
        let partner = coord(3); // ANIM_DEF_PARTNER
        ((target.0 + partner.0) / 2, (target.1 + partner.1) / 2)
    }

    /// The native id of the script attacker.
    fn attacker_slot(&self) -> usize {
        self.double_participants.as_ref().map_or(usize::from(!self.attacker_is_player), |p| p.0)
    }

    /// Configure real doubles positions before executing any commands. IDs
    /// follow the native order: player left, enemy left, player right, enemy right.
    pub fn configure_doubles(&mut self, attacker:usize,target:usize,species:[String;4])->Result<(),&'static str> {
        if self.frame != 0 || attacker >= 4 || target >= 4 {
            return Err("doubles participants must be valid and configured before playback");
        }
        self.bind_double_participants(attacker,target,species);
        Ok(())
    }

    fn species_at(&self,slot:usize)->&str {
        let species=match &self.double_participants {
            Some((_,_,species))=>species[slot].as_str(),
            None=>self.species[slot & 1].as_str(),
        };
        self.preview_icons.as_ref().map_or(species,|icons|icons.graphics_source(species))
    }

    /// The script-side anchor (ANIM_ATTACKER / ANIM_TARGET) of a battler.
    pub fn anchor(&self, side: i32) -> &BattlerAnchor {
        &self.battlers[self.battler_slot_of(side)]
    }

    /// Resolve attacker, target, and their partners into native positions.
    fn battler_slot_of(&self, side: i32) -> usize {
        let attacker = self.attacker_slot();
        let target = self.double_participants.as_ref().map_or(usize::from(!self.target_is_player), |p| p.1);
        role_slot(side, attacker, target)
    }

    fn picture_subpriority(&self, role:i32)->i32 {
        let id=self.battler_slot_of(role);
        if self.double_participants.is_some() {[30,40,20,50][id]}
        else if id&1==0 {PLAYER_PIC_SUBPRIORITY} else {FOE_PIC_SUBPRIORITY}
    }

    /// The first `_Step` call of a `SlideMon` sprite, run at creation.
    ///
    /// `CreateSpriteAndAnimate` calls the init callback and the sprite is then
    /// already in `gSprites` for that same frame's `AnimateSprites`
    /// (src/sprite.c:583-605 — the two `Callback` calls are in one frame, the
    /// battle's own order being the controller's script first and
    /// `BattleMainCB2` after it, src/main.c:227-237), so a `createsprite`'s
    /// first step *is* its creation frame.  The port's sprites step from the
    /// next tick instead (a task's `cmd_createsprite` runs after
    /// `tick_tasks`), so the inits whose first write the ROM's own dump shows
    /// on the creation frame run it here: LOW_KICK's mon carries `x2 = 5` on
    /// the frame its sprite is made, and DOUBLE_EDGE's five-call
    /// `...ToOriginalPos` already stands at 16 on its own (M1031 §1).
    fn slide_mon_spawn(&mut self, m: &mut SpriteMachine) {
        let SpriteMachine::SlideMon {
            side,
            left,
            dx,
            dy,
            acc_x,
            acc_y,
            base_x,
            base_y,
            ..
        } = m
        else {
            return;
        };
        if *left > 0 {
            *left -= 1;
            let (x, y) = slide_accumulate(acc_x, acc_y, *dx, *dy);
            let slot = self.battler_slot_of(*side);
            self.battlers[slot].x2 = x + *base_x;
            self.battlers[slot].y2 = y + *base_y;
        }
    }

    /// `GetAnimBattlerSpriteId(args[0])`: which slot the script names.
    fn anchor_side_of(&self, arg: i32) -> Option<i32> {
        match arg {
            ANIM_ATTACKER | ANIM_TARGET => Some(arg),
            2 | 3 if self.double_participants.is_some() => Some(arg),
            _ => None,
        }
    }

    /// The `ShakeMon` family's own lookup: which battler *sprite* the task
    /// writes, as `battlers`' index (0 the player's, 1 the enemy's) — or
    /// `None` for the ROM's `SPRITE_NONE` / invisible-battler paths, where the
    /// task destroys itself on the frame it was created and nothing moves.
    ///
    /// `AnimTask_ShakeMon`/`InPlace` go through `GetAnimBattlerSpriteId`
    /// alone, so in a single battle the partner ids (2 = the attacker's
    /// partner, 3 = the target's) find no sprite.  `AnimTask_ShakeMon2` has
    /// its own second branch for the ids 4..8: those name *positions*, and
    /// the right-hand ones (`PLAYER_RIGHT` for 5, `OPPONENT_RIGHT` for 7 and
    /// anything above 8) belong to battlers a single battle does not have
    /// (`IsBattlerSpriteVisible` is false, so the task aborts) — which is why
    /// GROWL's second `ShakeMon2` (side 3 then, 5 in a double battle) does
    /// nothing on the ROM's single battle.
    fn shake_slot(&self, kind: ShakeKind, anim_battler: i32) -> Option<usize> {
        match anim_battler {
            0 | 1 => Some(self.battler_slot_of(anim_battler)),
            2 | 3 if self.double_participants.is_some() => Some(self.battler_slot_of(anim_battler)),
            4 if matches!(kind, ShakeKind::Mon2) => Some(0),
            5 if matches!(kind, ShakeKind::Mon2) && self.double_participants.is_some() => Some(2),
            6 if matches!(kind, ShakeKind::Mon2) => Some(1),
            7 if matches!(kind, ShakeKind::Mon2) && self.double_participants.is_some() => Some(3),
            8 if matches!(kind, ShakeKind::Mon2) => Some(self.attacker_slot()),
            _ => None,
        }
    }

    pub fn sprites(&self) -> &[AnimSprite] {
        &self.sprites
    }

    pub(crate) fn draws_blended_sprites(&self) -> bool {
        if !self.drawn_traces.is_empty() { return true; }
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        self.alpha_blend().is_some() && self.sprites.iter().chain(&self.displayed_projectiles)
            .any(|sp| gfx.template(&sp.template).is_some_and(|g| g.blend))
    }

    /// The sprites of one [`AnimBand`], in the order the port has to *paint*
    /// them: the ROM's `gSpriteOrder` (front to back, `SortSprites`) walked the
    /// other way, so the largest rank comes first (M1040).
    ///
    /// Within a rank, lower objects cover higher ones. Equal OAM Y keeps
    /// the preceding frame's order (SortSprites, src/sprite.c).
    pub fn sprites_in_band(&self, band: AnimBand) -> Vec<&AnimSprite> {
        let mut out: Vec<&AnimSprite> = self
            .sprites
            .iter()
            .filter(|sp| !sp.uses_buffered_oam())
            // AnimHitSplatBasic initializes its affine sprite before the first
            // OAM upload. Its matrix and later callbacks already use display time.
            .chain(self.displayed_projectiles.iter())
            .filter(|sp| AnimBand::of(sp.rank()) == band)
            .collect();
        out.sort_by_cached_key(|sp| std::cmp::Reverse(self.sprite_oam_key(sp)));
        out
    }

    fn sprite_oam_key(&self, sp: &AnimSprite) -> (i32, std::cmp::Reverse<i32>, usize) {
        let side = sp.anchor_override.unwrap_or(sp.side);
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared().template(&sp.template);
        let half_height = gfx.map_or(0, |g| if g.double_size { g.h } else { g.h / 2 }) as i32;
        let y = self.pic_offset_y_side(side) + i32::from(sp.y) + Self::offset(sp).1 - half_height;
        let wrapped = i32::from(y as u8);
        let tall_affine = gfx.is_some_and(|g| g.double_size && g.h == 64 && g.w >= 32);
        let signed_y = if wrapped >= DISPLAY_HEIGHT || (tall_affine && wrapped > 128) {
            wrapped - 256
        } else { wrapped };
        (sp.rank(), std::cmp::Reverse(signed_y), sp.oam_order)
    }

    /// `gAnimVisualTaskCount`'s sprite half: whether any sprite on screen is
    /// one `Cmd_createsprite` made.  A sprite a *callback* made with
    /// `CreateSpriteAndAnimate` — `AnimWishStar_Step`'s mini twinkling stars —
    /// is in `gSprites` but never in the count, so `waitforvisualfinish` and
    /// `end` cannot see it.  The gates themselves read that half through
    /// [`MoveAnim::gate_view`] (M1035); only the tests ask this question
    /// directly now.
    #[cfg(test)]
    fn counted_sprite_alive(&self) -> bool {
        self.sprites.iter().any(|sp| sp.counted)
    }

    /// gAnimVisualTaskCount and gAnimSoundTaskCount after this frame's CB2.
    pub(crate) fn live_task_counts(&self) -> (usize, usize) {
        (self.visual_tasks.iter().filter(|t| t.counted).count() + self.sprites.iter().filter(|s| s.counted).count(),
         self.sound_tasks.len())
    }

    /// The counters the script's own gates (`waitforvisualfinish`, `end`,
    /// `waitsound`) read this frame: the live counts plus whatever the
    /// frame's sprite/task callbacks have just destroyed, which the script
    /// must not see yet (see [`MoveAnim::deferred_deaths`]).
    fn gate_view(&self) -> GateCounters {
        GateCounters {
            visual_tasks: self.visual_tasks.iter().filter(|t|t.counted).count() + self.deferred_deaths.visual_tasks,
            counted_sprites: self
                .sprites
                .iter()
                .filter(|s| s.counted)
                .count()
                + self.deferred_deaths.counted_sprites,
            sound_tasks: self.sound_tasks.len(),
            // `sMonAnimTaskIdArray` is released by `Task_ClearMonBg`, whose
            // own run counter the port models in `tick` (M1023 pinned the
            // release frame against the probe), so it is not deferred here.
            mon_bg: self.mon_bg_task,
        }
    }

    /// `sprite->x2` / `y2` as the sprite's own callback left them: several
    /// templates drift away from their anchor (`AnimRoarNoiseLine_Step`
    /// accumulates in data[6..7], the music notes and the flying sand keep
    /// their own x/y), and the renderer adds this to the anchor position.
    pub fn offset(sp: &AnimSprite) -> (i32, i32) {
        match &sp.machine {
            SpriteMachine::SpitUpOrb { delta, age, .. } =>
                (i32::from(delta.0) * i32::from(*age), i32::from(delta.1) * i32::from(*age)),
            SpriteMachine::SwallowOrb {y2,..} => (0, i32::from(*y2)),
            SpriteMachine::TrickBag(bag) => bag.offset(),
            SpriteMachine::CuttingSlice(slice) => slice.offset(),
            SpriteMachine::BatonPass(ball) => (0, i32::from(ball.y2)),
            SpriteMachine::SafariProjectile(projectile) => (i32::from(projectile.raw.x2), i32::from(projectile.raw.y2)),
            SpriteMachine::Conversion2 {sprite,..} => (i32::from(sprite.offset[0]), i32::from(sprite.offset[1])),
            SpriteMachine::PresentBag(bag) => (i32::from(bag.position.0)-i32::from(bag.origin.0), i32::from(bag.position.1)-i32::from(bag.origin.1)+i32::from(bag.y2)),
            SpriteMachine::PresentHeal {y2,..} => (0,i32::from(*y2)),
            SpriteMachine::GreenStar {group,part,..}=>(0,i32::from(group.lock().unwrap().parts[*part].y2)),
            SpriteMachine::NoiseLine { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::FlyingSand { x, x2, .. } => (*x + *x2, 0),
            SpriteMachine::Endure { dy, .. } => (0, *dy),
            SpriteMachine::SplatAffine { jitter, .. } => (jitter.0 as i32, jitter.1 as i32),
            SpriteMachine::PowderParticle { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::LinearFixedPoint { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::FallingAngerMark { falling, direction, y2, .. } => (
                i32::from(*direction) * (i32::from(*falling) * 160 >> 8), i32::from(*y2)),
            SpriteMachine::SleepLetterZ { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::WishStar { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::MiniStar { y2, .. } => (0, *y2),
            // The rock's `x2` is args[0], which the renderer already carries as
            // the sprite's own `x` (the placement above): only `y2` — the
            // parabola `AnimRockTomb_Step` writes — rides here.
            SpriteMachine::RockTomb { y2, .. } => (0, *y2),
            // The orb walks its own absolute x (the sprite's `x` is the
            // attacker's `X_2`, i.e. the anchor the renderer adds).
            SpriteMachine::VoltOrbSlide { x, start_x, .. } => (*x - *start_x, 0),
            // `UpdateYawnCloudPosition` writes `sprite->x`/`y` outright, on top
            // of the wave's own `y2`.
            SpriteMachine::YawnCloud { x, y, y2, start, .. } => {
                (*x - start.0 as i32, *y - start.1 as i32 + *y2)
            }
            SpriteMachine::FlashingSpark(spark) => spark.offset,
            SpriteMachine::LeafParticle(leaf) => leaf.offset(),
            SpriteMachine::Gust(gust) => gust.offset(),
            SpriteMachine::EruptionRock(rock) => rock.offset(),
            SpriteMachine::FallingRock(rock) => rock.offset(),
            SpriteMachine::LinearFlight(flight) | SpriteMachine::WebThread { flight, .. }
            | SpriteMachine::SineWaveProjectile { arc: ArcFlight { flight, .. }, .. }
            | SpriteMachine::ArcFlight(ArcFlight { flight, .. })
            | SpriteMachine::SkillSwapOrb(ArcFlight { flight, .. }) => {
                (flight.x2, flight.y2)
            }
            // The walk's own `y2` (0 here — its y delta is empty) plus the
            // sine the same call added on top of it (`sprite->y2 += …`).
            SpriteMachine::SlidingKick(kick) => (kick.flight.x2, kick.flight.y2 + kick.sine),
            SpriteMachine::CrossChop { flight, carry, .. } => (
                flight.x2 + carry.0 as i32,
                flight.y2 + carry.1 as i32,
            ),
            SpriteMachine::FistFootRandomPos { jitter, .. } => (jitter.0 as i32, jitter.1 as i32),
            _ => (0, 0),
        }
    }

    /// Native image callbacks can pause independently of sprite motion.
    /// Other templates retain the renderer's existing age-based walk.
    pub(crate) fn sprite_tile_layout(sp: &AnimSprite) -> Option<(i32, i32, i32)> {
        match sp.machine {
            SpriteMachine::FlashingSpark(ref spark) => Some((16, 16, spark.tile)),
            SpriteMachine::ElectricBoltSegment { tile, wide, .. } => Some((if wide { 16 } else { 8 }, 16, tile)),
            SpriteMachine::ThunderWave { right_half, .. } => Some((32, 16, if right_half { 8 } else { 0 })),
            SpriteMachine::Electricity { tile, .. } => Some((16, 16, tile)),
            SpriteMachine::EruptionRock(ref rock) => Some((16, 16, rock.tile)),
            SpriteMachine::FallingRock(ref rock) => Some((32, 32, rock.tile)),
            _ => None,
        }
    }

    pub(crate) fn sprite_image_age(sp: &AnimSprite) -> u32 {
        if let SpriteMachine::CuttingSlice(slice) = &sp.machine {
            return u32::from(slice.ticks);
        }
        sp.age + u32::from(matches!(sp.template.as_str(),
            "gScratchSpriteTemplate" | "gRazorLeafParticleSpriteTemplate" |
            "gRazorLeafCutterSpriteTemplate" | "gThunderboltOrbSpriteTemplate"))
    }

    pub(crate) fn sprite_image_frame(sp: &AnimSprite) -> Option<usize> {
        match &sp.machine {
            SpriteMachine::Conversion2 { image, .. } | SpriteMachine::LinearFixedPoint { image, .. }
            | SpriteMachine::PresentOnMon { image, .. } => Some(usize::from(image.state.command)),
            _ => None,
        }
    }

    /// The sprite's own OAM rotation for the templates whose init callback
    /// calls `TrySetSpriteRotScale` — the renderer samples their sheet through
    /// the hardware's affine matrix instead of blitting it square.  Only
    /// `AnimTranslateStinger` sets one of the ported templates (M857); the
    /// droplet's own wobble is an *affine anim* (its sheet entry's
    /// `gAffineAnims_Droplet`), not a fixed rotation.
    pub fn sprite_rot(sp: &AnimSprite) -> Option<u16> {
        match &sp.machine {
            SpriteMachine::LinearFlight(flight) => flight.rot,
            _ => None,
        }
    }

    /// The sprite's OAM matrix: its affine animation when the template has
    /// one (M866 — the droplet's wobble and the rest of the 115 emitted
    /// templates), otherwise the fixed rotation `TrySetSpriteRotScale` gave
    /// the needle. `None` draws the sheet square.
    pub fn sprite_matrix(sp: &AnimSprite) -> Option<(i32, i32, i32, i32)> {
        if let SpriteMachine::StaticSpark { rotation, .. } = sp.machine {
            let sin = firered_data::trig::sin_scaled(rotation, 256);
            let cos = firered_data::trig::cos_scaled(rotation, 256);
            return Some((cos, sin, -sin, cos));
        }
        if let Some(affine) = sp.affine.as_ref() {
            return Some(affine.matrix());
        }
        // The needle's fixed rotation is the same maths with both scales at
        // 1.0 and the angle taken from the flight.
        Self::sprite_rot(sp).map(|rot| {
            let table = firered_data::trig::sine_table();
            let index = (rot >> 8) as usize & 0xFF;
            let sin = table[index] as i32;
            let cos = table[(index + 64) & 0xFF] as i32;
            ((cos * 0x100) >> 8, (-sin * 0x100) >> 8, (sin * 0x100) >> 8, (cos * 0x100) >> 8)
        })
    }

    /// Advance exactly one display frame; returns false once `end` passed.
    /// Live animation callbacks consume the current battle/field Random.
    /// The standalone tick retains its fixed fixture stream.
    pub(crate) fn tick_shared(&mut self, rng: &mut firered_data::EncounterRng) -> bool {
        self.rng=rng.state();
        let before=self.rng_calls;
        let active=self.tick();
        for _ in before..self.rng_calls {rng.next(65536);}
        debug_assert_eq!(self.rng,rng.state(),"all animation Random paths must enter the shared audit");
        active
    }

    /// Actual Player/OpponentDoMoveAnimation state2 in CB1: advance the
    /// animation script only. LaunchBattleAnimation itself never invokes it.
    /// Call native_main_cb2_shared afterwards even when this returns false;
    /// script inactivity does not skip that cycle's sprite/task callbacks.
    pub(crate) fn native_main_callback_shared(&mut self,rng:&mut firered_data::EncounterRng)->bool {
        assert!(!self.native_frame_open,"native CB1 needs its preceding CB2 tail");
        if !self.active {return false;}
        self.native_frame_open = true;
        if !self.begin_display_frame() { return true; }
        // Unlike legacy tick, no current-CB2 deaths need to be hidden: CB1
        // genuinely precedes them, and must see the preceding CB2's deaths.
        self.deferred_deaths=GateCounters::default();
        self.shared_callback(rng,Self::tick_script_callback);
        self.active
    }

    /// The same native frame's AnimateSprites/visual-task tail. Newly created
    /// Main sprites get their first callback here, after their CB1 initializer.
    /// A stage1 Launch without a script callback still has this CB2 phase.
    pub(crate) fn native_main_cb2_shared(&mut self,rng:&mut firered_data::EncounterRng)->bool {
        if !self.native_frame_open {
            if !self.active {return false;}
            if !self.begin_display_frame() { return true; }
        } else if self.electric_oam_hold == Some(self.frame) || self.video_busy()
            || matches!(self.video_work, Some(VideoWork::FinishWaveLoad { frame }) if frame == self.frame) {
            self.native_frame_open = false;
            return true;
        }
        self.shared_callback(rng,Self::tick_visual_callbacks);
        self.tick_sound_tasks();
        self.native_frame_open=false;
        self.active
    }

    /// InitAndLaunchSpecialAnimation creates a priority10 callback task.
    /// AnimateSprites and the substitute swap's priority2 visual task run
    /// before that script task in CB2. Their deaths are visible immediately
    /// to this callback; the legacy Main-CB1 counter shadow must not apply.
    pub(crate) fn native_special_cb2_shared(&mut self,rng:&mut firered_data::EncounterRng)->bool {
        assert!(!self.native_frame_open,"a Main CB1 must finish its own CB2 tail");
        if !self.active {return false;}
        if !self.begin_display_frame() { return true; }
        self.shared_callback(rng,Self::tick_visual_callbacks);
        self.tick_sound_tasks();
        self.deferred_deaths=GateCounters::default();
        self.shared_callback(rng,Self::tick_script_callback);
        self.active
    }

    /// Rejoin the shared Random at each actual callback boundary, allowing
    /// another native owner to draw between CB1 and CB2 without rewinding it.
    fn shared_callback(&mut self,rng:&mut firered_data::EncounterRng,callback:fn(&mut Self)) {
        self.rng=rng.state();let before=self.rng_calls;
        callback(self);
        for _ in before..self.rng_calls {rng.next(65536);}
        debug_assert_eq!(self.rng,rng.state(),"native animation callback Random ownership");
    }

    pub fn tick(&mut self) -> bool {
        if !self.active {return false;}
        if !self.begin_display_frame() { return true; }
        // Preserve the established combined display-tick contract for all
        // existing callers. Only the explicit native API changes phase order.
        self.tick_visual_callbacks();
        if self.main_move_controller {
            let previous_serial = self.next_task_serial;
            let before_script: [[i32; 2]; 4] = std::array::from_fn(|id|
                [self.battlers[id].x2 + self.shakes[id][0], self.battlers[id].y2 + self.shakes[id][1]]);
            self.tick_script_callback();
            // All CB1 initializers see the pre-translation anchors. The
            // newborn Lunge sprites first move them together in AnimateSprites.
            let attacker = self.battler_slot_of(ANIM_ATTACKER);
            let target = self.battler_slot_of(ANIM_TARGET);
            let fading = self.palette_fade.as_ref().is_some_and(ScriptFade::active);
            let mut new_sprite_palette = false;
            for sprite in self.sprites.iter_mut().filter(|s| s.age == 0) {
                if let SpriteMachine::Lunge { left, vel, vertical, target_side, stored_callback, .. } = &mut sprite.machine {
                    if *left > 0 {
                        *left -= 1;
                        let mon = &mut self.battlers[role_slot(*target_side, attacker, target)];
                        if *vertical { mon.y2 += *vel; } else { mon.x2 += *vel; }
                    } else { *stored_callback = true; }
                } else if let SpriteMachine::ComplexBlend(blend) = &mut sprite.machine {
                    // The initializer already wrote colors[0] before the
                    // sprite's first callback. A running monbg must sample it.
                    new_sprite_palette = true;
                    if let (_, Some(write)) = blend.step(fading) {
                        write.apply(&mut self.bg_palette_blend, &mut self.mon_palette_blend,
                                    &self.raw_bg_base, &mut self.raw_bg_faded);
                    }
                }
            }
            // RunTasks clones the battler after newborn Lunge/Dip sprites
            // have moved it in AnimateSprites (ReturnStrongestHit).
            for task in self.visual_tasks.iter_mut().filter(|t| t.serial > previous_serial) {
                if let TaskMachine::MonTrace(trace) = &mut task.machine {
                    trace.step(&self.battlers, &self.shakes);
                }
            }
            self.finish_new_palette_callbacks(previous_serial, new_sprite_palette);
            for copy in self.mon_bg_copies.iter_mut().flatten().filter(|c| c.follow) {
                let id = copy.id;
                let offset = [self.battlers[id].x2 + self.shakes[id][0], self.battlers[id].y2 + self.shakes[id][1]];
                if copy.task_serial > previous_serial || offset != before_script[id] {
                    copy.offset = offset;
                }
            }
            self.tick_sound_tasks();
        } else {
            // General and Special scripts run as priority-ten tasks after
            // the priority-one sound tasks have already had their callback.
            self.tick_sound_tasks();
            self.tick_script_callback();
        }
        self.active
    }

    fn video_busy(&self) -> bool {
        self.video_work.is_some_and(|job| match job {
            VideoWork::LoadWindow { resume } | VideoWork::ClearWindow { resume } => self.frame < resume,
            VideoWork::FinishWaveLoad { .. } => false,
        })
    }

    fn begin_display_frame(&mut self) -> bool {
        self.frame += 1;
        self.pan_writes.clear();
        if let Some(VideoWork::ClearWindow { resume }) = self.video_work {
            // VBlank still publishes the palette and the cleared window.
            self.drawn_metal = self.metal;
            self.drawn_cure = self.cure;
            self.drawn_surf = self.surf;
            self.drawn_gray = self.gray;
            self.drawn_mon_palette_blend = self.mon_palette_blend;
            if self.frame >= resume { self.video_work = None; }
        }
        if self.video_busy() { return false; }
        if self.electric_oam_hold == Some(self.frame) {
            return false;
        }
        self.electric_oam_hold = None;
        if self.sprites.len() > 1 {
            let mut indices: Vec<_> = (0..self.sprites.len()).collect();
            indices.sort_by_cached_key(|&i| self.sprite_oam_key(&self.sprites[i]));
            for (order, slot) in indices.into_iter().enumerate() { self.sprites[slot].oam_order = order; }
        } else if let Some(sp) = self.sprites.first_mut() {
            sp.oam_order = 0;
        }
        // The visible OAM still holds the preceding callbacks' positions and
        // visibility. Palette changes have their own VBlank transfer.
        for sprite in &mut self.sprites { sprite.gust_palette_rotation = self.gust_palette_rotation; }
        self.displayed_projectiles.clear();
        self.displayed_projectiles.extend(self.sprites.iter().filter(|sp| sp.uses_buffered_oam())
            // RunTasks creates these after BuildOamBuffer. Their first uploaded
            // OAM comes from the following frame's AnimateSprites pass.
            .filter(|sp| !matches!(sp.machine, SpriteMachine::ElectricBoltSegment { ticks: 1, .. }))
            .filter(|sp| sp.age != 0 || !matches!(sp.machine, SpriteMachine::EruptionRock(_))).cloned());
        true
    }

    fn tick_visual_callbacks(&mut self) {
        std::mem::swap(&mut self.drawn_traces, &mut self.buffered_traces);
        self.buffered_traces.clear();
        for task in &mut self.visual_tasks {
            if let TaskMachine::MonTrace(trace) = &mut task.machine {
                trace.animate_children(&mut self.buffered_traces);
            }
        }
        // This raw CreateSprite is owned by AnimTask_ThrowBall, rather than
        // the counted createsprite command. Its callback precedes RunTasks.
        if let Some(ball) = self.trainer_ball.as_mut() { ball.animate_sprite(); }
        if let Some(state) = self.safari.as_mut() {state.animate_player();}
        // AnimateSprites decrements the cloned sprites before BuildOamBuffer
        // and RunTasks. Task-created copies first appear on the next frame.
        if let Some(view)=self.minimize.as_mut() {view.children();}
        self.drawn_minimize=self.minimize.clone();
        // Task_FadeToBg loads only after the out leg has completed. Palette
        // upload then reaches the next display frame while the field is black.
        let load=self.bg_fade.as_mut().and_then(|f| {
            if !f.loaded && self.frame>f.out_done {f.loaded=true;Some(f.target)}else{None}
        });
        if let Some(id)=load {self.load_background(id);}
        // The battlers' `x2`/`y2` *as the screen shows them*: the write lands
        // in the sprite's own state and the OAM buffer is built a frame later
        // (M881's Earthquake oracle pins both halves against the ROM).  The
        // shake tasks write the very same field on the ROM, so their offsets
        // ride the same one-frame lag (M1017: the ROM's own `gSprites[]` dump
        // shows `x2 = 3` on the frames the *next* screenshot carries it).
        let uploaded_x = std::mem::take(&mut self.queued_shake_oam_x);
        let uploaded_task_oam = std::mem::take(&mut self.queued_task_oam);
        self.uploaded_shake_bg3 = None;
        for task in &self.visual_tasks {
            if let TaskMachine::Shake(shake) = &task.machine {
                if let Some(id) = shake.slot.filter(|&id| matches!(shake.kind, ShakeKind::Mon)
                    && !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == id)) {
                    self.queued_task_oam[id] = Some(self.shakes[id]);
                }
            }
            if let TaskMachine::Elliptical(ellipse) = &task.machine {
                if let Some(id) = ellipse.slot {
                    self.queued_task_oam[id] = Some(self.shakes[id]);
                }
            }
            if let TaskMachine::HorizontalShake(shake) = &task.machine {
                match shake.kind {
                    HShakeKind::Terrain => self.uploaded_shake_bg3 = Some(shake.bg3_x),
                    HShakeKind::Battlers { all: true, .. } => {
                        for (slot, battler) in self.battlers.iter().enumerate() {
                            self.queued_shake_oam_x[slot] = Some(battler.x2);
                        }
                    }
                    HShakeKind::Battlers { side, .. } => {
                        let slot = self.battler_slot_of(side);
                        self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                    }
                }
            }
        }
        self.drawn_battler_offsets = std::array::from_fn(|i| [
            uploaded_x[i].unwrap_or(self.battlers[i].x2), self.battlers[i].y2,
        ]);
        self.drawn_shakes = std::array::from_fn(|i| uploaded_task_oam[i].unwrap_or(self.shakes[i]));
        // The rotation rides the very same channel: `SetSpriteRotScale` writes
        // the matrix behind the sprite's OAM entry and the frame that samples
        // through it is the next one, so what this frame draws is the value
        // the tasks left on the previous frame.
        self.drawn_rotation = self.sprite_rot;
        self.drawn_substitute_picture=self.substitute_picture;self.drawn_picture_alpha=self.picture_alpha;self.drawn_picture_matrix=self.picture_matrix;
        for (id, uploaded) in std::mem::take(&mut self.scaling_oam).into_iter().enumerate() {
            if let Some(oam) = uploaded {
                self.drawn_picture_matrix[id] = oam.matrix;
                self.drawn_battler_offsets[id] = oam.offset;
                self.drawn_shakes[id] = oam.shake;
            }
        }
        let [[px, py], [ex, ey], ..] = self.drawn_battler_offsets;
        self.drawn_offsets = (ex, ey, px, py);
        self.drawn_mon_palette_blend = self.mon_palette_blend;
        self.drawn_role_play = self.role_play.clone();
        self.drawn_stat_change=self.stat_change;
        self.drawn_metal = self.metal;
        self.drawn_cure = self.cure;
        self.drawn_surf = self.surf;
        self.drawn_gray = self.gray;
        self.drawn_form_change=self.form_change;
        self.drawn_bg_palette_blend = self.bg_palette_blend;
        *self.drawn_raw_bg=*self.raw_bg_faded;
        self.drawn_bg_scroll=self.bg_scroll;self.drawn_bg_small_screen=self.bg_small_screen;
        self.drawn_mon_bg_copies = self.mon_bg_copies.clone();
        self.drawn_mon_bg_hidden = self.mon_bg_hidden;


        // Cries the double-cry / echo tasks scheduled for a later frame.
        let frame = self.frame;
        let mut due = Vec::new();
        self.pending_cries.retain(|(at, cue)| {
            if *at <= frame {
                due.push(*cue);
                false
            } else {
                true
            }
        });
        self.cry_log.extend(due);

        // Task/sprite callbacks run before the script callback this frame;
        // the palette-fade singleton ticks once per frame.
        // The script's gates see the counters the frame's own callbacks have
        // not touched yet (see `deferred_deaths`): reset the tick's tally
        // before `tick_tasks` fills it in.
        self.deferred_deaths = GateCounters::default();
        self.tick_tasks();
        // `Task_ClearMonBg` (src/battle_anim.c:792-813): created by
        // `clearmonbg`, the first run only counts and the work — releasing the
        // side's `sMonAnimTaskIdArray[]` — comes later.
        if let Some(start) = self.clear_mon_bg {
            let age = self.frame - start;
            if age == CLEAR_MON_BG_RUNS {
                self.mon_bg_task = [false, false];
                self.mon_bg_copies = [None, None];
            } else if age > CLEAR_MON_BG_RUNS {
                self.clear_mon_bg = None;
            }
        }

    }

    fn tick_script_callback(&mut self) {
        if self.video_busy() { return; }
        if let Some(VideoWork::FinishWaveLoad { frame }) = self.video_work {
            // Retail SURF sets sAnimFramesToWait=24 on frame 3; it first
            // decrements on frame 5. Frame 4 only finishes the preceding CB2.
            if self.frame == frame + 1 { return; }
            if self.frame > frame + 1 { self.video_work = None; }
        }
        // InitBattleAnimBg clears 8 KiB of tiles and the 32x64 tilemap.
        // In the retail trace the preceding CB1 runs on the first clear-task
        // callback, then two VBlanks pass inside its second callback. Even a
        // delay that already reached zero cannot resume CB1 during the copy.
        if self.main_move_controller && self.clear_mon_bg.is_some_and(|start| (2..=CLEAR_MON_BG_RUNS).contains(&(self.frame - start))) {
            return;
        }
        match self.callback {
            Callback::WaitFrames => {
                // WaitAnimFrameCount: decrement-then-test; the decomp only
                // swaps the callback pointer here, so the stream resumes on
                // the *next* frame's Run call.
                if self.wait <= 0 {
                    self.callback = Callback::Run;
                    self.wait = 0;
                } else {
                    self.wait -= 1;
                }
            }
            Callback::Run => {
                // RunAnimScriptCommand: do-while on (wait == 0 && active) —
                // at least one command per Run call.
                let first_spawn = self.spawn_log.len();
                loop {
                    self.exec_one();
                    if self.wait != 0 || !self.active || self.video_busy() {
                        break;
                    }
                }
                // Both retail electric scripts cross VBlank during a batch of
                // these affine initializers. With seven or fewer, AgbMain
                // finishes in the same refresh (measured with the play clock).
                if self.spawn_log[first_spawn..].iter().filter(|spawn| matches!(spawn.name.as_str(),
                    "gSparkElectricityFlashingSpriteTemplate" | "gThunderboltOrbSpriteTemplate")).count() >= 8 {
                    self.electric_oam_hold = Some(self.frame + 1);
                }
            }
        }
    }

    fn tick_tasks(&mut self) {
        // BattleMainCB2: AnimateSprites, BuildOamBuffer, RunTextPrinters,
        // UpdatePaletteFade, then priority-ordered RunTasks.
        // Sprite callbacks: DestroyAnimSprite frees the visual-task count.
        // They run before the tasks (AnimateSprites before RunTasks) and both
        // may touch the fade singleton, the battler anchors and the sprite
        // list a task creates into — hence the ctx.
        let frame = self.frame;
        let attacker_slot = self.battler_slot_of(ANIM_ATTACKER);
        let target_slot = self.battler_slot_of(ANIM_TARGET);
        let mut fade = self.palette_fade.take();
        let mut hw_fade = self.hw_fade;
        let mut battlers = self.battlers;
        let mut shakes = self.shakes;
        let mut sprite_rot = self.sprite_rot;
        let mut spawned: Vec<AnimSprite> = Vec::new();
        let mut awaited = self.awaited;
        let mut rng = self.rng;
        let mut rng_calls=self.rng_calls;
        // InsertTask keeps lower numerical priority first and appends equal
        // priority in creation order, independent of reused native task ids.
        // BG copy tasks are normal priority-10 tasks, not a pre-task pass.
        let mut schedule:Vec<(u8,u64,bool,usize)>=self.visual_tasks.iter().enumerate()
            .map(|(index,t)|(t.priority,t.serial,false,index)).collect();
        for (index,copy) in self.mon_bg_copies.iter().enumerate() {
            if let Some(copy)=copy.as_ref().filter(|c|c.follow) {
                schedule.push((10,copy.task_serial,true,index));
            }
        }
        schedule.sort_by_key(|(priority,serial,_,_)|(*priority,*serial));
        {
            let mut ctx = AnimCtx {
                trainer_ball: &self.trainer_ball,
                safari: &mut self.safari,
                fade: &mut fade,
                hw_fade: &mut hw_fade,
                battlers: &mut battlers,
                shakes: &mut shakes,
                sprite_rot: &mut sprite_rot,
                substitute_picture: &mut self.substitute_picture,
                picture_alpha: &mut self.picture_alpha,
                picture_matrix: &mut self.picture_matrix,
                mon_palette_blend: &mut self.mon_palette_blend,
                role_play: &mut self.role_play, blend_eva: &mut self.blend_eva, blend_evb: &mut self.blend_evb,
                bg_palette_blend: &mut self.bg_palette_blend,
                mon_bg_copies: &mut self.mon_bg_copies,
                drawn_mon_palette_blend: &mut self.drawn_mon_palette_blend,
                drawn_bg_palette_blend: &mut self.drawn_bg_palette_blend,
                gust_palette_rotation: &mut self.gust_palette_rotation,
                raw_bg_base:&mut self.raw_bg_base,raw_bg_faded:&mut self.raw_bg_faded,drawn_raw_bg:&mut self.drawn_raw_bg,
                minimize:&mut self.minimize,
                stat_change:&mut self.stat_change,frame,sfx:&mut self.sfx_log,
                metal: &mut self.metal, cure: &mut self.cure, surf: &mut self.surf, gray: &mut self.gray, video_work: &mut self.video_work,
                form_change:&mut self.form_change,
                arg7:self.args[7],bg_scroll:&mut self.bg_scroll,bg_small_screen:&mut self.bg_small_screen,
                spawned: &mut spawned,
                awaited: &mut awaited,
                sprite_subpriority: 0,
                attacker_slot,
                target_slot,
                battler_count: if self.double_participants.is_some() {4} else {2},
                rng: &mut rng,
                rng_calls: &mut rng_calls,
            };
            let mut dead_sprites = 0usize;
            self.sprites.retain_mut(|s| {
                // The callback runs first and sees the affine runner's flag as
                // of the previous frame (`AnimateSprites` calls them in that
                // order, src/sprite.c:304-318).
                let affine_ended = s.affine.as_ref().is_some_and(|a| a.ended);
                ctx.sprite_subpriority = s.subpriority;
                let alive = s.machine.step(&mut ctx, affine_ended);
                ctx.flush_initial_fade();
                if alive {
                    if let SpriteMachine::TrickBag(bag) = &s.machine {
                        s.subpriority = bag.subpriority();
                    }
                    // `AnimateSprites` runs the sprite's callback and then
                    // `AnimateSprite` — the frame walk *and* the affine
                    // runner — in the same frame (src/sprite.c:304-318,
                    // 897-903).
                    if let Some(affine) = s.affine.as_mut() {
                        let squash_bag = match &s.machine {
                            SpriteMachine::PresentBag(bag) => bag.restart_affine,
                            SpriteMachine::TrickBag(bag) => bag.start_squash,
                            _ => false,
                        };
                        if squash_bag {
                                let ops = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                                    .template(&s.template).and_then(|t|t.affine.as_ref())
                                    .and_then(|a|a.variants.get(1)).expect("native bag second affine table").clone();
                                affine.start(ops,1);
                        }
                        if let SpriteMachine::ConstrictBinding {released,restart,..}=&s.machine {
                            if *restart {affine.start(affine.ops.clone(),affine.anim_num);}
                            affine.paused=!*released;
                        }
                        affine.tick();
                    }
                    s.age += 1;
                } else if s.counted {
                    // `DestroyAnimSprite` takes it out of
                    // `gAnimVisualTaskCount` — a death the script's own gates
                    // do not see until the next frame (`gates`).
                    dead_sprites += 1;
                }
                alive
            });
            self.deferred_deaths.counted_sprites += dead_sprites;
            for task in &self.visual_tasks {
                if let TaskMachine::BattlerAffine(scaling) = &task.machine {
                    let id = scaling.slot;
                    self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                        &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]));
                }
            }
            ctx.update_fade();

            // Visual tasks: a shake task that is still alive this frame is
            // logged with the offset it left on its sprite.
            let mut shake_events: Vec<FxEvent> = Vec::new();
            let mut dead_tasks = 0usize;
            let mut live=vec![true;self.visual_tasks.len()];
            for (_,_,background,index) in schedule {
                if background {
                    if let Some(copy)=ctx.mon_bg_copies[index].as_mut() {
                        let id = copy.id;
                        copy.offset = [ctx.battlers[id].x2 + ctx.shakes[id][0], ctx.battlers[id].y2 + ctx.shakes[id][1]];
                        copy.follow_palette(ctx.mon_palette_blend, ctx.bg_palette_blend);
                    }
                    continue;
                }
                let t=&mut self.visual_tasks[index];
                let alive = t.machine.step(&mut ctx);
                ctx.flush_initial_fade();
                if alive {
                    if let TaskMachine::Shake(shake) = &t.machine {
                        if let Some(slot) = shake.slot {
                            shake_events.push(FxEvent {
                                frame,
                                kind: FxKind::ShakeMon {
                                    side: slot as u8,
                                    amp_x: ctx.shakes[slot][0] as i16,
                                    amp_y: ctx.shakes[slot][1] as i16,
                                    on: true,
                                },
                            });
                        }
                    }
                } else {
                    // The priority-10 General script sees this priority-5
                    // task's death in the same RunTasks traversal.
                    if t.counted && !matches!(t.machine,TaskMachine::StatsChange {..}) {dead_tasks += 1;}
                }
                live[index]=alive;
            }
            let mut index=0;
            self.visual_tasks.retain(|_| {let keep=live[index];index+=1;keep});
            self.deferred_deaths.visual_tasks += dead_tasks;
            self.fx_log.extend(shake_events);
        }
        self.palette_fade = fade;
        self.hw_fade = hw_fade;
        self.shakes = shakes;
        self.sprite_rot = sprite_rot;
        self.battlers = battlers;
        self.awaited = awaited;
        self.rng = rng;
        self.rng_calls=rng_calls;
        // Sprites a task created this frame first step next frame.
        self.sprites.append(&mut spawned);

    }

    /// Priority-one tasks run in CB2. A Main script in CB1 creates its
    /// sound tasks before this pass, a priority-ten Special script after it.
    pub(crate) fn queue_sound_requests(&mut self, start: usize, out: &mut Vec<crate::sfx::SfxRequest>) {
        let mut next = start;
        for (index, pan) in self.pan_writes.drain(..) {
            for cue in &self.sfx_log[next..index] { out.push(cue.request()); }
            out.push(crate::sfx::SfxRequest::se_pan(pan));
            next = index;
        }
        for cue in &self.sfx_log[next..] { out.push(cue.request()); }
    }

    fn tick_sound_tasks(&mut self) {
        if self.video_busy() { return; }
        let frame = self.frame;
        let mut due = Vec::new();
        // The sound callbacks all have priority one. Equal-priority tasks
        // run in creation order, including a pan write between two SE starts.
        self.sound_tasks.retain_mut(|task| {
            let task = match task {
                SoundTask::Play(task) => task,
                SoundTask::Pan(slide) => {
                    if frame <= self.sound_paused_through { return true; }
                    let (alive, write) = slide.step();
                    if let Some(pan) = write {
                        self.pan_writes.push((self.sfx_log.len() + due.len(), pan));
                    }
                    return alive;
                }
            };
            if task.done() {
                return false;
            }
            if task.ticks_to_play > 0 {
                task.ticks_to_play -= 1;
            } else {
                due.push(SfxEvent { frame, song: task.song, pan: task.pan });
                task.remaining -= 1;
                task.ticks_to_play = task.wait;
            }
            !task.done()
        });
        for cue in &due {
            self.play_se(cue.song, frame);
        }
        self.sfx_log.extend(due);
    }

    // ----- command execution (one command per call) -----

    fn exec_one(&mut self) {
        if self.pc >= self.entry.len() {
            // The decomp's script memory is linear: labels fall through
            // into the next one when they run off their end.
            let next = self.owned_db.as_deref().unwrap_or(self.db).next_label(&self.entry_name).map(str::to_string);
            match next {
                Some(n) => {
                    self.entry = self.label_stream(&n).expect("next label exists");
                    self.entry_name = n;
                    self.pc = 0;
                }
                None => self.active = false,
            }
            return;
        }
        let cmd = self.entry[self.pc].clone();
        match cmd.op() {
            "loadspritegfx" => {
                self.cur_tag = cmd.arg(0);
                self.pc += 1;
                self.wait = 1; // the upload frame
                self.callback = Callback::WaitFrames;
            }
            "unloadspritegfx" => self.pc += 1,
            "createsprite" => {self.cmd_createsprite(&cmd);self.flush_command_fade();}
            "createvisualtask" => {self.cmd_createvisualtask(&cmd);self.flush_command_fade();}
            "delay" => {
                let n = cmd.arg(0);
                self.wait = if n == 0 { -1 } else { n };
                self.callback = Callback::WaitFrames;
                self.pc += 1;
            }
            "waitforvisualfinish" => {
                // Cmd_waitforvisualfinish (src/battle_anim.c:436-447) re-reads
                // `gAnimVisualTaskCount` every frame it is blocked (it leaves
                // `sAnimFramesToWait = 1` and the callback stays
                // `RunAnimScriptCommand`), but the count it reads is the one
                // the *previous* frame left (M1035's frame table).
                let counts = self.gate_view();
                if counts.visual_tasks == 0 && counts.counted_sprites == 0 {
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "waitbgfadeout" => {
                let done = match &self.bg_fade {
                    Some(b) => self.frame >= b.out_done,
                    None => true, // no fade running (post-completion edge)
                };
                if done {
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "waitbgfadein" => {
                let done = match &self.bg_fade {
                    Some(b) => self.frame >= b.in_done,
                    None => true,
                };
                if done {
                    if self.bg_fade.is_some() {
                        self.bg_fade = None;
                    }
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "nop" | "nop2" => self.pc += 1,
            "end" => {
                // Cmd_end (src/battle_anim.c:466-513): the visual tasks, the
                // sound ones and the `monbg` copies' own live tasks first,
                // then whatever SE is still playing.
                let counts = self.gate_view();
                let tasks_done = counts.visual_tasks == 0
                    && counts.counted_sprites == 0
                    && counts.sound_tasks == 0
                    && !counts.mon_bg[0]
                    && !counts.mon_bg[1];
                if self.se_wait_step(tasks_done) {
                    self.wait = 1;
                } else {
                    self.active = false;
                }
            }
            "playse" => {
                self.play_se(cmd.arg(0), self.frame);
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: 0,
                });
                self.pc += 1;
            }
            "playsewithpan" => {
                self.play_se(cmd.arg(0), self.frame);
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                });
                self.pc += 1;
            }
            "loopsewithpan" => {
                // The command calls Task_LoopAndPlaySE immediately. CB2's
                // RunTasks then counts the first tick toward the next play.
                let song = cmd.arg(0);
                let pan = self.adjust_pan(cmd.arg(1));
                self.play_se(song, self.frame);
                self.sfx_log.push(SfxEvent { frame: self.frame, song, pan });
                let remaining = u32::from((cmd.arg(3) as u8).wrapping_sub(1));
                if remaining != 0 {
                    let wait = cmd.arg(2) as u8;
                    self.sound_tasks.push(SoundTask::Play(TimedSound {
                        ticks_to_play: wait, wait, remaining, song, pan,
                    }));
                }
                self.pc += 1;
            }
            "waitplaysewithpan" => {
                // Task_WaitAndPlaySE also receives the creation frame's
                // RunTasks callback when the Main script runs in CB1.
                self.sound_tasks.push(SoundTask::Play(TimedSound {
                    ticks_to_play: cmd.arg(2) as u8,
                    wait: 0,
                    remaining: 1,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                }));
                self.pc += 1;
            }
            "panse" | "panse_adjustnone" | "panse_adjustall" => {
                let operand = |i| i16::from(cmd.arg(i) as i8);
                let flip = |value: i16| if self.attacker_is_player { value }
                    else { i16::from((value as i8).wrapping_neg()) };
                let (initial, target, increment) = match cmd.op() {
                    "panse_adjustnone" => (operand(1), operand(2), operand(3)),
                    "panse_adjustall" => (flip(operand(1)), flip(operand(2)), flip(operand(3))),
                    _ => {
                        let a = self.adjust_pan(i32::from(operand(1))) as i16;
                        let b = self.adjust_pan(i32::from(operand(2))) as i16;
                        (a, b, i16::from(((b - a).signum() * operand(3).abs()) as i8))
                    }
                };
                self.play_se(cmd.arg(0), self.frame);
                self.sfx_log.push(SfxEvent { frame: self.frame, song: cmd.arg(0), pan: i32::from(initial) });
                self.pan_writes.push((self.sfx_log.len(), initial as i8));
                self.sound_tasks.push(SoundTask::Pan(sound_pan::Slide::new(
                    initial, target, increment, cmd.arg(4) as u8,
                )));
                self.pc += 1;
            }
            "stopsound" => {
                // Cmd_stopsound (src/battle_anim.c:1720-1725): both SE players
                // are stopped outright, so an animation that asks for it can
                // end without draining the cue (the low-HP beep's kind).
                self.se_until = [0, 0];
                self.pc += 1;
            }
            "setpan" => {
                self.pan_writes.push((self.sfx_log.len(), self.adjust_pan(cmd.arg(0)) as i8));
                self.pc += 1;
            }
            "setbldcnt"
            | "splitbgprio"
            | "splitbgprio_all"
            | "splitbgprio_foes"
            | "teamattack_moveback"
            | "teamattack_movefwd" => {
                self.pc += 1;
            }
            "setarg" => {
                let id = cmd.arg(0) as usize;
                if id < self.args.len() {
                    self.args[id] = cmd.arg(1);
                }
                self.pc += 1;
            }
            "jumpargeq" => {
                let id = cmd.arg(0) as usize;
                if self.args.get(id).copied().unwrap_or(0) == cmd.arg(1) {
                    self.jump(cmd.args()[2].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpreteq" => {
                if self.args[ARG_RET_ID] == cmd.arg(0) {
                    self.jump(cmd.args()[1].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumprettrue" => {
                if self.args[ARG_RET_ID] != 0 {
                    self.jump(cmd.args()[0].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpretfalse" => {
                if self.args[ARG_RET_ID] == 0 {
                    self.jump(cmd.args()[0].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "choosetwoturnanim" => {
                let target = if self.turn & 1 != 0 {
                    cmd.args()[1].sym().unwrap_or("")
                } else {
                    cmd.args()[0].sym().unwrap_or("")
                };
                self.jump(target);
            }
            "jumpifmoveturn" => {
                if cmd.arg(0) as u32 == self.turn {
                    self.jump(cmd.args()[1].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpifcontest" => self.pc += 1, // not a contest
            "goto" => self.jump(cmd.args()[0].sym().unwrap_or("")),
            "call" => {
                let target = cmd.args()[0].sym().unwrap_or("").to_string();
                self.stack.push((self.entry_name.clone(), self.pc + 1));
                self.jump(&target);
            }
            "return" => {
                if let Some((name, pc)) = self.stack.pop() {
                    match self.label_stream(&name) {
                        Some(stream) => {
                            self.entry = stream;
                            self.entry_name = name;
                            self.pc = pc;
                        }
                        None => self.active = false,
                    }
                } else {
                    self.active = false;
                }
            }
            "monbg" => {
                // Cmd_monbg (src/battle_anim.c:530-616): the target's copy
                // becomes a live task (`sMonAnimTaskIdArray[0]`). The second
                // task (`[1]`) needs the target's *partner*, which a single
                // battle has not got (`IsBattlerSpriteVisible` is false), so
                // only the first slot is ever set here.
                self.fx(FxKind::MonBg(cmd.arg(0)));
                self.install_mon_bg(cmd.arg(0),true);
                self.pc += 1;
            }
            "monbg_static" => {
                // Cmd_monbg_static (:816): the very same BG copy, but it
                // creates no task, so `Cmd_end` has nothing to wait for.
                self.fx(FxKind::MonBg(cmd.arg(0)));
                self.install_mon_bg(cmd.arg(0),false);
                self.pc += 1;
            }
            "clearmonbg" => {
                self.fx(FxKind::ClearMonBg(cmd.arg(0)));
                self.mon_bg_hidden=[false;4];
                self.clear_mon_bg = self.mon_bg_task.contains(&true).then_some(self.frame);
                self.pc += 1;
            }
            "clearmonbg_static" => {
                self.fx(FxKind::ClearMonBg(cmd.arg(0)));
                self.mon_bg_hidden=[false;4]; self.mon_bg_copies=[None,None];
                self.pc += 1;
            }
            "setalpha" => {
                let evb = cmd.arg(1);
                self.blend_eva = Some((cmd.arg(0) & 0xFF) as u8);
                self.blend_evb = Some((evb & 0xFF) as u8);
                self.fx(FxKind::SetAlpha(
                    (((evb & 0xFF) << 8) | (cmd.arg(0) & 0xFF)) as u32,
                ));
                self.pc += 1;
            }
            "blendoff" => {
                self.blend_eva = None;
                self.blend_evb = None;
                self.fx(FxKind::BlendOff);
                self.pc += 1;
            }
            "fadetobg" | "fadetobgfromset" | "restorebg" => {
                if cmd.op() == "restorebg" {
                    self.fx(FxKind::RestoreBg);
                } else {
                    // fadetobgfromset carries three ids and picks by the
                    // target's side: bg2 when the target is the player, bg1
                    // otherwise (src/battle_anim.c Cmd_fadetobgfromset; the
                    // third id is for the contest variant).
                    let id = if cmd.op() == "fadetobgfromset" {
                        if self.target_is_player {
                            cmd.arg(1)
                        } else {
                            cmd.arg(0)
                        }
                    } else {
                        cmd.arg(0)
                    };
                    self.fx(FxKind::FadeToBg(id));
                }
                // Task_FadeToBg: 16-unit hardware fade out, the bg swap,
                // 16-unit fade back (1 unit per frame + finishing/state
                // frames; single battles take the opponent-side bg for
                // fadetobgfromset).
                let t = self.frame;
                let target=if cmd.op()=="restorebg" {None}
                    else if cmd.op()=="fadetobgfromset" {Some(if self.target_is_player {cmd.arg(1)}else{cmd.arg(0)} as u8)}
                    else {Some(cmd.arg(0) as u8)};
                self.bg_fade = Some(BgFade {
                    out_done: t + 18,
                    in_done: t + 36,
                    target, loaded:false,
                });
                self.pc += 1;
            }
            "changebg" => {
                // `changebg` swaps the background outright (no fade), while
                // `fadetobg` runs Task_FadeToBg around its swap.
                self.load_background(Some(cmd.arg(0) as u8));
                self.fx(FxKind::FadeToBg(cmd.arg(0)));
                self.pc += 1;
            }
            "invisible" => {
                self.hidden[self.battler_slot_of(cmd.arg(0))] = true;
                self.fx(FxKind::Invisible(cmd.arg(0)));
                self.pc += 1;
            }
            "visible" => {
                self.hidden[self.battler_slot_of(cmd.arg(0))] = false;
                self.fx(FxKind::Visible(cmd.arg(0)));
                self.pc += 1;
            }
            "createsoundtask" => {
                // Modelled as a 1-frame task emitting nothing (no audio).
                self.sound_tasks.push(SoundTask::Play(TimedSound {
                    ticks_to_play: 0,
                    wait: 0,
                    remaining: 0,
                    song: 0,
                    pan: 0,
                }));
                self.pc += 1;
            }
            "waitsound" => {
                // Cmd_waitsound (src/battle_anim.c:1526-1553): the *sound* task
                // count first, then the same SE drain `end` does.  The count is
                // the previous frame's (see `gates`).
                if self.se_wait_step(self.gate_view().sound_tasks == 0) {
                    self.wait = 1;
                } else {
                    self.pc += 1;
                }
            }
            other => {
                // Unknown mnemonic: skip (the generator whitelists all ops,
                // so this is dead code kept as a guard).
                let _ = other;
                self.pc += 1;
            }
        }
    }

    fn fx(&mut self, kind: FxKind) {
        self.fx_log.push(FxEvent {
            frame: self.frame,
            kind,
        });
    }

    /// Queue a visual task and note it in the spawn log (M571's audit reads
    /// the log to rank the templates still running on guessed lifetimes).
    fn push_task(
        &mut self,
        name: &str,
        task: (TaskMachine, u32),
        default_lifetime: bool,
    ) {
        self.spawn_log.push(SpawnRecord {
            kind: "task",
            name: name.to_string(),
            default_lifetime,
        });
        self.next_task_serial+=1;
        self.visual_tasks.push(LiveTask {
            counted:true,
            priority:self.current_task_priority, serial:self.next_task_serial,
            machine: task.0,
            lifetime: task.1,
            name: name.to_string(),
            default_lifetime,
        });
    }

    /// The fallback lifetime for a template/task without a ported callback:
    /// the declared default (by kind for sprites), or 0 while the audit asks
    /// what the animation would cost without the guess
    /// (`zero_all_defaults` / `zeroed`).
    fn fallback_lifetime(&self, name: &str, is_sprite: bool) -> u32 {
        if self.zero_all_defaults || self.zeroed.iter().any(|z| z == name) {
            0
        } else if is_sprite {
            sprite_lifetime(name)
        } else {
            DEFAULT_SPRITE_LIFETIME
        }
    }

    fn jump(&mut self, label: &str) {
        if let Some(stream) = self.label_stream(label) {
            self.entry = stream;
            self.entry_name = label.to_string();
            self.pc = 0;
        } else {
            self.active = false;
        }
    }

    fn cmd_createsprite(&mut self, cmd: &AnimCmd) {
        let template = cmd.args()[0].sym().unwrap_or("").to_string();
        // Stream layout (asm/macros/battle_anim_script.inc):
        // [op, template, anim_battler, subpriority_offset, a0, a1, ...] —
        // the ROM flags byte merges anim_battler|subpriority, so the side
        // is operand 1 (0 = attacker, 1 = target) and gBattleAnimArgs
        // start at operand 3.
        let side = if cmd.arg(1) != 0 {
            ANIM_TARGET
        } else {
            ANIM_ATTACKER
        };
        // The rank this sprite takes in the OAM order (M1040): the flags byte
        // the macro builds is `ANIMSPRITE_IS_TARGET | (offset & 0x7F)`, and
        // `Cmd_createsprite` reads the base picture off *that* bit — not off
        // the operand's own bit 6, which is the delta's sign (battle_anim.c:
        // 372-393).
        let attacker_pic=self.picture_subpriority(ANIM_ATTACKER);
        let target_pic=self.picture_subpriority(ANIM_TARGET);
        let subpriority = createsprite_subpriority(
            cmd.arg(2),
            side == ANIM_TARGET,
            attacker_pic,
            target_pic,
        );
        let argv: Vec<i32> = cmd.args()[3..].iter().map(|o| o.num()).collect();
        let kind = sprite_kind(&template);
        // AnimHitSplatBasic & friends: args[2] selects the anchor (0 =
        // attacker, else target); args[3] picks the affine variant.  Two
        // templates ignore the script side outright: AnimTranslateStinger
        // places its needle on the *attacker* although Poison Sting's script
        // names ANIM_TARGET for the subpriority (battle_anim_bug.c:369), and
        // AnimWaterGunDroplet sits on the *target* although Water Gun's
        // createsprite flags the attacker (battle_anim_water.c:771).
        let anchor_override = match template.as_str() {
            "gSafariBaitSpriteTemplate" | "gSafariRockTemplate" | "gBatonPassPokeballSpriteTemplate" => Some(ANIM_ATTACKER),
            "gAngerMarkSpriteTemplate" => Some(if argv.first() == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}),
            "gThunderboltOrbSpriteTemplate" | "gCuttingSliceSpriteTemplate" => Some(ANIM_TARGET),
            "gSparkElectricitySpriteTemplate" => {
                let partner_visible = self.visible_anim_battler(self.battler_slot_of(2));
                Some(match argv.get(4).copied().unwrap_or(ANIM_ATTACKER) {
                    2 if partner_visible => 2,
                    3 if partner_visible => 3,
                    0 | 2 => ANIM_ATTACKER,
                    _ => ANIM_TARGET,
                })
            }
            "gSparkElectricityFlashingSpriteTemplate" => Some(if argv.get(7).copied().unwrap_or(0) & 0x8000 != 0 {
                ANIM_TARGET
            } else {
                ANIM_ATTACKER
            }),
            "gLinearStingerSpriteTemplate" | "gWebThreadSpriteTemplate" |
            "gSwiftStarSpriteTemplate" | "gRazorLeafCutterSpriteTemplate" |
            "gRazorLeafParticleSpriteTemplate" => Some(ANIM_ATTACKER),
            "gWaterGunDropletSpriteTemplate" | "gElectricitySpriteTemplate" | "gEllipticalGustSpriteTemplate" => Some(ANIM_TARGET),
            "gGustToTargetSpriteTemplate" => Some(ANIM_ATTACKER),
            // `AnimRedX` moves its sprite onto args[0]'s battler when that is
            // 0 and leaves it on the createsprite placement — the animation
            // *target* — otherwise (battle_anim_psychic.c:790-793).  Both
            // placements are `X_2`/`Y_PIC_OFFSET`, so the choice is the anchor
            // alone: IMPRISON's `…, ANIM_ATTACKER, 5, ANIM_ATTACKER, 40`
            // stamps the X on the user, ROCK_TOMB's `…, ANIM_TARGET, 5,
            // ANIM_TARGET, 50` leaves it over the target (M1051).
            "gRedXSpriteTemplate" => Some(if argv.first() == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            // AnimEndureEnergy places its sprite on args[0]'s battler
            // (battle_anim_effects_1.c:4812-4826).
            "gEndureEnergySpriteTemplate" => Some(if argv.first() == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            // AnimTravelDiagonally's own init calls park the hand/foot on
            // args[5]'s battler (battle_anim_mons.c:1493-1505).  KARATE CHOP's
            // template is the same callback behind a second name
            // (battle_anim_fight.c:88-97 and :100-109 both end in
            // `AnimSlideHandOrFootToTarget`).
            "gJumpKickSpriteTemplate" | "gKarateChopSpriteTemplate" => {
                Some(if argv.get(5) == Some(&0) {
                    ANIM_ATTACKER
                } else {
                    ANIM_TARGET
                })
            }
            // These two name their battler in args[0] — AnimHitSplatRandom's
            // `args[0] == ANIM_ATTACKER` and AnimHitSplatOnMonEdge's
            // `GetAnimBattlerSpriteId(args[0])` (battle_anim_normal.c:944-969) —
            // so they cannot take the hit splat family's args[2] rule below.
            // `AnimFistOrFootRandomPos` is the same shape: DOUBLE KICK's
            // createsprite names the attacker while args[0] = 1 parks the
            // fist on the target (battle_anim_fight.c:461-464).
            "gRandomPosHitSplatSpriteTemplate" | "gMonEdgeHitSplatSpriteTemplate"
            | "gFistFootRandomPosSpriteTemplate" => {
                Some(if argv.first() == Some(&0) {
                    ANIM_ATTACKER
                } else {
                    ANIM_TARGET
                })
            }
            // `AnimCrossChopHand` places the hand on the *target* whatever side
            // the script's createsprite named (`InitSpritePosToAnimTarget`,
            // battle_anim_fight.c:514).
            "gCrossChopHandSpriteTemplate" | "gConstrictBindingSpriteTemplate"
            | "gPresentHealParticleSpriteTemplate" | "gConversion2SpriteTemplate" => Some(ANIM_TARGET),
            "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate"
            | "gHealingBlueStarSpriteTemplate" | "gExplosionSpriteTemplate" => Some(if argv.get(2) == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}),
            // `AnimSlidingKick` does the same (`InitSpritePosToAnimTarget`,
            // :550) — ROLLING KICK's createsprite names the attacker for the
            // subpriority, but the foot still lands on the target.
            "gSlidingKickSpriteTemplate" => Some(ANIM_TARGET),
            // `AnimGrantingStars` only overrides the createsprite placement when
            // args[2] is 0, and then it is the attacker's own coords
            // (battle_anim_effects_1.c:4159-4161).
            "gGrantingStarsSpriteTemplate" => Some(if argv.get(2) == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            // The two callbacks below always place their sprite on the
            // *attacker* whatever side the script named: `AnimVoltTackleOrbSlide`
            // (`GetBattlerSpriteCoord(gBattleAnimAttacker, …)`) and
            // `AnimSludgeProjectile` (`InitSpritePosToAnimAttacker`).
            "gVoltTackleOrbSlideSpriteTemplate" | "gSludgeProjectileSpriteTemplate" | "gGreenStarSpriteTemplate"
            | "gPresentSpriteTemplate" | "gWeakFrustrationAngerMarkSpriteTemplate" => {
                Some(ANIM_ATTACKER)
            }
            _ => match kind {
                // AnimSpriteOnMonPos (the hit splats, gScratchSpriteTemplate …)
                // picks its mon from args[2]: 0 = the attacker, anything else the
                // target (battle_anim_mons.c:1409-1430).
                SpriteKind::HitSplat => match argv.get(2).copied() {
                    Some(0) => Some(ANIM_ATTACKER),
                    Some(n) if n != 0 => Some(ANIM_TARGET),
                    _ => None,
                },
                _ => None,
            },
        };
        let machine = self.sprite_machine(&template, &argv, anchor_override.unwrap_or(side));
        // The init callbacks that re-place their sprite leave the argv behind:
        // `sprite->x` is what both the flight and the renderer start from.
        let (init_x, init_y) = machine.init_offsets().unwrap_or((
            argv.first().copied().unwrap_or(0) as i16,
            argv.get(1).copied().unwrap_or(0) as i16,
        ));
        let default_lifetime = self.last_sprite_default;
        self.spawn_log.push(SpawnRecord {
            kind: "sprite",
            name: template.clone(),
            default_lifetime,
        });
        // A template with a real `affineAnims` table starts its runner here
        // (`CreateSprite` marks the sprite as beginning, src/sprite.c:540).
        // Two of them start on a *chosen* variant instead of the first one,
        // because their init callback calls `StartSpriteAffineAnim` itself —
        // the hit splat family, whose `args[3]` is that variant
        // (battle_anim_normal.c:911-941) — and for those the chained
        // `AnimateSprite` that `CreateSpriteAndAnimate` runs right after the
        // init callback is what begins the animation, on the creation frame
        // (`cmd_createsprite` ticks it once, the way the flight machines'
        // `spawned()` does).
        let splat = matches!(
            template.as_str(),
            "gBasicHitSplatSpriteTemplate"
                | "gWaterHitSplatSpriteTemplate"
                | "gHandleInvertHitSplatSpriteTemplate"
                | "gPersistHitSplatSpriteTemplate"
                | "gMonEdgeHitSplatSpriteTemplate"
                | "gRandomPosHitSplatSpriteTemplate"
        );
        // `AnimHitSplatRandom`'s variant is `args[1]` (already drawn when it was
        // -1, `sprite_machine` leaves it in `last_sprite_variant`); the other
        // four take `args[3]`.  Three more templates start on a variant their
        // *own* init callback picked with `StartSpriteAffineAnim` —
        // `AnimYawnCloud` (args[0]), `AnimVoltTackleOrbSlide` (1) and
        // `AnimSleepLetterZ` (1 for a foe attacker's copy) — and leave it in
        // the same field.
        let init_variant = matches!(
            template.as_str(),
            "gYawnCloudSpriteTemplate"
                | "gVoltTackleOrbSlideSpriteTemplate"
                | "gSleepLetterZSpriteTemplate"
        );
        let splat_index = if template == "gRandomPosHitSplatSpriteTemplate" || init_variant {
            self.last_sprite_variant
        } else {
            argv.get(3).copied().unwrap_or(0).max(0) as usize
        };
        let constrict=template=="gConstrictBindingSpriteTemplate";
        let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
            .template(&template)
            .and_then(|t| t.affine.as_ref())
            .and_then(|a| {
                let index = if constrict {argv.get(2).copied().unwrap_or(0).max(0) as usize % a.variants.len().max(1)} else if splat || init_variant {
                    splat_index.min(a.variants.len().saturating_sub(1))
                } else {
                    0
                };
                let ops = a.variants.get(index).or_else(|| a.variants.first())?.clone();
                let mut anim = AffineAnim::new_variant(ops, index);
                if matches!(template.as_str(), "gGustToTargetSpriteTemplate" | "gWaterGunDropletSpriteTemplate" |
                            "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate" |
                            "gSparkElectricityFlashingSpriteTemplate" | "gThunderboltOrbSpriteTemplate" |
                            "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate" |
                            "gAngerMarkSpriteTemplate" | "gRecycleSpriteTemplate" | "gTrickBagSpriteTemplate") {
                    // CreateSpriteAndAnimate and the creation frame's AnimateSprites.
                    anim.tick();
                    if !self.native_frame_open { anim.tick(); }
                } else if constrict {anim.paused=true;anim.tick();}
                else if splat || matches!(template.as_str(), "gPresentSpriteTemplate" | "gConversion2SpriteTemplate") {anim.tick();}
                Some(anim)
            });
        let green_group=if let SpriteMachine::GreenStar {group,init,..}=&machine {Some((group.clone(),*init))}else {None};
        let oam_priority = if template == "gSparkElectricitySpriteTemplate"
            && argv.get(6).is_some_and(|flags| flags & 1 != 0) {
            // Unused battle picture BGs start at priority zero. A monbg copy
            // sets its BG to priority two before the sprite asks for BG + 1.
            let id = self.battler_slot_of(anchor_override.unwrap_or(side));
            let bg2 = |slot: usize| matches!(slot, 0 | 3);
            if self.mon_bg_copies.iter().flatten().any(|copy| bg2(copy.id) == bg2(id)) { 3 } else { 1 }
        } else { ANIM_OAM_PRIORITY };
        let subpriority = match &machine { SpriteMachine::TrickBag(bag) => bag.subpriority(), _ => subpriority };
        self.sprites.push(AnimSprite {
            template,
            kind,
            side,
            x: init_x,
            y: init_y,
            anchor_override,
            tag: self.cur_tag,
            variant: self.last_sprite_variant,
            flip: self.last_sprite_flip,
            subpriority,
            oam_priority,
            oam_order: usize::MAX, gust_palette_rotation: 0,
            age: 0,
            machine,
            default_lifetime,
            affine,
            counted: true,
        });
        if let Some((group,init))=green_group {
            // AnimGreenStar calls CreateSprite twice (not AndAnimate),
            // StartSpriteAnim(1/2), then replaces both callbacks. Their
            // initializer must never draw another Random or create children.
            let parent=self.sprites.last().unwrap().clone();
            for part in 1..=2 {
                let mut child=parent.clone();child.variant=part;child.subpriority=(subpriority+1)&0xff;
                child.counted=false;child.machine=SpriteMachine::GreenStar {group:group.clone(),part,init};
                self.sprites.push(child);
            }
        }
        if let Some(parent) = self.sprites.last().filter(|s| matches!(s.machine, SpriteMachine::ThunderWave { .. })) {
            // AnimThunderWave creates a second counted OBJ at x + 32. Both
            // callbacks run in the creation frame's AnimateSprites pass.
            let mut right = parent.clone();
            right.x += 32;
            if let SpriteMachine::ThunderWave { right_half, .. } = &mut right.machine { *right_half = true; }
            self.sprites.push(right);
        }
        // The decomp loads gBattleAnimArgs with the sprite's argv before
        // creating it; later jumpargeq reads see the same pollution.
        for (i, v) in argv.iter().take(16).enumerate() {
            self.args[i] = *v;
        }
        // AnimAngerMark mirrors the global argument itself, before storing its
        // affine-ended destruction callback (battle_anim_effects_2.c:2285).
        if self.sprites.last().is_some_and(|sprite| sprite.template == "gAngerMarkSpriteTemplate")
            && self.battler_slot_of(if argv.first() == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}) & 1 != 0 {
            self.args[1] = (self.args[1] as i16).wrapping_neg() as i32;
        }
        self.pc += 1;
    }

    /// `Random()` (src/random.c:10-14): the global LCG's high halfword, in
    /// `[0, 0xFFFF]` — never negative, which is what makes
    /// `Random() % 48 - 24` land in `[-24, 23]` (`AnimHitSplatRandom`'s own
    /// jitter).
    fn random(&mut self) -> i32 {
        self.rng_calls+=1;
        lcg_random(&mut self.rng)
    }

    /// SetAnimSpriteInitialXOffset (battle_anim_mons.c:735-757): a positive
    /// offset runs *toward* the other battler, so it flips sign when the
    /// attacker sits right of its target, and a same-column pair falls back on
    /// the attacker's own side.
    fn initial_x_offset(&self, offset: i32) -> i32 {
        let attacker_x = self.anchor(ANIM_ATTACKER).coord_x();
        let target_x = self.anchor(ANIM_TARGET).coord_x();
        if attacker_x > target_x || (attacker_x == target_x && !self.attacker_is_player) {
            -offset
        } else {
            offset
        }
    }

    /// Sprite destroy-decision machine by decomp template callback, driven
    /// by the spawn argv (gBattleAnimArgs); unported templates fall back to
    /// the declared default lifetimes and set `last_sprite_default` so the
    /// caller can log them for the M571 audit.  `side` is the anchor the
    /// renderer will hang the sprite on (`anchor_override` included), which the
    /// callbacks that place a sprite in *absolute* screen coordinates need to
    /// turn that placement back into an anchor-relative one.
    fn sprite_machine(&mut self, template: &str, argv: &[i32], side: i32) -> SpriteMachine {
        let arg = |i: usize| argv.get(i).copied().unwrap_or(0);

        self.last_sprite_default = false;
        self.last_sprite_variant = 0;
        self.last_sprite_flip = (false, false);
        match template {
            "gAssistPawprintSpriteTemplate" => {
                let start = (arg(0), arg(1));
                let mut flight = LinearFlight::with_fractional_bits(arg(4), start, (arg(2), arg(3)), 4);
                flight.init = ((start.0 - self.anchor(side).coord_x()) as i16,
                               (start.1 - self.pic_offset_y_side(side)) as i16);
                // In the combined controller the creation frame's AnimateSprites pass has already run.
                if self.main_move_controller && !self.native_frame_open { flight.step(); }
                SpriteMachine::LinearFlight(flight)
            }
            "gBatonPassPokeballSpriteTemplate" => {
                let id = self.battler_slot_of(ANIM_ATTACKER);
                self.picture_matrix[id] = Some((256, 0, 0, 256));
                let mut ball = baton_pass::Ball::new(self.pic_offset_y_side(ANIM_ATTACKER) as i16);
                if self.main_move_controller && !self.native_frame_open {
                    ball.step(&mut self.picture_matrix[id], &mut self.picture_alpha[id]);
                }
                SpriteMachine::BatonPass(ball)
            }
            "gSafariBaitSpriteTemplate" | "gSafariRockTemplate" => {
                let actor = self.anchor(ANIM_ATTACKER);
                let start = [(actor.coord_x() + self.initial_x_offset(arg(0))) as i16,
                    (actor.coord_y() + arg(1)) as i16];
                // The native callback always names B_POSITION_OPPONENT_LEFT,
                // independently of the script's ANIM_TARGET placement bit.
                let target = [(self.battlers[1].coord_x() + arg(2)) as i16,
                    (self.battlers[1].coord_y() + arg(3)) as i16];
                let init = (start[0].wrapping_sub(actor.coord_x() as i16),
                    start[1].wrapping_sub(self.pic_offset_y_side(ANIM_ATTACKER) as i16));
                let state = self.safari.get_or_insert_with(|| safari::State::new(0));
                SpriteMachine::SafariProjectile(safari::Projectile::new(start, target, init, state))
            }
            "gWeakFrustrationAngerMarkSpriteTemplate" => {
                let actor = self.attacker_slot();
                let init = (self.initial_x_offset(arg(0)) as i16,
                    (self.battlers[actor].coord_y() + arg(1) - self.pic_offset_y_side(ANIM_ATTACKER)) as i16);
                SpriteMachine::FallingAngerMark {
                    init, wait: if self.main_move_controller && !self.native_frame_open { 19 } else { 20 },
                    falling: 0, y2: 0, direction: if actor & 1 == 0 { 1 } else { -1 },
                }
            }
            "gAngerMarkSpriteTemplate" => {
                let role = if arg(0) == 0 {ANIM_ATTACKER} else {ANIM_TARGET};
                let dx = if self.battler_slot_of(role) & 1 == 0 {arg(1) as i16} else {(arg(1) as i16).wrapping_neg()};
                let pic_y = self.pic_offset_y_side(role) as i16;
                let y = pic_y.wrapping_add(arg(2) as i16).max(8);
                SpriteMachine::AffineOnMon {init:(dx, y.wrapping_sub(pic_y)), store_destroy: true}
            }
            "gSpitUpOrbSpriteTemplate" => {
                let angle = arg(0) as u8;
                SpriteMachine::SpitUpOrb {
                    delta: (crate::battle::sin_scaled(angle, 10) as i16, crate::battle::cos_scaled(angle, 7) as i16),
                    age: 0, duration: arg(1) as i16,
                }
            }
            "gSwallowBlueOrbSpriteTemplate" => {
                // InitSpritePosToAnimAttacker(FALSE) uses the unadjusted
                // battler center. The returning orb disappears at its
                // recorded picture Y, independent of later battler shaking.
                let dy = self.anchor(ANIM_ATTACKER).coord_y() - self.pic_offset_y_side(ANIM_ATTACKER) + arg(1);
                SpriteMachine::SwallowOrb {init: (self.initial_x_offset(arg(0)) as i16, dy as i16),
                    velocity: 0x900, y2: 0}
            }
            "gTrickBagSpriteTemplate" => {
                let mut bag = trick_bag::Bag::new(self.anchor(side).coord_x(), self.pic_offset_y_side(side),
                    arg(0) as i16, arg(1) as u8);
                if self.main_move_controller && !self.native_frame_open { bag.step(false); }
                SpriteMachine::TrickBag(bag)
            }
            "gRecycleSpriteTemplate" => {
                let center = self.pic_offset_y_side(ANIM_ATTACKER);
                let top = (center - self.mon_pic_size_side(ANIM_ATTACKER).1 / 2).max(16);
                self.blend_eva = Some(0);
                self.blend_evb = Some(16);
                let age = u8::from(self.main_move_controller && !self.native_frame_open);
                SpriteMachine::Recycle { age, top_offset: (top - center) as i16 }
            }
            "gConversion2SpriteTemplate" => {
                let target = self.anchor(ANIM_TARGET);
                let start = [(target.coord_x() + self.initial_x_offset(arg(0))) as i16,
                    (target.coord_y() + arg(1)) as i16];
                let mut image = SpriteImage::new(template);
                image.state.paused = true;
                SpriteMachine::Conversion2 {
                    sprite: conversion2::Sprite::new(start, arg(2) as i16), image,
                    init: ((start[0] as i32 - target.coord_x()) as i16,
                        (start[1] as i32 - self.pic_offset_y_side(ANIM_TARGET)) as i16),
                    actor_pic_delta: (self.pic_offset_y_side(ANIM_ATTACKER) - self.anchor(ANIM_ATTACKER).coord_y()) as i16,
                }
            }
            "gCuttingSliceSpriteTemplate" => {
                let direction = arg(2);
                self.last_sprite_flip.0 = direction != 0;
                let dx = if direction == 0 { arg(0) } else { -arg(0) };
                let dy = self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET)
                    + arg(1) + if self.target_is_player { 8 } else { 0 };
                let mut slice = cutting_slice::Slice::new((dx as i16, dy as i16), direction);
                if !self.native_frame_open { slice.step(); }
                SpriteMachine::CuttingSlice(slice)
            }
            "gPresentSpriteTemplate" => {
                let start=(self.anchor(ANIM_ATTACKER).coord_x()+self.initial_x_offset(arg(0)),self.anchor(ANIM_ATTACKER).coord_y()+arg(1));
                let target=(self.anchor(ANIM_TARGET).coord_x(),self.anchor(ANIM_TARGET).coord_y()+10);
                let init=(self.initial_x_offset(arg(0)) as i16,(start.1-self.pic_offset_y_side(ANIM_ATTACKER)) as i16);
                SpriteMachine::PresentBag(PresentBag::new((start.0 as i16,start.1 as i16),(target.0 as i16,target.1 as i16),
                    self.battler_slot_of(ANIM_ATTACKER)^2==self.battler_slot_of(ANIM_TARGET),init))
            }
            "gPresentHealParticleSpriteTemplate" => SpriteMachine::PresentHeal {
                count:1,velocity:arg(2) as i16,y2:arg(2) as i16,image:SpriteImage::new(template),
                init:(self.initial_x_offset(arg(0)) as i16,(self.anchor(ANIM_TARGET).coord_y()+arg(1)-self.pic_offset_y_side(ANIM_TARGET)) as i16),
            },
            "gHealingBlueStarSpriteTemplate" | "gExplosionSpriteTemplate" => {
                let mut image = SpriteImage::new(template);
                // CreateSpriteAndAnimate advances the image once. AnimateSprites
                // advances it again in the same frame as a main script command.
                if self.main_move_controller && !self.native_frame_open { image.advance(); }
                SpriteMachine::PresentOnMon {
                    image,
                    init:(self.initial_x_offset(arg(0)) as i16,(arg(1)+if arg(3)==0 {0} else {self.anchor(side).coord_y()-self.pic_offset_y_side(side)}) as i16),
                }
            }
            "gGreenStarSpriteTemplate"=> {
                // This is the actual parent initialization, not a synthetic
                // per-move RNG adjustment. Shared tick commits this one draw.
                let raw=self.random()&0x3f;let dx=if raw>31 {32-raw}else {raw};
                let init=(dx as i16,(self.anchor(side).coord_y()+32-self.pic_offset_y_side(side)) as i16);
                SpriteMachine::GreenStar {group:std::sync::Arc::new(std::sync::Mutex::new(GreenStarGroup::new(arg(0) as i16,arg(1) as i16))),part:0,init}
            }
            name if name.starts_with("StudioSprite:") => SpriteMachine::Fixed {total:arg(2).clamp(1,600) as u32,age:0},
            "gConstrictBindingSpriteTemplate"=>SpriteMachine::ConstrictBinding {released:false,repeats:arg(3),restart:false,init:(self.initial_x_offset(arg(0)) as i16,(arg(1)+self.anchor(ANIM_TARGET).coord_y()-self.pic_offset_y_side(ANIM_TARGET)) as i16)},
            // AnimHitSplatBasic / AnimHitSplatHandleInvert
            // (battle_anim_normal.c:911-941): the affine variant came from
            // args[3] at creation, the placement is `args[2]`'s battler through
            // the anchor_override, and the sprite lives exactly as long as its
            // affine animation plus the two calls the stored callback costs
            // (`RunStoredCallbackWhenAffineAnimEnds` swaps, then
            // `DestroyAnimSprite`).  HandleInvert negates args[1] for an enemy
            // attacker (:937-941) before forwarding to Basic.
            "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate"
            | "gHandleInvertHitSplatSpriteTemplate" => SpriteMachine::SplatAffine {
                swapped: false,
                init: (
                    self.initial_x_offset(arg(0)) as i16,
                    if template == "gHandleInvertHitSplatSpriteTemplate"
                        && !self.attacker_is_player
                    {
                        -arg(1) as i16
                    } else {
                        arg(1) as i16
                    },
                ),
                jitter: (0, 0),
                timer: None,
            },
            // AnimHitSplatPersistent (battle_anim_normal.c:922-933): Basic's
            // first three steps plus `data[0] = args[4]`, handed to
            // `DestroyAnimSpriteAfterTimer` (:923-933 stores it; the callback
            // itself is battle_anim_flying.c:533-545) once the affine ends —
            // the splat stays up for that many more calls.
            "gPersistHitSplatSpriteTemplate" => SpriteMachine::SplatAffine {
                swapped: false,
                init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
                jitter: (0, 0),
                timer: Some(arg(4)),
            },
            // AnimHitSplatRandom (battle_anim_normal.c:944-957): the variant is
            // `args[1]` (or `Random() & 3` when it is -1 — drawn here so the
            // two jitter draws below stay in the ROM's order), the placement
            // asks for the battler's *centre* (`InitSpritePosToAnim…
            // (sprite, FALSE)`), and two more `Random()` draws become the
            // sprite's own x2/y2.
            "gRandomPosHitSplatSpriteTemplate" => {
                // `if (gBattleAnimArgs[1] == -1) gBattleAnimArgs[1] = Random()
                // & 3;` — the ROM *overwrites* the argument, so the placement's
                // `y += args[1]` is the variant itself.
                let variant = if arg(1) == -1 {
                    self.random() & 3
                } else {
                    arg(1)
                };
                self.last_sprite_variant = variant.max(0) as usize;
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let jitter = (
                    (self.random() % 48 - 24) as i16,
                    (self.random() % 24 - 12) as i16,
                );
                SpriteMachine::SplatAffine {
                    swapped: false,
                    // BATTLER_COORD_X/…_Y (the centre), not the picture-offset
                    // origin the renderer hangs sprites on.
                    init: (
                        self.initial_x_offset(arg(0)) as i16,
                        (self.anchor(side).coord_y() - self.pic_offset_y_side(side)
                            + variant) as i16,
                    ),
                    jitter,
                    timer: None,
                }
            }
            // AnimHitSplatOnMonEdge (battle_anim_normal.c:959-969): the splat
            // is planted on the *battler sprite's* own position — its live
            // displacement included — and its x2/y2 are args[1]/args[2].
            "gMonEdgeHitSplatSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let anchor = *self.anchor(side);
                SpriteMachine::SplatAffine {
                    swapped: false,
                    init: (anchor.x2 as i16, anchor.y2 as i16),
                    jitter: (arg(1) as i16, arg(2) as i16),
                    timer: None,
                }
            }
            // AnimCrossImpact (battle_anim_normal.c:971-981): placed like a
            // splat (`InitSpritePosToAnim…(sprite, TRUE)`, args[2] picking the
            // battler) and then `WaitAnimForDuration` with `data[0] = args[3]`.
            "gCrossImpactSpriteTemplate" => SpriteMachine::CrossImpact {
                left: arg(3),
                init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
            },
            // AnimMovePowderParticle / _Step (battle_anim_effects_1.c:2227-2261):
            // Sleep Powder, Stun Spore and Poison Powder's shared particle —
            // same callback, three tags.  The placement is the raw argv (the
            // init only adds args[0]/args[1] to `Cmd_createsprite`'s own
            // position, the target's origin), the wave's amplitude flips for an
            // enemy attacker (`GetBattlerSide(gBattleAnimAttacker)` is the
            // side, 0 = the player's).
            "gSleepPowderParticleSpriteTemplate"
            | "gStunSporeParticleSpriteTemplate"
            | "gPoisonPowderParticleSpriteTemplate" => {
                let (duration, speed, wave) = (arg(2), arg(3), arg(5));
                SpriteMachine::PowderParticle {
                    // One step is already in: the ROM's own dump has the
                    // particle's `data[0]` decremented (116 for a 117-frame
                    // particle) and `data[2]` at one speed on the very frame it
                    // appears, so the creation frame carries a callback call —
                    // `CreateSpriteAndAnimate` chains one after the init
                    // (docs/regression-m874 §2).
                    left: duration - 1,
                    speed,
                    acc: speed,
                    amplitude: if self.attacker_is_player { arg(4) } else { -arg(4) },
                    wave,
                    angle: wave & 0xFF,
                    x2: 0,
                    y2: 0,
                }
            }
            // AnimStringWrap / _Step (battle_anim_bug.c:283-307): the string
            // ball hangs on the *target*'s centre (`SetAverageBattlerPositions
            // (gBattleAnimTarget, 0, …)`), x mirrored by the attacker's side,
            // y plus 8 when the target is the player's own mon.
            "gStringWrapSpriteTemplate" => {
                let (x, y) = self.average_target_position(false);
                let dx = if self.attacker_is_player { arg(0) } else { -arg(0) };
                let dy = arg(1) + if self.target_is_player { 8 } else { 0 };
                SpriteMachine::StringWrap {
                    blink: 1, age: 1, hidden: false,
                    init: ((x + dx - self.anchor(ANIM_TARGET).coord_x()) as i16,
                           (y + dy - self.pic_offset_y_side(ANIM_TARGET)) as i16),
                }
            }
            // AnimFlashingHitSplat_Step: destroy when data[0]++ > 12.
            "gFlashingHitSplatSpriteTemplate" => SpriteMachine::Fixed { total: 13, age: 0 },
            // AnimSimplePaletteBlend: bound to the fade singleton.
            "gSimplePaletteBlendSpriteTemplate" => {
                // BeginNormalPaletteFade (returns FALSE when busy — the
                // sprite then binds to the ongoing fade).
                let attacker = self.battler_slot_of(ANIM_ATTACKER);
                let target = self.battler_slot_of(ANIM_TARGET);
                begin_script_fade(
                    &mut self.palette_fade,
                    arg(0),
                    arg(1),
                    arg(2),
                    arg(3),
                    arg(4),
                    attacker,
                    target,
                    self.double_participants.is_some(),
                );
                SpriteMachine::FadeBound
            }
            // AnimComplexPaletteBlend: delay/numBlends toggle machine.
            "gComplexPaletteBlendSpriteTemplate" => {
                let mask = self.selected_palette_mask(arg(0));
                let colors = [(3, 4), (5, 6)].map(|(color, amount)| battle_palette::PaletteWrite {
                    mask, amount: arg(amount).clamp(0, 16) as u8, color: rgb555_target(arg(color)),
                });
                colors[0].apply(&mut self.bg_palette_blend, &mut self.mon_palette_blend,
                                &self.raw_bg_base, &mut self.raw_bg_faded);
                SpriteMachine::ComplexBlend(battle_palette::ComplexBlend {
                    wait: arg(1), delay: arg(1), blends: arg(2), colors, next: 1, restoring: false,
                })
            }
            // AnimFlatterConfetti_Step: destroyed at data[3] == 31.
            "gFlatterConfettiSpriteTemplate" => SpriteMachine::Confetti { count: 0 },
            // WaitAnimForDuration family (data[0] = args[2]).
            "gFistFootSpriteTemplate" => {
                SpriteMachine::Countdown { left: arg(2) }
            }
            // StartAnimLinearTranslation family (data[0] = args[2], first
            // step chained on the spawn frame).
            "gSandAttackDirtSpriteTemplate"
            | "gMudSlapMudSpriteTemplate"
            | "gTealAlertSpriteTemplate"
            | "gWeatherBallDownSpriteTemplate" => {
                let mut m = SpriteMachine::Countdown { left: arg(2) };
                // the immediate sprite->callback(sprite) call in the init
                if let SpriteMachine::Countdown { left } = &mut m {
                    if *left > 0 {
                        *left -= 1;
                    }
                }
                m
            }
            // AnimBlackSmoke_Step (data[1] = args[4]).
            "gBlackSmokeSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },            // TranslateSpriteLinearFixedPoint / ByIdFixedPoint (args[4]).
            "gFireSpreadSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },
            // SlideMonToOffset (battle_anim_mon_movement.c:500-527): the mon
            // is walked from its own `x`/`y` to that plus the offset over
            // args[4] calls, so the accumulator starts at 0 and the sprite is
            // put back on its *resting* sub-pixel — whatever `x2` it had is
            // dropped on the first call.  args[0] names the battler,
            // args[1]/args[2] the offset (mirrored for a battler on the other
            // side, args[2] again when args[3] is set) and args[4] the calls.
            "gSlideMonToOffsetSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let foe_battler = self.battler_slot_of(side)%2==1;
                let (mut dx, mut dy) = (arg(1), arg(2));
                if foe_battler {
                    dx = -dx;
                    if arg(3) == 1 {
                        dy = -dy;
                    }
                }
                let frames = arg(4).max(1);
                let mut m = SpriteMachine::SlideMon {
                    side,
                    left: frames,
                    dx: linear_step(dx, frames),
                    dy: linear_step(dy, frames),
                    acc_x: 0,
                    acc_y: 0,
                    base_x: 0,
                    base_y: 0,
                    end: SlideEnd::Offset,
                };
                self.slide_mon_spawn(&mut m);
                m
            }
            // SlideMonToOriginalPos (battle_anim_mon_movement.c:443-468): the
            // walk's endpoints are `x + x2` and `x`, i.e. the mon loses the
            // sub-pixel it is carrying; `data[5]`/`data[6]` hold that x2/y2 and
            // `_Step` writes `(acc >> 8) + x2` (its own callback, not
            // `TranslateSpriteLinearByIdFixedPoint`).  args[1] picks the axes:
            // 0 both, 1 x only, 2 y only.
            "gSlideMonToOriginalPosSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let dir = arg(1);
                let frames = arg(2).max(1);
                let anchor = *self.anchor(side);
                // `if (args[1] == 1) data[2] = 0; else if (args[1] == 2)
                // data[1] = 0;` — the axis args[1] does *not* name keeps a zero
                // step, so the mon rides `data[5]/data[6]` and stays where it
                // was on that axis (`_Step` writes the base back every call).
                let step_x = if dir == 2 { 0 } else { linear_step(-anchor.x2, frames) };
                let step_y = if dir == 1 { 0 } else { linear_step(-anchor.y2, frames) };
                let mut m = SpriteMachine::SlideMon {
                    side,
                    left: frames,
                    dx: step_x,
                    dy: step_y,
                    acc_x: 0,
                    acc_y: 0,
                    base_x: anchor.x2,
                    base_y: anchor.y2,
                    end: SlideEnd::OriginalPos { dir },
                };
                self.slide_mon_spawn(&mut m);
                m
            }
            // AnimJumpKick / AnimSlideHandOrFootToTarget / AnimTravelDiagonally
            // (battle_anim_fight.c:428-436, :416-426,
            // battle_anim_mons.c:1482-1510): the hand/foot sits on args[5]'s
            // battler and flies from there to that same battler's anchor.
            // KARATE CHOP's `gKarateChopSpriteTemplate` is the same machine: its
            // callback *is* `AnimSlideHandOrFootToTarget` (:88-97), which is the
            // one `AnimJumpKick` forwards to (:428-436); the only thing the jump
            // kick adds is a contest-only flip, so in a battle the two templates
            // differ by args alone (the chop passes anim frame 3, the hand, and
            // args[7] = 0 so the y-flip stays off).
            // args: 0/1 the placement offsets, 2/3 the aim's own, 4 the speed,
            // 5 which battler both are (0 attacker), 6 the anim frame
            // (`StartSpriteAnim`), 7 the y-flip gate.  args[6] is zeroed before
            // the flight runs, which is what picks the
            // `respectMonPicOffsets = TRUE` arm of both init calls.
            "gJumpKickSpriteTemplate" | "gKarateChopSpriteTemplate" => {
                self.last_sprite_variant = arg(6).max(0) as usize;
                // AnimSlideHandOrFootToTarget flips the *y* offsets for an
                // enemy attacker (:418-422), AnimTravelDiagonally the aim's x
                // (:1507-1508).
                let flip = arg(7) == 1 && !self.attacker_is_player;
                let a1 = if flip { -arg(1) } else { arg(1) };
                let a3 = if flip { -arg(3) } else { arg(3) };
                let a2 = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let side = if arg(5) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                // `InitSpritePosToAnimAttacker`/`…Target(sprite, TRUE)` leaves
                // the sprite on that battler's X_2 / Y_PIC_OFFSET + args[0]/
                // args[1], and the unconditional second
                // `InitSpritePosToAnimTarget` (:1506) adds both once more.
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(side).coord_x() + 2 * x0,
                    self.pic_offset_y_side(side) + 2 * a1,
                );
                let dest = (
                    self.anchor(side).coord_x() + a2,
                    self.pic_offset_y_side(side) + a3,
                );
                SpriteMachine::LinearFlight(
                    LinearFlight::new(arg(4), start, dest)
                        .spawned(((2 * x0) as i16, (2 * a1) as i16)),
                )
            }
            // AnimCrossChopHand / `AnimCrossChopHand_Step`
            // (battle_anim_fight.c:512-536).  args[0]/args[1] are the
            // placement's own offsets — `InitSpritePosToAnimTarget(sprite,
            // TRUE)` (:514) adds them to the *target's* X_2/Y_PIC_OFFSET the
            // sprite was already created on — args[2] picks the side the first
            // leg's 20 px go to (and hflips the right hand, :522), and the
            // speed is the callback's own literals: 30 calls out, eleven held,
            // 8 across.
            "gCrossChopHandSpriteTemplate" => {
                let init = (self.initial_x_offset(arg(0)) as i16, arg(1) as i16);
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + init.0 as i32,
                    self.pic_offset_y_side(ANIM_TARGET) + init.1 as i32,
                );
                let dest = (
                    start.0 + if arg(2) == 0 { -20 } else { 20 },
                    start.1 - 20,
                );
                // The template's own anim table starts at
                // `sAnims_HandsAndFeet[3]` (battle_anim_fight.c:132-141) and the
                // callback never calls `StartSpriteAnim`, so the sprite stays on
                // the *left hand* frame and the right hand is the OAM's hFlip.
                self.last_sprite_variant = 3;
                self.last_sprite_flip = (arg(2) != 0, false);
                SpriteMachine::CrossChop {
                    phase: 0,
                    hold: 0,
                    flight: LinearFlight::new(30, start, dest).spawned(init),
                    carry: (0, 0),
                }
            }
            // AnimFistOrFootRandomPos / `…_Step` (battle_anim_fight.c:457-510):
            // the fist or foot lands on args[0]'s battler somewhere inside its
            // picture and counts args[1] calls down.  args[2] is the anim frame
            // (`StartSpriteAnim`), drawn from the five-entry table when the
            // script passes it negative — DOUBLE KICK and THRASH both pass one
            // outright, so the draw is only the unit-test/ROM-negative path.
            "gFistFootRandomPosSpriteTemplate" => {
                let side = if arg(0) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                let (w, h) = self.mon_pic_size_side(side);
                let anim_frame = if arg(2) < 0 {
                    self.random() % 5
                } else {
                    arg(2)
                };
                self.last_sprite_variant = anim_frame.max(0) as usize;
                // x = Random() % (width / 2), y = Random() % (height / 4), each
                // negated on another coin flip (:473-479), and a player-side
                // battler's spot sits 16 px higher (`0xFFF0` is s16's -16,
                // :480-481).
                let x = if w >= 2 { self.random() % (w / 2) } else { 0 };
                let y = if h >= 4 { self.random() % (h / 4) } else { 0 };
                let x = if self.random() & 1 != 0 { -x } else { x };
                let y = if self.random() & 1 != 0 { -y } else { y };
                let is_player = self.battler_slot_of(side)%2==0;
                let jitter = (
                    x as i16,
                    (if is_player { y - 16 } else { y }) as i16,
                );
                SpriteMachine::FistFootRandomPos {
                    // `CreateSpriteAndAnimate` runs the fist's own first
                    // `AnimFistOrFootRandomPos_Step` right after the init
                    // callback, on the frame it is made (src/sprite.c:598-601),
                    // so data[0] is already one short.
                    left: (arg(1) - 1).max(0),
                    jitter,
                }
            }
            // AnimSlidingKick / `AnimSlidingKick_Step`
            // (battle_anim_fight.c:547-577).  args[0]/args[1] are the placement
            // — `InitSpritePosToAnimTarget(sprite, TRUE)` only adds them to the
            // target's X_2/Y_PIC_OFFSET the sprite was already created on
            // (:550, the TRUE arm has no `sprite->x = …` of its own) — args[2]
            // is the distance the foot slides and args[3] the calls it takes,
            // args[4]/args[5] the wave's phase step and amplitude.
            "gSlidingKickSpriteTemplate" => {
                // The template's own anim table starts at
                // `sAnims_HandsAndFeet[1]` (battle_anim_fight.c:147-152), the
                // wide *foot* — the callback never calls `StartSpriteAnim`.
                self.last_sprite_variant = 1;
                let init = (self.initial_x_offset(arg(0)) as i16, arg(1) as i16);
                // `InitAnimLinearTranslation` walks from `sprite->x` to
                // `sprite->x + args[2]` (data[1]/data[2] before the call), with
                // `args[2]` negated for a foe attacker (:552-553); the y pair is
                // `sprite->y` twice, so the flight is horizontal.
                let dx = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let start = (init.0 as i32, init.1 as i32);
                SpriteMachine::SlidingKick(
                    SlidingKick::new(
                        LinearFlight::new(arg(3), start, (start.0 + dx, start.1)),
                        arg(5),
                        arg(4),
                    )
                    .spawned(init),
                )
            }
            // AnimEndureEnergy / AnimEndureEnergy_Step
            // (battle_anim_effects_1.c:4812-4840): the spark sits on args[0]'s
            // battler at args[1]/args[2] and rises for as long as its 24-frame
            // table runs (args[3] is the rise's own period).
            "gEndureEnergySpriteTemplate" => {
                let side = if arg(0) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                // 24 frames of table plus the ANIMCMD_END call that sets
                // `animEnded` (BeginAnim/ContinueAnim's own step): the callback
                // one frame after that is the one that finds it.
                let total = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                    .template("gEndureEnergySpriteTemplate")
                    .and_then(|t| t.variants.first())
                    .map(|frames| frames.iter().map(|f| f.dur.max(0) as u32).sum())
                    .unwrap_or(24)
                    + 1;
                // The init places it at the battler's *centre* + args[1]/args[2]
                // (`BATTLER_COORD_X` / `Y`), while the port's sprites are
                // offsets from the picture-offset origin.
                let init = (
                    arg(1) as i16,
                    (self.anchor(side).coord_y() - self.pic_offset_y_side(side) + arg(2)) as i16,
                );
                SpriteMachine::Endure {
                    count: 0,
                    period: arg(3),
                    dy: 0,
                    anim_left: total,
                    init,
                }
            }
            // SlideMonToOffsetAndBack (battle_anim_mon_movement.c:529-556):
            // args[0] names the battler it slides (ANIM_ATTACKER / anything
            // else = the target), args[1]/args[2] the offset (mirrored for a
            // foe's battler, and args[2] again when args[3] is set), args[4]
            // the frames and args[5] the "and back" flag.  The utility sprite
            // is invisible: what moves is the mon sprite in `data[5]`, which
            // the port carries as its anchor's x2/y2 (`Lunge`'s channel).
            "gSlideMonToOffsetAndBackSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let foe_battler = self.battler_slot_of(side)%2==1;
                let (mut dx, mut dy) = (arg(1), arg(2));
                if foe_battler {
                    dx = -dx;
                    if arg(3) == 1 {
                        dy = -dy;
                    }
                }
                let frames = arg(4).max(1);
                let anchor = *self.anchor(side);
                // The accumulator is seeded with the mon's own `x2 << 8` /
                // `y2 << 8` (:553-554), which is the whole difference between
                // this one and `...ToOffset`: the walk *adds* to where the mon
                // already is instead of taking it back to its resting offset.
                let mut m = SpriteMachine::SlideMon {
                    side,
                    left: frames,
                    dx: linear_step(dx, frames),
                    dy: linear_step(dy, frames),
                    acc_x: ((anchor.x2 << 8) as i16) as i32,
                    acc_y: ((anchor.y2 << 8) as i16) as i32,
                    base_x: 0,
                    base_y: 0,
                    end: SlideEnd::Back { back: arg(5) != 0 },
                };
                self.slide_mon_spawn(&mut m);
                m
            }
            // AnimTranslateStinger (battle_anim_bug.c:350-388): Poison Sting's
            // needle.  args[1..3] mirror for an enemy attacker (:355-360; the
            // contest and same-side blocks under them never fire in a battle);
            // the init puts the needle on the attacker's own anchor (args[0]
            // through SetAnimSpriteInitialXOffset), aims it at the target's
            // centre + args[2]/args[3], rotates it onto that line and hands
            // the flight to StartAnimLinearTranslation, whose data[0] = args[4]
            // is the speed.
            "gLinearStingerSpriteTemplate" => {
                let (a1, a2, a3) = if self.attacker_is_player {
                    (arg(1), arg(2), arg(3))
                } else {
                    (-arg(1), -arg(2), -arg(3))
                };
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + a1,
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x() + a2,
                    self.pic_offset_y_side(ANIM_TARGET) + a3,
                );
                let rot =
                    arc_tan2_neg(dest.0 - start.0, dest.1 - start.1).wrapping_add(0xC000);
                let mut flight = LinearFlight::new(arg(4), start, dest);
                flight.rot = Some(rot);
                SpriteMachine::LinearFlight(flight.spawned((x0 as i16, a1 as i16)))
            }
            // AnimWaterGunDroplet (battle_anim_water.c:769-777): the droplet
            // starts on the *target* — `InitSpritePosToAnimTarget` keeps the
            // CreateSprite coordinates when `respectMonPicOffsets` is set — and
            // walks to that same spot shifted by args[2] and **args[4]**: the
            // decomp reads data[4] there rather than args[3], so Water Gun's
            // three droplets carry their duration as the y offset too.
            "gEllipticalGustSpriteTemplate" => {
                let dy = self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET);
                let init = (self.initial_x_offset(arg(0)) as i16, (dy + arg(1) + 20) as i16);
                SpriteMachine::Gust(gust::Gust::orbit(init, !self.native_frame_open))
            }
            "gGustToTargetSpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let start = (self.anchor(ANIM_ATTACKER).coord_x() + x, self.pic_offset_y_side(ANIM_ATTACKER) + arg(1));
                let target_x = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let end = (self.anchor(ANIM_TARGET).coord_x() + target_x, self.pic_offset_y_side(ANIM_TARGET) + arg(3));
                let mut flight = LinearFlight::new(arg(4), start, end);
                flight.init = (x as i16, arg(1) as i16);
                SpriteMachine::Gust(gust::Gust::ToTarget { flight, translating: false })
            }
            "gWaterGunDropletSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(1),
                );
                let dest = (start.0 + arg(2), start.1 + arg(4));
                let flight = LinearFlight::new(arg(4), start, dest);
                SpriteMachine::LinearFlight(flight.spawned((x0 as i16, arg(1) as i16)))
            }
            // AnimThrowProjectile (battle_anim_mons.c:1463-1480): Water Gun's
            // projectile leaves the attacker (args[0]/args[1], with args[2] of
            // the target offsets mirrored for an enemy attacker) for the
            // target's centre + args[3] at args[4] frames a flight, arcing by
            // args[5] through TranslateAnimHorizontalArc's own sine.
            "gWaterGunProjectileSpriteTemplate" => {
                let a2 = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x() + a2,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(3),
                );
                SpriteMachine::ArcFlight(ArcFlight::new(
                    arg(4),
                    (x0 as i16, arg(1) as i16),
                    start,
                    dest,
                    arg(5),
                ))
            }
            // DoHorizontalLunge/DoVerticalDip (args[0] per leg; the decomp
            // moves the attacker's mon for Lunge, args[2]-selected side for
            // Dip; enemy-side attackers negate the velocity).
            "gHorizontalLungeSpriteTemplate" | "gVerticalDipSpriteTemplate" => {
                let vertical = template == "gVerticalDipSpriteTemplate";
                let side = if vertical { arg(2) } else { ANIM_ATTACKER };
                let velocity = if vertical || self.attacker_is_player { arg(1) } else { -arg(1) };
                SpriteMachine::Lunge {
                    leg: arg(0),
                    left: arg(0),
                    reversed: false,
                    stored_callback: false,
                    vel: velocity,
                    vertical,
                    target_side: side,
                }
            }
            "gEruptionFallingRockSpriteTemplate" => {
                let init = ((arg(0) - self.anchor(side).coord_x()) as i16,
                            (arg(1) - self.pic_offset_y_side(side)) as i16);
                let mut rock = eruption::FallingRock::new(init, arg(1), arg(3), arg(2), arg(4) * 16);
                if !self.native_frame_open {
                    rock.step();
                }
                SpriteMachine::FallingRock(rock)
            }
            "gThunderboltOrbSpriteTemplate" => {
                let dx = if self.target_is_player { -arg(1) } else { arg(1) };
                let period = arg(3);
                SpriteMachine::ElectricOrb {
                    init: (dx as i16, arg(2) as i16), left: arg(0) - i32::from(!self.native_frame_open), period,
                    blink: if period == 0 || self.native_frame_open { period } else { period - 1 },
                    hidden: period == 0 && !self.native_frame_open,
                }
            }
            "gSparkElectricityFlashingSpriteTemplate" => {
                let player_side = self.battler_slot_of(side) & 1 == 0;
                let dx = if player_side { -arg(0) } else { arg(0) };
                let mut spark = FlashingSpark {
                    init: (dx as i16, arg(1) as i16), left: arg(3), radius: arg(2),
                    angle: arg(4) as u8, increment: arg(5) as u8, tile: arg(6) * 4,
                    blink_divisor: (arg(7) & 0x7fff) as u16, offset: (0, 0), hidden: false,
                };
                // The initializer calls its step, then AnimateSprites calls it again.
                spark.step();
                if !self.native_frame_open { spark.step(); }
                SpriteMachine::FlashingSpark(spark)
            }
            "gSparkElectricitySpriteTemplate" => {
                let angle = arg(0) as u8;
                let x = firered_data::trig::sin_scaled(angle, arg(1));
                let y = firered_data::trig::cos_scaled(angle, arg(1));
                let base_y = if arg(5) == 0 {
                    self.anchor(side).coord_y() - self.pic_offset_y_side(side)
                } else { 0 };
                SpriteMachine::StaticSpark {
                    init: (x as i16, (y + base_y) as i16),
                    rotation: arg(2) as u8,
                    remaining: arg(3) - i32::from(!self.native_frame_open),
                }
            }
            "gRazorLeafParticleSpriteTemplate" => SpriteMachine::LeafParticle(
                razor_leaf::LeafParticle::new(arg(0), arg(1), arg(2), self.attacker_is_player)
            ),
            "gThunderWaveSpriteTemplate" => SpriteMachine::ThunderWave {
                ticks: u8::from(!self.native_frame_open), right_half: false,
            },
            "gElectricitySpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let y = self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET) + arg(1);
                self.last_sprite_flip = (arg(3) == 1, arg(3) == 2);
                SpriteMachine::Electricity {
                    init: (x as i16, y as i16), tile: arg(3) * 4,
                    remaining: arg(2) + i32::from(self.native_frame_open),
                }
            }
            "gSwiftStarSpriteTemplate" | "gRazorLeafCutterSpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let origin = (self.anchor(ANIM_ATTACKER).coord_x() + x,
                              self.pic_offset_y_side(ANIM_ATTACKER) + arg(1));
                let mut destination = self.projectile_target(arg(6) != 0);
                destination.0 += if self.attacker_is_player { arg(2) } else { -arg(2) };
                destination.1 += arg(3);
                let arc = ArcFlight::new(arg(4), (x as i16, arg(1) as i16), origin, destination, arg(5));
                SpriteMachine::SineWaveProjectile {
                    arc, origin, same_side: self.attacker_is_player == self.target_is_player,
                    blink: 0, hidden: false,
                }
            }
            // AnimTranslateWebThread takes its first linear step at creation;
            // the initial sine is zero, and the next phase is 13.
            "gWebThreadSpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let start = (self.anchor(ANIM_ATTACKER).coord_x() + x,
                             self.pic_offset_y_side(ANIM_ATTACKER) + arg(1));
                let dest = self.projectile_target(arg(4) != 0);
                let duration = ((dest.0 - start.0).abs() << 8).checked_div(arg(2)).unwrap_or(0);
                let flight = LinearFlight::new(duration, start, dest).spawned((x as i16, arg(1) as i16));
                SpriteMachine::WebThread { flight, angle: 13, amplitude: arg(3) }
            }
            // AnimEyeSparkle_Step (battle_anim_effects_2.c:1027-1031): dies
            // when the 4+4+4+4+4-frame sEyeSparkleAnimCmds ends.
            "gEyeSparkleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            // AnimBubbleEffect_Step (battle_anim_poison.c:...): dies when the
            // sAffineAnim_Bubble ramp (0 + 20 frames) ends.
            "gWaterBubbleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            // AnimRockFragment (battle_anim_rock.c:...): data[0] = args[4]
            // then TranslateSpriteLinearFixedPoint's stored destroy.
            "gRockFragmentSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },
            // AnimLargeFlame_Step (battle_anim_fire.c:...): data[0] counts to
            // args[2] and the sprite dies on that call.
            "gLargeFlameScatterSpriteTemplate" => SpriteMachine::Fixed { total: arg(2).max(0) as u32, age: 0 },
            // AnimHornHit_Step (battle_anim_effects_1.c:...): data[1] counts
            // args[2] (clamped to [2, 0x7F]) down and dies at 0.
            "gHornHitSpriteTemplate" => SpriteMachine::Fixed {
                total: arg(2).clamp(2, 0x7F) as u32,
                age: 0,
            },
            // AnimFlyingSandCrescent: x = -64 (or 304 flying left for an
            // enemy attacker with args[3]) and args[1]/256 px a frame.
            "gFlyingSandCrescentSpriteTemplate" => {
                let leftward = arg(3) != 0 && !self.attacker_is_player;
                let vx = if leftward { -arg(1) } else { arg(1) };
                SpriteMachine::FlyingSand {
                    x: if leftward { 304 } else { -64 },
                    x2: 0,
                    frac_x: 0,
                    frac_y: 0,
                    vx,
                    vy: arg(2),
                    leftward,
                }
            }
            // AnimVoltTackleBolt: spawned by AnimTask_VoltTackleBolt, not by
            // a script, but registered so the audit never calls it a guess.
            "gVoltTackleBoltSpriteTemplate" => SpriteMachine::VoltBolt { left: 13 },
            // AnimSpinningSparkle (battle_anim_mons.c:2188-2198 +
            // sAnim_SpinningSparkle): five 3-frame cells then the stored
            // DestroyAnimSprite.
            "gSpinningSparkleSpriteTemplate" => SpriteMachine::Fixed { total: 16, age: 0 },
            // AnimWallSparkle (battle_anim_psychic.c:538-570): one position
            // frame, then the 5+5+5+5-frame sAnim_SpecialScreenSparkle.
            "gSpecialScreenSparkleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            // AnimRedX / _Step (battle_anim_psychic.c:781-800): data[0] =
            // args[1] is the call the X dies on and data[1] counts from 0.
            // args[0] only picks the anchor (above), so nothing of the argv
            // reaches the sprite's position.
            //
            // The state starts one call in: the init callback only swaps the
            // callback, but the X's first *visible* frame already carries the
            // first step — ROCK TOMB's ROM-vs-port pixel diff has the X solid
            // from the frame it appears on, and blinking with the ROM's own
            // phase (`data[1] & 1`) from `args[1] - 9` on (M1051; with the
            // step left for the next frame the whole X trail lands one frame
            // late, 1 905 px a frame).
            "gRedXSpriteTemplate" => {
                let mut m = SpriteMachine::RedX {
                    timer: arg(1),
                    age: 0,
                    hidden: false,
                };
                if let SpriteMachine::RedX { timer, age, hidden } = &mut m {
                    let _ = red_x_step(timer, age, hidden);
                }
                m
            }
            // AnimMagentaHeart (battle_anim_effects_2.c:3083-3094):
            // destroyed on the 60th callback.
            "gMagentaHeartSpriteTemplate" => SpriteMachine::Fixed { total: 60, age: 0 },
            // AnimNeedleArmSpike_Step (battle_anim_effects_1.c:3758-3772):
            // data[0] = args[4] counts down, destroyed on the call after it
            // reaches 0.
            "gNeedleArmSpikeSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },
            // AnimSmallBubblePair_Step (battle_anim_water.c:789-798): the
            // data[7] = args[2] counter runs out on the (args[2] + 1)th call.
            "gSmallBubblePairSpriteTemplate" => SpriteMachine::Countdown { left: arg(2) },
            // AnimSparklingStars (battle_anim_effects_1.c:4173-4213):
            // data[0] = args[5] drives TranslateSpriteLinearFixedPoint into
            // the stored DestroyAnimSprite.
            "gSparklingStarsSpriteTemplate" => SpriteMachine::Countdown { left: arg(5) },
            // AnimBreathPuff (battle_anim_effects_2.c:2255-2279): data[0] = 52.
            "gBreathPuffSpriteTemplate" => SpriteMachine::Countdown { left: 52 },
            // AnimWavyMusicNotes (battle_anim_effects_1.c:5336-5383): the
            // note starts on the attacker's anchor and flies at the velocity
            // CalcVelocity derives from the target's anchor (x-offset factor
            // 40), dying when it leaves the screen.
            "gWavyMusicNotesSpriteTemplate" => {
                let from = self.anchor(ANIM_ATTACKER);
                let to = self.anchor(ANIM_TARGET);
                let (fx, fy) = (
                    from.coord_x(),
                    from.pic_offset_y(self.attacker_is_player),
                );
                let (tx, ty) = (to.coord_x(), to.pic_offset_y(self.target_is_player));
                let (vx, vy) = wavy_note_velocity(tx - fx, ty - fy, 40);
                SpriteMachine::MusicNote {
                    x: fx << 4,
                    y: fy << 4,
                    vx,
                    vy,
                }
            }
            // AnimParticleBurst: data[3] += 3/frame, destroyed past 120.
            "gRedHeartBurstSpriteTemplate" => SpriteMachine::Fixed { total: 41, age: 0 },
            // AnimSpriteOnMonPos users: destroyed when their anim table
            // ends (durations summed from the decomp ANIMCMD_FRAME delays).
            "gScratchSpriteTemplate" => SpriteMachine::Fixed { total: 20, age: 0 },
            "gToxicBubbleSpriteTemplate" => {
                SpriteMachine::Fixed { total: 21, age: 0 }
            }
            "gOctazookaSmokeSpriteTemplate" => SpriteMachine::Fixed { total: 16, age: 0 },
            "gBellSpriteTemplate" => SpriteMachine::Fixed { total: 106, age: 0 },
            "gOpeningEyeSpriteTemplate" => SpriteMachine::Fixed { total: 89, age: 0 },
            "gEclipsingOrbSpriteTemplate" => SpriteMachine::Fixed { total: 43, age: 0 },
            // Affine-terminated templates (durations summed from the decomp
            // AFFINEANIMCMD_FRAME delays, +1 for the end-observing step).
            "gIceCrystalHitLargeSpriteTemplate" | "gIceCrystalHitSmallSpriteTemplate" => SpriteMachine::Fixed { total: 17, age: 0 },
            "gPoisonBubbleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            "gLusterPurgeCircleSpriteTemplate" | "gPsychUpSpiralSpriteTemplate" => {
                SpriteMachine::Fixed { total: 121, age: 0 }
            }
            // AnimSpriteOnMonPos destroys the ring on the first callback after affineAnimEnded.
            "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate" => {
                let y = arg(1) + if arg(3) == 0 { 0 } else {
                    self.anchor(side).coord_y() - self.pic_offset_y_side(side)
                };
                SpriteMachine::AffineOnMon { init: (self.initial_x_offset(arg(0)) as i16, y as i16), store_destroy: false }
            }
            // AnimBowMon: args[0] picks the phase chain.  0 = Step1's
            // TranslateSpriteLinearById leg (data[0] = 6) then Step1_Callback's
            // four rotation frames (data[0] 0->4); 1 = Step2's four linear
            // frames straight into Step4; 2 = Step3 counting data[0] past 8
            // then Step3_Callback's three rotation frames; anything else is
            // Step4 on the first step.
            "gBowMonSpriteTemplate" => SpriteMachine::Fixed {
                total: match arg(0) {
                    0 => 13,
                    1 => 7,
                    2 => 13,
                    _ => 1,
                },
                age: 0,
            },
            // AnimAbsorptionOrb_Step: destroyed on the first step that finds
            // the args[3] countdown in data[0] already 0.
            "gAbsorptionOrbSpriteTemplate" => SpriteMachine::Countdown { left: arg(3) },
            // AnimRoarNoiseLine (_Init, :1005-1034): x/y sit on the attacker
            // (`GetBattlerSpriteCoord` + args[0..1]), args[2] picks the drift
            // (0 = up-right, 1 = down-right flipped, else straight right with
            // the sheet's second half), and an enemy attacker mirrors it.
            "gRoarNoiseLineSpriteTemplate" => {
                let mut vx = 0x280;
                let vy = match arg(2) {
                    0 => -0x280,
                    1 => 0x280,
                    _ => 0,
                };
                let mut hflip = false;
                if !self.attacker_is_player {
                    vx = -vx;
                    hflip = true;
                }
                self.last_sprite_variant = usize::from(arg(2) >= 2);
                self.last_sprite_flip = (hflip, arg(2) == 1);
                SpriteMachine::NoiseLine {
                    frac_x: 0,
                    frac_y: 0,
                    vx,
                    vy,
                    x2: 0,
                    y2: 0,
                    left: 14,
                }
            }
            // AnimGrantingStars (battle_anim_effects_1.c:4159-4171): the star
            // is moved to the *attacker's* own coords unless args[2] says
            // otherwise (`SetSpriteCoordsToAnimAttackerCoords`), takes args[0]
            // through `SetAnimSpriteInitialXOffset` and args[1] down, and then
            // walks `TranslateSpriteLinearFixedPoint` for `data[0]` = args[5]
            // calls with data[1]/data[2] = args[3]/args[4] (Cosmic Power's two
            // stars pass 0/32: they only rise) into the stored
            // `DestroyAnimSprite`.
            "gGrantingStarsSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let (vx, vy) = (arg(3), arg(4));
                let left = arg(5);
                // The creation frame's own `AnimateSprites` visit runs the
                // first of those calls (the init callback left
                // `TranslateSpriteLinearFixedPoint` installed and data[0] is
                // one shorter for it): folded in here, like `spawned`.
                let folded = !self.native_frame_open;
                let moved = folded && left > 0;
                let mut image = SpriteImage::new(template);
                if folded { image.advance(); }
                SpriteMachine::LinearFixedPoint {
                    image,
                    left: if moved { left - 1 } else { left },
                    vx,
                    vy,
                    acc_x: if moved { vx } else { 0 },
                    acc_y: if moved { vy } else { 0 },
                    swapped: folded && !moved,
                    x2: if moved { vx >> 8 } else { 0 },
                    y2: if moved { vy >> 8 } else { 0 },
                    init: (x0 as i16, arg(1) as i16),
                }
            }
            // AnimVoltTackleOrbSlide (battle_anim_electric.c:900-926): the orb
            // lands on the attacker's own coords, starts the sheet's second
            // affine anim and grows for 41 calls before sliding ±16px a call.
            "gVoltTackleOrbSlideSpriteTemplate" => {
                let start_x = self.anchor(ANIM_ATTACKER).coord_x();
                self.last_sprite_variant = 1; // StartSpriteAffineAnim(sprite, 1)
                SpriteMachine::VoltOrbSlide {
                    state: 0,
                    // The creation frame's own `AnimateSprites` visit is the
                    // first of the 41 growth calls: folded in.
                    gate: 1,
                    step: if self.attacker_is_player { 16 } else { -16 },
                    x: start_x,
                    start_x,
                }
            }
            // AnimSleepLetterZ (battle_anim_effects_1.c:4242-4273): the Z sits
            // on the attacker — args[0] to the right for a player attacker and
            // to the left for a foe's, args[1] down — with `data[3]` = ±1 the
            // drift's direction; a foe's copy also starts the mirrored affine
            // anim.  The creation frame's own call is the first of the 61
            // (data[0] += data[1] with data[1] still 0, so only the drift
            // accumulator moves): folded in.
            "gSleepLetterZSpriteTemplate" => {
                let (x0, drift) = if self.attacker_is_player {
                    (arg(0), 1)
                } else {
                    (-arg(0), -1)
                };
                if !self.attacker_is_player {
                    self.last_sprite_variant = 1;
                }
                SpriteMachine::SleepLetterZ {
                    rise: 0,
                    age: 1,
                    drift,
                    acc: drift * 2,
                    x2: 0,
                    y2: 0,
                    init: (x0 as i16, arg(1) as i16),
                }
            }
            // AnimYawnCloud (battle_anim_effects_3.c:3459-3486): the cloud
            // starts on the *attacker* and walks to the *target* — where
            // `Cmd_createsprite` planted it — over 64 calls, args[0] picking
            // the affine anim.  The creation frame's own call is the first of
            // the 66 (`data[0]` reads 1 from then on): folded in.
            "gYawnCloudSpriteTemplate" => {
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x(),
                    self.pic_offset_y_side(ANIM_ATTACKER),
                );
                let dest = (
                    self.anchor(side).coord_x(),
                    self.pic_offset_y_side(side),
                );
                self.last_sprite_variant = arg(0).clamp(0, 2) as usize;
                let step_x = ((dest.0 - start.0) << 4) / 64;
                let step_y = ((dest.1 - start.1) << 4) / 64;
                let acc_x = (start.0 << 4) + step_x;
                let acc_y = (start.1 << 4) + step_y;
                SpriteMachine::YawnCloud {
                    age: 1,
                    flash: 0,
                    count: 0,
                    acc_x,
                    acc_y,
                    step_x,
                    step_y,
                    x: acc_x >> 4,
                    y: acc_y >> 4,
                    y2: firered_data::trig::sin_scaled(8, 8),
                    hidden: false,
                    start: (start.0 as i16, start.1 as i16),
                    init: (
                        (start.0 - self.anchor(side).coord_x()) as i16,
                        (start.1 - self.pic_offset_y_side(side)) as i16,
                    ),
                }
            }
            // AnimWishStar (battle_anim_effects_3.c:2077-2113): the star enters
            // from the screen edge *opposite* the attacker at y = 0 — absolute
            // coordinates, so the placement the renderer wants is that edge
            // minus the anchor it hangs the sprite on.  The creation frame's own
            // call is the first of the 65/68 (`age` reads 1, `x2` one step in):
            // folded in, and no mini star falls on it (`age % 3 != 0`).
            "gWishStarSpriteTemplate" => {
                let mirrored = !self.attacker_is_player;
                let x = if mirrored { -16 } else { DISPLAY_WIDTH + 16 };
                let cx = self.anchor(side).coord_x();
                let cy = self.pic_offset_y_side(side);
                SpriteMachine::WishStar {
                    acc_x: 72,
                    acc_y: 16,
                    age: 1,
                    x2: if mirrored { 72 >> 4 } else { -(72 >> 4) },
                    y2: 0,
                    x,
                    y: 0,
                    mirrored,
                    init: ((x - cx) as i16, -cy as i16),
                    side,
                    tag: self.cur_tag,
                }
            }
            // AnimSludgeProjectile (battle_anim_poison.c:187-205): Sludge's
            // blob leaves the *attacker* — args[0]/args[1] through
            // `InitSpritePosToAnimAttacker(sprite, 1)`, so that battler's own
            // X_2/Y_PIC_OFFSET, whatever side the script's createsprite named —
            // for the target's own centre, at args[2] frames a flight and
            // arcing by `data[5]` = -30 (upward): `InitAnimArcTranslation` +
            // `TranslateAnimHorizontalArc`, the pair AnimThrowProjectile drives.
            // args[3] == 0 also asks for the sheet's *third* animation
            // (`StartSpriteAnim(sprite, 2)`) — a table the ROM's template
            // overruns, the port keeps the first variant.
            "gSludgeProjectileSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x(),
                    self.pic_offset_y_side(ANIM_TARGET),
                );
                SpriteMachine::ArcFlight(ArcFlight::new(
                    arg(2),
                    (x0 as i16, arg(1) as i16),
                    start,
                    dest,
                    -30,
                ))
            }
            // AnimRockTomb / _Step (battle_anim_rock.c:715-744): ROCK TOMB's
            // four rocks.  `Cmd_createsprite` plants each on the target's own
            // `X_2`/`Y_PIC_OFFSET` (src/battle_anim.c:397-400), the callback
            // adds only args[0] (`x2`) — args[1] is the parabola's *base*
            // (`data[2]`), so the sprite's own y stays on the picture offset —
            // and args[2] is the launch speed with args[4] the anim frame
            // (`StartSpriteAnim`, 0 in all four calls: the port's first
            // variant, which the renderer already picks).  The creation frame
            // runs the first step (`CreateSpriteAndAnimate`'s chained
            // `AnimateSprite` — the ROM's own `gSprites` dump has `data[0]`
            // 4, `data[3]` -61 and `y2 = args[1] - args[2]` on it), so the
            // state below starts one call in.
            "gRockTombRockSpriteTemplate" => {
                let base = arg(1);
                let mut acc = -arg(2);
                let y2 = base + acc;
                acc += 3;
                if acc > 0 {
                    acc = 0;
                }
                SpriteMachine::RockTomb {
                    base,
                    acc,
                    accel: 4,
                    hold: arg(3),
                    y2,
                    init: (arg(0) as i16, 0),
                }
            }
            other => {
                let _ = other;
                self.last_sprite_default = true;
                SpriteMachine::Fixed {
                    total: self.fallback_lifetime(template, true),
                    age: 0,
                }
            }
        }
    }

    fn cmd_createvisualtask(&mut self, cmd: &AnimCmd) {
        self.current_task_priority=cmd.arg(1) as u8;
        let name = cmd.args()[0].sym().unwrap_or("").to_string();
        let argv: Vec<i32> = cmd.args()[2..].iter().map(|o| o.num()).collect();
        let arg = |i: usize| argv.get(i).copied().unwrap_or(0);
        if self.castform_task(&name,arg(0)) {return;}
        if matches!(name.as_str(), "AnimTask_SafariOrGhost_DecideAnimSides" | "AnimTask_LoadBaitGfx" | "AnimTask_FreeBaitGfx" | "AnimTask_SafariGetReaction") {
            for (slot, value) in self.args.iter_mut().zip(&argv) {*slot = *value as i16 as i32;}
            match name.as_str() {
                "AnimTask_SafariOrGhost_DecideAnimSides" => {
                    if let Some((actor, target)) = match arg(0) as i16 {0 => Some((0,1)), 1 => Some((1,0)), _ => None} {
                        self.attacker_is_player = actor == 0;
                        self.target_is_player = target == 0;
                        if let Some(participants) = self.double_participants.as_mut() {participants.0 = actor; participants.1 = target;}
                    }
                }
                "AnimTask_LoadBaitGfx" => {
                    let state = self.safari.get_or_insert_with(|| safari::State::new(0));
                    state.bait_loaded = true; state.bait_loads += 1;
                    self.cur_tag = 10269;
                }
                "AnimTask_FreeBaitGfx" => {
                    let state = self.safari.get_or_insert_with(|| safari::State::new(0));
                    state.bait_loaded = false; state.bait_frees += 1;
                }
                _ => {self.args[7] = i32::from(self.safari.as_ref().map_or(0, |state| state.reaction));}
            }
            self.spawn_log.push(SpawnRecord {kind:"task",name,default_lifetime:false});
            self.pc += 1; return;
        }
        if self.trainer_ball.is_some() {
            match name.as_str() {
                "AnimTask_LoadBallGfx" | "AnimTask_FreeBallGfx" | "AnimTask_IsBallBlockedByTrainerOrDodged" => {
                    let ball = self.trainer_ball.as_mut().unwrap();
                    match name.as_str() {
                        "AnimTask_LoadBallGfx" => {ball.loaded = true; ball.loads += 1;},
                        "AnimTask_FreeBallGfx" => {ball.loaded = false; ball.frees += 1;},
                        _ => {self.args[7] = -1;},
                    }
                    self.spawn_log.push(SpawnRecord {kind:"task",name,default_lifetime:false});
                    self.pc += 1; return;
                }
                "AnimTask_ThrowBall" => {
                    let target = self.anchor(ANIM_TARGET);
                    let coordinates = [target.coord_x() as u8, target.coord_y() as u8];
                    let ball = self.trainer_ball.as_mut().unwrap();
                    assert!(ball.loaded, "ball sprite requires its real graphics owner");
                    ball.sprite = Some(ball_throw::Sprite::new(coordinates));
                    self.push_task(&name, (TaskMachine::TrainerBallWait, 0), false);
                    self.pc += 1; return;
                }
                _ => {},
            }
        }
        if name == "AnimTask_Conversion2AlphaBlend" {
            let mut alpha = conversion2::Alpha::default();
            if let Some((eva,evb)) = alpha.step() {
                self.blend_eva = Some(eva); self.blend_evb = Some(evb);
            }
            // Cmd_createvisualtask invokes the callback now; CB2 RunTasks
            // performs its next call, with the real priority and visual count.
            self.push_task(&name, (TaskMachine::Conversion2Alpha(alpha), 0), false);
            self.pc += 1; return;
        }
        if name == "SoundTask_PlaySE1WithPanning" || name == "SoundTask_PlaySE2WithPanning" {
            // Both helpers start the song on its table player, pan the named
            // SE player, and immediately call DestroyAnimVisualTask.
            let song = arg(0) as u16;
            self.play_se(i32::from(song), self.frame);
            let channel = if name == "SoundTask_PlaySE1WithPanning" { 1 } else { 2 };
            let pan = if firered_data::sfx::se_for(song).is_some_and(|se| se.player == channel) {
                self.adjust_pan(i32::from(arg(1) as i8))
            } else { 0 };
            self.sfx_log.push(SfxEvent { frame: self.frame, song: i32::from(song), pan });
            self.spawn_log.push(SpawnRecord { kind: "task", name, default_lifetime: false });
            self.pc += 1;
            return;
        }
        if name == "AnimTask_GetReturnPowerLevel" || name == "AnimTask_GetFrustrationPowerLevel" {
            let value = self.friendship[self.attacker_slot()];
            self.args[ARG_RET_ID] = if name == "AnimTask_GetReturnPowerLevel" {
                match value { 0..=60 => 0, 61..=91 => 1, 92..=200 => 2, 201..=255 => 3 }
            } else {
                match value { 0..=30 => 0, 31..=100 => 1, 101..=200 => 2, 201..=255 => 3 }
            };
            self.spawn_log.push(SpawnRecord { kind: "task", name, default_lifetime: false });
            self.pc += 1;
            return;
        }
        if name == "AnimTask_TraceMonBlended" {
            let actor = self.shake_slot(ShakeKind::Mon, arg(0)).filter(|&id| self.battler_visible[id]);
            let trace = mon_trace::MonTrace::new(arg(0), actor, arg(1), arg(2), arg(3));
            self.push_task(&name, (TaskMachine::MonTrace(trace), 0), false);
            self.pc += 1;
            return;
        }
        if name=="AnimTask_Minimize" {
            let actor=self.attacker_slot();let delta=self.picture_y_delta(actor,false);
            let mut view=MinimizeAnimation {actor,matrix:256,clones:Vec::new(),phase:0,counter:0,cycles:0,born:0,height:64-delta*2,base_subpriority:[30,40,20,50][actor]};
            // Ordinary move controller (CB1) creates it before CB2 RunTasks.
            view.step(&mut self.battlers[actor]);self.minimize=Some(view);
            self.push_task(&name,(TaskMachine::Minimize,0),false);self.pc+=1;return;
        }
        if name=="AnimTask_StatsChange" {
            let arg=self.battle_animation_arg;
            let (down,sharp,stat)=match arg {
                55..=58=>(matches!(arg,57|58),matches!(arg,56|58),255),
                15..=21|22..=28|39..=45|46..=52=>{
                    let (down,sharp,start)=if arg>=46 {(true,true,46)} else if arg>=39 {(false,true,39)} else if arg>=22 {(true,false,22)} else {(false,false,15)};
                    let stat=match arg-start {0=>0,1=>1,2=>3,3=>5,4=>6,5=>2,_=>4};(down,sharp,stat)
                }
                _=>{self.pc+=1;return;},
            };
            self.args[0]=i32::from(down);self.args[1]=stat as i32;self.args[2]=0;self.args[3]=0;self.args[4]=i32::from(sharp);
            let actor=self.attacker_slot();let partner=actor^2;
            let higher_partner=(self.double_participants.is_some() && matches!(actor,0|3) && self.battler_visible[partner]).then_some(partner);
            self.stat_change=Some(StatChangeMask {actor,higher_partner,down,stat,sharp,enabled:false,scroll:[0,0],alpha:0});
            // General scripts run in priority-10 Task_ClearBitWhenBattleTableAnimDone.
            // The new priority-5 task was inserted before that task, so Step1
            // first runs on the following frame (after immediate Init).
            self.push_task(&name,(TaskMachine::StatsChange {phase:1,counter:0,held:0},0),false);
            self.pc+=1;return;
        }
        if name=="AnimTask_StartSlidingBg" {
            let reverse=arg(2)!=0 && self.attacker_slot()&1!=0;
            let mut velocity=[arg(0) as i16,arg(1) as i16];
            if reverse {velocity=velocity.map(i16::wrapping_neg);}
            for i in 0..4 {self.args[i]=arg(i);}
            self.args[0]=velocity[0] as i32;self.args[1]=velocity[1] as i32;
            self.bg_small_screen=true;
            // Init creates a normal priority-5 task; both scripts' init
            // priorities (2/5) insert its first callback later in RunTasks.
            let mut accumulator=[0i16;2];
            for axis in 0..2 {accumulator[axis]=velocity[axis]&255;self.bg_scroll[axis]=self.bg_scroll[axis].wrapping_add(velocity[axis]>>8);}
            if self.args[7] as i16==arg(3) as i16 {self.bg_scroll=[0;2];self.bg_small_screen=false;}
            else {
                self.current_task_priority=5;
                self.push_task(&name,(TaskMachine::SlidingBg {velocity,accumulator,stop:arg(3) as i16},0),false);
                self.visual_tasks.last_mut().unwrap().counted=false;
            }
            self.pc+=1;return;
        }
        if name=="AnimTask_SetPsychicBackground" || name=="AnimTask_FadeScreenToWhite" {
            // Init removes the visual count, but the normal priority task
            // survives. Account for its first RunTasks callback on birth.
            if (self.args[7] as u16)!=0xFFFF {
                self.push_task(&name,(TaskMachine::PsychicPalette {counter:1,rotate_base:name=="AnimTask_FadeScreenToWhite"},0),false);
                self.visual_tasks.last_mut().unwrap().counted=false;
            }
            self.pc+=1;return;
        }
        if name == "AnimTask_RolePlaySilhouette" {
            let id = self.attacker_slot();
            let species = self.species_at(self.battler_slot_of(ANIM_TARGET)).to_string();
            let back = id & 1 == 0;
            let (coords, _) = firered_data::battle_bg::mon_coords(&species);
            self.role_play = Some(RolePlaySilhouette { species, back,
                x: self.battlers[id].coord_x() + if back { -20 } else { 20 },
                y: self.battlers[id].coord_y() + if back {coords.back_y as i32} else {coords.front_y as i32},
                priority: if self.mon_bg_copies.iter().flatten().any(|copy|copy.id==id) || id == 0 || id == 3 {2} else {1}, alpha: 0,
                x_scale: 256, y_scale: 256, double_size: false });
            self.blend_eva = Some(0); self.blend_evb = Some(16);
            self.push_task(&name,(TaskMachine::RolePlay {phase:0,counter:0,distortions:0},0),false);
            self.pc += 1; return;
        }
        if name == "AnimTask_SkillSwap" {
            let role = if arg(0) == 1 { ANIM_TARGET } else { ANIM_ATTACKER };
            let destination = if role == ANIM_TARGET { ANIM_ATTACKER } else { ANIM_TARGET };
            let edge = |side| {
                let (width, height) = self.mon_pic_size_side(side);
                let anchor = self.anchor(side);
                let y = self.pic_offset_y_side(side);
                if role == ANIM_TARGET { (anchor.coord_x()-width/2+8, y-height/2+8) }
                else { (anchor.coord_x()+width/2-8, y+height/2-8) }
            };
            let origin = (self.anchor(role).coord_x(), self.pic_offset_y_side(role));
            self.push_task(&name, (TaskMachine::SkillSwap { counter: 6, emitted: 0, tail: false,
                role, start: edge(role), dest: edge(destination), origin,
                amplitude: if role == ANIM_TARGET { -10 } else { 10 } }, 0), false);
            self.pc += 1;
            return;
        }
        if name=="AnimTask_MonToSubstitute" {
            self.push_task(&name,(TaskMachine::MonToSubstitute {phase:0,count:0,xscale:256,yscale:256,velocity:0},0),false);
            self.pc+=1;return;
        }
        if name=="AnimTask_SubstituteFadeToInvisible" {
            self.push_task(&name,(TaskMachine::SubstituteFade {state:0,counter:0,amount:0},0),false);
            self.pc+=1;return;
        }
        if name=="AnimTask_SwapMonSpriteToFromSubstitute" {
            self.push_task(&name,(TaskMachine::SubstituteSwap {state:0,load_mon:arg(0)!=0,player:self.attacker_is_player},0),false);
            self.pc+=1;return;
        }
        // ── the animations' own cries (M554, src/battle_anim_sound_tasks.c) ──
        let cry = |this: &mut Self, mode: firered_data::cries::CryMode, side: i32| {
            let cue = CryCue { frame: this.frame, mode, side };
            this.cry_log.push(cue);
        };
        if name == "SoundTask_PlayCryHighPitch" {
            // `SongTask_PlayCryHighPitch` for the move's target battler
            // (src/battle_anim_sound_tasks.c:126-156; the high-pitched mode
            // is Howl's).
            cry(self, firered_data::cries::CryMode::HighPitch, arg(0));
            let task = (TaskMachine::Fixed { total: 1, age: 0 }, 1);
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }
        if name == "SoundTask_PlayDoubleCry" {
            // `SoundTask_PlayDoubleCry`: mode 1 now, mode 2 once the first
            // cry is done (Roar / Growl, src/battle_anim_sound_tasks.c:158-230).
            let growl = arg(1) == DOUBLE_CRY_GROWL; // 255 = growl, 2 = roar
            let side = arg(0);
            cry(
                self,
                if growl { firered_data::cries::CryMode::Growl1 } else { firered_data::cries::CryMode::Roar1 },
                side,
            );
            let second = CryCue {
                frame: self.frame + CRY_HOLD_FRAMES,
                mode: if growl { firered_data::cries::CryMode::Growl2 } else { firered_data::cries::CryMode::Roar2 },
                side,
            };
            self.pending_cries.push((second.frame, second));
            let task = (
                TaskMachine::Fixed { total: CRY_HOLD_FRAMES, age: 0 },
                CRY_HOLD_FRAMES,
            );
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }
        if name == "SoundTask_PlayCryWithEcho" {
            // `SoundTask_PlayCryWithEcho` (Hyper Voice): the reversed-sample
            // echo, then its tail once the first cry is done
            // (src/battle_anim_sound_tasks.c:240-300).
            cry(self, firered_data::cries::CryMode::EchoStart, 0);
            let second = CryCue {
                frame: self.frame + CRY_HOLD_FRAMES,
                mode: firered_data::cries::CryMode::EchoEnd,
                side: 0,
            };
            self.pending_cries.push((second.frame, second));
            let task = (
                TaskMachine::Fixed { total: CRY_HOLD_FRAMES, age: 0 },
                CRY_HOLD_FRAMES,
            );
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }
        if name == "SoundTask_WaitForCry" {
            // `SoundTask_WaitForCry`: two frames of slack, then it destroys
            // itself once `IsCryPlaying()` goes false
            // (src/battle_anim_sound_tasks.c:228-233), so the script's
            // `waitforvisualfinish` waits the cry out. The port's anim layer
            // cannot poll the cry player, so it stands in with a fixed wait —
            // and with no wait at all when this animation asked for no cry
            // (`IsCryPlaying` is then false by construction).
            let spilled = !self.cry_log.is_empty() || !self.pending_cries.is_empty();
            let total = if spilled { CRY_HOLD_FRAMES } else { 2 };
            let task = (TaskMachine::Fixed { total, age: 0 }, total);
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }

        self.last_task_default = false;
        let task = if name == "AnimTask_Splash" {
            // `AnimTask_Splash` (see `SplashMon`): `argv` is
            // `[animBattler, hops]`.  A zero hop count destroys the task inside
            // its own init.  The body's first call is the creation frame's
            // `RunTasks` pass — the same "init + the frame's task pass" pair
            // the shake tasks get, only here the init does not call it itself —
            // so the port runs that one call here and the pushed task carries
            // the rest of the hop's 38-frame cycle.
            if arg(1) == 0 {
                self.pc += 1;
                return;
            }
            let slot = self.shake_slot(ShakeKind::Mon, arg(0));
            let mut splash = SplashMon::new(slot, arg(1));
            let lifetime = splash.lifetime();
            splash.step(&mut self.shakes);
            (TaskMachine::Splash(splash), lifetime)
        } else if name == "AnimTask_SmokescreenImpact" {
            // `AnimTask_SmokescreenImpact` (src/battle_anim_effects_3.c:
            // 1199-1207): the init hands `SmokescreenImpact` the target's
            // centre +8/+8 (four sixteen-by-sixteen quadrants, +/-16 apart,
            // each playing the template's three four-frame steps) and destroys
            // the task in the same callback — it never holds a
            // `waitforvisualfinish`, which is why SMOKESCREEN's script can
            // `delay 2` straight past it.  Those quadrants are **not** in
            // `gAnimVisualTaskCount` (the ROM makes them with `CreateSprite`,
            // not `Cmd_createsprite`), and their sheet is one of the on-demand
            // compressed ones outside `gBattleAnimPicTable`, so the port's
            // asset table has no tiles for them: spawning them today would
            // paint four placeholder motes for thirteen frames (M1020 measured
            // +152 px on the move) and change nothing else.  They are the
            // sprite pipeline's follow-up (docs/regression-m1020/notes.md §3.3);
            // the task's own half — the
            // count nets to zero where the script spawns it — is what this arm
            // restores.
            self.pc += 1;
            return;
        } else if name == "AnimTask_AnimateGustTornadoPalette" {
            let mut cycle = gust::PaletteCycle { delay: arg(0) as u16, counter: 0, remaining: arg(1) as u16 };
            if self.main_move_controller && !self.native_frame_open && !cycle.step(&mut self.gust_palette_rotation) {
                self.pc += 1;
                return;
            }
            (TaskMachine::GustPalette(cycle), arg(1) as u16 as u32)
        } else if name == "AnimTask_HorizontalShake" {
            // AnimTask_HorizontalShake (battle_anim_ground.c:555-640): the
            // target is args[0] — 5 the terrain, 4 every visible battler, 0-3
            // one battler — and the amplitude is args[1] + 3 pixels, or
            // `gAnimMovePower / 10 + 3` when the script passes 0.  A single
            // battler whose sprite `GetAnimBattlerSpriteId` cannot find (the
            // partner ids 2/3, with no partner in a single battle) destroys
            // the task on the spot, so nothing is pushed at all.
            let kind = match arg(0) {
                5 => Some(HShakeKind::Terrain),
                4 => Some(HShakeKind::Battlers { all: true, side: ANIM_TARGET }),
                0 | 1 => Some(HShakeKind::Battlers { all: false, side: arg(0) }),
                _ => None,
            };
            let Some(kind) = kind else {
                self.pc += 1;
                return;
            };
            let amplitude = if arg(1) != 0 {
                arg(1) + 3
            } else {
                (self.move_power as i32 / 10) + 3
            };
            let mut shake = HorizontalShake::new(kind, self.cpu_terrain_x(), amplitude, arg(2));
            let lifetime = shake.lifetime();
            // A Main script creates the task in CB1. In a combined tick the
            // first CB2 RunTasks pass is the creation frame's ++tDelay.
            if self.main_move_controller && !self.native_frame_open { shake.delay = 1; }
            (TaskMachine::HorizontalShake(shake), lifetime)
        } else if name == "AnimTask_ShakeBattleTerrain" {
            // `AnimTask_ShakeBattleTerrain` (see `ShakeBattleTerrain`):
            // `argv` is `[xOffset, yOffset, numShakes, shakeDelay]`.  Its init
            // ends with its own `gTasks[taskId].func(taskId)` call, and the
            // frame's own task pass runs the task once more — the shake
            // family's pair, so the creation frame is where the first toggle
            // lands (`AnimTask_HorizontalShake`'s init has no such call, which
            // is why its own arm does not step here).
            let mut terrain = ShakeBattleTerrain::new(&argv);
            let lifetime = terrain.lifetime();
            let alive = terrain.step();
            if !alive {
                self.pc += 1;
                return;
            }
            (TaskMachine::ShakeBattleTerrain(terrain), lifetime)
        } else if name == "AnimTask_RotateMonToSideAndRestore"
            || name == "AnimTask_RotateMonSpriteToSide"
        {
            // The two `RotateMon*` inits (see `RotateMonToSide`): `argv` is
            // `[frames, rotation, animBattler, mode]` and the body is shared.
            // Neither init calls it, but the frame's own task pass runs it (the
            // freshly created task is already on `gTasks` when `RunTasks` walks
            // the list), and here that first call is not a no-op — it is the one
            // that writes the opening rotation — so the port runs it here.  What
            // the two keep apart is `data[7]`: `...AndRestore` hard-wires it to
            // 1 (its own mirror of `args[1]` is what its negation rides), the
            // sprite-to-side init takes it from the named battler's side — the
            // same two signs either way, and the switch for the y compensation.
            let side = arg(2);
            let slot = self.shake_slot(ShakeKind::Mon, side);
            let side_is_player = if side == ANIM_ATTACKER {
                self.attacker_is_player
            } else {
                self.target_is_player
            };
            let mut rot = if name == "AnimTask_RotateMonToSideAndRestore" {
                RotateMonToSide::and_restore(&argv, slot, side_is_player)
            } else {
                RotateMonToSide::to_side(&argv, slot, side_is_player)
            };
            let lifetime = rot.lifetime();
            let alive = rot.step(&mut self.shakes, &mut self.sprite_rot);
            if !alive {
                self.pc += 1;
                return;
            }
            (TaskMachine::RotateMonToSide(rot), lifetime)
        } else if name == "AnimTask_ElectricBolt" {
            let mut bolt = ElectricBolt {
                state: 0, x: argv.first().copied().unwrap_or(0) as i16,
                y: (self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET) + argv.get(1).copied().unwrap_or(0)) as i16,
                wide: argv.get(2).copied().unwrap_or(0) != 0,
            };
            // In split Main, RunTasks will still execute the new task this CB2.
            if !self.native_frame_open { bolt.step(&mut self.sprites); }
            (TaskMachine::ElectricBolt(bolt), 10)
        } else if name.starts_with("AnimTask_ShakeMon") {
            // The three shake tasks (see `ShakeKind`): the name picks the
            // wave, `argv` is the script's own operand list starting at the
            // anim battler — `[side, amp_x, amp_y, repeats, delay]`.
            let kind = if name == "AnimTask_ShakeMonInPlace" {
                ShakeKind::InPlace
            } else if name == "AnimTask_ShakeMon2" {
                ShakeKind::Mon2
            } else {
                ShakeKind::Mon
            };
            let slot = self.shake_slot(kind, arg(0));
            let mut a = [0i32; 8];
            for (i, v) in argv.iter().take(8).enumerate() {
                a[i] = *v;
            }
            // Both absolute shake initializers overwrite gSprites[id].x2/y2,
            // including the foot offset left by an active scaling task.
            if let Some(id) = slot.filter(|_| !matches!(kind, ShakeKind::InPlace)) {
                self.battlers[id].x2 = 0;
                self.battlers[id].y2 = 0;
            }
            let mut shake = ShakeMon::new(kind, slot, &a, &mut self.shakes);
            // `ShakeMon::new` ran the init and its own `func(taskId)` call;
            // the frame's `RunTasks` pass then runs the task once more (the
            // battle's own callback goes first in `AgbMain`'s loop), so on the
            // creation frame the body runs *twice*.  M1017's probe read that
            // off the ROM: the half wave's opening +amp is already gone by the
            // end of the frame it was written in.  A task the first call
            // destroyed (`repeats` 1, ShakeMonInPlace's ending half step, a
            // side with no sprite) is never pushed — the init's write is all
            // it ever does, and for the two absolute kinds that write is
            // already back to 0.
            // The visible OBJ uses what BuildOamBuffer saw between the init
            // and RunTasks. A battler copied onto BG follows the later write.
            if let Some(id) = slot.filter(|&id| matches!(kind, ShakeKind::Mon)
                && !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == id)) {
                self.queued_task_oam[id] = Some(self.shakes[id]);
            }
            let alive = !shake.dead && (self.native_frame_open || shake.step(&mut self.shakes));
            self.fx_log.push(FxEvent {
                frame: self.frame,
                kind: FxKind::ShakeMon {
                    side: shake.slot.map(|s| s as u8).unwrap_or(u8::MAX),
                    amp_x: shake.amp_x as i16,
                    amp_y: shake.amp_y as i16,
                    on: alive,
                },
            });
            if !alive {
                self.pc += 1;
                return;
            }
            let lifetime = 2 + shake.data1.max(0) as u32 * (shake.data2.max(0) as u32 + 1);
            (TaskMachine::Shake(shake), lifetime)
        } else if name.starts_with("AnimTask_BlendColorCycle") {
            // Init ran Begin(0→target) and set tRestoreBlend; the loop
            // begins the remaining cycles, the last one targeting 0.
            // `BlendColorCycle` unpacks args[0] itself and hands
            // args[1]/args[3]/args[4]/args[5] over as the fade's own
            // (battle_anim_normal.c:434-445).
            let cycles = arg(2).max(0) as u32;
            let attacker = self.battler_slot_of(ANIM_ATTACKER);
            let target = self.battler_slot_of(ANIM_TARGET);
            begin_script_fade(
                &mut self.palette_fade,
                arg(0),
                arg(1),
                0,
                arg(4),
                arg(5),
                attacker,
                target,
                self.double_participants.is_some(),
            );
            (
                TaskMachine::ColorCycle {
                    cycles_left: cycles.saturating_sub(1),
                    restore: true,
                    initial: arg(3),
                    target: arg(4),
                    delay: arg(1),
                    selector: arg(0),
                    color: arg(5),
                },
                0,
            )
        } else if name == "AnimTask_BlendBattleAnimPal" {
            let mut mask = self.selected_palette_mask(arg(0));
            for (bit,id) in [(7,0),(8,2),(9,1),(10,3)] {
                if self.visible_anim_battler(id) && arg(0)&(1<<bit)!=0 {mask|=1<<(16+id);}
            }
            let mut task = battle_palette::BattlePaletteTask {
                mask, delay: arg(1) as u16, counter: 0, amount: arg(2) as i16,
                target: arg(3) as i16, color: rgb555_target(arg(4)),
            };
            // StartBlendAnimSpriteColor calls Step2 immediately. The CB2
            // pass visits surviving tasks in priority and insertion order.
            if !task.step(&mut self.bg_palette_blend, &mut self.mon_palette_blend,
                          &self.raw_bg_base, &mut self.raw_bg_faded) {
                self.pc += 1;
                return;
            }
            (TaskMachine::BattlePal(task),0)
        } else if name == "AnimTask_BlendBattleAnimPalExclude"
            || name == "AnimTask_BlendParticle"
        {
            // AnimTask_BlendSpriteColor_Step2: one blendY step per
            // delay+1 frames (first step chained at init), destroyed on
            // the step finding y == target: a1 + |a3−a2|×(a1+1).  All three
            // inits funnel into `StartBlendAnimSpriteColor`, which reads
            // args[1..4] as delay/start/end/colour.
            let delay = arg(1).max(0) as u32;
            let steps = (arg(3) - arg(2)).abs().max(0) as u32;
            (TaskMachine::Fixed { total: arg(1).max(0) as u32 + steps * (delay + 1), age: 0 }, steps * (delay + 1))
        } else if matches!(name.as_str(), "AnimTask_MetallicShine" | "AnimTask_StatusClearedEffect" | "AnimTask_CreateSurfWave") {
            if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
                // Cmd_createvisualtask increments its count only after the
                // initializer finishes decompressing and uploading BG1.
                self.sound_paused_through = self.frame + 2;
                self.video_work = Some(VideoWork::LoadWindow { resume: self.frame + 2 });
                return;
            }
            self.video_work = None;
            let actor = self.attacker_slot();
            if name == "AnimTask_CreateSurfWave" {
                self.video_work = Some(VideoWork::FinishWaveLoad { frame: self.frame });
                self.surf = Some(SurfWave { opponent: actor & 1 != 0, muddy: arg(0) != 0, age: 0 });
                (TaskMachine::SurfWave, 139)
            } else if name == "AnimTask_StatusClearedEffect" {
                let partner = actor ^ 2;
                self.cure = Some(CureBubbles {
                    actor,
                    partner: (arg(0) != 0 && self.double_participants.is_some()
                        && self.battler_visible[partner]).then_some(partner),
                    age: u8::from(self.main_move_controller && !self.native_frame_open),
                });
                (TaskMachine::CureBubbles, 90)
            } else {
                let partner = actor ^ 2;
                let higher_partner = (self.double_participants.is_some() && matches!(actor, 0 | 3)
                    && self.battler_visible[partner]).then_some(partner);
                self.gray[actor] = arg(1) == 0;
                self.mon_palette_blend[actor] = (arg(1) != 0).then(|| (11, rgb555_target(arg(2))));
                self.metal = Some(MetallicShine {
                    actor, higher_partner, restore: arg(0) == 0,
                    age: u8::from(self.main_move_controller && !self.native_frame_open),
                    origin: (96 - self.battlers[actor].coord_x(),
                        32 - self.battlers[actor].pic_offset_y_default_of(self.species_at(actor), actor & 1 == 0)),
                });
                (TaskMachine::MetallicShine, 96)
            }
        } else if name == "AnimTask_ShakeTargetBasedOnMovePowerOrDmg" {
            // AnimTask_ShakeTargetBasedOnMovePowerOrDmg_Step mirrors the
            // target once every args[1]+1 frames and destroys itself on the
            // args[2]th mirror.  (The mirror count itself — move power or
            // damage / 12 clamped to 16 — only scales, never times.)
            let per = arg(1).max(0) as u32 + 1;
            let total = arg(2).max(0) as u32 * per;
            (TaskMachine::Fixed { total, age: 0 }, total)
        } else if name == "AnimTask_ShakeTargetInPattern" {
            // AnimTask_ShakeTargetInPattern: tShakeNum counts one shake a
            // frame and the args[0]th shake destroys the task.
            let total = arg(0).max(0) as u32;
            (TaskMachine::Fixed { total, age: 0 }, total)
        } else if let Some(program) = battler_affine::Program::for_task(&name) {
            let id = self.battler_slot_of(if name == "AnimTask_StretchTargetUp" { ANIM_TARGET } else { ANIM_ATTACKER });
            if program.shake { self.shakes[id][0] = 4; }
            let mut task = battler_affine::Scaling::new(id, 64 - 2 * self.picture_y_delta(id, false), program);
            // The first CB1 write can coincide with a shake. This display
            // still uses the OAM built before either initializer ran.
            if self.native_frame_open && self.scaling_oam[id].is_none() {
                self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                    &self.battlers[id], self.picture_matrix[id], self.shakes[id]));
            }
            self.picture_matrix[id] = Some((256, 0, 0, 256));
            if self.main_move_controller && !self.native_frame_open {
                self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                    &self.battlers[id], self.picture_matrix[id], self.shakes[id]));
                task.step(&mut self.battlers[id], &mut self.picture_matrix[id], &mut self.shakes[id]);
            }
            (TaskMachine::BattlerAffine(task), 0)
        } else if name == "AnimTask_DeepInhale" {
            // sDeepInhaleAffineAnimCmds: 4 + 16 + 4 + 24 + 16 = 64 frames of
            // affine anim, then the end-observing step destroys the task.
            (TaskMachine::Fixed { total: 65, age: 0 }, 65)
        } else if name == "AnimTask_WindUpLunge" {
            // AnimTask_WindUpLunge_Step1 winds up for args[3] frames, Step2
            // waits args[4] more before running the args[6]-frame lunge.
            let total = arg(3).max(0) as u32 + arg(4).max(0) as u32 + arg(6).max(0) as u32;
            (TaskMachine::Fixed { total, age: 0 }, total)
        } else if name == "AnimTask_PainSplitMovement" {
            // AnimTask_PainSplitMovement: the first step faces the mon, the
            // following ones wait for data[1] to reach 13.
            (TaskMachine::Fixed { total: 14, age: 0 }, 14)
        } else if name == "AnimTask_MoveSeismicTossBg" {
            // AnimTask_MoveSeismicTossBg: data[0] counts to 120 before the
            // task toggles the bg mode back and dies.
            (TaskMachine::Fixed { total: 121, age: 0 }, 121)
        } else if name == "AnimTask_HardwarePaletteFade" {
            // BeginHardwarePaletteFade(args[0..5]) — only delay/y/targetY
            // matter for the task's own lifetime.
            if self.hw_fade.is_none_or(|f| !f.active) {
                self.hw_fade = Some(HwFade::begin(arg(1), arg(2), arg(3)));
            }
            (TaskMachine::HardwareFade, 0)
        } else if name == "AnimTask_SlideOffScreen" {
            // battle_anim_mon_movement.c:626-672.  args[0] names the battler
            // (ANIM_ATK_PARTNER / ANIM_DEF_PARTNER need a visible partner —
            // a single battle has none — and anything else is invalid; both
            // destroy the task inside the init, so nothing queues).
            // data[1] = (target is not the player) ? args[1] : -args[1].
            match self.anchor_side_of(arg(0)) {
                Some(side) => {
                    let speed = if self.target_is_player { -arg(1) } else { arg(1) };
                    (TaskMachine::SlideOffScreen { side, speed }, 0)
                }
                None => {
                    self.pc += 1;
                    return;
                }
            }
        } else if name == "AnimTask_VoltTackleBolt" {
            // src/battle_anim_electric.c:985-1010 (case 0): the head starts
            // at the attacker's (or by args[0], the target's) anchor edge and
            // runs to the far side of the other one.
            let sign = if self.attacker_is_player { 1 } else { -1 };
            let (a, t) = (
                *self.anchor(ANIM_ATTACKER),
                *self.anchor(ANIM_TARGET),
            );
            let (x3, x4, x5, x6) = match arg(0) {
                0 => (
                    a.coord_x(),
                    sign * 128 + 120,
                    a.pic_offset_y(self.attacker_is_player),
                    0,
                ),
                4 => (
                    120 - sign * 128,
                    t.coord_x() - sign * 32,
                    t.pic_offset_y(self.target_is_player),
                    0,
                ),
                n => {
                    let mut p = if n & 1 != 0 { 256 } else { -16 };
                    let mut q = if n & 1 != 0 { -16 } else { 256 };
                    let y = if sign == 1 {
                        80 - n * 10
                    } else {
                        std::mem::swap(&mut p, &mut q);
                        n * 10 + 40
                    };
                    (p, q, y, 0)
                }
            };
            let (sign, x6) = if x3 < x4 { (1, x6) } else { (-1, 3) };
            (
                TaskMachine::VoltTackleBolt {
                    state: 1,
                    sign,
                    gate: 0,
                    x3,
                    x4,
                    x5,
                    x6,
                },
                0,
            )
        } else if name == "AnimTask_AttackerStretchAndDisappear" {
            // PrepareAffineAnimInTaskData + RunAffineAnimFromTaskData:
            // sStretchAttackerAffineAnimCmds is 8 frames (+1 for the step
            // that observes the end).
            (TaskMachine::Fixed { total: 9, age: 0 }, 9)
        } else if name == "AnimTask_SlackOffSquish" {
            // sSlackOffSquishAffineAnimCmds: 56 frames + the end step.
            (TaskMachine::Fixed { total: 57, age: 0 }, 57)
        } else if name == "AnimTask_ShakeAndSinkMon" {
            // The init runs one step itself, and the step destroys the task
            // when data[4] (args[4]) hits 0, so it lives args[4] - 1 frames.
            let total = arg(4).max(1) as u32 - 1;
            (TaskMachine::Fixed { total, age: 0 }, total)
        } else if name == "AnimTask_AttackerFadeFromInvisible" {
            // Sixteen BLDALPHA steps, one every args[0]+1 calls
            // (battle_anim_dark.c:...): 16 * (args[0] + 1) frames.
            let total = 16 * (arg(0).max(0) as u32 + 1);
            (TaskMachine::Fixed { total, age: 0 }, total)
        } else if name == "AnimTask_EruptionLaunchRocks" {
            let actor = self.attacker_slot();
            let picture_y = self.battlers[actor].coord_y() + self.picture_y_delta(actor, true);
            let height = 64 - 2 * self.picture_y_delta(actor, false);
            self.picture_matrix[actor] = Some((256, 0, 0, 256));
            let launch = eruption::Launch::new(actor, picture_y, self.pic_offset_y_side(ANIM_ATTACKER),
                                               height, !self.native_frame_open);
            (TaskMachine::EruptionLaunchRocks(launch), 0)
        } else if name == "AnimTask_ScaleMonAndRestore" {
            // data[2] steps down, reversed, data[2] steps up, destroyed.
            let steps = arg(2).max(0) as u32;
            (TaskMachine::Fixed { total: 2 * steps + 1, age: 0 }, 2 * steps + 1)
        } else if name == "AnimTask_SwayMon" {
            let slot = self.battler_slot_of(arg(4));
            for (destination, value) in self.args.iter_mut().zip(&argv) {*destination = *value as i16 as i32;}
            if !self.attacker_is_player {self.args[1] = (self.args[1] as i16).wrapping_neg() as i32;}
            (TaskMachine::Sway(safari::Sway::new(&argv, slot, self.attacker_slot(), self.battler_slot_of(ANIM_TARGET))), 0)
        } else if name.starts_with("AnimTask_TranslateMonElliptical") {
            // `AnimTask_TranslateMonElliptical[RespectSide]` (see
            // `Elliptical`): `argv` is `[animBattler, width, height, laps,
            // speed]`.  The RespectSide wrapper mirrors the width — and with it
            // the whole path — when the *attacker* is not on the player's side
            // (`GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER`).
            let slot = self.shake_slot(ShakeKind::Mon, arg(0));
            let mut a = [0i32; 8];
            for (i, v) in argv.iter().take(8).enumerate() {
                a[i] = *v;
            }
            if name.ends_with("RespectSide") && !self.attacker_is_player {
                a[1] = -a[1];
            }
            let mut ellipse = Elliptical::new(slot, &a, &mut self.shakes);
            if let Some(id) = slot { self.queued_task_oam[id] = Some(self.shakes[id]); }
            // `Elliptical::new` ran the init and its own `func(taskId)` call;
            // the frame's `RunTasks` pass then runs the task once more, so on
            // the creation frame the body runs *twice* — the shake family's
            // rule, and what M1022's probe read off the ROM (QUICK_ATTACK's
            // sprite already carries the second call's `(16, 2)` on the frame
            // the task is created).  A task the first call destroyed (`laps`
            // 0) is never pushed.
            let alive = if self.main_move_controller && !self.native_frame_open {
                ellipse.step(&mut self.shakes)
            } else { !ellipse.dead };
            if !alive {
                self.pc += 1;
                return;
            }
            let lifetime = ellipse.lifetime();
            (TaskMachine::Elliptical(ellipse), lifetime)
        } else if name == "AnimTask_BlendMonInAndOut" {
            let slot = self.battler_slot_of(arg(0));
            // GetAnimBattlerSpriteId rejects a partner absent in singles.
            if self.double_participants.is_none() && slot >= 2 {
                self.pc += 1;
                return;
            }
            (TaskMachine::BlendMon(battle_palette::MonBlend::new(slot, rgb555_target(arg(1)),
                arg(2) as i16, arg(3) as i16, arg(4) as i16)), 0)
        } else if name == "AnimTask_CreateSpotlight" {
            // `AnimTask_CreateSpotlight` (src/battle_anim_effects_3.c:1653-1682):
            // ENCORE's and FLATTER's spotlight.  It is the `RemoveSpotlight`
            // arm's twin below — the init sets `WININ` and `WIN1`'s own ranges
            // (in a contest a `152..240 × 0..160` band, in a battle the full
            // width's bottom third, `120..160`, with `DISPCNT`'s window 1 bit
            // on) and then destroys the task in the same callback, so
            // `waitforvisualfinish` right after it passes on the spot.  The
            // port's battle renderer draws no window planes, so the arm's
            // whole effect is that account — the same shape as its twin, and
            // the reason ENCORE's script is not held for the declared fallback
            // any more.
            self.pc += 1;
            return;
        } else if name == "AnimTask_SetGrayscaleOrOriginalPal" {
            if (0..=7).contains(&arg(0)) {
                if let Some(id) = self.shake_slot(ShakeKind::Mon2, arg(0))
                    .filter(|&id| arg(0) < 4 || self.battler_visible[id]) {
                    self.gray[id] = arg(1) == 0;
                    self.mon_palette_blend[id] = None;
                }
            }
            self.pc += 1;
            return;
        } else if name == "AnimTask_MusicNotesRainbowBlend"
            || name == "AnimTask_MusicNotesClearRainbowBlend"
            || name == "AnimTask_RemoveSpotlight"
            || name == "AnimTask_SetAllNonAttackersInvisiblity"
            || name == "AnimTask_CopyPalUnfadedFromBackup"
            || name == "AnimTask_InvertScreenColor"
            || name == "AnimTask_AllocBackupPalBuffer"
            || name == "AnimTask_FreeBackupPalBuffer"
            || name == "AnimTask_FreeMusicNotesPals"
        {
            // Self-destroying helpers: the init does its side effect (the
            // grayscale swap, the rainbow palette allocs, the window reset,
            // the palette-buffer copy, ...) and then destroys the task
            // itself, so they never block waitforvisualfinish/end.  Nothing
            // is queued — gAnimVisualTaskCount nets to zero on the spawn
            // frame.
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsHealingMove" {
            // battle_anim_effects_3.c:1514: signed gAnimMoveDmg, zero also
            // heals. The task destroys itself immediately; no visual gate.
            self.args[ARG_RET_ID] = i32::from(self.move_damage <= 0);
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsFuryCutterHitRight" || name == "AnimTask_GetFuryCutterHitCount" {
            self.args[ARG_RET_ID] = i32::from(if name == "AnimTask_IsFuryCutterHitRight" {
                self.fury_cutter_count & 1
            } else {
                self.fury_cutter_count
            });
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsPowerOver99" {
            // `AnimTask_IsPowerOver99` (battle_anim_ground.c:713-717): the
            // one-frame query MAGNITUDE's script opens with.  It writes
            // **`gBattleAnimArgs[15]`** — not the `ARG_RET_ID` slot the
            // jumprettrue family reads — and destroys itself in the same
            // callback, so the `waitforvisualfinish` right after it passes
            // immediately; `jumpargeq 15, …` then picks `MagnitudeRegular`
            // (≤ 99) or `MagnitudeIntense`.  M882 measured what the fallback
            // cost: the un-modelled task held the script for ~24 extra frames
            // before the shake started (its own frame 28 instead of the ROM's
            // 3).
            self.args[15] = i32::from(self.move_power > 99);
            self.pc += 1;
            return;
        } else if name == "AnimTask_GetTrappedMoveAnimId" {
            // Original self-destroying query, before General_TurnTrap branches.
            self.args[0]=trapped_move_animation_id(self.battle_animation_arg);
            self.pc+=1;return;
        } else if name == "AnimTask_SetAnimTargetToBattlerTarget" {
            // One line in the ROM — `gBattleAnimTarget = gBattlerTarget;` — then
            // `DestroyAnimVisualTask` in the same callback (src/battle_anim_
            // utility_funcs.c:935-939): no args, no wait, nothing for
            // `waitforvisualfinish` to hold on.  It exists because the general
            // table launches every animation with attacker and target set to the
            // *same* battler (`gBattleAnimAttacker = atkBattler; gBattleAnimTarget
            // = defBattler;`, src/battle_gfx_sfx_util.c:230-231, and `playanimation`
            // hands one battler to all three operands, src/battle_controller_
            // player.c:2833), so every `General_*` script that wants the foe opens
            // with this redirect.  The port has no global anim target to rewrite:
            // `MoveAnim::from_label`'s `target_is_player` argument **is** the
            // redirected value, and `Battle::start_label_anim` hands it the
            // battler the landing struck (M1072).
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsTargetPlayerSide"
            || name == "AnimTask_GetAttackerSide"
            || name == "AnimTask_IsContest"
            || name == "AnimTask_IsTargetSameSide"
        {
            // Instant query tasks: they write their answer into
            // gBattleAnimArgs[ARG_RET_ID] and destroy themselves — the
            // jumprettrue/false gates right after read it.
            self.args[ARG_RET_ID] = match name.as_str() {
                "AnimTask_IsTargetPlayerSide" => {
                    if self.target_is_player {
                        1
                    } else {
                        0
                    }
                }
                "AnimTask_GetAttackerSide" => {
                    if self.attacker_is_player {
                        1
                    } else {
                        0
                    }
                }
                // not a contest; attacker and target are on opposite sides
                _ => 0,
            };
            self.pc += 1;
            return;
        } else {
            self.last_task_default = true;
            let total = self.fallback_lifetime(&name, false);
            (
                TaskMachine::Fixed { total, age: 0 },
                total,
            )
        };
        // Only the final branch above is the declared default; the ported
        // arms in front of it land here too, so the flag is set there.
        self.push_task(&name, task, self.last_task_default);
        self.pc += 1;
    }

    /// BattleAnimAdjustPanning for the single-battle layout.
    fn adjust_pan(&self, pan: i32) -> i32 {
        let mut pan = pan;
        if self.attacker_is_player {
            if self.target_is_player {
                if pan == SOUND_PAN_TARGET {
                    pan = SOUND_PAN_ATTACKER;
                } else if pan != SOUND_PAN_ATTACKER {
                    pan *= -1;
                }
            }
            // attacker on the player side, target on the foe side: unchanged
        } else if self.target_is_player {
            pan *= -1;
        } else if pan == SOUND_PAN_ATTACKER {
            pan = SOUND_PAN_TARGET;
        }
        pan.clamp(SOUND_PAN_ATTACKER, SOUND_PAN_TARGET)
    }
}

/// `AnimRedX_Step` (src/battle_anim_psychic.c:781-787): one callback of the
/// red X.  The blink covers the calls *after* the tenth from the end and the
/// destroy check reads the counter before it advances, so the sprite is up
/// for `args[1]` frames and the call that takes `data[1]` to `data[0]`
/// destroys it.  Returns false when the callback destroyed the sprite.
/// Shared with `sprite_machine`'s seeding: the call on a frame's *first* pass
/// over the sprite is the same callback the ROM runs on the frame the X first
/// shows up (M1051's ROCK TOMB pixel diff).
fn red_x_step(timer: &i32, age: &mut i32, hidden: &mut bool) -> bool {
    if *age > *timer - 10 {
        *hidden = *age & 1 == 1;
    }
    if *age == *timer {
        return false;
    }
    *age += 1;
    true
}

fn sprite_kind(template: &str) -> SpriteKind {
    if template.starts_with("StudioSprite:"){return SpriteKind::Particle;}
    if template.contains("HitSplat")
        || template.contains("Splat")
        || template == "gScratchSpriteTemplate"
        // `gCrossImpactSpriteTemplate` carries ANIM_TAG_CROSS_IMPACT's own art
        // and sits on a battler like the hit splats do (battle_anim_normal.c:
        // 971-981); without this it fell into the mote path.
        || template == "gCrossImpactSpriteTemplate"
    {
        SpriteKind::HitSplat
    } else if template.contains("Lunge")
        || template.contains("Dip")
        || template.contains("SlideMon")
        || template.contains("Sway")
        || template.contains("ScaleMon")
    {
        SpriteKind::MonMove
    } else {
        SpriteKind::Particle
    }
}

fn sprite_lifetime(template: &str) -> u32 {
    if template.contains("HitSplat") {
        HIT_SPLAT_LIFETIME
    } else if template.contains("Lunge")
        || template.contains("Dip")
        || template.contains("SlideMon")
        || template.contains("Sway")
        || template.contains("ScaleMon")
    {
        MON_MOVE_LIFETIME
    } else {
        DEFAULT_SPRITE_LIFETIME
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::move_anims::MoveAnimsDb;

    /// Literal original callbacks and BeginAnim/ContinueAnim, pinned at
    /// 037335f4c725d7c9aecdac87066f2002b4bd7e14. See fixture provenance for
    /// admitted coordinates, destruction and affine-restart host leaves.
    fn present_original_rows() -> Vec<serde_json::Value> {
        include_str!("../../../assets/recreation-battle-pp/present-animation-native/trace.jsonl")
            .lines().map(|line|serde_json::from_str(line).unwrap()).collect()
    }

    #[test]
    fn native_present_signed_query_destroys_immediately_and_takes_both_branches() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_IsHealingMove",2],["waitforvisualfinish"],["jumprettrue","HEAL"],["setarg",15,19],["end"]],"HEAL":[["setarg",15,29],["end"]]}"#);
        for row in present_original_rows().into_iter().filter(|r|r["kind"]=="query") {
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.move_damage=row["damage"].as_i64().unwrap() as i32;
            a.args[7]=919;
            a.tick();
            let expected=row["result"].as_i64().unwrap() as i32;
            assert_eq!((a.args[7],a.args[15]),(expected,if expected==1 {29}else{19}));
            assert!(a.visual_tasks.is_empty() && a.is_done(),"query does not occupy a visual-task gate");
            assert_eq!((a.rng_calls,row["destroyed"].as_u64().unwrap()),(0,1));
        }
    }

    #[test]
    fn native_present_original_bag_particle_and_tail_callbacks_all_positions() {
        let rows=present_original_rows();
        let positions=[(40,80),(200,40),(72,88),(168,48)];
        let mut checked=0;
        for actor in 0..4 {for target in 0..4 {
            if actor==target {continue;}
            for (kind,template,args) in std::iter::once(("bag","gPresentSpriteTemplate",vec![0,-5,10,2,-1]))
                .chain((-32..=32).step_by(8).map(|x|("heal","gPresentHealParticleSpriteTemplate",vec![x,32,-3,1])))
                .chain([("blue","gHealingBlueStarSpriteTemplate",vec![-15,10,1,0]),("explosion","gExplosionSpriteTemplate",vec![24,-24,1,1])]) {
                let d=db(&format!(r#"{{"E":[["createsprite","{template}",1,4,{}],["waitforvisualfinish"],["end"]]}}"#,args.iter().map(i32::to_string).collect::<Vec<_>>().join(",")));
                let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
                a.bind_double_participants(actor,target,std::array::from_fn(|_|String::new()));
                for (id,(x,y)) in positions.into_iter().enumerate() {a.battlers[id]=BattlerAnchor {x,y,x2:0,y2:0};}
                let mut callbacks=0;
                let mut rng = firered_data::EncounterRng::from_native_state(0);
                for row in rows.iter().filter(|r|r["kind"]==kind && r["actor"]==actor && r["target"]==target && r["arg0"]==args[0]) {
                    // The C probe samples CreateSpriteAndAnimate before the
                    // first AnimateSprites pass, then each individual callback.
                    a.native_main_callback_shared(&mut rng);
                    assert_eq!(row["callback"].as_u64(),Some(callbacks));callbacks+=1;
                    checked+=1;
                    let alive=row["alive"]==1;
                    assert_eq!(a.sprites.len(),usize::from(alive),"{kind} actor{actor} target{target} cb{}",callbacks-1);
                    if alive {
                        let sp=&a.sprites[0];
                        assert!(!sp.default_lifetime);
                        let side=sp.anchor_override.unwrap_or(sp.side);
                        let base=a.anchor(side);
                        let offset=MoveAnim::offset(sp);
                        let coord=(base.coord_x()+i32::from(sp.x)+offset.0,a.pic_offset_y_side(side)+i32::from(sp.y)+offset.1);
                        assert_eq!(coord,(row["x"].as_i64().unwrap() as i32,(row["y"].as_i64().unwrap()+row["y2"].as_i64().unwrap()) as i32),"{kind} actor{actor} target{target} cb{}",callbacks-1);
                        match &sp.machine {
                            SpriteMachine::PresentBag(bag) => {
                                let data:Vec<i16>=row["data"].as_array().unwrap().iter().map(|v|v.as_i64().unwrap() as i16).collect();
                                assert_eq!(bag.data.as_slice(),data);
                                assert_eq!((bag.position.0,bag.position.1,bag.y2,bag.landed),(row["x"].as_i64().unwrap() as i16,row["y"].as_i64().unwrap() as i16,row["y2"].as_i64().unwrap() as i16,row["landed"]==1));
                                assert_eq!(sp.affine.as_ref().unwrap().anim_num,row["affine_number"].as_u64().unwrap() as usize);
                                assert_eq!(row["affine_restarts"].as_u64().unwrap(),u64::from(callbacks>71));
                            }
                            SpriteMachine::PresentHeal {count,velocity,y2,image,..} => {
                                assert_eq!((*count,*velocity,*y2),(row["data"][0].as_i64().unwrap() as i16,row["data"][1].as_i64().unwrap() as i16,row["y2"].as_i64().unwrap() as i16));
                                assert_eq!((image.state.command,image.state.delay,image.state.image,image.state.ended),(row["image_command"].as_u64().unwrap() as u8,row["image_delay"].as_u64().unwrap() as u8,row["image"].as_u64().unwrap() as u16,row["image_ended"]==1));
                            }
                            SpriteMachine::PresentOnMon {image,..} => assert_eq!((image.state.command,image.state.delay,image.state.image,image.state.ended),(row["image_command"].as_u64().unwrap() as u8,row["image_delay"].as_u64().unwrap() as u8,row["image"].as_u64().unwrap() as u16,row["image_ended"]==1)),
                            _=>panic!("native PRESENT callback"),
                        }
                    }
                    assert_eq!(a.rng_calls,0);assert!(a.sfx_log.is_empty());
                    a.native_main_cb2_shared(&mut rng);
                }
                assert!(callbacks>=18,"fixture must include actual destruction");
            }
        }}
        assert_eq!(checked,3828);
    }

    #[test]
    fn native_present_full_script_damage_and_heal_have_original_sprites_and_sound_chain() {
        let d=MoveAnimsDb::shared();
        for attacker in [true,false] {for damage in [40,0,-37] {
            let mut a=MoveAnim::new(d,"PRESENT",attacker,!attacker,0).unwrap();
            a.move_damage=damage;
            let mut rng=firered_data::EncounterRng::from_native_state(0x12345678);
            for _ in 0..1000 {
                if a.is_done() {break;}
                a.native_main_callback_shared(&mut rng);
                a.native_main_cb2_shared(&mut rng);
            }
            assert!(a.is_done());
            assert!(a.spawn_log.iter().all(|r|!r.default_lifetime),"Present must not fall back to guessed lifetimes: {:?}",a.spawn_log);
            let names:Vec<_>=a.spawn_log.iter().filter(|r|r.kind=="sprite").map(|r|r.name.as_str()).collect();
            let mut expected=vec!["gPresentSpriteTemplate"];
            if damage>0 {expected.extend(["gExplosionSpriteTemplate";5]);}
            else {expected.extend(["gPresentHealParticleSpriteTemplate";9]);expected.extend(["gHealingBlueStarSpriteTemplate";4]);}
            assert_eq!(names,expected);
            let se:Vec<_>=a.sfx_log.iter().map(|s|s.song).collect();
            let id=|name:&str|i32::from(firered_data::sfx::lookup_name(name).unwrap().id);
            let mut expected_se=vec![id("SE_M_TAIL_WHIP"),id("SE_M_BUBBLE2"),id("SE_M_BUBBLE2"),id("SE_M_BUBBLE2")];
            expected_se.extend(if damage>0 {vec![id("SE_M_SELF_DESTRUCT");5]}else{vec![id("SE_M_MORNING_SUN"),id("SE_M_ABSORB_2")]});
            assert_eq!(se,expected_se);
            let from=if attacker {-64}else{63};let to=if attacker {63}else{-63};
            assert_eq!(a.sfx_log.iter().take(4).map(|s|s.pan).collect::<Vec<_>>(),[from,from,0,to]);
            assert_eq!(rng.calls(),0,"these callbacks contain no Random calls");
        }}
    }

    #[test]
    fn native_mon_blend_callback_walk_and_palette_transfer_all_roles() {
        use dotzuki_engine::render::Rgba;
        for attacker in 0..4 { for role in 0..4 { for delay in [0, 1, 2, 3, 5] {
            let target = attacker ^ 1;
            let selected = role_slot(role, attacker, target);
            let d = db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendMonInAndOut",5,{role},32767,12,{delay},2],["waitforvisualfinish"],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", attacker & 1 == 0, target & 1 == 0, 0).unwrap();
            a.bind_double_participants(attacker, target, std::array::from_fn(|_| "PORYGON".into()));
            let mut callbacks = 0;
            let mut saw_peak = false;
            for _ in 0..500 {
                if a.is_done() { break; }
                let active = |a: &MoveAnim<'_>| a.visual_tasks.iter().any(|t| matches!(t.machine, TaskMachine::BlendMon(_)));
                let previous = a.mon_palette_blend;
                let present_before = active(&a);
                a.tick();
                if present_before || active(&a) { callbacks += 1; }
                assert_eq!(a.drawn_mon_palette_blend, previous, "VBlank transfers previous callback palette");
                let steps = callbacks / delay.max(1);
                let phase = steps % 24;
                let coefficient = if phase <= 12 { phase } else { 24 - phase };
                if callbacks > 0 {
                    assert_eq!(a.mon_palette_blend[selected], if steps == 0 { None } else { Some((coefficient as u8, [31; 3])) });
                    saw_peak |= coefficient == 12;
                }
                for other in 0..4 { if other != selected { assert_eq!(a.mon_palette_blend[other], None); } }
                let base = Rgba::rgb(32, 64, 96);
                let expected = previous[selected].map_or(base, |(v, c)| crate::fade::blend_rgb_target(base, c, v));
                let got = a.mon_palette_pixel(base, selected);
                assert_eq!((got.r,got.g,got.b,got.a), (expected.r,expected.g,expected.b,expected.a));
                assert_eq!(a.rng_calls, 0);
            }
            assert!(a.is_done() && saw_peak);
            assert_eq!(callbacks, 48 * delay.max(1));
            assert!(a.spawn_log.iter().all(|row| !row.default_lifetime));
        } } }
    }

    #[test]
    fn native_mon_blend_absent_single_partner_destroys_in_init() {
        let d = db(r#"{"E":[["createvisualtask","AnimTask_BlendMonInAndOut",5,2,31,12,3,1],["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.tick();
        assert!(a.visual_tasks.is_empty());
        assert_eq!(a.mon_palette_blend, [None; 4]);
        for _ in 0..5 { a.tick(); }
        assert!(a.is_done());
    }

    #[test]
    fn native_skill_swap_twelve_uncounted_orbs_arc_and_four_affine_sequences() {
        for attacker in 0..4 { for target in 0..4 { for role in [0, 1] {
            let d = db(&format!(r#"{{"E":[["createvisualtask","AnimTask_SkillSwap",3,{role}],["waitforvisualfinish"],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", attacker&1==0, target&1==0,0).unwrap();
            a.bind_double_participants(attacker,target,["PORYGON".into(),"CHARIZARD".into(),"ODDISH".into(),"SNORLAX".into()]);
            let source = if role==1 {target} else {attacker};
            let receiver = if role==1 {attacker} else {target};
            let edge = |anim: &MoveAnim, id: usize| {
                let (coords, _) = firered_data::battle_bg::mon_coords(anim.species_at(id));
                let (width,height) = if id&1==0 {(coords.back_w,coords.back_h)} else {(coords.front_w,coords.front_h)};
                let y=anim.battlers[id].pic_offset_y_of(anim.species_at(id),id&1==0);
                if role==1 {(anim.battlers[id].x-width as i32/2+8,y-height as i32/2+8)}
                else {(anim.battlers[id].x+width as i32/2-8,y+height as i32/2-8)}
            };
            let start=edge(&a,source);let end=edge(&a,receiver);
            let mut calls=0;let mut born=Vec::new();let mut max_age=0;
            for _ in 0..200 {
                if a.is_done(){break;}
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SkillSwap {..})){calls+=1;}
                a.tick();
                for orb in a.sprites() {
                    assert_eq!(orb.template,"sSkillSwapOrbSpriteTemplate");
                    assert!(!orb.counted && !orb.default_lifetime);
                    assert_eq!((orb.rank(),orb.subpriority),(512,0));
                    let affine=orb.affine.as_ref().expect("all four original affine tables extracted");
                    if orb.age==0 {born.push((calls,affine.anim_num));}
                    let age=orb.age as i32;max_age=max_age.max(age);assert!(age<=16);
                    let delta=|distance:i32| {
                        let v=((distance.abs()<<8)&65535)/16;
                        let v=if distance<0 {v|1} else {v&!1};
                        let x=((v*age)&65535)>>8;
                        if distance<0 {-x} else {x}
                    };
                    let x=delta(end.0-start.0);
                    let y=delta(end.1-start.1)+firered_data::trig::sin_scaled((age*8) as u8,if role==1 {-10} else {10});
                    assert_eq!(MoveAnim::offset(orb),(x,y));
                    assert_eq!((a.anchor(role).coord_x()+orb.x as i32,a.pic_offset_y_side(role)+orb.y as i32),start);
                    let expected_scale=if age==0 {256} else if affine.anim_num==0 {
                        if age<=8 {256-8*age} else {192+8*(age-8)}
                    } else {
                        let v=affine.anim_num as i32;
                        let down=8-2*v;let elapsed=age-1;
                        let down_steps=elapsed.min(down);let up_steps=(elapsed-down).clamp(0,8);let final_steps=(elapsed-down-8).max(0);
                        (272-32*v)-8*down_steps+8*up_steps-8*final_steps
                    };
                    assert_eq!((affine.x_scale,affine.y_scale,affine.rotation),(expected_scale,expected_scale,0));
                }
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done() && a.sprites().is_empty());
            assert_eq!(calls,96);assert_eq!(max_age,16);
            assert_eq!(born,(0..12).map(|i|(1+7*i,i as usize&3)).collect::<Vec<_>>());
            assert!(a.spawn_log.iter().all(|r|!r.default_lifetime));
        } } }
    }

    #[test]
    fn native_role_play_silhouette_thirty_fade_nine_matrix_and_cleanup_callbacks() {
        for actor in 0..4 { for target in 0..4 {
            let d=db(r#"{"E":[["createvisualtask","AnimTask_RolePlaySilhouette",2],["waitforvisualfinish"],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,["PORYGON".into(),"CHARIZARD".into(),"SEAKING".into(),"SQUIRTLE".into()]);
            let expected_species=a.species_at(target).to_string();
            let (coords,_)=firered_data::battle_bg::mon_coords(&expected_species);
            let back=actor&1==0;
            let x=a.battlers[actor].x+if back {-20} else {20};
            // Additional sprite uses raw Y+source picture offset; no elevation, +8 or cap104.
            let y=a.battlers[actor].y+if back {coords.back_y as i32} else {coords.front_y as i32};
            let mut callbacks=0;
            for _ in 0..100 {
                if a.is_done(){break;}
                let previous=a.role_play.clone();
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::RolePlay {..})){callbacks+=1;}
                a.tick();
                assert_eq!(a.drawn_role_play,previous);
                if callbacks<39 {
                    let p=a.role_play.as_ref().expect("sprite remains until ninth matrix update");
                    assert_eq!((&p.species,p.back,p.x,p.y,p.priority),(&expected_species,back,x,y,if actor==0||actor==3 {2}else{1}));
                    assert_eq!(p.alpha,(callbacks/3).min(10) as u8);
                    let matrix=(callbacks-30).max(0);
                    assert_eq!((p.x_scale,p.y_scale,p.double_size),(256-16*matrix,256+128*matrix,matrix>0));
                    assert_eq!(a.alpha_blend(),Some((p.alpha,16-p.alpha)));
                } else {
                    assert!(a.role_play.is_none());
                    assert_eq!(a.alpha_blend(),if callbacks==39 {Some((10,6))}else{None});
                }
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done() && a.drawn_role_play().is_none());
            assert_eq!(callbacks,40);assert!(a.spawn_log.iter().all(|s|!s.default_lifetime));
        } }
    }

    #[test]
    fn native_battle_palette_controller_writes_each_coefficient_and_retains_target() {
        for actor in 0..4 { for target in 0..4 { for (start,end) in [(0,16),(16,0)] {
            let d=db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",10,4,2,{start},{end},32767],["waitforvisualfinish"],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,std::array::from_fn(|_|"PORYGON".into()));
            let mut callbacks=0;
            for _ in 0..100 {
                if a.is_done(){break;}
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::BattlePal(_))){callbacks+=1;}
                let previous=a.mon_palette_blend;a.tick();assert_eq!(a.drawn_mon_palette_blend,previous);
                if a.frame == 1 { callbacks += 1; } // RunTasks on the creation frame
                let expected=if callbacks<2 {None} else {let n=((callbacks-2)/3).min(16);Some((if start==0 {n}else{16-n} as u8,[31;3]))};
                assert_eq!(a.mon_palette_blend[target],expected);
                for other in 0..4 {if other!=target {assert_eq!(a.mon_palette_blend[other],None);}}
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done());assert_eq!(callbacks,50);
            assert_eq!(a.drawn_mon_palette_blend[target],Some((end as u8,[31;3])));
            assert!(a.spawn_log.iter().all(|r|!r.default_lifetime));
        } } }
        // delay=0 chains the initial write and deletes immediately if already at target.
        let d=db(r#"{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",10,4,0,7,7,31],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
        assert_eq!(a.mon_palette_blend[1],Some((7,[31,0,0])));assert!(a.visual_tasks.is_empty());
    }

    #[test]
    fn native_monbg_maps_actual_partner_banks_and_releases_obj_before_bg_tasks() {
        for actor in 0..4 {for target in 0..4 {for role in 0..4 {
            let d=db(&format!(r#"{{"E":[["monbg",{role}],["delay",10],["clearmonbg",{role}],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,std::array::from_fn(|_|"PORYGON".into()));
            let primary=if role==0||role==2 {actor}else{target};
            a.tick();assert_eq!(a.mon_bg_task,[true,true]);
            let mut restored_with_bg=false;
            for _ in 0..40 {
                if a.is_done(){break;}
                a.tick();
                let copies:Vec<_>=a.drawn_mon_bg_copies().collect();
                for copy in copies {
                    assert!(copy.id==primary||copy.id==primary^2);
                    assert_eq!(copy.bank,if copy.id==1||copy.id==2 {8}else{9});
                    if !a.battler_hidden(copy.id) {restored_with_bg=true;}
                }
            }
            assert!(a.is_done() && restored_with_bg);
            assert!(a.mon_bg_copies.iter().all(Option::is_none));assert_eq!(a.mon_bg_hidden,[false;4]);
        } } }
    }

    #[test]
    fn native_monbg_copies_faded_obj_palette_one_callback_before_display() {
        let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_BlendBattleAnimPal",10,4,2,0,16,32767],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        a.bind_double_participants(0,2,std::array::from_fn(|_|"PORYGON".into()));
        let mut last=None;let mut saw_white=false;
        for _ in 0..100 {
            if a.is_done(){break;}
            let before=a.mon_palette_blend[2];a.tick();
            if let Some(copy)=a.drawn_mon_bg_copies().find(|p|p.id==2) {
                assert_eq!(copy.palette,last);
                saw_white|=copy.palette==Some((16,[31;3]));
                if a.battler_hidden(2) {assert!(copy.follow);}
            }
            last=before;assert_eq!(a.rng_calls,0);
        }
        assert!(a.is_done() && saw_white);
    }

    #[test]
    fn native_role_play_reads_priority_reset_by_monbg_for_all_actual_positions() {
        for actor in 0..4 {for target in 0..4 {
            let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_RolePlaySilhouette",2],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,target&1==0,0).unwrap();
            a.bind_double_participants(actor,target,std::array::from_fn(|_|"PORYGON".into()));
            a.tick();assert_eq!(a.role_play.as_ref().unwrap().priority,2);
            for _ in 0..100 {if a.is_done(){break;}a.tick();}
            assert!(a.is_done());
        } }
    }

    #[test]
    fn native_task_priorities_override_creation_order_and_equal_priority_is_stable() {
        for actor in 0..4 {for (first,second,expected) in [(20,2,[31,0,0]),(2,20,[0,31,0]),(10,10,[0,31,0])] {
            let d=db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",{first},2,1,16,16,31],["createvisualtask","AnimTask_BlendBattleAnimPal",{second},2,1,16,16,992],["waitforvisualfinish"],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1!=0,0).unwrap();
            a.bind_double_participants(actor,actor^1,std::array::from_fn(|_|"PORYGON".into()));
            let mut rng = firered_data::EncounterRng::from_native_state(1);
            a.native_main_callback_shared(&mut rng);
            assert_eq!(a.visual_tasks.len(),2);
            a.native_main_cb2_shared(&mut rng);
            assert_eq!(a.mon_palette_blend[actor],Some((16,expected)));
            assert!(a.visual_tasks.is_empty());assert_eq!(a.rng_calls,0);
        } }
    }

    #[test]
    fn native_monbg_priority_ten_observes_lower_priority_palette_before_later_writer() {
        let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_BlendBattleAnimPal",20,2,1,16,16,31],["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,1,16,16,992],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.bind_double_participants(0,1,std::array::from_fn(|_|"PORYGON".into()));a.tick();
        assert_eq!(a.mon_palette_blend[0],Some((16,[31,0,0])));
        assert_eq!(a.bg_palette_blend[9],Some((16,[0,31,0])));
        assert_eq!(a.mon_bg_copies[0].as_ref().unwrap().palette,Some((16,[0,31,0])));
        a.tick();assert_eq!(a.drawn_bg_palette_blend[9],Some((16,[0,31,0])));
        assert_eq!(a.bg_palette_blend[9],Some((16,[31,0,0])));
    }

    #[test]
    fn native_monbg_equal_priority_reads_by_creation_and_later_bg_write_is_not_sticky() {
        for before in [true,false] {
            let palette=r#"["createvisualtask","AnimTask_BlendBattleAnimPal",10,2,1,16,16,31]"#;
            let monbg=r#"["monbg",2]"#;
            let commands=if before {format!("{palette},{monbg}")}else{format!("{monbg},{palette}")};
            let d=db(&format!(r#"{{"E":[{commands},["waitforvisualfinish"],["clearmonbg",2],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            assert_eq!(a.bg_palette_blend[9],if before {Some((16,[31,0,0]))}else{None});
        }
        let d=db(r#"{"E":[["monbg",2],["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,1,16,16,992],["createvisualtask","AnimTask_BlendBattleAnimPal",20,64,1,16,16,31744],["waitforvisualfinish"],["clearmonbg",2],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
        assert_eq!(a.bg_palette_blend[9],Some((16,[0,0,31])));
        a.tick();assert_eq!(a.drawn_bg_palette_blend[9],Some((16,[0,0,31])));
        assert_eq!(a.bg_palette_blend[9],Some((16,[0,31,0])),"next copy replaces the finished BG blend task's colour");
    }

    #[test]
    fn native_monbg_initial_copy_uses_unfaded_palette_and_static_has_no_copy_task() {
        for dynamic in [true,false] {
            let command=if dynamic {"monbg"}else{"monbg_static"};
            let clear=if dynamic {"clearmonbg"}else{"clearmonbg_static"};
            let d=db(&format!(r#"{{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,0,16,16,31],["{command}",2],["delay",5],["{clear}",2],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            assert_eq!(a.mon_palette_blend[0],Some((16,[31,0,0])));assert_eq!(a.bg_palette_blend[9],None);
            a.tick();assert_eq!(a.drawn_bg_palette_blend[9],None);
            assert_eq!(a.bg_palette_blend[9],if dynamic {Some((16,[31,0,0]))}else{None});
            assert_eq!(a.rng_calls,0);
        }
    }

    #[test]
    fn shared_palette_fade_initial_upload_writes_only_its_bank_and_uploads_other_pending_colours() {
        for obj_first in [false,true] {
            let d=db(r#"{"E":[["delay",30],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.mon_palette_blend[0]=Some((16,[31,0,0]));
            a.bg_palette_blend[1]=Some((16,[0,31,0]));
            a.palette_fade=Some(ScriptFade::begin(F_PAL_BG|F_PAL_ATTACKER,0,8,8,32767,obj_first,0,1,false));
            a.flush_initial_fade();
            assert_eq!(a.drawn_mon_palette_blend[0],if obj_first {Some((8,[31;3]))}else{Some((16,[31,0,0]))});
            assert_eq!(a.drawn_bg_palette_blend[1],if obj_first {Some((16,[0,31,0]))}else{Some((8,[31;3]))});
            assert_eq!(a.palette_fade.unwrap().pending_initial,None);
        }
    }

    #[test]
    fn shared_palette_task_after_fade_replaces_it_without_layered_tint() {
        use dotzuki_engine::render::Rgba;
        for actor in 0..4 {
            // The initializer and first CB2 count toward the delay. The task
            // writes during the second CB2, after its OBJ palette fade.
            let d=db(r#"{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",2,2,2,16,16,992],["waitforvisualfinish"],["end"]]}"#);
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1!=0,0).unwrap();
            a.bind_double_participants(actor,actor^1,std::array::from_fn(|_|"PORYGON".into()));a.tick();
            a.palette_fade=Some(ScriptFade::begin(F_PAL_ATTACKER,0,8,8,32767,false,actor as u8,(actor^1) as u8,true));a.flush_initial_fade();
            a.tick(); // fade's OBJ pass writes white 8; later task writes green 16.
            assert_eq!(a.mon_palette_blend[actor],Some((16,[0,31,0])));
            a.tick();let pixel=a.mon_palette_pixel(Rgba::rgb(64,96,128),actor);
            assert_eq!((pixel.r,pixel.g,pixel.b),(0,255,0),"task wins; never green blended again with white");
            assert_eq!(a.rng_calls,0);
        }
    }

    #[test]
    fn shared_palette_fade_uses_original_colours_and_later_bg_copy_overwrites_fade() {
        for dynamic in [true,false] {
            let monbg=if dynamic {"monbg"}else{"monbg_static"};
            let clear=if dynamic {"clearmonbg"}else{"clearmonbg_static"};
            let d=db(&format!(r#"{{"E":[["{monbg}",2],["delay",10],["{clear}",2],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            a.mon_palette_blend[0]=Some((16,[31,0,0]));
            a.palette_fade=Some(ScriptFade::begin(F_PAL_ANIM_2,0,6,8,32767,true,0,1,false));a.flush_initial_fade();
            a.tick(); // main BG pass, then priority-10 copy if dynamic.
            assert_eq!(a.bg_palette_blend[9],if dynamic {Some((16,[31,0,0]))}else{Some((8,[31;3]))});
            a.tick();let copy=a.drawn_mon_bg_copies().next().unwrap();
            let c=dotzuki_engine::render::Rgba::rgb(64,96,128);let got=a.mon_bg_pixel(c,copy);
            let expected=if dynamic {dotzuki_engine::render::Rgba::rgb(255,0,0)}else{crate::fade::blend_rgb_target(c,[31;3],8)};
            assert_eq!((got.r,got.g,got.b),(expected.r,expected.g,expected.b));
        }
        // A normal fade writes from unfaded base, not the task's red source.
        let d=db(r#"{"E":[["delay",10],["end"]]}"#);let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.mon_palette_blend[0]=Some((16,[31,0,0]));
        a.palette_fade=Some(ScriptFade::begin(F_PAL_ATTACKER,0,8,8,32767,false,0,1,false));a.flush_initial_fade();a.tick();
        assert_eq!(a.mon_palette_blend[0],Some((8,[31;3])));
    }

    #[test]
    fn shared_palette_sprite_reads_active_before_main_fade_finishes() {
        let d=db(r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,4,0,0,0,32767],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();let mut caught=false;
        for _ in 0..100 {
            a.tick();
            if a.palette_fade.as_ref().is_some_and(|f|!f.active()) && !a.sprites.is_empty() {
                caught=true;a.tick();assert!(a.sprites.is_empty());break;
            }
            if a.is_done(){break;}
        }
        assert!(caught,"AnimateSprites must observe old active before UpdatePaletteFade clears it");
        assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn effect_background_reads_native_palette_two_and_ignores_mon_copy_banks() {
        let d=db(r#"{"E":[["delay",100],["end"]]}"#);let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        for id in 0..27 {
            let image=firered_data::battle_bg::move_anim_bg(id).unwrap();assert_eq!(image.palette_bank,2);
            let c=dotzuki_engine::render::Rgba::rgb(image.pixels[0],image.pixels[1],image.pixels[2]);
            a.drawn_bg_palette_blend[2]=None;a.drawn_bg_palette_blend[8]=Some((16,[31;3]));a.drawn_bg_palette_blend[9]=Some((16,[31;3]));
            let got=a.bg_palette_pixel(c,image.palette_bank);assert_eq!((got.r,got.g,got.b),(c.r,c.g,c.b));
            a.drawn_bg_palette_blend[2]=Some((16,[0;3]));let got=a.bg_palette_pixel(c,image.palette_bank);
            assert_eq!((got.r,got.g,got.b),(0,0,0));
        }
    }

    #[test]
    fn effect_background_swaps_only_after_black_and_reloads_its_palette() {
        let d=db(r#"{"E":[["changebg",1],["fadetobg",3],["waitbgfadein"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
        let out=a.bg_fade.as_ref().unwrap().out_done;
        a.bg_palette_blend[2]=Some((16,[31,0,0]));a.bg_palette_blend[8]=Some((16,[0,31,0]));
        while a.frame<out {a.tick();assert_eq!(a.bg_state().0,Some(1));assert_eq!(a.bg_palette_blend[2],Some((16,[31,0,0])));}
        assert_eq!(a.bg_state().1,16);a.tick();assert_eq!(a.bg_state(),(Some(3),16));
        assert_eq!(a.bg_palette_blend[2],None);assert_eq!(a.bg_palette_blend[8],Some((16,[0,31,0])));
        for _ in 0..50 {if a.is_done(){break;}a.tick();}
        assert!(a.is_done());assert_eq!(a.bg_state(),(Some(3),0));assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn effect_background_restore_reloads_field_banks_after_out_leg() {
        let d=db(r#"{"E":[["changebg",3],["restorebg"],["waitbgfadein"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();let out=a.bg_fade.as_ref().unwrap().out_done;
        for bank in [1,2,3,8] {a.bg_palette_blend[bank]=Some((16,[31;3]));}
        while a.frame<out {a.tick();assert_eq!(a.bg_state().0,Some(3));}
        a.tick();assert_eq!(a.bg_state().0,None);
        for bank in [1,2,3] {assert_eq!(a.bg_palette_blend[bank],None);}
        assert_eq!(a.bg_palette_blend[8],Some((16,[31;3])));
    }

    #[test]
    fn psychic_palette_cycle_keeps_task_alive_without_visual_count_and_rotates_only_faded() {
        let d=db(r#"{"E":[["changebg",3],["createvisualtask","AnimTask_SetPsychicBackground",2],["delay",10],["setarg",7,65535],["delay",1],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();let base=a.raw_bg_base[2].unwrap();
        assert_eq!(a.gate_view().visual_tasks,0);assert_eq!(a.visual_tasks.len(),1);assert!(!a.visual_tasks[0].counted);
        for _ in 0..2 {a.tick();assert_eq!(a.raw_bg_faded[2],Some(base));}
        a.tick();let mut rotated=base;rotated[1..12].rotate_right(1);
        assert_eq!(a.raw_bg_faded[2],Some(rotated));assert_eq!(a.raw_bg_base[2],Some(base));
        assert_eq!(a.drawn_raw_bg[2],Some(base));a.tick();assert_eq!(a.drawn_raw_bg[2],Some(rotated));
        for _ in 0..100 {if a.is_done(){break;}a.tick();}
        assert!(a.is_done());assert!(a.visual_tasks.is_empty());assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn psychic_palette_cycle_stops_after_its_last_rotation_and_white_variant_rotates_base() {
        for white in [false,true] {
            let task=if white {"AnimTask_FadeScreenToWhite"}else{"AnimTask_SetPsychicBackground"};
            let d=db(&format!(r#"{{"E":[["changebg",3],["createvisualtask","{task}",2],["delay",100],["end"]]}}"#));
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();let base=a.raw_bg_base[2].unwrap();
            a.tick();a.tick();a.args[7]=65535;a.tick();let mut rotated=base;rotated[1..12].rotate_right(1);
            assert!(a.visual_tasks.is_empty());assert_eq!(a.raw_bg_faded[2],Some(rotated));
            assert_eq!(a.raw_bg_base[2],Some(if white {rotated}else{base}));
            for i in [0,12,13,14,15] {assert_eq!(rotated[i],base[i]);}
            assert_eq!(a.gate_view().visual_tasks,0);assert_eq!(a.rng_calls,0);
        }
    }

    #[test]
    fn psychic_palette_fade_rewrites_the_cycle_from_unfaded_base_and_rejects_rgb_inference() {
        let d=db(r#"{"E":[["changebg",3],["createvisualtask","AnimTask_SetPsychicBackground",2],["delay",100],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();for _ in 0..4 {a.tick();}
        let base=a.raw_bg_base[2].unwrap();assert_ne!(a.raw_bg_faded[2],Some(base));
        a.palette_fade=Some(ScriptFade::begin(F_PAL_BG,0,6,8,32767,true,0,1,false));a.flush_initial_fade();a.tick();
        let expected=base.map(|c|{let r=((c&31)+31)/2;let g=(((c>>5)&31)+31)/2;let b=(((c>>10)&31)+31)/2;r|(g<<5)|(b<<10)});
        assert_eq!(a.raw_bg_faded[2],Some(expected));assert_eq!(a.raw_bg_base[2],Some(base));
        // Distinct indices with the same initial RGB must still select their
        // own cycled entries; a colour-to-index map would merge these.
        let mut image=firered_data::battle_bg::move_anim_bg(3).unwrap();image.indices=&[1,2];image.pixels=&[40,40,40,255,40,40,40,255];image.width=2;image.height=1;
        let mut palette=[0;16];palette[1]=31;palette[2]=31<<10;a.drawn_raw_bg[2]=Some(palette);
        let r=a.effect_background_pixel(&image,0,0).unwrap();let b=a.effect_background_pixel(&image,1,0).unwrap();
        assert_eq!((r.r,r.g,r.b),(255,0,0));assert_eq!((b.r,b.g,b.b),(0,0,255));
    }

    #[test]
    fn sliding_bg_matches_original_c_signed_q8_all_roles_and_stop() {
        let text=include_str!("../tests/fixtures/sliding_bg_original.csv");
        let rows:Vec<Vec<i32>>=text.lines().skip(1).map(|row|row.split(',').map(|c|c.parse().unwrap()).collect()).collect();
        for case in rows.chunks(301) {
                let v=&case[0];
                let script=format!(r#"{{"E":[["changebg",18],["createvisualtask","AnimTask_StartSlidingBg",2,{},{},{},-1],["delay",1000],["end"]]}}"#,v[3],v[4],v[2]);
                let d=db(&script);let mut a=MoveAnim::new(&d,"TEST",v[1]&1==0,false,0).unwrap();
                a.double_participants=Some((v[1] as usize,(v[1] as usize)^1,["CHARMANDER".into(),"SQUIRTLE".into(),"BULBASAUR".into(),"PIKACHU".into()]));
            for v in case {
            let old_scroll=a.bg_scroll;
            if v[5]==301 {a.args[7]=65535;}
            a.tick();
            assert_eq!(a.bg_scroll,[v[6] as i16,v[7] as i16],"original C row {v:?}");
            assert_eq!(a.bg_small_screen,v[11]!=0);assert_eq!(a.drawn_bg_scroll,old_scroll);
            assert_eq!(a.visual_tasks.len(),v[10] as usize);
            if let Some(task)=a.visual_tasks.first() {
                assert_eq!(task.priority,v[12] as u8);assert!(!task.counted);
                if let TaskMachine::SlidingBg {accumulator,..}=task.machine {assert_eq!(accumulator,[v[8] as i16,v[9] as i16]);}
                else {panic!("wrong task");}
            }
            assert_eq!(a.gate_view().visual_tasks,v[13] as usize);assert_eq!(a.rng_calls,0);
            }
        }
    }

    #[test]
    fn sliding_bg_uses_full_native_screen_and_restores_on_stop() {
        let d=db(r#"{"E":[["changebg",18],["createvisualtask","AnimTask_StartSlidingBg",5,-2304,768,1,-1],["delay",1000],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();let image=firered_data::battle_bg::move_anim_bg(18).unwrap();assert_eq!(image.screen.len(),65536);
        for _ in 0..100 {
            a.tick();let (scroll,small)=a.drawn_bg_scroll_state();
            if !small {continue;}
            for (x,y) in [(0,0),(239,0),(0,111),(239,111),(137,58)] {
                let sx=(x as i32+scroll[0] as i32).rem_euclid(256) as usize;
                let sy=(y as i32+scroll[1] as i32).rem_euclid(256) as usize;
                let pixel=image.screen[sy*256+sx];assert_eq!(pixel>>4,2);
                let expected=image.palette[(pixel&15) as usize];
                let got=a.effect_background_pixel(&image,x,y);
                if pixel&15==0 {assert!(got.is_none());}
                else {let c=got.unwrap();assert_eq!((c.r>>3) as u16|((c.g>>3) as u16)<<5|((c.b>>3) as u16)<<10,expected);}
            }
        }
        a.args[7]=-1;a.tick();assert_eq!(a.bg_scroll,[0,0]);assert!(!a.bg_small_screen && a.visual_tasks.is_empty());
        a.tick();assert_eq!(a.drawn_bg_scroll_state(),([0,0],false));
        assert_eq!(a.rng_calls,0);
    }

    #[test]
    fn sliding_bg_initial_stop_is_uncounted_and_end_never_waits_on_child() {
        let d=db(r#"{"E":[["setarg",7,65535],["createvisualtask","AnimTask_StartSlidingBg",2,0,128,0,-1],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();assert!(a.is_done());assert!(a.visual_tasks.is_empty());assert_eq!(a.bg_scroll,[0,0]);assert!(!a.bg_small_screen);
        let d=db(r#"{"E":[["createvisualtask","AnimTask_StartSlidingBg",5,-2304,768,0,-1],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();assert!(a.is_done());assert_eq!(a.gate_view().visual_tasks,0);assert_eq!(a.visual_tasks.len(),1);
    }

    #[test]
    fn stat_change_mask_selectors_match_original_c_all_ids_and_roles() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_StatsChange",5],["waitforvisualfinish"],["end"]]}"#);
        for row in include_str!("../tests/fixtures/stat_change_selector_original.csv").lines().skip(1) {
            let v:Vec<i32>=row.split(',').map(|x|x.parse().unwrap()).collect();
            for actor in 0..4 {for visible in [false,true] {
                let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1==0,0).unwrap();
                a.bind_double_participants(actor,actor,["CHARIZARD".into(),"SQUIRTLE".into(),"ODDISH".into(),"PIKACHU".into()]);
                a.bind_battle_animation_arg(v[0] as u16);let mut visibility=[true;4];visibility[actor^2]=visible;a.bind_battler_visibility(visibility);a.tick();
                if v[4]==0 {assert!(a.is_done() && a.stat_change.is_none() && a.visual_tasks.is_empty());assert!(a.sfx_log.is_empty());continue;}
                let mask=a.stat_change.unwrap();assert_eq!((mask.down as i32,mask.stat as i32,mask.sharp as i32),(v[1],v[2],v[3]),"original selector {row}");
                assert_eq!(mask.higher_partner,if matches!(actor,0|3)&&visible {Some(actor^2)}else{None});assert!(!mask.enabled);
                assert_eq!(a.gate_view().visual_tasks,1);assert!(a.drawn_stat_change().is_none());assert_eq!(a.rng_calls,0);
                a.tick();assert!(!a.stat_change.unwrap().enabled);a.tick();assert!(a.stat_change.unwrap().enabled);assert_eq!(a.raw_bg_faded[8],Some(firered_data::battle_bg::stat_change_mask_palette(v[2] as u8)));
                assert_eq!(a.sfx_log.last().map(|s|(s.frame,s.song,s.pan)),Some((3,if v[1]==1 {238}else{232},if actor&1==0 {-64}else{64})));
                assert_eq!(a.stat_change.unwrap().scroll,[if v[1]==1 {64}else{0},0]);
            }}
        }
    }

    #[test]
    fn stat_change_mask_step_matches_original_c_fade_hold_scroll_cleanup() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_StatsChange",5],["waitforvisualfinish"],["end"]]}"#);
        let rows:Vec<Vec<i32>>=include_str!("../tests/fixtures/stat_change_step_original.csv").lines().skip(1).map(|row|row.split(',').map(|x|x.parse().unwrap()).collect()).collect();
        let mut start=0;
        for (sharp,down) in [(false,false),(false,true),(true,false),(true,true)] {
            let length=if sharp {83}else{61};let case=&rows[start..start+length];start+=length;
            let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();a.bind_battle_animation_arg(match (sharp,down) {(false,false)=>55,(false,true)=>57,(true,false)=>56,(true,true)=>58});a.tick();a.tick();a.tick();
            for v in case {
                let old=a.stat_change.unwrap();a.tick();assert_eq!(a.drawn_stat_change().unwrap().scroll,old.scroll);assert_eq!(a.drawn_stat_change().unwrap().alpha,old.alpha);
                if v[6]!=0 {
                    let mask=a.stat_change.unwrap();assert_eq!(mask.scroll[1] as i32,v[3]);assert_eq!(mask.alpha as i32,v[4]);assert_eq!(!mask.enabled,v[5]!=0);
                    match a.visual_tasks[0].machine {TaskMachine::StatsChange {phase,counter,held}=>assert_eq!((phase as i32,counter as i32,held as i32),(v[7]+3,v[8],v[9])),_=>panic!("wrong stats task")}
                } else {assert!(a.stat_change.is_none() && a.visual_tasks.is_empty());assert_eq!(old.scroll[1]+if down {-3}else{3},v[3] as i16);}
                assert_eq!(a.rng_calls,0);
            }
            assert!(a.is_done() && !a.drawn_stat_change().unwrap().enabled);assert_eq!(a.frame,if sharp {86}else{64});
        }
    }

    #[test]
    fn minimize_callback_and_clones_match_original_c_all_roles_and_y_offsets() {
        let rows:Vec<Vec<&str>>=include_str!("../tests/fixtures/minimize_original.csv").lines().skip(1).map(|r|r.split(',').collect()).collect();
        let clones=|text:&str|->Vec<Vec<i32>> {if text.is_empty(){Vec::new()}else{text.split('|').map(|r|r.split(':').map(|x|x.parse().unwrap()).collect()).collect()}};
        for case in rows.chunks(151) {
            let actor:usize=case[0][0].parse().unwrap();let delta:i32=case[0][1].parse().unwrap();let mut b=BattlerAnchor{x:0,y:0,x2:0,y2:0};
            let mut m=MinimizeAnimation {actor,matrix:256,clones:Vec::new(),phase:0,counter:0,cycles:0,born:0,height:64-delta*2,base_subpriority:[30,40,20,50][actor]};
            let list=|m:&MinimizeAnimation|m.clones.iter().map(|c|vec![c.matrix,c.offset[1],c.remaining as i32,c.subpriority,c.serial as i32]).collect::<Vec<_>>();
            for v in case {
                if v[2]!="1" {m.children();}
                assert_eq!(m.matrix,v[10].parse::<i32>().unwrap());assert_eq!(b.y2,v[11].parse::<i32>().unwrap());assert_eq!(list(&m),clones(v[12]));
                let alive=m.step(&mut b);assert_eq!(alive,v[8]=="1");
                assert_eq!((m.phase as i32,m.counter as i32,m.cycles as i32,m.matrix,b.y2),(v[3].parse().unwrap(),v[4].parse().unwrap(),v[5].parse().unwrap(),v[6].parse().unwrap(),v[7].parse().unwrap()));
                assert_eq!(list(&m),clones(v[9]));
            }
            assert_eq!(m.born,9);assert!(m.clones.is_empty());assert_eq!((m.matrix,b.y2),(256,0));
        }
    }

    #[test]
    fn minimize_interpreter_birth_snapshot_and_last_visual_gate_are_native() {
        let d=db(r#"{"E":[["setalpha",10,8],["createvisualtask","AnimTask_Minimize",2],["waitforvisualfinish"],["blendoff"],["end"]]}"#);
        for actor in 0..4 {
            let mut a=MoveAnim::new(&d,"TEST",actor&1==0,actor&1==0,0).unwrap();a.bind_double_participants(actor,actor,["CHARIZARD".into(),"SQUIRTLE".into(),"ODDISH".into(),"PIKACHU".into()]);
            a.tick();assert!(a.drawn_minimize().is_none());assert_eq!(a.minimize.as_ref().unwrap().matrix,296);assert_eq!(a.minimize.as_ref().unwrap().clones[0].remaining,16);
            a.tick();let drawn=a.drawn_minimize().unwrap();assert_eq!(drawn.matrix,296);assert_eq!(drawn.clones[0].remaining,15);
            while a.frame<151 {a.tick();assert_eq!(a.rng_calls,0);}
            assert!(a.minimize.is_none() && !a.is_done());assert_eq!(a.battlers[actor].y2,0);a.tick();assert!(a.is_done());assert_eq!(a.frame,152);assert_eq!(a.gate_view().visual_tasks,0);
        }
    }

    #[test]
    fn minimize_clones_use_top_obj_priority_direct_matrix_and_bg_only_blending() {
        use crate::battle::{draw_minimize_clones,MinimizeOccluder};
        use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
        let d=db(r#"{"E":[["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let art:Vec<u8>=(0..4096).flat_map(|_|[248,0,0,255]).collect();
        let bg=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,248)).data;
        for actor in 0..4 {
            let sub=[30,40,20,50][actor];
            a.drawn_minimize=Some(MinimizeAnimation {actor,matrix:512,clones:vec![
                MinimizeClone {matrix:256,offset:[0,0],subpriority:sub,remaining:15,serial:1},
                MinimizeClone {matrix:512,offset:[0,0],subpriority:sub-1,remaining:12,serial:2}],
                phase:0,counter:7,cycles:0,born:2,height:64,base_subpriority:sub});
            let make_fb=||FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,248,0));
            let mut fb=make_fb();draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[]);
            // Both clones overlap here: only the frontmost OBJ blends with BG.
            assert_eq!(fb.get_pixel(52,52),Some(Rgba::rgb(154,0,123)));
            assert_eq!(fb.get_pixel(21,21),Some(Rgba::rgb(154,0,123)));
            assert_eq!(fb.get_pixel(19,19),Some(Rgba::rgb(0,248,0)));
            let mut fb=make_fb();let parent=MinimizeOccluder {rank:512+sub,origin:(20,20),matrix:512,art:&art};
            draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[parent]);
            // A newer clone has higher priority than its shrinking parent.
            assert_eq!(fb.get_pixel(52,52),Some(Rgba::rgb(154,0,123)));
            a.drawn_minimize.as_mut().unwrap().clones.truncate(1);
            let mut fb=make_fb();let parent=MinimizeOccluder {rank:512+sub,origin:(20,20),matrix:512,art:&art};
            draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[parent]);
            // The older parent wins the subpriority tie; its transparent edge does not.
            assert_eq!(fb.get_pixel(52,52),Some(Rgba::rgb(0,248,0)));
            assert_eq!(fb.get_pixel(21,21),Some(Rgba::rgb(154,0,123)));
            let mut fb=make_fb();let front=MinimizeOccluder {rank:512+sub-2,origin:(20,20),matrix:256,art:&art};
            draw_minimize_clones(&mut fb,&a,(20,20),&art,&bg,&[front]);
            assert_eq!(fb.get_pixel(21,21),Some(Rgba::rgb(0,248,0)));
        }
    }

    fn db(labels_json: &str) -> MoveAnimsDb {
        let text =
            format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{labels_json}}}"#);
        serde_json::from_str(&text).expect("test db")
    }

    #[test]
    fn fury_cutter_counter_selects_slice_direction_and_palette_pulses() {
        for count in 1..=5 {
            for player in [true, false] {
                let mut anim = MoveAnim::new(MoveAnimsDb::shared(), "FURY_CUTTER", player, !player, 0).unwrap();
                anim.fury_cutter_count = count;
                let mut saw_slice = false;
                for _ in 0..60 {
                    if !anim.tick() { break; }
                    if let Some(sprite) = anim.sprites().iter().find(|s| s.template == "gCuttingSliceSpriteTemplate") {
                        let flipped = count & 1 != 0;
                        assert_eq!((sprite.anchor_override, sprite.flip.0), (Some(ANIM_TARGET), flipped));
                        if !saw_slice {
                            assert_eq!(i32::from(sprite.x), if flipped { -40 } else { 40 });
                            assert_eq!(anim.pic_offset_y_side(ANIM_TARGET) + i32::from(sprite.y),
                                anim.anchor(ANIM_TARGET).coord_y() - 32 + if player { 0 } else { 8 });
                            assert_eq!(MoveAnim::offset(sprite), (if flipped { 4 } else { -4 }, 4));
                        }
                        saw_slice = true;
                    }
                }
                assert!(saw_slice && anim.is_done());
                assert_eq!(anim.spawn_log.iter().any(|s| s.name == "gComplexPaletteBlendSpriteTemplate"), count > 1);
            }
        }
    }

    #[test]
    fn retail_projectile_paths_include_spawn_final_position_and_destruction() {
        // FNV-1a over (x,y,x2,y2) as little-endian s16 and the invisible byte,
        // from the live BPRE v1.0 sprite table in Oak's rival battle.
        let samples = [
            ("gCuttingSliceSpriteTemplate", "40,-32,0", 24, 0x70d527dd3481a9f6u64),
            ("gCuttingSliceSpriteTemplate", "40,-32,1", 24, 0x2671df1e65086c7d),
            ("gWebThreadSpriteTemplate", "20,0,512,20,1", 42, 0x6cf805fa6d4f6e16u64),
            ("gSwiftStarSpriteTemplate", "20,-10,20,0,22,20,1", 34, 0x8c46077a42065b1e),
            ("gSwiftStarSpriteTemplate", "20,-10,20,5,22,-18,1", 34, 0xf68a4593770d300d),
            ("gSwiftStarSpriteTemplate", "20,-10,20,-10,22,15,1", 34, 0xb1bd6ad3594cfce0),
            ("gSwiftStarSpriteTemplate", "20,-10,20,0,22,-20,1", 34, 0x994553ee767423c0),
            ("gSwiftStarSpriteTemplate", "20,-10,20,0,22,12,1", 34, 0xba18711ac4d20e5e),
            ("gRazorLeafCutterSpriteTemplate", "20,-10,20,0,22,20,1", 34, 0x8c46077a42065b1e),
            ("gRazorLeafCutterSpriteTemplate", "20,-10,20,0,22,-20,1", 34, 0x994553ee767423c0),
        ];
        for (template, args, frames, expected) in samples {
            let d = db(&format!(r#"{{"E":[["createsprite","{template}",1,3,{args}],["waitforvisualfinish"],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            let mut hash = 0xcbf29ce484222325_u64;
            for frame in 0..frames {
                a.tick();
                let sp = a.sprites().first().unwrap_or_else(|| panic!("{template} disappeared at {frame}"));
                let side = sp.anchor_override.unwrap_or(sp.side);
                let (dx, dy) = MoveAnim::offset(sp);
                let x = a.anchor(side).coord_x() + i32::from(sp.x);
                let y = a.pic_offset_y_side(side) + i32::from(sp.y);
                let bytes = [x, y, dx, dy].into_iter().flat_map(|n| (n as i16).to_le_bytes())
                    .chain([u8::from(MoveAnim::sprite_hidden(sp))]);
                for byte in bytes { hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3); }
            }
            assert_eq!(hash, expected, "{template} {args}");
            a.tick();
            assert!(a.sprites().is_empty(), "{template} {args} survived its last callback");
        }
    }

    #[test]
    fn native_main_script_and_cb2_share_one_frame_and_new_sprites_step_in_that_cb2() {
        let d=db(r#"{"E":[["createsprite","gGreenStarSpriteTemplate",0,2,30,640],["waitforvisualfinish"],["end"]]}"#);
        let rows:Vec<serde_json::Value>=include_str!("../../../assets/recreation-battle-pp/native-action-followups-002/single-green-star-lifecycle/trace.jsonl")
            .lines().map(|l|serde_json::from_str(l).unwrap()).collect();
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut rng=firered_data::EncounterRng::from_native_state(41);
        // Original state1 launches but does not invoke RunAnimScriptCommand.
        a.native_main_cb2_shared(&mut rng);
        assert_eq!((a.frame,a.sprites().len(),rng.calls()),(1,0,0));
        assert!(a.native_main_callback_shared(&mut rng));
        assert_eq!((a.frame,a.sprites().len(),rng.calls()),(2,3,1));
        let SpriteMachine::GreenStar {group,..}=&a.sprites()[0].machine else {panic!("original parent");};
        assert_eq!(group.lock().unwrap().parts[0].left,30,"CB1 runs the original initializer, not Step1");
        a.native_main_cb2_shared(&mut rng);
        assert_eq!(a.frame,2,"one CB1/CB2 pair is one frame");
        for (part,sp) in a.sprites().iter().enumerate() {
            let c=&rows[1]["sprites"][part];
            let SpriteMachine::GreenStar {group,..}=&sp.machine else {panic!("original child");};
            let state=group.lock().unwrap();let p=state.parts[part];
            assert_eq!((p.left,p.frac,p.y2),(c[4].as_i64().unwrap() as i16,c[5].as_i64().unwrap() as i16,c[3].as_i64().unwrap() as i16));
        }
    }

    #[test]
    fn native_main_and_special_callbacks_observe_their_actual_counter_phase() {
        let d=db(r#"{"E":[["createsprite","gGreenStarSpriteTemplate",0,2,30,640],["waitforvisualfinish"],["end"]]}"#);
        let mut main=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut main_rng=firered_data::EncounterRng::from_native_state(41);
        main.native_main_callback_shared(&mut main_rng);
        for callback in 1..=38 {
            main.native_main_cb2_shared(&mut main_rng);
            if callback<38 {main.native_main_callback_shared(&mut main_rng);}
        }
        assert!(main.sprites().is_empty(),"original parent joins on callback38");
        assert_eq!(main.gate_view().counted_sprites,1,"the legacy shadow is still an internal visual-tail tally");
        main.native_main_callback_shared(&mut main_rng);
        assert_eq!(main.gate_view().counted_sprites,0,"next CB1 reads the real prior CB2 counter");
        main.native_main_cb2_shared(&mut main_rng);

        let mut special=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut rng=firered_data::EncounterRng::from_native_state(41);
        special.native_special_cb2_shared(&mut rng); // task creates its sprites after AnimateSprites
        for _ in 1..=38 {special.native_special_cb2_shared(&mut rng);}
        assert!(special.sprites().is_empty());
        assert_eq!(special.gate_view().counted_sprites,0,"Special's task sees deaths from this CB2, without a Main-CB1 shadow");
    }

    #[test]
    fn native_split_callbacks_rejoin_random_between_script_and_visual_owners() {
        let d=db(r#"{"E":[["createsprite","gWishStarSpriteTemplate",0,40],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        let mut rng=firered_data::EncounterRng::from_native_state(1);
        a.native_main_callback_shared(&mut rng);a.native_main_cb2_shared(&mut rng);
        assert_eq!(rng.calls(),0);
        a.native_main_callback_shared(&mut rng);
        rng.next(65536); // another real owner between CB1 and CB2
        let mut expected=rng.clone();expected.next(65536);expected.next(65536);
        a.native_main_cb2_shared(&mut rng);
        assert_eq!((rng.state(),rng.calls()),(expected.state(),expected.calls()));
        assert!(a.sprites().iter().any(|s|s.template=="gMiniTwinklingStarSpriteTemplate"));
    }

    #[test]
    fn green_star_three_sprite_callbacks_match_all_original_c_lifecycle_rows() {
        let rows:Vec<serde_json::Value>=include_str!("../../../assets/recreation-battle-pp/native-action-followups-002/single-green-star-lifecycle/trace.jsonl")
            .lines().map(|line|serde_json::from_str(line).unwrap()).collect();
        assert_eq!(rows.len(),78);
        let d=db(r#"{"E":[["createsprite","gGreenStarSpriteTemplate",0,2,30,640],["waitforvisualfinish"],["end"]]}"#);
        for side in 0..2 {
            let mut a=MoveAnim::new(&d,"TEST",side==0,side==0,0).unwrap();
            let mut rng=firered_data::EncounterRng::from_native_state(41);
            let x=a.anchor(ANIM_ATTACKER).coord_x();let y=a.anchor(ANIM_ATTACKER).coord_y();
            a.tick_shared(&mut rng); // Original parent initializer, no Step1 yet.
            for frame in 0..=38 {
                let row=&rows[side*39+frame];
                assert_eq!(row["side"].as_u64().unwrap(),side as u64);
                assert_eq!(row["frame"].as_u64().unwrap(),frame as u64);
                assert_eq!((rng.state(),rng.calls()),(row["rng_state"].as_u64().unwrap() as u32,row["rng_calls"].as_u64().unwrap()));
                if frame==38 {assert!(a.sprites().is_empty(),"parent joins and releases all three sprites");}
                else {
                    assert_eq!(a.sprites().len(),3);
                    let parent_rank=a.sprites()[0].subpriority;
                    for (part,sp) in a.sprites().iter().enumerate() {
                        let c=&row["sprites"][part];
                        assert_eq!(c[0],1);
                        assert_eq!((sp.variant,sp.counted),(part,part==0),"child image variants start independently");
                        assert!(sp.affine.is_none(),"original gDummySpriteAffineAnimTable");
                        let slot=sp.anchor_override.unwrap_or(sp.side);
                        assert_eq!(a.anchor(slot).coord_x()+i32::from(sp.x),x+c[1].as_i64().unwrap() as i32-120);
                        assert_eq!(a.pic_offset_y_side(slot)+i32::from(sp.y),y+c[2].as_i64().unwrap() as i32-80);
                        assert_eq!(sp.subpriority,parent_rank+i32::from(part!=0));
                        assert_eq!(MoveAnim::offset(sp),(0,c[3].as_i64().unwrap() as i32),"side{side}/frame{frame}/part{part}");
                        assert_eq!(MoveAnim::sprite_hidden(sp),c[7].as_u64().unwrap()!=0);
                        let SpriteMachine::GreenStar {group,..}=&sp.machine else {panic!("native green-star owner");};
                        let state=group.lock().unwrap().clone();let p=state.parts[part];
                        assert_eq!((p.left,p.frac),(c[4].as_i64().unwrap() as i16,c[5].as_i64().unwrap() as i16));
                        if part==0 {assert_eq!(state.revealed,c[6].as_u64().unwrap() as u8);assert_eq!(state.waiting,frame>=31);}
                        else {assert_eq!(p.dummy,c[8].as_u64().unwrap()!=0);}
                    }
                }
                if frame<38 {a.tick_shared(&mut rng);}
            }
        }
    }

    fn run<'a>(anim: &mut MoveAnim<'a>, max_frames: u32) -> (u32, Vec<(u32, i32, i32)>) {
        while !anim.is_done() && anim.frame < max_frames {
            anim.tick();
        }
        let sfx = anim
            .sfx_log
            .iter()
            .map(|e| (e.frame, e.song, e.pan))
            .collect();
        (anim.frame, sfx)
    }

    /// The roar/growl noise line drifts two-and-a-half pixels a frame and
    /// lives fourteen frames (`AnimRoarNoiseLine_Step`).
    #[test]
    fn the_roar_noise_line_drifts_and_dies() {
        let d = db(r#"{"E":[["createsprite","gRoarNoiseLineSpriteTemplate",0,2,24,-8,0],
                              ["delay",15],
                              ["createsprite","gRoarNoiseLineSpriteTemplate",0,2,24,-8,0],
                              ["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut by_frame: Vec<Vec<(i32, i32)>> = Vec::new();
        for _ in 0..40 {
            a.tick();
            let alive: Vec<(i32, i32)> = a.sprites().iter().map(MoveAnim::offset).collect();
            by_frame.push(alive);
        }
        // It is up on the spawn frame, gone on its fifteenth callback.
        assert_eq!(by_frame[0].len(), 1, "up at once");
        assert_eq!(by_frame[13].len(), 1, "still there on the fourteenth");
        assert_eq!(by_frame[14].len(), 0, "destroyed on the fifteenth");
        // The delay runs after it, so the second wave overlaps nothing.
        assert_eq!(by_frame[15].len(), 0);
        assert!(by_frame.iter().any(|v| v.len() == 1), "the second wave is up");
        // 0x280/256 px a frame, floored the way the ROM's `>> 8` floors.
        assert_eq!(by_frame[1][0], (2, -3));
        assert_eq!(by_frame[2][0], (5, -5));
        assert_eq!(by_frame[8][0], (20, -20));
    }

    #[test]
    fn zero_time_commands_share_one_frame() {
        // The `clearmonbg`'s own task is the one thing here that is not
        // zero-time: `end` then has to wait for it (M1023, see
        // `monbg_holds_end_until_clearmonbg_releases_it`).
        let d = db(r#"{"E":[["monbg",1],["setalpha",12,8],["blendoff"],
                     ["clearmonbg",1],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(frames, 5, "CB1 sees the cleared BG after the third CB2 task run");
        assert!(sfx.is_empty());
        assert!(matches!(
            a.fx_log.last().unwrap().kind,
            FxKind::ClearMonBg(_)
        ));
    }

    /// M1023: `monbg` leaves a live task in `sMonAnimTaskIdArray[0]` and
    /// `Cmd_end` (src/battle_anim.c:470) refuses to clear `gAnimScriptActive`
    /// while it is set, so the copy's own lifetime is part of the animation:
    /// the ROM's probe measures the array clearing **three** frames after the
    /// `clearmonbg`'s frame (POUND `clearmonbg` f15 → array 0xFF f18, TACKLE
    /// f23 → f26, QUICK_ATTACK f23 → f26, WATER_GUN f119 → f122).
    #[test]
    fn monbg_holds_end_until_clearmonbg_releases_it() {
        let d = db(r#"{"E":[["monbg",1],["clearmonbg",1],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for expect in 1..=4u32 {
            a.tick();
            assert!(
                !a.is_done(),
                "frame {expect}: the copy still holds `end` (clear run {expect})"
            );
        }
        a.tick();
        assert!(a.is_done(), "CB1 observes the released copy after Task_ClearMonBg returns");
        assert_eq!(a.frame, 5);
        // A script that never clears the copy keeps the script alive: the
        // ROM's own `Cmd_end` would sit there for good (no real move does it).
        let d2 = db(r#"{"E":[["monbg",1],["delay",1],["end"]]}"#);
        let mut b = MoveAnim::new(&d2, "TEST", true, false, 0).unwrap();
        for _ in 0..50 {
            b.tick();
        }
        assert!(!b.is_done(), "no `clearmonbg` -> `end` never passes");
    }

    /// The two gates in `Cmd_end`'s first test are *not* additive: while the
    /// `monbg` copy still holds the script, `sSoundAnimFramesToWait` is reset
    /// (src/battle_anim.c:472-475), so an SE that ran out under the copy's
    /// hold is already over when the gate lifts — the animation lasts the
    /// SE's own frames, not the copy's three plus them.
    #[test]
    fn the_monbg_gate_does_not_add_to_the_se_tail() {
        // SE_M_COMET_PUNCH (132): 25 `track_frames` + the clear frame = 26
        // (M1026's probe: TACKLE's own cue, played on f12, releases on f38).
        let d = db(r#"{"E":[["monbg",1],["playsewithpan",132,63],
                     ["clearmonbg",1],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 132, 63)]);
        assert_eq!(frames, 27, "27 = the SE's own 26 frames from frame 1");
        assert!(
            !a.se_playing(),
            "and the SE is over on the frame the script ends"
        );
    }

    /// M424: the blend registers and the battler invisibility are live state
    /// the renderer reads every frame, not just fx_log lines — `setalpha`
    /// puts the animation layer at eva/16 over what is underneath and
    /// `blendoff` lifts it; `invisible`/`visible` flip a battler's sprite.
    #[test]
    fn setalpha_and_invisible_track_live_state() {
        let d = db(r#"{"E":[["setalpha",12,8],["delay",2],["blendoff"],
                     ["invisible",1],["delay",2],["visible",1],["end"]]}"#);
        // target_is_player = true, so ANIM_TARGET (1) names the player's side.
        let mut a = MoveAnim::new(&d, "TEST", true, true, 0).unwrap();
        a.tick();
        assert_eq!(a.alpha_blend(), Some((12, 8)), "setalpha 12,8 -> EVA/EVB");
        assert_eq!(a.mon_hidden(), (false, false));
        let (_, _) = run(&mut a, 100);
        assert_eq!(a.alpha_blend(), None, "blendoff lifts the blend");
        assert_eq!(a.mon_hidden(), (false, false), "visible clears the hide");
    }

    /// ANIM_ATTACKER/ANIM_TARGET name the script's sides, and the battle's
    /// attacker/target mapping decides which battler that is.
    #[test]
    fn invisible_maps_the_script_side_to_the_battler() {
        // The enemy attacks the player: ANIM_ATTACKER = the enemy.
        let d = db(r#"{"E":[["invisible",0],["delay",2],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        a.tick();
        assert_eq!(a.mon_hidden(), (true, false), "the enemy's own sprite hides");
        // The player attacks the enemy: ANIM_ATTACKER = the player.
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.mon_hidden(), (false, true), "the player's own sprite hides");
    }

    /// M425: `changebg`/`fadetobg` switch the field to one of the effect
    /// backgrounds (gBattleAnimBackgroundTable) and dip the screen to black
    /// around the swap; `restorebg` puts the field's own background back.
    #[test]
    fn bg_switch_and_fade_are_live_state() {
        let d = db(r#"{"E":[["fadetobg",3],["waitbgfadeout"],["delay",2],
                     ["restorebg"],["waitbgfadein"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let (bg, level) = a.bg_state();
        assert_eq!(bg, None, "out leg retains the previous field until the load");
        assert_eq!(a.bg_fade.as_ref().unwrap().target,Some(3));
        assert!(level < 16, "the fade starts dark-ish ({level})");
        for _ in 0..100 {
            if a.is_done(){break;}
            a.tick();
        }
        let (bg, level) = a.bg_state();
        assert_eq!(bg, None, "restorebg is back to the field's own background");
        assert_eq!(level, 0, "and its fade has run out");

        // changebg swaps without a fade at all.
        let d2 = db(r#"{"E":[["changebg",5],["delay",2],["end"]]}"#);
        let mut b = MoveAnim::new(&d2, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.bg_state(), (Some(5), 0));
    }

    /// `fadetobgfromset a, b, c` picks the background by the target's side:
    /// the player's side gets `b`, the other side `a` (the contest variant
    /// uses `c`).
    #[test]
    fn fadetobgfromset_picks_by_target_side() {
        let d = db(r#"{"E":[["fadetobgfromset",1,2,3],["waitbgfadein"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, true, 0).unwrap();
        a.tick();
        assert_eq!(a.bg_state().0,None,"out leg has not swapped yet");
        assert_eq!(a.bg_fade.as_ref().unwrap().target,Some(2));
        for _ in 0..40 {a.tick();}
        assert_eq!(a.bg_state().0, Some(2), "the player's side takes bg2");
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.bg_fade.as_ref().unwrap().target,Some(1));
        for _ in 0..40 {b.tick();}
        assert_eq!(b.bg_state().0, Some(1), "the other side takes bg1");
    }

    #[test]
    fn delay_n_resumes_on_frame_t_plus_n_plus_two() {
        // WaitAnimFrameCount decrements before testing and only swaps the
        // callback pointer back; the stream resumes on the next Run call:
        // delay 3 on frame T -> 3→2→1→0 across T+1..T+3, hand-back T+4,
        // execute T+5.
        let d = db(r#"{"E":[["delay",3],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(6, 0, 63)], "T=1 -> SE on T+5 = frame 6");
        assert_eq!(frames, 6);
    }

    #[test]
    fn delay_zero_resumes_next_frame() {
        // delay 0 stores sAnimFramesToWait = -1, which WaitAnimFrameCount
        // treats as ready on the next frame.
        let d = db(r#"{"E":[["delay",0],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(
            sfx,
            vec![(3, 0, 63)],
            "wait=-1 hands back on T+2, runs T+3"
        );
        assert_eq!(frames, 3);
    }

    #[test]
    fn loadspritegfx_blocks_the_upload_frame() {
        let d = db(r#"{"E":[["loadspritegfx",10135],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(4, 0, 63)], "upload frame blocks frames 2..3");
        assert_eq!(frames, 4);
    }

    #[test]
    fn loopse_pans_first_immediately_then_every_wait_plus_one() {
        // The CB1 command plays at T. RunTasks counts once at T, so
        // the second play is at T+w and subsequent plays are w+1 apart.
        let d = db(r#"{"E":[["loopsewithpan",0,63,10,3],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(1, 0, 63), (11, 0, 63), (22, 0, 63)]);
        assert_eq!(
            frames, 23,
            "CB1 observes the last CB2 sound task retirement on the following frame"
        );
    }

    #[test]
    fn waitplayse_counts_the_creation_frames_cb2() {
        let d = db(r#"{"E":[["waitplaysewithpan",0,-64,5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(6, 0, -64)]);
        assert_eq!(frames, 7, "the sound plays on frame six, and CB1 ends on the next frame");
    }

    /// M876 / `Cmd_end`'s SE tail (src/battle_anim.c:479-490): once the tasks
    /// are done the script holds for what is left of the cue that is playing,
    /// read off the rendered SE table (`assets/sfx/index.json`'s
    /// `track_frames`, the *sequence's* own length — M1026 switched this off
    /// the WAV's own `seconds`, which stops at the audible tail).  `end`
    /// re-runs the command every frame, so the animation's total is the play's
    /// frame plus the cue's pattern.
    #[test]
    fn end_waits_the_playing_se_out() {
        // playse id 136 = SE_M_JUMP_KICK: 21 track frames + 1 clear = 22.
        let d = db(r#"{"E":[["playse",136],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(1, 136, 0)]);
        assert_eq!(frames, 23, "one frame of script, then the cue's 22");
        // The same cue fired *later* drains only what is left of it: `delay 9`
        // puts the play on frame 12, so the script ends 22 frames after that.
        let d = db(r#"{"E":[["delay",9],["playse",136],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 200);
        assert_eq!(frames, 34, "play at 12, then its 22 frames");
    }

    /// The M1026 model itself, on the two cues the ROM probe reads off both
    /// ends of the tempo map: a 150 BPM SE walks one tick a frame
    /// (`se_m_comet_punch`: 24 ticks over f13–f37, TACKLE ends on f38 →
    /// play + 26), while a 220 BPM one packs 1.47 ticks into every frame
    /// (`se_m_vital_throw2`: 24 ticks over f11–f27, QUICK_ATTACK ends on f28 →
    /// play + 19).  Both are `assets/sfx/index.json`'s `track_frames` + the
    /// one clear frame.
    #[test]
    fn the_se_gate_follows_the_sequences_own_tempo() {
        for (id, play, release, cue) in [
            (132, 1u32, 27u32, "SE_M_COMET_PUNCH"),
            (116, 1, 20, "SE_M_VITAL_THROW2"),
        ] {
            let d = db(&format!(r#"{{"E":[["playse",{id}],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            let (frames, _) = run(&mut a, 200);
            assert_eq!(frames, release, "{cue}: play on {play}, release on {release}");
        }
    }

    /// The ROM's own halt: a cue longer than 90 frames holds the script for
    /// exactly 90 of them and is then stopped outright
    /// (`m4aMPlayStop(&gMPlayInfo_SE1/SE2)`).  `SE_M_EARTHQUAKE` is 3.45 s =
    /// 207 frames — the anim ends 90 frames after the script did, not 207.
    #[test]
    fn a_long_se_is_halted_after_ninety_frames() {
        let d = db(r#"{"E":[["playse",227],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 400);
        assert_eq!(frames, 91, "one frame of script, then the 90-frame halt");
    }

    #[test]
    fn panse_moves_both_se_players_without_restarting_the_song() {
        use crate::sfx::SfxSource;
        let data = db(r#"{"E":[["panse",156,-64,63,2,0],["waitsound"],["end"]]}"#);
        let mut anim = MoveAnim::new(&data, "TEST", true, false, 0).unwrap();
        let mut queue = Vec::new();
        for _ in 0..400 {
            let start = anim.sfx_log.len();
            let active = anim.tick();
            anim.queue_sound_requests(start, &mut queue);
            if !active { break; }
        }
        assert!(anim.is_done());
        assert_eq!(queue[0].source, SfxSource::MoveAnim);
        assert_eq!((queue[0].id, queue[0].pan), (156, Some(-64)));
        let mut expected = (-64..=62).step_by(2).collect::<Vec<i8>>();
        expected.push(63);
        assert!(queue[1..].iter().all(|r| r.source == SfxSource::SePanpot));
        assert_eq!(queue[1..].iter().filter_map(|r| r.pan).collect::<Vec<_>>(), expected);
    }

    /// `gAnimSoundTaskCount` and `IsSEPlaying` are two different gates and the
    /// countdown only runs while the tasks are done: a task that outlives the
    /// cue's first frames makes the 90-frame halt start *later*, so the anim
    /// runs to the cue's own end instead (this is how the ROM's EARTHQUAKE
    /// gets its 207 frames — its shake tasks live ~200, docs/regression-m876).
    #[test]
    fn a_running_task_restarts_the_se_countdown() {
        // The eye sparkle lives 22 frames; the 207-frame earthquake cue runs
        // past it, so the halt's 90 start once the sprite is gone — on the
        // frame after it, which is when `end`'s gate first reads the count the
        // previous frame left (M1035).
        let d = db(
            r#"{"E":[["playse",227],["createsprite","gEyeSparkleSpriteTemplate",0,2,0,0],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 400);
        assert!(
            frames > 91 && frames < 207,
            "the halt is pushed past the plain 90 (got {frames})"
        );
        assert_eq!(frames, 113, "22 frames of sprite, then the 90-frame halt");
    }

    /// `Cmd_waitsound` (src/battle_anim.c:1526-1553) watches the *sound* task
    /// count alone, then runs the same SE drain `end` does — so an SE fired
    /// just before it holds the script there too, and `stopsound` is what ends
    /// one early.
    #[test]
    fn waitsound_drains_the_se_and_stopsound_ends_it() {
        // waitsound: the cue plays on frame 1 and holds the command until its
        // 22 frames are out (so the next command runs on frame 23/24).
        let d = db(r#"{"E":[["playse",136],["waitsound"],["playse",0],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx.len(), 2, "both plays fired: {sfx:?}");
        assert_eq!(frames, 25, "the first cue drains, then the cue-less end");
        // stopsound: the same cue cut short by `m4aMPlayStop` does not drain.
        let d = db(r#"{"E":[["playse",136],["delay",1],["stopsound"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 200);
        assert_eq!(frames, 4, "stopsound cuts the drain as m4aMPlayStop does");
    }

    #[test]
    fn enemy_attacker_flips_panning() {
        // BattleAnimAdjustPanning: enemy attacker + player target -> pan*-1.
        let d = db(r#"{"E":[["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx[0].2, -63);
        // Player attacker keeps the operand.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx[0].2, 63);
    }

    #[test]
    fn call_return_and_goto() {
        // The two markers are the same cue-less id with *different pans*:
        // M876's SE table would otherwise stretch the frame count.
        let d = db(r#"{"E":[["call","SUB"],["playsewithpan",0,63],["end"]],
                "SUB":[["playsewithpan",0,-64],["return"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(
            sfx,
            vec![(1, 0, -64), (1, 0, 63)],
            "same-frame call, return, continue"
        );
    }

    #[test]
    fn choosetwoturnanim_picks_by_turn_bit() {
        // The two arms carry the same cue-less id and different pans, so the
        // *pan* is what says which label the turn bit picked (M876).
        for (turn, pan) in [(0u32, 63i32), (1, -64)] {
            let d = db(r#"{"E":[["choosetwoturnanim","L","R"],["end"]],
                    "L":[["playsewithpan",0,63],["return"]],
                    "R":[["playsewithpan",0,-64],["return"]]}"#);
            let mut a = MoveAnim::new(&d, "TEST", true, false, turn).unwrap();
            let (_, sfx) = run(&mut a, 100);
            assert_eq!(sfx[0].2, pan);
        }
    }

    #[test]
    fn jumpargeq_reads_setarg() {
        let d = db(
            r#"{"E":[["setarg",7,1],["jumprettrue","T"],["playsewithpan",0,63],["end"]],
                "T":[["playsewithpan",0,63],["return"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 0, 63)]);
    }

    /// M872 / AnimHitSplatBasic (battle_anim_normal.c:911-919): the splat's
    /// life is its *affine* animation's — `StartSpriteAffineAnim(args[3])`
    /// picks the variant at creation and `RunStoredCallbackWhenAffineAnimEnds`
    /// hands the sprite to `DestroyAnimSprite` one call after the table's
    /// `AFFINEANIMCMD_END`.
    ///
    /// `sAffineAnims_HitSplat` (:137-163) carries four variants: 0 is a single
    /// `FRAME(0,0,0,8)` (eight frames held at 1.0), 1/2/3 a duration-less
    /// `FRAME(216,216,0,0)` / `(176,…)` / `(128,…)` that *sets* the scale
    /// (0.84 / 0.69 / 0.5) ahead of the same eight-frame hold — and that extra
    /// command is one extra frame of life (the ROM's own dump has the splat on
    /// screen for eleven frames where JUMP KICK's `args[3] = 1` asks for it).
    #[test]
    fn hit_splat_lives_for_its_affine_animation() {
        // Count live gSprites entries independently of the copy already in OAM.
        // AnimateSprites advances the affine runner on the creation frame.
        for (variant, scale, life, end) in
            [(0, 0x100, 9, 11), (1, 216, 10, 12), (2, 176, 10, 12), (3, 128, 10, 12)]
        {
            let d = db(&format!(
                r#"{{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0,1,{variant}],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            let mut scales = Vec::new();
            let mut life_seen = 0;
            for _ in 0..20 {
                a.tick();
                if let Some(sp) = a.sprites().first() {
                    life_seen += 1;
                    scales.push(sp.affine.as_ref().expect("the splat's affine runner").x_scale);
                }
            }
            assert!(!a.spawn_log[0].default_lifetime,
                    "the audit must see a ported callback");
            assert_eq!(life_seen, life, "variant {variant} live sprite frames");
            assert_eq!(scales[0], scale, "variant {variant} sets its scale at once");
            assert!(scales.iter().all(|s| *s == scale),
                    "no growth: every frame of the variant holds that scale");
            assert_eq!(spawn_end_frame(&format!(
                r#"["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0,1,{variant}]"#)),
                end, "variant {variant} dies on the call after its END");
        }
    }

    /// AnimHitSplatBasic's own placement: `args[2]` picks the battler
    /// (`InitSpritePosToAnimAttacker`/`…Target(sprite, TRUE)` — the anchor
    /// override), `args[0]` runs through `SetAnimSpriteInitialXOffset` and
    /// `args[1]` sits on top.  `gHandleInvertHitSplatSpriteTemplate` forwards
    /// to Basic with args[1] negated for an enemy attacker
    /// (battle_anim_normal.c:937-941).
    #[test]
    fn hit_splat_anchor_offsets_and_invert() {
        let d = db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,-8,4,0,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER), "args[2] = 0");
        assert_eq!((sp.x, sp.y), (-8, 4), "args[0] (attacker left of target) and args[1]");
        assert_eq!(sp.kind, SpriteKind::HitSplat);

        // args[2] != 0 moves it onto the target.
        let d = db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0,1,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        assert_eq!(a.sprites().first().unwrap().anchor_override, Some(ANIM_TARGET));

        // The invert template with an enemy attacker: args[1] flips.
        let d = db(r#"{"E":[["createsprite","gHandleInvertHitSplatSpriteTemplate",0,2,0,7,1,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!((sp.x, sp.y), (0, -7), "HandleInvert negates args[1] for a foe");
        // …and leaves it alone when the player attacks.
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        assert_eq!(b.sprites().first().unwrap().y, 7);
    }

    /// M873 / AnimHitSplatRandom (battle_anim_normal.c:944-957): the variant is
    /// `args[1]` — or `Random() & 3` when the script passes -1 — the battler
    /// comes from `args[0]` (`InitSpritePosToAnim…(sprite, FALSE)`, so the
    /// *centre* coordinates), and two `Random()` draws become the sprite's own
    /// `x2`/`y2`: `Random() % 48 - 24` ∈ [-24, 23] and `% 24 - 12` ∈ [-12, 11]
    /// (`Random()` never returns a negative, so the modulo is the plain
    /// non-negative one — `% n` on a negative would have flipped the range).
    #[test]
    fn double_pair_anchors_match_all_native_flank_centers() {
        let d=db(r#"{"E":[["end"]]}"#);
        for (player_right,player) in [(false,(32,80)),(true,(90,88))] {
            for (enemy_right,enemy) in [(false,(200,40)),(true,(152,32))] {
                for player_attacks in [false,true] {
                    let mut a=MoveAnim::new(&d,"TEST",player_attacks,!player_attacks,0).unwrap();
                    a.bind_double_pair(player_right,enemy_right);
                    let (attacker,target)=if player_attacks {(player,enemy)} else {(enemy,player)};
                    assert_eq!((a.anchor(ANIM_ATTACKER).coord_x(),a.anchor(ANIM_ATTACKER).coord_y()),attacker);
                    assert_eq!((a.anchor(ANIM_TARGET).coord_x(),a.anchor(ANIM_TARGET).coord_y()),target);
                }
            }
        }
    }
    #[test]
    fn self_target_picture_attributes_use_the_named_side_species() {
        let d=db(r#"{"E":[["end"]]}"#);
        for player in [false,true] {
            let mut a=MoveAnim::new(&d,"TEST",player,player,0).unwrap();
            a.species=["NIDORAN_F".into(),"WAILORD".into()];a.bind_double_pair(true,true);
            let slot=usize::from(!player);let (c,_)=firered_data::battle_bg::mon_coords(&a.species[slot]);
            assert_eq!(a.pic_offset_y_side(ANIM_TARGET),a.battlers[slot+2].pic_offset_y_of(&a.species[slot],player));
            assert_eq!(a.mon_pic_size_side(ANIM_TARGET),if player {(c.back_w as i32,c.back_h as i32)} else {(c.front_w as i32,c.front_h as i32)});
        }
    }

    #[test]
    fn double_four_roles_preserve_partner_identity_species_and_motion() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,2,4,0,6,1],["waitforvisualfinish"],["end"]]}"#);
        let species=["NIDORAN_F","WAILORD","CHARIZARD","ODDISH"].map(str::to_string);
        for attacker in 0..4 { for target in 0..4 {
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.bind_double_participants(attacker,target,species.clone());
            for (role,id) in [(0,attacker),(1,target),(2,attacker^2),(3,target^2)] {
                assert_eq!(a.battler_slot_of(role),id);
                let (coords,_)=firered_data::battle_bg::mon_coords(&species[id]);
                assert_eq!(a.mon_pic_size_side(role),if id&1==0 {(coords.back_w as i32,coords.back_h as i32)} else {(coords.front_w as i32,coords.front_h as i32)});
                assert_eq!(a.shake_slot(ShakeKind::Mon,role),Some(id));
            }
            let mut saw_partner=false;
            for _ in 0..20 {
                a.tick();
                for id in 0..4 { if id!=attacker^2 {assert_eq!(a.shakes[id],[0,0]);} }
                saw_partner |= a.shakes[attacker^2]!=[0,0];
            }
            assert!(saw_partner);
        }}
    }

    #[test]
    fn double_palette_fade_uses_native_attacker_and_ally_target_ids() {
        let d=db(r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,6,0,0,16,32767],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        a.bind_double_participants(2,0,std::array::from_fn(|_|"ODDISH".into()));
        for _ in 0..12 {a.tick();}
        let f=a.script_fade().unwrap();
        assert!(f.battler_coeff(0)>0 && f.battler_coeff(2)>0);
        assert_eq!((f.battler_coeff(1),f.battler_coeff(3)),(0,0));
    }

    #[test]
    fn double_sprite_priority_uses_actual_attacker_and_target_including_allies() {
        let d=db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",1,3,0,0,1,0],["waitforvisualfinish"],["end"]]}"#);
        for attacker in 0..4 {for target in 0..4 {
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
            a.bind_double_participants(attacker,target,std::array::from_fn(|_|"ODDISH".into()));a.tick();
            assert_eq!(a.sprites()[0].subpriority,[30,40,20,50][target]-3);
            assert_eq!(a.picture_subpriority(ANIM_ATTACKER),[30,40,20,50][attacker]);
        }}
        let mut self_target=MoveAnim::new(&d,"TEST",true,true,0).unwrap();self_target.tick();
        assert_eq!(self_target.sprites()[0].subpriority,PLAYER_PIC_SUBPRIORITY-3);
    }

    #[test]
    fn double_partner_slide_callback_writes_the_named_anchor_only() {
        let d=db(r#"{"E":[["createvisualtask","AnimTask_SlideOffScreen",2,3,4],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.bind_double_participants(2,1,std::array::from_fn(|_|"ODDISH".into()));
        a.tick(); a.tick(); a.tick();
        assert!(a.battlers[3].x2>0);
        for id in 0..3 {assert_eq!(a.battlers[id].x2,0);}
        assert!(a.drawn_battler_offset(3).0>0);
    }

    #[test]
    fn double_partner_palette_selectors_leave_other_pictures_untouched() {
        let d=db(r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,24,0,0,16,32767],["waitforvisualfinish"],["end"]]}"#);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.bind_double_participants(2,1,std::array::from_fn(|_|"ODDISH".into()));
        for _ in 0..12 {a.tick();}
        let f=a.script_fade().unwrap();
        assert!(f.battler_coeff(0)>0 && f.battler_coeff(3)>0);
        assert_eq!((f.battler_coeff(1),f.battler_coeff(2)),(0,0));
    }

    #[test]
    fn shared_animation_script_random_uses_current_owner_and_original_draw_order() {
        let d=db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],["waitforvisualfinish"],["end"]]}"#);
        for seed in [0,1,0x1234,0xffffffff] {
            let mut rng=firered_data::EncounterRng::from_native_state(seed);
            let mut expected=rng.clone();let variant=expected.next(65536)&3;
            let x=expected.next(65536) as i32%48-24;let y=expected.next(65536) as i32%24-12;
            let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick_shared(&mut rng);
            assert_eq!((rng.state(),rng.calls()),(expected.state(),3));
            let sp=a.sprites().first().unwrap();
            assert_eq!(sp.affine.as_ref().unwrap().anim_num,variant as usize);
            assert_eq!(MoveAnim::offset(sp),(x,y));
        }
    }
    #[test]
    fn shared_animation_sprite_callback_random_commits_two_starlet_draws() {
        let d=db(r#"{"E":[["createsprite","gWishStarSpriteTemplate",0,40],["waitforvisualfinish"],["end"]]}"#);
        let mut rng=firered_data::EncounterRng::from_native_state(1);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();
        a.tick_shared(&mut rng);a.tick_shared(&mut rng);assert_eq!(rng.calls(),0);
        let mut expected=rng.clone();expected.next(65536);expected.next(65536);
        a.tick_shared(&mut rng);
        assert_eq!((rng.state(),rng.calls()),(expected.state(),2));
        assert!(a.sprites().iter().any(|s|s.template=="gMiniTwinklingStarSpriteTemplate"));
    }
    #[test]
    fn shared_animation_rejoins_vblanks_and_external_random_after_a_pause() {
        let d=db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],["delay",5],["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],["waitforvisualfinish"],["end"]]}"#);
        let mut rng=firered_data::EncounterRng::from_native_state(0x1234);
        let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick_shared(&mut rng);
        assert_eq!(rng.calls(),3);
        for _ in 0..7 {rng.next(65536);}
        let mut callbacks=0;let mut drew=false;
        for _ in 0..20 {
            rng.next(65536);callbacks+=1;
            let mut expected=rng.clone();let before=rng.calls();a.tick_shared(&mut rng);
            if rng.calls()>before {
                for _ in 0..3 {expected.next(65536);}
                assert_eq!((rng.state(),rng.calls()),(expected.state(),expected.calls()));drew=true;break;
            }
        }
        assert!(drew);assert_eq!(rng.calls(),3+7+callbacks+3);
    }

    #[test]
    fn random_pos_splat_variant_anchor_and_jitter() {
        // A script with six splats: the draws land on different values, so
        // the ranges can be checked over more than one sample.
        let spawns: Vec<String> = (0..6)
            .map(|_| r#"["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,1,3]"#.to_string())
            .collect();
        let d = db(&format!(r#"{{"E":[{},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#,
                            spawns.join(",")));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut seen = Vec::new();
        for _ in 0..60 {
            a.tick();
            for sp in a.sprites() {
                let (jx, jy) = MoveAnim::offset(sp);
                assert!((-24..=23).contains(&jx), "x2 jitter {jx} out of [-24, 23]");
                assert!((-12..=11).contains(&jy), "y2 jitter {jy} out of [-12, 11]");
                seen.push((jx, jy));
            }
        }
        assert!(seen.len() >= 6, "every splat reported: {seen:?}");
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        // Deterministic: the same script again draws the same jitters (the
        // port's own stream, not the ROM's — see the field's doc).
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut again = Vec::new();
        for _ in 0..60 {
            b.tick();
            for sp in b.sprites() {
                again.push(MoveAnim::offset(sp));
            }
        }
        assert_eq!(seen, again, "the draws replay identically");

        // `args[1] == 2` starts the third affine variant…
        let d = db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,1,2],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!(sp.affine.as_ref().unwrap().x_scale, 176, "variant 2 = 0xB0");
        assert_eq!(sp.anchor_override, Some(ANIM_TARGET), "args[0] = 1");
        assert_eq!(sp.kind, SpriteKind::HitSplat);
        // …and -1 draws it instead (`Random() & 3` is one of the four).
        let d = db(r#"{"E":[["createsprite","gRandomPosHitSplatSpriteTemplate",0,3,0,-1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert!(sp.affine.as_ref().unwrap().anim_num <= 3, "Random() & 3");
        assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER), "args[0] = 0");
        // The placement is the battler's *centre* (`BATTLER_COORD_Y`, what
        // `respectMonPicOffsets = FALSE` asks for), which is not the
        // picture-offset origin the renderer hangs sprites on — and the y
        // offset is the *variant* the `-1` branch just drew (the ROM overwrites
        // `gBattleAnimArgs[1]` with it).
        let variant = sp.affine.as_ref().unwrap().anim_num as i32;
        let centre_y = a.anchor(ANIM_ATTACKER).coord_y()
            - a.pic_offset_y_side(ANIM_ATTACKER)
            + variant;
        assert_eq!(sp.y as i32, centre_y, "centre + the drawn variant");
        assert_ne!(sp.y as i32, variant, "…and the two origins really differ");
    }

    /// M873 / AnimHitSplatOnMonEdge (battle_anim_normal.c:959-969): the splat
    /// is planted on the *battler sprite's* own position — its live
    /// displacement included — with `args[1]`/`args[2]` as its x2/y2.
    #[test]
    fn mon_edge_splat_follows_the_battler() {
        // Both lunges and the splat initialize before AnimateSprites moves
        // the attacker. The splat keeps the position it sampled in CB1.
        let d = db(r#"{"E":[["createsprite","gHorizontalLungeSpriteTemplate",0,2,2,2],
                              ["createsprite","gHorizontalLungeSpriteTemplate",0,2,2,2],
                              ["createsprite","gMonEdgeHitSplatSpriteTemplate",0,2,0,5,-7,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..4 {
            a.tick();
        }
        let sp = a
            .sprites()
            .iter()
            .find(|s| s.template == "gMonEdgeHitSplatSpriteTemplate")
            .expect("the splat is up")
            .clone();
        assert_eq!(sp.anchor_override, Some(ANIM_ATTACKER), "args[0] = 0");
        assert_eq!(sp.x, 0, "the splat sampled the initial attacker position");
        assert_ne!(a.anchor(ANIM_ATTACKER).x2, 0, "the two lunges subsequently moved the attacker");
        assert_eq!(MoveAnim::offset(&sp), (5, -7), "args[1]/args[2] are its x2/y2");
        assert_eq!(sp.affine.as_ref().unwrap().anim_num, 1, "args[3] = 1");
        assert!(!a.spawn_log.last().unwrap().default_lifetime);
    }

    /// M873 / AnimHitSplatPersistent (battle_anim_normal.c:922-933): Basic's
    /// life plus `data[0] = args[4]` counted down by
    /// `DestroyAnimSpriteAfterTimer` (battle_anim_flying.c:533-545) — the call
    /// that finds it 0 is the one that dissolves the splat, so `args[4] = 0`
    /// is exactly Basic's own last frame.
    #[test]
    fn persistent_splat_stays_up_for_args4() {
        // Variant 0's affine is ten frames (eight held + the END call), the
        // swap is one more, then the timer's `args[4]` calls — and the SE
        // lands on the frame after the dissolve, when the poll sees it (M1035).
        for (timer, end) in [(0, 12), (1, 13), (8, 20)] {
            let d = db(&format!(
                r#"{{"E":[["createsprite","gPersistHitSplatSpriteTemplate",0,2,-10,-8,1,0,{timer}],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#));
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            let (frames, sfx) = run(&mut a, 100);
            assert_eq!(sfx, vec![(end, 0, 63)], "args[4] = {timer}");
            assert_eq!(frames, end);
            assert!(!a.spawn_log[0].default_lifetime);
        }
        // The placement is Basic's (args[2]'s battler, args[0]/args[1]).
        let d = db(r#"{"E":[["createsprite","gPersistHitSplatSpriteTemplate",0,2,-10,-8,1,0,8],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().unwrap().clone();
        assert_eq!(sp.anchor_override, Some(ANIM_TARGET), "args[2] = 1");
        assert_eq!((sp.x, sp.y), (-10, -8));
    }

    /// M873 / AnimCrossImpact (battle_anim_normal.c:971-981): the cross-impact
    /// art sits on `args[2]`'s battler like a splat (its own template has no
    /// affine table) and counts `args[3]` down in `WaitAnimForDuration` — up
    /// for exactly that many frames, then destroyed on the call that finds the
    /// counter 0.
    #[test]
    fn cross_impact_frames_and_placement() {
        let d = db(r#"{"E":[["createsprite","gCrossImpactSpriteTemplate",0,3,0,0,1,20],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut up = Vec::new();
        for _ in 0..25 {
            a.tick();
            up.push(!a.sprites().is_empty());
        }
        // `WaitAnimForDuration(data[0] = 20)` counts down from the first call
        // (the frame after the spawn), so the sprite is up on frames 1..21 and
        // dies on the call that finds the counter 0 — the same N + 2 the
        // fist/foot's own count pins.
        assert!(up[..21].iter().all(|u| *u), "up while the counter runs");
        assert!(!up[21], "gone on the call that finds it 0");
        assert!(a.sprites().is_empty());
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback any more");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gCrossImpactSpriteTemplate",0,3,0,0,1,20]"#), 23);
        // args[2] picks the battler and the art is the cross impact's own.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        let sp = a.sprites().first().expect("up at once").clone();
        assert_eq!(sp.anchor_override, Some(ANIM_TARGET));
        assert_eq!(sp.kind, SpriteKind::HitSplat, "real art, not a mote");
        assert!(sp.affine.is_none(), "gDummySpriteAffineAnimTable");
    }

    /// M874 / AnimMovePowderParticle (battle_anim_effects_1.c:2227-2261): the
    /// particle Sleep Powder / Stun Spore / Poison Powder share.  It keeps the
    /// createsprite position plus args[0]/args[1], falls `args[3]/256` px a
    /// call (a s16 accumulator, so the shift floors a negative speed) and
    /// waves on `Sin(data[5], args[4])` with `data[5]` advancing args[5] a call.
    #[test]
    fn powder_particles_fall_wave_and_expire() {
        // amp 64 / wave 64: the wave is a quarter turn a call, so the reported
        // x2 walks 0, 64, 0, -64 …; speed 512 = 2 px a call.
        let d = db(r#"{"E":[["createsprite","gSleepPowderParticleSpriteTemplate",1,2,-30,-22,6,512,64,64],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut offsets = Vec::new();
        for _ in 0..8 {
            a.tick();
            offsets.push(a.sprites().first().map(MoveAnim::offset));
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        // Frame 1 is the spawn, with the creation frame's own call already
        // in: x2/y2 are still 0 there (the wave is at angle 0 and the
        // accumulator at 0) and the steps follow.
        assert_eq!(offsets[0], Some((0, 0)));
        assert_eq!(
            offsets[1..6].to_vec(),
            [Some((64, 2)), Some((0, 4)), Some((-64, 6)), Some((0, 8)), Some((64, 10))],
            "the wave turns a quarter a call and y2 falls 2 px a call: {offsets:?}"
        );
        assert!(offsets[6].is_none(), "a six-frame particle is gone by frame 7");
        // The placement is the raw args[0]/args[1], on the target's origin.
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.tick();
        let sp = b.sprites().first().expect("up at once").clone();
        assert_eq!((sp.x, sp.y), (-30, -22), "the raw args[0]/args[1]");
        assert_eq!(sp.side, ANIM_TARGET, "the script flags ANIM_TARGET");
        assert_eq!(sp.kind, SpriteKind::Particle);
        // `args[2] = 6` calls in all — the creation frame's own included — and
        // then the call that finds the counter 0 destroys it: the poll behind
        // it reads the count the frame before (M1035), so the SE lands on 8.
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSleepPowderParticleSpriteTemplate",1,2,-30,-22,6,512,64,64]"#), 8);

        // A negative speed floors through the s16 shift (the ROM's `>> 8`).
        let d = db(r#"{"E":[["createsprite","gPoisonPowderParticleSpriteTemplate",1,2,0,0,4,-512,64,64],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..5 {
            a.tick();
            ys.push(a.sprites().first().map(|sp| MoveAnim::offset(sp).1));
        }
        assert_eq!(ys[1..4], [Some(-2), Some(-4), Some(-6)], "the s16 shift floors");

        // The amplitude is mirrored for an enemy attacker
        // (`GetBattlerSide(gBattleAnimAttacker) ? -args[4] : args[4]`).
        let d = db(r#"{"E":[["createsprite","gStunSporeParticleSpriteTemplate",1,2,0,0,4,0,64,64],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut player_wave = Vec::new();
        for _ in 0..4 {
            a.tick();
            player_wave.push(a.sprites().first().map(|sp| MoveAnim::offset(sp).0));
        }
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut foe_wave = Vec::new();
        for _ in 0..4 {
            b.tick();
            foe_wave.push(b.sprites().first().map(|sp| MoveAnim::offset(sp).0));
        }
        assert_eq!(player_wave, [Some(0), Some(64), Some(0), Some(-64)]);
        assert_eq!(foe_wave, [Some(0), Some(-64), Some(0), Some(64)]);
    }

    /// M874 / AnimStringWrap (battle_anim_bug.c:283-307): String Shot's string
    /// ball hangs on the *target*'s centre, blinks every third call
    /// (`invisible ^= 1` — the renderer skips a hidden sprite, the ROM keeps it
    /// in `gSprites`) and dies on its 51st call.
    #[test]
    fn string_wrap_blinks_and_expires() {
        let d = db(r#"{"E":[["createsprite","gStringWrapSpriteTemplate",1,2,6,10],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        // The expected placement, through the same helpers the machine uses:
        // `SetAverageBattlerPositions(target, 0, …)` is the target's *centre*,
        // and the sprite renders from its picture-offset origin.
        let expected = (
            6i16,
            (a.anchor(ANIM_TARGET).coord_y() - a.pic_offset_y_side(ANIM_TARGET) + 10) as i16,
        );
        let mut seen = Vec::new();
        for _ in 0..54 {
            a.tick();
            seen.push(
                a.sprites()
                    .first()
                    .map(|sp| (MoveAnim::sprite_hidden(sp), sp.x, sp.y, MoveAnim::offset(sp))),
            );
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        let (_, x, y, offset) = seen[0].expect("up at once");
        assert_eq!((x, y), expected, "the target's centre + args, in render coordinates");
        assert_eq!(offset, (0, 0), "the string does not move");
        // Every third call flips `invisible`, the creation frame's own call
        // being the first: the toggles land on frames 3, 6, 9 …
        let flags: Vec<bool> = seen.iter().take(10).map(|s| s.unwrap().0).collect();
        assert_eq!(
            flags,
            [false, false, true, true, true, false, false, false, true, true]
        );
        assert!(seen[49].is_some(), "up on its 50th frame");
        assert!(seen[50].is_none(), "the 51st call destroys it");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gStringWrapSpriteTemplate",1,2,6,10]"#), 52);
    }

    /// `AnimRockTomb` / `AnimRockTomb_Step` (battle_anim_rock.c:715-744): ROCK
    /// TOMB's four rocks fall their own parabola.  `Cmd_createsprite` plants
    /// each on the target's `X_2`/`Y_PIC_OFFSET`; the init adds args[0] to `x2`
    /// and parks args[1] in `data[2]` as the parabola's base (it is *not* a y
    /// offset — the one that used to ride the sprite's placement), args[2] is
    /// the launch speed and args[3] the landed rock's hold.  Every value below
    /// is the ROM's own `gSprites` dump of the move (M1039,
    /// `/tmp/m1039/probe/rom/ROCK_TOMB.sprites.tsv`), frame for frame.
    #[test]
    fn rock_tomb_rocks_fall_on_their_own_parabola() {
        // The script's four `createsprite gRockTombRockSpriteTemplate, ANIM_TARGET, 2, …`
        // calls: (args[0], args[1], args[2], args[3]).
        let argv = [
            (20, 12, 64, 114),
            (-20, 12, 64, 98),
            (3, 6, 64, 82),
            (-3, 13, 64, 66),
        ];
        // y2 on the creation frame and the nine calls after it; the tenth step
        // clamps the accumulator at `args[1] + 11`, which the rock then holds.
        let parabola = [
            [-52, -49, -45, -40, -34, -27, -19, -10, 0, 11],
            [-52, -49, -45, -40, -34, -27, -19, -10, 0, 11],
            [-58, -55, -51, -46, -40, -33, -25, -16, -6, 5],
            [-51, -48, -44, -39, -33, -26, -18, -9, 1, 12],
        ];
        // The ROM's creation and last in-use frame per rock: the sprite lives
        // `args[3] + 9` frames (ten parabola calls plus the hold's countdown).
        let frames = [(26u32, 148u32), (46, 152), (66, 156), (86, 160)];

        let d = MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, "ROCK_TOMB", true, false, 0).unwrap();
        let mut live: Vec<Option<(u32, i32, i32, i32, Vec<i32>)>> = vec![None; 4];
        let mut done: Vec<Option<(u32, u32, Vec<i32>)>> = vec![None; 4];
        let mut ended = [false; 4];
        // The animation runs 163 frames now: the last rock dies on tick 161 and
        // the script's closing gate opens one frame later (M1035/M1036).
        while !a.is_done() && a.frame < 400 {
            a.tick();
            for sp in a.sprites() {
                if sp.template != "gRockTombRockSpriteTemplate" {
                    continue;
                }
                let i = argv
                    .iter()
                    .position(|v| v.0 == sp.x as i32)
                    .expect("the four rocks carry distinct args[0]");
                let (x, y) = (MoveAnim::offset(sp).0, MoveAnim::offset(sp).1);
                assert_eq!(x, 0, "x2 rides the sprite's own x here");
                assert_eq!((sp.x, sp.y), (argv[i].0 as i16, 0), "the raw X_2/Y_PIC_OFFSET placement");
                match &mut live[i] {
                    Some((first, _, _, _, ys)) => {
                        assert_eq!(a.frame, *first + ys.len() as u32, "no gap in the run");
                        ys.push(y);
                    }
                    None => live[i] = Some((a.frame, sp.x as i32, sp.y as i32, 0, vec![y])),
                }
            }
            for i in 0..4 {
                if let Some(entry) = &live[i] {
                    if !ended[i] && a.sprites().iter().all(|s| argv[i].0 != s.x as i32) {
                        ended[i] = true;
                        done[i] = Some((entry.0, a.frame - 1, entry.4.clone()));
                    }
                }
            }
        }
        for i in 0..4 {
            let (first, last, ys) = done[i].as_ref().expect("the rock ran its course");
            assert_eq!((*first, *last), frames[i], "rock {i}: creation/last in-use frame");
            assert_eq!(
                &ys[..10],
                &parabola[i],
                "rock {i}: the parabola's ten calls (ROM dump)"
            );
            assert!(
                ys[10..].iter().all(|v| *v == parabola[i][9]),
                "rock {i}: the landed rock holds y2 = {} for the rest of its {} calls",
                parabola[i][9],
                ys.len() - 10
            );
            assert_eq!(
                ys.len() as u32,
                argv[i].3 + 9,
                "rock {i}: `args[3] + 9` calls — ten of parabola and args[3] of hold"
            );
        }
    }

    /// The frames `gRedXSpriteTemplate` is in `gSprites` for `move_name`'s own
    /// script: `hidden` per frame from its creation frame on, the anchor its
    /// callback settled on, its `x`/`y` on that first frame, and whether the
    /// lifetime came from the declared fallback instead of its own callback.
    fn red_x_run(move_name: &str, attacker_is_player: bool) -> (Vec<bool>, i32, (i16, i16), bool) {
        let d = MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, move_name, attacker_is_player, !attacker_is_player, 0)
            .unwrap_or_else(|| panic!("{move_name} has a script"));
        let mut frames: Vec<bool> = Vec::new();
        let mut first: Option<(i32, (i16, i16), bool)> = None;
        while !a.is_done() && a.frame < 400 {
            a.tick();
            match a.sprites().iter().find(|sp| sp.template == "gRedXSpriteTemplate") {
                Some(sp) => {
                    if first.is_none() {
                        first = Some((
                            sp.anchor_override.unwrap_or(sp.side),
                            (sp.x, sp.y),
                            sp.default_lifetime,
                        ));
                    }
                    frames.push(MoveAnim::sprite_hidden(sp));
                }
                None if first.is_some() => break,
                None => {}
            }
        }
        let (anchor, xy, default_lifetime) = first.expect("the red X appears");
        (frames, anchor, xy, default_lifetime)
    }

    /// M1051 / `AnimRedX` / `AnimRedX_Step` (battle_anim_psychic.c:781-800):
    /// `gRedXSpriteTemplate` — the red X IMPRISON stamps on its user and ROCK
    /// TOMB leaves over its target — is on screen `args[1]` frames (the
    /// `args[1] + 1`th call runs the destroy), blinks `invisible` on
    /// `data[1] & 1` over the call window `data[1] > data[0] - 10`, and takes
    /// *neither* argv into its placement: args[0] only picks the anchor and
    /// args[1] is the lifetime.  The two scripts are
    /// data/battle_anim_scripts.s:3924 (IMPRISON, `…, ANIM_ATTACKER, 5,
    /// ANIM_ATTACKER, 40`) and :9312 (ROCK TOMB, `…, ANIM_TARGET, 5,
    /// ANIM_TARGET, 50`).
    ///
    /// The frame count and the blink's phase are the ROM's own, read off the
    /// `--monprobe` sprite table (`/tmp/m1051/probe/rom/*.sprites.tsv`) and off
    /// the frame-by-frame pixel diff the sweep builds from it: ROCK TOMB's X is
    /// solid through rom 163, blinks hidden/visible on rom 164/165 …, and is
    /// gone from rom 172 — 50 frames, the solid head 42 of them.
    #[test]
    fn the_red_x_lives_as_long_as_its_timer() {
        // ROCK TOMB: args[1] = 50 frames, left on the target the createsprite
        // named (args[0] = ANIM_TARGET is not 0).
        let (rock, rock_anchor, rock_xy, rock_default) = red_x_run("ROCK_TOMB", true);
        assert_eq!(rock.len(), 50, "args[1] = 50 frames; the 51st call destroys it");
        assert_eq!(rock_anchor, ANIM_TARGET, "left on the createsprite placement");
        assert_eq!(rock_xy, (0, 0), "neither argv is an offset");
        assert!(!rock_default, "its own callback, not the 25-frame fallback");
        // `data[1] > 50 - 10` is false through the call with data[1] = 40 (the
        // sprite's 41st frame), so the blink covers the nine calls still up
        // after it, `invisible = data[1] & 1`: the odd calls vanish.
        assert!(rock[..41].iter().all(|h| !h), "solid until data[1] = 40");
        assert_eq!(
            rock[41..],
            [true, false, true, false, true, false, true, false, true],
            "then every odd call from data[1] = 41 on"
        );
        // IMPRISON: args[1] = 40 frames, re-placed on the *animation's
        // attacker* (args[0] = ANIM_ATTACKER = 0 moves it there).
        let (imp, imp_anchor, imp_xy, imp_default) = red_x_run("IMPRISON", true);
        assert_eq!(imp.len(), 40, "args[1] = 40 frames");
        assert_eq!(imp_anchor, ANIM_ATTACKER, "args[0] = 0 re-places it on the user");
        assert_eq!(imp_xy, (0, 0), "neither argv is an offset");
        assert!(!imp_default, "its own callback, not the fallback");
        assert!(imp[..31].iter().all(|h| !h), "solid until data[1] = 30");
        assert_eq!(
            imp[31..],
            [true, false, true, false, true, false, true, false, true],
            "the same window, shifted by the shorter timer"
        );
        // A foe attacker gets its own anchor without the script changing.
        let (foe_imp, foe_anchor, _, _) = red_x_run("IMPRISON", false);
        assert_eq!(foe_anchor, ANIM_ATTACKER, "the attacker's own X_2/Y_PIC_OFFSET");
        assert_eq!(foe_imp.len(), 40, "the lifetime is the timer's alone");
    }

    /// M1035 step 0 (temporary): the port's own per-frame script timeline for
    /// one move, printed as the same columns the ROM's `endgates` probe
    /// writes (`sBattleAnimScriptPtr` / `sAnimFramesToWait` /
    /// `gAnimScriptCallback` / `gAnimVisualTaskCount`), so the two tables can
    /// be diffed line by line.
    ///
    /// Run with
    /// `cargo test -p firered-app --lib m1035_trace -- --ignored --nocapture`.
    #[ignore = "M1035 diagnostic: prints a 240-frame timeline; run it with --ignored"]
    #[test]
    fn m1035_trace() {
        let name = std::env::var("M1035_MOVE").unwrap_or_else(|_| "ROCK_TOMB".into());
        for mv in name.split(',') {
            let d = MoveAnimsDb::shared();
            let mut a = MoveAnim::new(d, mv, true, false, 0).unwrap();
            println!("== {mv}");
            println!("frame\tpc\top\twait\tcb\ttasks\tsprites\tcounted\tsum");
            for _ in 0..240 {
                if a.is_done() {
                    break;
                }
                let before = a.spawn_log.len();
                a.tick();
                let op = a.entry.get(a.pc).map(|c| c.op()).unwrap_or("END");
                let counted = a.sprites.iter().filter(|s| s.counted).count();
                let spawned: Vec<String> = a.spawn_log[before..]
                    .iter()
                    .map(|s| format!("{}:{}", s.kind, s.name))
                    .collect();
                let live: Vec<String> = a
                    .sprites
                    .iter()
                    .map(|s| {
                        let (dx, dy) = MoveAnim::offset(s);
                        format!("{}@{}({},{})d({},{})", s.template, s.age, s.x, s.y, dx, dy)
                    })
                    .collect();
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tspawn={}",
                    a.frame,
                    a.pc,
                    op,
                    a.wait,
                    match a.callback {
                        Callback::Run => "Run",
                        Callback::WaitFrames => "WAIT",
                    },
                    a.visual_tasks.len(),
                    a.sprites.len(),
                    counted,
                    a.visual_tasks.len() + counted,
                    spawned.join("+"),
                );
                if !live.is_empty() {
                    println!("    live {}", live.join(" "));
                }
            }
            println!("== {mv} done at frame {}", a.frame);
        }
    }

    #[test]
    fn waitforvisualfinish_polls_until_tasks_clear() {
        // The launch callback and this frame's AnimateSprites both run.
        let d = db(
            r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(11, 0, 63)], "CB2 retires the splat at 10; the next CB1 releases the script");
        assert_eq!(frames, 11);
    }

    /// M877 / `AnimTask_HorizontalShake` (battle_anim_ground.c:555-640): the
    /// terrain mode writes `gBattle_BG3_X` every second frame for `args[2]`
    /// writes, then in 4-write phases with the amplitude dropping one a phase,
    /// and puts the scroll back on the frame it destroys itself.
    #[test]
    fn horizontal_shake_scrolls_the_terrain_and_puts_it_back() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,5,10,50],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        let mut cpu = Vec::new();
        for _ in 0..6 {
            a.tick();
            xs.push(a.terrain_x());
            cpu.push(a.cpu_terrain_x());
        }
        // The original writes gBattle_BG3_X in RunTasks. Its VBlank copy is
        // visible one refresh later; OAM battler positions take one more.
        assert_eq!(cpu, vec![0, 13, 13, -13, -13, 13]);
        assert_eq!(xs, vec![0, 0, 13, 13, -13, -13]);
        let (frames, _) = run(&mut a, 400);
        assert_eq!(frames, 100 + 96 + 1 + 1);
        assert_eq!(a.terrain_x(), 0, "and the scroll is back where it started");
    }

    /// The battler modes: `MAX_BATTLERS_COUNT` (4) writes *both* battlers'
    /// `x2` at half the amplitude (`(offset / 2) + (offset & 1)` on the even
    /// writes, the negated half on the odd ones), a 0-3 argument only its own
    /// side, and the partner ids 2/3 destroy the task on the spot
    /// (`GetAnimBattlerSpriteId` finds no sprite for them).
    #[test]
    fn horizontal_shake_moves_battlers_by_half_the_amplitude() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,4,2,16],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..3 {
            a.tick();
        }
        // args[1] = 2 -> a 5-px amplitude: 3 px on the even write.
        let (edx, _, pdx, _) = a.mon_sprite_offsets();
        assert_eq!((edx, pdx), (3, 3), "all visible battlers take the write");
        // M881: the screen trails the write by one frame (`x2` is baked into
        // the OAM buffer the next VBlank), which is what the renderer reads.
        assert_eq!(a.drawn_mon_sprite_offsets(), (0, 0, 0, 0), "not up yet");
        a.tick();
        let (edx, _, pdx, _) = a.drawn_mon_sprite_offsets();
        assert_eq!((edx, pdx), (3, 3), "up on the next frame");
        a.tick();
        let (edx, _, pdx, _) = a.mon_sprite_offsets();
        assert_eq!((edx, pdx), (-2, -2), "and the negated half on the odd one");
        assert_eq!(
            a.drawn_mon_sprite_offsets(),
            (3, 0, 3, 0),
            "which the screen has not taken yet"
        );
        a.tick();
        assert_eq!(a.drawn_mon_sprite_offsets(), (-2, 0, -2, 0), "one frame on");

        // A single battler argument moves just that side; `ANIM_TARGET` is the
        // foe's sprite here.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,1,2,16],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..3 {
            a.tick();
        }
        let (edx, _, pdx, _) = a.mon_sprite_offsets();
        assert_eq!((edx, pdx), (3, 0), "only the target's sprite shakes");

        // The partner ids: no sprite to find, so nothing is created at all.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,2,2,16],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 100);
        assert_eq!(frames, 1, "the task is destroyed the frame it is made");
        assert_eq!(a.mon_sprite_offsets().0, 0);
    }

    /// M892 / MAGNITUDE：`AnimTask_IsPowerOver99`（battle_anim_ground.c:713-717）
    /// 只做一件事 —— 把 `gBattleAnimArgs[15] = gAnimMovePower > 99` 写进去，
    /// **同一个回调里自毁**，所以紧跟着的 `waitforvisualfinish` 隔一帧就过
    /// （M882 量过：没建模时它多等 ~24 帧，摇晃从"自己的第 28 帧"才起，真机
    /// 是激活后第 3 帧）。它写的是 **args[15]**，不是 `jumprettrue` 家族的
    /// `ARG_RET_ID`（7），所以脚本用 `jumpargeq 15, …` 读它。
    #[test]
    fn is_power_over99_is_a_one_frame_query() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_IsPowerOver99",2],
                      ["waitforvisualfinish"],
                      ["jumpargeq",15,1,"Intense"],
                      ["jumpargeq",15,0,"Regular"],
                      ["end"]],
                "Intense":[["playsewithpan",1,63],["end"]],
                "Regular":[["playsewithpan",2,63],["end"]]}"#,
        );
        // > 99 → MagnitudeIntense
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 150;
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 1, 63)], "power 150 takes the intense branch");
        assert_eq!(a.args[15], 1, "…which is what args[15] says");
        // The query never becomes a visual task, so `waitforvisualfinish` has
        // nothing to wait for (`run` 的帧数到这里是那个 SE 自己的尾巴，不是它)。
        assert!(a.visual_tasks.is_empty(), "the query leaves no task behind");
        // ≤ 99 → MagnitudeRegular
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 90;
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 2, 63)], "power 90 takes the regular branch");
        assert_eq!(a.args[15], 0);
    }

    /// M892：真机那一帧的摇晃 —— MAGNITUDE 的脚本传 `args[1] = 0`，所以振幅
    /// 是 `gAnimMovePower / 10 + 3`；那一场抽到 magnitude 8（威力 90）⇒ 12。
    #[test]
    fn magnitude_shakes_by_the_dynamic_power() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_IsPowerOver99",2],
                      ["waitforvisualfinish"],
                      ["jumpargeq",15,1,"Intense"],
                      ["goto","Regular"]],
                "Regular":[["createvisualtask","AnimTask_HorizontalShake",5,5,0,50],
                           ["waitforvisualfinish"],["end"]],
                "Intense":[["createvisualtask","AnimTask_HorizontalShake",5,5,0,50],
                           ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 90; // gBattleMovePower = gDynamicBasePower (magnitude 8)
        let mut frames = 0;
        while a.terrain_x() == 0 && frames < 60 {
            a.tick();
            frames += 1;
        }
        assert!(frames <= 5, "the shake starts right away, not after a stint: {frames}");
        assert_eq!(a.terrain_x(), 12, "90 / 10 + 3");
    }

    /// The amplitude's two sources (battle_anim_ground.c:560-563): a nonzero
    /// `args[1]` is `args[1] + 3` pixels, a zero one is `gAnimMovePower / 10 +
    /// 3` — the port's `move_power`, which the battle fills in from the move's
    /// table entry (Magnitude is the script that passes 0).
    #[test]
    fn horizontal_shake_falls_back_to_the_move_power() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_HorizontalShake",5,5,0,50],
                      ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.move_power = 100; // Earthquake's own power
        for _ in 0..3 {
            a.tick();
        }
        assert_eq!(a.terrain_x(), 13, "100 / 10 + 3");
        // The same script without a power shakes by the floor of 3.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..3 {
            a.tick();
        }
        assert_eq!(a.terrain_x(), 3, "0 / 10 + 3");
    }

    #[test]
    fn simple_palette_blend_lives_while_fade_active() {
        // AnimSimplePaletteBlend (delay 0, blend 0 -> 8): the fade singleton
        // clears after 2*(8/2)+7 = 15 updates; the binding sprite dies on
        // its first step afterwards.
        let d = db(
            r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,0,0,0,0,8,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        // The sprite dies with the fade on its fifteenth frame; the poll's own
        // frame reads the count the frame before (M1035), so the SE lands on 16.
        assert_eq!(sfx[0].0, 16, "fade 0→8 clears after 15 updates, the SE at 16");
        assert_eq!(frames, 16);
    }

    /// M875 / `UnpackSelectedBattlePalettes` (battle_anim_normal.c:320-330):
    /// the selector's bits name BG palettes 1-3, each battler's *own* OBJ
    /// palette (16 + the battler's id) and the two anim background plates'
    /// BG palettes 8/9.  The two partner bits select nothing at all: what
    /// they ask is `IsBattlerSpriteVisible(partner)` about a partner a single
    /// battle does not have.
    #[test]
    fn unpack_selected_palettes_is_the_decomps_bitfield() {
        assert_eq!(unpack_selected_palettes(F_PAL_BG, 0, 1), 0xE, "palettes 1-3");
        // The battler bits follow the *script's* attacker/target, not a fixed
        // side: the same selector names a different OBJ palette when the foe
        // is the one attacking.
        assert_eq!(unpack_selected_palettes(F_PAL_ATTACKER, 0, 1), 1 << 16);
        assert_eq!(unpack_selected_palettes(F_PAL_ATTACKER, 1, 0), 1 << 17);
        assert_eq!(unpack_selected_palettes(F_PAL_TARGET, 0, 1), 1 << 17);
        assert_eq!(unpack_selected_palettes(F_PAL_TARGET, 1, 0), 1 << 16);
        assert_eq!(unpack_selected_palettes(F_PAL_ANIM_1, 0, 1), 1 << 8);
        assert_eq!(unpack_selected_palettes(F_PAL_ANIM_2, 0, 1), 1 << 9);
        assert_eq!(
            unpack_selected_palettes(F_PAL_ATK_PARTNER | F_PAL_DEF_PARTNER, 0, 1),
            0,
            "a single battle has no partner to show"
        );
        assert_eq!(
            unpack_selected_palettes(
                F_PAL_BG | F_PAL_ATTACKER | F_PAL_TARGET | F_PAL_ANIM_1 | F_PAL_ANIM_2,
                0,
                1
            ),
            0xE | (1 << 16) | (1 << 17) | (1 << 8) | (1 << 9)
        );
    }

    /// M875: what a script's fade does once it is up.  The selector decides
    /// *which* layers move (String Shot's `F_PAL_BG` alone leaves the mon
    /// pictures and every object alone), and the coefficient that lands
    /// *stays* — the ROM's `gPlttBufferFaded` is not restored when the walk
    /// ends, it is what the field carries until the script's next
    /// `BeginNormalPaletteFade` blends it back.
    #[test]
    fn double_palette_masks_follow_roles_and_both_partners() {
        let d = db(r#"{"E":[["delay",60],["end"]]}"#);
        for attacker in 0..4 {
            for target in 0..4 {
                for (selector, selected) in [(F_PAL_ATTACKER, attacker),
                    (F_PAL_TARGET, target), (F_PAL_ATK_PARTNER, attacker ^ 2),
                    (F_PAL_DEF_PARTNER, target ^ 2)] {
                    let mut a = MoveAnim::new(&d,"TEST",true,false,0).unwrap();
                    a.configure_doubles(attacker,target,std::array::from_fn(|_|"PIKACHU".into())).unwrap();
                    a.palette_fade = Some(ScriptFade::begin(selector|F_PAL_BG|F_PAL_ANIM_1,
                        0,16,16,31,true,attacker as u8,target as u8,true));
                    let raw = a.palette_fade.unwrap().mask;
                    let fade = a.script_fade().unwrap();
                    assert_eq!(fade.mask, (1 << (16 + selected)) | 0xE | (1 << BG_ANIM_PAL_1));
                    assert_eq!(a.palette_fade.unwrap().mask,raw,"reading must not mutate fade timing/state");
                }
            }
        }
    }

    #[test]
    fn a_script_fade_names_its_layers_and_keeps_its_coefficient() {
        // F_PAL_TARGET with the player attacking: the foe's own OBJ palette.
        let d = db(
            r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,4,2,0,16,0],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut most = 0;
        let mut frames = 0;
        while !a.is_done() && frames < 200 {
            a.tick();
            frames += 1;
            let Some(f) = a.script_fade() else { continue };
            assert_eq!(f.field_coeff(), 0, "F_PAL_TARGET does not name BG 1-3");
            assert_eq!(f.plates_coeff(), 0, "nor the anim plates");
            assert_eq!(f.battler_coeff(0), 0, "nor the player's own palette");
            assert_eq!(f.target5(), [0, 0, 0], "RGB_BLACK is the scripts' 0");
            most = most.max(f.battler_coeff(1));
        }
        assert_eq!(most, 16, "the foe's picture takes the whole blend");
        // The script is held by the fade-binding sprite until the walk lands,
        // and the sprite's death does not take the coefficient with it: the
        // battle reads the *last* pass off the singleton afterwards.
        let f = a.script_fade().expect("the singleton outlives its sprite");
        assert!(!f.active());
        assert_eq!(f.battler_coeff(1), 16, "the blend stays where it landed");
        assert!(a.is_done());
    }

    /// M875: the script fade's own cadence, which is the ROM's own String
    /// Shot frames (docs/regression-m875: a `M857_SHOT` per-frame dump shows
    /// the field at 2, 4, 6, 8 and 9 exactly four frames apart).  The walk
    /// takes its first call from `BeginNormalPaletteFade` itself, the BG
    /// bank steps a unit every fourth call with delay 2, and the OBJ bank
    /// trails the BG one step behind (`PaletteFade::obj_coeff`).
    #[test]
    fn a_script_fade_steps_its_bg_bank_every_fourth_call() {
        // delay 2, 0 → 9, RGB_BLACK, F_PAL_BG | F_PAL_TARGET (so both banks
        // are readable at once).
        let d = db(
            r#"{"E":[["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,5,2,0,9,0],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut series: Vec<(u32, u8, u8)> = Vec::new();
        while !a.is_done() && a.frame < 200 {
            a.tick();
            if let Some(f) = a.script_fade() {
                // The fade's walk is writer metadata; displayed palettes are
                // the transferred shared buffer, including the birth upload.
                series.push((a.frame,
                    a.drawn_bg_palette_blend[1].map_or(0,|p|p.0),
                    a.drawn_mon_palette_blend[1].map_or(0,|p|p.0)));
            }
        }
        // Every coefficient change of the BG bank, relative to the first one.
        let mut changes: Vec<(u32, u8)> = Vec::new();
        let mut last = None;
        for (frame, bg, _) in &series {
            if Some(*bg) != last {
                changes.push((*frame, *bg));
                last = Some(*bg);
            }
        }
        let start = changes[0].0;
        let spread: Vec<(u32, u8)> = changes
            .iter()
            .map(|(frame, coeff)| (frame - start, *coeff))
            .collect();
        assert_eq!(
            spread,
            vec![(0, 0), (4, 2), (8, 4), (12, 6), (16, 8), (20, 9)],
            "the BG bank steps two units every fourth call and lands on 9"
        );
        // The OBJ bank never leads the BG one and never trails by more than
        // one step (the same relationship M862's own tests pin).
        assert!(
            series.iter().any(|(_, bg, obj)| bg > obj),
            "the two banks are one step apart in between"
        );
        for (_, bg, obj) in &series {
            assert!(bg >= obj, "the OBJ bank never leads: {series:?}");
            assert!(bg - obj <= 2, "and never trails by more than a step");
        }
    }

    #[test]
    fn bg_fade_does_not_block_visual_finish_but_blocks_waitbg() {
        // Task_FadeToBg is outside gAnimVisualTaskCount: waitforvisualfinish
        // passes immediately; waitbgfadeout holds until the out-leg (T+18).
        let d = db(
            r#"{"E":[["fadetobg",3],["waitforvisualfinish"],["playsewithpan",0,63],["waitbgfadeout"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 1, "fadetobg does not block waitforvisualfinish");
        assert_eq!(sfx[1].0, 19, "waitbgfadeout passes when state hits 2 (T+18)");
        assert_eq!(frames, 19);
    }

    #[test]
    fn lunge_sprite_lives_two_legs() {
        // Two eight-step legs. Each finishes by installing its next callback.
        let d = db(
            r#"{"E":[["createsprite","gHorizontalLungeSpriteTemplate",0,0,8,2,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 21, "two legs, callback swaps, destruction and the CB1 poll");
        assert_eq!(frames, 21);
    }

    #[test]
    fn fist_foot_counts_args2() {
        // AnimBasicFistOrFoot: WaitAnimForDuration(data[0]=args[2]=10) ->
        // destroyed on the step finding the counter 0 (T+11), the poll's own
        // frame a frame behind it (M1035).
        let d = db(
            r#"{"E":[["createsprite","gFistFootSpriteTemplate",0,2,0,0,10,1,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 13);
        assert_eq!(frames, 13);
    }

    #[test]
    fn blend_battle_anim_pal_is_args_driven() {
        // delay args[1]=0, start args[2]=0, target args[3]=4: destroyed on
        // the fourth CB2 writes 4 and retires it. CB1 resumes on frame five.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_BlendBattleAnimPal",2,1,0,0,4,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx[0].0, 5);
        assert_eq!(frames, 5);
    }

    #[test]
    fn instant_tasks_never_block() {
        // SetPsychicBackground decrements gAnimVisualTaskCount in its init.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_SetPsychicBackground",2],["playsewithpan",0,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 0, 63)], "the task is gone the same frame");
        assert_eq!(frames, 1);
    }

    #[test]
    fn pound_full_script_matches_hand_math() {
        // POUND = loadspritegfx(frame 1) -> zero-time block on frame 3:
        // SE_M_DOUBLE_SLAP(127) @ 3, pan SOUND_PAN_TARGET(63), hit splat +
        // ShakeMon(target,3,0,6,1).  The ShakeMon outlives the splat
        // (lifetime 1+6*2=13), so `end`'s gates first clear on frame 15.
        let d = firered_data::move_anims::MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, "POUND", true, false, 0).unwrap();
        // Mid-run: the zero-time block (SE, splat, ShakeMon) lands on
        // frame 4 (upload frame 1, Wait hand-back 2, idle 3, run 4).
        a.tick();
        a.tick();
        a.tick();
        a.tick();
        assert_eq!(
            a.sfx_log,
            vec![SfxEvent {
                frame: 4,
                song: 127,
                pan: 63
            }]
        );
        assert!(a.sprites.iter().any(|s| s.kind == SpriteKind::HitSplat));
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            guard += 1;
        }
        // The half wave runs its six mirrors from frame 4 and dies on frame
        // 14 (M1017: two body calls on the creation frame, then one a frame),
        // so it is the hit splat that holds `end` open to frame 15 — and
        // `clearmonbg`'s own copy three frames longer (M1023: the ROM's probe
        // clears `sMonAnimTaskIdArray[0]` on f18 with the command on f15).
        // Past both, SE_M_DOUBLE_SLAP's own pattern holds it to frame 30
        // (M1026: play on f4 + 26 = the ROM's own 30-frame POUND).
        let last_shake = a
            .fx_log
            .iter()
            .filter_map(|e| match e.kind {
                FxKind::ShakeMon { .. } => Some(e.frame),
                _ => None,
            })
            .next_back();
        assert_eq!(last_shake, Some(13), "the task's last live frame");
        assert_eq!(a.frame, 30);
    }

    /// `AnimTask_ShakeMon`'s half wave, frame for frame: M1017's `monsprites`
    /// probe read POUND's own `x2` off the ROM (`3 3 0 0 3 3 0 0`, with the
    /// task created on the frame the mon's `monbg` copy appears, and the task
    /// dead two frames after the last write).  The creation frame carries
    /// *two* body calls — the init's own `func(taskId)` and the frame's
    /// `RunTasks` pass — so the opening `+amp` is already back to 0 by the end
    /// of that frame.
    ///
    /// Two series are pinned below: what the task *writes*
    /// (`live_mon_shake`, the number the ROM's own `gSprites[]` dump carries)
    /// and what the frame *draws* (`mon_shake`, one frame later — the OAM
    /// buffer's own lag, which is why the ROM's screenshots carry the shift
    /// one frame after the write).
    #[test]
    fn shake_mon_half_wave_matches_the_rom() {
        // (target, amp_x=3, amp_y=0, repeats=6, interval=1)
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,1,3,0,6,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().0);
            drawn.push(a.mon_shake().0);
            guard += 1;
        }
        // created on frame 1: the write at 1 is clobbered in the same frame,
        // then amp on 3,4 and 7,8, and the task dies on 11 writing 0 — the
        // twelfth entry is the script's own poll frame, which only sees the
        // death on the next frame (M1035) and writes nothing.
        assert_eq!(written, vec![0, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0]);
        assert_eq!(drawn, vec![0, 3, 0, 0, 3, 3, 0, 0, 3, 3, 0, 0], "VBlank uploads the OAM built between the initializer and RunTasks");
        assert_eq!(a.frame, 12, "the task's own life + the script's own poll frame");

        // ShakeMon2 is the *full* square wave: +amp then -amp, never 0.  The
        // ROM reads (POISON STING, amp 2, repeats 5) -2 -2 +2 +2 -2 -2 +2 +2
        // and clears on the frame its last write destroys the task.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",2,1,2,0,5,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().0);
            drawn.push(a.mon_shake().0);
            guard += 1;
        }
        assert_eq!(written, vec![-2, -2, 2, 2, -2, -2, 2, 2, 0, 0]);
        assert_eq!(drawn, vec![0, -2, -2, 2, 2, -2, -2, 2, 2, 0]);
    }

    /// M1021: the same field's **vertical** half, frame for frame.  The tasks
    /// write `y2` beside `x2` with the same arithmetic, so an `amp_y`-only
    /// `ShakeMon` — ABSORB, HYDRO PUMP and DRAGON CLAW all pass `amp_x = 0`
    /// with a non-zero `amp_y` (e.g. `AnimTask_ShakeMon, 5, ANIM_TARGET, 0, 5,
    /// 5, 1`, data/battle_anim_scripts.s:5820) — walks the x series above on
    /// the other axis, and the screen takes it one frame late exactly like x.
    /// That pair of series is what `battle.rs`'s draw reads for both axes.
    #[test]
    fn shake_mon_amp_y_uses_the_same_buffered_oam_as_x() {
        // (target, amp_x=0, amp_y=3, repeats=6, interval=1)
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon",5,1,0,3,6,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn, mut xs) = (Vec::new(), Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().1);
            drawn.push(a.mon_shake().1);
            xs.push(a.live_mon_shake().0);
            guard += 1;
        }
        assert_eq!(written, vec![0, 0, 3, 3, 0, 0, 3, 3, 0, 0, 0, 0]);
        assert_eq!(drawn, vec![0, 3, 0, 0, 3, 3, 0, 0, 3, 3, 0, 0], "VBlank uploads the OAM built between the initializer and RunTasks");
        assert!(xs.iter().all(|&x| x == 0), "an amp_x of 0 never moves x");
        assert_eq!(a.frame, 12, "the task's own life + the script's own poll frame");

        // `ShakeMonInPlace` walks ±2·amp around what the sprite already carries
        // on both axes too (the x series here is the one the test above pins).
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMonInPlace",5,1,0,2,4,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().1);
            drawn.push(a.mon_shake().1);
            guard += 1;
        }
        assert_eq!(written, vec![-2, 2, 2, -2, -2, 0, 0]);
        assert_eq!(drawn, vec![0, -2, 2, 2, -2, -2, 0]);
    }

    /// `AnimTask_ShakeMon2`'s full square wave on both axes at once: with
    /// `amp_x == amp_y` the two axes carry the *same* number on every frame,
    /// live and drawn alike — the renderer's "y rides x's channel, lag
    /// included" rule, at the task level (M1021).
    #[test]
    fn shake_mon2_amp_y_mirrors_x_frame_for_frame() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",5,1,2,2,5,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut frames = 0;
        let mut prev_live = (0, 0, 0, 0);
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            let live = a.live_mon_shake();
            assert_eq!(live.0, live.1, "the write hits both axes on one frame");
            let drawn = a.mon_shake();
            assert_eq!(drawn.0, drawn.1, "…and the screen takes them together");
            assert_eq!(
                (drawn.0, drawn.1),
                (prev_live.0, prev_live.1),
                "…one frame after the write, on both"
            );
            prev_live = live;
            frames += 1;
            guard += 1;
        }
        assert_eq!(frames, 10, "five repeats, one write a frame, plus the clear");
        assert_eq!(a.live_mon_shake(), (0, 0, 0, 0), "cleared on the last write");
    }

    /// M1022: `AnimTask_TranslateMonEllipticalRespectSide` walks **both** axes,
    /// frame for frame, against the ROM's own numbers.  QUICK_ATTACK's script
    /// asks for `…RespectSide, 2, ANIM_ATTACKER, 24, 6, 1, 5` — width 24,
    /// height 6, one lap, speed 5, i.e. a 32-unit angle step and so an
    /// eight-call lap — and M1022's `monsprites` probe of the ROM's `gSprites`
    /// read the attacker's sprite (slot 20) walking `(x2, y2)` = `(16, 2)
    /// (24, 6) (16, 11) (0, 12) (-17, 11) (-24, 6)` on the six frames after the
    /// one the task was created on, with `(0, 0)` on both sides of that run.
    ///
    /// The two series below are the shake tests' pair: what the task *writes*
    /// (`live_mon_shake` — the number the ROM's dump carries, and the one the
    /// six pairs above are compared against) and what the frame *draws*
    /// (`mon_shake`, one frame later, the OAM buffer's own lag).  The creation
    /// frame carries the init's own `func(taskId)` *and* the frame's `RunTasks`
    /// pass, so the opening `(0, 0)` write is already gone by the end of it —
    /// which is exactly why the probe's first pair is `(16, 2)` and not
    /// `(0, 0)`.  The eighth and last call writes `(-17, 11)` and then clears
    /// the sprite in the same breath (that is the call that empties `data[3]`),
    /// so the whole run ends on the `(-24, 6)` above.
    #[test]
    fn translate_mon_elliptical_matches_the_rom_frame_for_frame() {
        // `createvisualtask …, 2` (the subpriority) then the script's own
        // `[animBattler, width, height, laps, speed]`.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonEllipticalRespectSide",2,0,24,6,1,5],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        // The attacker is the player, so `ANIM_ATTACKER` is the player's own
        // sprite: `live_mon_shake()` is `(enemy …, player …)`.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            let live = a.live_mon_shake();
            let paint = a.mon_shake();
            written.push((live.2, live.3));
            drawn.push((paint.2, paint.3));
            guard += 1;
        }
        assert_eq!(
            written,
            vec![
                (16, 2),
                (24, 6),
                (16, 11),
                (0, 12),
                (-17, 11),
                (-24, 6),
                (0, 0), // the dying call: `(-17, 11)` written, then cleared
                (0, 0), // the script's own poll frame: nothing writes it (M1035)
            ],
            "the live `x2`/`y2` writes — the ROM probe's own six pairs, bounded \
             by the invisible opening call and the clear"
        );
        assert_eq!(
            drawn,
            vec![
                (0, 0),
                (0, 0),
                (16, 2),
                (24, 6),
                (16, 11),
                (0, 12),
                (-17, 11),
                (-24, 6),
            ],
            "BuildOamBuffer precedes the elliptical task; its uploaded OAM appears on the next refresh"
        );
        assert_eq!(a.frame, 8, "the task's own life + the script's own poll frame");
        assert_eq!(
            (a.live_mon_shake().2, a.live_mon_shake().3),
            (0, 0),
            "the dying call leaves the sprite home"
        );
        assert_eq!((a.mon_shake().2, a.mon_shake().3), (-24, 6),
            "the uploaded OBJ still carries the last position built before the clear");
    }

    /// The other half of the same task: `...RespectSide`
    /// (src/battle_anim_mon_movement.c:369-374) negates the width when the
    /// **attacker** is not on the player's side — `GetBattlerSide
    /// (gBattleAnimAttacker) != B_SIDE_PLAYER` — which mirrors the path on the
    /// x axis only; the height (and so the whole y series) is untouched.  The
    /// plain `AnimTask_TranslateMonElliptical` does no such thing: SUBMISSION
    /// passes its `-18` itself.
    #[test]
    fn translate_mon_elliptical_respect_side_mirrors_the_foe_only() {
        let respect = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonEllipticalRespectSide",2,0,24,6,1,5],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let plain = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonElliptical",2,0,24,6,1,5],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let xs = |d: &MoveAnimsDb, attacker_is_player: bool| {
            let mut a = MoveAnim::new(d, "TEST", attacker_is_player, !attacker_is_player, 0).unwrap();
            let mut xs = Vec::new();
            let mut ys = Vec::new();
            let mut guard = 0;
            while !a.is_done() && guard < 300 {
                a.tick();
                let live = a.live_mon_shake();
                // Both runs write the attacker's sprite: slot 0 for the
                // player, slot 1 for the foe.
                let (x, y) = if attacker_is_player { (live.2, live.3) } else { (live.0, live.1) };
                xs.push(x);
                ys.push(y);
                guard += 1;
            }
            (xs, ys)
        };
        let (player_x, player_y) = xs(&respect, true);
        let (foe_x, foe_y) = xs(&respect, false);
        // Seven writes and the script's own poll frame behind the task (M1035).
        assert_eq!(player_x, vec![16, 24, 16, 0, -17, -24, 0, 0]);
        // The mirror is on the *amplitude* before the `>> 8`, so the two paths
        // are not each other's exact negation: `(-24 * 181) >> 8` floors to
        // -17 where `-(24 * 181 >> 8)` would be -16.
        assert_eq!(foe_x, vec![-17, -24, -17, 0, 16, 24, 0, 0]);
        assert_eq!(foe_y, player_y, "only the width is mirrored");
        assert_eq!(player_y, vec![2, 6, 11, 12, 11, 6, 0, 0]);

        let (plain_x, _) = xs(&plain, false);
        assert_eq!(plain_x, player_x, "the plain task never mirrors");
    }

    /// Two laps of the same wheel (TAIL_WHIP's own `…RespectSide, 2, 0, 12, 4,
    /// 2, 3`: width 12, height 4, two laps, speed 3 → a 32-call lap): the wrap
    /// that empties `data[5]` counts the lap down and only the *second* one
    /// destroys the task, so the series repeats on the second lap and the task
    /// dies at the 64th call — on the frame after the one it would have ended
    /// on had the first lap been the last.
    #[test]
    fn translate_mon_elliptical_counts_laps_before_it_dies() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_TranslateMonEllipticalRespectSide",2,0,12,4,2,3],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            xs.push(a.live_mon_shake().2);
            guard += 1;
        }
        // 64 calls: the creation frame's two, then one a frame, the last of
        // them the one that destroys the task — plus the script's own poll
        // frame, which only sees the death on the next one (M1035).
        assert_eq!(xs.len(), 64);
        assert_eq!(a.frame, 64);
        assert_eq!(xs[31], 0, "the first lap's wrap lands on the origin");
        assert_ne!(xs[30], 0, "…and the write before it is still off it");
        assert_eq!(xs[32..62], xs[0..30], "the second lap repeats the first");
        assert_eq!(xs[62], 0, "the 64th call clears the sprite and dies");
        assert_eq!(xs[63], 0, "and the poll frame behind it writes nothing");
    }

    /// Two shake tasks on the same sprite write *one* field, like the ROM's
    /// `gSprites[].x2`: a `ShakeMon2` pair cancels itself (each flip reads the
    /// value the other just wrote) while the half wave's two tasks agree.
    #[test]
    fn two_shakes_on_one_sprite_share_the_field() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",2,1,2,0,6,1],
                     ["createvisualtask","AnimTask_ShakeMon2",2,1,2,0,6,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut written = Vec::new();
        for _ in 0..4 {
            a.tick();
            written.push(a.live_mon_shake().0);
        }
        // Both tasks flip on the same frames, so the second reads the value
        // the first just wrote and puts it straight back: the sprite parks on
        // whatever the creation frame's last write left (`-amp` here), instead
        // of alternating the way a single task does.
        assert_eq!(written, vec![-2, -2, -2, -2]);
    }

    /// The sides the shake tasks can and cannot reach in a single battle:
    /// GROWL's second task names side 3 (the target's partner) and the ROM
    /// destroys it on the spot — the first one is the only shake there is.
    #[test]
    fn shake_sides_without_a_partner_never_move_anything() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon2",2,3,1,0,9,1],["delay",4],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..6 {
            a.tick();
            assert_eq!(a.mon_shake(), (0, 0, 0, 0));
        }
    }

    /// `AnimTask_ShakeMonInPlace` walks ±2·amp *around* the offset the sprite
    /// already carries and hands back a half step (src/battle_anim_mon_movement
    /// .c:198-250).  (amp 2, shakes 4, delay 1) walks `-2 +2 -2 +2`: the init
    /// adds `+amp`, the first body call is the even one and takes `2·amp` back
    /// off, and the last write is the `-amp/2` half step that lands on 0.
    #[test]
    fn shake_mon_in_place_walks_around_the_current_offset() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMonInPlace",2,1,2,0,4,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (mut written, mut drawn) = (Vec::new(), Vec::new());
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            written.push(a.live_mon_shake().0);
            drawn.push(a.mon_shake().0);
            guard += 1;
        }
        assert_eq!(written, vec![-2, 2, 2, -2, -2, 0, 0]);
        assert_eq!(drawn, vec![0, -2, 2, 2, -2, -2, 0]);
    }

    /// `AnimTask_Splash` (MUD_SPORT): one hop is 38 body calls — eight frames
    /// of `+3` steps to 24, eight flat at 24, the thirteen-frame case 2 (twelve
    /// `-2` writes and the bare switch) and case 3's nine, the last of which is
    /// the affine table's `END` that zeroes y2.  The port writes the decomp's
    /// own arithmetic into the sprite-offset field (`live_mon_shake`), which is
    /// why the hop rides the renderer like a shake does.
    #[test]
    fn anim_task_splash_walks_mud_sports_y2() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_Splash",2,0,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut dy = Vec::new();
        let mut guard = 0;
        while !a.is_done() && guard < 400 {
            a.tick();
            // The attacker is the player here: the 4th component.
            dy.push(a.live_mon_shake().3);
            guard += 1;
        }
        let mut hop: Vec<i32> = (1..=8).map(|k| 3 * k).collect(); // 3 … 24
        hop.extend(std::iter::repeat(24).take(8)); // the flat case 1
        hop.extend((1..=12).map(|k| 24 - 2 * k)); // 22 … 0
        hop.push(0); // case 2's switch frame writes nothing
        hop.extend(std::iter::repeat(0).take(9)); // case 3, END on the last
        assert_eq!(hop.len(), 38);
        assert_eq!(&dy[..38], &hop[..], "the first hop");
        assert_eq!(&dy[38..76], &hop[..], "the second hop repeats it");
        // …plus the `waitforvisualfinish` poll frame that sees the last call's
        // death (M1035).
        assert_eq!(dy.len(), 77, "two hops, and the script a frame behind");
        assert_eq!(a.frame, 77, "38 calls a hop, created on the first frame");
    }

    /// `AnimTask_Splash` with a hop count of 0 destroys itself inside its own
    /// init, and the hop count is what bounds the task: six hops (MUD_SPORT's
    /// own call) is 228 frames of the task, and the script's own `end` rides
    /// the poll frame that reads the last call's death (M1035) — 229.
    #[test]
    fn anim_task_splash_ends_after_the_last_hop() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_Splash",2,0,6],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut guard = 0;
        while !a.is_done() && guard < 400 {
            a.tick();
            guard += 1;
        }
        assert_eq!(a.frame, 229, "6 hops x 38 frames, + the poll frame");
        assert_eq!(a.live_mon_shake().3, 0, "the last END clears y2");
        assert!(a.visual_tasks.is_empty(), "and the task is gone");

        let d = db(r#"{"E":[["createvisualtask","AnimTask_Splash",2,0,0],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        assert!(a.visual_tasks.is_empty(), "0 hops queues nothing at all");
        assert_eq!(a.live_mon_shake().3, 0, "and never moves the mon");
    }

    /// `AnimTask_SmokescreenImpact`: the init spawns the four-quadrant puff on
    /// the target and destroys the task on the spot, so it never holds a
    /// `waitforvisualfinish` — the ROM's `gAnimVisualTaskCount` nets to zero on
    /// the frame the script creates it (which is what the port's task list has
    /// to show).  The quadrants themselves are *not* in that count either (the
    /// ROM makes them with `CreateSprite`) and their sheet is outside the
    /// port's asset table, so the arm spawns nothing yet: the notes carry the
    /// measurement of what the placeholder pixels would cost.
    #[test]
    fn anim_task_smokescreen_impact_leaves_the_count_alone() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_SmokescreenImpact",2],
                     ["delay",20],["end"]]}"#,
        );
        // The target is the player, so the puff lands on the player's mon.
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        a.tick();
        assert!(
            a.visual_tasks.is_empty(),
            "the task destroys itself where it spawned"
        );
        assert!(
            !a.counted_sprite_alive(),
            "and the quadrants are not in gAnimVisualTaskCount"
        );
        assert!(
            !a.sprites()
                .iter()
                .any(|s| s.template.contains("SmokescreenImpact")),
            "the unrenderable sheet's quadrants are not spawned"
        );
        for _ in 0..20 {
            a.tick();
            assert!(a.visual_tasks.is_empty());
        }
    }

    /// `AnimTask_ShakeBattleTerrain` (`ShakeBattleTerrain`): ROCK_TOMB's seven
    /// calls.  The task writes the two BG3 registers outright and toggles them
    /// once a shake, so the terrain's scroll is the *live* value on the frame
    /// it is written — the port's `terrain_x` is read straight (no OAM lag,
    /// unlike the battlers' `x2`).  ROCK_TOMB's own arguments are
    /// `[2, 0, 10, 1]` (the opening shake) and `[0, 2, 3, 1]` (the four that
    /// follow the falling rocks).
    #[test]
    fn anim_task_shake_battle_terrain_toggles_and_restores() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeBattleTerrain",2,2,0,10,1],
                     ["waitforvisualfinish"],
                     ["createvisualtask","AnimTask_ShakeBattleTerrain",2,0,2,3,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        // The creation frame spends the init's own call (which only walks
        // `tTimer` down from 1) and the frame's task pass — the toggle — so the
        // scroll is already at -2 on the first frame the test can look at.
        a.tick();
        let mut xs = vec![a.terrain_x()];
        let mut ys = vec![a.terrain_y()];
        for _ in 0..17 {
            a.tick();
            xs.push(a.terrain_x());
            ys.push(a.terrain_y());
        }
        let mut want = Vec::new();
        for k in 0..9 {
            let x = if k % 2 == 0 { -2 } else { 2 };
            want.extend(std::iter::repeat(x).take(2));
        }
        assert_eq!(xs, want, "nine shakes of +/-2, every second frame");
        assert_eq!(ys, vec![0; 18], "yOffset 0 never moves the vertical");
        assert_eq!(a.visual_tasks.len(), 1, "still on the list");

        // The tenth toggle is the one that empties `tNumShakes`: it restores
        // both registers in the same call it destroys itself in.  The script's
        // `waitforvisualfinish` only sees that death on the next frame (M1035:
        // the poll reads the counter the frame before it ran), so the second
        // task is created one frame behind it.
        a.tick();
        assert_eq!(a.terrain_x(), 0, "the tenth toggle restores the scroll");
        assert!(
            a.visual_tasks.is_empty(),
            "the script's wait has not seen the death yet"
        );
        a.tick();
        assert_eq!(
            a.visual_tasks.len(),
            1,
            "the wait passes a frame on, and the second task is created behind it"
        );

        // The vertical half: `[0, 2, 3, 1]` puts the register on `-2` with its
        // opening toggle and leaves it there — the ROM's `gBattle_BG3_Y ==
        // -tYOffset` compares a **u16** against a negative `int` and can never
        // be true, so the middle `0` the source reads as reachable is not.
        // M1034 measured the ROM's own register (0x02022982) at 0xFFFE for four
        // frames per group while `tNumShakes` walked 3→2→1, which is this
        // sequence: held at -2 until the third toggle resets it.  The
        // horizontal register stays at 0: its offset is 0, so the toggle cannot
        // move it.
        let mut ys = vec![a.terrain_y()];
        let mut xs = vec![a.terrain_x()];
        for _ in 0..4 {
            a.tick();
            ys.push(a.terrain_y());
            xs.push(a.terrain_x());
        }
        assert_eq!(
            ys,
            vec![-2, -2, -2, -2, 0],
            "held at -2 until the destroying toggle restores it"
        );
        assert_eq!(xs, vec![0; 5], "yOffset-only shakes leave the scroll alone");
        assert!(a.visual_tasks.is_empty());
        // The same one-frame lag on this side's gate: `end` lands on the poll
        // frame behind the destroying call.
        a.tick();
        assert!(a.is_done(), "and the script's own end rides the last call");
    }

    /// `AnimTask_RotateMonToSideAndRestore` (`RotateMonToSide`): PECK's tilt,
    /// `[3, -768, ANIM_TARGET, 2]`.  Every call adds the step to the rotation
    /// and writes the compensation `SetBattlerSpriteYOffsetFromRotation` puts
    /// on the sprite — `|sin(rot)| >> 3` — which M1027's ROM probe read off
    /// PECK's target sprite as `2 4 7 4 2` over five frames, then 0 on the
    /// reset.  `mon_rotation` is the task's own write (what a ROM probe's
    /// `gOamMatrices` reading pairs with frame for frame) and
    /// `drawn_mon_rotation` the same value one frame on — the channel
    /// `battle.rs` draws the tilt from (M1029); the frame count is what bounds
    /// PECK's `waitforvisualfinish`.
    #[test]
    fn anim_task_rotate_mon_to_side_walks_pecks_rotation() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonToSideAndRestore",2,3,-768,1,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        // The attacker is the player, so the target is the enemy: slot 1, the
        // second component of `live_mon_shake` and the *first* of the rotation
        // channel's `(enemy, player)` pair.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        let mut rots = Vec::new();
        let mut drawn = Vec::new();
        for _ in 0..5 {
            a.tick();
            ys.push(a.live_mon_shake().1);
            rots.push(a.mon_rotation().0);
            drawn.push(a.drawn_mon_rotation().0);
        }
        assert_eq!(ys, vec![2, 4, 7, 4, 2], "the ROM probe's own five values");
        assert_eq!(
            rots,
            vec![
                Some(-768),
                Some(-1536),
                Some(-2304),
                Some(-1536),
                Some(-768),
            ],
            "3 + 3 calls: out to -2304 and back"
        );
        // The renderer's channel is the same values one frame on — the OAM
        // builds its matrix a frame after `SetSpriteRotScale` wrote it, which
        // is the lag the x/y half of the same channel already carries (M1029).
        assert_eq!(
            drawn,
            vec![
                None,
                Some(-768),
                Some(-1536),
                Some(-2304),
                Some(-1536),
            ],
            "the drawn tilt is the write of the frame before"
        );
        a.tick();
        assert_eq!(a.live_mon_shake().1, 0, "the reset puts the sprite back");
        assert_eq!(a.mon_rotation().0, Some(0), "the reset is an identity matrix");
        assert_eq!(
            a.drawn_mon_rotation().0,
            Some(-768),
            "the screen still carries the write of the frame before"
        );
        assert!(
            !a.tick(),
            "the script's own end lands on the frame after the last call"
        );
        // The poll sees the task's death only on this frame (M1035: it reads
        // the counters the frame before it ran), so the channel draws the reset
        // the sixth call wrote — and the battle drops the animation on this
        // very frame (`!MoveAnim::tick()`), so nothing renders through it.
        assert_eq!(
            a.drawn_mon_rotation().0,
            Some(0),
            "the frame it ends on drew the reset"
        );
        assert!(a.visual_tasks.is_empty(), "six calls: two legs of three");
        assert!(a.is_done(), "the script's own wait passes with it");
        assert_eq!(a.frame, 7);

        // The mirror: with the named battler on the player's side the step
        // keeps its sign and the tilt runs the other way.  The same call with
        // the target *on the player's side* is the un-mirrored case, and the
        // sine's own shape shows the difference — `0 1 2 1 0` rather than
        // PECK's `2 4 7 4 2` (the ROM's own table is `-19 -38 -56` for the
        // mirrored rotation against `+6 +12 +18` for this one).
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut ys = Vec::new();
        let mut rots = Vec::new();
        for _ in 0..5 {
            b.tick();
            ys.push(b.live_mon_shake().3);
            rots.push(b.mon_rotation().1);
        }
        assert_eq!(ys, vec![2, 4, 7, 4, 2], "the sine's magnitude is the same");
        assert_eq!(
            rots,
            vec![Some(768), Some(1536), Some(2304), Some(1536), Some(768)],
            "but the player's own sprite turns the other way"
        );
    }

    /// `AnimTask_RotateMonSpriteToSide` (`RotateMonToSide::to_side`), mode 2,
    /// on the **foe's** sprite: LOW_KICK's own call, `[6, 384, ANIM_TARGET, 2]`.
    /// The named battler is the target and the target is the enemy, so `data[7]`
    /// is 0: the walk keeps the script's sign (no mirror) and
    /// `SetBattlerSpriteYOffsetFromRotation` never runs — which is exactly what
    /// M1030's ROM probe read off LOW_KICK's target sprite: the matrix walks
    /// `(255,6,-6,255) (255,18,-18,255) … (249,-56,56,249)` — `384 … 2304` —
    /// and back, with the sprite's own `y2` sitting at 0 throughout.
    #[test]
    fn anim_task_rotate_mon_sprite_to_side_walks_low_kicks_foe() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonSpriteToSide",2,6,384,1,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        // The attacker is the player, so the target is the enemy — the channel's
        // `(enemy, player)` halves and `live_mon_shake`'s second slot.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut rots = Vec::new();
        let mut drawn = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..12 {
            a.tick();
            rots.push(a.mon_rotation().0);
            drawn.push(a.drawn_mon_rotation().0);
            ys.push(a.live_mon_shake().1);
        }
        assert_eq!(
            rots,
            vec![
                Some(384),
                Some(768),
                Some(1152),
                Some(1536),
                Some(1920),
                Some(2304),
                Some(1920),
                Some(1536),
                Some(1152),
                Some(768),
                Some(384),
                Some(0),
            ],
            "six calls out and six back, the last one the reset"
        );
        assert_eq!(
            ys,
            vec![0; 12],
            "a tilt of a foe's sprite gets no y compensation"
        );
        assert_eq!(
            drawn,
            vec![
                None,
                Some(384),
                Some(768),
                Some(1152),
                Some(1536),
                Some(1920),
                Some(2304),
                Some(1920),
                Some(1536),
                Some(1152),
                Some(768),
                Some(384),
            ],
            "the screen carries the write of the frame before"
        );
        assert!(a.visual_tasks.is_empty(), "twelve calls: two legs of six");
        // The destroy lands in this frame's task pass; the poll behind it reads
        // the count the frame before (M1035), so `end` follows one frame on.
        assert!(!a.is_done(), "the wait has not seen the death yet");
        a.tick();
        assert!(a.is_done(), "the script's own wait passes with it");
        assert_eq!(
            a.frame, 13,
            "the task's first call is its creation frame, the script's end the one behind it"
        );
        assert_eq!(
            a.mon_rotation().0,
            Some(0),
            "and the sprite keeps the identity matrix `ResetSpriteRotScale` wrote"
        );
    }

    /// The same task with the mon on the **player's** side: FURY_ATTACK's own
    /// call, `[4, 256, ANIM_ATTACKER, 2]`.  `data[7]` is 1 there, which is both
    /// the negation (`data[4]` runs the other way) and the y compensation —
    /// `|sin| >> 3` of the walk `-256 -512 -768 -1024` and back, the ROM's own
    /// `y2 = 1 2 3 2 1` over the middle five frames with the matrix
    /// `(255,6,-6,255) … (254,25,-25,254)` two frames behind it (M1030).
    #[test]
    fn anim_task_rotate_mon_sprite_to_side_compensates_the_players_sprite() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonSpriteToSide",2,4,256,0,2],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut rots = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..8 {
            a.tick();
            rots.push(a.mon_rotation().1);
            // Slot 0 is the player's sprite: `live_mon_shake`'s *third* value.
            ys.push(a.live_mon_shake().3);
        }
        assert_eq!(
            rots,
            vec![
                Some(-256),
                Some(-512),
                Some(-768),
                Some(-1024),
                Some(-768),
                Some(-512),
                Some(-256),
                Some(0),
            ],
            "the player's side mirrors the step the script passed"
        );
        assert_eq!(
            ys,
            vec![0, 1, 2, 3, 2, 1, 0, 0],
            "and the compensation is the ROM probe's own `1 2 3 2 1` on frames 2..6"
        );
        assert!(a.visual_tasks.is_empty(), "eight calls: two legs of four");
        assert_eq!(a.frame, 8);
        assert_eq!(a.live_mon_shake().3, 0, "the reset puts the sprite back");
    }

    /// The pair DOUBLE_EDGE's script runs (`data/battle_anim_scripts.s:816-823`):
    /// `[8, -256, ANIM_ATTACKER, 0]` and then `[8, -256, ANIM_ATTACKER, 1]`.
    /// The first is a **mode 0** leg, which destroys itself *without*
    /// `ResetSpriteRotScale` — so the sprite keeps the tilt (and the `y2`) for
    /// the frames between the two tasks, and the second task starts from
    /// `args[0] * args[1]` (the far end the ROM's init hard-codes), carrying the
    /// spin on to `4096` before its own reset.  M1030's ROM probe read the same
    /// two legs off DOUBLE_EDGE's own sprite: `y2 = 0 1 2 3 3 4 5 6` over the
    /// first eight calls, six frames of `6` with the tilt still standing, then
    /// `7 7 8 9 10 10 11 12` for the second leg and the identity matrix.
    #[test]
    fn rotate_mon_sprite_to_side_hands_a_mode_0_leg_to_the_next_task() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_RotateMonSpriteToSide",2,8,-256,0,0],
                     ["waitforvisualfinish"],["delay",5],
                     ["createvisualtask","AnimTask_RotateMonSpriteToSide",2,8,-256,0,1],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        let mut rots = Vec::new();
        for _ in 0..8 {
            a.tick();
            ys.push(a.live_mon_shake().3);
            rots.push(a.mon_rotation().1);
        }
        assert_eq!(ys, vec![0, 1, 2, 3, 3, 4, 5, 6], "the first leg's sine over 8");
        assert_eq!(
            rots.last().copied(),
            Some(Some(2048)),
            "eight calls of +256 (the mirror of -256)"
        );
        // The mode 0 leg is gone inside that same frame — and the tilt it left
        // is not: the matrix belongs to the sprite, so the frames with no task
        // on it (the script's `delay` here, DOUBLE_EDGE's own shake sprites)
        // keep drawing the walk's far end.
        assert!(a.visual_tasks.is_empty(), "mode 0 destroys without a reset");
        for _ in 0..5 {
            a.tick();
            assert!(a.visual_tasks.is_empty(), "nothing writes the sprite yet");
            assert_eq!(
                (a.mon_rotation().1, a.live_mon_shake().3),
                (Some(2048), 6),
                "the sprite keeps the tilt a task walked away from"
            );
            assert_eq!(a.drawn_mon_rotation().1, Some(2048), "…and the screen too");
        }
        // The second task: mode 1, so its init starts the walk at
        // `args[0] * args[1]` negated — the same 2048 — and its eight calls
        // carry the spin on to 4096, where it resets the sprite instead of
        // leaving it tilted.  (The `delay` swaps the callback back on the
        // frame before the creation, so the first call lands two frames on.)
        a.tick();
        assert!(a.visual_tasks.is_empty(), "the delay's own last countdown");
        a.tick();
        assert!(a.visual_tasks.is_empty(), "the wait's own last frame");
        // The first `waitforvisualfinish` released a frame later than the task
        // (M1035), so the `delay` — and everything behind it — is a frame on
        // too: the second task is created here, with its first call.
        a.tick();
        assert_eq!(a.visual_tasks.len(), 1, "the second task's own frame");
        let mut rots = vec![a.mon_rotation().1];
        let mut ys = vec![a.live_mon_shake().3];
        for _ in 0..7 {
            a.tick();
            rots.push(a.mon_rotation().1);
            ys.push(a.live_mon_shake().3);
        }
        assert_eq!(
            rots,
            vec![
                Some(2304),
                Some(2560),
                Some(2816),
                Some(3072),
                Some(3328),
                Some(3584),
                Some(3840),
                Some(0),
            ],
            "the unwinding leg carries on from the far end, then resets"
        );
        // The ROM's own last call writes `y2 = 12` and leaves it standing —
        // `ResetSpriteRotScale` does not touch the field — and takes it back
        // down with the `gSlideMonToOriginalPosSpriteTemplate` it creates two
        // frames later (M1030's probe read `9 7 4 2 0` off the ROM's own
        // sprite).  The port's slide-to-original-pos is still a bare countdown,
        // so the reset clears the compensation here instead: the sprite is
        // square *and* unshifted from the frame the walk ends on.
        assert_eq!(ys, vec![7, 7, 8, 9, 10, 10, 11, 0], "…with the sine over 8");
        assert_eq!(
            (a.mon_rotation().1, a.live_mon_shake().3),
            (Some(0), 0),
            "the reset squares the sprite again"
        );
        assert!(!a.is_done(), "the poll has not seen the death yet");
        a.tick();
        assert!(
            a.is_done(),
            "the script's own end lands the frame after the last call"
        );
    }

    /// BPRE v1.0 AnimTask_ElectricBolt and its uncounted child sprites.
    #[test]
    fn thunderbolt_orb_and_flashing_sparks_match_the_original_callbacks() {
        let d = db(r#"{"E":[["createsprite","gThunderboltOrbSpriteTemplate",1,3,44,0,0,3],
            ["createsprite","gSparkElectricityFlashingSpriteTemplate",1,4,0,0,32,44,0,40,2,-32765],
            ["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        // BPRE frames 105 and 107..110. Frame 106 retains the previous OAM.
        for (x, y, spark_hidden, orb_hidden) in [
            (26,17,false,false), (29,-13,true,false), (6,-32,true,false),
            (-23,-23,true,true), (-32,6,false,true),
        ] {
            a.tick();
            let orb = &a.sprites()[0];
            let spark = &a.sprites()[1];
            assert_eq!(MoveAnim::offset(spark), (x,y));
            assert_eq!(MoveAnim::sprite_hidden(spark), spark_hidden);
            assert_eq!(MoveAnim::sprite_hidden(orb), orb_hidden);
            assert_eq!(spark.anchor_override, Some(ANIM_TARGET));
            assert_eq!(MoveAnim::sprite_tile_layout(spark), Some((16,16,8)));
        }
        for _ in 5..43 { a.tick(); }
        assert_eq!(a.sprites().len(), 2);
        a.tick();
        assert_eq!(a.sprites().len(), 1);
        assert!(MoveAnim::sprite_hidden(&a.sprites()[0]));
        a.tick();
        assert!(a.sprites().is_empty());
    }

    #[test]
    fn electric_bolt_segments_match_the_original_spawn_pattern_and_oam() {
        for wide in [false, true] {
            let script = format!(r#"{{"E":[["createvisualtask","AnimTask_ElectricBolt",5,0,-44,{}],["delay",40],["end"]]}}"#, i32::from(wide));
            let d = db(&script);
            let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
            a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            for frame in 0..24 {
                a.tick();
                let mut expected = Vec::new();
                for i in 0..5 {
                    if (2*i..2*i+14).contains(&frame) {
                        let tile = if wide { 8 + i%4*4 } else { i%4 };
                        expected.push((176, 12+i*16, if wide {16} else {8}, 16, tile));
                    }
                }
                let actual: Vec<_> = a.sprites().iter().map(|sp| {
                    assert!(!sp.counted);
                    assert_eq!((sp.oam_priority, sp.subpriority), (2, 2));
                    let (w, h, tile) = MoveAnim::sprite_tile_layout(sp).unwrap();
                    (a.anchor(sp.side).coord_x() + i32::from(sp.x),
                     a.pic_offset_y_side(sp.side) + i32::from(sp.y), w, h, tile)
                }).collect();
                assert_eq!(actual, expected, "callback {frame}, wide {wide}");
            }
        }
    }

    #[test]
    fn anim_task_electric_bolt_runs_eleven_calls() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ElectricBolt",5,0,-44,0],
                     ["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for frame in 1..=10 {
            a.tick();
            assert_eq!(a.visual_tasks.len(), 1, "alive on call {frame}");
        }
        a.tick();
        assert!(a.visual_tasks.is_empty(), "the eleventh call destroys it");
        // The destroy lands in the frame's task pass, and the script's own
        // poll reads the count as of the frame before (M1035): `end` follows
        // on the twelfth.
        assert!(!a.is_done(), "the poll has not seen the death yet");
        a.tick();
        assert!(a.is_done(), "and the script's own end follows it");
        assert_eq!(a.frame, 12);
        assert_eq!(a.sprites().len(), 5);
        assert!(a.sprites().iter().all(|sp| !sp.counted),
                "the five remaining segments do not hold Cmd_end");
    }

    /// `AnimTask_CreateSpotlight` (ENCORE / FLATTER): the init arms window 1
    /// and destroys the task in the same callback, so the
    /// `waitforvisualfinish` right behind it does not cost a frame — the same
    /// accounting its twin `AnimTask_RemoveSpotlight` already had.  (The
    /// window planes themselves are not in the port's renderer, so the visible
    /// effect is the same either way; what changes is the script's timeline.)
    #[test]
    fn anim_task_create_spotlight_leaves_the_count_alone() {
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_CreateSpotlight",2],
                     ["waitforvisualfinish"],["delay",16],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.tick();
        assert!(a.visual_tasks.is_empty(), "nothing queued");
        assert!(!a.counted_sprite_alive(), "and no sprite either");
        let (frames, _) = run(&mut a, 60);
        assert_eq!(frames, 19, "the delay's own switch frame, then end");
    }

    #[test]
    fn every_move_terminates_within_budget() {
        let d = MoveAnimsDb::shared();
        let mut worst = 0u32;
        let mut total_sfx = 0usize;
        for name in d.move_names() {
            let mut a = MoveAnim::new(d, name, true, false, 0)
                .unwrap_or_else(|| panic!("{name} has no entry"));
            let mut guard = 0;
            while !a.is_done() && guard < 2000 {
                a.tick();
                guard += 1;
            }
            assert!(a.is_done(), "{name} did not terminate in 2000 frames");
            worst = worst.max(a.frame);
            total_sfx += a.sfx_log.len();
        }
        assert_eq!(d.move_names().len(), 356);
        assert!(worst < 2000, "worst-case animation ran {worst} frames");
        assert!(total_sfx > 500, "suspiciously few SFX events: {total_sfx}");
    }
    /// A `call` whose label runs off its own end falls through to the label
    /// after the *caller* — the interpreter must keep `entry_name` in step
    /// with `entry`, or the fall-through lands inside (or right after) the
    /// callee (SWALLOW re-ran its `SwallowEffect` this way, docs/regression-m458).
    #[test]
    fn call_fallthrough_uses_the_callers_label() {
        let text = r#"{
          "moves": {"TEST": {"id": 1, "entry": "E"}},
          "labels": {
            "E": [["call", "Helper"]],
            "Helper": [["delay", 1], ["return"]],
            "Wrong": [["delay", 60]],
            "Done": [["end"]]
          },
          "label_order": ["E", "Helper", "Wrong", "Done"]
        }"#;
        let d: MoveAnimsDb = serde_json::from_str(text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).expect("entry");
        let mut guard = 0;
        while !a.is_done() && guard < 200 {
            a.tick();
            guard += 1;
        }
        assert!(a.is_done(), "the script terminates");
        assert!(
            a.frame < 12,
            "the fall-through must reach Done, not Wrong (ran {} frames)",
            a.frame
        );
    }

    /// M554: the move animations' own cries (`SoundTask_PlayCry*`,
    /// src/battle_anim_sound_tasks.c:126-300) land in `cry_log` with the side
    /// the script named.
    #[test]
    fn cry_tasks_log_their_side_and_mode() {
        use firered_data::cries::CryMode;
        // Howl's script: `createvisualtask SoundTask_PlayCryHighPitch, 2, 0`
        // (data/battle_anim_scripts.s:5066-5070) — one high-pitched cry for
        // ANIM_ATTACKER (0).
        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayCryHighPitch",2,0],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        run(&mut a, 300);
        assert_eq!(a.cry_log.len(), 1);
        assert_eq!(a.cry_log[0].mode, CryMode::HighPitch);
        assert_eq!(a.cry_log[0].side, 0);
        assert!(a.attacker_is_player());

        // Roar / Growl: `SoundTask_PlayDoubleCry, 2, side, ROAR|GROWL` plays
        // one mode now and the other once the cry is through
        // (src/battle_anim_sound_tasks.c:158-230) — the second is CRY_HOLD_FRAMES
        // behind the first.
        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayDoubleCry",2,1,2],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        run(&mut a, 300);
        let modes: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
        assert_eq!(modes, vec![CryMode::Roar1, CryMode::Roar2]);
        assert_eq!(a.cry_log[1].frame - a.cry_log[0].frame, CRY_HOLD_FRAMES);
        assert!(a.cry_log.iter().all(|c| c.side == 1), "ANIM_TARGET's cry");
        assert!(!a.attacker_is_player(), "the foe swung this one");

        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayDoubleCry",2,0,255],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        run(&mut a, 300);
        let modes: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
        assert_eq!(modes, vec![CryMode::Growl1, CryMode::Growl2]);

        // Hyper Voice: the reversed echo, then its tail
        // (src/battle_anim_sound_tasks.c:240-300).
        let d = db(r#"{"E":[["createvisualtask","SoundTask_PlayCryWithEcho",2],
                     ["createvisualtask","SoundTask_WaitForCry",5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        run(&mut a, 300);
        let modes: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
        assert_eq!(modes, vec![CryMode::EchoStart, CryMode::EchoEnd]);
        assert_eq!(a.cry_log[1].frame - a.cry_log[0].frame, CRY_HOLD_FRAMES);
    }

    /// The four real moves that carry these tasks do emit through them: the
    /// interpreter runs the shipped scripts, so this is what pins the port's
    /// dispatch to the actual labels.
    #[test]
    fn the_sound_moves_emit_their_cries() {
        use firered_data::cries::CryMode;
        let db = MoveAnimsDb::shared();
        let want: [(&str, Vec<CryMode>); 4] = [
            ("HOWL", vec![CryMode::HighPitch]),
            ("ROAR", vec![CryMode::Roar1, CryMode::Roar2]),
            ("GROWL", vec![CryMode::Growl1, CryMode::Growl2]),
            ("HYPER_VOICE", vec![CryMode::EchoStart, CryMode::EchoEnd, CryMode::EchoStart, CryMode::EchoEnd]),
        ];
        for (name, modes) in want {
            let mut a = MoveAnim::new(db, name, true, false, 0)
                .unwrap_or_else(|| panic!("{name} has an animation script"));
            let mut guard = 0;
            while !a.is_done() && guard < 2000 {
                a.tick();
                guard += 1;
            }
            let got: Vec<CryMode> = a.cry_log.iter().map(|c| c.mode).collect();
            assert_eq!(got, modes, "{name}");
            assert!(
                !a.cry_log.is_empty(),
                "{name}: the cry tasks must not be skipped"
            );
            // Every cue's `side` names a battler the single-battle layout has.
            assert!(a.cry_log.iter().all(|c| c.side == 0 || c.side == 1), "{name}");
        }
    }

    /// M866: Water Gun's droplet (`gWaterGunDropletSpriteTemplate`) is a real
    /// affine-anim sprite — the script spawns three of them over the impact —
    /// so the run's own sprite log carries them and the animation lasts until
    /// the last one's `args[4]` flight is over (the ROM's own timeline).
    #[test]
    fn water_gun_spawns_its_wobbling_droplets() {
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let mut a = MoveAnim::new(db, "WATER_GUN", true, false, 0).expect("script");
        let mut guard = 0;
        let mut droplets = 0;
        let mut with_affine = 0;
        while !a.is_done() && guard < 400 {
            a.tick();
            guard += 1;
            for s in a.sprites.iter() {
                if s.template == "gWaterGunDropletSpriteTemplate" && s.age == 0 {
                    droplets += 1;
                    if s.affine.is_some() {
                        with_affine += 1;
                    }
                }
            }
        }
        assert_eq!(droplets, 3, "the script's three droplets");
        assert_eq!(with_affine, 3, "each carries its affine runner");
        assert!(guard >= 100, "the animation runs past the droplets: {guard}");
    }

    /// M571: spawn one sprite/task by itself, wait it out, and report the
    /// frame the trailing SE lands on — the ported lifetime plus the spawn
    /// frame.  Reverting a template to the declared default (`Fixed { total:
    /// 25 }`) moves this number, so every assertion below doubles as an
    /// undo-tripwire for that one port.
    fn spawn_end_frame(spawn: &str) -> u32 {
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 400);
        assert_eq!(sfx.len(), 1, "the trailing SE still plays");
        assert_eq!(frames, sfx[0].0, "the SE lands on the last frame");
        frames
    }

    /// AnimBowMon (src/battle_anim_effects_1.c:4451-4556): args[0] picks the
    /// phase chain — Step1's data[0]=6 TranslateSpriteLinearById leg plus
    /// Step1_Callback's four rotation frames, Step2's four linear frames,
    /// Step3 counting data[0] past 8 plus Step3_Callback's three rotation
    /// frames, and Step4 (destroy on its first step) for anything else.
    #[test]
    fn bow_mon_variant_lifetimes() {
        for (variant, end_frame) in [(0, 15), (1, 9), (2, 15), (3, 3)] {
            let got = spawn_end_frame(&format!(
                r#"["createsprite","gBowMonSpriteTemplate",0,2,{variant}]"#
            ));
            assert_eq!(got, end_frame, "BowMon variant {variant}");
        }
    }

    /// AnimAbsorptionOrb_Step (src/battle_anim_effects_1.c:2357-2373): the
    /// orb counts args[3] down in data[0] and dies on the step after it
    /// reaches 0.
    #[test]
    fn absorption_orb_counts_down_args3() {
        let long = spawn_end_frame(
            r#"["createsprite","gAbsorptionOrbSpriteTemplate",0,2,0,0,0,30]"#,
        );
        let short = spawn_end_frame(
            r#"["createsprite","gAbsorptionOrbSpriteTemplate",0,2,0,0,0,10]"#,
        );
        assert_eq!((short, long), (13, 33), "args[3] sets the orb's life, + the poll frame");
    }

    /// AnimTask_ShakeTargetBasedOnMovePowerOrDmg_Step
    /// (src/battle_anim_mon_movement.c:872-940): one mirror every args[1]+1
    /// frames, destroyed on the args[2]th one.
    #[test]
    fn shake_target_based_on_move_power_or_dmg_is_args_driven() {
        let spaced = spawn_end_frame(
            r#"["createvisualtask","AnimTask_ShakeTargetBasedOnMovePowerOrDmg",2,0,1,10,1,0]"#,
        );
        // args[1] = 0 packs the mirrors back to back: 4 mirrors of one frame.
        let packed = spawn_end_frame(
            r#"["createvisualtask","AnimTask_ShakeTargetBasedOnMovePowerOrDmg",2,0,0,4,1,0]"#,
        );
        assert_eq!((spaced, packed), (22, 6));
    }

    /// AnimTask_MetallicShine_Step (src/battle_anim_dark.c:833-862):
    /// data[10] sweeps +4 a frame to 128 (a 32-frame pass) and the task dies
    /// at the end of the third pass.
    #[test]
    fn metallic_shine_is_three_sweeps() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_MetallicShine",2,0,0,0,0]"#);
        assert_eq!(frames, 101, "three sweeps including BG1 upload, clear and final poll");
    }

    /// AnimTask_BlendSpriteColor_Step2 (src/battle_anim_utility_funcs.c:184-215):
    /// AnimTask_BlendBattleAnimPalExclude and AnimTask_BlendParticle both
    /// enter through `StartBlendAnimSpriteColor`, so the already-ported
    /// delay + |args[3]-args[2]|*(delay+1) formula covers all three.
    #[test]
    fn blend_exclude_and_blend_particle_share_the_step2_formula() {
        // delay 2, start 0, end 4: 2 + 4*3 = 14 frames.
        let exclude = spawn_end_frame(
            r#"["createvisualtask","AnimTask_BlendBattleAnimPalExclude",2,1,2,0,4,0]"#,
        );
        let particle =
            spawn_end_frame(r#"["createvisualtask","AnimTask_BlendParticle",2,1,2,0,4,0]"#);
        assert_eq!((exclude, particle), (16, 16));
    }

    /// The runner's own clock (M866): a `duration`-carrying frame adds its
    /// scales once a frame until it lands, a `duration`-less one *sets* them,
    /// and `AFFINEANIMCMD_JUMP(0)` sends the cursor back to the top.
    ///
    /// The droplet's table (`sAffineAnim_AcidPoisonDroplet`,
    /// src/battle_anim_poison.c:129-134) is the smallest real one:
    /// `FRAME(-0x10, +0x10, 0, 6)`, `FRAME(+0x10, -0x10, 0, 6)`, `JUMP(0)`.
    /// From 0x100/0x100 the first frame walks the scales down to 0x0A0/0x160
    /// and the jump restarts them, so the wobble is ±0x60 around 1:1.
    #[test]
    fn affine_anim_frames_add_and_jump_restarts() {
        use firered_data::move_anim_gfx::AffineOp;
        let table = vec![
            AffineOp::Frame { x: -0x10, y: 0x10, rot: 0, dur: 6 },
            AffineOp::Frame { x: 0x10, y: -0x10, rot: 0, dur: 6 },
            AffineOp::Jump { target: 0 },
        ];
        let mut anim = AffineAnim::new(table.clone());
        anim.tick(); // BeginAffineAnim: the first frame is applied on the spot
        assert_eq!((anim.x_scale, anim.y_scale), (0xF0, 0x110), "one step in");
        assert_eq!(anim.delay, 5, "a duration-6 frame arms 6 - 1 delay frames");
        anim.tick();
        assert_eq!((anim.x_scale, anim.y_scale), (0xE0, 0x120), "one step a frame");
        // The frame's six applications (one at the apply, five in the delay)
        // leave it at 0xA0/0x160; the next tick moves to the second frame,
        // which walks back up, and the jump restarts the first from wherever
        // the second left it — the ROM's accumulate-then-jump behaviour.
        let mut steps = Vec::new();
        for _ in 0..40 {
            anim.tick();
            steps.push((anim.x_scale, anim.y_scale, anim.ended));
        }
        assert!(steps.contains(&(0xA0, 0x160, false)), "frame 0's last step");
        assert!(steps.iter().any(|(x, _, _)| *x == 0x100), "it crosses 1:1 again");
        assert!(!anim.ended, "a jump never ends the table");
    }

    /// The droplet's own table, straight out of the shipped assets: from 1:1
    /// the first frame walks the scales one step a frame, the second walks
    /// them back, and `JUMP(0)` restarts the first from wherever the second
    /// left it — the ±0x10-a-step wobble the ROM's Water Gun droplets carry
    /// across the whole flight (M866: the oracle scene's frame is one of
    /// these; the matrix it feeds is `sprite_matrix`).
    #[test]
    fn droplet_affine_table_wobbles_the_scales() {
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        let table = gfx
            .template("gWaterGunDropletSpriteTemplate")
            .and_then(|t| t.affine.as_ref())
            .expect("the droplet's affine table")
            .variants[0]
            .clone();
        let mut anim = AffineAnim::new(table);
        let mut seq = Vec::new();
        for _ in 0..25 {
            anim.tick();
            seq.push((anim.x_scale, anim.y_scale));
        }
        assert_eq!(seq[0], (0xF0, 0x110), "the first frame's own step");
        assert_eq!(seq[5], (0xA0, 0x160), "its sixth step is the last");
        assert_eq!(seq[11], (0x100, 0x100), "the second frame walks back to 1:1");
        assert_eq!(seq[12], (0xF0, 0x110), "and the jump restarts it");
        assert!(
            seq.iter().all(|(x, y)| *x + *y == 0x200),
            "the wobble only ever trades the two axes"
        );
        assert!(!anim.ended, "the table has no end command");
    }

    /// `duration == 0` means *absolute* (src/sprite.c:1327-1340): the frame
    /// sets the scales outright instead of adding to them.
    #[test]
    fn affine_anim_zero_duration_sets_the_scales() {
        use firered_data::move_anim_gfx::AffineOp;
        let table = vec![
            AffineOp::Frame { x: 0x180, y: 0x180, rot: 0, dur: 20 },
            AffineOp::Frame { x: 0x80, y: 0x80, rot: 0, dur: 0 },
            AffineOp::End,
        ];
        let mut anim = AffineAnim::new(table);
        anim.tick();
        assert_eq!((anim.x_scale, anim.y_scale), (0x280, 0x280), "the first adds");
        // Twenty applications later the cursor reaches the zero-duration
        // frame, which *sets* the scales outright; the End behind it stops
        // the table on the following step.
        for _ in 0..20 {
            anim.tick();
        }
        assert_eq!((anim.x_scale, anim.y_scale), (0x80, 0x80), "absolute");
        anim.tick();
        assert!(anim.ended, "the end command stops it");
    }

    /// `sprite_matrix` is the OAM matrix the renderer samples through: 1:1 at
    /// rest (`0x100, 0, 0, 0x100` in 8.8), with the scales divided out through
    /// `ConvertScaleParam` and the rotation's own quarter-turn.
    #[test]
    fn affine_matrix_converts_scales_and_rotation() {
        use firered_data::move_anim_gfx::AffineOp;
        let table = vec![AffineOp::Frame { x: 0x200, y: 0x200, rot: 64, dur: 0 }];
        let mut anim = AffineAnim::new(table);
        // `BeginAffineAnim` applies frame 0 on the spot.
        anim.tick();
        let (a, b, c, d) = anim.matrix();
        // A scale of 0x200 is half size: `0x10000 / 0x200 = 0x80`.
        assert_eq!((a, d), (0, 0), "a quarter turn swaps the axes");
        assert_eq!(b, -0x80);
        assert_eq!(c, 0x80);
    }

    /// The droplet template's own table is the shared one the ROM's Water Gun
    /// and Acid sprites both point at (`gAffineAnims_Droplet`), and the
    /// templates with the dummy table answer `None`.
    #[test]
    fn droplet_templates_carry_the_shared_affine_table() {
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for name in ["gWaterGunDropletSpriteTemplate", "gAcidPoisonDropletSpriteTemplate"] {
            let t = gfx.template(name).unwrap_or_else(|| panic!("{name} missing"));
            let a = t.affine.as_ref().unwrap_or_else(|| panic!("{name}: no affine"));
            assert_eq!(a.table, "gAffineAnims_Droplet");
            assert_eq!(a.variants[0].len(), 3, "two frames and the jump");
        }
        let plain = gfx.template("gTauntFingerSpriteTemplate").expect("taunt finger");
        assert!(plain.affine.is_none(), "the dummy table is not an animation");
    }

    /// sGrowAndShrinkAffineAnimCmds (src/battle_anim_effects_2.c:533-539):
    /// 12 + 24 + 12 frames of affine anim, destroyed by the end-observing
    /// RunAffineAnimFromTaskData step.
    #[test]
    fn grow_and_shrink_runs_its_affine_table() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_GrowAndShrink",2]"#);
        assert_eq!(frames, 50, "48 deltas, the END callback, then the script poll");
    }

    /// sDeepInhaleAffineAnimCmds (src/battle_anim_effects_3.c:768-776):
    /// 4 + 16 + 4 + 24 + 16 frames, then the end-observing step.
    #[test]
    fn deep_inhale_runs_its_affine_table() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_DeepInhale",2,0]"#);
        assert_eq!(frames, 67, "4 + 16 + 4 + 24 + 16 affine frames, + the poll frame");
    }

    /// AnimTask_StretchTargetUp (src/battle_anim_effects_2.c): the first step
    /// prepares sAffineAnims_StretchBattlerUp (10 + 10 frames), the ones
    /// after it run the anim out.
    #[test]
    fn stretch_target_up_runs_its_affine_table() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_StretchTargetUp",2]"#);
        assert_eq!(frames, 22, "CB1 prepares the task, CB2 runs the first of 20 scale frames, then END and the script poll");
    }

    /// AnimTask_WindUpLunge_Step1/Step2 (src/battle_anim_mon_movement.c:579-620):
    /// args[3] wind-up frames, then args[4] held frames, then args[6] lunge
    /// frames.
    #[test]
    fn wind_up_lunge_sums_its_three_legs() {
        let legs_3_4_6 = spawn_end_frame(
            r#"["createvisualtask","AnimTask_WindUpLunge",2,0,1,2,3,4,5,6]"#,
        );
        let held_only = spawn_end_frame(
            r#"["createvisualtask","AnimTask_WindUpLunge",2,0,1,2,10,0,0,7]"#,
        );
        assert_eq!((legs_3_4_6, held_only), (15, 19));
    }

    /// AnimTask_PainSplitMovement (src/battle_anim_effects_3.c:2914-2969):
    /// the first step faces the mon, then data[1] counts to 13.
    #[test]
    fn pain_split_movement_counts_to_thirteen() {
        let frames =
            spawn_end_frame(r#"["createvisualtask","AnimTask_PainSplitMovement",2,0,0]"#);
        assert_eq!(frames, 16, "1 facing frame + 13 counted frames, + the poll frame");
    }

    /// StartMonScrollingBgMask / UpdateMonScrollingBgMask
    /// (src/battle_anim_utility_funcs.c:729-830) as AnimTask_StatusClearedEffect
    /// calls it: numFadeSteps 10, fadeStepDelay 2, duration 30 — three frames
    /// per fade step up (30), the 30-frame hold, three per step down (30).
    #[test]
    fn status_cleared_effect_runs_the_scrolling_mask() {
        let frames =
            spawn_end_frame(r#"["createvisualtask","AnimTask_StatusClearedEffect",2,0]"#);
        assert_eq!(frames, 95, "BG1 upload, 90 task updates, VRAM clear, then the visual gate");
    }

    /// AnimTask_MoveSeismicTossBg (src/battle_anim_rock.c): data[0] counts to
    /// 120 before the task toggles the bg mode back and dies.
    #[test]
    fn move_seismic_toss_bg_counts_to_120() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_MoveSeismicTossBg",2]"#);
        assert_eq!(frames, 123, "120 counted frames + the call that sees 120, + the poll frame");
    }

    /// AnimTask_ShakeTargetInPattern (src/battle_anim_fire.c:1254-1286):
    /// tShakeNum counts one shake per frame and the args[0]th destroys it.
    #[test]
    fn shake_target_in_pattern_is_args_driven() {
        let seven = spawn_end_frame(
            r#"["createvisualtask","AnimTask_ShakeTargetInPattern",2,7,3,0,0]"#,
        );
        let one =
            spawn_end_frame(r#"["createvisualtask","AnimTask_ShakeTargetInPattern",2,1,3,0,0]"#);
        assert_eq!((seven, one), (9, 3));
    }

    /// The tasks whose decomp init does its side effect and then calls
    /// DestroyAnimVisualTask itself — the grayscale swap, the rainbow note
    /// palettes, the window reset, the palette-buffer copies, the screen
    /// invert — must not hold the animation for the 25-frame default.
    #[test]
    fn m571_instant_tasks_never_block() {
        for (name, operands) in [
            ("AnimTask_SetGrayscaleOrOriginalPal", "2,0,0"),
            ("AnimTask_MusicNotesRainbowBlend", "2"),
            ("AnimTask_MusicNotesClearRainbowBlend", "2"),
            ("AnimTask_RemoveSpotlight", "2"),
            ("AnimTask_SetAllNonAttackersInvisiblity", "2,0"),
            ("AnimTask_CopyPalUnfadedFromBackup", "2,0,0"),
            ("AnimTask_InvertScreenColor", "2,0,0,0"),
            ("AnimTask_AllocBackupPalBuffer", "2"),
            ("AnimTask_FreeBackupPalBuffer", "2"),
            ("AnimTask_FreeMusicNotesPals", "2"),
        ] {
            let got = spawn_end_frame(&format!(r#"["createvisualtask","{name}",{operands}]"#));
            assert_eq!(got, 1, "{name} must be gone on its spawn frame");
        }
    }

    /// M572 anchor model: the battler sprites carry sBattlerCoords' centres
    /// ((72, 80) for the player's left slot, (176, 40) for the enemy's) and
    /// a 64x64 OAM's centre-to-corner vector, and the script-side ids map
    /// onto them through the battle's sides.
    #[test]
    fn battler_anchors_carry_the_script_sides() {
        let d = db(r#"{"E":[["end"]]}"#);
        // Player attacks: ANIM_ATTACKER is the player, ANIM_TARGET the foe.
        let a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        assert_eq!((a.anchor(ANIM_ATTACKER).coord_x(), a.anchor(ANIM_ATTACKER).coord_y()), (72, 80));
        assert_eq!((a.anchor(ANIM_TARGET).coord_x(), a.anchor(ANIM_TARGET).coord_y()), (176, 40));
        // The player's back pic sits eight pixels lower (a3 TRUE) and is
        // clamped to 104; the enemy's front pic is not.
        assert_eq!(a.anchor(ANIM_ATTACKER).pic_offset_y(true), 88);
        assert_eq!(a.anchor(ANIM_TARGET).pic_offset_y(false), 40);
        assert_eq!(a.anchor(ANIM_ATTACKER).pic_top_y(), 80 - 32);
        // The enemy attacks: the same two sprites, swapped roles.
        let b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        assert_eq!(b.anchor(ANIM_ATTACKER).coord_x(), 176);
        assert_eq!(b.anchor(ANIM_TARGET).coord_x(), 72);
        // GetBattlerSpriteFinal_Y's clamp.
        let mut c = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        c.battlers[1].y = 120;
        assert_eq!(c.anchor(ANIM_ATTACKER).pic_offset_y(false), 104);
    }

    /// Self-targeted moves use the caster's actual picture, not the opposing
    /// battler's species or front/back orientation.
    #[test]
    fn picture_geometry_follows_actual_target_side() {
        let d = db(r#"{"E":[["end"]]}"#);
        for attacker_player in [false, true] {
            for target_player in [false, true] {
                let mut a = MoveAnim::new(&d, "TEST", attacker_player, target_player, 0).unwrap();
                a.species = ["CHARMANDER".into(), "ONIX".into()];
                for (role, player) in [(ANIM_ATTACKER, attacker_player), (ANIM_TARGET, target_player)] {
                    let species = if player { "CHARMANDER" } else { "ONIX" };
                    let c = firered_data::battle_bg::mon_coords(species).0;
                    let size = if player { (c.back_w as i32, c.back_h as i32) }
                               else { (c.front_w as i32, c.front_h as i32) };
                    assert_eq!(a.mon_pic_size_side(role), size);
                    assert_eq!(a.pic_offset_y_side(role), a.anchor(role).pic_offset_y_of(species, player));
                }
                if attacker_player == target_player {
                    assert_eq!(a.pic_offset_y_side(ANIM_ATTACKER), a.pic_offset_y_side(ANIM_TARGET));
                    assert_eq!(a.mon_pic_size_side(ANIM_ATTACKER), a.mon_pic_size_side(ANIM_TARGET));
                }
            }
        }
    }

    #[test]
    fn doubles_anchors_cover_all_participants_and_same_side_targets() {
        let d = db(r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",1,2,0,0,1,2],["waitforvisualfinish"],["end"]]}"#);
        let names = ["CHARMANDER", "ONIX", "SQUIRTLE", "PIDGEY"];
        let centers = [(32,80), (200,40), (90,88), (152,32)];
        for attacker in 0..4 {
            for target in 0..4 {
                let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
                a.configure_doubles(attacker, target, names.map(str::to_string)).unwrap();
                for (role, index) in [(ANIM_ATTACKER,attacker),(ANIM_TARGET,target)] {
                    let anchor = a.anchor(role);
                    assert_eq!((anchor.x,anchor.y), centers[index]);
                    assert_eq!(a.pic_offset_y_side(role), anchor.pic_offset_y_of(names[index], index%2==0));
                    let c = firered_data::battle_bg::mon_coords(names[index]).0;
                    assert_eq!(a.mon_pic_size_side(role), if index%2==0 {
                        (c.back_w as i32,c.back_h as i32)
                    } else { (c.front_w as i32,c.front_h as i32) });
                }
                a.tick();
                assert_eq!(a.sprites().len(),1);
                assert_eq!(a.sprites()[0].side,ANIM_TARGET);
                assert!(a.configure_doubles(0,1,names.map(str::to_string)).is_err());
                run(&mut a,600);
                assert!(a.is_done());
                assert!(a.sprites().is_empty());
            }
        }
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        assert!(a.configure_doubles(4,0,names.map(str::to_string)).is_err());
        assert!(a.double_participants.is_none());
    }

    #[test]
    fn doubles_target_shake_moves_only_the_selected_partner() {
        let d = db(r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,1,3,0,10,1],["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d,"TEST",true,true,0).unwrap();
        a.configure_doubles(0,2,["CHARMANDER","ONIX","SQUIRTLE","PIDGEY"].map(str::to_string)).unwrap();
        assert_eq!(a.shake_slot(ShakeKind::Mon2,5),Some(2));
        assert_eq!(a.shake_slot(ShakeKind::Mon2,7),Some(3));
        assert_eq!(a.shake_slot(ShakeKind::Mon2,2),Some(2));
        assert_eq!(a.shake_slot(ShakeKind::Mon2,3),Some(0));
        let mut moved = false;
        let mut upload = [0, 0];
        for frame in 0..100 {
            let before_tasks = if frame == 0 { [3, 0] } else { a.shakes[2] };
            a.tick();
            assert_eq!(a.drawn_battler_offset(2), (upload[0], upload[1]));
            upload = before_tasks;
            for other in [0,1,3] { assert_eq!(a.drawn_battler_offset(other),(0,0)); }
            assert_eq!(a.drawn_battler_offset(4),(0,0));
            moved |= a.shakes[2] != [0,0];
            for other in [0,1,3] { assert_eq!(a.shakes[other],[0,0]); }
            if a.is_done() { break; }
        }
        assert!(moved);
        assert!(a.is_done());
        assert_eq!(a.shakes,[[0,0];4]);
    }

    /// M572 / AnimTask_SlideOffScreen (battle_anim_mon_movement.c:626-672):
    /// args[0]'s battler slides args[1] px a frame and the task dies once its
    /// sprite passes DISPLAY_WIDTH + 32.  The foe starts on x = 176, so two
    /// px a frame needs 49 steps.
    #[test]
    fn slide_off_screen_walks_the_target_off() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_SlideOffScreen",2,1,2]"#);
        assert_eq!(frames, 51, "176 + 2*49 > 272, + the poll frame");
        // The player's own slot (x = 72) sliding the other way needs 27
        // steps: 72 - 4*27 = -36 < -32.
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_SlideOffScreen",2,0,-4]"#);
        assert_eq!(frames, 29, "72 - 4*27 < -32, + the poll frame");
    }

    /// The partner cases need a visible partner and anything else is
    /// invalid: both destroy the task inside the init, so nothing queues.
    #[test]
    fn slide_off_screen_ignores_the_partner_cases() {
        for which in [2, 3, 7] {
            let got = spawn_end_frame(&format!(
                r#"["createvisualtask","AnimTask_SlideOffScreen",2,{which},2]"#
            ));
            assert_eq!(got, 1, "args[0]={which} must not block");
        }
    }

    /// M572 / AnimWavyMusicNotes (battle_anim_effects_1.c:5336-5410): the
    /// note flies from the attacker's anchor (72, 88) at CalcVelocity's
    /// fixed 40 sixteenths a frame and dies once it passes x = 256.
    #[test]
    fn wavy_music_note_lives_until_it_leaves_the_screen() {
        let frames = spawn_end_frame(
            r#"["createsprite","gWavyMusicNotesSpriteTemplate",1,2,7,1,0]"#,
        );
        assert_eq!(frames, 76, "x = (72 << 4) + 40n > 256 << 4 at n = 74, + the poll frame");
    }

    /// M857 / AnimTranslateStinger (battle_anim_bug.c:350-388): Poison Sting's
    /// needle is placed on the *attacker's* anchor — the script's ANIM_TARGET
    /// operand only picks the subpriority — aimed at the target's centre plus
    /// its own args[2]/args[3], rotated onto that line, and flown there over
    /// args[4] callbacks of `StartAnimLinearTranslation`.
    #[test]
    fn poison_stings_needle_flies_from_the_attacker_to_the_target() {
        let d = db(r#"{"E":[["createsprite","gLinearStingerSpriteTemplate",1,2,20,0,-8,0,20],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        // The scene's own battle: a Lv5 CHARMANDER against the rival's
        // SQUIRTLE, whose picture offsets place the anchors at (72, 98) and
        // (176, 52) — the two coordinates the ROM's own needle dump carries.
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        let mut path = Vec::new();
        for _ in 0..25 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), MoveAnim::sprite_rot(sp), sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        assert_eq!((up.0, up.1), (20, 0));
        assert_eq!(up.4, Some(ANIM_ATTACKER), "the script flags ANIM_TARGET");
        assert_eq!(up.2, (3, -2), "972/589 in 8.8, floored, on the chained call");
        // The rotation the hardware reads is `rot >> 8` — 0xD6 is 300.9°, and
        // the needle's own art (a vertical 2x14 bar) then points along the
        // flight vector (76, -46).
        assert_eq!(up.3.map(|r| r >> 8), Some(0xD6));
        // The whole flight is the ROM's own needle dump, frame for frame
        // (tools/mgba/stinger_probe.lua: x2/y2 of ANIM_TAG_NEEDLE in
        // gSprites, frames 24205-24225 of the docs/regression-m857 run), and
        // it ends with the swap frame the stored callback costs.
        assert_eq!(
            path[..21].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [
                (3, -2), (7, -4), (11, -6), (15, -9), (18, -11), (22, -13),
                (26, -16), (30, -18), (34, -20), (37, -23), (41, -25), (45, -27),
                (49, -29), (53, -32), (56, -34), (60, -36), (64, -39), (68, -41),
                (72, -43), (75, -46), (75, -46)
            ]
        );
        assert!(path[21].is_none(), "destroyed on the twenty-second call");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gLinearStingerSpriteTemplate",1,2,20,0,-8,0,20]"#), 23);
    }

    /// M857 / AnimWaterGunDroplet (battle_anim_water.c:769-777): the droplet
    /// starts on the *target* (its init is `InitSpritePosToAnimTarget`, which
    /// keeps CreateSprite's own coordinates) and falls to `args[2]`/`args[4]`
    /// away — the decomp reads data[4] twice, so Water Gun's three droplets
    /// carry their duration as the y offset as well.
    #[test]
    fn water_gun_droplets_fall_from_the_target() {
        let d = db(r#"{"E":[["createsprite","gWaterGunDropletSpriteTemplate",0,2,0,-15,0,15,55],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..60 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime);
        let up = path[0].unwrap();
        // The target's centre (176, 40) with args[0]/args[1] on top; the
        // createsprite flags the attacker, the callback overrules it.
        assert_eq!((up.0, up.1), (0, -15));
        assert_eq!(up.3, Some(ANIM_TARGET));
        // 256 in 8.8 a frame: one pixel down a call for each of the 55 the
        // speed names, then the swap frame the stored callback costs.
        assert_eq!(up.2, (0, 1));
        assert_eq!(path[9].unwrap().2, (0, 10));
        assert_eq!(path[53].unwrap().2, (0, 54));
        assert_eq!(path[54].unwrap().2, (0, 55), "the args[4]th call arrives");
        assert_eq!(path[55].unwrap().2, (0, 55), "the swap frame holds it");
        assert!(path[56].is_none(), "…and the next call destroys it");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gWaterGunDropletSpriteTemplate",0,2,0,-15,0,15,55]"#), 58);
    }

    /// M870 / AnimJumpKick → AnimSlideHandOrFootToTarget → AnimTravelDiagonally
    /// (battle_anim_fight.c:428-436, :416-426, battle_anim_mons.c:1482-1510):
    /// JUMP KICK's hand/foot sits on args[5]'s battler — the script names the
    /// *target*, whatever the createsprite's own anim_battler byte says — and
    /// flies to that same battler's anchor over args[4] callbacks.
    /// `AnimTravelDiagonally` runs its init twice (:1496-1506), so args[0]/
    /// args[1] land twice, and args[6] is zeroed before the flight so both
    /// calls take the `respectMonPicOffsets = TRUE` arm.
    #[test]
    fn jump_kicks_hand_and_foot_flies_onto_the_target() {
        let d = db(r#"{"E":[["createsprite","gJumpKickSpriteTemplate",0,2,-16,8,0,0,10,1,1,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..13 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        // The target's own origin, args[0]/args[1] twice: x = 2 * -16 (the
        // attacker stands left of the target, so the offset keeps its sign)
        // and y = 2 * 8.
        assert_eq!((up.0, up.1), (-32, 16));
        assert_eq!(up.3, 1, "StartSpriteAnim(args[6]) — the foot's frame");
        assert_eq!(up.4, Some(ANIM_TARGET), "args[5] parks it on the target");
        // |32| << 8 / 10 = 819 and |16| << 8 / 10 = 409 a call (the y one's
        // low bit carries its sign), floored by `>> 8` — the same 8.8
        // accumulator Poison Sting's needle uses, then the stored callback's
        // own swap frame.
        assert_eq!(
            path[..11].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [(3, -1), (6, -3), (9, -4), (12, -6), (15, -7),
             (19, -9), (22, -11), (25, -12), (28, -14), (31, -15), (31, -15)]
        );
        assert!(path[11].is_none(), "destroyed on the twelfth call");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gJumpKickSpriteTemplate",0,2,-16,8,0,0,10,1,1,1]"#), 13);
    }

    /// M1028 / `gKarateChopSpriteTemplate` (battle_anim_fight.c:88-97): KARATE
    /// CHOP's template *is* `AnimSlideHandOrFootToTarget` — the callback
    /// `AnimJumpKick` forwards to — so KARATE CHOP's `createsprite` has to run
    /// the jump kick's machine with the chop's own args: anim frame 3 (the left
    /// hand), args[1] = 0 (no upward placement) and args[7] = 0 (no y-flip).
    /// The port used to fall through to `DEFAULT_SPRITE_LIFETIME`'s 24 frames,
    /// which is the whole of KARATE CHOP's +13 (M1026 §7.7).
    #[test]
    fn karate_chops_hand_is_the_jump_kick_machine_without_the_flip() {
        let spawn = r#"["createsprite","gKarateChopSpriteTemplate",0,2,-16,0,0,0,10,1,3,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..13 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)
            }));
        }
        assert!(
            !a.spawn_log[0].default_lifetime,
            "the audit must see a ported callback"
        );
        let up = path[0].unwrap();
        // The target's own origin, args[0] twice: x = 2 * -16, and y = 2 * 0 —
        // the one argv the chop does not share with the jump kick.
        assert_eq!((up.0, up.1), (-32, 0));
        assert_eq!(up.3, 3, "StartSpriteAnim(args[6]) — the hand's frame");
        assert_eq!(up.4, Some(ANIM_TARGET), "args[5] parks it on the target");
        // args[2] = args[3] = 0, so the aim is the target's own X_2/Y_PIC_OFFSET
        // 32 px to the right: |32| << 8 / 10 = 818 a call, floored by `>> 8`,
        // then `LinearFlight::step`'s swap call and the destroy after it.
        assert_eq!(
            path[..11].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [(3, 0), (6, 0), (9, 0), (12, 0), (15, 0),
             (19, 0), (22, 0), (25, 0), (28, 0), (31, 0), (31, 0)]
        );
        assert!(path[11].is_none(), "destroyed on the twelfth call");
        assert_eq!(
            spawn_end_frame(spawn),
            13,
            "eleven frames up — the ROM's chop sprite lives f7–f17 (M1026 §7.7) — + the poll frame"
        );
        // The enemy attacking mirrors args[0] the same way (SetAnimSpriteInitialXOffset
        // already flips a positive offset toward the other battler), and the chop's
        // args[7] = 0 keeps the *y* half of the jump kick's own flip off.
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        b.tick();
        let foe = b.sprites().first().unwrap();
        assert_eq!((foe.x, foe.y), (32, 0));
    }

    /// M1028 / AnimCrossChopHand / `AnimCrossChopHand_Step`
    /// (battle_anim_fight.c:512-536): the hand is placed on the *target* (every
    /// anim sprite is created there, src/battle_anim.c:395-399), flies 20 px
    /// side-and-up over thirty calls, holds eleven, and then takes the
    /// eight-call flight across — `data[2] = x - x2` with `x += x2` first, i.e.
    /// from where it is to the mirror of its base, `-2 * x2`.  The second hand
    /// (args[2] != 0) goes the other way and is the OAM's hFlip.
    #[test]
    fn cross_chop_hands_sweep_out_hold_and_cross() {
        let spawn = r#"["createsprite","gCrossChopHandSpriteTemplate",0,2,0,0,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..53 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                let (ox, oy) = MoveAnim::offset(sp);
                // `AnimCrossChopHand_Step` moves the sprite's own base when it
                // lays the second leg (`x += x2`, then x2 = 0), so the position
                // on screen is the base plus the live offset, as the renderer
                // draws it.
                (sp.x as i32 + ox, sp.y as i32 + oy, sp.variant, sp.flip)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime);
        // The bare target's own origin for args[0] = args[1] = 0, on the left
        // hand's frame (the template's anim table starts at
        // `sAnims_HandsAndFeet[3]` and the callback never calls
        // `StartSpriteAnim`).
        assert_eq!(
            ((path[0].unwrap().0, path[0].unwrap().1), path[0].unwrap().2, path[0].unwrap().3),
            ((0, 0), 3, (false, false))
        );
        // `|20| << 8 / 30 = 170` a call, sign in bit 0 → 171 accumulating to
        // exactly -20 after the thirtieth call.
        assert_eq!((path[28].unwrap().0, path[28].unwrap().1), (-19, -19));
        assert_eq!(
            (path[29].unwrap().0, path[29].unwrap().1),
            (-20, -20),
            "the thirtieth call arrives"
        );
        assert_eq!(
            (path[30].unwrap().0, path[30].unwrap().1),
            (-20, -20),
            "the swap call holds it"
        );
        // Eleven held calls: ticks 32..42, the last of which lays the leg across
        // — `x += x2` moves the base 20 px over, so the *base* changes while the
        // position on screen does not.
        assert_eq!((path[40].unwrap().0, path[40].unwrap().1), (-20, -20));
        assert_eq!(
            (path[41].unwrap().0, path[41].unwrap().1),
            (-20, -20),
            "the eleventh hold call"
        );
        // `(40 << 8) / 8 = 1280` a call → exactly +40 over the eight, so the hand
        // ends 20 px past its base, on the far side of the mon.
        assert_eq!((path[42].unwrap().0, path[42].unwrap().1), (-15, -15));
        assert_eq!(
            (path[49].unwrap().0, path[49].unwrap().1),
            (20, 20),
            "the eighth call of the leg across"
        );
        assert_eq!(
            (path[50].unwrap().0, path[50].unwrap().1),
            (20, 20),
            "the second swap call"
        );
        assert!(path[51].is_none(), "destroyed on the fifty-second call");
        assert_eq!(spawn_end_frame(spawn), 53);
        // The right hand: 20 px the other way, hflipped, same lifetime.
        let right =
            r#"["createsprite","gCrossChopHandSpriteTemplate",0,2,0,0,1]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{right},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        for _ in 0..30 {
            b.tick();
        }
        let sp = b.sprites().first().unwrap();
        let (ox, oy) = MoveAnim::offset(sp);
        // The right hand goes the *other* way, and the ROM's own truncation is
        // asymmetric: `|20| << 8 / 30` is 170, kept even for a rightward flight
        // (`&= ~1`) but bumped to 171 with the sign bit for a leftward one, so
        // thirty calls land on +19 rather than +20.
        assert_eq!((sp.x as i32 + ox, sp.y as i32 + oy), (19, -20));
        assert_eq!((sp.variant, sp.flip), (3, (true, false)));
        assert_eq!(spawn_end_frame(right), 53);
    }

    /// M1028 / AnimFistOrFootRandomPos / `…_Step` (battle_anim_fight.c:457-510):
    /// the fist lands on args[0]'s battler — DOUBLE KICK's createsprite names
    /// the attacker while args[0] = 1 parks the fist on the target — somewhere
    /// inside that mon's picture, draws its frame from args[2], carries the hit
    /// splat it makes in data[7] (created with `CreateSprite`, so out of
    /// `gAnimVisualTaskCount`) and counts args[1] calls down before both go.
    #[test]
    fn fist_foot_random_pos_counts_down_on_its_battler() {
        let spawn = r#"["createsprite","gFistFootRandomPosSpriteTemplate",0,3,1,20,1]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..22 {
            a.tick();
            path.push(
                a.sprites()
                    .first()
                    .map(|sp| (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)),
            );
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        assert_eq!(up.4, Some(ANIM_TARGET), "args[0] = 1 names the target");
        assert_eq!(up.3, 1, "StartSpriteAnim(args[2])");
        assert_eq!((up.0, up.1), (0, 0), "the mon's own X_2/Y_PIC_OFFSET");
        // No species in the test's anchors, so `mon_coords`' 64x64 default:
        // `Random() % 32` and `Random() % 16`, each signed by its own coin
        // flip, and the battler is the foe's — no -16 player-side nudge.
        assert!(up.2 .0.abs() < 32 && up.2 .1.abs() < 16, "{:?}", up.2);
        assert_eq!(path[18].unwrap().2, up.2, "the fist does not move");
        assert_eq!(path[19].unwrap().2, up.2);
        assert!(path[20].is_none(), "destroyed on the twenty-first call");
        assert!(a.sprites().is_empty());
        assert_eq!(spawn_end_frame(spawn), 22);
        // THRASH's own args: a ten-call fist at a random spot on the target.
        assert_eq!(
            spawn_end_frame(r#"["createsprite","gFistFootRandomPosSpriteTemplate",1,3,1,10,0]"#),
            12
        );
    }

    /// M1032 / AnimSlidingKick / `AnimSlidingKick_Step`
    /// (battle_anim_fight.c:547-577): LOW KICK's and ROLLING KICK's foot — the
    /// one sprite of this family that slides *itself* (`InitAnimLinearTranslation`
    /// over its own `x2`, not a battler's) while riding the target.  The port had
    /// no machine for this template at all, so the foot fell through to
    /// `DEFAULT_SPRITE_LIFETIME`'s 25 frames and held LOW KICK's
    /// `waitforvisualfinish` seven frames past the ROM's own foot (M1031 §6.1).
    #[test]
    fn sliding_kicks_foot_walks_itself_over_the_target() {
        // LOW KICK's own args: `createsprite …, ANIM_TARGET, 2, -24, 28, 40, 8, 160, 0`.
        let spawn = r#"["createsprite","gSlidingKickSpriteTemplate",1,2,-24,28,40,8,160,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{spawn},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..13 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.variant, sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        // The target's own origin plus args[0]/args[1] (`InitSpritePosToAnimTarget`'s
        // TRUE arm adds them to the X_2/Y_PIC_OFFSET the sprite was made on) and
        // the wide *foot* frame — the template's anims start at
        // `sAnims_HandsAndFeet[1]` (:147-152), not the fist.
        assert_eq!((up.0, up.1), (-24, 28));
        assert_eq!(up.3, 1, "the sheet's foot, not the fist");
        assert_eq!(up.4, Some(ANIM_TARGET), "the foot rides the target");
        // `|40| << 8 / 8 = 1280` a call, floored by `>> 8`: 5, 10 … 40.  The
        // ROM's own dump of its slot 18 reads exactly this on f7…f14 with
        // `data[0]` 7…0, `data[1]` 1280 and `data[7]` already at 160 on the
        // first frame — the creation frame carries the walk's first call, and
        // the destroy lands on the ninth (M1032 §1).  Amplitude is args[5] = 0
        // here, so `y2` never leaves 0.
        assert_eq!(
            path[..8].iter().map(|p| p.unwrap().2).collect::<Vec<_>>(),
            [(5, 0), (10, 0), (15, 0), (20, 0),
             (25, 0), (30, 0), (35, 0), (40, 0)]
        );
        assert!(path[8].is_none(), "destroyed on the ninth call (the ROM's f15)");
        assert_eq!(spawn_end_frame(spawn), 10, "eight frames up — the ROM's f7…f14, the poll one behind");
        // ROLLING KICK's args (48 px over ten calls) show the same walk's
        // truncation: `|48| << 8 / 10` is 1228, so the tenth call lands on 47
        // rather than 48 — `4 9 14 19 23 28 33 38 43 47`, the ROM's own slot 18
        // on f22…f31.
        let rolling = r#"["createsprite","gSlidingKickSpriteTemplate",0,2,-24,0,48,10,160,0]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{rolling},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d2: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut b = MoveAnim::new(&d2, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        let mut gone_at = None;
        for f in 0..13 {
            b.tick();
            match b.sprites().first() {
                Some(sp) => xs.push(MoveAnim::offset(sp).0),
                None => {
                    gone_at.get_or_insert(f);
                }
            }
        }
        assert_eq!(xs, vec![4, 9, 14, 19, 23, 28, 33, 38, 43, 47]);
        assert_eq!(gone_at, Some(10), "ten calls up, destroyed on the eleventh");
        assert_eq!(spawn_end_frame(rolling), 12);
        // A foe attacker negates args[2] (:552-553): the same 40 px walk runs
        // the other way, and `SetAnimSpriteInitialXOffset` already flips the
        // placement toward its target.
        let mut c = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut foe = Vec::new();
        for _ in 0..8 {
            c.tick();
            foe.push(c.sprites().first().map(|sp| MoveAnim::offset(sp)));
        }
        assert_eq!(foe[0].unwrap(), (-5, 0));
        assert_eq!(foe[7].unwrap(), (-40, 0));
        // Both scripts pass amplitude 0, so the wave itself is only visible
        // with a synthetic one: `y2 += Sin(data[7] >> 8, 160)` with the phase
        // stepping 160 a call — the creation frame's own call consumes phase 0
        // and leaves data[7] at 160, exactly as the ROM's dump reads.
        let wave = r#"["createsprite","gSlidingKickSpriteTemplate",1,2,-24,28,40,8,160,160]"#;
        let text = format!(
            r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[{wave},
                ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}}}"#
        );
        let d3: MoveAnimsDb = serde_json::from_str(&text).expect("test db");
        let mut e = MoveAnim::new(&d3, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..8 {
            e.tick();
            ys.push(MoveAnim::offset(e.sprites().first().unwrap()).1);
        }
        // `(160 * 6) >> 8 = 3`, `(160 * 12) >> 8 = 7`, `(160 * 18) >> 8 = 11`,
        // `(160 * 25) >> 8 = 15` — the sine table's own quarter steps.
        assert_eq!(ys, vec![0, 0, 3, 3, 7, 11, 11, 15]);
    }

    /// M870 / AnimEndureEnergy (battle_anim_effects_1.c:4812-4840): ENDURE's
    /// spark sits on args[0]'s battler (`BATTLER_COORD_X`/`Y` + args[1]/
    /// args[2]) and rises while its 24-frame table runs: data[0] counts
    /// callbacks, resets once it passes args[3] and drops the base a pixel,
    /// and the sprite dies on the callback after the table's `ANIMCMD_END`.
    #[test]
    fn endure_sparks_rise_for_their_anim_table() {
        let d = db(r#"{"E":[["createsprite","gEndureEnergySpriteTemplate",0,2,0,-24,26,2],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..27 {
            a.tick();
            path.push(a.sprites().first().map(|sp| {
                (sp.x, sp.y, MoveAnim::offset(sp), sp.anchor_override)
            }));
        }
        assert!(!a.spawn_log[0].default_lifetime, "the audit must see a ported callback");
        let up = path[0].unwrap();
        // The attacker is the player, so the spark hangs off its back
        // picture's origin: x = 72 - 24 and y = 88 - 96 + 26 (the 8 px the
        // back picture sits below the mon's own centre).
        assert_eq!((up.0, up.1), (-24, 18));
        assert_eq!(up.3, Some(ANIM_ATTACKER));
        assert_eq!(up.2, (0, 0), "no rise before its first callback");
        // Four pixels every three callbacks — 1, 2, then the reset's 1.
        let rise: Vec<i32> = path[1..25].iter().map(|p| p.unwrap().2 .1).collect();
        assert_eq!(
            rise,
            [-1, -3, -4, -5, -7, -8, -9, -11, -12, -13, -15, -16, -17, -19, -20,
             -21, -23, -24, -25, -27, -28, -29, -31, -32]
        );
        assert!(path[25].is_none(), "the END's own callback is the one that finds it");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gEndureEnergySpriteTemplate",0,2,0,-24,26,2]"#), 27);
    }

    /// M870 / SlideMonToOffsetAndBack (battle_anim_mon_movement.c:529-566):
    /// SKULL BASH's setup slides a *battler* — here the attacker's own mon —
    /// by args[1] over args[4] callbacks through
    /// `TranslateSpriteLinearByIdFixedPoint`, spends one more callback on the
    /// stored-callback swap, and snaps the mon's sub-pixel back to zero in
    /// `SlideMonToOffsetAndBack_End` only when args[5] asks for it.
    #[test]
    fn skull_bashes_setup_slides_the_attacker_and_back() {
        // The script's own pair: out to -24 (no snap back — the offset is
        // kept), then the +24 leg whose args[5] = 1 does snap it to zero.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,-24,0,0,10,0],
                              ["waitforvisualfinish"],["delay",4],
                              ["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,24,0,0,10,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        for _ in 0..40 {
            a.tick();
            // mon_sprite_offsets is (enemy, player); the attacker is the
            // player here, so the third field is the mon that slides.
            xs.push(a.mon_sprite_offsets().2);
        }
        assert_eq!(a.spawn_log.len(), 2);
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        // The ROM's own arithmetic: (-24 << 8) / 10 = -614 a callback, so the
        // accumulator walks 6140 down and `>> 8` floors to -24 — then the
        // swap frame holds it and args[5] = 0 leaves it there.  The first of
        // them is the creation frame's own call (M1031 §1: the ROM's dump
        // carries the first write on the frame the sprite is made).
        assert_eq!(
            &xs[..13],
            &[-3, -5, -8, -10, -12, -15, -17, -20, -22, -24, -24, -24, -24]
        );
        // The second leg re-seeds its accumulator from the *pixel* offset the
        // first left (the ROM's own `data[3] = x2 << 8`, :553-554), so
        // -24 << 8 = -6144 with +614 a callback lands on -4 — `>> 8` floors
        // that to -1, and `SlideMonToOffsetAndBack_End` is what puts the tail
        // pixel back.
        let s = xs
            .iter()
            .enumerate()
            .skip(13)
            .find(|(_, v)| **v > -24)
            .map(|(i, _)| i)
            .expect("the +24 leg runs");
        assert_eq!(&xs[s..s + 10], &[-22, -20, -17, -15, -13, -10, -8, -5, -3, -1]);
        assert_eq!(xs[s + 10], -1, "the swap frame holds it");
        assert_eq!(xs[s + 11], 0, "…and the end call snaps the sub-pixel back");

        // A leg that cannot land exactly on args[1] — (100 << 8) / 7 = 3657 a
        // callback, 25599 after the seventh — ends on 99, and that is the
        // frame SlideMonToOffsetAndBack_End puts back to 0.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,100,0,0,7,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..12 {
            b.tick();
            ys.push(b.mon_sprite_offsets().2);
        }
        assert_eq!(&ys[..8], &[14, 28, 42, 57, 71, 85, 99, 99]);
        assert_eq!(ys[8], 0, "the end call snaps the sub-pixel back");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSlideMonToOffsetAndBackSpriteTemplate",0,2,0,100,0,0,7,1]"#), 10);
    }

    /// M857 / AnimThrowProjectile (battle_anim_mons.c:1463-1480): Water Gun's
    /// projectile leaves the attacker for the target's centre over args[4]
    /// frames, riding `TranslateAnimHorizontalArc`'s sine of args[5] (negative
    /// arcs upward).
    #[test]
    fn water_guns_projectile_arcs_to_the_target() {
        let d = db(r#"{"E":[["createsprite","gWaterGunProjectileSpriteTemplate",0,2,20,0,0,0,40,-25],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        for _ in 0..45 {
            a.tick();
            path.push(a.sprites().first().map(|sp| (sp.x, sp.y, MoveAnim::offset(sp))));
        }
        assert!(!a.spawn_log[0].default_lifetime);
        let up = path[0].unwrap();
        assert_eq!((up.0, up.1), (20, 0), "the attacker's anchor, 20px right");
        // 537/307 in 8.8 a call, and the arc's first sine already pulls two
        // more pixels up (data[7] = 819 -> index 3 of the ROM's table).
        assert_eq!(up.2, (2, -3));
        assert_eq!(path[1].unwrap().2, (4, -6));
        // Twenty calls in the angle passes the sine's quarter turn: the arc
        // peaks at args[5] = -25px over the linear path.
        assert_eq!(path[19].unwrap().2.1, -25 + -23);
        assert!(path[40].is_none(), "destroyed on the forty-first call");
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gWaterGunProjectileSpriteTemplate",0,2,20,0,0,0,40,-25]"#), 42);
    }

    /// The M571 regression: with the note sprites modelled, GRASS_WHISTLE's
    /// twelve notes hold the animation to 163 frames (the instant rainbow
    /// tasks alone had left it at 114 while the notes' 25-frame default
    /// could not reach the ROM's 220).
    ///
    /// M875: 180 now — the script's *closing* fade-back
    /// (`createsprite gSimplePaletteBlendSpriteTemplate … F_PAL_BG, 4, 4, 0`)
    /// used to be ignored (the port only began a fade when the singleton had
    /// never been used, so the reverse blend found the slot filled and the
    /// sprite that bound to it died at once); with the singleton modelled the
    /// way `BeginNormalPaletteFade` works — a begin is a no-op only while a
    /// fade is *active* — the close runs and `waitforvisualfinish` waits it
    /// out, which is what the ROM's own script does.
    ///
    /// M1026: 219 now.  The script's `panse 224` is `SE_M_GRASSWHISTLE`, whose
    /// *sequence* is 200 frames long (the WAV stops at 1.56 s = 94); the old
    /// waveform-length model left the animation at 180 and this test passed
    /// against the model rather than the ROM (M876 §5 listed "180 / 真机 220").
    ///
    /// M1036: 220 — the ROM's own number.  The closing `waitforvisualfinish`
    /// reads its counters as of the frame before it ran (M1035, the gate patch
    /// this片 landed), which is exactly the frame the old port was short.
    #[test]
    fn grass_whistle_runs_its_notes_out() {
        let db = MoveAnimsDb::shared();
        let mut anim = MoveAnim::new(db, "GRASS_WHISTLE", true, false, 0).unwrap();
        let (frames, _) = run(&mut anim, 2000);
        assert_eq!(frames, 220);
        assert!(
            anim.sprites.is_empty(),
            "every note must have flown off screen"
        );
    }

    /// M572 / AnimTask_EruptionLaunchRocks (src/battle_anim_fire.c:754-875):
    /// The first lab batch owns the visual gate on frames 19..99. Its
    /// last rock disappears at 100, and the script resumes at 101.
    #[test]
    fn eruption_launch_rocks_releases_seven_rocks() {
        let text = r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createvisualtask","AnimTask_EruptionLaunchRocks",2],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#;
        let d: MoveAnimsDb = serde_json::from_str(text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
        let mut most = 0;
        while !a.is_done() && a.frame < 400 {
            a.tick();
            most = most.max(
                a.sprites
                    .iter()
                    .filter(|s| s.template == "gEruptionLaunchRockSpriteTemplate")
                    .count(),
            );
        }
        assert_eq!(most, 7, "one rock per sEruptionLaunchRockSpeeds entry");
        assert_eq!(a.frame, 83, "82 frames from the creation command to the next script command");
        assert!(a.sprites.is_empty(), "and every rock is gone");
    }
    /// M572 bolt framework: AnimTask_VoltTackleBolt (battle_anim_electric.c:
    /// 985-1076) fires a pair of bolts a frame, the head advancing 16px a
    /// call, until it crosses the target — 72 → 248 is eleven calls, six
    /// frames — and the task then holds until the last of the eleven bolts
    /// has lived its thirteen callbacks.
    #[test]
    fn volt_tackle_bolt_pairs_fly_until_the_last_one_dies() {
        let text = r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createvisualtask","AnimTask_VoltTackleBolt",5,0],["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#;
        let d: MoveAnimsDb = serde_json::from_str(text).expect("test db");
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut most = 0;
        while !a.is_done() && a.frame < 400 {
            a.tick();
            most = most.max(
                a.sprites
                    .iter()
                    .filter(|s| s.template == "gVoltTackleBoltSpriteTemplate")
                    .count(),
            );
        }
        assert_eq!(most, 11, "eleven 16px steps from 72 to 248");
        assert_eq!(a.frame, 21, "six frames of pairs + thirteen bolt frames, + the poll frame");
        assert!(a.sprites.is_empty(), "every bolt is gone");
    }

    /// The default branch of the head's start/end pair: args[0] = 1 starts at
    /// x = 256 and runs to -16 (seventeen calls), so the pairs fly for nine
    /// frames and the last of the seventeen bolts outlives them.
    #[test]
    fn volt_tackle_bolt_off_screen_variant() {
        let frames = spawn_end_frame(r#"["createvisualtask","AnimTask_VoltTackleBolt",5,1]"#);
        assert_eq!(frames, 24, "seventeen calls = nine frames, + thirteen, + the poll frame");
    }
    /// M572 unlocked a batch of sprite callbacks the anchor model made
    /// readable: each row spawns the template alone and waits it out, so the
    /// number is the ported lifetime plus the spawn frame — and, since M1035,
    /// plus the `waitforvisualfinish` poll frame that reads the count the
    /// frame before it ran.
    #[test]
    fn m572_unlocked_sprite_templates_hold_their_tables() {
        for (spawn, frames) in [
            // sAnim_SpinningSparkle: 5 x 3 frames + the end-observing step.
            (r#"["createsprite","gSpinningSparkleSpriteTemplate",1,2,0,0]"#, 18),
            // AnimWallSparkle: one position frame + 5+5+5+5 + the end step.
            (r#"["createsprite","gSpecialScreenSparkleSpriteTemplate",1,2,0,0,0,0]"#, 23),
            // AnimMagentaHeart: destroyed on its 60th callback.
            (r#"["createsprite","gMagentaHeartSpriteTemplate",1,2,0,0]"#, 62),
            // AnimNeedleArmSpike_Step: data[0] = args[4] then one more call.
            (r#"["createsprite","gNeedleArmSpikeSpriteTemplate",1,2,0,0,0,0,10]"#, 13),
            (r#"["createsprite","gNeedleArmSpikeSpriteTemplate",1,2,0,0,0,0,30]"#, 33),
            // AnimSmallBubblePair_Step: the args[2] counter runs out.
            (r#"["createsprite","gSmallBubblePairSpriteTemplate",1,2,0,0,10,0]"#, 13),
            // AnimSparklingStars: data[0] = args[5] drives the translation.
            (r#"["createsprite","gSparklingStarsSpriteTemplate",1,2,0,0,0,0,0,10,0,0]"#, 13),
            // AnimBreathPuff: data[0] = 52.
            (r#"["createsprite","gBreathPuffSpriteTemplate",1,2,0,0,0]"#, 55),
        ] {
            let got = spawn_end_frame(spawn);
            assert_eq!(got, frames, "{spawn}");
        }
    }
    /// M582 hardware fade: BeginHardwarePaletteFade's y walks one unit every
    /// delay+1 frames (the first unit immediately), the frame that overshoots
    /// the target arms the finish and the *next* frame's blend-register pass
    /// clears `active` (palette.c:684-760).
    #[test]
    fn hardware_fade_steps_one_unit_every_delay_plus_one_frames() {
        let mut up = HwFade::begin(3, 0, 10);
        assert_eq!(up.run_out(), 42, "11 steps of 4 frames, the first immediate");
        let mut down = HwFade::begin(3, 10, 0);
        assert_eq!(down.run_out(), 42, "the down ramp is symmetric");
        let mut fast = HwFade::begin(0, 0, 16);
        assert_eq!(fast.run_out(), 18, "delay 0 walks a unit a frame");
        assert!(!fast.active, "and the fade ends inactive");
    }

    /// The task that arms the singleton destroys itself on the first step
    /// that finds it idle, so it outlives the fade by a frame.
    #[test]
    fn hardware_fade_task_holds_until_the_fade_ends() {
        for (operands, frames) in [("248,3,0,10,0", 44), ("248,3,10,0,1", 44), ("248,0,0,16,0", 20)]
        {
            let got = spawn_end_frame(&format!(
                r#"["createvisualtask","AnimTask_HardwarePaletteFade",2,{operands}]"#
            ));
            assert_eq!(got, frames, "{operands}");
        }
    }

    /// M582 / AnimFlyingSandCrescent (battle_anim_rock.c:484-523): the
    /// crescent starts at x = -64 and crosses at args[1]/256 px a frame,
    /// dying once x + x2 passes 272 — the near edge is never tested.
    #[test]
    fn flying_sand_crescent_crosses_the_screen() {
        // 2304/256 = 9px a frame: (272 + 64) / 9 = 38 frames.
        let nine = spawn_end_frame(
            r#"["createsprite","gFlyingSandCrescentSpriteTemplate",0,40,10,2304,96,1]"#,
        );
        assert_eq!(nine, 40);
        // 2816/256 = 11px a frame: 31 frames.
        let eleven = spawn_end_frame(
            r#"["createsprite","gFlyingSandCrescentSpriteTemplate",0,40,0,2816,96,0]"#,
        );
        assert_eq!(eleven, 33);
    }
    /// M582's batch: the residual head of the M572 ranking.  Each row spawns
    /// the template/task alone and waits it out, so the number is the ported
    /// lifetime plus the spawn frame.
    #[test]
    fn m582_batch_holds_its_ported_lifetimes() {
        for (spawn, frames) in [
            // AnimTranslateWebThread: |dx| << 8 / args[2] = 42 frames for the
            // 104px gap and args[2] = 512 — the ROM's own `d0` walks 41 → 0
            // over the 42 frames its creation frame already counted (M1036's
            // dump of STRING_SHOT's `gSprites`).
            (r#"["createsprite","gWebThreadSpriteTemplate",1,2,20,0,512,20,1]"#, 44),
            // AnimEyeSparkle_Step: the 20-frame table + the end step.
            (r#"["createsprite","gEyeSparkleSpriteTemplate",1,2,0,0]"#, 23),
            // AnimBubbleEffect_Step: sAffineAnim_Bubble's 0 + 20 frames.
            (r#"["createsprite","gWaterBubbleSpriteTemplate",1,2,0,0,0]"#, 23),
            // AnimRockFragment: data[0] = args[4] then the linear countdown.
            (r#"["createsprite","gRockFragmentSpriteTemplate",1,2,0,0,0,0,12,0]"#, 15),
            // AnimLargeFlame_Step: destroyed on the args[2]th call.
            (r#"["createsprite","gLargeFlameScatterSpriteTemplate",1,2,0,0,20,0,0,0]"#, 22),
            // AnimHornHit_Step: data[1] counts args[2] down.
            (r#"["createsprite","gHornHitSpriteTemplate",1,2,0,0,10]"#, 12),
            // sStretchAttackerAffineAnimCmds: 8 frames + the end step.
            (r#"["createvisualtask","AnimTask_AttackerStretchAndDisappear",2]"#, 11),
            // Three passes over two eight-frame deltas and one LOOP, then END.
            (r#"["createvisualtask","AnimTask_DefenseCurlDeformMon",5]"#, 53),
            // sSlackOffSquishAffineAnimCmds: 56 frames + the end step.
            (r#"["createvisualtask","AnimTask_SlackOffSquish",2,0]"#, 59),
            // AnimTask_ShakeAndSinkMon runs its first step in the init and
            // dies on the args[4]th.
            (r#"["createvisualtask","AnimTask_ShakeAndSinkMon",5,0,2,0,96,30]"#, 31),
            // AnimTask_AttackerFadeFromInvisible: 16 blend steps of a0+1 calls.
            (r#"["createvisualtask","AnimTask_AttackerFadeFromInvisible",5,1]"#, 34),
            (r#"["createvisualtask","AnimTask_AttackerFadeFromInvisible",5,3]"#, 66),
        ] {
            let got = spawn_end_frame(spawn);
            assert_eq!(got, frames, "{spawn}");
        }
    }

    /// M894 / AnimGrantingStars (battle_anim_effects_1.c:4159-4171): Cosmic
    /// Power's and Wish's star moves to the *attacker's* anchor (args[2] = 0),
    /// takes args[0] through `SetAnimSpriteInitialXOffset` — -15 here, so 57 in
    /// render coordinates — and then walks `TranslateSpriteLinearFixedPoint`:
    /// args[3]/args[4] = 0/32 a call, 1px every eight calls, for args[5] calls.
    #[test]
    fn granting_stars_drift_up_and_expire() {
        let s = r#"["createsprite","gGrantingStarsSpriteTemplate",0,2,-15,0,0,0,32,60]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut path = Vec::new();
        let mut anchor = None;
        for _ in 0..64 {
            a.tick();
            path.push(a.sprites().first().map(|sp| (sp.x, MoveAnim::offset(sp))));
            if anchor.is_none() {
                anchor = a.sprites().first().map(|sp| sp.anchor_override);
            }
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback any more");
        assert_eq!(path[0].unwrap(), (-15, (0, 0)), "on the attacker, mid-frame");
        // args[2] = 0 hands the placement to the attacker's own anchor, which
        // is also where the renderer hangs it (`anchor_override`).
        assert_eq!(anchor, Some(Some(ANIM_ATTACKER)));
        assert_eq!(path[6].unwrap().1, (0, 0), "still under a pixel");
        assert_eq!(path[7].unwrap().1, (0, 1), "1px up every eight calls");
        assert_eq!(path[59].unwrap().1, (0, 7), "seven pixels by the sixtieth");
        // data[0] counted 60 calls: the call that finds it empty only installs
        // the stored destroy, so the sixty-second still draws the star and the
        // one after it does not.
        assert!(path[60].is_some(), "up on its sixty-first call");
        assert!(path[61].is_none(), "the stored DestroyAnimSprite lands next");
        assert_eq!(spawn_end_frame(s), 63);
        // The same-args copy of a foe attacker walks the initial offset the
        // other way — the sign is `SetAnimSpriteInitialXOffset`'s, not the
        // argv's — while the sprite itself stays on the attacker's anchor.
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        b.tick();
        assert_eq!(b.sprites()[0].x, 15, "`SetAnimSpriteInitialXOffset` mirrors it");
        assert_eq!(b.sprites()[0].side, ANIM_ATTACKER);
    }

    /// M894 / AnimSludgeProjectile (battle_anim_poison.c:187-205): Sludge's
    /// blob leaves the *attacker* — `InitSpritePosToAnimAttacker(sprite, 1)`
    /// with args[0]/args[1], whatever side the createsprite named — for the
    /// target's centre, at args[2] = 40 frames a flight and arcing by -30
    /// (upward), `InitAnimArcTranslation` + `TranslateAnimHorizontalArc`.
    #[test]
    fn sludge_projectile_arcs_from_the_attacker() {
        let s = r#"["createsprite","gSludgeProjectileSpriteTemplate",1,2,20,0,40,0]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        let mut path = Vec::new();
        let mut up = None;
        for _ in 0..44 {
            a.tick();
            path.push(a.sprites().first().map(|sp| MoveAnim::offset(sp)));
            if up.is_none() {
                up = a.sprites().first().map(|sp| (sp.x, sp.y, sp.anchor_override));
            }
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        // The sprite is anchored on the attacker although the script named the
        // target (the subpriority operand), and args[0] reaches it first.
        assert_eq!(up, Some((20, 0, Some(ANIM_ATTACKER))));
        // `TranslateAnimHorizontalArc` overwrites y2 from the linear half and
        // *then* adds this call's sine, so the first call already carries 2px
        // of the -30 amplitude (data[7] = 0x8000 / 40 = 819, the table's
        // index 3) on top of its 1px of rise.
        assert_eq!(path[0].unwrap(), (2, -4));
        // The sine's quarter turn lands on the twentieth call: the amplitude
        // itself plus the linear half's own -23 (4px of climb in 20 calls).
        assert_eq!(path[19].unwrap().1, -30 + -23);
        // The x half walks the 84px gap at 537/256 a call, and the ROM's own
        // truncation leaves the last of them off (536 * 40 >> 8 = 83).
        assert_eq!(path[39].unwrap().0, 83);
        assert!(path[39].is_some(), "still up on its fortieth call");
        assert!(path[40].is_none(), "the call that finds data[0] empty destroys");
        assert_eq!(spawn_end_frame(s), 42);
    }

    /// M894 / AnimVoltTackleOrbSlide (battle_anim_electric.c:900-926): the orb
    /// grows on the attacker for 41 calls and then slides 16px a call — the
    /// attacker's *own* mon sprite with it — dying once `(u16)(x + 80) > 400`.
    #[test]
    fn volt_tackle_orb_grows_then_slides_off() {
        let d = db(r#"{"E":[["createsprite","gVoltTackleOrbSlideSpriteTemplate",0,1],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut drift = Vec::new();
        let mut mon = Vec::new();
        for _ in 0..60 {
            a.tick();
            drift.push(a.sprites().first().map(|sp| MoveAnim::offset(sp).0));
            // The attacker is the player here: `mon_sprite_offsets` is
            // (enemy, player).
            mon.push(a.mon_sprite_offsets().2);
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        assert_eq!(drift[0], Some(0), "the orb only grows at first");
        assert_eq!(drift[40], Some(0), "41 calls of growth");
        assert_eq!(drift[41], Some(16), "then 16px a call");
        assert_eq!(mon[41], 16, "the attacker's own sprite slides with it");
        // (u16)(72 + 16m + 80) > 400 on the sixteenth slide, i.e. call 57.
        assert!(drift[55].is_some(), "up on its 56th call");
        assert!(drift[56].is_none(), "destroyed on the 57th");
        assert_eq!(spawn_end_frame(r#"["createsprite","gVoltTackleOrbSlideSpriteTemplate",0,1]"#), 58);
        // A foe's orb slides the other way and dies off the *left* edge: its
        // x wraps the u16 on the seventeenth slide (176 - 272 = -96).
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut off = Vec::new();
        for _ in 0..60 {
            b.tick();
            off.push(b.sprites().first().map(|sp| MoveAnim::offset(sp).0));
        }
        assert!(off[56].is_some(), "up on its 57th call");
        assert!(off[57].is_none(), "gone on the 58th");
    }

    /// M894 / AnimSleepLetterZ (battle_anim_effects_1.c:4242-4273): REST's Z
    /// sits on the attacker (args[0] = 4 toward the *player's* side, args[1] =
    /// -10 up), rises by `-(data[0] / 40)` with data[0] taking the call numbers
    /// as its run-sum, leans by `data[4] / 10`, and dies on its 61st call.
    #[test]
    fn rest_letter_z_drifts_and_expires() {
        let s = r#"["createsprite","gSleepLetterZSpriteTemplate",0,2,4,-10,16,0,0]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut seen = Vec::new();
        for _ in 0..64 {
            a.tick();
            seen.push(a.sprites().first().map(|sp| (sp.x, sp.y, MoveAnim::offset(sp))));
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        assert_eq!(seen[0].unwrap().0, 4, "args[0] to the right of the anchor");
        assert_eq!(seen[0].unwrap().1, -10, "args[1] up");
        // `data[0]` takes the call numbers as a run-sum — `data[0] += data[1]`
        // with data[1] still 0 on the first call — so it reads 0, 0, 1, 3, 6,
        // 10, 15, 21 … and `-(data[0] / 40)` first goes nonzero (its 45) on the
        // eleventh call.
        let ys: Vec<i32> = seen.iter().take(11).map(|s| s.unwrap().2 .1).collect();
        assert_eq!(ys, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1]);
        // The drift takes `data[3] * 2` a call into `data[4] / 10`, so the
        // offsets step 0, 1, 2 … as the accumulator passes 10, 20 … — 1 on the
        // sixth call, 2 on the eleventh (C division truncates toward zero).
        let xs: Vec<i32> = seen.iter().take(12).map(|s| s.unwrap().2 .0).collect();
        assert_eq!(&xs[..6], &[0, 0, 0, 0, 0, 1]);
        assert_eq!(&xs[9..], &[1, 2, 2]);
        assert!(seen[59].is_some(), "up on its sixtieth call");
        assert!(seen[60].is_none(), "the 61st destroys it");
        assert_eq!(spawn_end_frame(s), 62);
    }

    /// M894 / AnimYawnCloud (battle_anim_effects_3.c:3459-3486): the cloud
    /// starts on the *attacker* and walks to the *target* — where
    /// `Cmd_createsprite` planted it — over 64 calls, waving eight pixels with
    /// a 32-call period, then flashes four times and dies on its 66th call.
    #[test]
    fn yawn_cloud_walks_to_the_target_and_flashes_out() {
        let s = r#"["createsprite","gYawnCloudSpriteTemplate",1,5,2]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.species[0] = "CHARMANDER".into(); a.species[1] = "SQUIRTLE".into();
        let target = (
            a.anchor(ANIM_TARGET).coord_x(),
            a.pic_offset_y_side(ANIM_TARGET),
        );
        let mut seen = Vec::new();
        for _ in 0..70 {
            a.tick();
            seen.push(
                a.sprites()
                    .first()
                    .map(|sp| (MoveAnim::offset(sp), MoveAnim::sprite_hidden(sp))),
            );
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        let (offset, hidden) = seen[0].expect("up at once");
        // The first step's walk is folded in: one 64th of the way there.
        // `InitYawnCloudPosition`'s own step is (176 - 72) << 4 / 64 = 26
        // sixteenths of a pixel a call, so the first call moves it one pixel of
        // the 104 it has to walk.
        assert_eq!(offset.0, 1, "one pixel of the 104 to go");
        assert!(!hidden, "not flashing yet");
        // The walk lands on the target: 64 calls of a 1/16px accumulator.
        let (at_target, _) = seen[63].expect("still up");
        assert_eq!(at_target.0, target.0 - 72, "there on the 64th call — and past it");
        assert_eq!(seen[64].unwrap().0 .0, target.0 - 72 + 1, "the accumulator keeps walking");
        // The wave is `Sin((age * 8) & 0xFF, 8)` on top of the walk: the
        // eighth call's angle (64) is its crest, so the -6 the walk has made by
        // then shows as +2, and the sixteenth call's zero crossing (angle 128)
        // leaves the walk's own -12.
        assert_eq!(seen[7].unwrap(), ((13, 2), false));
        assert_eq!(seen[15].unwrap().0 .1, -11);
        // Past the 59th call it flashes every second call: invisible on the
        // 60th, 62th … and destroyed by the fourth count on the 66th.
        assert!(!seen[58].unwrap().1, "still solid on its 59th call");
        assert!(seen[59].unwrap().1, "flashing on its 60th");
        assert!(seen[60].unwrap().1, "and still on the 61st (the gate skips one)");
        assert!(!seen[61].unwrap().1, "solid again on the 62nd");
        assert!(seen[64].unwrap().1, "the third count leaves it invisible");
        assert!(seen[64].is_some(), "up on its 65th call");
        assert!(seen[65].is_none(), "destroyed on the 66th");
        assert_eq!(spawn_end_frame(s), 67);
    }

    /// M894 / AnimWishStar (battle_anim_effects_3.c:2077-2113): the star enters
    /// at the edge opposite the attacker (the player's at `DISPLAY_WIDTH + 16`)
    /// and flies across, dropping a mini twinkling star every third call, until
    /// `x + x2 + 32` leaves the u32 screen test — for the player's star that is
    /// the call its x2 walks past the left edge and the sum goes negative.
    #[test]
    fn wish_star_crosses_the_screen_and_sheds_starlets() {
        let s = r#"["createsprite","gWishStarSpriteTemplate",0,40]"#;
        let d = db(&format!(
            r#"{{"E":[{s},["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}}"#
        ));
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut seen = Vec::new();
        let mut starlets = Vec::new();
        for _ in 0..70 {
            a.tick();
            seen.push(
                a.sprites()
                    .iter()
                    .filter(|sp| sp.template == "gWishStarSpriteTemplate")
                    .map(|sp| (sp.x, MoveAnim::offset(sp)))
                    .next(),
            );
            if starlets.len() < 12 {
                starlets.push(
                    a.sprites()
                        .iter()
                        .filter(|sp| sp.template == "gMiniTwinklingStarSpriteTemplate")
                        .count(),
                );
            }
        }
        assert!(!a.spawn_log[0].default_lifetime, "not a fallback");
        let (x0, offset) = seen[0].expect("up at once");
        // The absolute edge minus the anchor the sprite renders from (72).
        assert_eq!(x0, DISPLAY_WIDTH as i16 + 16 - 72);
        assert_eq!(offset, (-4, 0), "the first 72 sixteenths are already in");
        // 72 a call into x2 (1px every 16/72 ≈ 0.22 calls), 16 a call into y2.
        assert_eq!(seen[9].unwrap().1 .0, -45, "72 * 10 >> 4");
        // data[1] grows 16 a call and y2 takes its `>> 8`: nothing lands until
        // the sixteenth call, whose own 1px is the first.
        assert_eq!(seen[9].unwrap().1 .1, 0);
        assert_eq!(seen[15].unwrap().1, (-72, 1));
        // A mini star every third call: the starlet is in the list from its
        // creation frame on, so ticks 1-2 carry the star alone and every third
        // tick one more appears.
        assert_eq!(starlets, [0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4]);
        assert!(seen[63].is_some(), "up on its 64th call");
        assert!(seen[64].is_none(), "destroyed on the 65th");
        assert_eq!(spawn_end_frame(s), 66);
        // A foe attacker's star enters from the left edge and crosses the
        // *right* one: `16 + x2` passes 304 on the same sixty-fifth call the
        // player's own sum wraps on.
        let mut b = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let mut foe = Vec::new();
        for _ in 0..70 {
            b.tick();
            foe.push(b.sprites().iter().find(|sp| {
                sp.template == "gWishStarSpriteTemplate"
            }).map(|sp| MoveAnim::offset(sp)));
        }
        assert_eq!(foe[0].unwrap().0, 4, "in from the left, moving right");
        assert!(foe[63].is_some(), "up on its 64th call");
        assert!(foe[64].is_none(), "gone on the 65th — the same call");
    }

    /// M894 / AnimMiniTwinklingStar (battle_anim_effects_3.c:2115-2160): the
    /// starlets the wish star sheds blink through their first 30 calls, blink
    /// the other way through 60, and `DestroySprite` ends them on the 61st —
    /// without touching `gAnimVisualTaskCount` (`CreateSpriteAndAnimate` never
    /// counted them, so no `waitforvisualfinish` can see them).
    #[test]
    fn wish_stars_starlets_blink_and_fade_uncounted() {
        let d = db(r#"{"E":[["createsprite","gWishStarSpriteTemplate",0,40],
                              ["waitforvisualfinish"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        // The starlet the third call sheds — always the *oldest* one on screen,
        // so one entry per age of its own 61-call life.
        let mut by_age: std::collections::BTreeMap<u32, bool> = Default::default();
        for _ in 0..64 {
            a.tick();
            let oldest = a
                .sprites()
                .iter()
                .filter(|sp| sp.template == "gMiniTwinklingStarSpriteTemplate")
                .max_by_key(|sp| sp.age);
            if let Some(sp) = oldest {
                by_age.insert(sp.age, MoveAnim::sprite_hidden(sp));
            }
        }
        assert_eq!(by_age.len(), 61, "ages 0..=60, one apiece");
        assert_eq!(*by_age.keys().next().unwrap(), 0, "born on its creation frame");
        assert_eq!(*by_age.keys().last().unwrap(), 60, "gone on the 61st call");
        // `data[1]` hits 2 on every second call, so the blink is on/off …
        let phase: Vec<bool> = (0..6).map(|age| by_age[&age]).collect();
        assert_eq!(phase, [false, false, true, true, false, false]);
        // … until it turns solid again and then winks out for good.
        assert_eq!(by_age[&59], false);
        assert_eq!(by_age[&60], true);
    }

    /// M1031 / SlideMonToOffset (battle_anim_mon_movement.c:500-527):
    /// LOW_KICK's attacker leg — `[0, 20, 0, 0, 4]`, i.e. the mon is walked
    /// from its own `x` to `x + 20` over four calls at `(20 << 8) / 4 = 1280`
    /// a call, and the offset is *kept* (the stored callback is a plain
    /// `DestroyAnimSprite`).  The first write is the creation frame's own
    /// call: the ROM's dump has the mon at `x2 = 5` on frame 7, the frame its
    /// `createsprite` runs on.
    #[test]
    fn slide_mon_to_offset_walks_the_mon_in_four_calls() {
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,0,20,0,0,4],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut xs = Vec::new();
        for _ in 0..8 {
            a.tick();
            // mon_sprite_offsets is (enemy, player); the attacker is the
            // player here, so the third field is the mon that slides.
            xs.push(a.mon_sprite_offsets().2);
        }
        assert_eq!(xs, [5, 10, 15, 20, 20, 20, 20, 20]);
        // The two tail calls: `TranslateSpriteLinearByIdFixedPoint` finding
        // `data[0]` empty only installs the stored callback, and the destroy
        // runs on the call after it — the mon keeps the 20 px in between.
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,0,20,0,0,4]"#), 7);
        assert!(!a.spawn_log[0].default_lifetime, "a ported callback");
    }

    /// The same template against the *foe*'s battler — DOUBLE_EDGE's second
    /// leg, `[1, -32, 0, 0, 3]`: `SlideMonToOffset` negates `args[1]` for a
    /// battler on the other side of the field, so the foe's sprite walks
    /// +32 px's worth of sub-pixels over three calls — which is 2730 a call,
    /// and `>> 8` lands the last one on 31, not 32 (the ROM's own dump reads
    /// 10, 21, 31 on frames 70-72).
    #[test]
    fn slide_mon_to_offset_mirrors_a_foe_battler() {
        // DOUBLE_EDGE's own second leg — `createsprite …, ANIM_ATTACKER, 2, 1,
        // -32, 0, 0, 3` — where the player names the *foe* as the battler.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,1,-32,0,0,3],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        // A foe *attacker* with the same +20 leg: the mirror flips its sign.
        let d2 = db(r#"{"E":[["createsprite","gSlideMonToOffsetSpriteTemplate",0,2,0,20,0,0,4],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let mut ys = Vec::new();
        for _ in 0..4 {
            a.tick();
            ys.push(a.mon_sprite_offsets().0);
        }
        assert_eq!(ys, [10, 21, 31, 31], "the foe's own sprite");
        let mut b = MoveAnim::new(&d2, "TEST", false, true, 0).unwrap();
        let mut xs = Vec::new();
        for _ in 0..4 {
            b.tick();
            xs.push(b.mon_sprite_offsets().0);
        }
        assert_eq!(xs, [-5, -10, -15, -20], "mirrored for a foe battler");
    }

    /// M1031 / SlideMonToOriginalPos (battle_anim_mon_movement.c:443-490):
    /// DOUBLE_EDGE's five-call tail, `[0, 0, 5]` from the 20 px/12 px the
    /// slide and the tilt left the mon carrying.  `data[5]`/`data[6]` are that
    /// starting sub-pixel, so each call writes `(acc >> 8) + x2` — the ROM's
    /// own dump reads `x2 = 16 12 8 4 0` and `y2 = 9 7 4 2 0` on frames
    /// 127-131, the second of them only because `>> 8` *floors* a negative
    /// accumulator ((-12 << 8) / 5 = -614, whose halves run -3, -5, -8, -10,
    /// -12).
    #[test]
    fn slide_mon_to_original_pos_lerps_the_offset_away() {
        let d = db(r#"{"E":[["createsprite","gSlideMonToOriginalPosSpriteTemplate",0,2,0,0,5],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        a.battlers[0].x2 = 20;
        a.battlers[0].y2 = 12;
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..6 {
            a.tick();
            let (ex, ey, px, py) = a.mon_sprite_offsets();
            assert_eq!((ex, ey), (0, 0), "the foe's sprite is not touched");
            xs.push(px);
            ys.push(py);
        }
        assert_eq!(xs, [16, 12, 8, 4, 0, 0]);
        assert_eq!(ys, [9, 7, 4, 2, 0, 0]);
        // The last call is `_Step`'s own `data[0] == 0` half: it clears the two
        // axes and destroys the sprite, so the animation is one call shorter
        // than `...ToOffset`'s stored-callback tail.
        assert_eq!(spawn_end_frame(
            r#"["createsprite","gSlideMonToOriginalPosSpriteTemplate",0,2,0,0,5]"#), 7);
        // LOW_KICK's `[0, 1, 4]` names the x axis alone: the y half keeps a
        // zero step (and so rides `data[6]`), and the end call leaves it —
        // only x2 is cleared.
        let d = db(r#"{"E":[["createsprite","gSlideMonToOriginalPosSpriteTemplate",0,2,0,1,4],
                              ["waitforvisualfinish"],["playsewithpan",0,63],["end"]]}"#);
        let mut b = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        b.battlers[0].x2 = 20;
        b.battlers[0].y2 = 12;
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for _ in 0..5 {
            b.tick();
            let (_, _, px, py) = b.mon_sprite_offsets();
            xs.push(px);
            ys.push(py);
        }
        assert_eq!(xs, [15, 10, 5, 0, 0]);
        assert_eq!(ys, [12, 12, 12, 12, 12], "x only: the y offset stays put");
    }

    /// M1072: the port's path to a **general table** animation — the
    /// `B_ANIM_FUTURE_SIGHT_HIT` label the delayed landing's `playanimation`
    /// names (`data/battle_scripts_1.s:3472` → `General_FutureSightHit`,
    /// `data/battle_anim_scripts.s:10804-10822`), which no `moves` entry
    /// reaches (`MoveAnimsDb::script_for` walks the move table only).
    ///
    /// The script's opening `createvisualtask AnimTask_SetAnimTargetToBattlerTarget`
    /// is a one-line redirect that destroys itself in its own callback
    /// (`battle_anim_utility_funcs.c:935-939`): it must leave **no task**
    /// behind.  Before this the name fell into the declared 25-frame default,
    /// so `spawn_log` carried a `default_lifetime` record; the cast here is
    /// the player and the target the foe, which is the redirect the port
    /// spells with the constructor argument.
    #[test]
    fn the_future_sight_hit_plays_from_its_label() {
        let db = MoveAnimsDb::shared();
        let mut a = MoveAnim::from_label(db, "General_FutureSightHit", true, false, 0)
            .expect("the general table carries the label");
        assert_eq!(a.script_label(), "General_FutureSightHit");
        let mut target_shakes = Vec::new();
        while !a.is_done() && a.frame < 2000 {
            a.tick();
            // `live_mon_shake` is (enemy, player); the target is the foe here
            // (`target_is_player == false`), so its own leg is the first pair.
            let (ex, ey, _, _) = a.live_mon_shake();
            if (ex, ey) != (0, 0) {
                target_shakes.push((ex, ey));
            }
        }
        assert!(a.is_done(), "the label's own script reaches its `end`");
        assert_eq!(a.frame, 155, "…in its own 155 frames");
        assert_eq!(target_shakes.len(), 36, "both ShakeMon legs move the target");
        assert!(
            target_shakes.iter().all(|&p| p == (4, 0)),
            "amp_x 4 on ANIM_TARGET: {target_shakes:?}"
        );
        assert_eq!(
            a.sfx_log.iter().map(|e| (e.frame, e.song, e.pan)).collect::<Vec<_>>(),
            vec![(1, 182, -64), (37, 177, 63), (46, 177, 63)],
            "SE_M_PSYBEAM then the two SE_M_SUPERSONIC cues"
        );
        assert!(
            a.spawn_log.iter().all(|s| !s.default_lifetime),
            "every spawn is a ported body — the opening redirect is not a task: {:?}",
            a.spawn_log.iter().map(|s| (&s.kind, &s.name)).collect::<Vec<_>>()
        );
        assert!(
            a.sprites.is_empty() && a.visual_tasks.is_empty(),
            "nothing left running on the last frame"
        );
        // The other orientation — the *foe's* shot at the player
        // (`BS_ATTACKER` = the foe, the redirect's `gBattlerTarget` = the
        // player).  The script is identical, so only the constructor's
        // `target_is_player` can steer the shake to the player's own leg.
        let mut b = MoveAnim::from_label(db, "General_FutureSightHit", false, true, 0)
            .expect("the general table carries the label");
        let mut player_shakes = 0;
        while !b.is_done() && b.frame < 2000 {
            b.tick();
            // `live_mon_shake` is (enemy, player): the target is the player.
            let (_, _, px, py) = b.live_mon_shake();
            if (px, py) != (0, 0) {
                player_shakes += 1;
            }
        }
        assert_eq!(b.frame, 155, "the same script runs the same length");
        assert_eq!(player_shakes, 36, "the mirrored cast shakes the player's mon");
    }

    /// The pair's other label — `B_ANIM_DOOM_DESIRE_HIT` →
    /// `General_DoomDesireHit` (`data/battle_anim_scripts.s:10824`) — opens
    /// with the same redirect, and it leaves no task there either: the
    /// `playanimation` pair both spell their target through the constructor.
    /// (The script's own `AnimTask_DoomDesireLightBeam` is still the declared
    /// default — that long tail is not this slice's, `docs/regression-m1048`
    /// §5.)
    #[test]
    fn the_target_redirect_leaves_no_task_in_the_doom_desire_label() {
        let db = MoveAnimsDb::shared();
        let mut a = MoveAnim::from_label(db, "General_DoomDesireHit", true, false, 0)
            .expect("the general table carries the label");
        let mut guard = 0;
        while !a.is_done() && guard < 2000 {
            a.tick();
            guard += 1;
        }
        assert!(a.is_done(), "the label's own script reaches its `end`");
        assert!(
            !a.spawn_log
                .iter()
                .any(|s| s.name == "AnimTask_SetAnimTargetToBattlerTarget"),
            "the redirect is not a task to wait on: {:?}",
            a.spawn_log.iter().map(|s| (&s.kind, &s.name, s.default_lifetime)).collect::<Vec<_>>()
        );
        // Its first spawn is the opening palette-blend sprite: before this the
        // redirect's 25-frame default took that slot.
        assert_eq!(a.spawn_log[0].kind, "sprite");
        assert_eq!(a.spawn_log[0].name, "gSimplePaletteBlendSpriteTemplate");
        assert!(!a.spawn_log[0].default_lifetime);
    }

    /// M1073: the pair's other landing label, `B_ANIM_DOOM_DESIRE_HIT` →
    /// `General_DoomDesireHit` (`data/battle_anim_scripts.s:10824-10853`,
    /// `data/battle_scripts_1.s:3474-3475`) — the same interpreter and the
    /// same opening redirect as its twin, with its own script: the white
    /// palette flash, the light-beam task, the three CONFUSE RAY cues, the
    /// in-place shake, the five explosion sprites and the closing flash.
    ///
    /// Two known ported-shape facts stay visible here: the opening
    /// `AnimTask_SetAnimTargetToBattlerTarget` leaves no task behind (it
    /// destroys itself in its own callback), and
    /// `AnimTask_DoomDesireLightBeam` is still one of the L4 audit's declared
    /// defaults (`docs/regression-m1048` §5) — every *other* body on this
    /// script is a ported one.
    #[test]
    fn the_doom_desire_hit_plays_from_its_label() {
        let db = MoveAnimsDb::shared();
        let mut a = MoveAnim::from_label(db, "General_DoomDesireHit", true, false, 0)
            .expect("the general table carries the label");
        assert_eq!(a.script_label(), "General_DoomDesireHit");
        let mut shakes = Vec::new();
        while !a.is_done() && a.frame < 2000 {
            a.tick();
            // `live_mon_shake` is (enemy, player); the target is the foe here.
            let (ex, ey, _, _) = a.live_mon_shake();
            if (ex, ey) != (0, 0) {
                shakes.push((ex, ey));
            }
        }
        assert!(a.is_done(), "the label's own script reaches its `end`");
        assert_eq!(a.frame, 224, "…in its own 224 frames");
        let mut uniq = shakes.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(
            (shakes.len(), uniq),
            (37, vec![(-10, 0), (10, 0)]),
            "ShakeMonInPlace 10,0,20 rocks the target both ways: {shakes:?}"
        );
        assert_eq!(
            a.sfx_log.iter().map(|e| (e.frame, e.song, e.pan)).collect::<Vec<_>>(),
            vec![
                (74, 189, -64),
                (85, 189, 0),
                (96, 189, 63),
                (123, 170, 63),
                (131, 170, 63),
                (139, 170, 63),
                (147, 170, 63),
                (155, 170, 63),
            ],
            "three SE_M_CONFUSE_RAY cues (attacker / neutral / target) then five SE_M_SELF_DESTRUCT"
        );
        assert!(
            !a.spawn_log
                .iter()
                .any(|s| s.name == "AnimTask_SetAnimTargetToBattlerTarget"),
            "the redirect is not a task to wait on: {:?}",
            a.spawn_log.iter().map(|s| (&s.kind, &s.name, s.default_lifetime)).collect::<Vec<_>>()
        );
        assert_eq!(a.spawn_log[0].kind, "sprite", "its first body is the opener");
        assert_eq!(a.spawn_log[0].name, "gSimplePaletteBlendSpriteTemplate");
        assert!(!a.spawn_log[0].default_lifetime);
        let defaults: Vec<&str> = a
            .spawn_log
            .iter()
            .filter(|s| s.default_lifetime)
            .map(|s| s.name.as_str())
            .collect();
        assert_eq!(
            defaults,
            vec!["AnimTask_DoomDesireLightBeam"],
            "the beam task is the documented declared default, and nothing else is"
        );
        assert!(
            a.sprites.is_empty() && a.visual_tasks.is_empty(),
            "nothing left running on the last frame"
        );
        // The mirrored cast — the foe's shot at the player — runs the same
        // script for the same 224 frames; only the constructor's
        // `target_is_player` steers the shake, and the two side pans flip.
        let mut b = MoveAnim::from_label(db, "General_DoomDesireHit", false, true, 0)
            .expect("the general table carries the label");
        let mut player_shakes = 0;
        while !b.is_done() && b.frame < 2000 {
            b.tick();
            let (_, _, px, py) = b.live_mon_shake();
            if (px, py) != (0, 0) {
                player_shakes += 1;
            }
        }
        assert_eq!(b.frame, 224, "the same script runs the same length");
        assert_eq!(player_shakes, 37, "the mirrored cast shakes the player's mon");
        assert_eq!(
            b.sfx_log.iter().map(|e| (e.frame, e.song, e.pan)).collect::<Vec<_>>(),
            vec![
                (74, 189, 63),
                (85, 189, 0),
                (96, 189, -63),
                (123, 170, -63),
                (131, 170, -63),
                (139, 170, -63),
                (147, 170, -63),
                (155, 170, -63),
            ],
            "SOUND_PAN_ATTACKER / SOUND_PAN_TARGET resolve the other way round"
        );
    }
}

#[cfg(test)]
mod substitute_swap_tests {
    use super::*;
    #[test]
    fn substitute_swap_matches_native_unsigned_boundary_reload_and_return_for_four_roles() {
        for id in 0..4 {for load_mon in [true,false] {
            let label=if load_mon {"Special_SubstituteToMon"} else {"Special_MonToSubstitute"};
            let mut anim=MoveAnim::from_label(MoveAnimsDb::shared(),label,id%2==0,id%2==0,0).unwrap();
            anim.bind_double_participants(id,id,std::array::from_fn(|_|"PORYGON".into()));
            anim.bind_substitute_pictures([load_mon;4]);
            let x=[32,200,90,152][id];let sign=if id%2==0 {-1} else {1};
            let mut native_x2=0;let mut state=0;let mut native_picture=load_mon;let mut callbacks=0;
            for _ in 0..200 {
                if anim.is_done() {break;}
                let task=anim.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SubstituteSwap {..}));
                if task {
                    callbacks+=1;
                    match state {
                        0=>{native_x2+=5*sign;if (x+native_x2+32) as u32>304 {state=1;}}
                        1=>{native_picture=!load_mon;state=2;}
                        _=>{native_x2-=5*sign;if native_x2*sign<=0 {native_x2=0;state=3;}}
                    }
                }
                anim.tick();
                assert_eq!(anim.battlers[id].x2,native_x2);
                assert_eq!(anim.substitute_picture[id],Some(native_picture));
                assert_eq!(anim.rng_calls,0);
                for partner in 0..4 {if partner!=id {assert_eq!(anim.battlers[partner].x2,0);}}
            }
            assert!(anim.is_done());assert_eq!(state,3);
            assert_eq!(callbacks,if id==0 {27} else if id==1 {31} else {51});
            assert_eq!(anim.drawn_substitute_picture(id),Some(!load_mon));
            assert!(anim.spawn_log.iter().all(|r|!r.default_lifetime));
        }}
    }
}

#[cfg(test)]
mod substitute_fade_tests {
    use super::*;
    #[test]
    fn substitute_fade_uses_three_callback_steps_and_reload_restores_only_its_picture() {
        for id in 0..4 {
            let mut a=MoveAnim::from_label(MoveAnimsDb::shared(),"General_SubstituteFade",id&1==0,id&1==0,0).unwrap();
            a.bind_double_participants(id,id,std::array::from_fn(|_|"PORYGON".into()));a.bind_substitute_pictures([true;4]);
            let mut callbacks:u32=0;let mut partial=false;let mut cleared=false;let mut body=false;
            for _ in 0..500 {
                if a.is_done() {break;}
                if a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SubstituteFade {..})) {callbacks+=1;}
                let expected=if callbacks==0 {16} else {16-((callbacks.saturating_sub(1)/3).min(16)) as u8};
                a.tick();
                if callbacks>0 && callbacks<50 && a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::SubstituteFade {..})) {assert_eq!(a.picture_alpha[id],expected);}
                partial|=a.drawn_picture_alpha(id)>0 && a.drawn_picture_alpha(id)<16;cleared|=a.drawn_picture_alpha(id)==0;
                body|=a.drawn_substitute_picture(id)==Some(false);assert_eq!(a.rng_calls,0);
                for partner in 0..4 {if partner!=id {assert_eq!(a.drawn_picture_alpha(partner),16);assert_eq!(a.drawn_substitute_picture(partner),Some(true));}}
            }
            assert!(a.is_done() && partial && cleared && body);assert_eq!(callbacks,50);assert_eq!(a.drawn_picture_alpha(id),16);
            assert!(a.spawn_log.iter().filter(|s|s.name=="AnimTask_SubstituteFadeToInvisible").all(|s|!s.default_lifetime));
        }
    }
}

#[cfg(test)]
mod substitute_creation_original_tests {
    use super::*;
    #[test]
    fn substitute_creation_matches_original_c_affine_drop_bounce_picture_and_sounds() {
        let rows:Vec<Vec<i32>>=include_str!("../tests/fixtures/single_substitute_create_original.csv").lines().skip(1).map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
        for player in [true,false] {
            let id=usize::from(!player);let mut a=MoveAnim::new(MoveAnimsDb::shared(),"SUBSTITUTE",player,!player,0).unwrap();a.species=["PORYGON".into(),"PORYGON".into()];a.bind_substitute_pictures([false;4]);
            for _ in 0..10 {if !a.visual_tasks.is_empty(){break;}a.tick();}
            let initial_sounds=a.sfx_log.len();let mut old_x=0;let mut old_y=0;let mut old_picture=false;let mut old_alpha=16;let mut old_matrix=None;let mut callbacks=0;
            for r in rows.iter().filter(|r|r[0]==id as i32) {
                assert!(a.visual_tasks.iter().any(|t|matches!(t.machine,TaskMachine::MonToSubstitute {..})));
                a.tick();callbacks+=1;
                assert_eq!((a.battlers[id].x2,a.battlers[id].y2),(r[2],r[3]));assert_eq!(a.substitute_picture[id],Some(r[4]!=0));assert_eq!(a.picture_alpha[id]==0,r[5]!=0);
                let matrix=if r[6]==256 && r[7]==256 {None}else{Some((r[6],0,0,r[7]))};assert_eq!(a.picture_matrix[id],matrix);
                assert_eq!((a.drawn_battler_offset(id).0,a.drawn_battler_offset(id).1),(old_x,old_y));assert_eq!(a.drawn_substitute_picture(id),Some(old_picture));assert_eq!(a.drawn_picture_alpha(id),old_alpha);assert_eq!(a.drawn_picture_matrix(id),old_matrix);
                assert_eq!(a.sfx_log.len()-initial_sounds,r[8] as usize);assert_eq!(a.rng_calls,0);
                old_x=r[2];old_y=r[3];old_picture=r[4]!=0;old_alpha=if r[5]!=0 {0}else{16};old_matrix=matrix;
            }
            assert!(callbacks>50);for _ in 0..20 {if a.is_done(){break;}a.tick();}assert!(a.is_done());assert_eq!(a.sfx_log.iter().filter(|s|s.song==118).count(),2);
            assert!(a.spawn_log.iter().filter(|s|s.name=="AnimTask_MonToSubstitute").all(|s|!s.default_lifetime));
        }
    }
}

#[cfg(test)]
mod wrap_selector_original_tests {
    use super::*;
    #[test]
    fn trap_selector_matches_all_original_u16_rows_and_destroys_in_same_vm_callback() {
        let rows=include_str!("../tests/fixtures/wrap_selector_original.csv");
        for line in rows.lines() {let v:Vec<i32>=line.split(',').map(|s|s.parse().unwrap()).collect();assert_eq!(trapped_move_animation_id(v[0] as u16),v[1]);assert_eq!(v[2],1);}
        let d:MoveAnimsDb=serde_json::from_str(r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createvisualtask","AnimTask_GetTrappedMoveAnimId",5],["waitforvisualfinish"],["end"]]}}"#).unwrap();
        for id in [20,35,83,128,250,328,0,65535] {
            let mut a=MoveAnim::new(&d,"TEST",true,true,0).unwrap();a.bind_battle_animation_arg(id);a.tick();
            assert!(a.is_done());assert!(a.visual_tasks.is_empty());assert_eq!(a.args[0],trapped_move_animation_id(id));assert_eq!(a.rng_calls,0);
        }
    }
}

#[cfg(test)]
mod constrict_binding_tests {
    use super::*;
    #[test]
    fn binding_holds_affine_until_signal_then_squeezes_exactly_requested_cycles() {
        let gfx=firered_data::move_anim_gfx::MoveAnimGfx::shared();let template=gfx.template("gConstrictBindingSpriteTemplate").unwrap();
        for variant in [0,1] {for repeats in [1,2,3] {
            let text=format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[["loadspritegfx",10000],["createsprite","gConstrictBindingSpriteTemplate",1,4,0,16,{variant},{repeats}],["delay",1000],["end"]]}}}}"#);
            let d:MoveAnimsDb=serde_json::from_str(&text).unwrap();let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.species=["DRATINI".into(),"PIDGEY".into()];for _ in 0..10 {if !a.sprites.is_empty() {break;}a.tick();}
            for _ in 0..30 {assert_eq!(a.sprites.len(),1);let sp=&a.sprites[0];assert!(!sp.default_lifetime);assert_eq!(sp.anchor_override,Some(ANIM_TARGET));let aff=sp.affine.as_ref().unwrap();assert!(aff.paused);assert_eq!((aff.x_scale,aff.y_scale),(if variant==0 {256}else {-256},256));a.tick();}
            a.args[7]=0xffff;let mut frames=0;let mut cycles=0;let mut last_end=false;
            while !a.sprites.is_empty() && frames<100 {let aff=a.sprites[0].affine.as_ref().unwrap();if aff.ended && !last_end {cycles+=1;}last_end=aff.ended;a.tick();frames+=1;}
            assert!(a.sprites.is_empty());assert_eq!(cycles,repeats);assert!(frames>=repeats*12 && frames<=repeats*16+1);assert_eq!(a.rng_calls,0);
            assert_eq!(template.affine.as_ref().unwrap().variants[variant as usize].len(),4);
        }}
    }
    #[test]
    fn actual_turn_trap_keeps_visible_binding_frames_past_frame_animation_end() {
        let mut a=MoveAnim::from_label(MoveAnimsDb::shared(),"General_TurnTrap",false,false,0).unwrap();a.species=["DRATINI".into(),"PIDGEY".into()];a.bind_battle_animation_arg(35);
        for _ in 0..18 {a.tick();}assert!(!a.sprites.is_empty());assert!(a.sprites.iter().all(|s|s.template=="gConstrictBindingSpriteTemplate" && !s.default_lifetime));
        for sp in &a.sprites {let aff=sp.affine.as_ref().unwrap();assert!(aff.paused);assert_eq!(aff.y_scale,256);}
        for _ in 0..100 {if a.is_done() {break;}a.tick();}assert!(a.is_done());
    }
}

#[cfg(test)]
mod constrict_binding_original_tests {
    use super::*;
    #[test]
    fn binding_pause_repeat_and_destroy_match_original_callbacks_with_external_affine_flags() {
        let rows:Vec<Vec<i32>>=include_str!("../tests/fixtures/constrict_binding_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();
        for id in 0..18 {
            let case:Vec<_>=rows.iter().filter(|v|v[0]==id).collect();let variant=case[0][1];let repeats=case[0][2];
            let text=format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[["createsprite","gConstrictBindingSpriteTemplate",1,4,0,16,{variant},{repeats}],["delay",1000],["end"]]}}}}"#);
            let d:MoveAnimsDb=serde_json::from_str(&text).unwrap();let mut a=MoveAnim::new(&d,"TEST",true,false,0).unwrap();a.tick();
            // Creation includes the native init and this frame's callback;
            // start the injected flag sequence with Step1 awaiting its signal.
            for v in case {
                a.args[7]=if v[5]>0 {-1}else {0};
                if let Some(sp)=a.sprites.first_mut() {sp.affine.as_mut().unwrap().ended=v[6]>0;}
                a.tick();assert_eq!(!a.sprites.is_empty(),v[7]>0,"case{id} frame{}",v[4]);
                if let Some(sp)=a.sprites.first() {let aff=sp.affine.as_ref().unwrap();assert_eq!(aff.paused,v[8]>0);assert_eq!(aff.anim_num as i32,v[10]);let SpriteMachine::ConstrictBinding {repeats,..}=&sp.machine else {panic!("ported binding callback");};assert_eq!(*repeats,v[9]);}
            }
        }
    }
}

#[cfg(test)]
mod doubles_layout_tests {
    use super::*;
    fn script(commands:serde_json::Value)->MoveAnimsDb {
        serde_json::from_value(serde_json::json!({"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":commands}})).unwrap()
    }
    #[test]
    fn all_sixteen_actor_target_pairs_have_independent_anchors() {
        let db=script(serde_json::json!([["invisible",1],["delay",2],["end"]]));
        let centers=[(32,80),(200,40),(90,88),(152,32)];
        for attacker in 0..4 {for target in 0..4 {
            let mut anim=MoveAnim::new(&db,"TEST",attacker%2==0,target%2==0,0).unwrap();
            anim.set_doubles(attacker,target,std::array::from_fn(|_|"CHARMANDER".into()));
            for (side,id) in [(0,attacker),(1,target),(2,attacker^2),(3,target^2)] {
                assert_eq!((anim.anchor(side).x,anim.anchor(side).y),centers[id]);
            }
            anim.tick();
            for id in 0..4 {assert_eq!(anim.battler_draw_state(id).2,id==target,"attacker {attacker},target {target},id {id}");}
        }}
    }
    #[test]
    fn right_partner_shake_and_palette_selection_use_actual_ids() {
        let db=script(serde_json::json!([["createvisualtask","AnimTask_ShakeMon",2,2,3,0,3,1],["waitforvisualfinish"],["end"]]));
        let mut anim=MoveAnim::new(&db,"TEST",true,false,0).unwrap();
        anim.set_doubles(0,3,std::array::from_fn(|_|"CHARMANDER".into()));
        let mut moved=false;
        for _ in 0..25 {anim.tick();let state=anim.battler_draw_state(2);moved|=state.0!=0;assert_eq!(anim.battler_draw_state(0).0,0);}
        assert!(moved);assert!(anim.is_done());assert_eq!(anim.shakes[2], [0, 0]);
        anim.palette_fade=Some(ScriptFade::begin(F_PAL_ATTACKER|F_PAL_DEF_PARTNER,0,8,8,0,false,0,3,true));
        let fade=anim.script_fade().unwrap();
        assert_eq!(fade.mask,(1<<16)|(1<<17));
        assert_eq!(anim.shake_slot(ShakeKind::Mon2,5),Some(2));
        assert_eq!(anim.shake_slot(ShakeKind::Mon2,7),Some(3));
    }
}
