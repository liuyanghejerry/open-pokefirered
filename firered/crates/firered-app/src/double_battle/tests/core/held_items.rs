//! Held items regression tests.

use super::*;

#[test]
fn double_flinch_precedes_contact_and_kings_rock_waits_for_target_action() {
    let d=dex();let c=chart();let mv=d.move_("HEADBUTT").unwrap();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for target_first in [false,true] {
        for guard in 0..5 {for sample in 0..8u32 {
            let mut b=setup();b.messages.clear();
            for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                x.mon.hp=160;x.mon.max_hp=160;x.mon.ability=None;x.mon.held_item=None;
                x.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];x.status=StatusCondition::None;
            }
            let actor=b.battler_mut(side,slot);actor.mon.held_item=Some("KINGS_ROCK".into());
            let target=b.battler_mut(side.other(),slot);target.mon.hp=if guard==3 {1} else {100};
            target.mon.ability=Some(match guard {1=>"SHIELD_DUST",4=>"INNER_FOCUS",_=>"STATIC"}.into());
            target.sub_hp=if guard==2 {10} else {0};target.always_hit=2;target.sure_hit_by=Some((side,slot));
            let index=if target_first {battler_index(side.other(),slot)} else {battler_index(side,slot)};
            let first=b.last_order.iter().position(|i|*i==index).unwrap();b.last_order.swap(0,first);
            b.rng=EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));let mut expected=b.rng.clone();
            let secondary=expected.next(100)<=u32::from(mv.secondary_effect_chance);
            let contact=!matches!(guard,1|2|4) && expected.next(3)==0;
            let king=if guard!=2 {expected.next(100)<10} else {false};
            let flinch=!target_first && !matches!(guard,1|2|3|4) && (secondary || (king && mv.kings_rock));
            let action=Action {side,slot,move_name:"HEADBUTT".into(),target_side:side.other(),target:slot,
                is_switch:false,is_item:false,item:None};
            b.strike_with_fixed_damage(&d,&c,&action,side.other(),slot,mv,false,Some(16));
            let label=format!("{side:?}/{slot}/{target_first}/{guard}/{sample}");
            assert_eq!(b.battler(side.other(),slot).flinched,flinch,"{label}");
            assert_eq!(b.battler(side,slot).status,if contact {StatusCondition::Paralysis} else {StatusCondition::None},"{label}");
            assert_eq!(b.rng.calls(),expected.calls(),"{label}");assert_eq!(b.rng.state(),expected.state(),"{label}");
        }}
    }}}
}

#[test]
fn double_kings_rock_draw_follows_contact_and_precedes_move_and_hp_gates() {
    let d = dex(); let c = chart();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for ability in ["STATIC", "EFFECT_SPORE", "CUTE_CHARM", "ROUGH_SKIN", "INNER_FOCUS", "NONE"] {
            for mode in 0..6 { for sample in 0..4u32 {
                let mut b = setup(); b.messages.clear();
                for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    x.mon.hp = 160; x.mon.max_hp = 160; x.mon.ability = None; x.mon.held_item = None;
                    x.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; x.status = StatusCondition::None;
                }
                let name = if mode == 4 { "FISSURE" } else { "GUILLOTINE" };
                let actor = b.battler_mut(side, slot); actor.mon.level = 30;
                actor.mon.moves = vec![(name.into(), 20)]; actor.mon.held_item = Some("KINGS_ROCK".into());
                actor.mon.female = Some(false); if mode == 5 { actor.mon.hp = 1; }
                let target = b.battler_mut(side.other(), slot); target.mon.level = 30;
                target.mon.hp = if mode == 3 { 1 } else { 100 }; target.endured = mode != 1;
                target.mon.ability = (ability != "NONE").then(|| ability.into()); target.mon.female = Some(true);
                target.sub_hp = if mode == 2 { 10 } else { 0 }; target.always_hit = 2; target.sure_hit_by = Some((side, slot));
                // Cover a closed Spore gate and each of its three outcomes,
                // so changing the order of item/ability rolls is observable.
                let seed = if sample == 0 { 0 } else { (0..10000).find(|seed| {
                    let mut r = EncounterRng::new(*seed); if r.next(10) != 0 { return false; }
                    let mut pick = r.next(4); while pick == 0 { pick = r.next(4); } pick == sample
                }).unwrap() };
                b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone();
                let body = mode != 2 && mode != 3; let contact = body && mode != 4;
                let mut status = StatusCondition::None; let mut charm = false;
                if contact { match ability {
                    "STATIC" => { if expected.next(3) == 0 { status = StatusCondition::Paralysis; } },
                    "EFFECT_SPORE" => { if expected.next(10) == 0 {
                        let mut pick = expected.next(4); while pick == 0 { pick = expected.next(4); }
                        status = match pick { 1 => StatusCondition::Sleep(expected.next(4) as u8 + 2),
                            2 => StatusCondition::Poison, _ => StatusCondition::Paralysis };
                    }},
                    "CUTE_CHARM" if mode != 1 => { charm = expected.next(3) == 0; }, _ => {}
                }}
                if body { expected.next(100); } // Unflagged OHKO and KO still draw.
                let action = Action { side, slot, move_name: name.into(), target_side: side.other(),
                    target: slot, is_switch: false, is_item: false, item: None };
                b.execute_action(&d, &c, &action);
                let label = format!("{side:?}/{slot}/{ability}/{mode}/{sample}");
                assert_eq!(b.battler(side, slot).status, status, "{label}");
                assert_eq!(b.battler(side, slot).infatuated, charm, "{label}");
                assert!(!b.battler(side.other(), slot).flinched, "unflagged move: {label}");
                assert_eq!(b.rng.calls(), expected.calls(), "{label}"); assert_eq!(b.rng.state(), expected.state(), "{label}");
            }}
        }
    }}
    // Successful draws still respect the move flag, target HP and Inner Focus.
    let mut b = setup(); let seed = (0..10000).find(|s| EncounterRng::new(*s).next(100) < 10).unwrap();
    for flagged in [false, true] { for alive in [false, true] { for immune in [false, true] {
        let mut mv = d.move_("SCRATCH").unwrap().clone(); mv.kings_rock = flagged;
        b.player[0].mon.held_item = Some("KINGS_ROCK".into()); b.enemy[0].mon.hp = if alive { 10 } else { 0 };
        b.enemy[0].mon.ability = immune.then(|| "INNER_FOCUS".into()); b.enemy[0].flinched = false;
        b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone(); expected.next(100);
        let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(), target_side: Side::Enemy,
            target: 0, is_switch: false, is_item: false, item: None };
        b.move_end_attacker_item(&action, Side::Enemy, 0, &mv, 20, true, "actor");
        assert_eq!(b.enemy[0].flinched, flagged && alive && !immune);
        assert_eq!(b.rng.state(), expected.state()); assert_eq!(b.rng.calls(), expected.calls());
    }}}
}
