//! Audio regression tests.

use super::*;

/// Paralysis quarters speed in the turn order.
/// M573: the doubles half of the low-HP beep — `HandleLowHpMusicChange`
/// starts it when a player bar reaches the red band and neither partner is
/// beeping, and only stops it once neither is red
/// (src/battle_gfx_sfx_util.c:811-832).
#[test]
fn the_low_hp_beep_covers_both_player_battlers() {
    use crate::sfx::SfxSource;
    let mut b = setup();
    let input = InputState::new();
    let (d, c) = (dex(), chart());
    b.take_sfx_requests();
    // Both healthy: silence.
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    assert!(b.take_sfx_requests().is_empty(), "no beep at full HP");

    // Slot 0 into the red band: one start.
    b.player[0].mon.hp = b.player[0].mon.max_hp / 10;
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    let reqs = b.take_sfx_requests();
    let starts: Vec<_> =
        reqs.iter().filter(|r| r.source == SfxSource::LoopSe).collect();
    assert_eq!(starts.len(), 1, "the first red bar starts the beep: {reqs:?}");
    assert_eq!(starts[0].id, firered_data::sfx::SE_LOW_HEALTH);

    // Slot 1 joins it in the red: the partner is already beeping, so no
    // second start (the ROM's `battlerId ^ BIT_FLANK` guard).
    b.player[1].mon.hp = b.player[1].mon.max_hp / 10;
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    assert!(
        b.take_sfx_requests().is_empty(),
        "the second red bar does not restart it"
    );

    // Slot 0 heals, slot 1 is still red: no stop yet.
    b.player[0].mon.hp = b.player[0].mon.max_hp;
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    assert!(
        b.take_sfx_requests().is_empty(),
        "the beep holds while the partner is still red"
    );

    // Slot 1 heals too: now it stops.
    b.player[1].mon.hp = b.player[1].mon.max_hp;
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    let reqs = b.take_sfx_requests();
    assert_eq!(
        reqs.iter().filter(|r| r.source == SfxSource::LoopSeStop).count(),
        1,
        "the beep stops once neither is red: {reqs:?}"
    );

    // …and the battle's own end silences it from the red band.
    b.player[0].mon.hp = b.player[0].mon.max_hp / 10;
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    assert_eq!(
        b.take_sfx_requests()
            .iter()
            .filter(|r| r.source == SfxSource::LoopSe)
            .count(),
        1
    );
    b.phase = DPhase::Done;
    for _ in 0..3 {
        b.update_ui(&d, &c, &input);
    }
    assert_eq!(
        b.take_sfx_requests()
            .iter()
            .filter(|r| r.source == SfxSource::LoopSeStop)
            .count(),
        1,
        "the session's end silences it"
    );
}
