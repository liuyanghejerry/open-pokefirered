//! Actual Game callback, raw paragraph wait and menu handoff, with no device.
use super::*;

#[test]
fn single_game_item_transfer_waits_for_both_result_pages_before_equipping_and_unlocks_next_move() {
    let mut g = fixture_with_party(true, &["TRICK", "SPLASH"], |party| {
        party[0].held_item = Some("CHARCOAL".into());
        party[0].speed = 1000;
    });
    let b = g.battle.as_mut().unwrap();
    b.enemy.held_item = Some("CHOICE_BAND".into());
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    opening(&mut g);
    let pp = g.battle.as_ref().unwrap().player.moves[0].1;
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::A);
    // Progress only to printstring's command; then keep A down across the
    // actual printer. Repeated held input must not consume the native FB.
    for frame in 0..12000 {
        if g.battle
            .as_ref()
            .unwrap()
            .native_text_debug()
            .is_some_and(|t| t["string_id"] == 360)
        {
            break;
        }
        step(&mut g, (frame % 2 == 0).then_some(GbButton::A));
    }
    let mut held = InputState::new();
    held.press(GbButton::A);
    for _ in 0..500 {
        g.update(&held);
        held.begin_frame();
    }
    let b = g.battle.as_ref().unwrap();
    let text = b.native_text_debug().unwrap();
    assert_eq!(text["string_id"], 360);
    assert_eq!(text["waiting_new_ab"], true);
    assert_eq!(b.enemy.held_item.as_deref(), Some("CHARCOAL"));
    assert_eq!(b.player.held_item, None);
    assert_eq!(b.enemy.moves[0].1, 40);
    capture_single_switch(&mut g, "trick-obtained-player");
    step(&mut g, None);
    tap(&mut g, GbButton::A);
    wait(&mut g, |g| {
        g.battle
            .as_ref()
            .unwrap()
            .single_replacement_debug()
            .is_some_and(|r| r["transfer"]["wait"].as_u64().is_some_and(|wait| wait > 0))
    });
    capture_single_switch(&mut g, "trick-obtained-opponent");
    opening(&mut g);
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.player.held_item.as_deref(), Some("CHOICE_BAND"));
    assert_eq!(b.player.moves[0].1, pp - 1);
    let splash_pp = b.player.moves[1].1;
    tap(&mut g, GbButton::A);
    tap(&mut g, GbButton::Right);
    tap(&mut g, GbButton::A);
    opening(&mut g);
    assert_eq!(
        g.battle.as_ref().unwrap().player.moves[1].1,
        splash_pp - 1,
        "new Choice Band must allow selection of a different next move"
    );
    capture_single_switch(&mut g, "trick-next-turn");
}
