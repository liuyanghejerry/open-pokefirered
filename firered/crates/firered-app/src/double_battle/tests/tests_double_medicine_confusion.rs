use super::*;

fn board(d: &Pokedex) -> DoubleBattle {
    let mut party: Vec<_> = ["SNORLAX", "RATTATA", "PIDGEY", "SQUIRTLE"].into_iter()
        .map(|name| Mon::new(d, name, 40, &["SPLASH"])).collect();
    for mon in &mut party { mon.hp = 1000; mon.max_hp = 1000; mon.ability = None; }
    let mut b = DoubleBattle::new_trainer(d, &party, "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20,
        vec![party[2].clone(), party[3].clone()], 13);
    settle_intro(&mut b, d, &TypeChart::load());
    b.trainer_items = crate::battle::TrainerItems::from_names(&[]);
    b.bag = firered_data::Bag::default();
    for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) { mon.mon.ability = None; }
    b
}

#[test]
fn double_medicine_confusion_active_cures_preserve_independent_conditions() {
    let d = Pokedex::load();
    for slot in 0..2 {
        for (status, specific) in [(StatusCondition::Poison, "ANTIDOTE"), (StatusCondition::Burn, "BURN_HEAL"),
            (StatusCondition::Paralysis, "PARALYZE_HEAL"), (StatusCondition::Sleep(3), "AWAKENING"),
            (StatusCondition::Freeze, "ICE_HEAL")] {
            for item in ["PERSIM_BERRY", specific, "FULL_HEAL", "FULL_RESTORE", "LUM_BERRY"] {
                let mut b = board(&d); let idx = b.slot_party_index[slot];
                b.player[slot].status = status; b.player[slot].confusion = 4;
                b.player[slot].toxic = u8::from(status == StatusCondition::Poison) * 3;
                b.player[slot].nightmare = matches!(status, StatusCondition::Sleep(_));
                // The live mirror, not this deliberately stale row, is the medicine's input.
                b.player_party[idx].status = None;
                b.bag.add(item, 2); let rng = (b.rng.state(), b.rng.calls());
                b.give_item_to_party(&d, item, idx);
                let primary = if item == "PERSIM_BERRY" { status } else { StatusCondition::None };
                assert_eq!(b.player[slot].status, primary, "{slot}/{status:?}/{item}");
                assert_eq!(b.player[slot].confusion, if item == specific { 4 } else { 0 });
                assert_eq!(b.player_party[idx].status.unwrap_or(StatusCondition::None), primary);
                assert_eq!(b.player[slot].mon.status, Some(primary));
                assert_eq!(b.bag.count(item), 1); assert_eq!(b.used_item.as_deref(), Some(item));
                assert_eq!((b.rng.state(), b.rng.calls()), rng, "medicine introduces no RNG");
                assert_eq!(b.player[slot].toxic, if item == "PERSIM_BERRY" && status == StatusCondition::Poison { 3 } else { 0 });
                assert_eq!(b.player[slot].nightmare, item == "PERSIM_BERRY" && matches!(status, StatusCondition::Sleep(_)));
                assert_eq!((b.player[1-slot].status, b.player[1-slot].confusion), (StatusCondition::None, 0));
            }
        }
    }
}

#[test]
fn double_medicine_confusion_full_hp_refusals_and_bench_targets() {
    let d = Pokedex::load();
    for slot in 0..2 { for item in ["PERSIM_BERRY", "FULL_HEAL", "FULL_RESTORE", "LUM_BERRY"] {
        let mut b = board(&d); let idx = b.slot_party_index[slot];
        b.player[slot].confusion = 4; b.bag.add(item, 1); b.give_item_to_party(&d, item, idx);
        assert_eq!((b.player[slot].status, b.player[slot].confusion), (StatusCondition::None, 0));
        assert_eq!(b.player[slot].mon.hp, 1000); assert_eq!(b.bag.count(item), 0);
        b.sync_party_row_from_live(idx); assert_eq!(b.player_party[idx].status, Some(StatusCondition::None));
    }}
    for item in ["FULL_HEAL", "FULL_RESTORE", "LUM_BERRY", "PERSIM_BERRY"] {
        let mut b = board(&d); b.bag.add(item, 1);
        b.give_item_to_party(&d, item, b.slot_party_index[0]);
        assert_eq!(b.bag.count(item), 1, "Some(None) in a synchronized healthy party row is not an ailment: {item}");
        assert!(b.used_item.is_none()); assert!(b.bench_msg.is_some());
    }
    let mut b = board(&d); b.player[0].confusion = 4; b.bag.add("ANTIDOTE", 1);
    b.give_item_to_party(&d, "ANTIDOTE", b.slot_party_index[0]);
    assert_eq!(b.bag.count("ANTIDOTE"), 1); assert_eq!(b.player[0].confusion, 4);
    assert!(b.used_item.is_none()); assert!(b.bench_msg.is_some());
    b.player[0].status = StatusCondition::Poison;
    b.give_item_to_party(&d, "FULL_HEAL", b.slot_party_index[0]); // missing inventory
    assert_eq!((b.player[0].status, b.player[0].confusion), (StatusCondition::Poison, 4));
    b.player[1].status = StatusCondition::Burn; b.player[1].confusion = 3;
    b.player_party[2].status = Some(StatusCondition::Poison); b.bag.add("FULL_HEAL", 1);
    b.give_item_to_party(&d, "FULL_HEAL", 2);
    assert_eq!(b.player_party[2].status, None);
    assert_eq!((b.player[0].status, b.player[0].confusion), (StatusCondition::Poison, 4));
    assert_eq!((b.player[1].status, b.player[1].confusion), (StatusCondition::Burn, 3));
    b.used_item = None; b.bag.add("PERSIM_BERRY", 1); b.give_item_to_party(&d, "PERSIM_BERRY", 2);
    assert_eq!(b.bag.count("PERSIM_BERRY"), 1); assert!(b.used_item.is_none(), "bench records never contain volatile confusion");
}

#[test]
fn double_medicine_confusion_uses_party_mapping_after_replacement() {
    let d = Pokedex::load(); let mut b = board(&d);
    b.slot_party_index[1] = 2;
    b.player[1] = DoubleBattler::new(b.player_party[2].clone());
    b.player[1].status = StatusCondition::Poison; b.player[1].confusion = 4;
    let old_row = b.player_party[1].status;
    b.player[0].confusion = 3; b.bag.add("PERSIM_BERRY", 1);
    b.give_item_to_party(&d, "PERSIM_BERRY", 2);
    assert_eq!((b.player[1].status, b.player[1].confusion), (StatusCondition::Poison, 0));
    assert_eq!(b.player[0].confusion, 3);
    assert_eq!(b.player_party[2].status, Some(StatusCondition::Poison));
    assert_eq!(b.player_party[1].status, old_row, "former slot occupant is untouched");
}

#[test]
fn double_medicine_confusion_trainer_decision_flags_and_effects() {
    let d = Pokedex::load();
    for slot in 0..2 { for poison in [false, true] { for item in ["FULL_HEAL", "PERSIM_BERRY", "ANTIDOTE", "FULL_RESTORE"] {
        let mut b = board(&d); b.enemy[slot].confusion = 4;
        b.enemy[slot].status = if poison { StatusCondition::Poison } else { StatusCondition::None };
        b.enemy[slot].toxic = if poison { 3 } else { 0 };
        if item == "FULL_RESTORE" { b.enemy[slot].mon.hp = 100; }
        b.trainer_items = crate::battle::TrainerItems::from_names(&[item]);
        let rng = (b.rng.state(), b.rng.calls());
        let choice = b.pick_enemy_item(slot);
        if item == "ANTIDOTE" && !poison { assert!(choice.is_none()); continue; }
        let (index, kind, flags) = choice.expect("confusion alone is a cure-condition trigger");
        let expected = if item == "FULL_RESTORE" { 0 } else {
            (if poison && item != "PERSIM_BERRY" { crate::battle::ai_item_flags::POISON } else { 0 })
            | (if item != "ANTIDOTE" { crate::battle::ai_item_flags::CONFUSION } else { 0 })
        };
        assert_eq!(flags, expected); b.trainer_items.spend(index);
        b.apply_enemy_item(slot, item, kind, flags);
        assert_eq!(b.enemy[slot].status, if item == "PERSIM_BERRY" && poison { StatusCondition::Poison } else { StatusCondition::None });
        assert_eq!(b.enemy[slot].confusion, if item == "ANTIDOTE" { 4 } else { 0 });
        assert_eq!(b.enemy[slot].toxic, if item == "PERSIM_BERRY" && poison { 3 } else { 0 });
        assert_eq!((b.enemy[1-slot].status, b.enemy[1-slot].confusion), (StatusCondition::None, 0));
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
        assert!(b.messages.iter().any(|m| m.contains("used"))); assert_eq!(b.trainer_items.len(), 0);
    }}}
}


#[test]
fn double_flutes_colored_reusable_partner_and_bench_targets() {
    let d = Pokedex::load();
    for slot in 0..2 { for item in ["BLUE_FLUTE", "YELLOW_FLUTE", "RED_FLUTE"] {
        let mut b = board(&d); let idx = b.slot_party_index[slot]; b.bag.add(item, 1);
        b.player[slot].status = if item == "BLUE_FLUTE" { StatusCondition::Sleep(3) } else { StatusCondition::Burn };
        b.player[slot].confusion = 4; b.player[slot].infatuated = true;
        b.player[slot].infatuated_by = Some((Side::Enemy, 1));
        for _ in 0..2 {
            b.give_item_to_party(&d, item, idx);
            assert_eq!(b.player[slot].status, if item == "BLUE_FLUTE" { StatusCondition::None } else { StatusCondition::Burn });
            assert_eq!(b.player[slot].confusion, if item == "YELLOW_FLUTE" { 0 } else { 4 });
            assert_eq!(b.player[slot].infatuated, item != "RED_FLUTE");
            assert_eq!(b.player[slot].infatuated_by, if item == "RED_FLUTE" { None } else { Some((Side::Enemy, 1)) });
            assert_eq!(b.bag.count(item), 1); assert_eq!(b.used_item.as_deref(), Some(item));
            assert!(b.take_sfx_requests().iter().any(|s| s.id == firered_data::sfx::SE_GLASS_FLUTE));
            if item == "BLUE_FLUTE" { b.player[slot].status = StatusCondition::Sleep(2); }
            if item == "YELLOW_FLUTE" { b.player[slot].confusion = 3; }
            if item == "RED_FLUTE" { b.player[slot].infatuated = true; }
        }
        b.used_item = None; b.player_party[2].status = Some(StatusCondition::Sleep(2));
        b.give_item_to_party(&d, item, 2);
        assert_eq!(b.player_party[2].status, if item == "BLUE_FLUTE" { None } else { Some(StatusCondition::Sleep(2)) });
        assert_eq!(b.used_item.is_some(), item == "BLUE_FLUTE"); assert_eq!(b.bag.count(item), 1);
    }}
}
#[test]
fn double_flutes_script_bag_exit_defers_sweep_and_following_actions() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for actor in 0..2 {
        let mut b = board(&d); b.player_name = "LEAF".into(); b.bag.add("POKE_FLUTE",1);
        b.player[actor].status = StatusCondition::Sleep(3); b.player[actor].confusion = 4;
        if actor == 1 { b.choose_action(&d,&c,0,"SPLASH",0); }
        tap(&mut b,&d,&c,GbButton::Right); tap(&mut b,&d,&c,GbButton::A);
        for _ in 0..4 {tap(&mut b,&d,&c,GbButton::Right);}
        tap(&mut b,&d,&c,GbButton::A); tap(&mut b,&d,&c,GbButton::A);
        assert!(b.bag_state.is_none()); assert_eq!(b.bag.count("POKE_FLUTE"),1);
        if actor == 0 {
            assert_eq!(b.player[actor].status,StatusCondition::Sleep(3), "no sweep during selection");
            assert!(b.flute_script.is_none()); b.choose_action(&d,&c,1,"SPLASH",0);
        }
        assert!(b.flute_script.is_some()); assert_eq!(b.player[actor].status,StatusCondition::None);
        let rng = (b.rng.state(),b.rng.calls()); let pp:Vec<_> = b.player.iter().chain(b.enemy.iter()).map(|v|v.mon.moves[0].1).collect();
        let mut heard = false; let mut ended = false;
        for _ in 0..2000 {
            tap(&mut b,&d,&c,GbButton::A);
            heard |= b.take_sfx_requests().iter().any(|s|s.id == firered_data::sfx::MUS_POKE_FLUTE);
            if b.flute_script.is_none() {ended = true;break;}
            assert_eq!((b.rng.state(),b.rng.calls()),rng);
            assert_eq!(b.player.iter().chain(b.enemy.iter()).map(|v|v.mon.moves[0].1).collect::<Vec<_>>(),pp);
            assert!(!b.page());
        }
        assert!(heard && ended); assert!(b.pending_turn.is_none());
        assert_eq!(b.bag.count("POKE_FLUTE"),1); assert_eq!(b.player[actor].confusion,4);
        assert_eq!(b.player[actor].mon.moves[0].1,pp[actor]);
        assert!(b.enemy.iter().all(|e|e.mon.moves[0].1 < 40));
    }
}
#[test]
fn double_flutes_script_waits_for_preceding_switch_message_before_sweep() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board(&d);
    b.player[1].status = StatusCondition::Sleep(3); b.bag.add("POKE_FLUTE",1);
    b.choose_switch(&d,&c,0,2); b.commit_item_action(&d,&c,1,"POKE_FLUTE");
    assert!(b.pending_turn.is_some()); assert!(b.flute_script.is_none());
    assert_eq!(b.player[1].status,StatusCondition::Sleep(3));
    assert!(b.messages.iter().any(|m|m.starts_with("Go! ")), "the switch controller owns its original SWITCHINMON page");
    for _ in 0..20 { if b.flute_script.is_some() {break;} b.page(); }
    assert!(b.flute_script.is_some()); assert_eq!(b.player[1].status,StatusCondition::None);
    assert!(b.messages.first().is_some_and(|s|s.contains("POKé FLUTE")));
    assert_eq!(b.bag.count("POKE_FLUTE"),1);
}
#[test]
fn double_flutes_poke_preserves_other_ailments_and_wakes_both_benches() {
    let d = Pokedex::load();
    for status in [StatusCondition::Poison, StatusCondition::Burn, StatusCondition::Paralysis,
        StatusCondition::Freeze, StatusCondition::Sleep(3), StatusCondition::None] {
        let mut b = board(&d);
        for battler in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            battler.status = status; battler.confusion = 4; battler.infatuated = true; battler.toxic = 3; battler.nightmare = true;
        }
        b.player_party[2].status = Some(StatusCondition::Sleep(3));
        let mut bench = b.player_party[2].clone(); bench.status = Some(StatusCondition::Sleep(2));
        let mut proof = Mon::new(&d, "MR_MIME", 30, &["SPLASH"]); proof.status = Some(StatusCondition::Sleep(3));
        let mut egg = bench.clone(); egg.is_egg = true;
        b.admit_test_enemy_bench(vec![bench, proof, egg]);
        let rng = (b.rng.state(), b.rng.calls());
        assert!(b.play_poke_flute().contains("awoke"));
        for battler in b.player.iter().chain(b.enemy.iter()) {
            assert_eq!(battler.status, if matches!(status, StatusCondition::Sleep(_)) { StatusCondition::None } else { status });
            assert_eq!((battler.confusion, battler.infatuated, battler.toxic, battler.nightmare), (4, true, 3, false));
        }
        assert_eq!(b.enemy_bench[0].status, None);
        assert_eq!(b.enemy_bench[1].status, Some(StatusCondition::Sleep(3)));
        assert_eq!(b.enemy_bench[2].status, Some(StatusCondition::Sleep(2)));
        assert_eq!((b.rng.state(), b.rng.calls()), rng);
    }
    let mut b = board(&d); b.enemy[0].status = StatusCondition::Sleep(3);
    assert!(b.play_poke_flute().contains("catchy")); assert_eq!(b.enemy[0].status, StatusCondition::None);
    b.player[0].status = StatusCondition::Sleep(3); b.player[0].mon.ability = Some("SOUNDPROOF".into());
    b.player[0].nightmare = true; b.bag.add("POKE_FLUTE", 1); b.use_battle_item(&d, 0, "POKE_FLUTE");
    assert_eq!(b.bag.count("POKE_FLUTE"), 1); assert!(b.player[0].nightmare); assert_eq!(b.player[0].status, StatusCondition::Sleep(3));
    assert_eq!(b.used_item.as_deref(), Some("POKE_FLUTE"));
}

fn tap(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, button: GbButton) {
    let mut input = InputState::new(); input.begin_frame(); input.press(button); b.update_ui(d, c, &input);
}

#[test]
fn double_flutes_colored_bag_ui_spends_user_action_once() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for actor in 0..2 { for item in ["BLUE_FLUTE", "YELLOW_FLUTE", "RED_FLUTE"] {
        let partner = 1 - actor; let mut b = board(&d); b.bag.add(item, 1);
        b.player[actor].confusion = 4;
        b.player[partner].status = if item == "BLUE_FLUTE" { StatusCondition::Sleep(3) } else { StatusCondition::Burn };
        b.player[partner].confusion = 3; b.player[partner].infatuated = true;
        if actor == 1 { b.choose_action(&d, &c, 0, "SPLASH", 0); }
        tap(&mut b, &d, &c, GbButton::Right); tap(&mut b, &d, &c, GbButton::A);
        assert!(b.bag_state.is_some());
        tap(&mut b, &d, &c, GbButton::A); tap(&mut b, &d, &c, GbButton::A);
        assert_eq!(b.item_picking.as_deref(), Some(item));
        if partner == 1 { tap(&mut b, &d, &c, GbButton::Down); }
        tap(&mut b, &d, &c, GbButton::A);
        assert_eq!(b.bag.count(item), 1); assert_eq!(b.player[actor].confusion, 4);
        assert_eq!(b.player[partner].status, if item == "BLUE_FLUTE" { StatusCondition::None } else { StatusCondition::Burn });
        assert_eq!(b.player[partner].confusion, if item == "YELLOW_FLUTE" { 0 } else { 3 });
        assert_eq!(b.player[partner].infatuated, item != "RED_FLUTE");
        tap(&mut b, &d, &c, GbButton::B);
        if actor == 0 {
            assert!(b.pending[0].as_ref().is_some_and(|a| a.is_item && a.move_name == item));
            b.choose_action(&d, &c, 1, "SPLASH", 0);
        }
        assert!(matches!(b.phase, DPhase::Resolve)); assert_eq!(b.bag.count(item), 1);
        assert_eq!(b.player[actor].confusion, 4);
    }}
}
#[test]
fn double_medicine_confusion_bag_ui_partner_target_spends_only_user_action() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for actor in 0..2 {
        let partner = 1 - actor; let mut b = board(&d);
        b.player[actor].confusion = 4; b.player[partner].confusion = 3;
        b.player[partner].status = StatusCondition::Burn; b.bag.add("PERSIM_BERRY", 2);
        if actor == 1 { b.choose_action(&d, &c, 0, "SPLASH", 0); }
        tap(&mut b, &d, &c, GbButton::Right); tap(&mut b, &d, &c, GbButton::A);
        assert!(b.bag_state.is_some());
        for _ in 0..3 { tap(&mut b, &d, &c, GbButton::Right); }
        assert_eq!(b.bag_state.as_ref().unwrap().pocket, 3);
        tap(&mut b, &d, &c, GbButton::A); tap(&mut b, &d, &c, GbButton::A);
        assert_eq!(b.item_picking.as_deref(), Some("PERSIM_BERRY"));
        if partner == 1 { tap(&mut b, &d, &c, GbButton::Down); }
        tap(&mut b, &d, &c, GbButton::A);
        assert_eq!((b.player[partner].status, b.player[partner].confusion), (StatusCondition::Burn, 0));
        assert_eq!(b.player[actor].confusion, 4); assert_eq!(b.bag.count("PERSIM_BERRY"), 1);
        assert!(b.item_picking.is_none());
        tap(&mut b, &d, &c, GbButton::B);
        if actor == 0 {
            assert!(b.pending[0].as_ref().is_some_and(|a| a.is_item && a.move_name == "PERSIM_BERRY"));
            assert!(matches!(b.phase, DPhase::Choose { slot: 1 }));
            b.choose_action(&d, &c, 1, "SPLASH", 0);
        }
        assert!(matches!(b.phase, DPhase::Resolve));
        assert_eq!(b.player[actor].confusion, 4, "item action does not tick the user's confusion gate");
        assert_eq!(b.bag.count("PERSIM_BERRY"), 1, "resolving the action never applies a second dose");
        assert_eq!((b.player[partner].status, b.player[partner].confusion), (StatusCondition::Burn, 0));
        assert_eq!(b.player[partner].mon.hp, 875, "the uncured burn still deals residual damage");
    }
}
