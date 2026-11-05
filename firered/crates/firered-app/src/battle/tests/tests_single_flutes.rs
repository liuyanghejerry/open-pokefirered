use super::*;
fn board(d: &Pokedex) -> Battle {
    let mut b = Battle::new(d, vec![Mon::new(d, "SNORLAX", 40, &["SPLASH"]),
        Mon::new(d, "RATTATA", 40, &["SPLASH"])], "SNORLAX", 40, 13);
    b.bag = firered_data::Bag::default(); b.enemy.moves = vec![("SPLASH".into(), 40)]; b
}
#[test]
fn single_flutes_colored_targets_reuse_and_independent_conditions() {
    let d = Pokedex::load();
    for item in ["BLUE_FLUTE", "YELLOW_FLUTE", "RED_FLUTE"] {
        let mut b = board(&d); b.bag.add(item, 1);
        b.player_status = if item == "BLUE_FLUTE" { StatusCondition::Sleep(3) } else { StatusCondition::Poison };
        b.player_confusion = 4; b.player_love = 2; b.player_toxic_turns = 3;
        b.use_item(&d, item); assert!(b.item_party.is_some(), "{item} opens party target");
        for _ in 0..2 {
            b.apply_medicine(&d, item, 0);
            assert_eq!(b.player_status, if item == "BLUE_FLUTE" { StatusCondition::None } else { StatusCondition::Poison });
            assert_eq!(b.player_confusion, if item == "YELLOW_FLUTE" { 0 } else { 4 });
            assert_eq!(b.player_love, if item == "RED_FLUTE" { 0 } else { 2 });
            assert_eq!(b.bag.count(item), 1);
            assert!(b.item_party_used);
            assert!(b.take_sfx_requests().iter().any(|s| s.id == firered_data::sfx::SE_GLASS_FLUTE));
            if item == "BLUE_FLUTE" { b.player_status = StatusCondition::Sleep(2); }
            if item == "YELLOW_FLUTE" { b.player_confusion = 3; }
            if item == "RED_FLUTE" { b.player_love = 1; }
        }
        b.party[1].status = Some(StatusCondition::Sleep(2));
        b.apply_medicine(&d, item, 1);
        assert_eq!(b.party[1].status, if item == "BLUE_FLUTE" { None } else { Some(StatusCondition::Sleep(2)) });
        assert_eq!(b.item_party_used, item == "BLUE_FLUTE");
        assert_eq!(b.bag.count(item), 1);
    }
}
#[test]
fn single_flutes_colored_result_acknowledgment_spends_turn() {
    let d = Pokedex::load();
    for item in ["BLUE_FLUTE", "YELLOW_FLUTE", "RED_FLUTE"] {
        let mut b = board(&d); b.phase = BattlePhase::BagMenu; b.bag.add(item, 1);
        b.player_status = StatusCondition::Sleep(3); b.player_confusion = 4; b.player_love = 2;
        b.use_item(&d, item);
        let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
        assert!(b.item_screen_input(&d, &input)); assert!(b.item_party_used);
        assert!(b.item_party.is_some(), "the result owns the party screen until acknowledged");
        let cf = b.player_confusion;
        let mut confirm = InputState::new(); confirm.begin_frame(); confirm.press(GbButton::B);
        assert!(b.item_screen_input(&d, &confirm));
        assert!(b.item_party.is_none()); assert!(matches!(b.phase, BattlePhase::Resolving { .. }));
        assert_eq!(b.player_confusion, cf, "using an item skips the actor's mobility gate");
        assert_eq!(b.bag.count(item), 1);
    }
}
#[test]
fn single_flutes_script_holds_enemy_and_rng_until_fanfare_and_awake_page_finish() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board(&d);
    b.player_name = "RED".into(); b.player_status = StatusCondition::Sleep(3); b.bag.add("POKE_FLUTE",1);
    let rng = (b.rng.state(),b.rng.calls()); let hp = b.player.hp; let pp = b.enemy.moves[0].1;
    b.use_item(&d, "POKE_FLUTE"); assert!(b.flute_script.is_some()); assert!(b.script.is_empty());
    let mut heard = false; let mut ended = false;
    for _ in 0..2000 {
        let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
        b.update(&d,&c,&input);
        heard |= b.take_sfx_requests().iter().any(|s|s.id == firered_data::sfx::MUS_POKE_FLUTE);
        if b.flute_script.is_none() {ended = true;break;}
        assert_eq!((b.rng.state(),b.rng.calls()),rng); assert_eq!(b.player.hp,hp); assert_eq!(b.enemy.moves[0].1,pp);
    }
    assert!(heard && ended); assert_eq!(b.bag.count("POKE_FLUTE"),1);
    assert_eq!(b.enemy.moves[0].1,pp,"own script completes before opponent action");
    single_test_tick_until(&mut b,&d,&c,|b|b.enemy.moves[0].1==pp-1);
    assert!(b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:false,..})));
    assert_eq!(b.enemy.moves[0].1,pp-1);
}
#[test]
fn single_flutes_catchy_script_still_spends_action_without_fanfare() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board(&d);
    b.player_status = StatusCondition::Poison; b.player_confusion = 4; b.bag.add("POKE_FLUTE",1);
    b.use_item(&d, "POKE_FLUTE"); let mut done = false;
    for _ in 0..2000 {
        let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
        b.update(&d,&c,&input);
        assert!(!b.take_sfx_requests().iter().any(|s|s.id == firered_data::sfx::MUS_POKE_FLUTE));
        if b.flute_script.is_none() {done = true;break;}
    }
    assert!(done); assert_eq!(b.bag.count("POKE_FLUTE"),1);
    assert_eq!(b.player_status,StatusCondition::Poison); assert_eq!(b.player_confusion,4);
    assert_eq!(b.enemy.moves[0].1,40,"catchy page has not executed the opponent yet");
    single_test_tick_until(&mut b,&d,&c,|b|b.enemy.moves[0].1==39);
    assert_eq!(b.enemy.moves[0].1,39); // only the opponent spends move PP
}
#[test]
fn single_flutes_poke_sleep_only_both_parties_soundproof_and_inventory() {
    let d = Pokedex::load();
    for status in [StatusCondition::Poison, StatusCondition::Burn, StatusCondition::Paralysis,
        StatusCondition::Freeze, StatusCondition::Sleep(3), StatusCondition::None] {
        let mut b = board(&d); b.player_status = status; b.enemy_status = status;
        b.player_confusion = 4; b.player_love = 2; b.player_toxic_turns = 3; b.player_nightmare = true;
        b.party[1].status = Some(StatusCondition::Sleep(2));
        let mut bench = Mon::new(&d, "RATTATA", 30, &["SPLASH"]); bench.status = Some(StatusCondition::Sleep(3));
        let mut proof = Mon::new(&d, "MR_MIME", 30, &["SPLASH"]); proof.status = Some(StatusCondition::Sleep(3));
        let mut egg = bench.clone(); egg.is_egg = true;
        b.admit_test_enemy_bench(vec![bench, proof, egg]);
        let rng = (b.rng.state(), b.rng.calls()); assert!(b.play_poke_flute(&d));
        let expected = if matches!(status, StatusCondition::Sleep(_)) { StatusCondition::None } else { status };
        assert_eq!((b.player_status, b.enemy_status), (expected, expected));
        assert_eq!((b.player_confusion, b.player_love, b.player_toxic_turns), (4, 2, 3));
        assert!(!b.player_nightmare); assert_eq!(b.party[1].status, None);
        assert_eq!(b.enemy_queue[0].status, None);
        assert_eq!(b.enemy_queue[1].status, Some(StatusCondition::Sleep(3)));
        assert_eq!(b.enemy_queue[2].status, Some(StatusCondition::Sleep(3)));
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
    }
    let mut b = board(&d); b.enemy_status = StatusCondition::Sleep(3);
    assert!(!b.play_poke_flute(&d), "enemy-only recovery uses native catchy-tune chooser");
    assert_eq!(b.enemy_status, StatusCondition::None);
    b.player_status = StatusCondition::Sleep(3); b.player.ability = Some("SOUNDPROOF".into());
    b.player_nightmare = true; b.bag.add("POKE_FLUTE", 1); b.use_item(&d, "POKE_FLUTE");
    assert_eq!(b.bag.count("POKE_FLUTE"), 1); assert!(b.player_nightmare);
    assert!(matches!(b.phase, BattlePhase::Resolving { .. }));
}
