//! The port's sound-effect event bus (M510).
//!
//! The decomp's screens ask for a sound with `PlaySE(SE_*)` and the m4a engine
//! starts it (`src/sound.c`: `PlaySE` → `m4aSongNumStart`). The port has no
//! audio backend — the GBA sound hardware, the voicegroups and the SE
//! sequences are all absent (see docs/regression-m510/notes.md) — so what a
//! screen does here is *record* the id it would have played:
//!
//! ```text
//! game.sfx.play(SE_SELECT)   // where the ROM says PlaySE(SE_SELECT)
//! ```
//!
//! Events are frame-stamped with [`SfxBus::frame`], which counts `update`
//! calls since boot — the same clock the debug protocol's traces stamp their
//! records with, so a trace record's `f` is the frame an event fired on. The
//! last [`RECENT_CAP`] events are kept for `debug_server_state()`'s `sfx` key
//! and for tests (`names_on(frame)`).
//!
//! An audio backend, if one is ever wired, drains the same events: [`play`]
//! is the single funnel every call site goes through.
//!
//! [`play`]: SfxBus::play

use std::collections::VecDeque;

use firered_data::sfx;

/// How many of the most recent events the bus keeps (the debug server's
/// window; `total` counts them all).
pub const RECENT_CAP: usize = 64;

/// One `PlaySE`: which id fired, and on which frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SfxEvent {
    /// The frame `update` was on when it fired (0 = before the first frame).
    pub frame: u32,
    /// The decomp id (include/constants/songs.h).
    pub id: u16,
    /// That id's constant name (`SE_SELECT`), from `firered_data::sfx`.
    pub name: &'static str,
}

impl SfxEvent {
    /// `{"frame": 12, "id": 5, "name": "SE_SELECT"}`.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({ "frame": self.frame, "id": self.id, "name": self.name })
    }
}

/// The game's sound-event log: a frame counter plus the events fired on it.
#[derive(Debug, Default)]
pub struct SfxBus {
    frame: u32,
    total: u32,
    recent: VecDeque<SfxEvent>,
}

// Only `play` / `frame_tick` / `json` are used by the game loop itself; the
// rest is the observation surface (`debug_server_state`, tests).
#[cfg_attr(not(test), allow(dead_code))]
impl SfxBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Frames of play so far — one per `update`.
    pub fn frame(&self) -> u32 {
        self.frame
    }

    /// Events fired since boot (including ones already dropped from
    /// [`Self::recent`]).
    pub fn total(&self) -> u32 {
        self.total
    }

    /// One frame passes. The game calls this once at the top of `update`, so
    /// everything a screen does during that call shares the frame number.
    pub fn frame_tick(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }

    /// `PlaySE(id)`: record the request against the current frame.
    ///
    /// The ROM's own guards (`gDisableMapMusicChangeOnMapLoad`, the quest-log
    /// playback state) have no counterpart yet; every call is logged.
    pub fn play(&mut self, id: u16) -> SfxEvent {
        let event = SfxEvent { frame: self.frame, id, name: sfx::name_of(id) };
        self.total = self.total.wrapping_add(1);
        self.recent.push_back(event);
        while self.recent.len() > RECENT_CAP {
            self.recent.pop_front();
        }
        event
    }

    /// The events still in the window, oldest first.
    pub fn recent(&self) -> &VecDeque<SfxEvent> {
        &self.recent
    }

    /// The most recent event, if the window is not empty.
    pub fn last(&self) -> Option<SfxEvent> {
        self.recent.back().copied()
    }

    /// Every still-remembered event that fired on `frame` (oldest first).
    pub fn fired_on(&self, frame: u32) -> Vec<SfxEvent> {
        self.recent.iter().copied().filter(|e| e.frame == frame).collect()
    }

    /// The names fired on `frame` — the test-facing form of [`Self::fired_on`].
    pub fn names_on(&self, frame: u32) -> Vec<&'static str> {
        self.fired_on(frame).into_iter().map(|e| e.name).collect()
    }

    /// Forget the window (the counter and `total` survive).
    pub fn clear(&mut self) {
        self.recent.clear();
    }

    /// The debug server's `sfx` value: the recent events, newest last
    /// (`[{frame, id, name}, …]`). `sfx_total` next to it counts them all.
    pub fn json(&self) -> serde_json::Value {
        serde_json::Value::Array(self.recent.iter().map(|e| e.json()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_stamps_the_current_frame_and_names_the_id() {
        let mut bus = SfxBus::new();
        assert_eq!(bus.frame(), 0, "no frames played yet");
        bus.play(sfx::SE_SELECT);
        assert_eq!(bus.last().unwrap().frame, 0, "before the first update");

        bus.frame_tick();
        bus.frame_tick();
        bus.play(sfx::SE_BAG_CURSOR);
        assert_eq!(bus.frame(), 2);
        assert_eq!(
            bus.last().unwrap(),
            SfxEvent { frame: 2, id: 245, name: "SE_BAG_CURSOR" }
        );
        assert_eq!(bus.names_on(2), vec!["SE_BAG_CURSOR"]);
        assert!(bus.names_on(1).is_empty(), "nothing fired on frame 1");
        assert_eq!(bus.total(), 2);
    }

    #[test]
    fn ids_the_table_does_not_carry_are_still_recorded() {
        let mut bus = SfxBus::new();
        let e = bus.play(60000);
        assert_eq!(e.id, 60000);
        assert_eq!(e.name, "UNKNOWN_SONG");
        assert_eq!(bus.total(), 1);
    }

    #[test]
    fn the_window_is_capped_but_the_total_keeps_counting() {
        let mut bus = SfxBus::new();
        for _ in 0..RECENT_CAP + 10 {
            bus.frame_tick();
            bus.play(sfx::SE_SELECT);
        }
        assert_eq!(bus.recent().len(), RECENT_CAP);
        assert_eq!(bus.total() as usize, RECENT_CAP + 10);
        // The dropped events are the oldest ones.
        assert_eq!(bus.recent().front().unwrap().frame, 11);
        bus.clear();
        assert!(bus.recent().is_empty());
        assert_eq!(bus.total() as usize, RECENT_CAP + 10);
    }

    #[test]
    fn json_is_the_debug_servers_shape() {
        let mut bus = SfxBus::new();
        bus.frame_tick();
        bus.play(sfx::SE_DOOR);
        let v = bus.json();
        let list = v.as_array().expect("the value is the event list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["frame"], 1);
        assert_eq!(list[0]["id"], 241);
        assert_eq!(list[0]["name"], "SE_DOOR");
        assert_eq!(bus.total(), 1);
    }
}
