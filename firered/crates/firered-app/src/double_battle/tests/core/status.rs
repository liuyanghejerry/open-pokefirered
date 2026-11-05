//! Status regression tests.

use super::*;

#[test]
fn sky_attack_release_draws_flinch_and_only_stops_unspent_target() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for grace in [false,true] {for guard in 0..7 {for seed in 0..8 {
        let mut b=setup();b.messages.clear();
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("SKY_ATTACK".into(),1)];
        actor.mon.ability=if grace {Some("SERENE_GRACE".into())} else {None};
        let target=b.battler_mut(side.other(),0);target.mon.hp=5000;target.mon.max_hp=5000;
        target.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];target.mon.ability=Some("BATTLE_ARMOR".into());
        target.always_hit=2;target.sure_hit_by=Some((side,slot));
        let actor_index=battler_index(side,slot);let target_index=battler_index(side.other(),0);
        let first=b.last_order.iter().position(|i|*i==actor_index).unwrap();b.last_order.swap(0,first);
        if guard==5 {let p=b.last_order.iter().position(|i|*i==target_index).unwrap();b.last_order.swap(0,p);}
        let action=Action {side,slot,move_name:"SKY_ATTACK".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);assert!(!b.battler(side.other(),0).flinched);
        if guard==1 {b.battler_mut(side.other(),0).mon.ability=Some("SHIELD_DUST".into());}
        if guard==2 {b.battler_mut(side.other(),0).mon.ability=Some("INNER_FOCUS".into());}
        if guard==3 {b.battler_mut(side.other(),0).sub_hp=1;}
        if guard==4 {b.battler_mut(side.other(),0).mon.hp=1;}
        if guard==6 {b.safeguard[side_index(side.other())]=5;}
        b.rng=EncounterRng::new(seed);let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls+if guard==1 || guard==2 {3} else {2});
        let mut expected=EncounterRng::new(seed);
        if guard==1 || guard==2 {expected.next(65536);}expected.next(16);let roll=expected.next(100);
        assert_eq!(b.battler(side.other(),0).flinched,matches!(guard,0|6) && roll<=if grace {60} else {30});
        assert_eq!(b.battler(side,slot).mon.moves[0].1,0);
    }}}}}
}

#[test]
fn double_fake_out_certain_flinch_has_no_chance_draw() {
    let d=dex();let c=chart();let mv=d.move_("FAKE_OUT").unwrap();
    assert!(!mv.makes_contact); // Gen III Fake Out has no contact flag.
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for guard in 0..7 {for target_first in [false,true] {
        let mut b=setup();b.messages.clear();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            x.mon.hp=160;x.mon.max_hp=160;x.mon.ability=None;x.mon.held_item=None;
            x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];x.status=StatusCondition::None;
        }
        let target=b.battler_mut(side.other(),slot);target.mon.nickname="TARGET".into();
        target.mon.ability=match guard {1=>Some("SHIELD_DUST"),2=>Some("INNER_FOCUS"),5=>Some("STATIC"),_=>None}.map(str::to_string);
        target.sub_hp=if guard==3 {10} else {0};target.mon.hp=if guard==4 {1} else {100};
        target.flinched=guard==6;target.always_hit=2;target.sure_hit_by=Some((side,slot));
        let index=if target_first {battler_index(side.other(),slot)} else {battler_index(side,slot)};
        let first=b.last_order.iter().position(|i|*i==index).unwrap();b.last_order.swap(0,first);
        b.rng=EncounterRng::new(42);let expected=b.rng.clone();
        let contact=false;
        let action=Action {side,slot,move_name:"FAKE_OUT".into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
        b.strike_with_fixed_damage(&d,&c,&action,side.other(),slot,mv,false,Some(16));
        assert_eq!(b.battler(side.other(),slot).flinched,guard==6 || (!target_first && !matches!(guard,1|2|3|4)));
        assert_eq!(b.battler(side,slot).status,if contact {StatusCondition::Paralysis} else {StatusCondition::None});
        let name=if side==Side::Player {"Foe TARGET"} else {"TARGET"};
        assert_eq!(b.messages.iter().any(|m|m==&format!("{name}'s INNER FOCUS\nprevents flinching!")),guard==2);
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}}
}

#[test]
fn double_secondary_status_gates_and_extra_draws_follow_native_scripts() {
    let d = dex(); let mut b = setup(); let mut durations = [false; 4]; let mut tri_kinds = [false; 3];
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for kind in 0..8 {
        let name = ["POISON_STING", "FIRE_PUNCH", "ICE_PUNCH", "THUNDER_SHOCK", "PSYBEAM", "SCRATCH", "TRI_ATTACK", "POISON_FANG"][kind];
        let mut mv = d.move_(name).unwrap().clone();
        if kind == 5 { mv.effect = "EFFECT_SLEEP_HIT".into(); mv.secondary_effect_chance = 30; }
        for guard in 0..26 { for sample in 0..512u32 {
            b.messages.clear(); b.safeguard = [0, 0]; b.weather = if guard == 18 || guard == 19 { 2 } else { 0 };
            for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                x.mon.hp = 160; x.mon.ability = None; x.mon.held_item = None; x.status = StatusCondition::None;
                x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.sub_hp = 0; x.toxic = 0; x.confusion = 0;
                x.uproar = 0; x.charging = false; x.locked_action = None; x.bide_phase = 0; x.bide_stored = 0;
                x.rampage_left = 0; x.rollout_count = 0;
            }
            if guard == 22 { b.battler_mut(side, slot).mon.ability = Some("SERENE_GRACE".into()); }
            if guard == 19 { b.battler_mut(side, slot ^ 1).mon.ability = Some("AIR_LOCK".into()); }
            if guard == 20 || guard == 21 { b.battler_mut(side, slot ^ 1).uproar = 2; }
            let target = b.battler_mut(side.other(), slot);
            target.charging = true; target.bide_phase = 2; target.bide_stored = 50; target.rampage_left = 2;
            if guard == 1 { target.status = StatusCondition::Burn; }
            if guard == 4 { target.sub_hp = 20; } if guard == 5 { target.mon.hp = 0; }
            if guard == 17 { target.confusion = 3; }
            target.mon.ability = match guard { 2 => Some("SHIELD_DUST"), 10 => Some("IMMUNITY"),
                11 => Some("WATER_VEIL"), 12 => Some("MAGMA_ARMOR"), 13 => Some("LIMBER"),
                14 => Some("INSOMNIA"), 15 => Some("VITAL_SPIRIT"), 16 => Some("OWN_TEMPO"),
                21 => Some("SOUNDPROOF"), 23 => Some("SYNCHRONIZE"), _ => None }.map(str::to_string);
            target.mon.type_ids = vec![d.type_id(match guard { 6 => "TYPE_POISON", 7 => "TYPE_STEEL",
                8 => "TYPE_FIRE", 9 => "TYPE_ICE", 24 => "TYPE_GROUND", 25 => "TYPE_ELECTRIC", _ => "TYPE_NORMAL" }).unwrap()];
            if guard == 3 { b.safeguard[side_index(side.other())] = 5; }
            b.rng = EncounterRng::new(sample.wrapping_mul(0x9e37_79b9)); let mut expected = b.rng.clone();
            let percent = u32::from(mv.secondary_effect_chance) * if guard == 22 { 2 } else { 1 };
            let chance = expected.next(100) <= percent;
            let outer = chance && !matches!(guard, 2 | 4 | 5) && !(kind == 6 && guard == 1);
            let picked = if outer && kind == 6 { let pick = expected.next(3); tri_kinds[pick as usize] = true;
                [1, 2, 3][pick as usize] } else { kind };
            let accepted = outer && guard != 3 && match picked {
                0 | 7 => guard != 1 && !matches!(guard, 6 | 7 | 10),
                1 => guard != 1 && !matches!(guard, 8 | 11),
                2 => guard != 1 && !matches!(guard, 9 | 12 | 18),
                3 => guard != 1 && guard != 13,
                4 => !matches!(guard, 16 | 17),
                5 => guard != 1 && !matches!(guard, 14 | 15 | 20), _ => false,
            };
            let status = if picked == 4 { if guard == 1 { StatusCondition::Burn } else { StatusCondition::None } } else if accepted { match picked {
                0 | 7 => StatusCondition::Poison, 1 => StatusCondition::Burn, 2 => StatusCondition::Freeze,
                3 => StatusCondition::Paralysis, 5 => { let turns = expected.next(4) as u8 + 2;
                    durations[(turns - 2) as usize] = true; StatusCondition::Sleep(turns) }, _ => StatusCondition::None,
            }} else if guard == 1 { StatusCondition::Burn } else { StatusCondition::None };
            let confusion = if accepted && picked == 4 { expected.next(4) as u8 + 2 } else if guard == 17 { 3 } else { 0 };
            let action = Action { side, slot, move_name: name.into(), target_side: side.other(), target: slot,
                is_switch: false, is_item: false, item: None };
            b.secondary_status_hit(&d, &action, side.other(), slot, &mv, guard == 4);
            let target = b.battler(side.other(), slot); let label = format!("{side:?}/{slot}/{kind}/{guard}/{sample}");
            assert_eq!(target.status, status, "{label}"); assert_eq!(target.confusion, confusion, "{label}");
            assert_eq!(target.toxic, u8::from(accepted && kind == 7), "{label}");
            let cancelled = accepted && (picked == 2 || picked == 5);
            assert_eq!(target.charging, !cancelled, "{label}");
            assert_eq!((target.bide_phase, target.bide_stored, target.rampage_left),
                if cancelled { (0, 0, 0) } else { (2, 50, 2) }, "{label}");
            let reflected = accepted && guard == 23 && matches!(status, StatusCondition::Poison | StatusCondition::Burn | StatusCondition::Paralysis);
            assert_eq!(b.battler(side, slot).status, if reflected { status } else { StatusCondition::None }, "{label}");
            assert_eq!(b.rng.calls(), expected.calls(), "{label}"); assert_eq!(b.rng.state(), expected.state(), "{label}");
        }}
    }}}
    assert!(durations.into_iter().all(|seen| seen)); assert!(tri_kinds.into_iter().all(|seen| seen));
}

#[test]
fn paralysis_quarters_speed() {
    let mut b = setup();
    b.player[1].status = StatusCondition::Paralysis; // 90 → 22
    b.enemy[0].status = StatusCondition::Paralysis; // 10 → 2
    assert_eq!(b.player[1].speed(), 22);
    assert_eq!(b.enemy[0].speed(), 2);
}
