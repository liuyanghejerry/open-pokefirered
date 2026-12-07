//! `applymovement` sequences, extracted from pret/pokefirered by
//! `scripts/extract_movements.py` (`data/scripts/movement.inc` for the shared
//! `Common_Movement_*` set, `data/maps/<Map>/scripts.inc` for each map's own
//! `*_Movement_*` labels).
//!
//! The executor lives in `firered-app`; this module is the table plus the
//! per-instruction timing, which comes from `src/event_object_movement.c`:
//!
//! * a walk step is `Speed::frames()` — the fast speeds are `sStepTimes`'
//!   `sSpeed*StepFuncs` counts (Normal **16**, Fast **8**, Fast2 **6**,
//!   Faster **4**, Fastest **2**, `src/event_object_movement.c:8925-8931`),
//!   while the `walk_slow*` families move off the sprite anim instead
//!   (Slower **32**, Slow **24**, Slowest **160**, :8959-9019);
//! * `delay_N` is exactly N frames (`MovementAction_Delay*`, one per macro);
//! * an emote only *spawns* the bubble (the movement runs on — the scripts
//!   that want a pause chain `Common_Movement_Delay48` themselves), so it
//!   costs no frames here.

/// A walk speed, in the ROM's own `MOVE_SPEED_*` order
/// (`src/event_object_movement.c:158-165`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Slowest,
    Slower,
    Slow,
    Normal,
    Fast,
    /// The ROM's `MOVE_SPEED_FAST_2`: no `walk_fast2_*` macro exists, but the
    /// water current's own action asks for it
    /// (`MovementAction_RideWaterCurrent*_Step0`,
    /// src/event_object_movement.c:6257-6261) and so does the bicycle.
    Fast2,
    Faster,
    Fastest,
}

impl Speed {
    /// Frames one tile takes. The fast half is the ROM's `sStepTimes` table
    /// (`src/event_object_movement.c:8925-8931` over the `sSpeed*StepFuncs`
    /// arrays): Normal = 16 × `Step1`, Fast = 8 × `Step2` (`MOVE_SPEED_FAST_1`),
    /// `Fast2` = 6 × `{Step2, Step3, Step3}` (`MOVE_SPEED_FAST_2`, the water
    /// current's own speed), `Faster` = 4 × `Step4` (`MOVE_SPEED_FASTER`, which
    /// `walk_faster_*` asks for) and `Fastest` = 2 × `Step8`. The slow half is
    /// not in that table at all — the `walk_slow*` actions move the sprite off
    /// its anim instead:
    ///
    /// * `Slower` — `UpdateWalkSlowerAnim` (:8959-8973): a pixel on every even
    ///   `tDelay`, first pass moves, then alternate; the sixteenth pixel lands on pass 31;
    /// * `Slow` — `UpdateWalkSlowAnim` (:8989-9001): a pixel while
    ///   `++tDelay < 3` else `tDelay = 0`, a repeating move/move/pause beat; the sixteenth pixel lands on pass 23;
    /// * `Slowest` — `UpdateWalkSlowestAnim` (:9007-9019): a pixel when
    ///   `++tDelay > 9`, ten frames each, 160.
    pub fn frames(self) -> u32 {
        match self {
            Speed::Slowest => 160,
            Speed::Slower => 31,
            Speed::Slow => 23,
            // `sSpeedNormalStepFuncs` = 16 × Step1 (…:8866-8883).
            Speed::Normal => 16,
            // `sSpeedFast1StepFuncs` = 8 × Step2 (…:8885-8895).
            Speed::Fast => 8,
            // `MovementAction_WalkFaster*_Step0` asks for `MOVE_SPEED_FASTER`
            // (:6321-6325) = 4 × Step4 (…:8906-8911).
            Speed::Faster => 4,
            // `sSpeedFast2StepFuncs` = {Step2, Step3, Step3, Step2, Step3, Step3}
            // (…:8897-8904) = 16 px in 6 frames.
            Speed::Fast2 => 6,
            // `sSpeedFastestStepFuncs` = 2 × Step8 (…:8913-8917); the port's own
            // use is `Instruction::Slide` (`MovementAction_Slide*_Step0` asks
            // for the same speed, :6385-6389).
            Speed::Fastest => 2,
        }
    }

    /// Pixel displacement after `elapsed` native action callbacks. Step0 calls
    /// Step1 immediately; slow actions stop at the sixteenth moved pixel.
    pub fn pixels(self, elapsed: u32) -> u32 {
        let elapsed = elapsed.min(self.frames());
        match self {
            Self::Slowest => elapsed / 10,
            Self::Slower => (elapsed + 1) / 2,
            Self::Slow => elapsed - elapsed / 3,
            Self::Normal => elapsed,
            Self::Fast => elapsed * 2,
            Self::Fast2 => [0, 2, 5, 8, 10, 13, 16][elapsed as usize],
            Self::Faster => elapsed * 4,
            Self::Fastest => elapsed * 8,
        }
    }

    /// Frames one `walk_in_place_*` step takes. The ROM's in-place actions
    /// pass their length straight to `InitMoveInPlace` — 32 for
    /// `walk_in_place_slow_*`, 16 for `walk_in_place_*`/`..._normal_*`, 8 for
    /// `..._fast_*` and 4 for `..._faster_*`
    /// (src/event_object_movement.c:6155-6255) — and do *not* reuse the walk
    /// speeds above (`walk_slow_*` crawls over 24 frames a tile, its in-place
    /// namesake takes 32). The nurse's walk-in-place is a `faster`
    /// one, so this is what puts her turn back on the heal's own frame
    /// (docs/regression-m652 measured south at last-ball + 196).
    pub fn in_place_frames(self) -> u32 {
        match self {
            Speed::Slowest | Speed::Slower | Speed::Slow => 32,
            Speed::Normal => 16,
            Speed::Fast | Speed::Fast2 => 8,
            Speed::Faster | Speed::Fastest => 4,
        }
    }
}

/// The four cardinal directions the movement macros spell out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Down,
    Up,
    Left,
    Right,
}

/// The emotes the executor can raise (`MovementAction_Emote*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emote {
    Exclamation,
    Question,
    X,
    DoubleExclamation,
    Smile,
}

/// One movement instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    /// Original reveal_trainer action; ordinary trainers finish without sprite writes.
    RevealTrainer,
    /// `face_<dir>` / `face_<dir>_fast`: turn, no motion.
    Face(Dir),
    /// `walk_<dir>` and its speed variants: one tile in that direction.
    Walk { dir: Dir, speed: Speed },
    /// `walk_in_place_<dir>` and its variants: the step animation with no
    /// tile crossed.
    WalkInPlace { dir: Dir, speed: Speed },
    /// `delay_N`: N frames of nothing (`Common_Movement_Delay48` is three
    /// `delay_16`s).
    Delay(u8),
    /// `jump_2_*` / `jump_*` / `jump_in_place_*`: the arc families. `turn` is
    /// the paired `jump_in_place_down_up` family's mid-air turn.
    Jump { dir: Dir, distance: JumpDistance, turn: Option<Dir> },
    /// `slide_*`: a normal move at the fastest speed with the sprite held
    /// (`MovementAction_Slide*`, src/event_object_movement.c:6385-6448).
    Slide(Dir),
    /// `player_run_*`: the player's own run (`StartRunningAnim`,
    /// src/event_object_movement.c:5333-5337 — `MOVE_SPEED_FAST_1`).
    PlayerRun(Dir),
    /// Original InitRunSlow/UpdateRunSlowAnim: alternating Step1/Step2,
    /// eleven callbacks for sixteen pixels; retains the running animation.
    PlayerRunSlow(Dir),
    /// `disable_anim` sets ObjectEvent.inanimate; `restore_anim` restores
    /// the graphics-info default. Neither writes sprite->animPaused.
    Inanimate(bool),
    /// Only changes ObjectEvent.fixedPriority; neither action triggers ground.
    FixedPriority(bool),
    /// Native facingDirectionLocked; movement direction/coordinates still change.
    FacingLocked(bool),
    /// Persistent ObjectEvent.disableJumpLandingGroundEffect (false when enabled).
    JumpLandingGroundEffect(bool),
    /// `emote_*`: the bubble goes up; the sequence runs on.
    Emote(Emote),
    /// `face_player` / `face_away_player` / `face_original_direction`.
    FacePlayer,
    FaceAwayPlayer,
    FaceOriginalDirection,
    /// `set_invisible` / `set_visible`.
    SetVisible(bool),
    /// `nurse_joy_bow` (`MOVEMENT_ACTION_NURSE_JOY_BOW_DOWN`,
    /// src/event_object_movement.c:7020-7024): the object turns south and
    /// plays its bow — `sAnim_NurseBow` is [`NURSE_BOW_STAND_FRAMES`] frames
    /// standing, [`NURSE_BOW_DOWN_FRAMES`] bowing, then standing again
    /// (src/data/object_events/object_event_anims.h:854-859).
    NurseBow,
    /// Restart the current sprite animation and wait for its actual END.
    /// MOVEMENT_ACTION_START_ANIM_IN_DIRECTION, event_object_movement.c:6618.
    StartAnimInDirection,
    /// `cut_tree` / `rock_smash_break` (`MOVEMENT_ACTION_CUT_TREE` /
    /// `MOVEMENT_ACTION_ROCK_SMASH_BREAK`, src/event_object_movement.c:
    /// 7136-7189): the obstacle plays `ANIM_REMOVE_OBSTACLE`'s four removal
    /// frames (six each for the tree's `sAnim_TreeCut`, eight each for the
    /// rock's `sAnim_RockBreak`), then blinks for
    /// [`OBSTACLE_BLINK_FRAMES`] frames and stays invisible
    /// (`MovementAction_…_Step2`; the script's own `removeobject` then takes it
    /// out of the object list).
    ObstacleBreak {
        /// Frames each removal picture is held (`ANIMCMD_FRAME(…, n)`).
        pic_frames: u32,
    },
    /// `step_end`: the sequence is over.
    StepEnd,
}

/// `sAnim_NurseBow`'s own beats: 8 frames on the standing frame, 32 on the
/// bow, 8 more standing.
pub const NURSE_BOW_STAND_FRAMES: u32 = 8;
pub const NURSE_BOW_DOWN_FRAMES: u32 = 32;

/// How far a `jump_*` goes (`JUMP_DISTANCE_*`,
/// src/event_object_movement.c:9089-9101).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpDistance {
    /// `jump_in_place_*`: 16 frames, no tile crossed.
    InPlace,
    /// `jump_*`: 16 frames, one tile.
    Normal,
    /// `jump_2_*`: 32 frames, two tiles — one on the way up, one on landing.
    Far,
}

/// `sJumpY_High` — the arc a `JUMP_TYPE_HIGH` jump reads (16 steps, twice
/// for a far jump).
const HIGH_ARC: [i32; 16] = [-4, -6, -8, -10, -11, -12, -12, -12, -11, -10, -9, -8, -6, -4, 0, 0];
/// `sJumpY_Normal`.
const NORMAL_ARC: [i32; 16] = [-2, -4, -6, -8, -9, -10, -10, -10, -9, -8, -6, -5, -3, -2, 0, 0];

impl JumpDistance {
    /// `distanceToTime` (src/event_object_movement.c:9091-9095). A far jump's
    /// 32 frames are read into 16 arc steps (`distanceToShift`, `:9096-9100`).
    pub fn frames(self) -> u32 {
        match self {
            JumpDistance::Far => 32,
            _ => 16,
        }
    }

    /// `distanceToShift`: a far jump reads the arc table every other frame.
    pub fn shift(self) -> u32 {
        match self {
            JumpDistance::Far => 1,
            _ => 0,
        }
    }

    /// `DoJumpSpecialSpriteMovement`'s own clock (src/event_object_movement.c:
    /// 9123-9150): the *special* jump — the one `InitJumpSpecial` sets up,
    /// which the surf ride's hop onto the water and `CreateStopSurfingTask`'s
    /// hop back onto land both use — is twice as long as the regular one
    /// (`duration[] = {0x20, 0x20, 0x40}`) and moves one pixel every *other*
    /// frame, with the arc read at half speed (`shifts[] = {1, 1, 2}`).
    pub fn special_frames(self) -> u32 {
        match self {
            JumpDistance::Far => 64,
            _ => 32,
        }
    }

    /// The special jump's arc, `i` frames in: the high table, one step every
    /// other frame (`sprite->sTimer >> 1`, `:9135`).
    pub fn arc_y_special(self, i: u32) -> i32 {
        HIGH_ARC[(i >> 1).min(15) as usize]
    }

    /// How many tiles the object crosses. `sJumpInitDisplacements` shifts the
    /// coords one tile when the jump *starts* (`InitJump`,
    /// src/event_object_movement.c:5716-5739), and `sJumpDisplacements`
    /// (`src/data/object_events/movement_action_func_tables.h:763-773`) shifts
    /// the far jump's second tile at the halfway mark.
    pub fn tiles(self) -> i32 {
        match self {
            JumpDistance::InPlace => 0,
            JumpDistance::Normal => 1,
            JumpDistance::Far => 2,
        }
    }

    /// The arc's y offset `i` frames into the jump (`sJumpY_High` /
    /// `sJumpY_Normal`, src/event_object_movement.c:9050-9073) — negative is
    /// up the screen. In-place and the two-tile jump use the high arc, the
    /// one-tile jump the normal one (`InitJumpRegular(…, JUMP_TYPE_*)`,
    /// `:5816-5878` and `:6810-6876`).
    pub fn arc_y(self, i: u32) -> i32 {
        let table = match self {
            JumpDistance::Normal => NORMAL_ARC,
            _ => HIGH_ARC,
        };
        table[(i >> self.shift()).min(15) as usize]
    }

    /// The same table with the *type* named instead of the distance: the
    /// field effects' own jumps call `InitJump(…, JUMP_TYPE_HIGH)` whatever
    /// their distance (`InitJumpSpecial`, src/event_object_movement.c:6635-6638
    /// — the surf ride's hop onto the water is a one-tile `JUMP_TYPE_HIGH`).
    pub fn arc_y_high(self, i: u32) -> i32 {
        HIGH_ARC[(i >> self.shift()).min(15) as usize]
    }
}

impl Instruction {
    /// How many frames this instruction takes. A walk is one tile at the
    /// instruction's speed, everything else is instant except the delays.
    pub fn frames(self) -> u32 {
        if let Self::ObstacleBreak { pic_frames } = self {
            // The obstacle's anim (four pictures) plus the blink.
            return pic_frames * 4 + OBSTACLE_BLINK_FRAMES;
        }
        match self {
            Instruction::Walk { speed, .. } => speed.frames(),
            Instruction::WalkInPlace { speed, .. } => speed.in_place_frames(),
            Instruction::Delay(n) => n as u32,
            Instruction::Jump { distance, .. } => distance.frames(),
            // `MovementAction_Slide*` moves at `MOVE_SPEED_FASTEST`, the run at
            // `MOVE_SPEED_FAST_1` (src/event_object_movement.c:5333-5337,
            // 6385-6448).
            Instruction::Slide(_) => Speed::Fastest.frames(),
            Instruction::PlayerRun(_) => Speed::Fast.frames(),
            Instruction::PlayerRunSlow(_) => 11,
            // `sAnim_NurseBow` runs its three beats to the end before the next
            // instruction (`MovementAction_NurseJoyBowDown_Step0` keeps the
            // action alive while the anim plays).
            Instruction::NurseBow => {
                NURSE_BOW_STAND_FRAMES * 2 + NURSE_BOW_DOWN_FRAMES
            }
            _ => 0,
        }
    }

    pub fn parse(name: &str) -> Option<Instruction> {
        use crate::movement::Emote as EmoteKind;
        use Instruction::*;
        let dir = |d: &str| match d {
            "down" => Some(Dir::Down),
            "up" => Some(Dir::Up),
            "left" => Some(Dir::Left),
            "right" => Some(Dir::Right),
            _ => None,
        };
        if let Some(rest) = name.strip_prefix("face_") {
            let rest = rest.strip_suffix("_fast").unwrap_or(rest);
            if let Some(d) = dir(rest) {
                return Some(Face(d));
            }
            return match name {
                "face_player" => Some(FacePlayer),
                "face_away_player" => Some(FaceAwayPlayer),
                "face_original_direction" => Some(FaceOriginalDirection),
                _ => None,
            };
        }
        if name == "reveal_trainer" { return Some(RevealTrainer); }
        if name == "step_end" {
            return Some(StepEnd);
        }
        if let Some(rest) = name.strip_prefix("delay_") {
            return rest.parse::<u8>().ok().map(Delay);
        }
        if let Some(rest) = name.strip_prefix("emote_") {
            return match rest {
                "exclamation_mark" => Some(Emote(EmoteKind::Exclamation)),
                "question_mark" => Some(Emote(EmoteKind::Question)),
                "x" => Some(Emote(EmoteKind::X)),
                "double_exclamation_mark" => Some(Emote(EmoteKind::DoubleExclamation)),
                "smile" => Some(Emote(EmoteKind::Smile)),
                _ => None,
            };
        }
        if name == "set_invisible" {
            return Some(SetVisible(false));
        }
        if name == "set_visible" {
            return Some(SetVisible(true));
        }
        if name == "lock_facing_direction" { return Some(FacingLocked(true)); }
        if name == "unlock_facing_direction" { return Some(FacingLocked(false)); }
        if name == "set_fixed_priority" { return Some(FixedPriority(true)); }
        if name == "clear_fixed_priority" { return Some(FixedPriority(false)); }
        if name == "enable_jump_landing_ground_effect" { return Some(JumpLandingGroundEffect(true)); }
        if name == "disable_jump_landing_ground_effect" { return Some(JumpLandingGroundEffect(false)); }
        if name == "disable_anim" {
            return Some(Inanimate(true));
        }
        if name == "restore_anim" {
            return Some(Inanimate(false));
        }
        if name == "nurse_joy_bow" {
            return Some(NurseBow);
        }
        if name == "cut_tree" {
            // `sAnim_TreeCut`: four pictures, six frames each
            // (src/data/object_events/object_event_anims.h:869-875).
            return Some(ObstacleBreak { pic_frames: CUT_TREE_PIC_FRAMES });
        }
        if name == "rock_smash_break" {
            // `sAnim_RockBreak`: four pictures, eight frames each (…:861-867).
            return Some(ObstacleBreak { pic_frames: ROCK_SMASH_PIC_FRAMES });
        }
        // The arc families (asm/macros/movement.inc:27, 83-92): the paired
        // in-place ones turn at the top of the arc (`DoJumpInPlaceAnim`,
        // src/event_object_movement.c:6806-6814).
        if let Some(rest) = name.strip_prefix("jump_in_place_") {
            if let Some((a, b)) = rest.split_once('_') {
                return Some(Jump {
                    dir: dir(a)?,
                    distance: JumpDistance::InPlace,
                    turn: Some(dir(b)?),
                });
            }
            return dir(rest).map(|d| Jump {
                dir: d,
                distance: JumpDistance::InPlace,
                turn: None,
            });
        }
        if let Some(rest) = name.strip_prefix("jump_2_") {
            return dir(rest).map(|d| Jump { dir: d, distance: JumpDistance::Far, turn: None });
        }
        if let Some(rest) = name.strip_prefix("jump_") {
            return dir(rest).map(|d| Jump { dir: d, distance: JumpDistance::Normal, turn: None });
        }
        if let Some(rest) = name.strip_prefix("slide_") {
            return dir(rest).map(Slide);
        }
        if let Some(rest) = name.strip_prefix("player_run_") {
            return if let Some(rest)=rest.strip_suffix("_slow") {
                dir(rest).map(PlayerRunSlow)
            }else {dir(rest).map(PlayerRun)};
        }
        if let Some(rest)=name.strip_prefix("ride_water_current_") {
            // The original macro deliberately spells the left action lefft.
            let direction=if rest=="lefft" {Some(Dir::Left)}else {dir(rest)};
            return direction.map(|dir|Walk {dir,speed:Speed::Fast2});
        }
        if let Some(rest) = name.strip_prefix("walk_in_place_") {
            // `walk_in_place_slow_down`, `..._normal_up`, `..._fast_left`,
            // `..._faster_right`.
            let (speed, tail) = if let Some(t) = rest.strip_prefix("slowest_") {
                (Speed::Slowest, t)
            } else if let Some(t) = rest.strip_prefix("slower_") {
                (Speed::Slower, t)
            } else if let Some(t) = rest.strip_prefix("slow_") {
                (Speed::Slow, t)
            } else if let Some(t) = rest.strip_prefix("normal_") {
                (Speed::Normal, t)
            } else if let Some(t) = rest.strip_prefix("faster_") {
                (Speed::Faster, t)
            } else if let Some(t) = rest.strip_prefix("fast_") {
                (Speed::Fast, t)
            } else {
                // Bare `walk_in_place_<dir>` is `WalkInPlaceNormal*` (16).
                (Speed::Normal, rest)
            };
            return dir(tail).map(|dir| WalkInPlace { dir, speed });
        }
        if let Some(rest) = name.strip_prefix("walk_") {
            let (speed, tail) = if let Some(t) = rest.strip_prefix("slowest_") {
                (Speed::Slowest, t)
            } else if let Some(t) = rest.strip_prefix("slower_") {
                (Speed::Slower, t)
            } else if let Some(t) = rest.strip_prefix("slow_") {
                (Speed::Slow, t)
            } else if let Some(t) = rest.strip_prefix("fast_") {
                (Speed::Fast, t)
            } else if let Some(t) = rest.strip_prefix("faster_") {
                (Speed::Faster, t)
            } else {
                (Speed::Normal, rest)
            };
            return dir(tail).map(|dir| Walk { dir, speed });
        }
        None
    }
}

include!(concat!(env!("OUT_DIR"), "/static_movements.rs"));

#[cfg(test)]
pub(crate) static MOVEMENTS_JSON: &str = include_str!("../../../assets/movements.json");

/// The extracted table: the shared `Common_Movement_*` sequences plus each
/// map's own labels, backed directly by `.rodata` (`0` bytes of heap).
pub struct MovementSet;

static SHARED_MOVEMENT_SET: MovementSet = MovementSet;

impl MovementSet {
    pub fn load() -> Self {
        MovementSet
    }

    pub fn shared() -> &'static MovementSet {
        &SHARED_MOVEMENT_SET
    }

    /// The instructions of `label` on `map`, falling back to the shared
    /// `Common_Movement_*` set (scripts apply both from the same namespace).
    pub fn sequence(&self, map: &str, label: &str) -> Option<&[Instruction]> {
        self.local_sequence(map, label)
            .or_else(|| self.common_sequence(label))
    }

    pub fn unchanged_local_sequence(
        &self,
        map: &str,
        label: &str,
        rows: &[String],
    ) -> Option<&[Instruction]> {
        let mi = STATIC_MAP_MOVEMENTS
            .binary_search_by_key(&map, |&(m, _)| m)
            .ok()?;
        let seqs = STATIC_MAP_MOVEMENTS[mi].1;
        let li = seqs.binary_search_by_key(&label, |&(l, _, _)| l).ok()?;
        let (_, src, instrs) = seqs[li];
        if src.len() != rows.len() || src.iter().zip(rows).any(|(a, b)| *a != b.as_str()) {
            return None;
        }
        Some(instrs)
    }

    pub fn local_sequence(&self, map: &str, label: &str) -> Option<&[Instruction]> {
        let mi = STATIC_MAP_MOVEMENTS
            .binary_search_by_key(&map, |&(m, _)| m)
            .ok()?;
        let seqs = STATIC_MAP_MOVEMENTS[mi].1;
        let li = seqs.binary_search_by_key(&label, |&(l, _, _)| l).ok()?;
        Some(seqs[li].2)
    }

    pub fn common_sequence(&self, label: &str) -> Option<&[Instruction]> {
        let ci = STATIC_COMMON_MOVEMENTS
            .binary_search_by_key(&label, |&(l, _, _)| l)
            .ok()?;
        Some(STATIC_COMMON_MOVEMENTS[ci].2)
    }

    pub(crate) fn raw_sequence_tokens(
        map: &str,
        label: &str,
    ) -> Option<&'static [&'static str]> {
        if let Ok(mi) = STATIC_MAP_MOVEMENTS.binary_search_by_key(&map, |&(m, _)| m) {
            let seqs = STATIC_MAP_MOVEMENTS[mi].1;
            if let Ok(li) = seqs.binary_search_by_key(&label, |&(l, _, _)| l) {
                return Some(seqs[li].1);
            }
        }
        STATIC_COMMON_MOVEMENTS
            .binary_search_by_key(&label, |&(l, _, _)| l)
            .ok()
            .map(|ci| STATIC_COMMON_MOVEMENTS[ci].1)
    }

    /// Every label of a map (audit/tests).
    pub fn map_labels(&self, map: &str) -> Vec<&str> {
        STATIC_MAP_MOVEMENTS
            .binary_search_by_key(&map, |&(m, _)| m)
            .ok()
            .map(|mi| STATIC_MAP_MOVEMENTS[mi].1.iter().map(|&(l, _, _)| l).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The walk timings are the ROM's own step counts: `sStepTimes` for the
    /// fast half (`src/event_object_movement.c:8925-8931`) and the anim-driven
    /// `UpdateWalk*Anim` cadences for the slow half (:8959-9019).
    #[test]
    fn facing_lock_preserves_the_real_indigo_push_sequence() {
        let movements = MovementSet::load();
        assert_eq!(movements.sequence("IndigoPlateau_Exterior", "IndigoPlateau_Exterior_Movement_PushPlayerOutOfWay").unwrap(),
            &[Instruction::Face(Dir::Right), Instruction::FacingLocked(true),
              Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
              Instruction::FacingLocked(false), Instruction::StepEnd]);
    }

    #[test]
    fn step_pixels_and_completion_match_native_cpu_profiles() {
        for (speed, csv) in [
            (Speed::Slowest, include_str!("../../../docs/regression-field-step-speed-rom/slowest.csv")),
            (Speed::Slower, include_str!("../../../docs/regression-field-step-speed-rom/slower.csv")),
            (Speed::Slow, include_str!("../../../docs/regression-field-step-speed-rom/slow.csv")),
            (Speed::Normal, include_str!("../../../docs/regression-field-step-speed-rom/normal.csv")),
            (Speed::Fast, include_str!("../../../docs/regression-field-step-speed-rom/fast.csv")),
            (Speed::Fast2, include_str!("../../../docs/regression-field-step-speed-rom/fast2.csv")),
            (Speed::Faster, include_str!("../../../docs/regression-field-step-speed-rom/faster.csv")),
            (Speed::Fastest, include_str!("../../../docs/regression-field-step-speed-rom/fastest.csv")),
        ] {
            for line in csv.lines().skip(1) {
                let row: Vec<i32> = line.split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(speed.pixels(row[0] as u32) as i32, -row[1], "{speed:?}, native frame {}", row[0]);
                assert_eq!(row[0] >= speed.frames() as i32, row[5] != 0);
            }
        }
    }

    #[test]
    fn walk_speeds_are_the_roms_step_tables() {
        assert_eq!(Speed::Normal.frames(), 16, "16 × Step1");
        assert_eq!(Speed::Fast.frames(), 8, "8 × Step2");
        assert_eq!(Speed::Fast2.frames(), 6, "the current's MOVE_SPEED_FAST_2");
        assert_eq!(Speed::Faster.frames(), 4, "walk_faster asks for MOVE_SPEED_FASTER");
        assert_eq!(Speed::Fastest.frames(), 2);
        assert_eq!(Speed::Slower.frames(), 31, "starts with a moved pixel");
        assert_eq!(Speed::Slow.frames(), 23, "last move precedes the pause");
        assert_eq!(Speed::Slowest.frames(), 160, "ten frames a pixel");
        let walk = Instruction::Walk { dir: Dir::Left, speed: Speed::Normal };
        assert_eq!(walk.frames(), 16);
        assert_eq!(Instruction::Delay(16).frames(), 16);
        assert_eq!(Instruction::Delay(48).frames(), 48);
        assert_eq!(Instruction::Face(Dir::Up).frames(), 0, "a turn is instant");
    }

    #[test]
    fn facing_lock_and_all_extracted_actions_are_recognized() {
        assert_eq!(Instruction::parse("lock_facing_direction"), Some(Instruction::FacingLocked(true)));
        assert_eq!(Instruction::parse("unlock_facing_direction"), Some(Instruction::FacingLocked(false)));
        let doc: serde_json::Value = serde_json::from_str(MOVEMENTS_JSON).unwrap();
        for sequence in doc["common"].as_object().unwrap().values().chain(
            doc["maps"].as_object().unwrap().values().flat_map(|m| m.as_object().unwrap().values())) {
            for name in sequence.as_array().unwrap() {
                let name = name.as_str().unwrap();
                assert!(Instruction::parse(name).is_some(), "unsupported extracted action: {name}");
            }
        }
    }

    /// The instruction names parse the way `asm/macros/movement.inc` spells
    /// them (the speed prefix sits between `walk_` and the direction).
    #[test]
    fn instructions_parse_the_macros() {
        use crate::movement::Emote as EmoteKind;
        use Instruction::*;
        assert_eq!(
            Instruction::parse("walk_left"),
            Some(Walk { dir: Dir::Left, speed: Speed::Normal })
        );
        assert_eq!(
            Instruction::parse("walk_fast_down"),
            Some(Walk { dir: Dir::Down, speed: Speed::Fast })
        );
        assert_eq!(
            Instruction::parse("walk_slower_right"),
            Some(Walk { dir: Dir::Right, speed: Speed::Slower })
        );
        assert_eq!(
            Instruction::parse("walk_in_place_faster_down"),
            Some(WalkInPlace { dir: Dir::Down, speed: Speed::Faster })
        );
        assert_eq!(
            Instruction::parse("walk_in_place_up"),
            Some(WalkInPlace { dir: Dir::Up, speed: Speed::Normal }),
            "the bare name is `WalkInPlaceNormal*`"
        );
        // In-place steps carry their own lengths (`InitMoveInPlace`):
        // 32 / 16 / 8 / 4, not the walk speeds' (`sStepTimes`).
        assert_eq!(Speed::Slow.in_place_frames(), 32, "walk_in_place_slow_*");
        assert_eq!(Speed::Normal.in_place_frames(), 16);
        assert_eq!(Speed::Fast.in_place_frames(), 8);
        assert_eq!(Speed::Faster.in_place_frames(), 4, "the nurse's own walk");
        assert_eq!(
            Instruction::parse("walk_in_place_faster_left").map(|i| i.frames()),
            Some(4)
        );
        assert_eq!(Instruction::parse("face_down_fast"), Some(Face(Dir::Down)));
        assert_eq!(Instruction::parse("face_original_direction"), Some(FaceOriginalDirection));
        assert_eq!(Instruction::parse("emote_exclamation_mark"), Some(Emote(EmoteKind::Exclamation)));
        assert_eq!(Instruction::parse("set_invisible"), Some(SetVisible(false)));
        assert_eq!(
            Instruction::parse("nurse_joy_bow"),
            Some(NurseBow),
            "the nurse's bow (`Movement_Bow`, data/scripts/pkmn_center_nurse.inc:63-66)"
        );
        assert_eq!(Instruction::parse("nurse_joy_bow").map(|i| i.frames()), Some(48));
        // The two HM obstacles' fall (M808): `sAnim_TreeCut`'s four pictures at
        // six frames and `sAnim_RockBreak`'s at eight, then the 32-frame blink.
        assert_eq!(
            Instruction::parse("cut_tree"),
            Some(ObstacleBreak { pic_frames: CUT_TREE_PIC_FRAMES }),
            "`Movement_CutTreeDown` (data/scripts/field_moves.inc:33-35)"
        );
        assert_eq!(Instruction::parse("cut_tree").map(|i| i.frames()), Some(24 + 32));
        assert_eq!(
            Instruction::parse("rock_smash_break"),
            Some(ObstacleBreak { pic_frames: ROCK_SMASH_PIC_FRAMES }),
            "`Movement_BreakRock` (data/scripts/field_moves.inc:98-100)"
        );
        assert_eq!(Instruction::parse("rock_smash_break").map(|i| i.frames()), Some(32 + 32));
        assert_eq!(Instruction::parse("set_fixed_priority"),Some(FixedPriority(true)));
        assert_eq!(Instruction::parse("clear_fixed_priority"),Some(FixedPriority(false)));
        assert_eq!(FixedPriority(true).frames(),0);
        assert_eq!(FixedPriority(false).frames(),0);
        assert_eq!(Instruction::parse("step_end"), Some(StepEnd));
        assert_eq!(Instruction::parse("acro_wheelie_face_down"), None, "unsupported family");
    }

    /// The arc families, the slide and the player's run: each frame count comes
    /// off the ROM's own tables (src/event_object_movement.c:9050-9101 for the
    /// arcs, `:5333-5337` and `:6385-6448` for the run and the slide).
    #[test]
    fn native_jump_landing_switches_parse_as_immediate_persistent_commands() {
        for (name, enabled) in [("enable_jump_landing_ground_effect", true),
                                ("disable_jump_landing_ground_effect", false)] {
            let action = Instruction::parse(name).unwrap();
            assert_eq!(action, Instruction::JumpLandingGroundEffect(enabled));
            assert_eq!(action.frames(), 0);
        }
    }

    #[test]
    fn jump_slide_and_run_parse_with_the_roms_timings() {
        use Instruction::*;
        assert_eq!(
            Instruction::parse("jump_2_down"),
            Some(Jump { dir: Dir::Down, distance: JumpDistance::Far, turn: None })
        );
        assert_eq!(
            Instruction::parse("jump_up"),
            Some(Jump { dir: Dir::Up, distance: JumpDistance::Normal, turn: None })
        );
        assert_eq!(
            Instruction::parse("jump_in_place_left"),
            Some(Jump { dir: Dir::Left, distance: JumpDistance::InPlace, turn: None })
        );
        assert_eq!(
            Instruction::parse("jump_in_place_down_up"),
            Some(Jump { dir: Dir::Down, distance: JumpDistance::InPlace, turn: Some(Dir::Up) }),
            "the paired in-place jump turns at the top of the arc"
        );
        // `distanceToTime` / `distanceToShift` / the displacement tables.
        assert_eq!(JumpDistance::Far.frames(), 32);
        assert_eq!(JumpDistance::Far.tiles(), 2, "one tile up, one on landing");
        assert_eq!(JumpDistance::Far.shift(), 1);
        assert_eq!(JumpDistance::Normal.frames(), 16);
        assert_eq!(JumpDistance::Normal.tiles(), 1);
        assert_eq!(JumpDistance::InPlace.frames(), 16);
        assert_eq!(JumpDistance::InPlace.tiles(), 0);
        // The arcs: `sJumpY_High` read every other frame, `sJumpY_Normal` every
        // frame, both ending on 0.
        assert_eq!(JumpDistance::Far.arc_y(0), -4);
        assert_eq!(JumpDistance::Far.arc_y(12), -12, "the top, i>>1 = 6");
        assert_eq!(JumpDistance::Far.arc_y(26), -4, "i>>1 = 13");
        assert_eq!(JumpDistance::Far.arc_y(32), 0, "landing");
        assert_eq!(JumpDistance::Normal.arc_y(0), -2);
        assert_eq!(JumpDistance::Normal.arc_y(6), -10);
        assert_eq!(JumpDistance::Normal.arc_y(15), 0);
        // The slide is the fastest move, the run `MOVE_SPEED_FAST_1`.
        assert_eq!(Instruction::parse("slide_right"), Some(Slide(Dir::Right)));
        assert_eq!(Instruction::parse("slide_right").unwrap().frames(), 2);
        assert_eq!(Instruction::parse("player_run_down"), Some(PlayerRun(Dir::Down)));
        assert_eq!(Instruction::parse("player_run_down_slow"), Some(PlayerRunSlow(Dir::Down)));
        assert_eq!(Instruction::parse("player_run_down").unwrap().frames(), 8);
        assert_eq!(Instruction::parse("disable_anim"), Some(Inanimate(true)));
        assert_eq!(Instruction::parse("restore_anim"), Some(Inanimate(false)));
        assert_eq!(Instruction::parse("disable_anim").unwrap().frames(), 0);
    }

    /// The extracted table carries the sequences the port's cutscenes use —
    /// and the map-file macros (PewterCity's `walk_to_gym`) came out inlined.
    #[test]
    fn the_extracted_table_has_the_cutscene_sequences() {
        let set = MovementSet::shared();
        assert_eq!(
            set.sequence("PewterCity", "Common_Movement_ExclamationMark"),
            Some(
                [Instruction::Emote(super::Emote::Exclamation), Instruction::StepEnd].as_slice()
            ),
            "the shared set is reachable from a map lookup"
        );
        assert_eq!(
            set.sequence("SaffronCity_PokemonTrainerFanClub", "SaffronCity_PokemonTrainerFanClub_Movement_FanApproachPlayer"),
            Some(
                [
                    Instruction::Delay(16),
                    Instruction::Delay(8),
                    Instruction::Walk { dir: Dir::Down, speed: Speed::Normal },
                    Instruction::Delay(16),
                    Instruction::Walk { dir: Dir::Down, speed: Speed::Normal },
                    Instruction::Delay(8),
                    Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                    Instruction::StepEnd,
                ]
                .as_slice()
            )
        );
        let lead = set
            .sequence("PewterCity", "PewterCity_Movement_GuideMoveToLeadEast")
            .expect("the gym guide's lead-in");
        assert_eq!(lead[0], Instruction::Walk { dir: Dir::Down, speed: Speed::Normal });
        assert_eq!(lead.last(), Some(&Instruction::StepEnd));
        // The inlined `walk_to_gym` macro: 63 instructions, ending in the
        // eight right steps before `step_end` (PewterCity/scripts.inc:58-116,
        // 171-174).
        let gym = set
            .sequence("PewterCity", "PewterCity_Movement_PlayerWalkToGymEast")
            .expect("the player's walk to the gym");
        assert_eq!(gym.len(), 63);
        assert_eq!(gym[0], Instruction::Walk { dir: Dir::Down, speed: Speed::Normal });
        assert_eq!(
            gym[gym.len() - 2],
            Instruction::Walk { dir: Dir::Right, speed: Speed::Normal }
        );
        assert_eq!(gym.last(), Some(&Instruction::StepEnd));
        // A label the extractor dropped (unsupported family) stays out.
        assert!(set.sequence("ViridianCity", "ViridianCity_Movement_WalkDown").is_some());
    }

    /// M562：新补的族在抽出来的表里——道馆门口的两格跳、DottedHole 小偷的
    /// 滑落（`disable_anim` 夹着九条 `slide_down`）、教招 NPC 的四种原地跳。
    #[test]
    fn the_table_carries_the_new_families() {
        use Instruction::*;
        let set = MovementSet::shared();
        let ledge = set
            .sequence("ViridianCity", "ViridianCity_Movement_JumpDownLedge")
            .expect("the gym-door hop");
        assert_eq!(
            ledge,
            [
                Instruction::Jump { dir: Dir::Down, distance: JumpDistance::Far, turn: None },
                Instruction::StepEnd
            ]
            .as_slice()
        );
        let fall = set
            .sequence(
                "SixIsland_DottedHole_SapphireRoom",
                "SixIsland_DottedHole_SapphireRoom_Movement_ThiefFallIn",
            )
            .expect("the thief's fall");
        let mut want = vec![
            Instruction::Face(Dir::Down),
            Instruction::Inanimate(true),
        ];
        want.extend(std::iter::repeat(Instruction::Slide(Dir::Down)).take(9));
        want.push(Instruction::Inanimate(false));
        want.push(Instruction::StepEnd);
        assert_eq!(fall, want.as_slice());
        // The tutors' own jump labels live in `data/scripts/move_tutors.inc`,
        // which the extractor now reads alongside `movement.inc`.
        for (label, dir) in [
            ("Movement_JumpInPlaceDown", Dir::Down),
            ("Movement_JumpInPlaceUp", Dir::Up),
            ("Movement_JumpInPlaceLeft", Dir::Left),
            ("Movement_JumpInPlaceRight", Dir::Right),
        ] {
            assert_eq!(
                set.sequence("TwoIsland_CapeBrink_House", label),
                Some(
                    [
                        Instruction::Jump { dir, distance: JumpDistance::InPlace, turn: None },
                        Instruction::StepEnd
                    ]
                    .as_slice()
                ),
                "{label}"
            );
        }
        // The field-move scripts' two obstacle falls (M808) are in the table
        // now too — `data/scripts/field_moves.inc` is one of the shared files
        // the extractor reads, and it keeps these once the registry knows the
        // action.
        assert_eq!(
            set.sequence("CeruleanCity", "Movement_CutTreeDown"),
            Some([ObstacleBreak { pic_frames: CUT_TREE_PIC_FRAMES }, Instruction::StepEnd].as_slice())
        );
        assert_eq!(
            set.sequence("CeruleanCity", "Movement_BreakRock"),
            Some([ObstacleBreak { pic_frames: ROCK_SMASH_PIC_FRAMES }, Instruction::StepEnd].as_slice())
        );
    }
}

/// `ANIM_REMOVE_OBSTACLE`'s own beat for a cut tree: `sAnim_TreeCut` is four
/// removal pictures, six frames each (src/data/object_events/object_event_anims.h:869-875).
pub const CUT_TREE_PIC_FRAMES: u32 = 6;
/// …and for a smashed rock: `sAnim_RockBreak`, four pictures, eight frames each
/// (…:861-867). The two obstacles share the action and differ here.
pub const ROCK_SMASH_PIC_FRAMES: u32 = 8;
/// The blink `MovementAction_CutTree_Step2` / `…RockSmashBreak_Step2` sets
/// before the obstacle goes (`SetMovementDelay(sprite, 32)`,
/// src/event_object_movement.c:7174).
pub const OBSTACLE_BLINK_FRAMES: u32 = 32;
