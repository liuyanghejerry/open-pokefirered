use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ObstacleRemoval {
    /// Native sprite data[2]: 1 waits END, 2 blinks, 3 finishes next callback.
    pub(super) phase: u8,
    /// Native sprite data[3], decremented after visibility toggles.
    pub(super) delay: u8,
}

pub(super) type DeferredMapSpawn = (i32, i32, bool, (i32, i32));

#[cfg_attr(test, derive(Clone))]
pub(super) struct Npc {
    /// Authored sight scripts run once per continuous sight contact.
    pub(super) sight_contact: bool,
    /// Runtime identity survives camera connections (local IDs are per map).
    pub(super) object_map: String,
    /// A template waiting for addobject is not an active ObjectEvent.
    pub(super) active: bool,
    /// Native frozen bit and the paused sprite picture. New objects start unfrozen.
    pub(super) frozen_frame: Option<(usize, bool)>,
    pub(super) sprite_name: String,
    /// Saved live graphics ID; sprite_name describes the currently created sprite.
    pub(super) graphics_id: Option<u8>,
    pub(super) elevation: Option<firered_data::field_objects::FieldElevationSnapshot>,
    pub(super) px: f32,
    pub(super) py: f32,
    pub(super) facing: Direction,
    pub(super) facing_locked: bool,
    pub(super) inanimate: bool,
    pub(super) animation: firered_data::object_animation::ObjectAnimation,
    pub(super) animation_advanced: bool,
    pub(super) movement_animation_initialized: bool,
    pub(super) animation_pause_before_freeze: Option<bool>,
    pub(super) animation_error: Option<firered_data::object_animation::AnimationError>,
    /// The facing the map spawned it with (decomp `MOVEMENT_TYPE_FACE_*`), for
    /// `face_original_direction` / `Common_Movement_FaceOriginalDirection`.
    pub(super) home_facing: Direction,
    /// `set_invisible` / `set_visible` (a cutscene-only switch; whether the
    /// object is on the field at all is the map template's `flag` — M567).
    pub(super) hidden: bool,
    /// Visual-only native invisible state; invisible journals remain interactive.
    pub(super) sprite_invisible: bool,
    /// The object template's own `flag` (`FLAG_HIDE_*` / `FLAG_TEMP_1x`):
    /// `removeobject` and the HM field moves set it, which is what keeps the
    /// object gone (`RemoveObjectEventByLocalIdAndMap`,
    /// src/event_object_movement.c:1518-1526).
    pub(super) object_flag: Option<String>,
    /// Decomp dialogue for A-button interaction (first msgbox of its script).
    pub(super) text: Option<String>,
    /// Movement type (MOVEMENT_TYPE_*): wander/look/axis/fixed.
    pub(super) movement: NpcMovement,
    pub(super) movement_type: String,
    pub(super) trainer_idle: Option<firered_data::trainer_idle::Idle>,
    pub(super) trainer_face_pending: Option<Direction>,
    pub(super) trainer_ui_frozen: bool,
    pub(super) sprite_x2: i16,
    /// Home tile (where it was spawned) + wander range.
    pub(super) home: (i32, i32),
    pub(super) range: (i32, i32),
    /// WALK_SEQUENCE loop (empty unless Route).
    pub(super) route: Vec<Direction>,
    pub(super) route_idx: usize,
    /// Gym leader: A triggers a trainer battle instead of dialogue.
    pub(super) is_gym_leader: bool,
    /// Object script label (unique per object; identity key for pickups).
    pub(super) script: String,
    /// Trainer bound to this NPC (`trainerbattle_single` in its script).
    pub(super) trainer_id: Option<String>,
    /// Trainer Tower floor opponent (index into the floor set's
    /// trainers), set dynamically while a tower run is active.
    pub(super) tower_opponent: Option<usize>,
    /// `TRAINER_TYPE_NORMAL` = eye-contact (sight) battle.
    pub(super) trainer_type: String,
    /// Sight range in tiles (0 = never battles on sight).
    pub(super) sight: u8,
    /// Ground item given on A-press (`finditem ITEM_X`), if any.
    pub(super) item: Option<String>,
    /// POKéMON CENTER nurse: heals the party through the counter.
    pub(super) is_nurse: bool,
    /// Mart clerk: A opens the shop (when the map has a `mart` stock).
    pub(super) is_clerk: bool,
    /// This clerk's own shop list label (2F TMs etc.).
    pub(super) mart_label: Option<String>,
    pub(super) prize_counter: Option<String>,
    /// Game Corner coin exchange clerk (1000 -> 50 coins).
    pub(super) is_coin_clerk: bool,
    /// Route 5 Day-Care man.
    pub(super) is_daycare_man: bool,
    /// Cut tree: A cuts it down (if a party mon knows CUT).
    pub(super) is_cut_tree: bool,
    /// S.S. Anne captain: his original scene gives HM01, without teaching CUT.
    pub(super) is_captain: bool,
    /// Silph president: A gives the Master Ball once (story).
    pub(super) is_president: bool,
    /// Silph employee: A gives LAPRAS Lv25 once (story).
    pub(super) is_lapras_guy: bool,
    /// Non-zero while a step is in progress: the target tile.
    pub(super) walking_to: Option<(i32, i32)>,
    /// Native WalkSlower tDelay; captured at step start, paused by object freeze.
    pub(super) slow_walk_elapsed: Option<u32>,
    /// Wander Step6 returns FALSE at completion; next callback runs Step1/2.
    pub(super) wander_needs_dock: bool,
    /// Fresh sprite data[1] is zero. Only its first unfrozen normal
    /// movement callback may execute Step0/1/2 and initialize the delay.
    pub(super) first_dock_pending: bool,
    /// Frames until the next randomization / step.
    pub(super) cooldown: u32,
    /// Walk-rhythm leg parity (SetStepAnimHandleAlternation, same rule as the
    /// player): toggles per completed step so chained walks alternate legs.
    pub(super) walk_parity: bool,
    /// A refused walking-loop step is `GetWalkInPlaceNormalMovementAction`'s
    /// step on the spot (`InitMoveInPlace`, src/event_object_movement.c:
    /// 6133-6157): these are the frames the sprite steps in place for, with
    /// [`Npc::cooldown`] counting the beat down. False for every other dock —
    /// a wanderer's refusal is a fresh `gMovementDelaysMedium` draw
    /// (`MovementType_WanderAround_Step4`, :2741-2748).
    pub(super) walk_in_place: bool,
    /// A scripted `applymovement` step is in flight (`NpcTakeStep`): the
    /// object wears the step frames while its task walks it. Kept apart from
    /// [`Npc::walking_to`] so the wander AI does not drive the same tile.
    pub(super) script_step: bool,
    /// The decomp's `localId` (`LOCALID_DOTTED_HOLE_THIEF`) — a second handle
    /// for scenes that name an object no script label matches.
    pub(super) local_id: Option<String>,
    /// The object's own localId *number*: `mapjson` numbers every object of a
    /// map by its place in the list, one-based (`#define <LOCALID_…> i + 1`,
    /// tools/mapjson/mapjson.cpp:415-416), and the engine copies it onto the
    /// object event (`objectEvent->localId = template->localId`,
    /// src/event_object_movement.c:1362). `VAR_LAST_TALKED` carries this
    /// number, which is what keeps two objects with the *same* script label
    /// apart (Route 2's four `EventScript_CutTree` trees) — M809.
    pub(super) local_id_num: u16,
    /// How far up the screen a jump has the sprite (`sprite->y2`,
    /// `sJumpY_*`); 0 on the ground.
    pub(super) jump_z: i32,
    /// A `MOVEMENT_TYPE_WALK_*_AND_*` object's current leg (M820): it walks
    /// this way until something blocks it, then turns around, and turns back
    /// to the initial leg once it is home again
    /// (`MovementType_WalkBackAndForth_Step1/2`).
    pub(super) back_forth_leg: Option<Direction>,
    /// Frames into a bow (`nurse_joy_bow`, M707): `Some(t)` while the sprite
    /// plays `sAnim_NurseBow`'s three beats, then cleared.
    pub(super) bow: Option<u32>,
    /// The removal callback state is independent of animation FRAME durations.
    pub(super) obstacle: Option<ObstacleRemoval>,
}

/// The `RUNFOLLOW_*` masks (`enum SpinnerRunnerFollowPatterns`,
/// include/event_object_movement.h:26-38): each indexes `gGetVectorDirectionFuncs`
/// (data/object_events/movement_type_func_tables.h:185-197) and so limits the
/// direction `TryGetTrainerEncounterDirection` may answer with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RunFollow {
    Any,
    NorthSouth,
    EastWest,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
    NorthSouthWest,
    NorthSouthEast,
    NorthWestEast,
    SouthWestEast,
}

/// `gStandardDirections` (data/object_events/movement_type_func_tables.h:183):
/// the four facings LOOK_AROUND's Step4 and `MOVEMENT_TYPE_WANDER_AROUND`'s
/// Step4 draw from (`directions[Random() & 3]`, src/event_object_movement.c:
/// 3061 and :2740).
pub(super) const STANDARD_DIRECTIONS: [Direction; 4] =
    [Direction::Down, Direction::Up, Direction::Left, Direction::Right];
/// `gUpAndDownDirections` (:217): `MOVEMENT_TYPE_WANDER_UP_AND_DOWN`'s and
/// `FACE_DOWN_AND_UP`'s own pair (`directions[Random() & 1]`, :3113 / :3278).
pub(super) const UP_AND_DOWN_DIRECTIONS: [Direction; 2] = [Direction::Down, Direction::Up];
/// `gLeftAndRightDirections` (:229): `MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT`'s
/// and `FACE_LEFT_AND_RIGHT`'s own pair (:3182 / :3330).
pub(super) const LEFT_AND_RIGHT_DIRECTIONS: [Direction; 2] = [Direction::Left, Direction::Right];

/// One `MOVEMENT_TYPE_FACE_*_AND_*` type's own tables (src/event_object_movement.c:
/// 3232-3751): the object stands still, turns to a facing from the type's
/// table and docks for the type's delay table, all drawn with `Random()`
/// (`MovementType_FaceDownAndUp_Step2/Step4`, :3248-3267).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FaceSpec {
    /// One of the ROM's `g*Directions` tables (data/object_events/movement_type_func_tables.h:
    /// 183-333): Step4 draws `directions[Random() & 1]` for a pair and
    /// `directions[Random() & 3]` for a trio, so the trio tables' repeated
    /// facing carries twice the weight (`gDownUpAndLeftDirections` is
    /// `{N, S, W, S}` — south on two of four indices).
    pub(super) table: &'static [Direction],
    /// The mask Step4's `TryGetTrainerEncounterDirection` is asked for
    /// (`MovementType_FaceDownAndUp_Step4`'s `RUNFOLLOW_NORTH_SOUTH`, :3274).
    pub(super) mask: RunFollow,
    /// The eight diagonals and trios draw `gMovementDelaysShort`
    /// (`{32, 48, 64, 80}`, :681) at their Step2 — the two axis pairs, and
    /// LOOK_AROUND, draw `gMovementDelaysMedium` (`{32, 64, 96, 128}`, :679).
    pub(super) short_dock: bool,
}

/// `MOVEMENT_TYPE_FACE_DOWN_AND_UP` (`:3232-3282`).
pub(super) const FACE_DOWN_AND_UP: FaceSpec = FaceSpec {
    table: &UP_AND_DOWN_DIRECTIONS,
    mask: RunFollow::NorthSouth,
    short_dock: false,
};
/// `MOVEMENT_TYPE_FACE_LEFT_AND_RIGHT` (`:3284-3334`).
pub(super) const FACE_LEFT_AND_RIGHT: FaceSpec = FaceSpec {
    table: &LEFT_AND_RIGHT_DIRECTIONS,
    mask: RunFollow::EastWest,
    short_dock: false,
};
/// `MOVEMENT_TYPE_FACE_UP_AND_LEFT` (`:3336-3386`).
pub(super) const FACE_UP_AND_LEFT: FaceSpec = FaceSpec {
    table: &[Direction::Up, Direction::Left],
    mask: RunFollow::NorthWest,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_UP_AND_RIGHT` (`:3388-3438`).
pub(super) const FACE_UP_AND_RIGHT: FaceSpec = FaceSpec {
    table: &[Direction::Up, Direction::Right],
    mask: RunFollow::NorthEast,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_DOWN_AND_LEFT` (`:3440-3490`).
pub(super) const FACE_DOWN_AND_LEFT: FaceSpec = FaceSpec {
    table: &[Direction::Down, Direction::Left],
    mask: RunFollow::SouthWest,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_DOWN_AND_RIGHT` (`:3492-3542`).
pub(super) const FACE_DOWN_AND_RIGHT: FaceSpec = FaceSpec {
    table: &[Direction::Down, Direction::Right],
    mask: RunFollow::SouthEast,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_DOWN_UP_AND_LEFT` (`:3544-3594`).
pub(super) const FACE_DOWN_UP_AND_LEFT: FaceSpec = FaceSpec {
    table: &[Direction::Up, Direction::Down, Direction::Left, Direction::Down],
    mask: RunFollow::NorthSouthWest,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_DOWN_UP_AND_RIGHT` (`:3596-3646`).
pub(super) const FACE_DOWN_UP_AND_RIGHT: FaceSpec = FaceSpec {
    table: &[Direction::Down, Direction::Up, Direction::Right, Direction::Down],
    mask: RunFollow::NorthSouthEast,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_UP_LEFT_AND_RIGHT` (`:3648-3698`).
pub(super) const FACE_UP_LEFT_AND_RIGHT: FaceSpec = FaceSpec {
    table: &[Direction::Up, Direction::Left, Direction::Right, Direction::Up],
    mask: RunFollow::NorthWestEast,
    short_dock: true,
};
/// `MOVEMENT_TYPE_FACE_DOWN_LEFT_AND_RIGHT` (`:3700-3750`).
pub(super) const FACE_DOWN_LEFT_AND_RIGHT: FaceSpec = FaceSpec {
    table: &[Direction::Left, Direction::Right, Direction::Down, Direction::Down],
    mask: RunFollow::SouthWestEast,
    short_dock: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NpcMovement {
    Fixed,
    RaiseHand(firered_data::trainer_idle::Kind),
    /// Stand still and turn to a random facing on its own dock
    /// (`MovementType_LookAround`, src/event_object_movement.c:3017-3066): the
    /// object draws `gStandardDirections[Random() & 3]` for the pose and
    /// `gMovementDelaysMedium[Random() & 3]` frames for the dock after it —
    /// off shared `FireRedGame::rng`.
    LookAround,
    /// The wander trio (`MOVEMENT_TYPE_WANDER_AROUND`, `…_UP_AND_DOWN`,
    /// `…_LEFT_AND_RIGHT`, src/event_object_movement.c:2696-2768, :3068-3204):
    /// stand still, dock `gMovementDelaysMedium[Random() & 3]` frames (`:2716`,
    /// `:3090`, `:3159`), draw a direction from the type's own table (`:2740`,
    /// `:3113`, `:3182`), then walk it one tile at `MOVE_SPEED_NORMAL` — or, if
    /// `GetCollisionInDirection` refuses it (`:2741`), face it and Step1/2 of
    /// the next cycle draw a fresh dock. Both draws come off the objects' own
    /// shared `FireRedGame::rng`.
    WanderAround,
    /// `MOVEMENT_TYPE_WANDER_{UP_AND_DOWN,DOWN_AND_UP}` — the vertical pair.
    WanderVertical,
    /// `MOVEMENT_TYPE_WANDER_{LEFT_AND_RIGHT,RIGHT_AND_LEFT}` — the horizontal pair.
    WanderHorizontal,
    /// Stand still, turning to a facing drawn from the type's own table
    /// (`MOVEMENT_TYPE_FACE_*_AND_*`, src/event_object_movement.c:3232-3751):
    /// Step4's `directions[Random() & 1|3]`, or the encounter direction when a
    /// dashing player is in the box — both off the shared Random stream.
    FaceAnd(&'static FaceSpec),
    /// `MOVEMENT_TYPE_ROTATE_{COUNTERCLOCKWISE,CLOCKWISE}` (src/event_object_movement.c:
    /// 3752-3843): the object turns one facing around a *cycle* —
    /// `directions[objectEvent->facingDirection]` over
    /// `gCounterclockwiseDirections` / `gClockwiseDirections`
    /// (data/object_events/movement_type_func_tables.h:340-349) — and waits a
    /// flat 48 frames (`SetMovementDelay(sprite, 48)`, :3766/:3810, no draw).
    /// Step2's box test and Step3's `RUNFOLLOW_ANY` encounter direction
    /// (:3786/:3830) are the same as LOOK_AROUND's. The payload is `clockwise`.
    Rotate { clockwise: bool },
    /// Walk back and forth over the tiles around its home
    /// (`MovementType_WalkBackAndForth`, src/event_object_movement.c:3842-3900):
    /// the payload is the *initial* leg (`gInitialMovementTypeFacingDirections`
    /// — WALK_UP_AND_DOWN is north, WALK_DOWN_AND_UP south, …).
    BackAndForth(Direction),
    /// Walk a fixed loop (WALK_SEQUENCE_*): the dir list is stored on the
    /// Npc as `route`.
    Route,
}

/// The one axis a `WALK_SEQUENCE_*` type's own home shortcut compares
/// (`initialCoords.x == currentCoords.x` and the `.y` mirror,
/// src/event_object_movement.c:3949-4261).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
}

impl NpcMovement {
    /// `(movement, initial_facing)`: FACE_* types give the NPC a real facing
    /// (trainers watch their sight direction); everything else starts facing
    /// the player-ish default of Down.
    pub(super) fn parse(t: &str) -> (Self, Direction) {
        if let Some(kind) = firered_data::trainer_idle::Kind::from_movement_type(t) {
            return (Self::RaiseHand(kind), Direction::Down);
        }
        match t {
            "MOVEMENT_TYPE_LOOK_AROUND" => (NpcMovement::LookAround, Direction::Down),
            // The wander trio and its axis pairs: each type's own initial
            // facing is the ROM's (`gInitialMovementTypeFacingDirections`,
            // :362-366 — up-and-down starts north, left-and-right west, and
            // their `…_DOWN_AND_UP` / `…_RIGHT_AND_LEFT` mirrors the opposite).
            // `…_SLOWER` uses the same decision/delay cycle, but Step5Slower
            // starts WalkSlower's alternating move/pause action (31 callbacks).
            "MOVEMENT_TYPE_WANDER_AROUND" | "MOVEMENT_TYPE_WANDER_AROUND_SLOWER" => {
                (NpcMovement::WanderAround, Direction::Down)
            }
            "MOVEMENT_TYPE_WANDER_UP_AND_DOWN" => (NpcMovement::WanderVertical, Direction::Up),
            "MOVEMENT_TYPE_WANDER_DOWN_AND_UP" => (NpcMovement::WanderVertical, Direction::Down),
            "MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT" => {
                (NpcMovement::WanderHorizontal, Direction::Left)
            }
            "MOVEMENT_TYPE_WANDER_RIGHT_AND_LEFT" => {
                (NpcMovement::WanderHorizontal, Direction::Right)
            }
            "MOVEMENT_TYPE_FACE_UP" => (NpcMovement::Fixed, Direction::Up),
            "MOVEMENT_TYPE_FACE_LEFT" => (NpcMovement::Fixed, Direction::Left),
            "MOVEMENT_TYPE_FACE_RIGHT" => (NpcMovement::Fixed, Direction::Right),
            "MOVEMENT_TYPE_FACE_DOWN" => (NpcMovement::Fixed, Direction::Down),
            "MOVEMENT_TYPE_FACE_DOWN_AND_UP" | "MOVEMENT_TYPE_FACE_UP_AND_DOWN" => (
                NpcMovement::FaceAnd(&FACE_DOWN_AND_UP),
                Direction::Down,
            ),
            "MOVEMENT_TYPE_FACE_LEFT_AND_RIGHT" | "MOVEMENT_TYPE_FACE_RIGHT_AND_LEFT" => (
                NpcMovement::FaceAnd(&FACE_LEFT_AND_RIGHT),
                Direction::Left,
            ),
            // The diagonals and the trios: the tables' own initial facings
            // (`gInitialMovementTypeFacingDirections`, :359-400).
            "MOVEMENT_TYPE_FACE_UP_AND_LEFT" => (
                NpcMovement::FaceAnd(&FACE_UP_AND_LEFT),
                Direction::Up,
            ),
            "MOVEMENT_TYPE_FACE_UP_AND_RIGHT" => (
                NpcMovement::FaceAnd(&FACE_UP_AND_RIGHT),
                Direction::Up,
            ),
            "MOVEMENT_TYPE_FACE_DOWN_AND_LEFT" => (
                NpcMovement::FaceAnd(&FACE_DOWN_AND_LEFT),
                Direction::Down,
            ),
            "MOVEMENT_TYPE_FACE_DOWN_AND_RIGHT" => (
                NpcMovement::FaceAnd(&FACE_DOWN_AND_RIGHT),
                Direction::Down,
            ),
            "MOVEMENT_TYPE_FACE_DOWN_UP_AND_LEFT" => (
                NpcMovement::FaceAnd(&FACE_DOWN_UP_AND_LEFT),
                Direction::Down,
            ),
            "MOVEMENT_TYPE_FACE_DOWN_UP_AND_RIGHT" => (
                NpcMovement::FaceAnd(&FACE_DOWN_UP_AND_RIGHT),
                Direction::Down,
            ),
            "MOVEMENT_TYPE_FACE_UP_LEFT_AND_RIGHT" => (
                NpcMovement::FaceAnd(&FACE_UP_LEFT_AND_RIGHT),
                Direction::Up,
            ),
            "MOVEMENT_TYPE_FACE_DOWN_LEFT_AND_RIGHT" => (
                NpcMovement::FaceAnd(&FACE_DOWN_LEFT_AND_RIGHT),
                Direction::Down,
            ),
            "MOVEMENT_TYPE_ROTATE_COUNTERCLOCKWISE" => {
                (NpcMovement::Rotate { clockwise: false }, Direction::Down)
            }
            "MOVEMENT_TYPE_ROTATE_CLOCKWISE" => {
                (NpcMovement::Rotate { clockwise: true }, Direction::Down)
            }
            // The walk-back-and-forth family (`MovementType_WalkBackAndForth`):
            // the initial leg is the type's own facing.
            "MOVEMENT_TYPE_WALK_UP_AND_DOWN" => {
                (NpcMovement::BackAndForth(Direction::Up), Direction::Up)
            }
            "MOVEMENT_TYPE_WALK_DOWN_AND_UP" => {
                (NpcMovement::BackAndForth(Direction::Down), Direction::Down)
            }
            "MOVEMENT_TYPE_WALK_LEFT_AND_RIGHT" => {
                (NpcMovement::BackAndForth(Direction::Left), Direction::Left)
            }
            "MOVEMENT_TYPE_WALK_RIGHT_AND_LEFT" => {
                (NpcMovement::BackAndForth(Direction::Right), Direction::Right)
            }
            // The whole `WALK_SEQUENCE_*` block the ROM defines —
            // MOVEMENT_TYPE_WALK_SEQUENCE_* is 0x1D-0x34, these twenty-four and
            // no others (include/constants/event_object_movement.h:34-57), so
            // the port carries the ROM's own names and nothing else: five
            // truncated ones (`…_DOWN_RIGHT_UP`, `…_LEFT_UP_RIGHT`,
            // `…_RIGHT_DOWN_LEFT`, `…_DOWN_LEFT`, `…_LEFT_RIGHT`) that no data
            // or ROM type ever names are gone, and the four ROM types they had
            // displaced (`…_DOWN_UP_RIGHT_LEFT`, `…_LEFT_DOWN_UP_RIGHT`,
            // `…_LEFT_RIGHT_DOWN_UP`, `…_RIGHT_DOWN_UP_LEFT`) are here.
            "MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_LEFT_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_LEFT_DOWN_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_UP_RIGHT_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_UP_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_LEFT_RIGHT_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_RIGHT_DOWN_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_UP_LEFT_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_DOWN_UP_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_UP_DOWN_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_DOWN_RIGHT_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_LEFT_UP_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_RIGHT_LEFT_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_UP_DOWN_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_DOWN_LEFT_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_RIGHT_UP_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_LEFT_RIGHT_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_LEFT_DOWN_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_RIGHT_UP_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_UP_LEFT_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_DOWN_LEFT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_LEFT_UP_RIGHT"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_UP_RIGHT_DOWN"
            | "MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_DOWN_LEFT_UP" => {
                // Every `WALK_SEQUENCE_*` type starts on its route's own first
                // leg (`gInitialMovementTypeFacingDirections`, :389-407: the
                // north-first routes are `DIR_NORTH`, the east-first ones
                // `DIR_EAST`, …).
                (NpcMovement::Route, Self::route_from(t).first().copied().unwrap_or(Direction::Down))
            }
            _ => (NpcMovement::Fixed, Direction::Down),
        }
    }

    /// The `RUNFOLLOW_*` mask this type's sight branch asks for — `None` for
    /// the types the ROM never feeds to `TryGetTrainerEncounterDirection`
    /// (`MovementType_WanderAround_Step3`, src/event_object_movement.c:
    /// 2721-2729, waits on its delay alone and has no box test).
    pub(super) fn encounter_mask(self) -> Option<RunFollow> {
        match self {
            NpcMovement::LookAround => Some(RunFollow::Any),
            NpcMovement::FaceAnd(spec) => Some(spec.mask),
            NpcMovement::Rotate { .. } => Some(RunFollow::Any),
            _ => None,
        }
    }

    /// The types whose cooldown is a `SetMovementDelay` dock the ROM counts
    /// down with `WaitForMovementDelay` (src/event_object_movement.c:9154-9167)
    /// — LOOK_AROUND, the `FACE_*_AND_*` family, the `Rotate*` pair and the
    /// wander trio. The back-and-forth and walk-sequence loops
    /// (`MovementType_WalkBackAndForth` / `WalkSequence`, :3842-3950) have no
    /// dock at all: they walk from step to step, so the port's own pause there
    /// is a different shape and keeps its own arithmetic.
    pub(super) fn rom_movement_delay(self) -> bool {
        matches!(
            self,
            NpcMovement::LookAround
                | NpcMovement::FaceAnd(_)
                | NpcMovement::Rotate { .. }
                | NpcMovement::WanderAround
                | NpcMovement::WanderVertical
                | NpcMovement::WanderHorizontal
        )
    }

    /// The Rotate* cycle's next facing (`gCounterclockwiseDirections` /
    /// `gClockwiseDirections`, data/object_events/movement_type_func_tables.h:
    /// 340-349, indexed by the current facing): south → east → north → west →
    /// south, and its mirror.
    pub(super) fn rotated(facing: Direction, clockwise: bool) -> Direction {
        match (clockwise, facing) {
            (false, Direction::Down) => Direction::Right,
            (false, Direction::Right) => Direction::Up,
            (false, Direction::Up) => Direction::Left,
            (false, Direction::Left) => Direction::Down,
            (true, Direction::Down) => Direction::Left,
            (true, Direction::Left) => Direction::Up,
            (true, Direction::Up) => Direction::Right,
            (true, Direction::Right) => Direction::Down,
        }
    }

    /// Direction list from a MOVEMENT_TYPE_WALK_SEQUENCE_* name.
    pub(super) fn route_from(t: &str) -> Vec<Direction> {
        if let Some(suffix) = t.strip_prefix("MOVEMENT_TYPE_WALK_SEQUENCE_") {
            suffix
                .split('_')
                .map(|d| match d {
                    "DOWN" => Direction::Down,
                    "UP" => Direction::Up,
                    "LEFT" => Direction::Left,
                    "RIGHT" => Direction::Right,
                    _ => Direction::Down,
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    /// The home shortcut a `WALK_SEQUENCE_*` type's own `_Step1` applies before
    /// `MoveNextDirectionInSequence` reads its route (src/event_object_movement.c:
    /// 3949-4261, one wrapper per type): the first leg that doubles back on an
    /// earlier leg — the opposite direction, hence a leg on that earlier leg's
    /// axis — is skipped while the object still stands home on *its* axis. The
    /// 24 wrappers split 8/16 over the two shapes: `index == 1` for an
    /// `{a, back-of-a, …}` route and `index == 2` for the `{a, b, back-of-a, …}`
    /// family, and both are this one derivation — e.g.
    /// `MovementType_WalkSequenceLeftDownRightUp_Step1`'s
    /// `index == 2 && initialCoords.x == currentCoords.x → 3` (:4187-4190) for
    /// the route `{west, south, east, north}` (:506). `None` for a route no leg
    /// turns back on — no ROM type carries one, but the port's parser derives
    /// its route from the type's name, so a bogus name has to answer something.
    pub(super) fn route_shortcut(route: &[Direction]) -> Option<(usize, Axis)> {
        let axis = |d| match d {
            Direction::Left | Direction::Right => Axis::X,
            Direction::Up | Direction::Down => Axis::Y,
        };
        // Only the first two legs can turn back: the ROM's own wrappers never
        // name a later index.
        for k in 1..route.len().min(3) {
            if route[..k].contains(&opposite(route[k])) {
                return Some((k, axis(route[k])));
            }
        }
        None
    }
}

impl Npc {
    pub(super) fn tile(&self) -> (i32, i32) {
        ((self.px / MT as f32) as i32, (self.py / MT as f32) as i32)
    }

    pub(super) fn set_facing(&mut self, d: Direction) {
        if !self.facing_locked { self.facing = d; }
    }

    pub(super) fn animation_direction(&self) -> u8 {
        match self.facing { Direction::Down => 0, Direction::Up => 1,
            Direction::Left => 2, Direction::Right => 3 }
    }

    pub(super) fn reset_animation(&mut self) {
        self.animation = firered_data::object_animation::ObjectAnimation::default();
        if !self.inanimate { self.animation.start(self.animation_direction()); }
        self.animation_advanced = false;
        self.movement_animation_initialized = false;
        self.animation_pause_before_freeze = None;
        self.animation_error = None;
    }

    pub(super) fn select_step_animation(&mut self, base: u8, alternate: bool, vars: &firered_data::vars::VarStore) {
        let Some(id) = self.graphics_id else { return; };
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        let table = tables.table_for_graphics(id, vars);
        self.animation_error = self.animation.set_step(tables, table,
            base + self.animation_direction(), self.inanimate, alternate, false).err();
    }

    pub(super) fn face_animation(&mut self, vars: &firered_data::vars::VarStore) {
        self.movement_animation_initialized = true;
        self.select_step_animation(4, false, vars);
        self.animation.paused = true;
    }

    pub(super) fn walk_animation(&mut self, speed: firered_data::movement::Speed, vars: &firered_data::vars::VarStore) {
        use firered_data::movement::Speed;
        let base = match speed { Speed::Fast | Speed::Fast2 => 8,
            Speed::Faster => 12, Speed::Fastest => 16, _ => 4 };
        self.movement_animation_initialized = true;
        self.select_step_animation(base, true, vars);
        self.animation.paused = false;
    }

    pub(super) fn advance_animation(&mut self, vars: &firered_data::vars::VarStore) {
        if !self.movement_animation_initialized && self.frozen_frame.is_none()
            && matches!(self.movement, NpcMovement::Fixed | NpcMovement::LookAround
                | NpcMovement::WanderAround | NpcMovement::WanderVertical | NpcMovement::WanderHorizontal
                | NpcMovement::FaceAnd(_) | NpcMovement::Rotate { .. }) {
            self.face_animation(vars);
        }
        let Some(id) = self.graphics_id else { return; };
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        let result = tables.program(tables.table_for_graphics(id, vars), self.animation.number)
            .and_then(|program| self.animation.advance(program, false));
        if let Err(error) = result { self.animation_error = Some(error); }
        self.animation_advanced = true;
    }

    pub(super) fn update_ground_elevation(&mut self, map: &GameMap, events: &MapEvents, registry: &MapRegistry,
        current: (i32, i32), from: Option<(i32, i32)>) {
        let Some(state) = &mut self.elevation else { return; };
        if let Some(previous) = from { state.previous_coords = previous; }
        let previous = state.previous_coords;
        state.update(virtual_grid_elevation(map, events, registry, current.0, current.1),
            virtual_grid_elevation(map, events, registry, previous.0, previous.1));
    }
}
