//! Damage regression tests.

use super::*;

#[test]
fn double_scene_off_holds_the_strike_without_swapping_out_the_attackers_substitute() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    b.live_action_callbacks = true;
    b.anim_on = false;
    b.phase = DPhase::Resolve;
    b.player[0].sub_hp = 25;
    b.player[0].stages.accuracy = 6;
    let action = Action {side:Side::Player,slot:0,move_name:"SCRATCH".into(),
        target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
    b.messages = vec!["CHARMANDER used\nSCRATCH!".into()];
    assert!(b.strike(&d,&c,&action,Side::Enemy,0,d.move_("SCRATCH").unwrap(),false));
    let before_hp = b.enemy[0].mon.hp;
    let mut waits = Vec::new();
    let mut rng = None;
    for _ in 0..400 {
        let mut input = InputState::new();
        input.press(GbButton::A);
        b.update_live_strike_with_chart(&d,&c,&input);
        let page = b.live_strike.as_ref().unwrap();
        match page.phase {
            DoubleStrikePhase::MoveAnimationPause(left) => {
                waits.push(left);
                assert_eq!(*rng.get_or_insert(b.rng.calls()),b.rng.calls());
                assert!(page.swap_anim.is_none() && page.anim.is_none());
                assert_eq!(b.enemy[0].mon.hp,before_hp);
            }
            DoubleStrikePhase::Text | DoubleStrikePhase::AnimationController => {}
            DoubleStrikePhase::Healthbar => break,
            other => panic!("unexpected strike phase {other:?}"),
        }
    }
    assert_eq!(waits,(0..=32).rev().collect::<Vec<_>>());
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::Healthbar);
}

#[test]
fn multi_hit_families_execute_each_strike_and_heal() {
    let mut d=dex();let c=chart();
    d.set_preview_held_items(r#"{"STUDIO_MULTI_CHARM":{"display":"MULTI CHARM","consume":false,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}"#).unwrap();
    for name in ["FURY_ATTACK","DOUBLE_KICK","TRIPLE_KICK"] {
        let mut counts=std::collections::BTreeSet::new();
        for sample in 0..64u32 {
            let seed=sample.wrapping_mul(0x9e3779b9);
            let mut b=ability_setup(&d,&c,seed);b.enemy[0].mon.max_hp=10000;b.enemy[0].mon.hp=4000;b.enemy[0].mon.ability=Some("SHIELD_DUST".into());b.enemy[0].mon.held_item=Some("STUDIO_MULTI_CHARM".into());b.animation_queue.clear();
            let action=Action{side:Side::Player,slot:0,move_name:name.into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
            let mut mv=d.move_(name).unwrap().clone();mv.accuracy=100;
            assert!(b.strike(&d,&c,&action,Side::Enemy,0,&mv,false));
            let hits=b.animation_queue.len();counts.insert(hits);
            assert_eq!(b.messages.iter().filter(|m|m.contains("restored HP with MULTI CHARM")).count(),hits);
            assert!(b.enemy[0].mon.held_item.is_some());
        }
        assert_eq!(counts,if name=="FURY_ATTACK"{[2,3,4,5].into_iter().collect()}else{[if name=="DOUBLE_KICK"{2}else{3}].into_iter().collect()});
    }
}

#[test]
fn triple_kick_scales_each_strike_and_can_miss_mid_chain() {
    let d=dex();let c=chart();let mut counts=std::collections::BTreeSet::new();
    let action=Action{side:Side::Player,slot:0,move_name:"TRIPLE_KICK".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
    for accuracy in [50,100] {for seed in 0..64 {
        let mut b=ability_setup(&d,&c,seed);b.enemy[0].mon.hp=10000;b.enemy[0].mon.max_hp=10000;b.enemy[0].mon.ability=Some("BATTLE_ARMOR".into());b.animation_queue.clear();
        let mut mv=d.move_("TRIPLE_KICK").unwrap().clone();mv.accuracy=accuracy;
        b.strike(&d,&c,&action,Side::Enemy,0,&mv,false);
        if accuracy==50 {counts.insert(b.animation_queue.len());}else{
            assert_eq!(b.animation_queue.len(),3);
            let hp=b.animation_queue.iter().map(|a|a.actors.1[0].mon.hp).chain([b.enemy[0].mon.hp]).collect::<Vec<_>>();
            let damage=hp.windows(2).map(|p|p[0]-p[1]).collect::<Vec<_>>();
            assert!(damage[0]>0&&damage[1]>damage[0]&&damage[2]>damage[1],"{damage:?}");
        }
    }}
    assert_eq!(counts,[0,1,2,3].into_iter().collect());
}

#[test]
fn bide_double_returns_to_last_damage_source_and_uses_fixed_hit_gates() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for ally in [false,true] {for guard in 0..8 {
        let mut b=setup();b.messages.clear();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            x.mon.ability=Some("BATTLE_ARMOR".into());x.mon.hp=5000;x.mon.max_hp=5000;
            x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];x.stages.accuracy=6;
            x.mon.moves=vec![("TACKLE".into(),35)];
        }
        b.battler_mut(side,slot).mon.moves=vec![("BIDE".into(),10)];
        let action=Action {side,slot,move_name:"BIDE".into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        let hit=Action {side:side.other(),slot:1,move_name:"TACKLE".into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};
        let before=b.battler(side,slot).mon.hp;b.execute_action(&d,&c,&hit);
        let mut amount=before-b.battler(side,slot).mon.hp;
        let source=if ally {(side,slot^1)} else {(side.other(),1)};
        if ally {
            let hit=Action {side:source.0,slot:source.1,..hit.clone()};
            let before=b.battler(side,slot).mon.hp;b.execute_action(&d,&c,&hit);
            amount+=before-b.battler(side,slot).mon.hp;
        }
        assert_eq!(b.battler(side,slot).bide_stored,amount as u32);
        assert_eq!(b.battler(side,slot).bide_source,Some(source));
        b.battler_mut(side,slot).bide_phase=3;
        b.weather=3;b.weather_turns=5;b.reflect=[5,5];b.light_screen=[5,5];
        let target=b.battler_mut(source.0,source.1);
        match guard {
            1=>target.protected=true,
            2=>target.sub_hp=20,
            3|4=>{target.mon.type_ids=vec![d.type_id("TYPE_GHOST").unwrap()];target.foresight=guard==4;}
            5|6=>{target.charging=true;target.locked_action=Some(Action {side:source.0,slot:source.1,move_name:"FLY".into(),..action.clone()});
                if guard==6 {target.always_hit=2;target.sure_hit_by=Some((side,slot));}}
            7=>{target.mon.hp=1;target.endured=true;}
            _=>{}
        }
        let before=b.battler(source.0,source.1).mon.hp;
        b.execute_action(&d,&c,&action);
        let after=b.battler(source.0,source.1).mon.hp;
        let expected=match guard {1|2|3|5=>before,7=>1,_=>before.saturating_sub(amount*2)};
        assert_eq!(after,expected,"{side:?}/{slot}/ally={ally}/guard={guard}");
        if guard==2 {assert_eq!(b.battler(source.0,source.1).sub_hp,20u16.saturating_sub(amount*2));}
        let actor=b.battler(side,slot);assert_eq!(actor.bide_phase,0);assert_eq!(actor.bide_stored,0);
        assert!(actor.bide_source.is_none());assert_eq!(actor.mon.moves[0].1,9);
    }}}}
}

#[test]
fn double_secondary_status_precedes_contact_synchronize_and_kings_rock_in_strikes() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for name in ["FIRE_PUNCH", "ICE_PUNCH", "THUNDER_PUNCH", "POISON_FANG"] {
            let mv = d.move_(name).unwrap();
            for guard in 0..5 { for sample in 0..8u32 {
                let mut b = setup(); b.messages.clear();
                let first=b.last_order.iter().position(|i|*i==battler_index(side,slot)).unwrap();b.last_order.swap(0,first);
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
                    x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
                }
                let actor = b.battler_mut(side, slot); actor.mon.ability = Some("SYNCHRONIZE".into());
                actor.mon.held_item = Some("KINGS_ROCK".into());
                let target = b.battler_mut(side.other(), slot); target.mon.hp = if guard == 3 { 1 } else { 100 };
                target.mon.ability = Some(if guard == 1 { "SHIELD_DUST" } else { "STATIC" }.into());
                target.sub_hp = if guard == 2 { 10 } else { 0 }; if guard == 4 { target.status = StatusCondition::Burn; }
                target.always_hit = 2; target.sure_hit_by = Some((side, slot));
                b.rng = EncounterRng::new(sample.wrapping_mul(0x9e37_79b9)); let mut expected = b.rng.clone();
                let proc = expected.next(100) <= u32::from(mv.secondary_effect_chance);
                let primary = proc && guard == 0;
                let mut target_status = if guard == 4 { StatusCondition::Burn } else if primary { match name {
                    "FIRE_PUNCH" => StatusCondition::Burn, "ICE_PUNCH" => StatusCondition::Freeze,
                    "THUNDER_PUNCH" => StatusCondition::Paralysis, _ => StatusCondition::Poison,
                }} else { StatusCondition::None };
                let body = guard != 2;
                let contact_status = body && guard != 1 && expected.next(3) == 0;
                if contact_status && guard != 3 && target_status.is_none() { target_status = StatusCondition::Paralysis; }
                let king = if body { expected.next(100) < 10 } else { false };
                let action = Action { side, slot, move_name: name.into(), target_side: side.other(), target: slot,
                    is_switch: false, is_item: false, item: None };
                assert!(b.strike_with_fixed_damage(&d, &c, &action, side.other(), slot, mv, false, Some(16)));
                let target = b.battler(side.other(), slot); let label = format!("{side:?}/{slot}/{name}/{guard}/{sample}");
                assert_eq!(target.mon.hp, if guard == 2 { 100 } else if guard == 3 { 0 } else { 84 }, "{label}");
                assert_eq!(target.status, target_status, "{label}");
                assert_eq!(target.toxic, u8::from(primary && name == "POISON_FANG"), "{label}");
                assert_eq!(target.flinched, king && mv.kings_rock && !matches!(guard, 1 | 3), "{label}");
                assert_eq!(b.battler(side, slot).status, if contact_status { StatusCondition::Paralysis } else { StatusCondition::None }, "{label}");
                assert_eq!(b.rng.calls(), expected.calls(), "{label}"); assert_eq!(b.rng.state(), expected.state(), "{label}");
                if primary && contact_status {
                    let primary = b.messages.iter().position(|m| match name {
                        "FIRE_PUNCH" => m.ends_with("was burned!"), "ICE_PUNCH" => m.ends_with("frozen solid!"),
                        "THUNDER_PUNCH" => m.contains(" is paralyzed!"), _ => m.contains(" is badly\npoisoned!"),
                    }).unwrap();
                    let contact = b.messages.iter().position(|m| m.contains("'s STATIC\nparalyzed ")).unwrap();
                    assert!(primary < contact, "{label}");
                }
            }}
        }
    }}
}

#[test]
fn double_rough_skin_feeds_bide_but_preserves_counter_records() {
    let d = dex(); let mut b = setup();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for target_slot in 0..2 {
        for phase in [0, 1, 2] { for mode in 0..7 { for name in ["SCRATCH", "DRAGON_CLAW"] {
            b.messages.clear();
            for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
                x.status = StatusCondition::None; x.sub_hp = 0; x.faint_announced = false;
            }
            let actor = b.battler_mut(side, slot);
            actor.bide_phase = phase; actor.bide_stored = 7;
            actor.bide_source = Some((side, slot ^ 1));
            actor.took_phys = 23; actor.took_spec = 31;
            actor.physical_source = Some((side, slot ^ 1)); actor.special_source = Some((side.other(), target_slot ^ 1));
            if mode == 1 { actor.sub_hp = 50; }
            if mode == 2 { actor.mon.hp = 1; }
            if mode == 3 { actor.mon.max_hp = 8; actor.mon.hp = 8; }
            if mode == 4 { actor.mon.hp = 0; }
            let target = b.battler_mut(side.other(), target_slot);
            target.mon.ability = Some("ROUGH_SKIN".into()); if mode == 5 { target.mon.hp = 0; }
            let action = Action { side, slot, move_name: name.into(), target_side: side.other(), target: target_slot,
                is_switch: false, is_item: false, item: None };
            let seed = EncounterRng::new(42); b.rng = seed.clone();
            b.move_end_other_hook(&d, &action, side.other(), target_slot, d.move_(name).unwrap(), if mode == 6 { 0 } else { 20 }, "actor", "target");
            let actor = b.battler(side, slot); let chip = if mode == 3 { 1 } else { 10 };
            let expected_hp = match mode { 2 | 4 => 0, 3 => 7, 6 => 160, _ => 150 };
            assert_eq!(actor.mon.hp, expected_hp, "{side:?}/{slot}/{target_slot}/{phase}/{mode}/{name}");
            let feeds = phase > 0 && mode != 4 && mode != 6;
            let initial: u32 = 7;
            assert_eq!(actor.bide_stored, if feeds { initial.saturating_add(chip) } else { initial });
            assert_eq!(actor.bide_source, Some(if feeds { (side.other(), target_slot) } else { (side, slot ^ 1) }));
            assert_eq!((actor.took_phys, actor.took_spec), (23, 31));
            assert_eq!(actor.physical_source, Some((side, slot ^ 1)));
            assert_eq!(actor.special_source, Some((side.other(), target_slot ^ 1)));
            assert_eq!(actor.sub_hp, if mode == 1 { 50 } else { 0 });
            assert_eq!(b.rng.calls(), seed.calls()); assert_eq!(b.rng.state(), seed.state());
        }}}
    }}}
}

#[test]
fn double_shell_bell_uses_actual_body_or_substitute_damage_after_contact() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for mode in 0..8 {
        let mut b = setup(); b.messages.clear();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
            x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
        }
        let name = if mode == 5 { "FALSE_SWIPE" } else { "SCRATCH" };
        let actor = b.battler_mut(side, slot); actor.mon.held_item = Some("SHELL_BELL".into());
        actor.mon.hp = if mode == 3 || mode == 6 { 160 } else if mode == 4 { 1 } else { 80 };
        let target = b.battler_mut(side.other(), slot);
        target.mon.hp = if mode == 3 { 100 } else if mode == 5 { 1 } else if mode == 7 { 3 } else { 10 };
        target.sub_hp = if mode == 1 { 10 } else { 0 };
        if mode == 2 || mode == 3 || mode == 4 { target.mon.ability = Some("ROUGH_SKIN".into()); }
        target.always_hit = 2; target.sure_hit_by = Some((side, slot));
        let action = Action { side, slot, move_name: name.into(), target_side: side.other(),
            target: slot, is_switch: false, is_item: false, item: None };
        assert!(b.strike_with_fixed_damage(&d, &c, &action, side.other(), slot,
            d.move_(name).unwrap(), false, Some(1000)));
        let hp = match mode { 0 | 1 | 7 => 81, 2 => 71, 3 | 6 => 160, 4 => 0, _ => 80 };
        assert_eq!(b.battler(side, slot).mon.hp, hp, "{side:?}/{slot}/{mode}");
        let heals = b.messages.iter().filter(|m| m.contains("regained health with its SHELL BELL")).count();
        assert_eq!(heals, usize::from(!matches!(mode, 4 | 5 | 6)));
        if mode == 2 || mode == 3 {
            let contact = b.messages.iter().position(|m| m.contains("ROUGH SKIN\nhurt")).unwrap();
            let heal = b.messages.iter().position(|m| m.contains("regained health")).unwrap(); assert!(contact < heal);
        }
    }}}
    // Contact status (and its Synchronize reflection) precedes the heal page.
    let mut b = setup(); b.messages.clear(); b.player[0].mon.hp = 80; b.player[0].mon.max_hp = 160;
    b.player[0].mon.held_item = Some("SHELL_BELL".into()); b.player[0].mon.ability = Some("SYNCHRONIZE".into());
    b.enemy[0].mon.ability = Some("STATIC".into()); b.enemy[0].mon.hp = 100;
    b.enemy[0].always_hit = 2; b.enemy[0].sure_hit_by = Some((Side::Player, 0));
    b.rng = EncounterRng::new((0..10000).find(|s| EncounterRng::new(*s).next(3) == 0).unwrap());
    let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(), target_side: Side::Enemy,
        target: 0, is_switch: false, is_item: false, item: None };
    b.strike_with_fixed_damage(&d, &c, &action, Side::Enemy, 0, d.move_("SCRATCH").unwrap(), false, Some(16));
    let contact = b.messages.iter().position(|m| m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed ") || m.contains(" sleep!")).unwrap();
    let reflect = b.messages.iter().position(|m| m.contains("'s SYNCHRONIZE\n") && (m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed "))).unwrap();
    let heal = b.messages.iter().position(|m| m.contains("regained health")).unwrap(); assert!(contact < reflect && reflect < heal);
}

#[test]
fn double_ohko_contact_hooks_use_native_target_life_gates() {
    let d = dex(); let c = chart();
    let mut charms = 0; let mut static_hits = 0;
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for ability in ["CUTE_CHARM", "COLOR_CHANGE", "ROUGH_SKIN", "STATIC"] {
            for mode in 0..6 { for sample in 0..8u32 {
                let mut b = setup(); b.messages.clear();
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.max_hp = 160;
                    x.mon.ability = None; x.mon.held_item = None;
                    x.status = StatusCondition::None;
                    x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()];
                }
                let name = if mode == 4 { "FISSURE" } else { "GUILLOTINE" };
                let a = b.battler_mut(side, slot);
                a.mon.moves = vec![(name.into(), 20)]; a.mon.level = 30;
                a.mon.female = Some(false);
                let t = b.battler_mut(side.other(), slot);
                t.mon.hp = if mode == 3 { 1 } else { 100 }; t.mon.level = 30;
                t.mon.ability = Some(ability.into()); t.mon.female = Some(true);
                t.mon.type_ids = vec![d.type_id("TYPE_GRASS").unwrap()];
                t.endured = mode == 1 || mode == 3; t.sub_hp = if mode == 2 { 10 } else { 0 };
                t.protected = mode == 5; t.always_hit = 2; t.sure_hit_by = Some((side, slot));
                b.rng = EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));
                let mut expected = b.rng.clone();
                // Static/Rough Skin can trigger after a lethal hit. Cute Charm
                // requires remaining target HP, and tests that before RNG.
                let body_damaged = mode == 0 || mode == 1;
                let charm = ability == "CUTE_CHARM" && mode == 1 && expected.next(3) == 0;
                let paralysis = ability == "STATIC" && body_damaged && expected.next(3) == 0;
                let action = Action { side, slot, move_name: name.into(), target_side: side.other(),
                    target: slot, is_switch: false, is_item: false, item: None };
                b.execute_action(&d, &c, &action);
                let label = format!("{side:?}/{slot}/{ability}/{mode}/{sample}");
                assert_eq!(b.battler(side, slot).infatuated, charm, "{label}");
                assert_eq!(b.battler(side, slot).status,
                    if paralysis { StatusCondition::Paralysis } else { StatusCondition::None }, "{label}");
                assert_eq!(b.battler(side, slot).mon.hp,
                    if ability == "ROUGH_SKIN" && body_damaged { 150 } else { 160 }, "{label}");
                assert_eq!(b.battler(side.other(), slot).mon.type_ids,
                    vec![d.type_id(if ability == "COLOR_CHANGE" && mode == 1 { "TYPE_NORMAL" } else { "TYPE_GRASS" }).unwrap()], "{label}");
                assert_eq!(b.rng.calls(), expected.calls(), "{label}");
                assert_eq!(b.rng.state(), expected.state(), "{label}");
                charms += usize::from(charm); static_hits += usize::from(paralysis);
                if mode == 0 && ability == "STATIC" && paralysis {
                    let faint = b.messages.iter().position(|m| m.contains("fainted!")).unwrap();
                    let status = b.messages.iter().position(|m| m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed ") || m.contains(" sleep!")).unwrap();
                    assert!(faint < status, "move-end ability follows target faint: {label}");
                }
            }}
        }
    }}
    assert!(charms > 0 && static_hits > 0);
}

#[test]
fn double_ohko_survival_retains_type_messages_after_primary_result() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for kind in 0..4 {for mode in 0..4 {
        let mut b=setup();b.messages.clear();
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("FISSURE".into(),20)];actor.mon.level=30;actor.mon.ability=None;
        let target=b.battler_mut(side.other(),slot);target.mon.level=30;target.mon.hp=100;target.mon.ability=None;
        target.mon.type_ids=match kind {0=>vec!["TYPE_NORMAL"],1=>vec!["TYPE_ROCK"],2=>vec!["TYPE_GRASS"],_=>vec!["TYPE_ROCK","TYPE_GRASS"]}
            .iter().map(|ty|d.type_id(ty).unwrap()).collect();
        target.endured=mode==1;target.mon.held_item=(mode>=2).then(||"FOCUS_BAND".into());
        target.sub_hp=if mode==3 {10} else {0};target.always_hit=2;target.sure_hit_by=Some((side,slot));
        let seed=(0..10000).find(|seed|EncounterRng::new(*seed).next(100)<10).unwrap();b.rng=EncounterRng::new(seed);
        let action=Action {side,slot,move_name:"FISSURE".into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        let expected=if mode!=0 && kind==1 {Some("It's super effective!")}
            else if mode!=0 && kind==2 {Some("It's not very effective…")} else {None};
        let effects:Vec<_>=b.messages.iter().filter(|m|m.as_str()=="It's super effective!" || m.as_str()=="It's not very effective…").map(String::as_str).collect();
        assert_eq!(effects,expected.into_iter().collect::<Vec<_>>());
        if let Some(text)=expected {let primary=b.messages.iter().position(|m|m.contains("ENDURED\n") || m.contains("hung on\n")).unwrap();
            let extra=b.messages.iter().position(|m|m==text).unwrap();assert!(primary<extra);}
        assert_eq!(b.battler(side.other(),slot).mon.hp,if mode==0 {0} else if mode==3 {100} else {1});
    }}}}
}

#[test]
fn double_ohko_uses_tryko_level_band_and_lock_on_order() {
    let d=dex();let c=chart();let mut hits=0;let mut misses=0;let mut saves=0;
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for guard in 0..17 {
        for sample in 0..if guard==7 {32u32} else {8u32} {
            let mut b=setup();b.messages.clear();
            for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                x.mon.hp=5000;x.mon.max_hp=5000;x.mon.ability=None;x.mon.held_item=None;
                x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
            }
            let name=if guard==11 {"GUILLOTINE"} else {"FISSURE"};
            let low=guard==5 || guard==8;
            let locked=matches!(guard,7|8|10|13);
            let band=matches!(guard,1|3|4|5|6|7|8|9|11|12|13|15);
            let endured=matches!(guard,2|3|10);
            let initial_hp=if guard==10 {1} else {100};
            let sub=guard==9;
            let actor=b.battler_mut(side,slot);actor.mon.moves=vec![(name.into(),20)];
            actor.mon.level=if low {20} else if guard==16 {70} else {30};actor.focus_energy=true;
            actor.mon.held_item=Some("SCOPE_LENS".into());actor.stages.accuracy=if guard==14 {-6} else {6};
            if guard==14 {actor.mon.ability=Some("HUSTLE".into());}
            let target=b.battler_mut(side.other(),slot);target.mon.hp=initial_hp;target.mon.level=30;
            target.mon.held_item=if band {Some("FOCUS_BAND".into())} else if guard==14 {Some("BRIGHT_POWDER".into())} else {None};
            target.endured=endured;target.sub_hp=if sub {20} else {0};target.protected=guard==15;
            target.bide_phase=2;target.bide_stored=7;target.bide_source=Some((side.other(),slot^1));
            if guard==4 {target.mon.ability=Some("STURDY".into());}
            if guard==14 {target.mon.ability=Some("SAND_VEIL".into());target.stages.evasion=6;}
            if guard==11 {target.mon.type_ids=vec![d.type_id("TYPE_GHOST").unwrap()];}
            if locked || guard==6 {target.always_hit=2;target.sure_hit_by=Some((side,if guard==6 {slot^1} else {slot}));}
            if guard==12 || guard==13 {target.charging=true;target.locked_action=Some(Action {
                side:side.other(),slot,move_name:"FLY".into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None});}
            b.rng=EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));
            let mut expected=b.rng.clone();let blocked=matches!(guard,11|12|15);
            let mut band_saved=false;
            let hit=if blocked {false} else {
                band_saved=band && expected.next(100)<10;
                if guard==4 {false} else if locked && !low {true}
                else {let draw=expected.next(100)+1;draw<if low {20} else if guard==16 {70} else {30} && !low}
            };
            let damage=if endured || band_saved {initial_hp-1} else {initial_hp};
            let action=Action {side,slot,move_name:name.into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            let target=b.battler(side.other(),slot);
            assert_eq!(target.mon.hp,if hit && !sub {initial_hp-damage} else {initial_hp},"{side:?}/{slot}/{guard}/{sample}");
            assert_eq!(target.sub_hp,if sub && !hit {20} else {0});
            assert_eq!(target.bide_stored,7+if hit && !sub {u32::from(damage)} else {0});
            assert_eq!(target.bide_source,Some(if hit && !sub {(side,slot)} else {(side.other(),slot^1)}));
            assert!(!b.messages.iter().any(|m|m=="A critical hit!"));
            let defender=if side==Side::Player {format!("Foe {}",target.mon.display_name())} else {target.mon.display_name().to_string()};
            let actor=b.battler(side,slot).mon.display_name();
            let actor=if side==Side::Enemy {format!("Foe {actor}")} else {actor.to_string()};
            assert_eq!(b.messages.iter().any(|m|m==&format!("{defender} hung on\nusing its FOCUS BAND!")),hit && band_saved && !endured);
            assert_eq!(b.messages.iter().any(|m|m==&format!("{defender} ENDURED\nthe hit!")),hit && endured);
            assert_eq!(b.messages.iter().filter(|m|*m=="It's a one-hit KO!").count(),usize::from(hit && !band_saved && !endured));
            if !blocked && guard!=4 && !hit {
                assert!(b.messages.iter().any(|m|m==&if low {format!("{defender} is\nunaffected!")} else {format!("{actor}'s\nattack missed!")}));
            }
            if hit {
                let result=b.messages.iter().position(|m|m=="It's a one-hit KO!" || m.contains("ENDURED\n") || m.contains("hung on\n")).unwrap();
                if sub {let taken=b.messages.iter().position(|m|m.contains("SUBSTITUTE took")).unwrap();assert!(taken<result);}
                if let Some(faint)=b.messages.iter().position(|m|m.ends_with("fainted!")) {assert!(result<faint);}
            }
            assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.next(65536),expected.next(65536));
            if hit {hits+=1;if band_saved && !endured {saves+=1;}} else {misses+=1;}
        }
    }}}
    assert!(hits>0 && misses>0 && saves>0);
}

#[test]
fn double_critical_items_use_live_species_stage_caps_and_rom_rng() {
    let d=dex();let c=chart();
    let cases=[("RATTATA",None,0), ("RATTATA",Some("SCOPE_LENS"),1),
        ("CHANSEY",Some("LUCKY_PUNCH"),2), ("RATTATA",Some("LUCKY_PUNCH"),0),
        ("FARFETCHD",Some("STICK"),2), ("RATTATA",Some("STICK"),0),
        ("CHANSEY",Some("SCOPE_LENS"),1)];
    let mut crits=0;let mut normal=0;
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        for (species,item,held_stage) in cases {for focus in [false,true] {for high in [false,true] {for sample in 0..8u32 {
            let mut b=setup();b.messages.clear();b.badges=Default::default();
            let name=if high {"SLASH"} else {"POUND"};
            let actor=b.battler_mut(side,slot);
            actor.mon=Mon::new(&d,species,40,&[name]);actor.mon.ability=None;
            actor.mon.hp=5000;actor.mon.max_hp=5000;actor.mon.held_item=item.map(str::to_owned);
            actor.stages=Default::default();actor.stages.accuracy=6;actor.focus_energy=focus;
            let target=b.battler_mut(side.other(),slot);target.mon.ability=None;target.mon.held_item=None;
            target.mon.hp=5000;target.mon.max_hp=5000;target.stages=Default::default();
            target.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
            b.rng=EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));
            let mut expected=b.rng.clone();expected.next(100);
            let stage=(u8::from(focus)*2+u8::from(high)+held_stage).min(4);
            let crit=expected.next(65536)%[16,8,4,3,2][stage as usize]==0;
            let actor=b.battler(side,slot);let target=b.battler(side.other(),slot);
            let base=calc_damage_ctx(&d,&c,&actor.mon,&actor.stages,StatusCondition::None,
                &target.mon,&target.stages,d.move_(name).unwrap()).0 as u32;
            let damage=(base*if crit {2} else {1}*(100-expected.next(16))/100).max(1);
            let action=Action {side,slot,move_name:name.into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            assert_eq!(b.messages.iter().any(|m|m=="A critical hit!"),crit,"{side:?}/{slot}/{species}/{item:?}/{focus}/{high}/{sample}");
            assert_eq!(b.battler(side.other(),slot).mon.hp,5000-damage as u16);
            assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.next(65536),expected.next(65536));
            if crit {crits+=1;} else {normal+=1;}
        }}}}
        for ability in [Some("BATTLE_ARMOR"),Some("SHELL_ARMOR"),None] {
            for name in ["POUND","DRAGON_RAGE"] {
                let mut b=setup();b.messages.clear();
                let actor=b.battler_mut(side,slot);actor.mon.species="CHANSEY".into();
                actor.mon.moves=vec![(name.into(),20)];actor.mon.ability=None;
                actor.mon.held_item=Some("LUCKY_PUNCH".into());actor.focus_energy=true;actor.stages.accuracy=6;
                let target=b.battler_mut(side.other(),slot);target.mon.hp=5000;target.mon.max_hp=5000;
                target.mon.ability=ability.map(str::to_owned);target.mon.held_item=None;
                let mut expected=b.rng.clone();expected.next(100);
                let fixed=name=="DRAGON_RAGE";
                let crit=!fixed && ability.is_none() && expected.next(65536)%2==0;
                if !fixed {expected.next(16);}
                let action=Action {side,slot,move_name:name.into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
                b.execute_action(&d,&c,&action);
                assert_eq!(b.messages.iter().any(|m|m=="A critical hit!"),crit);
                assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.next(65536),expected.next(65536));
                if fixed {assert_eq!(b.battler(side.other(),slot).mon.hp,4960);}
            }
        }
    }}
    assert!(crits>0 && normal>0);
}

#[test]
fn double_variable_damage_draws_crit_before_final_spread() {
    let d=dex();let c=chart();let mut crits=0;let mut ordinary=0;
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for kind in 0..6 {for sample in 0..16u32 {
        let mut b=setup();b.messages.clear();b.badges=Default::default();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            x.mon.hp=5000;x.mon.max_hp=5000;x.mon.ability=None;x.mon.held_item=None;
            x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
            x.stages=Default::default();x.status=StatusCondition::None;
        }
        let name=if kind==5 {"WATER_GUN"} else {"POUND"};
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![(name.into(),20)];
        actor.stages.accuracy=6;actor.focus_energy=true;actor.helping_hand=kind==3 || kind==4;
        let target=b.battler_mut(side.other(),slot);target.mon.held_item=Some("FOCUS_BAND".into());
        if kind==1 || kind==4 {target.mon.ability=Some("BATTLE_ARMOR".into());}
        if kind==2 || kind==3 {b.reflect[side_index(side.other())]=5;}
        if kind==5 {b.light_screen[side_index(side.other())]=5;}
        b.rng=EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));
        let mut expected=b.rng.clone();expected.next(100);
        let crit=kind!=1 && kind!=4 && expected.next(65536)%4==0;
        let actor=b.battler(side,slot);let target=b.battler(side.other(),slot);
        let mv=d.move_(name).unwrap();
        let base=calc_damage_ctx(&d,&c,&actor.mon,&actor.stages,StatusCondition::None,
            &target.mon,&target.stages,mv).0 as u32;
        let mut damage=base;
        if crit {damage*=2;crits+=1;} else {ordinary+=1;
            if kind==2 || kind==3 || kind==5 {damage=2*(damage/3);}}
        if kind==3 || kind==4 {damage=damage*15/10;}
        let pct=100-expected.next(16);
        damage=(damage*pct/100).max(1);expected.next(100); // Focus Band, even nonlethal.
        let action=Action {side,slot,move_name:name.into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.battler(side.other(),slot).mon.hp,5000-damage as u16,"{side:?}/{slot}/{kind}/{sample}");
        assert_eq!(b.messages.iter().any(|m|m=="A critical hit!"),crit);
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.next(65536),expected.next(65536));
    }}}}
    assert!(crits>0 && ordinary>0);
}

#[test]
fn double_bide_adjusted_damage_and_focus_band_draws_match_hp_updates() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for guard in 0..10 {
        let mut saves=0;let mut failures=0;
        for sample in 0..if guard==0 {32u32} else {2u32} {
            let mut base_calls=None;
            for band in [false,true] {
                let mut b=setup();b.messages.clear();
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp=5000;x.mon.max_hp=5000;x.mon.ability=Some("BATTLE_ARMOR".into());
                    x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];x.stages.accuracy=6;
                }
                let prepare=Action {side,slot,move_name:"BIDE".into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};
                b.battler_mut(side,slot).mon.moves=vec![("BIDE".into(),10)];
                b.execute_action(&d,&c,&prepare);
                let prior=Some((side,slot^1));
                let target=b.battler_mut(side,slot);
                target.bide_stored=7;target.bide_source=prior;
                target.mon.hp=if guard==4 {100} else if guard==7 || guard==8 || guard==9 {1} else {20};
                target.mon.defense=1;target.endured=guard==1 || guard==5 || guard==8;
                target.sub_hp=if guard==3 || guard==9 {1} else {0};target.protected=guard==2;
                target.mon.held_item=band.then(|| "FOCUS_BAND".into());
                let hit=match guard {6|7|9=>"FALSE_SWIPE",8=>"SUPER_FANG",_=>"DRAGON_RAGE"};
                let source=(side.other(),slot^1);
                let actor=b.battler_mut(source.0,source.1);
                actor.mon.moves=vec![(hit.into(),20)];actor.mon.attack=1000;actor.mon.level=100;
                b.rng=EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));
                let action=Action {side:source.0,slot:source.1,move_name:hit.into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};
                b.execute_action(&d,&c,&action);
                let calls=b.rng.calls();let target=b.battler(side,slot);
                let (expected_hp,bank)=match guard {
                    1|5|6=>(1,19),2|3=>(20,0),4=>(60,40),7|9=>(1,0),8=>(0,1),
                    _=>if target.mon.hp==1 {(1,19)} else {(0,40)},
                };
                assert_eq!(target.mon.hp,expected_hp,"{side:?}/{slot}/{guard}/{sample}/{band}");
                assert_eq!(target.bide_stored,7+bank);
                assert_eq!(target.bide_source,if guard==2 || guard==3 || guard==9 {prior} else {Some(source)});
                assert_eq!(target.sub_hp,0);
                assert_eq!(target.took_spec+target.took_phys,if guard==2 || guard==3 || guard==9 {0}
                    else if guard==4 {40} else if guard==7 {0} else if guard==8 {1}
                    else if target.mon.hp==1 {19} else {20});
                if band {
                    assert_eq!(calls,base_calls.unwrap()+u64::from(guard!=2 && guard!=8),"band draws even for substitute, Endure or nonlethal hits");
                    assert_eq!(target.mon.held_item.as_deref(),Some("FOCUS_BAND"));
                    if guard==0 {if target.mon.hp==1 {saves+=1;} else {failures+=1;}}
                } else {base_calls=Some(calls);}
                if guard==1 || guard==5 {assert!(b.messages.iter().any(|m|m.ends_with("endured the hit!")));}
            }
        }
        if guard==0 {assert!(saves>0 && failures>0);}
    }}}
}

#[test]
fn double_bide_skips_residuals_and_only_ooze_receiver_tracks_damage() {
    let d=dex();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for kind in 0..10 {
        let mut b=setup();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.hp=2000;x.mon.max_hp=2000;
            x.mon.ability=None;x.bide_phase=2;x.bide_stored=13;x.bide_source=Some((Side::Player,0));x.sub_hp=1;
            x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];}
        b.battler_mut(side,slot).bide_stored=37;
        match kind {
            0|1|2=>{let actor=b.battler_mut(side,slot);actor.status=if kind==1 {StatusCondition::Burn} else {StatusCondition::Poison};
                if kind==2 {actor.toxic=3;}b.ent_poison_burn(side,slot);}
            3=>{b.battler_mut(side,slot).cursed=true;b.ent_curse(side,slot);}
            4=>{b.battler_mut(side,slot).bound=3;b.ent_wrap(side,slot);}
            5|6=>{b.weather=if kind==5 {3} else {4};b.weather_turns=5;b.ent_weather(&d,&[(side,slot)]);}
            7|8=>{let actor=b.battler_mut(side,slot);actor.seeded=true;actor.seeded_by=Some((side.other(),0));
                if kind==8 {actor.mon.ability=Some("LIQUID_OOZE".into());}b.ent_leech_seed(side,slot);}
            _=>{let actor=b.battler_mut(side,slot);actor.nightmare=true;actor.status=StatusCondition::Sleep(2);b.ent_nightmares(side,slot);}
        }
        let actor=b.battler(side,slot);assert!(actor.mon.hp<2000);
        assert_eq!(actor.bide_stored,37);assert_eq!(actor.bide_source,Some((Side::Player,0)));assert_eq!(actor.sub_hp,1);
        let receiver=b.battler(side.other(),0);
        assert_eq!(receiver.bide_stored,if kind==8 {263} else {13});
        assert_eq!(receiver.bide_source,if kind==8 {Some((side,slot))} else {Some((Side::Player,0))});
    }}}
}

#[test]
fn trick_battle_type_gate_preserves_both_double_battlers_items() {
    let d=dex();let c=chart();
    for allowed in [false,true] {for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        let mut b=setup();b.messages.clear();b.trick_allowed=allowed;
        let target=1-slot;
        b.battler_mut(side,slot).mon.moves=vec![("TRICK".into(),10)];
        b.battler_mut(side,slot).mon.held_item=Some("CHOICE_BAND".into());
        b.battler_mut(side,slot).choiced=Some("TRICK".into());
        b.battler_mut(side.other(),target).choiced=Some("SPLASH".into());
        b.battler_mut(side.other(),target).mon.held_item=Some("SILK_SCARF".into());
        let before:Vec<_>=b.player.iter().chain(b.enemy.iter()).map(|b|b.mon.held_item.clone()).collect();
        let action=Action {side,slot,move_name:"TRICK".into(),target_side:side.other(),target,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        let succeeds=allowed && side==Side::Player;
        assert_eq!(b.battler(side,slot).mon.moves[0].1,9,"failed TRICK still spends PP");
        assert_eq!(b.battler(side,slot).mon.held_item.as_deref(),Some(if succeeds {"SILK_SCARF"} else {"CHOICE_BAND"}));
        assert_eq!(b.battler(side.other(),target).mon.held_item.as_deref(),Some(if succeeds {"CHOICE_BAND"} else {"SILK_SCARF"}));
        assert_eq!(b.messages.iter().any(|text|text=="But it failed!"),!succeeds);
        assert_eq!(b.battler(side,slot).choiced,if succeeds {None} else {Some("TRICK".into())});
        assert_eq!(b.battler(side.other(),target).choiced,if succeeds {None} else {Some("SPLASH".into())});
        if !succeeds {
            assert_eq!(b.player.iter().chain(b.enemy.iter()).map(|b|b.mon.held_item.clone()).collect::<Vec<_>>(),before);
        }
    }}}
}

/// HELPING_HAND: the ally's damage ×15/10 for the turn
/// (battle_script_commands.c:1219).
#[test]
fn helping_hand_boosts_ally_damage() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    // Measure the plain TACKLE hit first.
    // Now the boosted turn: slot 0 helps, slot 1 tackles.
    b.phase = DPhase::Choose { slot: 0 };
    let before = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "HELPING_HAND", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let boosted = before - b.enemy[0].mon.hp;
    let mv = d.move_("TACKLE").unwrap();
    let (base, _) = calc_damage_ctx(
        &d, &c, &b.player[1].mon, &b.player[1].stages, StatusCondition::None,
        &b.enemy[0].mon, &b.enemy[0].stages, mv,
    );
    let want = base as u32 * 15 / 10;
    assert_within_spread(boosted as u32, want, "helping hand ×15/10");
    assert!(
        b.messages.iter().any(|m| m.contains("is helping")),
        "the help line shows"
    );
}

// ── M517: the shared ability hooks in the doubles engine ────────────────

/// The `setup()` pair with a caller-chosen dex/chart (the ability tests
/// below loop seeds and must not reload the JSON per iteration).
#[test]
fn studio_opponent_hp_actual_double_damage_ignores_neighbor() {
    let mut d=dex();let c=chart();
    let rules=serde_json::json!([{"kind":"damage_dealt","opponent_hp_at_least":25,"opponent_hp_at_most":50,"percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","opponent_hp_at_least":25,"opponent_hp_at_most":50,"percent":50,"hp_at_most":100,"category":"any","move_type":null}]);
    d.set_preview_abilities(&serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Opponent HP range.","rules":rules.clone()}}).to_string()).unwrap();
    d.set_preview_held_items(&serde_json::json!({"STUDIO_PAIR_ITEM":{"display":"PAIR","consume":false,"rules":rules}}).to_string()).unwrap();
    let run=|held:bool,defensive:bool,enabled:bool,hp:u16,neighbor:bool| {
        let mut b=ability_setup(&d,&c,42);
        for v in &mut b.player {v.mon.ability=None;}for v in &mut b.enemy {v.mon.ability=None;}
        b.player[0].mon.speed=999;
        for v in b.player.iter_mut().chain(b.enemy.iter_mut()) {v.mon.max_hp=1000;v.mon.hp=1000;}
        let target=if defensive {&mut b.player[0].mon}else{&mut b.enemy[0].mon};target.hp=hp;
        if neighbor {b.player[1].mon.hp=250;b.enemy[1].mon.hp=250;}
        let before=b.enemy[0].mon.hp;
        if enabled {let owner=if defensive {&mut b.enemy[0].mon}else{&mut b.player[0].mon};if held {owner.held_item=Some("STUDIO_PAIR_ITEM".into());}else{owner.ability=Some("STUDIO_PAIR".into());}}
        b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
        before-b.enemy[0].mon.hp
    };
    for held in [false,true] {for defensive in [false,true] {for neighbor in [false,true] {
        for hp in [249,250,500,501,1000] {
            let control=run(held,defensive,false,hp,neighbor);let changed=run(held,defensive,true,hp,neighbor);assert!(control>0);
            if (250..=500).contains(&hp) {if defensive {assert!(changed<control);}else{assert!(changed>control);}}
            else {assert_eq!(changed,control,"held={held} defensive={defensive} hp={hp} neighbor={neighbor}");}
        }
    }}}
}

#[test]
fn studio_opponent_status_actual_double_damage_ignores_neighbor() {
    let mut d=dex();let c=chart();
    let rules=serde_json::json!([{"kind":"damage_dealt","opponent_status":"poison","percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","opponent_status":"poison","percent":50,"hp_at_most":100,"category":"any","move_type":null}]);
    d.set_preview_abilities(&serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Opponent status.","rules":rules.clone()}}).to_string()).unwrap();
    d.set_preview_held_items(&serde_json::json!({"STUDIO_PAIR_ITEM":{"display":"PAIR","consume":false,"rules":rules}}).to_string()).unwrap();
    let run=|held:bool,defensive:bool,enabled:bool,poisoned:bool,neighbor:bool| {
        let mut b=ability_setup(&d,&c,42);
        for v in &mut b.player {v.mon.ability=None;}for v in &mut b.enemy {v.mon.ability=None;}
        b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
        if poisoned {let target=if defensive {&mut b.player[0].mon}else{&mut b.enemy[0].mon};target.status=Some(StatusCondition::Poison);}
        if neighbor {b.player[1].mon.status=Some(StatusCondition::Poison);b.enemy[1].mon.status=Some(StatusCondition::Poison);}
        if enabled {let owner=if defensive {&mut b.enemy[0].mon}else{&mut b.player[0].mon};if held {owner.held_item=Some("STUDIO_PAIR_ITEM".into());}else{owner.ability=Some("STUDIO_PAIR".into());}}
        b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
        900-b.enemy[0].mon.hp
    };
    for held in [false,true] {for defensive in [false,true] {
        let plain=run(held,defensive,false,false,false);assert!(plain>0);
        assert_eq!(run(held,defensive,true,false,false),plain);
        assert_eq!(run(held,defensive,true,false,true),run(held,defensive,false,false,true));
        // Compare identical status/turn setups so poison residual cannot fake a bonus.
        let control=run(held,defensive,false,true,false);let changed=run(held,defensive,true,true,false);
        if defensive {assert!(changed<control);}else{assert!(changed>control);}
    }}
}

#[test]
fn studio_status_damage_uses_holder_in_double() {
    let mut d=dex();let c=chart();
    d.set_preview_abilities(&serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Rain power.","rules":[{"kind":"damage_dealt","self_status":"poison","percent":200,"hp_at_most":100,"category":"any","move_type":null}]}}).to_string()).unwrap();
    let run=|status:Option<StatusCondition>| {
        let mut b=ability_setup(&d,&c,42);b.player[0].mon.status=status;
        b.player[0].mon.ability=Some("STUDIO_CLIMATE".into());
        b.player[1].mon.ability=None;
        b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
        b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
        900-b.enemy[0].mon.hp
    };
    let plain=run(None);assert!(plain>0);assert!(run(Some(StatusCondition::Poison))>plain);
    assert_eq!(run(Some(StatusCondition::None)),plain);
}

#[test]
fn studio_weather_damage_uses_effective_weather_in_double() {
    let mut d=dex();let c=chart();
    d.set_preview_abilities(&serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Rain power.","rules":[{"kind":"damage_dealt","weather":"rain","percent":200,"hp_at_most":100,"category":"any","move_type":null}]}}).to_string()).unwrap();
    let run=|weather:u8,suppress:Option<&str>| {
        let mut b=ability_setup(&d,&c,42);b.weather=weather;b.weather_turns=5;
        b.player[0].mon.ability=Some("STUDIO_CLIMATE".into());
        b.player[1].mon.ability=suppress.map(String::from);
        b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
        b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
        900-b.enemy[0].mon.hp
    };
    let plain=run(0,None);assert!(plain>0);assert!(run(1,None)>plain);
    for ability in ["CLOUD_NINE","AIR_LOCK"] {assert_eq!(run(1,Some(ability)),plain);}
    assert_eq!(run(2,None),plain);
}

/// STURDY stops an OHKO move in the doubles engine too
/// (battle_script_commands.c:7127).
#[test]
fn sturdy_blocks_ohko_in_doubles() {
    let d = dex();
    let c = chart();
    let survives = |ability: Option<&str>| -> (bool, bool) {
        let mut b = ability_setup(&d, &c, 42);
        b.enemy[0].mon.ability = ability.map(String::from);
        b.choose_action(&d, &c, 0, "FISSURE", 0);
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        let guarded = b.messages.iter().any(|m| m.contains("protected by STURDY"));
        (b.enemy[0].mon.hp > 0, guarded)
    };
    let (alive, guarded) = survives(Some("STURDY"));
    assert!(alive && guarded, "STURDY turns FISSURE aside");
}
