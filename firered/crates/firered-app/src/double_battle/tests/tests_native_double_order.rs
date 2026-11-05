use super::*;

fn board() -> DoubleBattle {
    let d = Pokedex::load();
    let mons: Vec<_> = [13, 7, 27, 35].into_iter().map(|speed| {
        let mut mon = Mon::new(&d, "MAGIKARP", 30, &["FOCUS_PUNCH", "SPLASH"]);
        mon.speed = speed; mon.hp = 5000; mon.max_hp = 5000; mon.ability = None;
        mon
    }).collect();
    let mut b = DoubleBattle::new_trainer(&d, &mons[..2], "YOUNG_COUPLE_GIA_JES",
        "GIA & JES", 20, mons[2..].to_vec(), 0);
    b.trainer_items = Default::default(); b.phase = DPhase::Choose { slot: 0 };
    b.rng = EncounterRng::new(0);
    b
}

fn actions() -> [Action; 4] {
    // The planner's storage order differs from native battler id order.
    [(Side::Player, 0), (Side::Player, 1), (Side::Enemy, 0), (Side::Enemy, 1)]
        .map(|(side, slot)| Action { side, slot, move_name: "SPLASH".into(),
            target_side: side, target: slot, is_switch: false, is_item: false, item: None })
}

fn ids(actions: &[Action; 4], order: [usize; 4]) -> [usize; 4] {
    order.map(|i| battler_index(actions[i].side, actions[i].slot))
}

#[test]
fn native_double_order_shared_claw_threshold_and_six_pair_coins() {
    let d = Pokedex::load(); let mut b = board(); let actions = actions();
    for battler in b.player.iter_mut().chain(b.enemy.iter_mut()) {
        battler.mon.held_item = Some("QUICK_CLAW".into());
    }
    for (draw, active) in [(13106, true), (13107, false), (65535, false)] {
        b.random_turn_number = draw;
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            assert_eq!(b.turn_order_speed(side, slot), if active {u32::MAX} else {b.eff_speed(side, slot)});
        }
    }
    // Native id-seeded pair trace (0,1),(0,2),(0,3),(1,2),(1,3),(2,3),
    // swapping the current occupants on each odd Random() & 1.
    for (seed, want, state) in [(0, [2,3,1,0], 0xb6a8fde7),
        (1, [1,2,3,0], 0xec158210), (2, [3,2,1,0], 0x21820639),
        (19, [3,0,1,2], 0xadb6ccf2)] {
        b.random_turn_number = 13106; b.rng = EncounterRng::new(seed);
        let order = b.action_order(&d, &actions);
        assert_eq!(ids(&actions, order), want, "seed {seed}");
        assert_eq!((b.rng.calls(), b.rng.state()), (6, state));
    }
    b.random_turn_number = 13107; b.rng = EncounterRng::new(0);
    let order = b.action_order(&d, &actions);
    assert_eq!(ids(&actions, order), [3,1,0,2]);
    assert_eq!(b.rng.calls(), 0, "distinct speeds draw no jitter or coins");
}

#[test]
fn native_double_order_items_switches_and_priority_use_native_ids() {
    let d = Pokedex::load(); let mut b = board(); let mut actions = actions();
    // Item/switch actions precede even a high-priority fast move.
    actions[2].is_switch = true; actions[1].is_item = true;
    actions[0].move_name = "QUICK_ATTACK".into();
    let order = b.action_order(&d, &actions);
    assert_eq!(ids(&actions, order), [1,2,0,3]); assert_eq!(b.rng.calls(), 0);
    assert_eq!(b.turn_priority, [1,0,0,0]);
    // Input storage order must not replace the ROM's native id order.
    actions.reverse();
    let order = b.action_order(&d, &actions);
    assert_eq!(ids(&actions, order), [1,2,0,3]); assert_eq!(b.rng.calls(), 0);
    for action in &mut actions {action.is_item = true;}
    let order = b.action_order(&d, &actions);
    assert_eq!(ids(&actions, order), [0,1,2,3]); assert_eq!(b.rng.calls(), 0);
    assert_eq!(b.turn_priority, [0;4]);
}

#[test]
fn native_double_order_residuals_reuse_draw_include_faints_and_current_items() {
    let mut b = board();
    for battler in b.player.iter_mut().chain(b.enemy.iter_mut()) {
        battler.mon.held_item = Some("QUICK_CLAW".into());
    }
    b.enemy[0].mon.hp = 0; b.random_turn_number = 13106;
    assert_eq!(b.endturn_order().into_iter().map(|(side,slot)|battler_index(side,slot)).collect::<Vec<_>>(), [2,3,1,0]);
    assert_eq!((b.rng.calls(), b.rng.state()), (6, 0xb6a8fde7));
    assert_eq!(b.random_turn_number, 13106);
    b.enemy[1].mon.held_item = None;
    let mut expected = b.rng.clone(); for _ in 0..3 {expected.next(2);}
    let order = b.endturn_order();
    assert_eq!(order.last(), Some(&(Side::Enemy,1)), "losing the claw loses UINT_MAX this same turn");
    assert_eq!((b.rng.calls(), b.rng.state()), (expected.calls(), expected.state()));
    assert_eq!(b.random_turn_number, 13106, "residual order never redraws the turn value");
}

#[test]
fn native_double_order_rampage_ticks_only_at_turn_end_and_confuses_once() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut durations = [false;2];
    for name in ["THRASH", "PETAL_DANCE", "OUTRAGE"] {
        for side in [Side::Player, Side::Enemy] {for slot in 0..2 {for seed in 0..16 {
            let mut b = board(); b.rng = EncounterRng::new(seed);
            let action = Action {side, slot, move_name:name.into(), target_side:side.other(),
                target:0, is_switch:false, is_item:false, item:None};
            b.battler_mut(side,slot).mon.moves = vec![(name.into(),20)];
            b.battler_mut(side,slot).stages.accuracy = 6;
            b.execute_action(&d,&c,&action);
            let count = b.battler(side,slot).rampage_left;
            assert!((2..=3).contains(&count), "{name}/{side:?}/{slot}/{seed}");
            durations[(count-2) as usize] = true;
            b.ent_thrash(side,slot);
            for remaining in (1..count).rev() {
                assert_eq!(b.battler(side,slot).rampage_left,remaining);
                assert_eq!(b.battler(side,slot).confusion,0);
                b.execute_action(&d,&c,&action);
                assert_eq!(b.battler(side,slot).rampage_left,remaining,"execution never decrements");
                let mut expected=b.rng.clone(); let confusion=if remaining==1 {2+expected.next(4) as u8} else {0};
                b.ent_thrash(side,slot);
                assert_eq!(b.battler(side,slot).confusion,confusion);
                assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
            }
            assert!(b.battler(side,slot).locked_action.is_none());
            assert_eq!(b.messages.iter().filter(|m|m.contains("confused due to fatigue")).count(),1);
        }}}}
    assert_eq!(durations,[true,true]);
    for gate in 0..3 {
        let mut b=board();let actor=&mut b.player[0];actor.rampage_left=1;
        actor.locked_action=Some(actions()[0].clone());
        if gate==0 {actor.mon.ability=Some("OWN_TEMPO".into());}
        if gate==1 {actor.confusion=3;}
        if gate==2 {actor.couldnt_move=true;}
        let rng=b.rng.clone();b.ent_thrash(Side::Player,0);
        assert_eq!(b.player[0].rampage_left,0);assert!(b.player[0].locked_action.is_none());
        assert_eq!(b.player[0].confusion,if gate==1 {3} else {0});
        assert_eq!((b.rng.state(),b.rng.calls()),(rng.state(),rng.calls()));
        assert!(!b.messages.iter().any(|m|m.contains("confused due to fatigue")));
    }
}

#[test]
fn native_double_order_runtime_draw_precedes_ai_and_focus_continuation() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for seed in 0..32 {
        let mut b = board(); b.rng = EncounterRng::new(seed);
        let mut expected = b.rng.clone(); let draw = expected.next(65536);
        // The current independent enemy_action controller draws a target
        // and its scoring value for each one-move choice. Ordering adds no
        // coins because these four speeds are distinct.
        for _ in 0..2 {expected.next(2); expected.next(8);}
        b.choose_action(&d, &c, 0, "FOCUS_PUNCH", 0);
        assert_eq!(b.rng.calls(), 0, "the first pending player choice does not commit a turn");
        b.choose_action(&d, &c, 1, "FOCUS_PUNCH", 0);
        assert_eq!(u32::from(b.random_turn_number), draw);
        assert_eq!((b.rng.state(),b.rng.calls()), (expected.state(),expected.calls()));
        assert_eq!(b.last_order, [3,1,0,2]); assert!(b.pending_turn.is_some());
        assert_eq!(b.focus_events.len(),4);
        let before = b.random_turn_number;
        // Resume the saved actions directly after the preparation barrier;
        // existing UI tests cover the controllers completing that barrier.
        let turn = b.pending_turn.take().unwrap(); b.focus_events.clear();
        b.continue_turn(&d,&c,turn.actions,turn.order,turn.next);
        assert_eq!(b.random_turn_number, before);
    }
}
fn rampage_action(side: Side, slot: usize, name: &str) -> Action {
    Action {side,slot,move_name:name.into(),target_side:side.other(),target:0,
        is_switch:false,is_item:false,item:None}
}

#[test]
fn native_rampage_hit_effect_roll_order_substitutes_ko_and_continuations() {
    let d=Pokedex::load();let c=TypeChart::load();let mut durations=[false;2];
    for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {for side in [Side::Player,Side::Enemy] {
        for slot in 0..2 {for guard in 0..6 {for locked in [false,true] {for seed in 0..8 {
            let mut b=board();let action=rampage_action(side,slot,name);let mv=d.move_(name).unwrap();
            b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
            b.battler_mut(side,slot).stages.accuracy=6;
            if locked {let actor=b.battler_mut(side,slot);actor.rampage_left=2;actor.locked_action=Some(action.clone());}
            if guard==1 {b.battler_mut(side.other(),0).sub_hp=20;}
            if guard==2 {b.battler_mut(side,slot).sub_hp=20;}
            if guard==3 || guard==5 {b.battler_mut(side.other(),0).mon.hp=1;}
            if guard==4 {
                b.battler_mut(side.other(),0).mon.held_item=Some("FOCUS_BAND".into());
                b.battler_mut(side,slot).mon.held_item=Some("KINGS_ROCK".into());
            }
            if guard==5 {b.battler_mut(side.other(),0).destiny_bond=true;}
            b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
            expected.next(100);expected.next(65536);expected.next(16);
            if guard==4 {expected.next(100);}
            expected.next(100); // seteffectwithchance, even with effect byte zero on continuation
            let turns=if locked {2} else {2+expected.next(2) as u8};
            if guard==4 {expected.next(100);} // King's Rock is a later move-end item hook
            assert!(b.strike(&d,&c,&action,side.other(),0,mv,false));
            assert_eq!(b.battler(side,slot).rampage_left,turns,"{name}/{side:?}/{slot}/{guard}/{locked}/{seed}");
            assert!(b.battler(side,slot).locked_action.is_some());
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
            if !locked {durations[(turns-2) as usize]=true;}
            if guard==5 {assert_eq!(b.battler(side,slot).mon.hp,0,"duration effect precedes Destiny Bond");}
            if guard==3 {assert_eq!(b.battler(side.other(),0).mon.hp,0,"a target KO still initializes user effect");}
            assert!(!b.messages.iter().any(|m|m.contains("thrashing about")),"no invented rampage-start page");
        }}}}}}
    assert_eq!(durations,[true,true]);
}

#[test]
fn native_rampage_no_effect_hits_spend_script_rolls_without_starting_lock() {
    let d=Pokedex::load();let c=TypeChart::load();
    for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {for locked in [false,true] {for ghost in [false,true] {
        if ghost && name!="THRASH" {continue;}
        for seed in 0..16 {
            let mut b=board();let action=rampage_action(Side::Player,0,name);let mv=d.move_(name).unwrap();
            b.player[0].stages.accuracy=6;
            b.enemy[0].mon.type_ids=vec![d.type_id(if ghost {"TYPE_GHOST"} else {"TYPE_NORMAL"}).unwrap()];
            b.enemy[0].mon.ability=if ghost {None} else {Some("WONDER_GUARD".into())};
            b.enemy[0].mon.held_item=Some("FOCUS_BAND".into());
            if locked {b.player[0].rampage_left=2;b.player[0].locked_action=Some(action.clone());}
            b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
            expected.next(100);expected.next(65536);expected.next(16);expected.next(100);expected.next(100);
            assert!(!b.strike(&d,&c,&action,Side::Enemy,0,mv,false));
            assert_eq!(b.enemy[0].mon.hp,5000);
            assert_eq!(b.player[0].rampage_left,if locked {2} else {0});
            assert_eq!(b.player[0].locked_action.is_some(),locked);
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
            assert!(!b.messages.iter().any(|m|m.contains("critical hit")));
            assert!(b.messages.iter().any(|m|m.contains(if ghost {"doesn't affect"} else {"WONDER GUARD"})));
        }
    }}}
}

#[test]
fn native_rampage_miss_protect_and_semi_invulnerability_never_start_lock() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {
        for locked in [false,true] {for guard in 0..3 {
            let mut b=board();let action=rampage_action(side,slot,name);
            b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
            if locked {let actor=b.battler_mut(side,slot);actor.rampage_left=2;actor.locked_action=Some(action.clone());}
            for target in 0..2 {
                let defender=b.battler_mut(side.other(),target);
                if guard==0 {defender.protected=true;}
                if guard==1 {defender.charging=true;defender.locked_action=Some(rampage_action(side.other(),target,"FLY"));}
                if guard==2 {defender.stages.evasion=6;}
            }
            if guard==2 {b.battler_mut(side,slot).stages.accuracy=-6;}
            let seed=(0..1000).find(|seed|{let mut rng=EncounterRng::new(*seed);rng.next(2);
                guard!=2 || rng.next(100)>=11}).unwrap();
            b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();expected.next(2);
            if guard==2 {expected.next(100);}
            b.execute_action(&d,&c,&action);
            assert_eq!(b.battler(side,slot).mon.moves[0].1,19,"miss path always bills one PP");
            assert_eq!(b.battler(side,slot).rampage_left,if locked && guard!=0 {2} else {0});
            assert_eq!(b.battler(side,slot).locked_action.is_some(),locked && guard!=0);
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
            assert_eq!((b.battler(side.other(),0).mon.hp,b.battler(side.other(),1).mon.hp),(5000,5000));
        }}
    }}}
}

#[test]
fn native_rampage_pressure_bills_actual_random_target_on_first_hit_and_misses() {
    let d=Pokedex::load();let c=TypeChart::load();let mut picked=[false;2];
    for guard in 0..3 {for locked in [false,true] {for seed in 0..32 {
        let mut b=board();let mut action=rampage_action(Side::Player,0,"THRASH");action.target=1;
        b.player[0].mon.moves=vec![("THRASH".into(),20)];b.player[0].stages.accuracy=6;
        b.enemy[0].mon.ability=Some("PRESSURE".into());
        if locked {b.player[0].rampage_left=2;b.player[0].locked_action=Some(action.clone());}
        if guard==1 {for defender in &mut b.enemy {defender.protected=true;}}
        if guard==2 {b.player[0].stages.accuracy=-6;for defender in &mut b.enemy {defender.stages.evasion=6;}}
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();let target=if expected.next(2)!=0 {0} else {1};
        picked[target]=true;
        let hit=guard==0 || (guard==2 && expected.next(100)<11);
        let cost=if locked && hit {0} else if target==0 {2} else {1};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.player[0].mon.moves[0].1,20-cost,"guard {guard} locked {locked} seed {seed} target {target}");
    }}}
    assert_eq!(picked,[true,true]);
}

#[test]
fn native_rampage_called_mirror_move_never_bills_the_copied_move_slot() {
    let d=Pokedex::load();let c=TypeChart::load();
    for name in ["THRASH","PETAL_DANCE","OUTRAGE"] {for side in [Side::Player,Side::Enemy] {
        for slot in 0..2 {for protected in [false,true] {for seed in 0..8 {
            let mut b=board();let actor=b.battler_mut(side,slot);
            actor.mon.moves=vec![("MIRROR_MOVE".into(),20),(name.into(),20)];
            actor.party_moves=actor.mon.moves.clone();actor.stages.accuracy=6;
            b.mirror_move.last[battler_index(side,slot)]=Some(name.into());
            for target in 0..2 {
                let defender=b.battler_mut(side.other(),target);
                defender.protected=protected;
            }
            b.rng=EncounterRng::new(seed);
            let action=rampage_action(side,slot,"MIRROR_MOVE");
            b.execute_action(&d,&c,&action);
            let actor=b.battler(side,slot);
            assert_eq!(actor.mon.moves,[("MIRROR_MOVE".into(),19),(name.into(),20)]);
            assert_eq!(actor.party_moves,actor.mon.moves);
            assert_eq!(actor.rampage_left>0,!protected);
            assert_eq!(actor.locked_action.is_some(),!protected);
            assert!(!b.rampage_pp_allowed,"execution channel must not leak into a later action");
        }}}}
    }
}
