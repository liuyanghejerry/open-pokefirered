use super::*;
fn board() -> (Pokedex, TypeChart, Battle) {
    let d=Pokedex::load();let c=TypeChart::load();
    let party=vec![Mon::new(&d,"CHARMANDER",5,&["SCRATCH","GROWL"])];
    let mut b=Battle::new(&d,party,"WEEDLE",5,17);
    b.bag=firered_data::Bag::default(); b.bag.add("MASTER_BALL",7);
    b.enable_old_man_tutorial(); (d,c,b)
}
#[test]
fn old_man_tutorial_native_action_and_bag_checkpoints_ignore_players_input() {
    let (d,c,mut b)=board();let saved=b.bag.clone();b.phase=BattlePhase::Menu;b.prompt();
    let initial_rng=(b.rng.state(),b.rng.calls());
    let mut input=InputState::new();
    for frame in 1..=128 {
        input.begin_frame();for key in [GbButton::A,GbButton::B,GbButton::Left,GbButton::Down] {input.press(key);}
        b.update(&d,&c,&input);
        assert_eq!(b.cursor,if frame<64 {0}else{1});
        assert_eq!(b.message,vec!["What will the", "old man do?"]);
        assert_eq!(matches!(b.phase,BattlePhase::BagMenu),frame==128);
    }
    assert_eq!(b.bag.count("POTION"),1);assert_eq!(b.bag.count("POKE_BALL"),1);assert_eq!(b.bag.count("MASTER_BALL"),0);
    for counter in 0..=408 {
        b.update(&d,&c,&input);
        if counter<408 {
            assert!(matches!(b.phase,BattlePhase::BagMenu));
            assert_eq!(b.bag_state.pocket,if counter<102 {0}else if counter<204 {4}else{1});
            assert_eq!(b.bag_state.menu.is_some(),counter>=306);
        }
    }
    assert!(b.old_man_throw_pending);assert_eq!(b.bag,saved);
    for _ in 0..300 {b.update(&d,&c,&input);if b.ball_anim.is_some(){break;}}
    assert!(b.ball_anim.is_some());
    assert_eq!((b.rng.state(),b.rng.calls()),initial_rng,"guaranteed tutorial catch has no catch/AI rolls");
    assert_eq!(b.player.moves[0].1,35);assert_eq!(b.player.hp,b.player.max_hp);
}
#[test]
fn old_man_tutorial_autonomous_catch_has_no_dex_nickname_delivery_or_party_changes() {
    let (d,c,mut b)=board();let mut party=b.party.clone();let saved_party=serde_json::to_value(&party).unwrap();let mut bag=b.bag.clone();let saved_bag=bag.clone();
    let input=InputState::new();let mut bag_seen=false;let mut caught_line=false;
    for _ in 0..4000 {
        b.update(&d,&c,&input);
        bag_seen|=matches!(b.phase,BattlePhase::BagMenu);
        caught_line|=b.message.join(" ").contains("was caught!");
        assert!(b.caught.is_none() && b.dex_info.is_none() && !b.caught_delivery_pending());
        assert!(!matches!(b.phase,BattlePhase::MoveSelect|BattlePhase::NicknameAsk{..}|BattlePhase::CaughtNaming));
        if b.is_over(){break;}
    }
    assert!(bag_seen&&caught_line&&b.old_man_caught);
    let (_,rest)=b.old_man_caught_ball.expect("caught ball persists until exit fade");
    assert!(rest.ball.is_some());assert_eq!(rest.mon_scale,0.0);assert_eq!(b.outcome,Some(BattleOutcome::Caught));assert_eq!(b.outcome.unwrap().code(),7);
    assert!(!b.take_capture_stat_request());b.finish(&mut party,&mut bag);
    assert_eq!(serde_json::to_value(&party).unwrap(),saved_party);assert_eq!(bag,saved_bag);
}
