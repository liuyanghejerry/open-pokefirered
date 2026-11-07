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
