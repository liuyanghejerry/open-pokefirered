//! Animation regression tests.

use super::*;

#[test]
fn long_message_subpages_do_not_advance_animation_message_indices() {
    let mut b=setup();
    b.phase=DPhase::Resolve;
    b.messages=vec!["W".repeat(180),"Done!".into()];
    b.presented_pages=0;b.text_page=0;
    let pages=battle_message_lines(&b.messages[0]).len().div_ceil(2);
    let hp=b.player[0].mon.hp;
    for page in 1..pages {assert!(b.page());assert_eq!(b.text_page,page);assert_eq!(b.presented_pages,0);assert_eq!(b.messages.len(),2);}
    assert!(b.page());assert_eq!(b.text_page,0);assert_eq!(b.presented_pages,1);assert_eq!(b.messages[0],"Done!");
    assert!(!b.page());assert_eq!(b.player[0].mon.hp,hp);
}

#[test]
fn bounce_release_draws_paralysis_after_damage_and_respects_guards() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for grace in [false,true] {for guard in 0..7 {for seed in 0..8 {
        let mut b=setup();b.messages.clear();
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("BOUNCE".into(),1)];
        actor.mon.ability=if grace {Some("SERENE_GRACE".into())} else {None};
        let target=b.battler_mut(side.other(),0);target.mon.hp=5000;target.mon.max_hp=5000;
        target.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
        target.mon.ability=Some("BATTLE_ARMOR".into());target.always_hit=2;target.sure_hit_by=Some((side,slot));
        let action=Action {side,slot,move_name:"BOUNCE".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.battler(side.other(),0).status,StatusCondition::None);
        if guard==1 {b.battler_mut(side.other(),0).mon.ability=Some("SHIELD_DUST".into());}
        if guard==2 {b.battler_mut(side.other(),0).mon.ability=Some("LIMBER".into());}
        if guard==3 {b.safeguard[side_index(side.other())]=5;}
        if guard==4 {b.battler_mut(side.other(),0).sub_hp=1;}
        if guard==5 {b.battler_mut(side.other(),0).mon.hp=1;}
        if guard==6 {b.battler_mut(side.other(),0).status=StatusCondition::Burn;}
        b.rng=EncounterRng::new(seed);let calls=b.rng.calls();
        b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls+if guard==1 || guard==2 {3} else {2});
        let mut expected=EncounterRng::new(seed);
        // Removing Battle Armor restores the ordinary critical draw.
        if guard==1 || guard==2 {expected.next(65536);}
        expected.next(16);let roll=expected.next(100);
        assert_eq!(b.battler(side.other(),0).status==StatusCondition::Paralysis,
            guard==0 && roll<=if grace {60} else {30});
        assert_eq!(b.battler(side,slot).mon.moves[0].1,0);
    }}}}}
}

#[test]
fn double_bounce_synchronize_immunity_uses_primary_prevention_message() {
    let d = dex(); let mut b = setup(); b.messages.clear();
    b.player[0].mon.nickname = "ATTACKER".into(); b.player[0].mon.ability = Some("LIMBER".into());
    b.player[0].status = StatusCondition::None;
    b.enemy[0].mon.nickname = "TARGET".into(); b.enemy[0].mon.ability = Some("SYNCHRONIZE".into());
    b.enemy[0].status = StatusCondition::None;
    let action = Action { side: Side::Player, slot: 0, move_name: "BOUNCE".into(), target_side: Side::Enemy,
        target: 0, is_switch: false, is_item: false, item: None };
    let seed = (0..10000).find(|s| EncounterRng::new(*s).next(100) <= 30).unwrap();
    b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone(); expected.next(100);
    b.bounce_paralysis(&d, &action, Side::Enemy, 0, false, 30);
    assert_eq!(b.enemy[0].status, StatusCondition::Paralysis); assert_eq!(b.player[0].status, StatusCondition::None);
    assert_eq!(b.messages.last().map(String::as_str), Some("ATTACKER's LIMBER\nprevents Foe TARGET's\nSYNCHRONIZE from working!"));
    assert_eq!(b.rng.calls(), expected.calls()); assert_eq!(b.rng.state(), expected.state());
}

#[test]
fn transform_animation_preserves_old_actor_until_graphics_callback() {
    let d = dex(); let c = chart();
    for actor in 0..4 {
        for target in 0..4 {
            if actor == target { continue; }
            let mut b = setup(); b.messages.clear(); b.phase = DPhase::Resolve;
            let (side, slot) = battler_at(actor);
            let (target_side, target_slot) = battler_at(target);
            b.battler_mut(side, slot).mon.moves = vec![("TRANSFORM".into(), 10)];
            b.battler_mut(side, slot).disabled = Some(("UNRELATED_MOVE".into(), 2));
            b.battler_mut(target_side, target_slot).stages.attack = 2;
            let before = b.battler(side, slot).mon.clone();
            let expected = b.battler(target_side, target_slot).clone();
            let action = Action { side, slot, move_name: "TRANSFORM".into(),
                target: target_slot, target_side, is_switch: false, is_item: false, item: None };
            b.execute_action(&d, &c, &action);
            assert_eq!(b.animation_queue.len(), 1);
            assert_eq!(b.animation_queue[0].positions, [actor, target]);
            let actor_state = b.battler(side, slot);
            assert_eq!(actor_state.mon.species, expected.mon.species);
            assert_eq!(actor_state.mon.hp, before.hp);
            assert_eq!(actor_state.mon.max_hp, before.max_hp);
            assert_eq!(actor_state.stages, expected.stages);
            assert!(actor_state.transformed && actor_state.disabled.is_none());
            let copied = actor_state.mon.clone();
            let pages = b.messages.clone();
            let mut before_graphics = false;
            let mut after_graphics = false;
            for _ in 0..3000 {
                if !b.tick_move_animation() { break; }
                if let Some(active) = &b.active_animation {
                    let shown = if side == Side::Player {&active.actors.0[slot]} else {&active.actors.1[slot]};
                    let published = shown.transform_picture.as_ref().unwrap().published;
                    before_graphics |= !published;
                    after_graphics |= published;
                    assert_eq!(b.studio_snapshot()["battlers"][actor]["displayed_species"], if published {expected.mon.species.as_str()} else {before.species.as_str()});
                }
                assert_eq!(b.battler(side, slot).mon, copied);
                assert_eq!(b.messages, pages);
            }
            assert!(b.animation_queue.is_empty() && b.active_animation.is_none());
            assert!(before_graphics && after_graphics);
            b.page();
            assert_eq!(b.studio_snapshot()["battlers"][actor]["displayed_species"], expected.mon.species);
            b.battler_mut(target_side, target_slot).transformed = true;
            b.execute_action(&d, &c, &action);
            assert!(b.animation_queue.is_empty(), "cannot copy another transform; no success animation");
            assert_eq!(b.battler(side, slot).mon.species, expected.mon.species);
        }
    }
}

#[test]
fn defensive_and_weather_animations_preserve_effects_and_skip_failures() {
    let d = dex(); let c = chart();
    let moves = ["PROTECT", "DETECT", "ENDURE", "REFLECT", "LIGHT_SCREEN",
        "SAFEGUARD", "MIST", "MUD_SPORT", "WATER_SPORT", "FOLLOW_ME",
        "RAIN_DANCE", "SUNNY_DAY", "SANDSTORM", "HAIL"];
    for name in moves {
        for position in 0..4 {
            let mut b = setup(); b.messages.clear(); b.phase = DPhase::Resolve;
            let (side, slot) = battler_at(position);
            b.battler_mut(side, slot).mon.moves = vec![(name.into(), 20)];
            let action = Action { side, slot, move_name: name.into(), target: slot ^ 1,
                target_side: side.other(), is_switch: false, is_item: false, item: None };
            b.execute_action(&d, &c, &action);
            assert_eq!(b.animation_queue.len(), 1, "{name} position {position}");
            assert_eq!(b.animation_queue[0].positions, [position, position]);
            let state = |b: &DoubleBattle| {
                let actor = b.battler(side, slot);
                (b.weather, b.weather_turns, b.reflect, b.light_screen, b.safeguard,
                    b.mist, b.followme, actor.protected, actor.endured,
                    actor.mud_sport, actor.water_sport, actor.mon.moves.clone())
            };
            let after = state(&b);
            let pages = b.messages.clone();
            let mut played = false;
            for _ in 0..3000 {
                if !b.tick_move_animation() { break; }
                played = true;
                assert_eq!(state(&b), after, "{name} playback must not reapply effects");
                assert_eq!(b.messages, pages);
            }
            assert!(played);
            assert!(b.active_animation.is_none() && b.animation_queue.is_empty(), "{name} must finish");
            assert_eq!(b.battler(side, slot).mon.moves[0].1, 19);
            if name == "FOLLOW_ME" { continue; } // Repeated lure has no failure gate.
            // Protect-family moves always fail when acting last. Other
            // tested moves fail while the same screen/field effect is up.
            b.turn_last = true;
            b.execute_action(&d, &c, &action);
            assert!(b.animation_queue.is_empty(), "failed {name} must not play success animation");
            assert_eq!(b.battler(side, slot).mon.moves[0].1, 18);
        }
    }
}

#[test]
fn stat_drop_animation_queues_only_targets_whose_stages_changed() {
    let d=dex();let c=chart();
    for guard in 0..5 {
        let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
        b.player[0].mon.moves=vec![("GROWL".into(),20)];
        match guard {0=>b.enemy[0].protected=true,1=>b.mist[1]=5,2=>b.enemy[0].sub_hp=30,
            3=>b.enemy[0].mon.ability=Some("CLEAR_BODY".into()),_=>b.enemy[0].stages.attack=-6}
        let first_stage=b.enemy[0].stages.attack;
        let action=Action{side:Side::Player,slot:0,move_name:"GROWL".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.enemy[0].stages.attack,first_stage,"guard {guard}");
        if guard==1 {
            assert!(b.animation_queue.is_empty());assert_eq!(b.enemy[1].stages.attack,0);
        } else {
            assert_eq!(b.enemy[1].stages.attack,-1);
            assert_eq!(b.animation_queue.len(),1);assert_eq!(b.animation_queue[0].positions,[0,3]);
            assert_eq!(b.animation_queue[0].actors.1[1].stages.attack,0);
        }
        assert_eq!(b.player[0].mon.moves[0].1,19);
    }
}

#[test]
fn status_animations_use_successful_recipients_and_keep_pre_effect_state() {
    let d=dex();let c=chart();
    for name in ["THUNDER_WAVE","CONFUSE_RAY","SPORE"] {
        for (actor,target) in [(0,3),(0,2),(3,0),(3,1)] {
            let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
            let (side,slot)=battler_at(actor);let (target_side,target_slot)=battler_at(target);
            b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
            let action=Action{side,slot,move_name:name.into(),target:target_slot,target_side,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            assert_eq!(b.animation_queue.len(),1,"{name} {actor}->{target}");
            assert_eq!(b.animation_queue[0].positions,[actor,target]);
            let old=if target_side==Side::Player {&b.animation_queue[0].actors.0[target_slot]}else{&b.animation_queue[0].actors.1[target_slot]};
            assert_eq!(old.status,StatusCondition::None);assert_eq!(old.confusion,0);
            let status=b.battler(target_side,target_slot).status.clone();let confusion=b.battler(target_side,target_slot).confusion;
            assert!(status!=StatusCondition::None || confusion>0);
            for _ in 0..2000 {if !b.tick_move_animation(){break;}}
            assert!(b.animation_queue.is_empty() && b.active_animation.is_none());
            assert_eq!(b.battler(target_side,target_slot).status,status);
            assert_eq!(b.battler(target_side,target_slot).confusion,confusion);
            assert_eq!(b.battler(side,slot).mon.moves[0].1,19);
            b.execute_action(&d,&c,&action);
            assert!(b.animation_queue.is_empty(),"already statused must not animate success");
        }
    }
}

#[test]
fn spread_status_animation_excludes_only_the_protected_recipient() {
    let d=dex();let c=chart();let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
    b.enemy[0].protected=true;
    let action=Action{side:Side::Player,slot:0,move_name:"TEETER_DANCE".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&action);
    assert_eq!(b.enemy[0].confusion,0);
    assert!(b.player[1].confusion>0 && b.enemy[1].confusion>0);
    assert_eq!(b.animation_queue.iter().map(|a|a.positions).collect::<Vec<_>>(),vec![[0,2],[0,3]]);
}

#[test]
fn self_boost_animation_targets_each_caster_and_does_not_repeat_the_effect() {
    let d=dex(); let c=chart();
    for position in 0..4 {
        let mut b=setup(); b.messages.clear(); b.phase=DPhase::Resolve;
        let (side,slot)=battler_at(position);
        b.battler_mut(side,slot).mon.moves=vec![("SWORDS_DANCE".into(),20)];
        let action=Action { side,slot,move_name:"SWORDS_DANCE".into(),target:0,
            target_side:side.other(),is_switch:false,is_item:false,item:None };
        b.execute_action(&d,&c,&action);
        assert_eq!(b.battler(side,slot).stages.attack,2);
        assert_eq!(b.animation_queue.len(),1);
        assert_eq!(b.animation_queue[0].positions,[position,position]);
        let old=if side==Side::Player { &b.animation_queue[0].actors.0[slot] } else { &b.animation_queue[0].actors.1[slot] };
        assert_eq!(old.stages.attack,0);
        let mut saw_sprite=false;
        for _ in 0..2000 {
            if !b.tick_move_animation() { break; }
            if let Some(active)=&b.active_animation { saw_sprite |= !active.anim.sprites().is_empty(); }
        }
        assert!(saw_sprite);
        assert!(b.active_animation.is_none() && b.animation_queue.is_empty());
        assert_eq!(b.battler(side,slot).stages.attack,2);
        assert_eq!(b.battler(side,slot).mon.moves[0].1,19);
        b.battler_mut(side,slot).stages.attack=6;
        b.execute_action(&d,&c,&action);
        assert!(b.animation_queue.is_empty(),"capped boost must not play success animation");
    }
}

#[test]
fn damage_animation_queue_uses_redirected_and_spread_targets_and_skips_protection() {
    let d = dex(); let c = chart(); let mut b = setup();
    b.messages.clear(); b.phase = DPhase::Resolve;
    b.followme[1] = Some(1);
    let mut action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.execute_action(&d,&c,&action);
    assert_eq!(b.animation_queue.iter().map(|a| a.positions).collect::<Vec<_>>(),vec![[0,3]]);
    b.animation_queue.clear(); b.followme[1] = None;
    b.enemy[0].protected = true;
    b.execute_action(&d,&c,&action);
    assert!(b.animation_queue.is_empty(),"protected target has no hit animation");
    b.enemy[0].protected = false;
    action.move_name = "EARTHQUAKE".into();
    b.execute_action(&d,&c,&action);
    assert_eq!(b.animation_queue.iter().map(|a| a.positions).collect::<Vec<_>>(),vec![[0,1],[0,2],[0,3]]);
    let count = b.animation_queue.len();
    while !b.messages.is_empty() { b.page(); }
    assert_eq!(count,3);
    assert!(b.animation_queue.is_empty(),"headless paging explicitly skips queued visuals");
}
