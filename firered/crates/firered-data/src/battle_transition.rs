//! The battle-opening transitions (M723): `GetBattleTransitionTypeByMap` and
//! the two selection tables that turn the map and the two sides' levels into
//! the transition the ROM plays, plus the slice body's own stepping rule.
//!
//! `CreateBattleStartTask(GetWildBattleTransition(), 0)`
//! (`src/battle_setup.c:254`) is the wild encounter's opening and the tables
//! pick the *body*:
//!
//! ```text
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_NORMAL] = { SLICE,       WHITE_BARS_FADE }
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_CAVE]   = { CLOCKWISE_WIPE, GRID_SQUARES }
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_FLASH]  = { BLUR,        GRID_SQUARES }
//! sBattleTransitionTable_Wild[TRANSITION_TYPE_WATER]  = { WAVE,        RIPPLE }
//! sBattleTransitionTable_Trainer[NORMAL]              = { POKEBALLS_TRAIL, ANGLED_WIPES }
//! ```
//!
//! The first column plays when the enemy's level is below the player's
//! party's *sum* (`GetWildBattleTransition`, `:612-620` — a sum, not an
//! average), the second otherwise (`:87-101`).

/// The `B_TRANSITION_*` bodies of `include/constants/battle_transition.h`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transition {
    Slice,
    WhiteBarsFade,
    ClockwiseWipe,
    GridSquares,
    Wave,
    Ripple,
    Blur,
    PokeballsTrail,
    AngledWipes,
    Shuffle,
    BigPokeball,
    Swirl,
    /// The mugshot / League transitions (`B_TRANSITION_LORELEI` … `BLUE`):
    /// only those scenes name them.
    Mugshot,
}

impl Transition {
    /// The `gBattleTransitionTable` index (`0x0A` … `0x0F`).
    pub fn id(self) -> u8 {
        match self {
            Transition::Blur => 0x0A,
            Transition::Swirl => 0x0B,
            Transition::Shuffle => 0x0C,
            Transition::BigPokeball => 0x0D,
            Transition::PokeballsTrail => 0x0E,
            Transition::ClockwiseWipe => 0x0F,
            Transition::Ripple => 0x10,
            Transition::Wave => 0x11,
            Transition::Slice => 0x12,
            Transition::WhiteBarsFade => 0x13,
            Transition::GridSquares => 0x14,
            Transition::AngledWipes => 0x15,
            Transition::Mugshot => 0x16,
        }
    }
}

/// The `TRANSITION_TYPE_*` the map's own state answers with
/// (`GetBattleTransitionTypeByMap`, `src/battle_setup.c:517-540`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Normal,
    Cave,
    Flash,
    Water,
}

/// `GetBattleTransitionTypeByMap`: the flash level first (a darkened cave),
/// then surfable water, then the map's own type — `MAP_TYPE_UNDERGROUND` is
/// the cave class (forests, caves, the tunnels), `MAP_TYPE_UNDERWATER` the
/// water one; everything else is normal.
pub fn kind_for_map(map_type: &str, flash_level: u8, surfing: bool) -> Kind {
    if flash_level > 0 {
        return Kind::Flash;
    }
    if surfing {
        return Kind::Water;
    }
    match map_type {
        "MAP_TYPE_UNDERGROUND" => Kind::Cave,
        "MAP_TYPE_UNDERWATER" => Kind::Water,
        _ => Kind::Normal,
    }
}

/// `sBattleTransitionTable_Wild` (`src/battle_setup.c:87-93`).
pub fn wild_transition(kind: Kind, enemy_level: u8, player_party_level_sum: u32) -> Transition {
    let row = match kind {
        Kind::Normal => [Transition::Slice, Transition::WhiteBarsFade],
        Kind::Cave => [Transition::ClockwiseWipe, Transition::GridSquares],
        Kind::Flash => [Transition::Blur, Transition::GridSquares],
        Kind::Water => [Transition::Wave, Transition::Ripple],
    };
    // `if (enemyLevel < playerLevel) return row[0];` — the ROM compares the
    // enemy's level against the *sum* of the player's party levels
    // (`GetSumOfPlayerPartyLevel(1)`, :542-559).
    if (enemy_level as u32) < player_party_level_sum {
        row[0]
    } else {
        row[1]
    }
}

/// `sBattleTransitionTable_Trainer` (`src/battle_setup.c:95-101`).
pub fn trainer_transition(kind: Kind, enemy_level: u8, player_party_level_sum: u32) -> Transition {
    let row = match kind {
        Kind::Normal => [Transition::PokeballsTrail, Transition::AngledWipes],
        Kind::Cave => [Transition::Shuffle, Transition::BigPokeball],
        Kind::Flash => [Transition::Blur, Transition::GridSquares],
        Kind::Water => [Transition::Swirl, Transition::Ripple],
    };
    if (enemy_level as u32) < player_party_level_sum {
        row[0]
    } else {
        row[1]
    }
}

/// The `B_TRANSITION_SLICE` body's own clock (`Slice_Init` + `Slice_Main`,
/// `src/battle_transition.c:2298-2360`): `tEffectX` advances by `tSpeed >> 8`
/// every frame, `tSpeed` grows by `tAccel` (capped at `0xFFF`) and `tAccel`
/// doubles (capped at 128) — an accelerating push that ends at the screen's
/// width. `HBlankCB_Slice` scrolls the odd rows right and the even rows left
/// by exactly that much.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SliceState {
    pub effect_x: i32,
    pub speed: i32,
    pub accel: i32,
}

impl SliceState {
    /// `Slice_Init`: `tSpeed = 1 << 8`, `tAccel = 1`.
    pub fn new() -> Self {
        Self { effect_x: 0, speed: 1 << 8, accel: 1 }
    }

    /// One frame of `Slice_Main`; `true` once the push reached the screen.
    pub fn step(&mut self, screen_width: i32) -> bool {
        self.effect_x += self.speed >> 8;
        if self.effect_x > screen_width {
            self.effect_x = screen_width;
        }
        if self.speed <= 0xFFF {
            self.speed += self.accel;
        }
        if self.accel < 128 {
            self.accel <<= 1;
        }
        self.effect_x >= screen_width
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_state_picks_the_kind() {
        assert_eq!(kind_for_map("MAP_TYPE_TOWN", 0, false), Kind::Normal);
        assert_eq!(kind_for_map("MAP_TYPE_ROUTE", 0, false), Kind::Normal);
        assert_eq!(kind_for_map("MAP_TYPE_UNDERGROUND", 0, false), Kind::Cave);
        assert_eq!(kind_for_map("MAP_TYPE_UNDERWATER", 0, false), Kind::Water);
        // The flash level wins over everything, water next.
        assert_eq!(kind_for_map("MAP_TYPE_UNDERGROUND", 3, false), Kind::Flash);
        assert_eq!(kind_for_map("MAP_TYPE_TOWN", 0, true), Kind::Water);
        assert_eq!(kind_for_map("MAP_TYPE_TOWN", 3, true), Kind::Flash);
    }

    #[test]
    fn the_level_rule_picks_the_first_or_second_body() {
        // The early game: a Route 1 PIDGEY (L3) against a lone L5 starter —
        // 3 < 5, so the wild NORMAL row's first body, the SLICE.
        assert_eq!(wild_transition(Kind::Normal, 3, 5), Transition::Slice);
        // The same PIDGEY against a full party (5 + 5 = 10) is still first.
        assert_eq!(wild_transition(Kind::Normal, 3, 10), Transition::Slice);
        // A L40 wild mon against a lone L30 (sum 30) takes the second body.
        assert_eq!(
            wild_transition(Kind::Normal, 40, 30),
            Transition::WhiteBarsFade
        );
        assert_eq!(trainer_transition(Kind::Normal, 5, 5), Transition::AngledWipes);
        assert_eq!(
            trainer_transition(Kind::Normal, 4, 5),
            Transition::PokeballsTrail
        );
        assert_eq!(trainer_transition(Kind::Cave, 3, 20), Transition::Shuffle);
        assert_eq!(trainer_transition(Kind::Water, 3, 20), Transition::Swirl);
    }

    #[test]
    fn the_slice_push_accelerates_and_ends_at_the_width() {
        let mut s = SliceState::new();
        assert_eq!((s.effect_x, s.speed, s.accel), (0, 256, 1));
        // `tSpeed` starts at 1 px a frame and climbs before it widens: the
        // first frames are 1 px each, then 2, then 4 …
        for expected in [1, 2, 3, 4, 5] {
            assert!(!s.step(240));
            assert_eq!(s.effect_x, expected);
        }
        // speed 256 +1 +2 +4 +8 +16 = 287 after five frames, the accel
        // doubling behind it (1 → 32).
        assert_eq!(s.speed, 287, "tSpeed grew by the accel each frame");
        assert_eq!(s.accel, 32, "and the accel doubled");
        let mut frames = 3;
        while !s.step(240) {
            frames += 1;
            assert!(frames < 200, "the push never reached the screen");
        }
        assert_eq!(s.effect_x, 240);
        // …and it stays capped afterwards.
        s.step(240);
        assert_eq!(s.effect_x, 240);
    }
}
