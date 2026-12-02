//! The Saffron Pokémon Trainer Fan Club's bookkeeping — FRLG's own version of
//! the RSE fan club, kept in the save the same way `src/trainer_fan_club.c`
//! does it: one packed 16-bit var plus a "last lost a fan at" hour.
//!
//! ```text
//! VAR_FANCLUB_FAN_COUNTER (trainer_fan_club.c:9-16)
//!   bit  0..6  timer          — creeps up by sCounterIncrements, 20 = a fan
//!   bit  7      gotInitialFans — the Hall-of-Fame scene has run
//!   bit  8..15  fan flags      — one per member (FANCLUB_MEMBER1 = bit 8)
//! VAR_FANCLUB_LOSE_FAN_TIMER  — the play hour the last fan was lost at
//! ```
//!
//! Fans are gained at the Hall of Fame (`Script_UpdateTrainerFanClubGameClear`
//! gives members 1-3), by the counter (`Script_TryGainNewFanFromCounter`, only
//! while the player has fewer than 3) and in link battles
//! (`Special_UpdateTrainerFansAfterLinkBattle`); they are lost after 12 play
//! hours each while the player has 5 or more, and in lost link battles. This
//! port has no link play, so only the single-player paths are wired.

use crate::encounters::EncounterRng;

/// `NUM_TRAINER_FAN_CLUB_MEMBERS` (include/constants/trainer_fan_club.h:13).
pub const NUM_MEMBERS: usize = 8;

/// `VAR_FANCLUB_FAN_COUNTER` (include/constants/vars.h).
pub const FAN_COUNTER_VAR: &str = "VAR_FANCLUB_FAN_COUNTER";
/// `VAR_FANCLUB_LOSE_FAN_TIMER`.
pub const LOSE_FAN_TIMER_VAR: &str = "VAR_FANCLUB_LOSE_FAN_TIMER";

/// `sCounterIncrements` (trainer_fan_club.c:74) — indexed by
/// `gSpecialVar_0x8004`.
pub const COUNTER_INCREMENTS: [u8; 4] = [2, 1, 2, 1];

/// `GET_TRAINER_FAN_CLUB_FLAG` (trainer_fan_club.c:18).
pub fn is_fan(counter: u16, member: usize) -> bool {
    counter >> (8 + member) & 1 != 0
}

/// `SET_TRAINER_FAN_CLUB_FLAG`.
pub fn set_fan(counter: &mut u16, member: usize) {
    *counter |= 1 << (8 + member);
}

/// `FLIP_TRAINER_FAN_CLUB_FLAG`.
pub fn flip_fan(counter: &mut u16, member: usize) {
    *counter ^= 1 << (8 + member);
}

/// `GetNumFansOfPlayerInTrainerFanClub` (trainer_fan_club.c:175-187).
pub fn num_fans(counter: u16) -> u8 {
    (0..NUM_MEMBERS).filter(|m| is_fan(counter, *m)).count() as u8
}

/// The counter timer (bits 0-6).
pub fn timer(counter: u16) -> u8 {
    (counter & 0x7F) as u8
}

fn set_timer(counter: &mut u16, value: u8) {
    *counter = (*counter & !0x7F) | (value as u16 & 0x7F);
}

/// `DidPlayerGetFirstFans` (bit 7).
pub fn got_initial_fans(counter: u16) -> bool {
    counter & 0x80 != 0
}

/// `SetPlayerGotFirstFans` (trainer_fan_club.c:339-342).
pub fn set_got_initial_fans(counter: &mut u16) {
    *counter |= 0x80;
}

/// `SetInitialFansOfPlayer` (trainer_fan_club.c:233-238): members 1-3.
pub fn set_initial_fans(counter: &mut u16) {
    for member in 0..3 {
        set_fan(counter, member);
    }
}

/// The order `PlayerGainRandomTrainerFan` walks (trainer_fan_club.c:100-109).
const GAIN_ORDER: [usize; NUM_MEMBERS] = [1, 3, 5, 0, 7, 6, 4, 2];
/// The order `PlayerLoseRandomTrainerFan` walks (trainer_fan_club.c:133-143).
const LOSE_ORDER: [usize; NUM_MEMBERS] = [5, 6, 3, 7, 4, 1, 0, 2];

/// `PlayerGainRandomTrainerFan` (trainer_fan_club.c:98-129): the first member
/// in GAIN_ORDER without a flag, taking the first one the coin flip lands on
/// (`Random() % 2`) and always the last candidate otherwise.
pub fn gain_random_fan(counter: &mut u16, rng: &mut EncounterRng) -> usize {
    let mut idx = GAIN_ORDER[0];
    for member in GAIN_ORDER {
        if !is_fan(*counter, member) {
            idx = member;
            if rng.next(2) == 1 {
                set_fan(counter, member);
                return member;
            }
        }
    }
    set_fan(counter, idx);
    idx
}

/// `PlayerLoseRandomTrainerFan` (trainer_fan_club.c:131-168): the last fan is
/// never lost.
pub fn lose_random_fan(counter: &mut u16, rng: &mut EncounterRng) -> Option<usize> {
    if num_fans(*counter) == 1 {
        return None;
    }
    let mut idx = LOSE_ORDER[0];
    for member in LOSE_ORDER {
        if is_fan(*counter, member) {
            idx = member;
            if rng.next(2) == 1 {
                flip_fan(counter, member);
                return Some(member);
            }
        }
    }
    if is_fan(*counter, idx) {
        flip_fan(counter, idx);
        return Some(idx);
    }
    None
}

/// `TryGainNewFanFromCounter` (trainer_fan_club.c:76-95): the counter only
/// fills up once the first-fans scene has run (`VAR_MAP_SCENE_… == 2`), and it
/// only ever hands out fans while the player has fewer than three.
pub fn try_gain_from_counter(
    counter: &mut u16,
    increment_index: usize,
    scene: u16,
    rng: &mut EncounterRng,
) -> u8 {
    if scene != 2 {
        return timer(*counter);
    }
    let increment = COUNTER_INCREMENTS[increment_index % COUNTER_INCREMENTS.len()];
    if timer(*counter) + increment >= 20 {
        if num_fans(*counter) < 3 {
            gain_random_fan(counter, rng);
            set_timer(counter, 0);
        } else {
            set_timer(counter, 20);
        }
    } else {
        set_timer(counter, timer(*counter) + increment);
    }
    timer(*counter)
}

/// `TryLoseFansFromPlayTime` (trainer_fan_club.c:194-221): with 5 or more
/// fans, every whole 12 play hours since the recorded hour costs one fan.
/// Returns the updated `(counter, lose timer)`.
pub fn try_lose_from_play_time(
    counter: &mut u16,
    play_hours: u16,
    lose_timer: u16,
    rng: &mut EncounterRng,
) -> u16 {
    if play_hours >= 999 {
        return lose_timer;
    }
    let mut timer = lose_timer;
    let mut steps = 0;
    loop {
        if num_fans(*counter) < 5 {
            timer = play_hours;
            break;
        }
        if steps == NUM_MEMBERS {
            break;
        }
        if play_hours.saturating_sub(timer) < 12 {
            break;
        }
        lose_random_fan(counter, rng);
        timer += 12;
        steps += 1;
    }
    timer
}

/// `UpdateTrainerFanClubGameClear` (trainer_fan_club.c:59-72): the Hall of
/// Fame hands over the first three fans and puts the club on the map. Returns
/// whether this was the first time (the caller clears the four hide flags).
pub fn update_game_clear(counter: &mut u16) -> bool {
    if got_initial_fans(*counter) {
        return false;
    }
    set_got_initial_fans(counter);
    set_initial_fans(counter);
    true
}

/// What a member's `{STR_VAR_1}` gets when there is no link-battle record
/// (`BufferFanClubTrainerName`, trainer_fan_club.c:272-310): the rival's name
/// for most, LT. SURGE for the Rocker, KOGA for the Beauty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferedName {
    Rival,
    LtSurge,
    Koga,
}

/// The eight members in `FANCLUB_MEMBERn` order: the map script's label and
/// who the member talks about.
pub struct Member {
    pub script: &'static str,
    pub buffered: BufferedName,
}

pub const MEMBERS: [Member; NUM_MEMBERS] = [
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirl",
        buffered: BufferedName::Rival,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Youngster",
        buffered: BufferedName::Rival,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Gentleman",
        buffered: BufferedName::Rival,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirl",
        buffered: BufferedName::Rival,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Rocker",
        buffered: BufferedName::LtSurge,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Woman",
        buffered: BufferedName::Rival,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Beauty",
        buffered: BufferedName::Koga,
    },
    Member {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBelt",
        buffered: BufferedName::Rival,
    },
];

/// `gText_LtSurge` / `gText_Koga` — the two NPC names
/// `BufferFanClubTrainerName` falls back to.
pub const LT_SURGE: &str = "LT. SURGE";
pub const KOGA: &str = "KOGA";

/// The member index for a map script label, if it is one of the eight.
pub fn member_of(script: &str) -> Option<usize> {
    MEMBERS.iter().position(|m| m.script == script)
}

/// The name a member's `{STR_VAR_1}` gets (no link-battle records here).
pub fn member_name(member: usize, rival: &str) -> String {
    match MEMBERS[member].buffered {
        BufferedName::Rival => rival.to_string(),
        BufferedName::LtSurge => LT_SURGE.to_string(),
        BufferedName::Koga => KOGA.to_string(),
    }
}

/// `Script_BufferFanClubTrainerName` (`src/trainer_fan_club.c:240-310`):
/// maps `VAR_0x8004` (`0..=7`) to `(which_link_trainer, npc_fallback)` and
/// prefers `link_records[which_link_trainer].name` when non-empty (`wins+losses+draws > 0`).
pub fn buffered_member_name(
    member_var: u16,
    rival: &str,
    link_records: &[crate::save::LinkBattleRecord; crate::save::LINK_B_RECORDS_COUNT],
) -> String {
    let (which_link, fallback) = match member_var {
        4 => (0usize, BufferedName::LtSurge),
        5 => (1usize, BufferedName::Rival),
        6 => (1usize, BufferedName::Koga),
        _ => (0usize, BufferedName::Rival),
    };
    let rec = &link_records[which_link];
    if !rec.is_empty() && !rec.name.is_empty() {
        rec.name.chars().take(7).collect()
    } else {
        match fallback {
            BufferedName::Rival => rival.to_string(),
            BufferedName::LtSurge => LT_SURGE.to_string(),
            BufferedName::Koga => KOGA.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng() -> EncounterRng {
        EncounterRng::new(1)
    }

    /// The initial fans and the game-clear latch live in bits 7-15, exactly
    /// like `struct TrainerFanClub`.
    #[test]
    fn the_packed_counter_holds_timer_initial_and_flags() {
        let mut counter = 0u16;
        assert_eq!(num_fans(counter), 0);
        assert!(!got_initial_fans(counter));
        set_timer(&mut counter, 19);
        assert_eq!(timer(counter), 19, "7-bit timer");
        assert_eq!(counter, 19);
        assert!(update_game_clear(&mut counter), "the first clear latches");
        assert!(got_initial_fans(counter));
        assert_eq!(num_fans(counter), 3, "members 1-3");
        assert!(is_fan(counter, 0) && is_fan(counter, 1) && is_fan(counter, 2));
        assert!(!is_fan(counter, 3));
        assert_eq!(counter & 0x7F, 19, "the timer survives");
        assert!(!update_game_clear(&mut counter), "only once");
    }

    /// `TryGainNewFanFromCounter`: only after the first-fans scene, 2 per hit,
    /// and only while below three fans.
    #[test]
    fn the_counter_creeps_up_and_gives_a_fan() {
        let mut rng = rng();
        let mut counter = 0u16;
        assert_eq!(try_gain_from_counter(&mut counter, 0, 1, &mut rng), 0, "scene 1");
        assert_eq!(try_gain_from_counter(&mut counter, 0, 2, &mut rng), 2);
        assert_eq!(try_gain_from_counter(&mut counter, 0, 2, &mut rng), 4);
        for _ in 0..7 {
            try_gain_from_counter(&mut counter, 0, 2, &mut rng);
        }
        assert_eq!(timer(counter), 18, "nine hits is not yet 20");
        try_gain_from_counter(&mut counter, 0, 2, &mut rng);
        // 10 × 2 = 20: a fan, and the timer starts over.
        assert_eq!(num_fans(counter), 1, "one fan gained");
        assert_eq!(timer(counter), 0);
        // With three fans the timer just pins at 20.
        let mut full = 0u16;
        set_initial_fans(&mut full);
        for _ in 0..12 {
            try_gain_from_counter(&mut full, 0, 2, &mut rng);
        }
        assert_eq!(timer(full), 20, "capped at 20");
        assert_eq!(num_fans(full), 3, "never past three");
    }

    /// `TryLoseFansFromPlayTime`: 12 hours per fan, and never below five fans
    /// (the loop stops as soon as the count drops under it).
    #[test]
    fn play_time_costs_a_fan_every_twelve_hours() {
        let mut rng = rng();
        let mut counter = 0u16;
        for m in 0..NUM_MEMBERS {
            set_fan(&mut counter, m);
        }
        assert_eq!(num_fans(counter), 8);
        // 25 hours since the last loss: two fans.
        let timer = try_lose_from_play_time(&mut counter, 25, 0, &mut rng);
        assert_eq!(num_fans(counter), 6, "24 hours = two fans");
        assert_eq!(timer, 24);
        // …and the loop stops as soon as the count is under five.
        let timer = try_lose_from_play_time(&mut counter, 999 - 1, 24, &mut rng);
        assert_eq!(num_fans(counter), 4, "the guard is checked before each loss");
        assert_eq!(timer, 999 - 1, "the hour is recorded when it stops");
    }

    /// `PlayerGainRandomTrainerFan` walks its own order and never doubles a
    /// flag; the last candidate is taken when every coin flip misses.
    #[test]
    fn fans_come_and_go_in_the_decomp_order() {
        let mut rng = rng();
        let mut counter = 0u16;
        let first = gain_random_fan(&mut counter, &mut rng);
        assert_eq!(num_fans(counter), 1);
        assert!(is_fan(counter, first));
        // Filling up gives all eight, one at a time.
        for _ in 0..NUM_MEMBERS {
            gain_random_fan(&mut counter, &mut rng);
        }
        assert_eq!(num_fans(counter), NUM_MEMBERS as u8);
        // Losing walks the other order and refuses the last fan.
        let last = lose_random_fan(&mut counter, &mut rng);
        assert!(last.is_some());
        while num_fans(counter) > 1 {
            lose_random_fan(&mut counter, &mut rng);
        }
        assert_eq!(lose_random_fan(&mut counter, &mut rng), None, "the last fan stays");
    }

    /// `BufferFanClubTrainerName`'s NPC fallbacks: the rival for most, LT.
    /// SURGE for the Rocker, KOGA for the Beauty.
    #[test]
    fn member_names_fall_back_to_the_three_npcs() {
        assert_eq!(member_name(0, "BLUE"), "BLUE");
        assert_eq!(member_name(4, "BLUE"), "LT. SURGE");
        assert_eq!(member_name(6, "BLUE"), "KOGA");
        assert_eq!(member_name(7, "BLUE"), "BLUE");
        assert_eq!(
            MEMBERS.iter().filter(|m| m.buffered == BufferedName::Rival).count(),
            6
        );
        assert_eq!(member_of("SaffronCity_PokemonTrainerFanClub_EventScript_Beauty"), Some(6));
        assert_eq!(member_of("SaffronCity_PokemonTrainerFanClub_EventScript_Nope"), None);
    }

    #[test]
    fn buffered_member_name_reads_link_battle_records_before_npc_fallbacks() {
        use crate::save::LinkBattleRecord;
        let empty: [LinkBattleRecord; 5] = Default::default();
        for (m, expected) in [
            (0, "GARY"),
            (1, "GARY"),
            (2, "GARY"),
            (3, "GARY"),
            (4, "LT. SURGE"),
            (5, "GARY"),
            (6, "KOGA"),
            (7, "GARY"),
        ] {
            assert_eq!(buffered_member_name(m, "GARY", &empty), expected);
        }

        let mut recs: [LinkBattleRecord; 5] = Default::default();
        recs[0] = LinkBattleRecord {
            name: "MISTY".into(),
            trainer_id: 1001,
            wins: 3,
            losses: 0,
            draws: 0,
            language: 2,
        };
        // Only slot 0 populated -> members 0,1,2,3,4,7 read "MISTY", while 5,6 still fall back!
        for m in [0, 1, 2, 3, 4, 7] {
            assert_eq!(buffered_member_name(m, "GARY", &recs), "MISTY");
        }
        assert_eq!(buffered_member_name(5, "GARY", &recs), "GARY");
        assert_eq!(buffered_member_name(6, "GARY", &recs), "KOGA");

        recs[1] = LinkBattleRecord {
            name: "BROCK".into(),
            trainer_id: 2002,
            wins: 0,
            losses: 2,
            draws: 0,
            language: 2,
        };
        assert_eq!(buffered_member_name(5, "GARY", &recs), "BROCK");
        assert_eq!(buffered_member_name(6, "GARY", &recs), "BROCK");
    }
}
