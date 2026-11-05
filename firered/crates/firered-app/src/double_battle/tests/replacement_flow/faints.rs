//! Faints regression tests.

use super::*;

#[test]
fn both_player_faints_claim_distinct_bench_members_and_keep_battle_alive() {
    let mut b = fixture();
    b.player[0].mon.hp = 1;
    b.player[1].mon.hp = 1;
    turn(&mut b, "SWIFT");
    assert!(b.outcome.is_none());
    assert_eq!(b.slot_party_index, [2, 3]);
    assert_eq!(b.player[0].mon.species, "PIDGEY");
    assert_eq!(b.player[1].mon.species, "SLAKING");
    assert_eq!(b.player[0].mon.moves[0].1, 40);
    assert_eq!(b.player[1].mon.moves[0].1, 40);
    assert_eq!(b.player_party[0].hp, 0);
    assert_eq!(b.player_party[1].hp, 0);
}

#[test]
fn double_user_hp_precedes_grudge_destiny_and_contact_on_body_and_substitute() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for name in ["DOUBLE_EDGE","STRUGGLE","ABSORB","DREAM_EATER"] {for ability in ["ROUGH_SKIN","LIQUID_OOZE"] {for hp in [1,100] {for sub in [0,1] {
        if name=="DREAM_EATER" && sub>0 {continue;}
        let mut b=fixture();
        for ts in [Side::Player,Side::Enemy] {for i in 0..2 {
            let t=b.battler_mut(ts,i);*t=DoubleBattler::new(mon(&d,"SNORLAX","SPLASH",50));t.mon.hp=5000;t.mon.max_hp=5000;t.mon.ability=None;
        }}
        let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX",name,50));actor.mon.hp=hp;actor.mon.max_hp=160;actor.mon.ability=None;actor.stages.accuracy=6;
        let target=(side.other(),slot^1);
        let t=b.battler_mut(target.0,target.1);t.mon=mon(&d,"PIDGEY","SPLASH",50);t.mon.hp=1;t.sub_hp=sub;t.mon.ability=Some(ability.into());t.grudge=true;t.destiny_bond=true;
        if name=="DREAM_EATER" {t.status=StatusCondition::Sleep(3);}
        b.messages.clear();let mut a=assist_action(side);a.slot=slot;a.move_name=name.into();a.target=target.1;
        b.execute_action(&d,&c,&a);
        let transfer=b.messages.iter().position(|t|t.contains("with recoil") || t.contains("LIQUID OOZE") || t.contains("energy drained")).unwrap();
        let harmful=matches!(name,"DOUBLE_EDGE"|"STRUGGLE") || name=="ABSORB" && ability=="LIQUID_OOZE";
        let special=sub==0 && !(harmful && hp==1);
        let grudge=b.messages.iter().position(|t|t.contains("all its PP due to the GRUDGE!"));
        assert_eq!(grudge.is_some(),special && name!="STRUGGLE");
        if let Some(g)=grudge {assert!(transfer<g);assert_eq!(b.battler(side,slot).persistent_moves()[0].1,0);}
        let bond=b.messages.iter().position(|t|t.contains(" took\n") && t.ends_with(" with it!"));assert_eq!(bond.is_some(),special);
        if let Some(bond)=bond {assert!(transfer<bond);if let Some(g)=grudge {assert!(g<bond);}}
        assert_eq!(b.battler(side,slot).mon.hp==0,sub==0 || harmful && hp==1);
        assert_eq!(b.battler(target.0,target.1).mon.hp==0,sub==0);
        assert_eq!(b.messages.iter().filter(|t|t.contains("fainted!")).count(),usize::from(sub==0)+usize::from(sub==0 || harmful && hp==1));
        if sub==0 {
            let actor=b.messages.iter().position(|t|t.contains("Snorlax fainted!") || t.contains("SNORLAX fainted!")).unwrap();
            let target=b.messages.iter().position(|t|t.contains("Pidgey fainted!") || t.contains("PIDGEY fainted!")).unwrap();
            assert!(transfer<actor && actor<target);
        }
        assert!(!b.messages.iter().any(|t|t.contains("rough skin")));
        if sub>0 && hp>1 {assert_eq!(b.battler(side,slot).mon.hp,if harmful {hp-1} else {hp+1});}
    }}}}}}
}

#[test]
fn double_explosion_zero_hp_user_still_hits_all_three_targets_at_full_power() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 { for name in ["SELF_DESTRUCT", "EXPLOSION"] {
        let mut b = fixture();
        for (s, sl) in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
            let t = b.battler_mut(s, sl);
            t.mon.hp = 50000; t.mon.max_hp = 50000; t.mon.defense = 50;
            t.mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()];
            t.mon.ability = Some("BATTLE_ARMOR".into()); t.mon.held_item = None;
        }
        let actor = b.battler_mut(side, slot);
        actor.mon.moves = vec![(name.into(), 40)]; actor.party_moves = actor.mon.moves.clone();
        actor.mon.attack = 50; actor.mon.ability = None;
        actor.mon.held_item = Some("SHELL_BELL".into()); actor.stages.accuracy = 6;
        let targets = b.sweep_targets(side, slot);
        let mut action = assist_action(side); action.slot = slot; action.move_name = name.into();
        b.messages.clear(); b.execute_action(&d, &c, &action);
        assert_eq!(b.battler(side, slot).mon.hp, 0, "user HP stays zero, Shell Bell cannot revive");
        assert_eq!(b.battler(side, slot).persistent_moves()[0].1, 39);
        let whole = if name == "SELF_DESTRUCT" { 219 } else { 273 };
        for (s, sl) in targets {
            let t = b.battler(s, sl); let dealt = 50000 - t.mon.hp;
            assert!((whole * 85 / 100..=whole).contains(&dealt), "{name} {side:?}/{slot} -> {s:?}/{sl}: {dealt}, full spread power");
            assert_eq!(t.took_phys, dealt);
            assert_eq!(t.physical_source, Some((side, slot)));
        }
        assert!(b.messages.last().unwrap().ends_with("fainted!"));
        assert!(b.battler(side, slot).faint_announced);
        b.faint_pass(&d);
        assert!(b.battler(side, slot).fainted);
        assert_eq!(b.messages.iter().filter(|m| m.ends_with("fainted!")).count(), 1, "no duplicate user faint");
    } } }
}

#[test]
fn double_explosion_protected_immune_and_substitute_targets_do_not_save_user() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        let mut b = fixture();
        for (s, sl) in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
            b.battler_mut(s, sl).mon.ability = None;
        }
        let a = b.battler_mut(side, slot);
        a.mon.moves = vec![("EXPLOSION".into(), 40)]; a.party_moves = a.mon.moves.clone(); a.stages.accuracy = 6;
        let targets = b.sweep_targets(side, slot);
        b.battler_mut(targets[0].0, targets[0].1).protected = true;
        b.battler_mut(targets[1].0, targets[1].1).mon.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()];
        b.battler_mut(targets[2].0, targets[2].1).sub_hp = 1;
        let hp: Vec<_> = targets.iter().map(|(s,sl)| b.battler(*s,*sl).mon.hp).collect();
        let mut action = assist_action(side); action.slot = slot; action.move_name = "EXPLOSION".into();
        b.messages.clear(); b.execute_action(&d, &c, &action);
        assert_eq!(b.battler(side, slot).mon.hp, 0);
        for (i,(s,sl)) in targets.iter().enumerate() { assert_eq!(b.battler(*s,*sl).mon.hp, hp[i]); }
        assert_eq!(b.battler(targets[2].0, targets[2].1).sub_hp, 0);
        assert!(b.messages.iter().any(|m| m.contains("protected itself")));
        assert!(b.messages.iter().any(|m| m.contains("doesn't affect")));
        assert!(b.messages.last().unwrap().ends_with("fainted!"));
    } }
}
