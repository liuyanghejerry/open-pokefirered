//! Ability effects regression tests.

use super::*;

#[test]
fn attract_accuracy_precedes_oblivious_gender_and_repeat_and_passes_substitutes() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for seed in 0..8 {for guard in 0..4 {for gate in 0..5 {
        let mut b=setup();b.messages.clear();b.rng=EncounterRng::new(seed);
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("ATTRACT".into(),5)];actor.mon.personality=255;actor.mon.ability=None;
        let target=b.battler_mut(side.other(),0);target.mon.ability=if gate==1 {Some("OBLIVIOUS".into())} else {None};
        target.mon.held_item=None;target.stages.evasion=6;
        target.mon.personality=if gate==2 {255} else {0};
        if gate==3 {target.mon.species="MAGNEMITE".into();}
        target.sub_hp=if guard==1 {20} else {0};target.protected=guard==2;
        target.always_hit=if guard==3 {2} else {0};target.sure_hit_by=(guard==3).then_some((side,slot));
        target.infatuated=gate==4;target.infatuated_by=(gate==4).then_some((side,1-slot));
        let mut predicted=b.rng.clone();let hit=guard==3 || (guard!=2 && predicted.next(100)<33);
        let action=Action {side,slot,move_name:"ATTRACT".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),u64::from(guard<2));
        let success=hit && gate==0;let target=b.battler(side.other(),0);
        assert_eq!(target.infatuated,success || gate==4);
        assert_eq!(target.infatuated_by,if success {Some((side,slot))} else if gate==4 {Some((side,1-slot))} else {None});
        assert_eq!(target.sub_hp,if guard==1 {20} else {0});
        assert_eq!(b.battler(side,slot).mon.moves[0].1,4);
        assert_eq!(b.messages.iter().any(|m|m.contains("OBLIVIOUS")),hit && gate==1);
        if guard==2 {assert!(b.messages.iter().any(|m|m.ends_with("protected itself!")));}
        else if !hit {assert!(b.messages.iter().any(|m|m.ends_with("attack missed!")));}
        else if gate==0 {assert!(b.messages.iter().any(|m|m.ends_with("\nfell in love!")));}
        else if gate!=1 {assert!(b.messages.iter().any(|m|m=="But it failed!"));}
        if guard<2 {saw_hit|=hit;saw_miss|=!hit;}
    }}}}}
    assert!(saw_hit && saw_miss);
}

#[test]
fn double_secondary_flinch_uses_native_roll_order_immunity_and_action_order() {
    let mut b = setup();
    let seeds: Vec<_> = [0, 1, 29, 30, 31, 59, 60, 61, 99].into_iter().map(|roll|
        (0..10000).find(|s| EncounterRng::new(*s).next(100) == roll).unwrap()).collect();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for target_slot in 0..2 {
        for target_first in [false, true] { for guard in 0..9 { for chance in [0, 30, 100] {
            for &seed in &seeds {
                b.messages.clear(); b.safeguard = [0, 0];
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.ability = None; x.flinched = false;
                }
                if guard == 6 {b.battler_mut(side,slot).mon.ability=Some("SERENE_GRACE".into());}
                let target=b.battler_mut(side.other(),target_slot);target.mon.nickname="TARGET".into();
                target.mon.ability=match guard {1=>Some("SHIELD_DUST"),2|8=>Some("INNER_FOCUS"),_=>None}.map(str::to_string);
                if guard==4 {target.mon.hp=0;} target.flinched=guard==7 || guard==8;
                if guard==5 {b.safeguard[side_index(side.other())]=5;}
                b.last_order=[0,1,2,3];
                let index=if target_first {battler_index(side.other(),target_slot)} else {battler_index(side,slot)};
                let first=b.last_order.iter().position(|i|*i==index).unwrap();b.last_order.swap(0,first);
                b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
                let percent=u32::from(chance)*if guard==6 {2} else {1};
                let gate=expected.next(100)<=percent && !matches!(guard,1|3|4);
                let new_flinch=gate && !matches!(guard,2|8) && !target_first;
                let prevention=gate && guard==2 && percent>=100;
                let action=Action {side,slot,move_name:"HEADBUTT".into(),target_side:side.other(),target:target_slot,
                    is_switch:false,is_item:false,item:None};
                b.secondary_flinch(&action,side.other(),target_slot,guard==3,chance);
                let label=format!("{side:?}/{slot}/{target_slot}/{target_first}/{guard}/{chance}/{seed}");
                assert_eq!(b.battler(side.other(),target_slot).flinched,guard==7 || guard==8 || new_flinch,"{label}");
                let name=if side==Side::Player {"Foe TARGET"} else {"TARGET"};
                assert_eq!(b.messages,if prevention {vec![format!("{name}'s INNER FOCUS\nprevents flinching!")]} else {vec![]},"{label}");
                assert_eq!(b.rng.calls(),expected.calls(),"{label}");assert_eq!(b.rng.state(),expected.state(),"{label}");
            }
        }}}
    }}}
    // Headbutt has no King's Rock flag; separately exercise a flagged
    // move with a successful item draw in both action-order directions.
    let d=dex();let mv=d.move_("SCRATCH").unwrap();assert!(mv.kings_rock);
    let seed=(0..10000).find(|s|EncounterRng::new(*s).next(100)<10).unwrap();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for target_slot in 0..2 {for target_first in [false,true] {
        b.battler_mut(side,slot).mon.held_item=Some("KINGS_ROCK".into());
        let target=b.battler_mut(side.other(),target_slot);target.mon.hp=100;target.mon.ability=None;target.flinched=false;
        b.last_order=[0,1,2,3];
        let index=if target_first {battler_index(side.other(),target_slot)} else {battler_index(side,slot)};
        let first=b.last_order.iter().position(|i|*i==index).unwrap();b.last_order.swap(0,first);
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();expected.next(100);
        let action=Action {side,slot,move_name:"SCRATCH".into(),target_side:side.other(),target:target_slot,
            is_switch:false,is_item:false,item:None};
        b.move_end_attacker_item(&action,side.other(),target_slot,mv,20,true,"actor");
        assert_eq!(b.battler(side.other(),target_slot).flinched,!target_first);
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}}
}

#[test]
fn double_contact_and_synchronize_use_native_status_and_prevention_strings() {
    let d = dex(); let mut b = setup();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for (ability, effect) in [("EFFECT_SPORE", "made"), ("POISON_POINT", "poisoned"),
            ("FLAME_BODY", "burned"), ("STATIC", "paralyzed")] {
            b.messages.clear();
            for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                x.mon.hp = 160; x.mon.ability = None; x.mon.held_item = None; x.status = StatusCondition::None;
                x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.uproar = 0;
            }
            let actor = b.battler_mut(side, slot); actor.mon.nickname = "HOLDER".into(); actor.mon.ability = Some("SYNCHRONIZE".into());
            let source = b.battler_mut(side.other(), slot); source.mon.nickname = "SOURCE".into(); source.mon.ability = Some(ability.into());
            let seed = (0..10000).find(|seed| {
                let mut r = EncounterRng::new(*seed);
                if ability != "EFFECT_SPORE" { return r.next(3) == 0; }
                if r.next(10) != 0 { return false; }
                let mut pick = r.next(4); while pick == 0 { pick = r.next(4); } pick == 1
            }).unwrap(); b.rng = EncounterRng::new(seed);
            let action = Action { side, slot, move_name: "SCRATCH".into(), target_side: side.other(), target: slot,
                is_switch: false, is_item: false, item: None };
            b.move_end_other_hook(&d, &action, side.other(), slot, d.move_("SCRATCH").unwrap(), 20, "unused", "unused");
            let holder = if side == Side::Enemy { "Foe HOLDER" } else { "HOLDER" };
            let source = if side == Side::Player { "Foe SOURCE" } else { "SOURCE" };
            let contact = match effect {
                "made" => format!("{source}'s EFFECT SPORE\nmade {holder} sleep!"),
                "poisoned" => format!("{source}'s POISON POINT\npoisoned {holder}!"),
                "burned" => format!("{source}'s FLAME BODY\nburned {holder}!"),
                _ => format!("{source}'s STATIC\nparalyzed {holder}!\\lIt may be unable to move!"),
            };
            let mut expected = vec![contact];
            if effect != "made" { expected.push(format!("{holder}'s SYNCHRONIZE\n{effect} {source}!{}",
                if effect == "paralyzed" { r"\lIt may be unable to move!" } else { "" })); }
            assert_eq!(b.messages, expected, "{side:?}/{slot}/{ability}");
        }
        for from_contact in [false, true] { for (status, prevention, type_name, verb) in [
            (StatusCondition::Poison, "IMMUNITY", "TYPE_STEEL", "poisoned"),
            (StatusCondition::Burn, "WATER_VEIL", "TYPE_FIRE", "burned"),
            (StatusCondition::Paralysis, "LIMBER", "TYPE_NORMAL", "paralyzed"),
        ] { for mode in 0..6 {
            b.messages.clear();
            let holder = b.battler_mut(side, slot); holder.mon.hp = 160; holder.mon.nickname = "HOLDER".into();
            holder.mon.ability = Some("SYNCHRONIZE".into()); holder.status = status;
            let receiver = b.battler_mut(side.other(), slot); receiver.mon.hp = if mode == 4 { 0 } else { 160 };
            receiver.mon.nickname = "SOURCE".into(); receiver.status = if mode == 3 || mode == 5 { StatusCondition::Burn } else { StatusCondition::None };
            receiver.mon.ability = (mode == 1 || mode == 3 || mode == 4).then(|| prevention.into());
            receiver.mon.type_ids = vec![d.type_id(if mode == 2 { type_name } else { "TYPE_NORMAL" }).unwrap()];
            let holder = if side == Side::Enemy { "Foe HOLDER" } else { "HOLDER" };
            let source = if side == Side::Player { "Foe SOURCE" } else { "SOURCE" };
            let expected = match mode {
                1 | 3 => { let prevention = prevention.replace('_', " ");
                    Some(if from_contact { format!("{holder}'s SYNCHRONIZE\nprevents {source}'s\n{prevention} from working!") }
                        else { format!("{source}'s {prevention}\nprevents {holder}'s\nSYNCHRONIZE from working!") }) },
                2 if status != StatusCondition::Paralysis => Some(format!("{holder}'s SYNCHRONIZE\nhad no effect on {source}!")),
                4 | 5 => None,
                _ => Some(format!("{holder}'s SYNCHRONIZE\n{verb} {source}!{}",
                    if status == StatusCondition::Paralysis { r"\lIt may be unable to move!" } else { "" })),
            };
            b.rng = EncounterRng::new(42); let rng = b.rng.clone();
            b.synchronize_reflect(&d, from_contact, side, slot, side.other(), slot, &status);
            assert_eq!(b.messages, expected.into_iter().collect::<Vec<_>>(), "{side:?}/{slot}/{from_contact}/{status:?}/{mode}");
            assert_eq!(b.rng.state(), rng.state()); assert_eq!(b.rng.calls(), rng.calls());
        }}}
    }}
}

#[test]
fn double_rough_skin_bide_record_reaches_release_and_source_fallback() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for target_slot in 0..2 { for lethal in [false, true] {
        let mut b = setup(); b.messages.clear();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
            x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
        }
        let actor = b.battler_mut(side, slot); actor.bide_phase = 1; actor.bide_stored = 7;
        actor.bide_source = Some((side, slot ^ 1)); actor.took_phys = 23; actor.took_spec = 31;
        let source = b.battler_mut(side.other(), target_slot); source.mon.hp = 100;
        source.mon.ability = Some("ROUGH_SKIN".into()); source.always_hit = 2; source.sure_hit_by = Some((side, slot));
        let action = Action { side, slot, move_name: "SCRATCH".into(), target_side: side.other(), target: target_slot,
            is_switch: false, is_item: false, item: None };
        // Exercise the damage + move-end path with a prepared Bide tracker,
        // then the normal release gate; this is not a legal move-choice fixture.
        assert!(b.strike_with_fixed_damage(&d, &c, &action, side.other(), target_slot,
            d.move_("SCRATCH").unwrap(), false, Some(if lethal { 1000 } else { 16 })));
        let actor = b.battler_mut(side, slot);
        assert_eq!(actor.mon.hp, 150); assert_eq!(actor.bide_stored, 17);
        assert_eq!(actor.bide_source, Some((side.other(), target_slot)));
        assert_eq!((actor.took_phys, actor.took_spec), (23, 31)); actor.bide_phase = 3;
        let release = Action { move_name: "BIDE".into(), target: target_slot ^ 1, ..action };
        b.execute_action(&d, &c, &release);
        assert_eq!(b.battler(side, slot).bide_phase, 0); assert_eq!(b.battler(side, slot).bide_stored, 0);
        assert_eq!(b.battler(side.other(), target_slot).mon.hp, if lethal { 0 } else { 50 });
        assert_eq!(b.battler(side.other(), target_slot ^ 1).mon.hp, if lethal { 126 } else { 160 });
        assert_eq!(b.battler(side, slot ^ 1).mon.hp, 160);
    }}}}
}

#[test]
fn double_contact_synchronize_reflects_only_to_living_status_source() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for (ability, pick) in [("STATIC", 3), ("POISON_POINT", 2), ("FLAME_BODY", 4),
            ("EFFECT_SPORE", 1), ("EFFECT_SPORE", 2), ("EFFECT_SPORE", 3)] {
            let seed = (0..10000).find(|seed| {
                let mut r = EncounterRng::new(*seed);
                if ability != "EFFECT_SPORE" { return r.next(3) == 0; }
                if r.next(10) != 0 { return false; }
                let mut selected = r.next(4); while selected == 0 { selected = r.next(4); }
                selected == pick
            }).unwrap();
            for mode in 0..8 {
                let mut b = setup(); b.messages.clear();
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
                    x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
                }
                let actor = b.battler_mut(side, slot);
                actor.mon.level = 30; actor.mon.moves = vec![("GUILLOTINE".into(), 20)];
                actor.mon.ability = (mode != 5).then(|| "SYNCHRONIZE".into());
                if mode == 2 { actor.status = StatusCondition::Burn; }
                let target = b.battler_mut(side.other(), slot);
                target.mon.level = 30; target.mon.hp = if mode == 7 { 1 } else { 100 };
                target.endured = mode != 1; target.mon.ability = Some(ability.into());
                target.always_hit = 2; target.sure_hit_by = Some((side, slot));
                if mode == 3 { target.mon.type_ids = vec![d.type_id(match pick {
                    2 => "TYPE_STEEL", 4 => "TYPE_FIRE", 3 => "TYPE_GROUND", _ => "TYPE_GRASS",
                }).unwrap()]; }
                if mode == 4 { target.status = StatusCondition::Burn; }
                if mode == 6 { target.sub_hp = 10; }
                b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone();
                let contact = mode != 6 && mode != 7;
                let inflict = contact && mode != 2;
                let status = if contact {
                    if ability == "EFFECT_SPORE" {
                        assert_eq!(expected.next(10), 0);
                        let mut selected = expected.next(4); while selected == 0 { selected = expected.next(4); }
                        assert_eq!(selected, pick);
                    } else { assert_eq!(expected.next(3), 0); }
                    if inflict { match pick {
                        1 => StatusCondition::Sleep(expected.next(4) as u8 + 2),
                        2 => StatusCondition::Poison, 3 => StatusCondition::Paralysis, _ => StatusCondition::Burn,
                    }} else { StatusCondition::Burn }
                } else { StatusCondition::None };
                let reflect = inflict && pick != 1 && mode != 1 && mode != 4 && mode != 5
                    && !(mode == 3 && (pick == 2 || pick == 4));
                let action = Action { side, slot, move_name: "GUILLOTINE".into(), target_side: side.other(),
                    target: slot, is_switch: false, is_item: false, item: None };
                b.execute_action(&d, &c, &action);
                let label = format!("{side:?}/{slot}/{ability}/{pick}/{mode}");
                assert_eq!(b.battler(side, slot).status, status, "{label}");
                assert_eq!(b.battler(side.other(), slot).status,
                    if mode == 4 { StatusCondition::Burn } else if reflect { status } else { StatusCondition::None }, "{label}");
                assert_eq!(b.battler(side, slot ^ 1).status, StatusCondition::None, "{label}");
                assert_eq!(b.battler(side.other(), slot ^ 1).status, StatusCondition::None, "{label}");
                assert_eq!(b.rng.calls(), expected.calls(), "{label}"); assert_eq!(b.rng.state(), expected.state(), "{label}");
                assert_eq!(b.messages.iter().any(|m| m.contains("'s SYNCHRONIZE\n") && (m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed "))), reflect, "{label}");
                if reflect {
                    let contact = b.messages.iter().position(|m| m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed ") || m.contains(" sleep!")).unwrap();
                    let bounce = b.messages.iter().position(|m| m.contains("'s SYNCHRONIZE\n") && (m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed "))).unwrap();
                    assert!(contact < bounce, "{label}");
                }
            }
        }
    }}
}

#[test]
fn double_synchronize_receiver_immunity_matches_native_primary_effect() {
    let d = dex(); let mut b = setup();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for status in [StatusCondition::Poison, StatusCondition::Burn, StatusCondition::Paralysis,
            StatusCondition::Sleep(3), StatusCondition::Freeze] {
            for guard in 0..16 {
                b.messages.clear(); b.safeguard = [0, 0];
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.ability = None; x.mon.held_item = None; x.sub_hp = 0;
                    x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
                }
                let holder = b.battler_mut(side, slot); holder.mon.ability = Some("SYNCHRONIZE".into());
                holder.status = status; if guard == 15 { holder.mon.hp = 0; }
                let receiver = b.battler_mut(side.other(), slot);
                receiver.mon.ability = match guard {
                    2 => Some("IMMUNITY"), 3 => Some("WATER_VEIL"), 4 => Some("LIMBER"),
                    10 => Some("SHIELD_DUST"), 13 => Some("SYNCHRONIZE"), _ => None,
                }.map(str::to_string);
                receiver.mon.type_ids = vec![d.type_id(match guard {
                    5 => "TYPE_POISON", 6 => "TYPE_STEEL", 7 => "TYPE_FIRE", 8 => "TYPE_GROUND", 9 => "TYPE_ELECTRIC", _ => "TYPE_NORMAL",
                }).unwrap()];
                if guard == 11 { receiver.status = StatusCondition::Poison; }
                if guard == 12 { receiver.mon.hp = 0; }
                if guard == 14 { receiver.sub_hp = 10; } // Affects-user reflection ignores user substitute.
                if guard == 10 { b.safeguard[side_index(side.other())] = 5; }
                let reflected = !matches!(status, StatusCondition::Sleep(_) | StatusCondition::Freeze)
                    && guard != 11 && guard != 12 && match status {
                        StatusCondition::Poison => !matches!(guard, 2 | 5 | 6),
                        StatusCondition::Burn => !matches!(guard, 3 | 7),
                        StatusCondition::Paralysis => guard != 4, _ => false,
                    };
                b.rng = EncounterRng::new(42); let expected = b.rng.clone();
                b.synchronize_reflect(&d, false, side, slot, side.other(), slot, &status);
                let label = format!("{side:?}/{slot}/{status:?}/{guard}");
                assert_eq!(b.battler(side.other(), slot).status,
                    if guard == 11 { StatusCondition::Poison } else if reflected { status } else { StatusCondition::None }, "{label}");
                assert_eq!(b.messages.iter().any(|m| m.contains("'s SYNCHRONIZE\n") && (m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed "))), reflected, "{label}");
                assert_eq!(b.rng.calls(), expected.calls()); assert_eq!(b.rng.state(), expected.state());
            }
        }
    }}
}

#[test]
fn double_contact_statuses_follow_native_immunity_and_sleep_rng() {
    let d = dex(); let mut b = setup();
    let mv = d.move_("SCRATCH").unwrap();
    let mut durations = [false; 4]; let mut rerolled = false;
    let mut successes = 0; let mut rejected = 0;
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for ability in ["STATIC", "POISON_POINT", "FLAME_BODY", "EFFECT_SPORE"] {
            for guard in 0..14 { for sample in 0..512u32 {
                b.messages.clear(); b.safeguard = [0, 0];
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
                    x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
                    x.charging = false; x.locked_action = None; x.bide_phase = 0; x.bide_stored = 0;
                    x.bide_source = None; x.rampage_left = 0; x.rollout_count = 0; x.uproar = 0;
                }
                let actor = b.battler_mut(side, slot);
                actor.charging = true; actor.bide_phase = 2; actor.bide_stored = 50;
                actor.rampage_left = 2; actor.rollout_count = 2;
                actor.mon.ability = match guard {
                    2 => Some("LIMBER"), 3 => Some("IMMUNITY"), 4 => Some("WATER_VEIL"),
                    5 => Some("INSOMNIA"), 6 => Some("VITAL_SPIRIT"),
                    10 => Some("SHIELD_DUST"), 12 => Some("SOUNDPROOF"), _ => None,
                }.map(str::to_string);
                actor.mon.type_ids = vec![d.type_id(match guard {
                    7 => "TYPE_FIRE", 8 => "TYPE_POISON", 9 => "TYPE_STEEL", 13 => "TYPE_GRASS", _ => "TYPE_NORMAL",
                }).unwrap()];
                if guard == 1 { actor.status = StatusCondition::Burn; }
                if guard == 10 { b.safeguard[side_index(side)] = 5; }
                if guard == 11 || guard == 12 { b.battler_mut(side, slot ^ 1).uproar = 2; }
                b.battler_mut(side.other(), slot).mon.ability = Some(ability.into());
                let seed = sample.wrapping_mul(0x9e37_79b9);
                b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone();
                // Independent transcription of battle_util.c and SetMoveEffect:
                // ability roll, optional nonzero status pick, acceptance, duration.
                let selected = if ability == "EFFECT_SPORE" {
                    if expected.next(10) == 0 {
                        let mut pick = expected.next(4);
                        while pick == 0 { rerolled = true; pick = expected.next(4); }
                        Some(pick)
                    } else { None }
                } else if expected.next(3) == 0 {
                    Some(match ability { "POISON_POINT" => 2, "FLAME_BODY" => 4, _ => 3 })
                } else { None };
                let accepted = selected.is_some_and(|pick| guard != 1 && match pick {
                    1 => !matches!(guard, 5 | 6 | 11),
                    2 => !matches!(guard, 3 | 8 | 9),
                    3 => guard != 2,
                    4 => !matches!(guard, 4 | 7), _ => unreachable!(),
                });
                let expected_status = if accepted {
                    match selected.unwrap() {
                        1 => { let turns = expected.next(4) as u8 + 2; durations[(turns - 2) as usize] = true; StatusCondition::Sleep(turns) },
                        2 => StatusCondition::Poison, 3 => StatusCondition::Paralysis, _ => StatusCondition::Burn,
                    }
                } else if guard == 1 { StatusCondition::Burn } else { StatusCondition::None };
                let sleeping = matches!(expected_status, StatusCondition::Sleep(_));
                let action = Action { side, slot, move_name: "SCRATCH".into(), target_side: side.other(),
                    target: slot, is_switch: false, is_item: false, item: None };
                b.move_end_other_hook(&d, &action, side.other(), slot, mv, 20, "actor", "target");
                let actor = b.battler(side, slot); let label = format!("{side:?}/{slot}/{ability}/{guard}/{sample}");
                assert_eq!(actor.status, expected_status, "{label}");
                assert_eq!(actor.charging, !sleeping, "{label}");
                assert_eq!((actor.bide_phase, actor.bide_stored, actor.rampage_left, actor.rollout_count),
                    if sleeping { (0, 0, 0, 0) } else { (2, 50, 2, 2) }, "{label}");
                assert_eq!(b.rng.calls(), expected.calls(), "{label}"); assert_eq!(b.rng.state(), expected.state(), "{label}");
                assert_eq!(b.messages.iter().any(|m| m.contains("\npoisoned ") || m.contains("\nburned ") || m.contains("\nparalyzed ") || m.contains(" sleep!")), accepted, "{label}");
                successes += usize::from(accepted); rejected += usize::from(selected.is_some() && !accepted);
            }}
        }
    }}
    assert!(durations.into_iter().all(|seen| seen)); assert!(rerolled && successes > 0 && rejected > 0);
}

#[test]
fn double_ohko_effect_spore_uses_accepted_status_rng_in_real_actions() {
    let d = dex(); let c = chart(); let mut samples = Vec::new();
    for pick in 1..=3 { for turns in if pick == 1 { vec![2, 3, 4, 5] } else { vec![0] } {
        let seed = (0..10000).find(|seed| {
            let mut r = EncounterRng::new(*seed);
            if r.next(10) != 0 { return false; }
            let mut selected = r.next(4); while selected == 0 { selected = r.next(4); }
            selected == pick && (pick != 1 || r.next(4) as u8 + 2 == turns)
        }).unwrap();
        samples.push((seed, pick, turns));
    }}
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for guard in 0..6 {
        for &(seed, pick, turns) in &samples {
            let mut b = setup(); b.messages.clear(); b.safeguard = [0, 0];
            for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
                x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
            }
            let actor = b.battler_mut(side, slot);
            actor.mon.level = 30; actor.mon.moves = vec![("GUILLOTINE".into(), 20)];
            if guard == 1 { actor.status = StatusCondition::Burn; }
            actor.mon.ability = match guard {
                2 => Some(match pick { 1 => "INSOMNIA", 2 => "IMMUNITY", _ => "LIMBER" }),
                3 => Some("SHIELD_DUST"), 5 => Some("SOUNDPROOF"), _ => None,
            }.map(str::to_string);
            if guard == 3 { b.safeguard[side_index(side)] = 5; }
            if guard == 4 || guard == 5 { b.battler_mut(side, slot ^ 1).uproar = 2; }
            let target = b.battler_mut(side.other(), slot);
            target.mon.level = 30; target.mon.hp = 100; target.mon.ability = Some("EFFECT_SPORE".into());
            target.always_hit = 2; target.sure_hit_by = Some((side, slot));
            b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone();
            assert_eq!(expected.next(10), 0);
            let mut selected = expected.next(4); while selected == 0 { selected = expected.next(4); }
            assert_eq!(selected, pick);
            let accepted = guard != 1 && guard != 2 && !(guard == 4 && pick == 1);
            let status = if accepted { match pick {
                1 => { assert_eq!(expected.next(4) as u8 + 2, turns); StatusCondition::Sleep(turns) },
                2 => StatusCondition::Poison, _ => StatusCondition::Paralysis,
            }} else if guard == 1 { StatusCondition::Burn } else { StatusCondition::None };
            let action = Action { side, slot, move_name: "GUILLOTINE".into(), target_side: side.other(),
                target: slot, is_switch: false, is_item: false, item: None };
            b.execute_action(&d, &c, &action);
            let label = format!("{side:?}/{slot}/{guard}/{pick}/{turns}");
            assert_eq!(b.battler(side.other(), slot).mon.hp, 0, "{label}");
            assert_eq!(b.battler(side, slot).status, status, "{label}");
            assert_eq!(b.rng.calls(), expected.calls(), "{label}"); assert_eq!(b.rng.state(), expected.state(), "{label}");
        }
    }}}
}

#[test]
fn double_color_change_ignores_struggle_even_on_a_surviving_target() {
    let d = dex(); let mut b = setup(); b.messages.clear();
    b.enemy[0].mon.ability = Some("COLOR_CHANGE".into());
    let grass = d.type_id("TYPE_GRASS").unwrap(); b.enemy[0].mon.type_ids = vec![grass];
    let action = Action { side: Side::Player, slot: 0, move_name: "STRUGGLE".into(),
        target_side: Side::Enemy, target: 0, is_switch: false, is_item: false, item: None };
    let mv = d.move_("STRUGGLE").unwrap();
    b.move_end_other_hook(&d, &action, Side::Enemy, 0, mv, 10, "actor", "target");
    assert_eq!(b.enemy[0].mon.type_ids, vec![grass]);
    assert!(!b.messages.iter().any(|m| m.contains("COLOR CHANGE")));
}

#[test]
fn status_protection_immunity_substitute_and_misses_do_not_queue_success() {
    let d=dex();let c=chart();
    for guard in 0..4 {
        let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
        b.player[0].mon.moves=vec![("THUNDER_WAVE".into(),20)];
        match guard {0=>b.enemy[0].protected=true,1=>b.safeguard[1]=5,
            2=>b.enemy[0].sub_hp=30,_=>b.enemy[0]=DoubleBattler::new(Mon::new(&d,"SANDSHREW",30,&["TACKLE"]))}
        let action=Action{side:Side::Player,slot:0,move_name:"THUNDER_WAVE".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.enemy[0].status,StatusCondition::None,"guard {guard}");
        assert!(b.animation_queue.is_empty(),"guard {guard}");
        assert_eq!(b.player[0].mon.moves[0].1,19);
    }
    let mut misses=0;
    for seed in 0..16 {
        let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;b.rng=EncounterRng::new(seed);
        b.player[0].stages.accuracy=-6;b.enemy[0].stages.evasion=6;
        let action=Action{side:Side::Player,slot:0,move_name:"HYPNOSIS".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        if b.enemy[0].status==StatusCondition::None {misses+=1;assert!(b.animation_queue.is_empty());}
    }
    assert!(misses>0);
}

/// SWIFT_SWIM / CHLOROPHYLL (battle_main.c:3409-3421) decide the doubles
/// turn order too: the slower ally overtakes its partner in the right
/// weather, and only then.
#[test]
fn weather_ability_speed_reaches_doubles() {
    let d = dex();
    let c = chart();
    let leader = |weather: u8, ability: Option<&str>| -> String {
        let mut b = ability_setup(&d, &c, 42);
        b.weather = weather;
        b.player[1].mon.ability = ability.map(String::from);
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        b.messages
            .iter()
            .find(|m| m.contains(" used "))
            .cloned()
            .unwrap_or_default()
    };
    assert!(leader(0, None).contains("CHARMANDER"), "control: the faster ally leads");
    assert!(
        leader(1, Some("SWIFT_SWIM")).contains("SQUIRTLE"),
        "SWIFT_SWIM doubles the ally into the lead"
    );
    assert!(
        leader(2, Some("SWIFT_SWIM")).contains("CHARMANDER"),
        "...but only in rain"
    );
    assert!(
        leader(2, Some("CHLOROPHYLL")).contains("SQUIRTLE"),
        "CHLOROPHYLL leads in sunlight"
    );
}

/// CLEAR_BODY reaches the doubles stat-drop path (lower_stage).
#[test]
fn stat_drop_ability_reaches_doubles() {
    let d = dex();
    let c = chart();
    let foe_attack = |ability: Option<&str>| -> i8 {
        let mut b = ability_setup(&d, &c, 42);
        b.enemy[0].mon.ability = ability.map(String::from);
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        b.enemy[0].stages.attack
    };
    assert_eq!(foe_attack(None), -1, "control: GROWL lands on the foe");
    assert_eq!(foe_attack(Some("CLEAR_BODY")), 0, "CLEAR_BODY refuses it");
}

/// ROCK_HEAD swallows the recoil in the doubles engine
/// (data/battle_scripts_1.s:3901).
#[test]
fn rock_head_skips_recoil_in_doubles() {
    let d = dex();
    let c = chart();
    let run = |ability: Option<&str>| -> u16 {
        let mut b = ability_setup(&d, &c, 42);
        b.player[1].mon.ability = ability.map(String::from);
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TAKE_DOWN", 0);
        b.player[1].mon.hp
    };
    let plain = run(None);
    let rock = run(Some("ROCK_HEAD"));
    assert!(rock > plain, "ROCK_HEAD keeps the user's HP ({rock} > {plain})");
}

/// FLASH_FIRE in doubles: the fire hit is swallowed, the flag arms, and
/// the bearer's own fire move is ×1.5 (pokemon.c:2644).
#[test]
fn flash_fire_reaches_doubles() {
    let d = dex();
    let c = chart();
    // Absorb: an enemy EMBER aimed at the FLASH_FIRE ally. The foes know
    // nothing else, so the AI's only move is the fire one.
    let mut p1 = battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90);
    p1.ability = Some("FLASH_FIRE".into());
    let player = vec![battler(&d, "CHARMANDER", 30, &["GROWL"], 100), p1];
    let enemy = vec![
        battler(&d, "MEOWTH", 24, &["EMBER"], 10),
        battler(&d, "RATTATA", 24, &["EMBER"], 20),
    ];
    let mut b = doubles_with(&d, &c, player, enemy, 42);
    let hp_before = b.player[1].mon.hp;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.player[1].mon.hp, hp_before, "the fire hits were absorbed");
    assert!(b.player[1].flash_fire, "and armed the boost");
    assert!(b.messages.iter().any(|m| m.contains("FLASH FIRE")));

    // Boost: the armed flag multiplies the bearer's own EMBER.
    let damage = |armed: bool| -> u16 {
        let mut b = ability_setup(&d, &c, 42);
        b.player[1].mon.moves[0] = ("EMBER".to_string(), 30);
        b.player[1].flash_fire = armed;
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "EMBER", 0);
        before - b.enemy[0].mon.hp
    };
    let plain = damage(false);
    let armed = damage(true);
    assert!(plain > 0, "control: EMBER lands ({plain})");
    let want = plain as u32 * 15 / 10;
    assert!(
        armed as u32 <= want + 1 && armed as u32 + 1 >= want,
        "FLASH FIRE ×1.5 in doubles ({plain} → {armed}, want ~{want})"
    );
}

/// PRESSURE bills one extra PP per bearer the move's target class covers
/// (battle_script_commands.c:1123-1144): a MOVE_TARGET_BOTH move (SURF)
/// costs 3 with both foes holding it, 2 with one, 1 with none.
#[test]
fn pressure_bills_per_target_in_doubles() {
    let d = dex();
    let c = chart();
    let pp_after = |pressure: [bool; 2]| -> u8 {
        let mut b = ability_setup(&d, &c, 42);
        b.player[1].mon.moves[0] = ("SURF".to_string(), 30);
        for (i, on) in pressure.iter().enumerate() {
            b.enemy[i].mon.ability = Some(if *on { "PRESSURE" } else { "INTIMIDATE" }.into());
        }
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "SURF", 0);
        b.player[1]
            .mon
            .moves
            .iter()
            .find(|(n, _)| n == "SURF")
            .map(|(_, pp)| *pp)
            .unwrap_or(0)
    };
    assert_eq!(pp_after([false, false]), 29, "control: one PP");
    assert_eq!(pp_after([true, false]), 28, "one PRESSURE foe: two");
    assert_eq!(pp_after([true, true]), 27, "both: three");
    // The single-target case bills only the chosen foe.
    let mut b = ability_setup(&d, &c, 42);
    b.player[1].mon.moves[0] = ("TACKLE".to_string(), 30);
    for i in 0..2 {
        b.enemy[i].mon.ability = Some("PRESSURE".into());
    }
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let pp = b.player[1].mon.moves[0].1;
    assert_eq!(pp, 28, "a single-target move bills its one target");
}

/// TRACE copies one of the two living foes' abilities in doubles
/// (battle_util.c:2231-2288).
#[test]
fn trace_reaches_doubles() {
    let d = dex();
    let c = chart();
    let copied = |foe_ability: Option<&str>, other: Option<&str>| -> (Option<String>, bool) {
        let mut p0 = battler(&d, "PORYGON", 30, &["TACKLE"], 100);
        p0.ability = Some("TRACE".into());
        let player = vec![p0, battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90)];
        let mut e0 = battler(&d, "MEOWTH", 24, &["TACKLE"], 10);
        e0.ability = foe_ability.map(String::from);
        let mut e1 = battler(&d, "RATTATA", 24, &["TACKLE"], 20);
        e1.ability = other.map(String::from);
        let mut b=DoubleBattle::new_trainer(&d,&player,"TEST","TEST",0,vec![e0,e1],42);
        let traced = b.messages.iter().any(|m| m.contains("TRACED"));
        settle_intro(&mut b,&d,&c);assert!(b.messages.is_empty());
        (b.player[0].mon.ability.clone(), traced)
    };
    let (ability, traced) = copied(Some("LEVITATE"), Some("DAMP"));
    assert!(traced, "the trace line plays");
    assert!(
        matches!(ability.as_deref(), Some("LEVITATE" | "DAMP")),
        "copied one of the two foes ({ability:?})"
    );
    let (ability, traced) = copied(None, None);
    assert_eq!(ability.as_deref(), Some("TRACE"), "nothing to copy");
    assert!(!traced, "and no line");
}
