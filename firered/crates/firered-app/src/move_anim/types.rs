use super::*;

pub const ANIM_ATTACKER: i32 = 0;
pub const ANIM_TARGET: i32 = 1;
pub(in crate::move_anim) const ARG_RET_ID: usize = 7;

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
pub(in crate::move_anim) fn trapped_move_animation_id(id:u16)->i32 {match id {83=>1,250=>2,128=>3,328=>4,_=>0}}

/// `DOUBLE_CRY_ROAR` / `DOUBLE_CRY_GROWL` (include/constants/sound.h:34-35):
/// `SoundTask_PlayDoubleCry`'s second argument picks the mode pair.
pub(in crate::move_anim) const DOUBLE_CRY_ROAR: i32 = 2;
pub(in crate::move_anim) const DOUBLE_CRY_GROWL: i32 = 255;
pub(in crate::move_anim) const SOUND_PAN_ATTACKER: i32 = -64;
pub(in crate::move_anim) const SOUND_PAN_TARGET: i32 = 63;

/// How many runs of the `clearmonbg`-created `Task_ClearMonBg` pass before it
/// releases the side's `sMonAnimTaskIdArray[]` entry — i.e. how long after
/// the `clearmonbg` command the `monbg` copy stops holding `Cmd_end`.  The
/// source's `data[1] != 1` test (`src/battle_anim.c:794-813`) alone gives one
/// run, but M1023's per-frame probe of the ROM measures the array clearing
/// three frames after the command's frame (POUND `clearmonbg` on f15 → the
/// array 0xFF from f18, TACKLE f23 → f26, WATER_GUN f119 → f122), which is
/// what the port follows.
pub(in crate::move_anim) const CLEAR_MON_BG_RUNS: u32 = 3;

/// The frame between the m4a player's own last tick and the `Cmd_end` that
/// sees its track bit gone (M1026).  The player clears
/// `MUSICPLAYER_STATUS_TRACK` in the frame *after* the one whose tick reads the
/// sequence's `FINE`, and the script's `Cmd_end` runs later in that same frame
/// (the sound driver runs before the game logic), so a cue holds the gate for
/// `track_frames + 1` frames from its play frame.  M1026's probe reads exactly
/// that: `se_m_comet_punch`'s 24 ticks are walked over f13–f37 and TACKLE's
/// `end` releases on f38, `se_m_vital_throw2`'s 24 ticks at 220 BPM over
/// f11–f27 with QUICK_ATTACK's release on f28.
pub(in crate::move_anim) const SE_CLEAR_FRAME: u32 = 1;

/// Declared default lifetime for sprite/task callbacks without a ported
/// state machine.  Documented gap: per-callback exactness for the long tail
/// of the 327 sprite templates / ~100 visual tasks is future work.
pub(in crate::move_anim) const DEFAULT_SPRITE_LIFETIME: u32 = 25;
pub(in crate::move_anim) const HIT_SPLAT_LIFETIME: u32 = 8;
pub(in crate::move_anim) const MON_MOVE_LIFETIME: u32 = 9;

/// A sound effect the animation produced (frame-stamped; the audio backend
/// is not wired — the differential harness pins these to frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfxEvent {
    pub frame: u32,
    pub song: i32,
    pub pan: i32,
}

impl SfxEvent {
    pub(in crate::move_anim) fn request(&self) -> crate::sfx::SfxRequest {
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

/// Fallback for unbound species (including standalone script audits) and
/// echo cues that do not yet poll the primary cry link.
pub(in crate::move_anim) const CRY_HOLD_FRAMES: u32 = 45;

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
    pub(in crate::move_anim) ops: std::borrow::Cow<'static, [firered_data::move_anim_gfx::AffineOp]>,
    pub(in crate::move_anim) cmd_index: i32,
    pub(in crate::move_anim) delay: i32,
    pub(in crate::move_anim) loop_counter: i32,
    pub x_scale: i32,
    pub y_scale: i32,
    pub rotation: i32,
    pub(in crate::move_anim) beginning: bool,
    pub ended: bool,
    pub paused: bool,
}

impl AffineAnim {
    /// A sprite created by `CreateSprite` carries `affineAnimBeginning =
    /// TRUE` (src/sprite.c:540), so its first `AnimateSprite` runs
    /// `BeginAffineAnim` against variant 0.
    pub fn new(ops: impl Into<std::borrow::Cow<'static, [firered_data::move_anim_gfx::AffineOp]>>) -> Self {
        Self {
            anim_num: 0,
            ops: ops.into(),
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
    pub fn new_variant(
        ops: impl Into<std::borrow::Cow<'static, [firered_data::move_anim_gfx::AffineOp]>>,
        anim_num: usize,
    ) -> Self {
        let mut anim = Self::new(ops);
        anim.anim_num = anim_num;
        anim
    }

    /// `StartSpriteAffineAnim(sprite, animNum)` (:1363-1369):
    /// `AffineAnimStateStartAnim` resets the cursor, the counters and the
    /// three accumulated values, and the sprite is marked as beginning.
    pub fn start(
        &mut self,
        ops: impl Into<std::borrow::Cow<'static, [firered_data::move_anim_gfx::AffineOp]>>,
        anim_num: usize,
    ) {
        self.ops = ops.into();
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

    pub(in crate::move_anim) fn op(&self, index: i32) -> Option<firered_data::move_anim_gfx::AffineOp> {
        if index < 0 {
            return None;
        }
        self.ops.get(index as usize).copied()
    }

    /// `ApplyAffineAnimFrame` (:1327-1340): a frame with a duration *adds*
    /// its scales (and rotation), a duration-less one *sets* them and then
    /// re-derives the matrix.
    pub(in crate::move_anim) fn apply_frame(&mut self, cmd: firered_data::move_anim_gfx::AffineOp) {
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
            self.x_scale = i32::from(x as i16);
            self.y_scale = i32::from(y as i16);
            self.rotation = rot << 8;
            self.delay = 0;
        }
    }

    /// `ApplyAffineAnimFrameRelativeAndUpdateMatrix` (:1289-1310): the scales
    /// add, the rotation adds in the 8.8 domain with the low byte masked off,
    /// and the matrix follows from `ConvertScaleParam`.
    pub(in crate::move_anim) fn add_relative(&mut self, x: i32, y: i32, rot: i32) {
        // The script can encode a negative step either as a signed literal
        // or a raw halfword (the shrinking notes use 0xfff4).
        self.x_scale = i32::from((self.x_scale + x) as i16);
        self.y_scale = i32::from((self.y_scale + y) as i16);
        self.rotation = (self.rotation + (rot << 8)) & !0xFF;
    }

    /// `BeginAffineAnim` (:1053-1073).
    pub(in crate::move_anim) fn begin(&mut self) {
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
    pub(in crate::move_anim) fn step(&mut self) {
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
    pub(in crate::move_anim) fn jump_to_top_of_loop(&mut self) {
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
    pub(crate) fn native_change(
        &mut self,
        ops: impl Into<std::borrow::Cow<'static, [firered_data::move_anim_gfx::AffineOp]>>,
        number: usize,
    ) {
        self.ops = ops.into();
        self.anim_num = number;
        self.beginning = true;
        self.ended = false;
    }
    pub(crate) fn native_tick_writes_matrix(&mut self) -> bool {
        let writes = self.beginning || !self.paused;
        self.tick();
        writes
    }

    pub(in crate::move_anim) fn tick(&mut self) {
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
        // ObjAffineSet uses finer coefficients than the 8-bit game
        // movement table. Keep sin(i * π / 128) rounded to Q24 so a
        // small scale doesn't amplify rounding before the final division.
        fn sine(angle: u8) -> i32 {
            const QUARTER: [i32; 65] = [
                0, 411733, 823219, 1234209, 1644455, 2053710, 2461729, 2868265,
                3273072, 3675909, 4076531, 4474698, 4870169, 5262706, 5652074, 6038037,
                6420363, 6798821, 7173184, 7543226, 7908725, 8269459, 8625213, 8975771,
                9320922, 9660458, 9994176, 10321873, 10643353, 10958422, 11266890, 11568571,
                11863283, 12150850, 12431097, 12703856, 12968963, 13226258, 13475586, 13716797,
                13949745, 14174291, 14390298, 14597637, 14796184, 14985817, 15166424, 15337895,
                15500126, 15653022, 15796488, 15930439, 16054795, 16169479, 16274424, 16369565,
                16454846, 16530216, 16595628, 16651044, 16696429, 16731757, 16757007, 16772163,
                16777216,
            ];
            let phase = angle & 63;
            let value = QUARTER[usize::from(if angle & 64 == 0 { phase } else { 64 - phase })];
            if angle < 128 { value } else { -value }
        }
        let index = (self.rotation >> 8) as u8;
        let sin = sine(index);
        let cos = sine(index.wrapping_add(64));
        let sx = if self.x_scale != 0 { 0x10000 / self.x_scale } else { 0 };
        let sy = if self.y_scale != 0 { 0x10000 / self.y_scale } else { 0 };
        // Truncate each signed component toward zero only after scaling.
        let component = |value: i32, scale: i32| (i64::from(value) * i64::from(scale) / (1 << 24)) as i32;
        (component(cos, sx), component(-sin, sx), component(sin, sy), component(cos, sy))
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
    pub(in crate::move_anim) oam_order: usize,
    pub(crate) sprite_palette_rotation: u8,
    pub age: u32,
    /// Destroy-decision state machine (decomp sprite callback port).
    pub(in crate::move_anim) machine: SpriteMachine,
    /// This sprite's lifetime came from the declared fallback constants
    /// rather than a ported callback (M571's audit ranks those).
    pub(in crate::move_anim) default_lifetime: bool,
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
    pub(crate) counted: bool,
}

impl AnimSprite {
    /// MusicNotesRainbowBlend fills entries 1..5 in four consecutive
    /// palettes. Each note changes its OBJ bank on its own callback timer.
    pub(crate) fn note_colors(&self) -> Option<&'static [u16]> {
        // Heal Bell packs two colors into each sheet, using palette
        // indices 2..6 and 10..14. The first pair uses the sheet's palette.
        const BELL: [[u16; 14]; 2] = [
            [31709, 29621, 28590, 26503, 25472, 20192, 0, 25176, 31709, 31541, 31374, 31207, 32064, 25824],
            [31709, 31604, 31500, 26250, 22056, 17830, 0, 25176, 32767, 27516, 23289, 18038, 13844, 10639],
        ];
        if let SpriteMachine::BellNote { palette, .. } = self.machine {
            return BELL.get(palette.wrapping_sub(1)).map(|p| p.as_slice());
        }
        const NOTES: [[u16; 5]; 4] = [
            [32767, 29535, 27359, 25151, 22975],
            [32767, 27641, 22516, 17391, 13290],
            [32767, 25599, 18431, 11263, 4095],
            [32767, 32666, 32597, 32528, 32460],
        ];
        if let SpriteMachine::DrumNote { palette, .. } = self.machine {
            return NOTES.get(palette as usize).map(|p| p.as_slice());
        }
        let SpriteMachine::MusicNote { tick, palette, delay, .. } = self.machine else { return None };
        let changes = if delay > 0 { tick / (delay + 1) } else { 0 };
        Some(&NOTES[((palette + changes) & 3) as usize])
    }

    // Wish chains the first blink with the initializer. Meteor Mash
    // calls CreateSprite, so a lower slot keeps tile zero until next CB2.
    pub(super) fn mini_star(side: i32, tag: i32, at: (i16, i16), sub: i32) -> Self {
        Self::task_child("gMiniTwinklingStarSpriteTemplate", tag, side, at, sub,
            SpriteMachine::MiniStar { age: -1, blink: 0, hidden: false, y2: 0 })
    }

    pub(super) fn init_mini_star(&mut self, tile: i32, offset: i32, chain: bool) {
        self.variant = usize::from(tile & 3 != 0);
        let y = offset & 7;
        let age = i32::from(chain);
        self.age = age as u32;
        self.machine = SpriteMachine::MiniStar {
            age, blink: age, hidden: false, y2: if y > 3 { -y } else { y },
        };
    }

    /// Sprites made by a visual task do not themselves block the script.
    pub(super) fn task_child(template: &str, tag: i32, side: i32, offset: (i16, i16),
                             subpriority: i32, machine: SpriteMachine) -> Self {
        Self {
            template: template.to_owned(), kind: SpriteKind::Particle, tag, side,
            x: offset.0, y: offset.1, anchor_override: Some(side),
            variant: 0, flip: (false, false), subpriority, oam_priority: ANIM_OAM_PRIORITY,
            oam_order: usize::MAX, sprite_palette_rotation: 0, age: 0, machine,
            default_lifetime: false, affine: None, counted: false,
        }
    }

    pub(crate) fn blends(&self, template_blend: bool) -> bool {
        // AnimSporeParticle turns on OBJ blend only for its second image.
        template_blend || (self.template == "gSporeParticleSpriteTemplate" && self.variant == 1)
    }

    pub(super) fn start_task_affine(&mut self, index: usize) {
        self.affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
            .template(&self.template)
            .and_then(|template| template.affine.as_ref())
            .and_then(|table| table.variants.get(index))
            .map(|ops| {
                let mut anim = AffineAnim::new_variant(*ops, index);
                anim.tick();
                anim
            });
    }

    pub(crate) fn locked_reticle(&self) -> bool {
        matches!(&self.machine, SpriteMachine::LockOn(r) if r.locked())
    }

    pub(crate) fn protect_rotation(&self) -> usize {
        match self.machine {
            SpriteMachine::Protect { tick, .. } => ((tick + 1) / 2) as usize,
            _ => 0,
        }
    }

    pub(in crate::move_anim) fn uses_buffered_oam(&self) -> bool {
        matches!(self.template.as_str(), "gScratchSpriteTemplate" | "gClawSlashSpriteTemplate" | "gSpinningBoneSpriteTemplate" | "gSpinningSparkleSpriteTemplate"
            | "gVineWhipSpriteTemplate" | "gSlamHitSpriteTemplate" | "gFurySwipesSpriteTemplate"
            | "gSharpTeethSpriteTemplate" | "gClampJawSpriteTemplate" | "gLickSpriteTemplate"
            | "gHornHitSpriteTemplate" | "gConstrictBindingSpriteTemplate" | "gViceGripSpriteTemplate"
            | "gSlashSliceSpriteTemplate" | "gStompFootSpriteTemplate" | "gRainDropSpriteTemplate"
            | "gAssistPawprintSpriteTemplate" | "gBatonPassPokeballSpriteTemplate"
            | "gSilverWindBigSparkSpriteTemplate" | "gSilverWindMediumSparkSpriteTemplate"
            | "gSilverWindSmallSparkSpriteTemplate" | "gMistCloudSpriteTemplate"
            | "gAromatherapySmallFlowerSpriteTemplate" | "gAromatherapyBigFlowerSpriteTemplate"
            | "gIngrainRootSpriteTemplate" | "gIngrainOrbSpriteTemplate" | "gPoisonGasCloudSpriteTemplate"
            | "gFrenzyPlantRootSpriteTemplate" | "gGreenStarSpriteTemplate"
            | "gHydroCannonChargeSpriteTemplate" | "gHydroCannonBeamSpriteTemplate"
            | "gHyperBeamOrbSpriteTemplate"
            | "gIceGroundSpikeSpriteTemplate" | "gFlyingSandCrescentSpriteTemplate" | "gSunlightRaySpriteTemplate" | "gWhirlpoolSpriteTemplate"
            | "gRapidSpinSpriteTemplate" | "gDragonDanceOrbSpriteTemplate" | "sDestinyBondWhiteShadowSpriteTemplate"
            | "gBellSpriteTemplate" | "gHealBellMusicNoteSpriteTemplate" | "gSparklingStarsSpriteTemplate"
            | "gBlendThinRingExpandingSpriteTemplate" | "gPersistHitSplatSpriteTemplate" | "gFocusPunchFistSpriteTemplate"
            | "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate" | "gRandomPosHitSplatSpriteTemplate" | "gMonEdgeHitSplatSpriteTemplate"
            | "gHandleInvertHitSplatSpriteTemplate" | "gFlashingHitSplatSpriteTemplate"
            | "gAngerMarkSpriteTemplate" | "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate"
            | "gWaterGunProjectileSpriteTemplate" | "gEggThrowSpriteTemplate" | "gAbsorptionOrbSpriteTemplate"
            | "gIceBeamOuterCrystalSpriteTemplate" | "gIceBeamInnerCrystalSpriteTemplate"
            | "gGoldRingSpriteTemplate" | "gMetalSoundSpriteTemplate"
            | "gScreechRingSpriteTemplate" | "gSupersonicRingSpriteTemplate"
            | "gOctazookaBallSpriteTemplate" | "gMistBallSpriteTemplate" | "gOctazookaSmokeSpriteTemplate"
            | "gSuperFangSpriteTemplate" | "gEndureEnergySpriteTemplate" | "gEyeSparkleSpriteTemplate"
            | "gFirePlumeSpriteTemplate" | "gLargeFlameSpriteTemplate" | "gLargeFlameScatterSpriteTemplate"
            | "gSpiderWebSpriteTemplate" | "gFireSpreadSpriteTemplate" | "gFireBlastCrossSpriteTemplate"
            | "gFireSpiralOutwardSpriteTemplate" | "gFireSpiralInwardSpriteTemplate" | "gTriAttackTriangleSpriteTemplate"
            | "gFireSpinSpriteTemplate" | "gFireBlastRingSpriteTemplate"
            | "gDragonRageFireSpitSpriteTemplate" | "gDragonRageFirePlumeSpriteTemplate"
            | "gMegahornHornSpriteTemplate" | "gTealAlertSpriteTemplate"
            | "gOpeningEyeSpriteTemplate" | "gWhiteHaloSpriteTemplate"
            | "gSleepLetterZSpriteTemplate" | "gMoonSpriteTemplate" | "gMoonlightSparkleSpriteTemplate"
            | "gMilkBottleSpriteTemplate" | "gSoftBoiledEggSpriteTemplate"
            | "sSmokescreenImpactSpriteTemplate" | "gBlackSmokeSpriteTemplate" | "gBlackBallSpriteTemplate"
            | "gIceBallChunkSpriteTemplate" | "gIceBallImpactShardSpriteTemplate"
            | "gRevengeSmallScratchSpriteTemplate" | "gRevengeBigScratchSpriteTemplate"
            | "gMagentaHeartSpriteTemplate" | "gQuestionMarkSpriteTemplate" | "gBentSpoonSpriteTemplate"
            | "gKinesisZapEnergySpriteTemplate" | "gMegaPunchKickSpriteTemplate" | "gHyperVoiceRingSpriteTemplate"
            | "gFastFlyingMusicNotesSpriteTemplate" | "gPsychUpSpiralSpriteTemplate" | "gLusterPurgeCircleSpriteTemplate"
            | "gSlowFlyingMusicNotesSpriteTemplate" | "gBellyDrumHandSpriteTemplate"
            | "gTearDropSpriteTemplate" | "gYawnCloudSpriteTemplate"
            | "gPainSplitProjectileSpriteTemplate" | "gLockOnTargetSpriteTemplate" | "gLockOnMoveTargetSpriteTemplate"
            | "gOutrageFlameSpriteTemplate" | "gProtectSpriteTemplate" | "gSpinningHandOrFootSpriteTemplate"
            | "gFalseSwipeSliceSpriteTemplate" | "gFalseSwipePositionedSliceSpriteTemplate"
            | "gGuillotineSpriteTemplate"
            | "gSmellingSaltsHandSpriteTemplate" | "gSmellingSaltExclamationSpriteTemplate"
            | "gClappingHandSpriteTemplate" | "gClappingHand2SpriteTemplate"
            | "gSpotlightSpriteTemplate" | "gFlatterSpotlightSpriteTemplate"
            | "gFlatterConfettiSpriteTemplate"
            | "gPerishSongMusicNoteSpriteTemplate"
            | "gMeanLookEyeSpriteTemplate"
            | "gCurseNailSpriteTemplate" | "gCurseGhostSpriteTemplate"
            | "gConfuseRayBallSpiralSpriteTemplate" | "gConfuseRayBallBounceSpriteTemplate"
            | "gWillOWispOrbSpriteTemplate" | "gWillOWispFireSpriteTemplate"
            | "gPoisonBubbleSpriteTemplate" | "gToxicBubbleSpriteTemplate" | "gFangSpriteTemplate"
            | "gSludgeProjectileSpriteTemplate" | "gSludgeBombHitParticleSpriteTemplate"
            | "gAcidPoisonBubbleSpriteTemplate" | "gAcidPoisonDropletSpriteTemplate" | "gSmogCloudSpriteTemplate"
            | "gArmThrustHandSpriteTemplate" | "gStockpileAbsorptionOrbSpriteTemplate"
            | "gEmberSpriteTemplate" | "gEmberFlareSpriteTemplate"
            | "gRockBlastRockSpriteTemplate" | "gAncientPowerRockSpriteTemplate"
            | "gSonicBoomSpriteTemplate" | "gRoarNoiseLineSpriteTemplate"
            | "gKnockOffStrikeSpriteTemplate" | "gCoinThrowSpriteTemplate" | "gFallingCoinSpriteTemplate"
            | "gLeechSeedSpriteTemplate" | "gNeedleArmSpikeSpriteTemplate" | "gSwirlingDirtSpriteTemplate"
            | "gBlockXSpriteTemplate" | "gWhirlwindLineSpriteTemplate" | "gGuardRingSpriteTemplate"
            | "gForesightMagnifyingGlassSpriteTemplate"
            | "gHiddenPowerOrbScatterSpriteTemplate" | "gHiddenPowerOrbSpriteTemplate"
            | "gReversalOrbSpriteTemplate" | "gDevilSpriteTemplate" | "gAngelSpriteTemplate" | "gPinkHeartSpriteTemplate" | "gSporeParticleSpriteTemplate"
            | "gZapCannonBallSpriteTemplate" | "gDragonBreathFireSpriteTemplate" | "gAirWaveCrescentSpriteTemplate"
            | "gSweetScentPetalSpriteTemplate" | "gDizzyPunchDuckSpriteTemplate" | "gWeatherBallUpSpriteTemplate"
            | "gWeatherBallNormalDownSpriteTemplate" | "gWeatherBallFireDownSpriteTemplate"
            | "gWeatherBallWaterDownSpriteTemplate" | "gWeatherBallRockDownSpriteTemplate" | "gWeatherBallIceDownSpriteTemplate"
            | "gSuperpowerOrbSpriteTemplate" | "gSuperpowerFireballSpriteTemplate" | "gSuperpowerRockSpriteTemplate"
            | "gTailGlowOrbSpriteTemplate" | "gPsychoBoostOrbSpriteTemplate" | "gRockScatterSpriteTemplate"
            | "sChargingParticleSpriteTemplate" | "gGrowingChargeOrbSpriteTemplate" | "gGrowingShockWaveOrbSpriteTemplate"
            | "gMeteorMashStarSpriteTemplate" | "gBulletSeedSpriteTemplate" | "gTwisterLeafSpriteTemplate" | "gTwisterRockSpriteTemplate"
            | "gWaterPulseRingSpriteTemplate" | "gWaterPulseBubbleSpriteTemplate"
            | "sWaterSpoutOrbSpriteTemplate" | "sWaterSpoutImpactSpriteTemplate"
            | "sSpeedDustSpriteTemplate" | "gFallingFeatherSpriteTemplate" | "gOverheatFlameSpriteTemplate" | "sLeafBladeSpriteTemplate" | "gMudsportMudSpriteTemplate"
            | "sIceCubeTopLeftSpriteTemplate" | "sIceCubeTopRightSpriteTemplate"
            | "sIceCubeBottomLeftSpriteTemplate" | "sIceCubeBottomRightSpriteTemplate"
            | "sElectricBoltSegmentSpriteTemplate" | "gLightningSpriteTemplate"
            | "sGrudgeFlameSpriteTemplate" | "sSweatDropSpriteTemplate" | "sGlareEyeDotSpriteTemplate"
            | "gMudSlapMudSpriteTemplate" | "sImprisonOrbSpriteTemplate" | "sAirCutterProjectileSpriteTemplate"
            | "gRedXSpriteTemplate" | "gSandAttackDirtSpriteTemplate" | "gWishStarSpriteTemplate" | "gMiniTwinklingStarSpriteTemplate"
            | "gDirtPlumeSpriteTemplate" | "gMovementWavesSpriteTemplate"
            | "gUproarRingSpriteTemplate" | "gTauntFingerSpriteTemplate" | "gMetronomeFingerSpriteTemplate"
            | "gFollowMeFingerSpriteTemplate" | "gPowerAbsorptionOrbSpriteTemplate"
            | "gFlyBallUpSpriteTemplate" | "gDiveBallSpriteTemplate" | "gBounceBallShrinkSpriteTemplate"
            | "gDiveWaterSplashSpriteTemplate" | "gRazorWindTornadoSpriteTemplate"
            | "gDirtMoundSpriteTemplate"
            | "gCrossChopHandSpriteTemplate" | "gCrossImpactSpriteTemplate" | "gLeerSpriteTemplate"
            | "gSpecialScreenSparkleSpriteTemplate" | "gReflectSparkleSpriteTemplate" | "gEclipsingOrbSpriteTemplate"
            | "gLinearStingerSpriteTemplate" | "gLeechLifeNeedleSpriteTemplate"
            | "gJumpKickSpriteTemplate" | "gKarateChopSpriteTemplate"
            | "gFistFootSpriteTemplate" | "gFistFootRandomPosSpriteTemplate"
            | "gSlidingKickSpriteTemplate" | "gSnoreZSpriteTemplate"
            | "gLetterZSpriteTemplate" | "gRedHeartProjectileSpriteTemplate" | "gRedHeartBurstSpriteTemplate"
            | "gRedHeartRisingSpriteTemplate" | "gElectricPuffSpriteTemplate" | "gVoltTackleOrbSlideSpriteTemplate"
            | "gVoltTackleBoltSpriteTemplate" | "sSkillSwapOrbSpriteTemplate" | "gWaterGunDropletSpriteTemplate") || matches!(self.machine,
            SpriteMachine::Petal { .. } | SpriteMachine::BubbleFlight { .. } | SpriteMachine::WaveFlight(_) | SpriteMachine::Snow(_)
            | SpriteMachine::MimicOrb { .. } | SpriteMachine::Pencil { .. }
            | SpriteMachine::Conversion { .. } | SpriteMachine::Conversion2 { .. }
            | SpriteMachine::ThoughtBubble { .. } | SpriteMachine::JaggedNote { .. }
            | SpriteMachine::MusicNote { .. } | SpriteMachine::Barrage { .. }
            | SpriteMachine::BouncingRock { .. } | SpriteMachine::RockTomb { .. }
            | SpriteMachine::HelpingHand { .. }
            | SpriteMachine::Hailstone { .. } | SpriteMachine::HailImpact { .. }
            | SpriteMachine::ShadowBall(_) | SpriteMachine::AuroraRing(_) | SpriteMachine::LightWall { .. }
            | SpriteMachine::PinMissile(_) | SpriteMachine::RisingBubble { .. }
            | SpriteMachine::Sharpen { .. } | SpriteMachine::PowderParticle { .. }
            | SpriteMachine::DriftingBubble { .. } | SpriteMachine::SprayDroplet { .. }
            | SpriteMachine::Bonemerang { .. }
            | SpriteMachine::Spikes { .. } | SpriteMachine::Sword { .. }
            | SpriteMachine::InwardSpiral { .. } | SpriteMachine::IceCrystalHit { .. }
            | SpriteMachine::FallingAngerMark { .. } | SpriteMachine::LinearFixedPoint { .. } | SpriteMachine::WebThread { .. } | SpriteMachine::StringWrap { .. } | SpriteMachine::CuttingSlice(_)
            | SpriteMachine::SineWaveProjectile { .. } | SpriteMachine::LeafParticle(_)
            | SpriteMachine::SpitUpOrb { .. } | SpriteMachine::SwallowOrb { .. } | SpriteMachine::SkillSwapOrb(_)
            | SpriteMachine::Recycle { .. } | SpriteMachine::TrickBag(_) | SpriteMachine::PresentBag(_) | SpriteMachine::PresentOnMon { .. }
            | SpriteMachine::ThunderWave { .. } | SpriteMachine::ElectricBoltSegment { .. } | SpriteMachine::VoltBolt { .. }
            | SpriteMachine::Gust(_) | SpriteMachine::FlashingSpark(_) | SpriteMachine::StaticSpark { .. } | SpriteMachine::ElectricOrb { .. }
            | SpriteMachine::Electricity { .. } | SpriteMachine::EruptionRock(_) | SpriteMachine::FallingRock(_) | SpriteMachine::Raindrop { .. })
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
pub(in crate::move_anim) const BG_ANIM_PAL_1: u32 = 8;
pub(in crate::move_anim) const BG_ANIM_PAL_2: u32 = 9;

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
pub(in crate::move_anim) fn rgb555_target(color: i32) -> [i32; 3] {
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
    sprite_tag: Option<i32>,
    pub(in crate::move_anim) walk: crate::fade::PaletteFade,
    /// `gPaletteFade_selectedPalettes`: bits 0-15 are the BG palettes, bits
    /// 16+ the OBJ ones (`GetBattlePalettesMask`).
    pub(in crate::move_anim) mask: u32,
    /// The raw `blendColor` as 5-bit channels.
    pub(in crate::move_anim) target5: [i32; 3],
    /// The `F_PAL_*` selector itself, for the debug state and the notes.
    pub selector: i32,
    pub(in crate::move_anim) pending_initial: Option<crate::fade::FadePass>,
}

impl ScriptFade {
    pub(in crate::move_anim) fn begin(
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
            sprite_tag: None,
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

    pub(in crate::move_anim) fn active(&self) -> bool {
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

pub(in crate::move_anim) type RawBgPalettes = [Option<[u16;16]>;16];
pub(in crate::move_anim) fn sync_raw_palette(bank:usize,value:Option<(u8,[i32;3])>,base:&RawBgPalettes,faded:&mut RawBgPalettes) {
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

/// FlashAnimTagWithColor targets a loaded OBJ palette independently of the
/// four battler banks. The BG half of a fade leaves its previous value intact.
#[derive(Clone, Copy, Default)]
pub(super) struct TagPalette {
    pub(super) pending: Option<(i32, u8, [i32; 3])>,
    visible: Option<(i32, u8, [i32; 3])>,
}

impl TagPalette {
    pub(super) fn publish(&mut self) { self.visible = self.pending; }

    pub(super) fn pixel(&self, tag: i32, color: dotzuki_engine::render::Rgba) -> dotzuki_engine::render::Rgba {
        match self.visible {
            Some((id, amount, target)) if id == tag => crate::fade::blend_rgb_target(color, target, amount),
            _ => color,
        }
    }
}

pub(super) fn begin_tag_fade(slot: &mut Option<ScriptFade>, tag: i32, amount: i32, color: i32) {
    begin_tag_fade_range(slot, tag, 0, amount, amount, color);
}

pub(super) fn begin_tag_fade_range(slot: &mut Option<ScriptFade>, tag: i32, delay: i32, from: i32, to: i32, color: i32) {
    if slot.is_some_and(|fade| fade.active()) { return; }
    begin_script_fade(slot, 0, delay, from, to, color, 0, 1, false);
    if let Some(fade) = slot { fade.sprite_tag = Some(tag); }
}

pub(in crate::move_anim) fn apply_fade_pass(fade:ScriptFade,pass:crate::fade::FadePass,tag_palette:&mut TagPalette,
    mon:&mut [Option<(u8,[i32;3])>;4],bg:&mut [Option<(u8,[i32;3])>;16],base:&RawBgPalettes,faded:&mut RawBgPalettes) {
    let (bank,amount)=pass;
    let value=Some((amount,fade.target5));
    match bank {
        crate::fade::FadeBank::Bg=>{for index in 0..16 {if fade.mask&(1<<index)!=0 {bg[index]=value;sync_raw_palette(index,value,base,faded);}}}
        crate::fade::FadeBank::Obj => {
            if let Some(tag) = fade.sprite_tag {
                tag_palette.pending = (amount != 0).then_some((tag, amount, fade.target5));
            }
            for index in 0..4 {if fade.mask&(1<<(16+index))!=0 {mon[index]=value;}}
        }
    }
}

/// Script roles resolve to native battler ids; bit 1 selects the partner.
pub(in crate::move_anim) fn role_slot(role: i32, attacker: usize, target: usize) -> usize {
    match role { 1 => target, 2 => attacker ^ 2, 3 => target ^ 2, _ => attacker }
}

/// The scripts' `BeginNormalPaletteFade`: an active singleton rejects a new fade.
pub(in crate::move_anim) fn begin_script_fade(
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
pub(in crate::move_anim) struct BgFade {
    pub(in crate::move_anim) start: u32,
    pub(in crate::move_anim) out_done: u32,
    pub(in crate::move_anim) in_done: u32,
    pub(in crate::move_anim) target: Option<u8>,
    pub(in crate::move_anim) loaded: bool,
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
    pub(in crate::move_anim) window: bool,
    pub(in crate::move_anim) delay: i32,
    pub(in crate::move_anim) delay_counter: i32,
    pub(in crate::move_anim) y: i32,
    pub(in crate::move_anim) target: i32,
    /// y walks down to the target (y0 >= targetY).
    pub(in crate::move_anim) y_dec: bool,
    /// The overshoot happened; the next blend-register pass ends the fade.
    pub(in crate::move_anim) finishing: bool,
    pub(in crate::move_anim) active: bool,
}

impl HwFade {
    /// BeginHardwarePaletteFade (palette.c:684-699); the `blendCnt` and
    /// `shouldResetBlendRegisters` operands only touch BLDCNT/BLDY.
    pub(crate) fn begin(delay: i32, y: i32, target: i32) -> HwFade {
        HwFade {
            window: false,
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
        if self.window && self.finishing {
            // This VBlank latches BLDY. The window stays up until the
            // explicit reset even after the fade task has gone away.
            self.finishing = false;
            self.active = false;
        }
    }
}

#[cfg(test)]
impl HwFade {
    /// Updates until the fade reports inactive — the update count the task's
    /// lifetime is built on (it destroys on the frame after).
    pub(in crate::move_anim) fn run_out(&mut self) -> u32 {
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
pub(in crate::move_anim) const BATTLE_MON_CENTER_TO_CORNER_Y: i32 = -32;
/// `GetBattlerSpriteFinal_Y`'s clamp: DISPLAY_HEIGHT - MON_PIC_HEIGHT + 8.
pub(in crate::move_anim) const MON_PIC_BOTTOM_CAP: i32 = 104;
pub(in crate::move_anim) const DISPLAY_WIDTH: i32 = 240;
pub(in crate::move_anim) const DISPLAY_HEIGHT: i32 = 160;

impl BattlerAnchor {
    /// `BATTLER_COORD_X` / `BATTLER_COORD_X_2`: the sprite's centre x.
    pub fn coord_x(&self) -> i32 {
        self.x
    }

    /// `GetBattlerYDelta` — the mon's own picture offset, `front_y` for the
    /// enemy's front picture and `back_y` for the player's back one
    /// (battle_anim_mons.c:150-185).  An unknown species is a zero offset,
    /// which is what the port's placeholder mons carry.
    pub(in crate::move_anim) fn pic_y_delta(&self, species: &str, is_player: bool) -> i32 {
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
    pub priority: i32,
    pub offset: [i32; 2],
    pub fade_with_actor: bool,
    pub follow: bool, pub(in crate::move_anim) palette: Option<(u8,[i32;3])>, pub(in crate::move_anim) task_serial: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RolePlaySilhouette {
    pub species: String, pub back: bool, pub x: i32, pub y: i32,
    pub priority: i32, pub alpha: u8, pub x_scale: i32, pub y_scale: i32,
    pub double_size: bool, pub white_only: bool,
}

pub(in crate::move_anim) struct AnimCtx<'a> {
    pub(in crate::move_anim) trainer_ball: &'a Option<Box<ball_throw::State>>,
    pub(in crate::move_anim) safari: &'a mut Option<Box<safari::State>>,
    pub(in crate::move_anim) fade: &'a mut Option<ScriptFade>,
    /// The hardware fade singleton (a second slot: no animation drives both
    /// at once, and the decomp's `mode` field would be the only difference).
    pub(in crate::move_anim) hw_fade: &'a mut Option<HwFade>,
    pub(in crate::move_anim) battlers: &'a mut [BattlerAnchor; 4],
    /// Per-battler `x2`/`y2` as the `ShakeMon` family leaves them.
    /// Native ids interleave the player and enemy at each flank.
    /// The ROM keeps one field per sprite (`gSprites[].x2`) and every shake
    /// task reads-modifies-writes *that*, which is what makes
    /// `ShakeMonInPlace`'s relative walk and two tasks on one mon compose.
    pub(in crate::move_anim) shakes: &'a mut [[i32; 2]; 4],
    /// The rotation each battler sprite's own matrix holds — the port's
    /// `gOamMatrices`, the field `SetSpriteRotScale` leaves behind and the one
    /// the picture is drawn through a frame later ([`MoveAnim::sprite_rot`]).
    /// A property of the *sprite* rather than of the task that wrote it: a
    /// `RotateMon*` task that destroys itself without resetting (mode 0) hands
    /// the tilt to whoever reads it next.
    pub(in crate::move_anim) sprite_rot: &'a mut [Option<i32>; 4],
    pub(in crate::move_anim) substitute_picture: &'a mut [Option<bool>; 4],
    pub(in crate::move_anim) picture_alpha: &'a mut [u8;4],
    pub(in crate::move_anim) picture_matrix: &'a mut [Option<(i32,i32,i32,i32)>;4],
    pub(in crate::move_anim) mon_palette_blend: &'a mut [Option<(u8, [i32; 3])>; 4],
    pub(in crate::move_anim) role_play: &'a mut Option<RolePlaySilhouette>,
    pub(in crate::move_anim) scanline_dx: &'a mut Option<Box<[i16; 112]>>,
    pub(in crate::move_anim) bg_palette_blend: &'a mut [Option<(u8,[i32;3])>;16],
    pub(in crate::move_anim) mon_bg_copies: &'a mut [Option<MonBgCopy>;2],
    pub(in crate::move_anim) drawn_mon_palette_blend: &'a mut [Option<(u8,[i32;3])>;4],
    pub(in crate::move_anim) drawn_bg_palette_blend: &'a mut [Option<(u8,[i32;3])>;16],
    pub(in crate::move_anim) sprite_palette_rotation: &'a mut u8,
    pub(super) tag_palette: &'a mut TagPalette,
    pub(super) traces: &'a mut Vec<mon_trace::TracePicture>,
    pub(in crate::move_anim) raw_bg_base: &'a mut RawBgPalettes, pub(in crate::move_anim) raw_bg_faded: &'a mut RawBgPalettes, pub(in crate::move_anim) drawn_raw_bg: &'a mut RawBgPalettes,
    pub(in crate::move_anim) minimize:&'a mut Option<MinimizeAnimation>,
    pub(in crate::move_anim) stat_change: &'a mut Option<StatChangeMask>,
    pub(in crate::move_anim) metal: &'a mut Option<MetallicShine>,
    pub(in crate::move_anim) cure: &'a mut Option<CureBubbles>,
    pub(in crate::move_anim) surf: &'a mut Option<SurfWave>,
    pub(in crate::move_anim) gray: &'a mut [bool; 4],
    pub(in crate::move_anim) video_work: &'a mut Option<VideoWork>,
    pub(in crate::move_anim) form_change: &'a mut Option<form_change::State>,
    pub(in crate::move_anim) frame:u32,pub(in crate::move_anim) sfx: &'a mut Vec<SfxEvent>,
    pub(in crate::move_anim) se_until: &'a mut [u32; 2],
    pub(in crate::move_anim) arg1: i32,
    pub(in crate::move_anim) arg7: &'a mut i32,
    pub(in crate::move_anim) custom_pan: &'a mut i32,
    pub(in crate::move_anim) hidden: &'a mut [bool; 4],
    pub(in crate::move_anim) move_power: u8,
    pub(in crate::move_anim) cpu_terrain_x: i32,
    pub(in crate::move_anim) spawned_tasks: &'a mut Vec<LiveTask>,
    pub(in crate::move_anim) next_task_serial: &'a mut u64,
    pub(in crate::move_anim) bg_scroll: &'a mut [i16;2],
    pub(in crate::move_anim) bg_small_screen: &'a mut bool,
    pub(in crate::move_anim) blend_eva: &'a mut Option<u8>, pub(in crate::move_anim) blend_evb: &'a mut Option<u8>,
    pub(in crate::move_anim) spawned: &'a mut Vec<AnimSprite>,
    /// The rank of the sprite whose callback is running (`sprite->subpriority`)
    /// — the value `AnimWishStar_Step` reads to make its starlets at
    /// `sprite->subpriority + 1` (battle_anim_effects_3.c:2103-2107).  The
    /// tick loop writes it before every sprite's callback; a *task* machine
    /// (which owns no sprite) sees whatever the last one left.
    pub(in crate::move_anim) sprite_subpriority: i32,
    /// Sprites a task is waiting on (the decomp's per-task counters):
    /// `AnimEruptionLaunchRock` and `AnimVoltTackleBolt` decrement it as they
    /// go (decomp `gTasks[..].data[idx]--`).  One such task runs at a time.
    pub(in crate::move_anim) awaited: &'a mut i32,
    /// Where the script's attacker / target live in `battlers`.
    pub(in crate::move_anim) attacker_slot: usize,
    pub(in crate::move_anim) target_slot: usize,
    pub(in crate::move_anim) battler_count: usize,
    /// The global `Random()` stream, shared with the script side: a sprite
    /// callback that draws random numbers moves the same LCG the scripts do.
    pub(in crate::move_anim) rng: &'a mut u32,
    pub(in crate::move_anim) rng_calls: &'a mut u64,
}

impl AnimCtx<'_> {
    pub(in crate::move_anim) fn flush_initial_fade(&mut self) {
        let pending=self.fade.as_mut().and_then(|f|f.pending_initial.take().map(|pass|(*f,pass)));
        if let Some((fade,pass))=pending {
            apply_fade_pass(fade,pass,self.tag_palette,self.mon_palette_blend,self.bg_palette_blend,self.raw_bg_base,self.raw_bg_faded);
            self.tag_palette.publish();
            // BeginNormalPaletteFade immediately CpuCopy32s the entire faded
            // palette buffer to PLTT, including other pending palette writes.
            *self.drawn_mon_palette_blend=*self.mon_palette_blend;
            *self.drawn_bg_palette_blend=*self.bg_palette_blend;
            *self.drawn_raw_bg=*self.raw_bg_faded;
        }
    }
    pub(in crate::move_anim) fn update_fade(&mut self) {
        let update=self.fade.as_mut().and_then(|f|f.walk.tick().map(|pass|(*f,pass)));
        if let Some((fade,pass))=update {apply_fade_pass(fade,pass,self.tag_palette,self.mon_palette_blend,self.bg_palette_blend,self.raw_bg_base,self.raw_bg_faded);}
        if let Some(f)=self.hw_fade.as_mut() {f.tick();}
    }

    pub(in crate::move_anim) fn fade_active(&self) -> bool {
        self.fade.as_ref().is_some_and(|f| f.active())
    }

    /// `Random()` — see `lcg_random`.
    pub(in crate::move_anim) fn random(&mut self) -> i32 {
        *self.rng_calls+=1;
        lcg_random(self.rng)
    }

    pub(in crate::move_anim) fn emit_se(&mut self, song: i32, pan: i32) {
        self.sfx.push(SfxEvent { frame: self.frame, song, pan });
        if let Some(se) = firered_data::sfx::se_for(song as u16) {
            if matches!(se.player, 1 | 2) {
                let len = if se.loops { u32::MAX } else { se.track_frames + SE_CLEAR_FRAME };
                self.se_until[(se.player - 1) as usize] = self.frame.saturating_add(len);
            }
        }
    }

    /// The anchor a script-side id names (ANIM_ATTACKER / ANIM_TARGET).
    pub(in crate::move_anim) fn anchor_mut(&mut self, side: i32) -> &mut BattlerAnchor {
        let slot = role_slot(side, self.attacker_slot, self.target_slot);
        &mut self.battlers[slot]
    }

    pub(in crate::move_anim) fn anchor(&self, side: i32) -> &BattlerAnchor {
        let slot = role_slot(side, self.attacker_slot, self.target_slot);
        &self.battlers[slot]
    }
}

/// AnimWavyMusicNotes_CalcVelocity (battle_anim_effects_1.c:5365-5379):
/// `xSpeedFactor` frames' worth of travel `time`, then the per-frame
/// velocities in sixteenths of a pixel.
pub(in crate::move_anim) fn wavy_note_velocity(dx: i32, dy: i32, speed_factor: i32) -> (i32, i32) {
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
pub(in crate::move_anim) fn arc_tan2_neg(dx: i32, dy: i32) -> u16 {
    if dx == 0 && dy == 0 {
        return 0;
    }
    0u16.wrapping_sub(firered_data::trig::gba_bios_arctan2(dx, dy))
}

