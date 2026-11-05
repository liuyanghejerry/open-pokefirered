use super::*;

/// These are prepared command-boundary factors, including values outside
/// natural Safari play. They are not a claim that 256 factors occur in-game.
#[test]
fn safari_movie_uses_all_256_original_u8_factor_rates_and_native_rng() {
    let d = Pokedex::load();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/recreation-battle-pp/capture-command-rom/fixtures.json")).unwrap();
    let mut checked = 0;
    for row in fixture["cases"].as_array().unwrap() {
        if !row["label"].as_str().unwrap().starts_with("safari_factor.") { continue; }
        let i = &row["input"];
        let n = |k: &str| i[k].as_u64().unwrap() as u32;
        let mut b = Battle::new(&d, vec![Mon::new(&d, "PORYGON", 50, &["TACKLE"])], "PIKACHU", 15, 5);
        b.safari = true;
        b.safari_catch_factor = n("safari_factor");
        b.enemy.hp = n("hp") as u16;
        b.enemy.max_hp = n("max_hp") as u16;
        b.rng = EncounterRng::from_native_state(n("seed"));
        b.launch_safari_ball_movie(false);
        let case = row["packet"][1].as_u64().unwrap() as u8;
        assert_eq!(b.pending_ball.as_ref().unwrap().outcome, if case == 4 {
            firered_data::CatchOutcome::Caught
        } else { firered_data::CatchOutcome::BrokeOut(case) }, "{}", row["label"]);
        assert_eq!(b.rng.state(), row["seed"].as_u64().unwrap() as u32, "{}", row["label"]);
        let calls = row["events"].as_array().unwrap().iter().filter(|e| e[0] == "random").count();
        assert_eq!(b.rng.calls(), calls as u64, "{}", row["label"]);
        checked += 1;
    }
    assert_eq!(checked, 256);
}

#[test]
fn safari_status_command_uses_actual_status_without_normal_capture_attempts() {
    let d = Pokedex::load();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/recreation-battle-pp/capture-command-rom/safari-status.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let i = &row["input"];
        let mut b = Battle::new(&d, vec![Mon::new(&d, "PORYGON", 50, &["TACKLE"])], "PIKACHU", 15, 5);
        b.safari = true; b.safari_catch_factor = 3;
        b.enemy.hp = 10; b.enemy.max_hp = 30;
        b.enemy_status = match i["status"].as_u64().unwrap() {
            0 => StatusCondition::None, 4 => StatusCondition::Sleep(4),
            32 => StatusCondition::Freeze, 8 | 128 => StatusCondition::Poison,
            16 => StatusCondition::Burn, 64 => StatusCondition::Paralysis, _ => unreachable!(),
        };
        if i["status"] == 128 { b.enemy_toxic_turns = 3; }
        b.rng = EncounterRng::from_native_state(i["seed"].as_u64().unwrap() as u32);
        let moves = (b.player.moves.clone(), b.enemy.moves.clone());
        b.launch_safari_ball_movie(false);
        let case = row["packet"][1].as_u64().unwrap() as u8;
        assert_eq!(b.pending_ball.as_ref().unwrap().outcome, if case == 4 {
            firered_data::CatchOutcome::Caught
        } else { firered_data::CatchOutcome::BrokeOut(case) }, "{}", row["label"]);
        assert_eq!(b.rng.state(), row["seed"].as_u64().unwrap() as u32);
        assert_eq!(b.native_capture_results, firered_data::capture_native::Results::default());
        assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), moves);
    }
}

#[test]
fn stock_ball_use_records_original_attempt_slot_and_master_flag_only_after_admission() {
    let d = Pokedex::load();
    for item in 1..=12 {
        let ball = ["MASTER_BALL", "ULTRA_BALL", "GREAT_BALL", "POKE_BALL", "SAFARI_BALL", "NET_BALL",
            "DIVE_BALL", "NEST_BALL", "REPEAT_BALL", "TIMER_BALL", "LUXURY_BALL", "PREMIER_BALL"][item - 1];
        let mut b = Battle::new(&d, vec![Mon::new(&d, "PORYGON", 50, &["TACKLE"])], "PIKACHU", 15, 5);
        b.enemy.moves = vec![("SPLASH".into(), 40)];
        b.bag = firered_data::Bag::default(); assert!(b.bag.add(ball, 2));
        let pp = (b.player.moves.clone(), b.enemy.moves.clone());
        b.use_item(&d, ball); b.finish_capture_prefix_for_test(&d);
        let mut counts = [0u8; 11];
        if item != 1 && item != 5 { counts[item - 2] = 1; }
        assert_eq!(b.native_capture_results.attempts, counts, "{ball}");
        assert_eq!(b.native_capture_results.used_master, item == 1, "{ball}");
        assert_eq!(b.bag.count(ball), 1);
        assert_eq!((b.player.moves.clone(), b.enemy.moves.clone()), pp);
        for full in [false, true] {
            let mut refused = Battle::new(&d, vec![Mon::new(&d, "PORYGON", 50, &["TACKLE"])], "PIKACHU", 15, 5);
            refused.bag = firered_data::Bag::default();
            if full { assert!(refused.bag.add(ball, 1)); refused.capture_storage_full = true; }
            refused.native_capture_results.attempts = [255; 11];
            let before = refused.native_capture_results.clone(); let rng = (refused.rng.state(), refused.rng.calls());
            refused.use_item(&d, ball); refused.finish_capture_prefix_for_test(&d);
            assert_eq!(refused.native_capture_results, before);
            assert_eq!((refused.rng.state(), refused.rng.calls()), rng);
        }
    }
}
