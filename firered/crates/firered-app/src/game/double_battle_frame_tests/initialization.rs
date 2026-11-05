use super::*;

#[test]
fn game_startup_and_four_controller_responses_follow_original_cb2_then_cb1() {
    let original = include_str!("../../../tests/fixtures/battle_initialization/expected.csv");
    let mut g = super::fixture(false, false);
    let mut input = InputState::new();
    input.press(GbButton::A);
    let calls = g.rng.calls();
    g.update(&input); // CB2_InitBattleInternal installs the loading callback.
    assert_eq!(g.rng.calls(), calls + 1);
    let initial = g
        .double_battle
        .as_ref()
        .unwrap()
        .native_opening_debug()
        .unwrap();
    assert_eq!(initial["stage"], "StartBattle");
    assert!(initial["healthboxes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|h| h["in_use"] == false));
    let party = g
        .double_battle
        .as_ref()
        .unwrap()
        .player
        .iter()
        .map(|b| b.mon.clone())
        .collect::<Vec<_>>();
    for line in original.lines().filter(|s| s.starts_with("I,0,")) {
        let row: Vec<u32> = line
            .split(',')
            .skip(1)
            .map(|v| v.parse::<i32>().unwrap() as u32)
            .collect();
        let calls = g.rng.calls();
        g.update(&input);
        assert_eq!(
            g.rng.calls(),
            calls + 1,
            "initialization only spends the frame's VBlank Random"
        );
        let b = g.double_battle.as_ref().unwrap();
        let o = b.native_opening_debug().unwrap();
        assert_eq!(
            o["stage"],
            if row[5] == 1 { "Begin" } else { "StartBattle" }
        );
        assert_eq!(o["initialization"], serde_json::json!(&row[2..5]));
        assert_eq!(b.action_finished_projection()["completed"], 0);
        assert_eq!(b.turn, 0);
        assert_eq!(o["mon_count"], 0);
        assert!(o["healthboxes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|h| h["invisible"] == true || h["in_use"] == false));
        let health = o["healthboxes"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .fold(0, |mask, (id, h)| {
                mask | if h["in_use"] == true { 1 << id } else { 0 }
            });
        assert_eq!(health, row[8]);
    }
    for line in original.lines().filter(|s| s.starts_with("R,0,")) {
        let row: Vec<u32> = line
            .split(',')
            .skip(1)
            .map(|v| v.parse().unwrap())
            .collect();
        g.update(&input);
        let b = g.double_battle.as_ref().unwrap();
        let o = b.native_opening_debug().unwrap();
        assert_eq!(
            o["stage"],
            if row[2] == 1 {
                "PrepareSlide"
            } else {
                "GetMonData"
            }
        );
        // The director changes functions with MULTIUSE_STATE still 1 after
        // response3; the typed awaiting flag is no longer consumed then.
        if row[2] == 0 {
            assert_eq!(o["awaiting_data"], row[3] == 1);
        }
        assert_eq!(o["read_battler"], row[4]);
        let received = o["mon_data"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .fold(0, |mask, (id, m)| {
                mask | if m.is_object() { 1 << id } else { 0 }
            });
        assert_eq!(received, row[5]);
        for id in 0..4 {
            if received & (1 << id) != 0 {
                let mon = if id & 1 == 0 {
                    &b.player[id / 2].mon
                } else {
                    &b.enemy[id / 2].mon
                };
                assert_eq!(o["mon_data"][id]["species"], mon.species);
                assert_eq!(o["mon_data"][id]["hp"], mon.hp);
                assert_eq!(o["mon_data"][id]["pid"], mon.personality);
                assert_eq!(o["mon_data"][id]["moves"], serde_json::json!(mon.moves));
            }
        }
        assert_eq!(o["exec"], 0, "non-link GetMonData replies in the same CB1");
        assert_eq!(b.turn, 0);
    }
    // Background command, then DrawTrainers consumes the returned data.
    g.update(&input);
    g.update(&input);
    let b = g.double_battle.as_ref().unwrap();
    let o = b.native_opening_debug().unwrap();
    assert_eq!(o["stage"], "DrawSummary");
    assert!(o["mon_data"]
        .as_array()
        .unwrap()
        .iter()
        .all(serde_json::Value::is_null));
    for (b, mon) in b.player.iter().zip(party) {
        assert_eq!(b.mon.moves, mon.moves);
        assert_eq!(b.mon.hp, mon.hp);
        assert_eq!(b.mon.personality, mon.personality);
    }
    let before = (g.rng.state(), g.rng.calls());
    assert_eq!(raster(&mut g), raster(&mut g));
    assert_eq!((g.rng.state(), g.rng.calls()), before);
}
