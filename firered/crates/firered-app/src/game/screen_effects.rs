/// Elevator floor-select menu: the lift pad in a multi-floor building opens
/// the floor list (decomp InitElevatorFloorSelectMenuPos / floor choices in
/// the map script). Picking a floor warps to that floor's lift pad.
/// `special ShakeScreen`'s camera task (`Task_ShakeScreen`,
/// src/field_specials.c:479-500): every `duration` frames the pan flips sign
/// and one of the `iterations` shakes is spent. `x`/`y` are the *first*
/// pan directions (`tXtrans`/`tYtrans`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenShake {
    pub x: i32,
    pub y: i32,
    pub iterations: u32,
    pub duration: u32,
    pub timer: u32,
    /// The pan the camera is under right now (`SetCameraPanning`).
    pub pan: (i32, i32),
}

impl ScreenShake {
    /// `ShakeScreen` (src/field_specials.c:461-477): VAR_0x8004 is the
    /// vertical pan, VAR_0x8005 the horizontal one, VAR_0x8006 the number of
    /// shakes and VAR_0x8007 how many frames each one lasts.
    pub(super) fn new(vy: i32, vx: i32, iterations: u32, duration: u32) -> Self {
        Self {
            x: vx,
            y: vy,
            iterations,
            duration,
            timer: 0,
            pan: (0, 0),
        }
    }

    /// One frame of `Task_ShakeScreen`: returns true while it runs.
    pub(super) fn tick(&mut self) -> bool {
        self.timer += 1;
        if self.duration == 0 || self.timer % self.duration != 0 {
            return self.iterations > 0;
        }
        self.timer = 0;
        self.iterations = self.iterations.saturating_sub(1);
        self.x = -self.x;
        self.y = -self.y;
        self.pan = (self.x, self.y);
        if self.iterations == 0 {
            self.pan = (0, 0);
            return false;
        }
        true
    }
}

/// `AnimateElevator`'s shake length (`sElevatorAnimationDuration`,
/// src/field_specials.c:810-820): the index is how many floors the car
/// travels, the value how many 3-frame steps the shake lasts
/// (`Task_ElevatorShake`'s `data[1] % 3`).
pub(super) const ELEVATOR_SHAKE_DURATION: [u32; 9] = [8, 16, 24, 32, 38, 46, 53, 56, 57];

/// `sEliteFourLightingTimers` (src/field_specials.c:2102-2113) and
/// `sChampionRoomLightingTimers` (:2115-2125): how many frames each lighting
/// step of the room's own palette cycle lasts. The two rooms' step counts
/// are `data[2]` in `DoPokemonLeagueLightingEffect` (11 and 8), the tables'
/// own lengths.
pub(super) const ELITE_FOUR_LIGHTING_TIMERS: [u8; 11] = [40, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12];

pub(super) const CHAMPION_ROOM_LIGHTING_TIMERS: [u8; 8] = [20, 8, 8, 8, 8, 8, 8, 8];

/// The Pokémon League rooms' lighting task (`DoPokemonLeagueLightingEffect`,
/// src/field_specials.c:2133-2158 with `Task_RunPokemonLeagueLightingEffect`,
/// :2160-2185 and `Task_CancelPokemonLeagueLightingEffect`, :2187-2203).
///
/// The ROM's task loads one of `sEliteFourLightingPalettes` /
/// `sChampionRoomLightingPalettes` into BG palette slot 7 every time a step's
/// timer runs out. This port draws no BG palette slots, so what it keeps is
/// the task's *state*: which room's table is in play, the step it is on and
/// the frames left on that step. `Cancelling` is
/// `Task_CancelPokemonLeagueLightingEffect`, the branch `FLAG_TEMP_3` takes —
/// it waits for the room's own `FLAG_TEMP_4` before it puts the final
/// palette back and ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeagueLighting {
    /// `data[0]` frames left, `data[1]` the step. `champion_room` picks the
    /// timer table the step indexes.
    Running { champion_room: bool, timer: u8, step: u8 },
    /// The cancel branch, parked until the room's `FLAG_TEMP_4` is set.
    Cancelling { champion_room: bool },
}

/// Which of the two lighting tables a room reads — `DoPokemonLeagueLightingEffect`
/// compares the save's location against `MAP_POKEMON_LEAGUE_CHAMPIONS_ROOM`
/// (src/field_specials.c:2138-2148, :2172-2178).
pub(super) fn league_room_is_champion_room(map: &str) -> bool {
    map == "PokemonLeague_ChampionsRoom"
}

/// `ELITE_FOUR_LIGHTING_TIMERS` or `CHAMPION_ROOM_LIGHTING_TIMERS` for a room.
pub(super) fn league_timers(champion_room: bool) -> &'static [u8] {
    if champion_room {
        &CHAMPION_ROOM_LIGHTING_TIMERS
    } else {
        &ELITE_FOUR_LIGHTING_TIMERS
    }
}
