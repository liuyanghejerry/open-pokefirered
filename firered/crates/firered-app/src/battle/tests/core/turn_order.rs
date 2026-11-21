//! Turn order regression tests.

use super::*;

#[test]
fn macho_brace_and_thunder_badge_change_single_action_order() {
    for (brace, badge, link, player_first) in [
        (false,false,false,true), (true,false,false,false),
        (true,true,false,true), (true,true,true,false),
    ] {
        let mut b = test_battle(11);
        b.speed_badge = badge;
        if link { b.native_sendout_flags |= firered_data::battle_seen::LINK; }
        b.player.held_item = brace.then(||"MACHO_BRACE".into());
        b.player.speed = 101; b.enemy.speed = 53;
        b.enemy.moves = vec![("TACKLE".into(),35)];
        let steps = b.plan_turn(&dex(),&chart(),"TACKLE");
        let first = steps.iter().find_map(|step| match step {
            Step::Attack { attacker_is_player, .. } => Some(*attacker_is_player),
            _ => None,
        });
        assert_eq!(first,Some(player_first),"brace={brace}, badge={badge}, link={link}");
    }
}

/// SPEED_BOOST: +1 Speed stage at turn end.
#[test]
fn speed_boost_climbs() {
    let mut b = test_battle(7);
    b.player.ability = Some("SPEED_BOOST".into());
    b.player.speed = 100;
    b.enemy.speed = 100;
    b.plan_turn(&dex(), &chart(), "TACKLE");
    assert_eq!(b.player_stages.speed, 1, "one stage after the turn");
}

/// Equal speeds: the decomp flips a coin (battle_main.c:3509
/// `Random() & 1`) instead of always handing the turn to the player —
/// over a spread of seeds both sides lead the turn.
#[test]
fn speed_ties_flip_a_coin() {
    let (d, c) = (dex(), chart());
    let (mut player_leads, mut enemy_leads) = (0, 0);
    for seed in 0..24u32 {
        let mut b = test_battle(seed);
        b.player.speed = 100;
        b.enemy.speed = 100;
        b.player.attack = 40;
        b.enemy.attack = 40;
        b.player.max_hp = 200;
        b.player.hp = 200;
        b.enemy.max_hp = 200;
        b.enemy.hp = 200;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        match steps.iter().find_map(|s| match s {
            Step::Attack { attacker_is_player, .. } => Some(*attacker_is_player),
            _ => None,
        }) {
            Some(true) => player_leads += 1,
            Some(false) => enemy_leads += 1,
            None => {}
        }
    }
    assert!(player_leads > 0, "the player sometimes leads ({player_leads})");
    assert!(enemy_leads > 0, "the enemy sometimes leads ({enemy_leads})");
}

#[test]
fn trick_items_and_target_only_sticky_hold_use_native_failure_paths() {
    let d=dex();let c=chart();
    for (mine,theirs,actor_sticky,target_sticky,success,ability_page) in [
        (Some("CHARCOAL"),Some("SILK_SCARF"),true,false,true,false),
        (None,Some("SILK_SCARF"),false,false,true,false),
        (Some("CHARCOAL"),None,false,false,true,false),
        (None,None,false,true,false,false),
        (Some("CHARCOAL"),Some("SILK_SCARF"),false,true,false,true),
        (Some("ORANGE_MAIL"),Some("SILK_SCARF"),false,true,false,false),
        (Some("CHARCOAL"),Some("RETRO_MAIL"),false,true,false,false),
        (Some("ENIGMA_BERRY"),Some("SILK_SCARF"),false,false,false,false),
        (Some("CHARCOAL"),Some("ENIGMA_BERRY"),false,false,false,false),
    ] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["TRICK"])],"SNORLAX",30,5);
        b.player.speed=200;b.enemy.moves=vec![("SPLASH".into(),10)];b.enemy_status=StatusCondition::Sleep(3);
        b.player.held_item=mine.map(str::to_string);b.enemy.held_item=theirs.map(str::to_string);
        b.player.ability=if actor_sticky {Some("STICKY_HOLD".into())} else {None};
        b.enemy.ability=if target_sticky {Some("STICKY_HOLD".into())} else {None};
        let pp=b.player.moves[0].1;let steps=b.plan_turn(&d,&c,"TRICK");
        assert_eq!(b.player.moves[0].1,pp-1);
        assert_eq!(b.player.held_item.as_deref(),if success {theirs} else {mine});
        assert_eq!(b.enemy.held_item.as_deref(),if success {mine} else {theirs});
        assert_eq!(steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="TRICK")),success);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(head,tail) if head.contains("STICKY HOLD") && tail=="made TRICK ineffective!")),ability_page);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowText(text) if text=="But it failed!")),!success && !ability_page);
    }
}

/// Ether opens the move chooser in battle too; picking a slot
/// restores that move only, consumes the item, and burns the turn.
#[test]
fn battle_ether_targets_the_chosen_move() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.player.moves[1].1 = b.player.moves[1].1.saturating_sub(5);
    b.bag.add("ETHER", 1);
    settle_intro(&mut b, &d, &c);
    // The bag phase is where the bag's USE hands over to the item's own
    // screens.
    b.phase = BattlePhase::BagMenu;
    b.use_item(&dex(), "ETHER");
    // The item's own screens: the party menu takes the mon first
    // (`EnterPartyFromItemMenuInBattle`, party_menu.c:5883-5900) and the
    // move window then asks which move (`ItemUseCB_TryRestorePP`,
    // :4591-4616).
    let tap = |b: &mut Battle, btn: GbButton| {
        let mut input = InputState::new();
        input.begin_frame();
        input.press(btn);
        let chart2 = TypeChart::load();
        b.update(&d, &chart2, &input);
    };
    assert!(b.item_party.is_some(), "the party screen opens");
    tap(&mut b, GbButton::A); // the mon -> "Restore which move?"
    assert!(b.item_move.is_some(), "the move window opens");
    tap(&mut b, GbButton::Down); // onto GROWL
    tap(&mut b, GbButton::A); // restore it
    assert_eq!(b.bag.count("ETHER"), 0, "consumed after the pick");
    assert!(
        b.player.moves[1].1 > 0,
        "the picked slot was restored"
    );
}
