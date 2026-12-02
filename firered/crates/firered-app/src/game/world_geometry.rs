use super::*;

pub(super) const SCREEN_W: i32 = GBA_SCREEN_WIDTH as i32;

pub(super) const SCREEN_H: i32 = GBA_SCREEN_HEIGHT as i32;

pub(super) const MT: i32 = METATILE as i32;

pub(super) const TILE_I: i32 = 8;

/// The border the field's view coordinates add around a map
/// (`include/fieldmap.h:21`, `MAP_OFFSET_W = MAP_OFFSET * 2 + 1`): the south
/// edge obstacle rule compares templates in map-local coordinates against it.
pub(super) const MAP_OFFSET: i32 = 7;

pub(super) const HALF_W: f32 = GBA_SCREEN_WIDTH as f32 / 2.0;

pub(super) const HALF_H: f32 = GBA_SCREEN_HEIGHT as f32 / 2.0;

pub(super) const MB_EAST_ARROW_WARP: u16 = 0x62;

pub(super) const MB_WEST_ARROW_WARP: u16 = 0x63;

pub(super) const MB_NORTH_ARROW_WARP: u16 = 0x64;

pub(super) const MB_SOUTH_ARROW_WARP: u16 = 0x65;

pub(super) const MB_WARP_DOOR: u16 = 0x69;

/// Shop counter: impassable, but A talks across it
/// (constants/metatile_behaviors.h:91; the counter rule lives in
/// `GetInteractedObjectEventScript`, src/field_control_avatar.c:432-444).
pub(super) const MB_COUNTER: u16 = 0x80;

/// The storage terminal (`MB_PC`, constants/metatile_behaviors.h:94): A facing
/// one hands back `EventScript_PC` — the "which PC" menu over the storage
/// screens (`MetatileBehavior_IsPC`, src/metatile_behavior.c:408-412).  The
/// metatiles that carry it are listed in the trigger below.
pub(super) const MB_PC: u16 = 0x83;

/// Wall Town Map (`MB_REGION_MAP`, constants/metatile_behaviors.h:96 ->
/// `EventScript_WallTownMap`, data/event_scripts.s:1095-1103).
pub(super) const MB_REGION_MAP: u16 = 0x85;

/// Cable Club 2F Wireless Monitor (`MB_CABLE_CLUB_WIRELESS_MONITOR`,
/// constants/metatile_behaviors.h:104, Center 2F `(8, 3)`).
pub(super) const MB_CABLE_CLUB_WIRELESS_MONITOR: u16 = 0x8D;

/// Cable Club 2F Link Battle Records monitor (`MB_BATTLE_RECORDS`,
/// constants/metatile_behaviors.h:105, Center 2F `(12, 3)`).
pub(super) const MB_BATTLE_RECORDS: u16 = 0x8E;

pub(super) const MB_DEEP_WATER: u16 = 0x12;

pub(super) const MB_CAVE_DOOR: u16 = 0x60;

pub(super) const MB_ICE: u16 = 0x23;

pub(super) const MB_THIN_ICE: u16 = 0x26;

pub(super) const MB_CRACKED_ICE: u16 = 0x27;

pub(super) const ICEFALL_ICE_COORDS: [(i32, i32); 9] = [
    (8, 3), (10, 5), (15, 5), (8, 9), (9, 9), (16, 9), (8, 10), (9, 10), (8, 14),
];

/// Floor button a Strength boulder presses (Victory Road switches).
pub(super) const MB_STRENGTH_BUTTON: u16 = 0x20;

/// The tile that forbids the B-dash wherever the map allows running otherwise
/// (`MB_RUNNING_DISALLOWED`, include/constants/metatile_behaviors.h:10).
pub(super) const MB_RUNNING_DISALLOWED: u16 = 0x0A;

/// How long the player's own walk-in-place runs while a boulder is pushed
/// (`GetWalkInPlaceNormalMovementAction`, src/field_player_avatar.c:1434 —
/// the same sixteen frames a `walk_in_place_*_normal` step takes).
pub(super) const PLAYER_WALK_IN_PLACE_FRAMES: u32 = 16;

/// The water currents (`constants/metatile_behaviors.h:62-65`) and the
/// waterfall's own row of the forced-movement table: each sweeps the surfer
/// one tile per step in its own direction (`ForcedMovement_Pushed{South,
/// North,West,East}ByCurrent`, src/field_player_avatar.c:384-401 — the
/// waterfall's row is the south one, :246). Only Seafoam's two lower floors
/// carry them (B4F: east + north, B3F: east + south).
pub(super) const MB_EASTWARD_CURRENT: u16 = 0x50;

pub(super) const MB_NORTHWARD_CURRENT: u16 = 0x52;

pub(super) const MB_SOUTHWARD_CURRENT: u16 = 0x53;

/// The four spin arrows (constants/metatile_behaviors.h:64-68). Stepping on
/// one forces a step in its direction and keeps forcing it while the player
/// lands on more spin tiles; `MB_STOP_SPINNING` (0x58) ends the chain
/// (`TryUpdatePlayerSpinDirection`, src/field_player_avatar.c:198-217).
pub(super) const MB_SPIN_RIGHT: u16 = 0x54;

pub(super) const MB_SPIN_LEFT: u16 = 0x55;

pub(super) const MB_SPIN_UP: u16 = 0x56;

pub(super) const MB_SPIN_DOWN: u16 = 0x57;

pub(super) const MB_STOP_SPINNING: u16 = 0x58;

/// Cycling Road's downhill tiles (`MB_CYCLING_ROAD_PULL_DOWN` /
/// `_GRASS`, constants/metatile_behaviors.h:129-130): the bike rolls south on
/// its own (Route 17 is 2041 + 66 of them).
pub(super) const MB_UP_ESCALATOR: u16 = 0x6A;

pub(super) const MB_DOWN_ESCALATOR: u16 = 0x6B;

/// The four directional stair warps (0x6C-0x6F): a left/right staircase fires
/// only for the matching sideways direction (see `try_interactive_warp`).
pub(super) const MB_UP_RIGHT_STAIR_WARP: u16 = 0x6C;

pub(super) const MB_UP_LEFT_STAIR_WARP: u16 = 0x6D;

pub(super) const MB_DOWN_RIGHT_STAIR_WARP: u16 = 0x6E;

pub(super) const MB_DOWN_LEFT_STAIR_WARP: u16 = 0x6F;

pub(super) const MB_CYCLING_ROAD_PULL_DOWN: u16 = 0xD0;

pub(super) const MB_CYCLING_ROAD_PULL_DOWN_GRASS: u16 = 0xD1;

/// `MetatileBehavior_IsSpinTile` (src/metatile_behavior.c:795-805).
pub(super) fn spin_direction(behavior: u16) -> Option<Direction> {
    match behavior {
        MB_SPIN_RIGHT => Some(Direction::Right),
        MB_SPIN_LEFT => Some(Direction::Left),
        MB_SPIN_UP => Some(Direction::Up),
        MB_SPIN_DOWN => Some(Direction::Down),
        _ => None,
    }
}

/// The direction a current (or the waterfall) sweeps the surfer. All four
/// rows are `PlayerRideWaterCurrent` (FAST_2); `MB_WESTWARD_CURRENT` (0x51)
/// is left out because no layout this game ships uses it — it only appears in
/// the `RS_*` Safari Zone layouts the port has no maps for.
pub(super) fn current_direction(behavior: u16) -> Option<Direction> {
    match behavior {
        MB_EASTWARD_CURRENT => Some(Direction::Right),
        MB_NORTHWARD_CURRENT => Some(Direction::Up),
        MB_SOUTHWARD_CURRENT => Some(Direction::Down),
        MB_WATERFALL => Some(Direction::Down),
        _ => None,
    }
}

/// Hole in a cave floor: a pushed boulder drops through to the floor below
/// (HandleBoulderFallThroughHole) and is removed from this floor.
pub(super) const MB_FALL_WARP: u16 = 0x66;

/// Waterfall wall (MetatileBehavior_IsWaterfall): facing one with a mon
/// knowing WATERFALL climbs it (EventScript_Waterfall, FLDEFF_USE_WATERFALL).
pub(super) const MB_WATERFALL: u16 = 0x13;

/// One-way metatiles (constants/metatile_behaviors.h 0x30..=0x37): each
/// forbids crossing one edge of its tile (MetatileBehavior_Is*Blocked).
pub(super) const MB_IMPASSABLE_EAST: u16 = 0x30;

pub(super) const MB_IMPASSABLE_WEST: u16 = 0x31;

pub(super) const MB_IMPASSABLE_NORTH: u16 = 0x32;

pub(super) const MB_IMPASSABLE_SOUTH: u16 = 0x33;

pub(super) const MB_IMPASSABLE_NORTHEAST: u16 = 0x34;

pub(super) const MB_IMPASSABLE_NORTHWEST: u16 = 0x35;

pub(super) const MB_IMPASSABLE_SOUTHEAST: u16 = 0x36;

pub(super) const MB_IMPASSABLE_SOUTHWEST: u16 = 0x37;

/// Ledge metatiles (constants/metatile_behaviors.h:47-50): a tile that may be
/// jumped *off* in that compass direction — `MetatileBehavior_IsJumpEast` and
/// its three siblings are plain equality tests
/// (src/metatile_behavior.c:32-62), and `GetLedgeJumpDirection`
/// (src/event_object_movement.c:8303-8327) reads the behavior of the tile the
/// player is stepping *into*.
pub(super) const MB_JUMP_EAST: u16 = 0x38;

pub(super) const MB_JUMP_WEST: u16 = 0x39;

pub(super) const MB_JUMP_NORTH: u16 = 0x3A;

pub(super) const MB_JUMP_SOUTH: u16 = 0x3B;

/// Which way a ledge tile lets the player jump: the function table in
/// `GetLedgeJumpDirection` (src/event_object_movement.c:8305-8310) pairs each
/// `MB_JUMP_*` with its own direction — `DIR_SOUTH`/`DIR_NORTH`/`DIR_WEST`/
/// `DIR_EAST` in that order, returned as the value the direction index holds
/// (`index + 1`, same order).
pub(super) fn ledge_jump_direction(behavior: u16) -> Option<Direction> {
    match behavior {
        MB_JUMP_SOUTH => Some(Direction::Down),
        MB_JUMP_NORTH => Some(Direction::Up),
        MB_JUMP_WEST => Some(Direction::Left),
        MB_JUMP_EAST => Some(Direction::Right),
        _ => None,
    }
}

/// `MetatileBehavior_IsEastBlocked` (metatile_behavior.c:544) and the three
/// siblings: the tile refuses to be crossed along that compass edge.
pub(super) fn blocks_east(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_EAST | MB_IMPASSABLE_NORTHEAST | MB_IMPASSABLE_SOUTHEAST)
}

pub(super) fn blocks_west(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_WEST | MB_IMPASSABLE_NORTHWEST | MB_IMPASSABLE_SOUTHWEST)
}

pub(super) fn blocks_north(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_NORTH | MB_IMPASSABLE_NORTHEAST | MB_IMPASSABLE_NORTHWEST)
}

pub(super) fn blocks_south(b: u16) -> bool {
    matches!(b, MB_IMPASSABLE_SOUTH | MB_IMPASSABLE_SOUTHEAST | MB_IMPASSABLE_SOUTHWEST)
}

/// Surfable water (the MB water family): the elevation step between water (1)
/// and dry land (3) is crossed by the SURF field effect, not by walking.
pub(super) fn is_water_behavior(b: u16) -> bool {
    matches!(b, 0x10 | 0x11 | 0x12 | 0x13 | 0x15 | 0x17 | 0x1A | 0x1B)
}

/// Warps that trigger by *standing on* the tile (the decomp's
/// `IsWarpMetatileBehavior` set minus door/arrow, plus stair warps): stairs,
/// ladders, escalators, warp pads. Directional stairs are excluded:
/// TryArrowWarp polls the current tile with held input and matching facing.
pub(super) fn is_standing_warp(behavior: u16) -> bool {
    matches!(behavior, 0x60..=0x6B if behavior != MB_WARP_DOOR)
        || matches!(behavior, 0x70..=0x72)
}

/// One on-foot wall-bump cycle, and the cue that comes with it: the player
/// keeps the direction held into the obstacle and `PlayerNotOnBikeMoving`
/// re-issues `PlayerNotOnBikeCollide` (src/field_player_avatar.c:483-510) once
/// per action. On foot that action is the *slow* walk-in-place —
/// `PlayerNotOnBikeCollide` (:884-888) plays
/// `GetWalkInPlaceSlowMovementAction`, whose Step0 is
/// `InitMoveInPlace(..., 32)` (:6161-6165) and whose Step1 bumps
/// `animDelayCounter` on odd frames (:6153-6159), halving the anim's speed so
/// its eight-frame commands take sixteen: [step 16][still 16] over 32 frames.
pub(super) const BUMP_FRAMES: u32 = 32;

/// The bike's own collide action is the *normal* walk-in-place —
/// `PlayerOnBikeCollide` (:878-882) → `GetWalkInPlaceNormalMovementAction`,
/// `InitMoveInPlace(..., 16)` (:6185-6190) — i.e. [step 8][still 8] over 16.
pub(super) const BIKE_BUMP_FRAMES: u32 = 16;

/// The frames a pad direction the player does *not* face costs from standing:
/// `CheckMovementInputNotOnBike`'s first arm (src/field_player_avatar.c:456-473)
/// is `TURN_DIRECTION` — `PlayerNotOnBikeTurningInPlace` (:480-483) →
/// `PlayerTurnInPlace` (:900-903) =
/// `PlayerSetAnimId(GetWalkInPlaceFastMovementAction(dir), 1)` — and the *fast*
/// walk-in-place is `InitMoveInPlace(..., 8)`
/// (src/event_object_movement.c:6209-6231) on `sAnim_GoFast*` =
/// `FRAME(step, 4), FRAME(still, 4)` (:209-215): eight frames of [step ×4]
/// [still ×4], the facing taken on the first, no pixel crossed. The move
/// resumes on the frame after, when the pad is read afresh.
pub(super) const TURN_BEAT_FRAMES: u32 = 8;

/// The direction an arrow-warp mat fires for, if `behavior` is one.
pub(super) fn arrow_warp_direction(behavior: u16) -> Option<Direction> {
    match behavior {
        MB_NORTH_ARROW_WARP => Some(Direction::Up),
        MB_SOUTH_ARROW_WARP => Some(Direction::Down),
        MB_WEST_ARROW_WARP => Some(Direction::Left),
        MB_EAST_ARROW_WARP => Some(Direction::Right),
        _ => None,
    }
}

pub(super) fn opposite(d: Direction) -> Direction {
    match d {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    }
}

/// Per-frame slide deltas for directional stair behaviors (decomp
/// GetStairsMovementDirection speeds divided by 32).
pub(super) fn native_stair_velocity(behavior:u16)->Option<(i16,i16)> {
    match behavior {
        MB_UP_RIGHT_STAIR_WARP=>Some((16,-10)),
        MB_UP_LEFT_STAIR_WARP=>Some((-17,-10)),
        MB_DOWN_RIGHT_STAIR_WARP=>Some((17,3)),
        MB_DOWN_LEFT_STAIR_WARP=>Some((-17,3)),_=>None,
    }
}

pub(super) fn stair_slide(behavior:u16)->Option<(f32,f32)> {
    native_stair_velocity(behavior).map(|(x,y)|(x as f32/32.0,y as f32/32.0))
}
