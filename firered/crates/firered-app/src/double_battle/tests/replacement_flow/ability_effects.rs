//! Ability effects regression tests.

use super::*;

#[test]
fn wonder_guard_double_neutral_resisted_super_effective_and_status_moves() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for (name, blocked) in [("WATER_GUN", true), ("VINE_WHIP", true), ("EMBER", false)] {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", name, 50));
        b.player[0].stages.accuracy = 6;
        b.enemy[0] = DoubleBattler::new(mon(&d, "SHEDINJA", "SPLASH", 60));
        let hp = b.enemy[0].mon.hp;
        let mut a = assist_action(Side::Player); a.move_name = name.into();
        b.execute_action(&d, &c, &a);
        assert_eq!(b.enemy[0].mon.hp == hp, blocked, "{name}");
        assert_eq!(b.player[0].persistent_moves()[0].1, 39);
        assert_eq!(b.messages.iter().any(|m| m.contains("WONDER GUARD")), blocked);
        if blocked {
            assert!(b.messages.iter().any(|m| m == "Foe SHEDINJA avoided\ndamage with WONDER GUARD!"));
        }
    }
    let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "GROWL", 50));
    b.enemy[0] = DoubleBattler::new(mon(&d, "SHEDINJA", "SPLASH", 60));
    let mut a = assist_action(Side::Player); a.move_name = "GROWL".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].stages.attack, -1);
}

#[test]
fn double_zero_body_loss_skips_contact_color_change_and_item_rng() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for sub in [0,1] {for ability in ["ROUGH_SKIN","STATIC","POISON_POINT","FLAME_BODY","EFFECT_SPORE","CUTE_CHARM","COLOR_CHANGE"] {for king in [true,false] {
        let target=(side.other(),slot^1);
        let run=|ability:Option<&str>,king:bool| {
            let mut b=fixture();let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX","BITE",50));actor.mon.hp=100;actor.mon.max_hp=160;actor.mon.ability=None;actor.mon.female=Some(false);actor.stages.accuracy=6;actor.mon.held_item=king.then(||"KINGS_ROCK".into());
            let t=b.battler_mut(target.0,target.1);*t=DoubleBattler::new(mon(&d,"SNORLAX","SPLASH",50));t.mon.hp=if sub>0 {4} else {1};t.sub_hp=sub;t.endured=true;t.mon.ability=ability.map(String::from);t.mon.female=Some(true);
            b.rng=EncounterRng::new(23);b.messages.clear();let mut a=assist_action(side);a.slot=slot;a.move_name="BITE".into();a.target=target.1;
            b.execute_action(&d,&c,&a);b
        };
        let control=run(None,false);let b=run(Some(ability),king);
        assert_eq!(b.battler(side,slot).mon.hp,100);
        assert_eq!(b.battler(target.0,target.1).mon.hp,control.battler(target.0,target.1).mon.hp);
        assert_eq!(b.battler(target.0,target.1).mon.type_ids,control.battler(target.0,target.1).mon.type_ids);
        assert_eq!(b.battler(side,slot).status,StatusCondition::None);assert!(!b.battler(side,slot).infatuated);
        assert_eq!(b.rng.calls(),control.rng.calls(),"{side:?}/{slot}/{sub}/{ability}/{king}");assert_eq!(b.rng.state(),control.rng.state());
        assert!(!b.messages.iter().any(|t|t.contains("ROUGH SKIN") || t.contains("COLOR CHANGE")));
    }}}}}
}

#[test]
fn double_color_change_survival_requires_actual_body_loss() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for hp in [1,4] {for name in ["BITE","STRUGGLE"] {
        let mut b=fixture();let target=(side.other(),slot^1);
        let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX",name,50));actor.mon.hp=100;actor.mon.max_hp=160;actor.mon.ability=None;actor.stages.accuracy=6;
        let t=b.battler_mut(target.0,target.1);*t=DoubleBattler::new(mon(&d,"SNORLAX","SPLASH",50));t.mon.hp=hp;t.endured=true;t.mon.ability=Some("COLOR_CHANGE".into());let original=t.mon.type_ids.clone();
        let mut a=assist_action(side);a.slot=slot;a.move_name=name.into();a.target=target.1;b.messages.clear();b.execute_action(&d,&c,&a);
        let cc=b.messages.iter().position(|t|t.contains("COLOR CHANGE"));assert_eq!(cc.is_some(),hp>1 && name!="STRUGGLE");
        let expected=if hp>1 && name!="STRUGGLE" {vec![d.type_id("TYPE_DARK").unwrap()]} else {original};assert_eq!(b.battler(target.0,target.1).mon.type_ids,expected);
        if let Some(cc)=cc {let survived=b.messages.iter().position(|t|t.contains("endured the hit")).unwrap();assert!(survived<cc);}
    }}}}
}

#[test]
fn double_user_hp_actual_loss_passive_records_and_ability_gates() {
    let d=Pokedex::load();let mut b=fixture();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for name in ["TAKE_DOWN","DOUBLE_EDGE","STRUGGLE","ABSORB","DREAM_EATER","SCRATCH"] {for dealt in [0,1,4,100,u16::MAX] {for hp in [1,100] {for rock in [true,false] {for ooze in [true,false] {
        let target=(side.other(),slot^1);let mut a=assist_action(side);a.slot=slot;a.move_name=name.into();a.target=target.1;
        let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX",name,50));
        actor.mon.hp=hp;actor.mon.max_hp=160;actor.mon.ability=rock.then(||"ROCK_HEAD".into());actor.sub_hp=10;
        actor.bide_phase=1;actor.bide_stored=3;actor.took_phys=17;actor.took_spec=23;
        actor.physical_source=Some((side,slot^1));actor.special_source=Some((side,slot^1));
        b.battler_mut(target.0,target.1).mon.ability=ooze.then(||"LIQUID_OOZE".into());
        b.messages.clear();let rng=b.rng.clone();let mv=d.move_(name).unwrap();
        b.user_hp_before_target_faint(&a,target.0,target.1,mv,dealt);
        let recoil=matches!(name,"TAKE_DOWN"|"DOUBLE_EDGE"|"STRUGGLE") && (!rock || name=="STRUGGLE");
        let drain=matches!(name,"ABSORB"|"DREAM_EATER");let harmful=recoil || drain && ooze && name!="DREAM_EATER";
        let amount=(dealt/if recoil {if name=="DOUBLE_EDGE" {3} else {4}} else {2}).max(1);
        let after=if harmful {hp.saturating_sub(amount)} else if drain {hp.saturating_add(amount).min(160)} else {hp};
        let actor=b.battler(side,slot);assert_eq!(actor.mon.hp,after);assert_eq!(actor.sub_hp,10);
        assert_eq!(actor.bide_stored,3+if harmful {u32::from(amount)} else {0});
        assert_eq!(actor.faint_announced,harmful && after==0);
        assert_eq!(actor.took_phys,17);
        let ooze_record=drain && ooze && name!="DREAM_EATER";
        assert_eq!(actor.took_spec,if ooze_record {hp-after} else {23});
        assert_eq!(actor.special_source,if ooze_record {Some(target)} else {Some((side,slot^1))});
        assert_eq!(b.messages.len(),usize::from(recoil || drain)+usize::from(harmful && after==0));
        assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.rng.state(),rng.state());
    }}}}}}}
}

#[test]
fn double_reflections_check_immunity_and_wonder_guard_after_accuracy() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for mirror in [false, true] {
            for immune in [false, true] {
                let mut missed = false; let mut landed = false;
                for seed in 0..32 {
                    let mut b = fixture();
                    let reflect = if mirror { "MIRROR_COAT" } else { "COUNTER" };
                    let incoming = if mirror { "DRAGON_RAGE" } else { "SEISMIC_TOSS" };
                    *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", reflect, 50));
                    *b.battler_mut(side.other(), 0) = DoubleBattler::new(mon(&d, "RATTATA", incoming, 60));
                    b.battler_mut(side, 0).mon.ability = None;
                    b.battler_mut(side.other(), 0).mon.ability = None;
                    let mut hit = assist_action(side.other()); hit.move_name = incoming.into();
                    b.execute_action(&d, &c, &hit);
                    assert_eq!(b.battler(side, 0).mon.hp, 460);
                    let target = b.battler_mut(side.other(), 0);
                    let ty = if immune { if mirror { "TYPE_DARK" } else { "TYPE_GHOST" } }
                        else { if mirror { "TYPE_NORMAL" } else { "TYPE_POISON" } };
                    target.mon.type_ids = vec![d.type_id(ty).unwrap()];
                    if !immune { target.mon.ability = Some("WONDER_GUARD".into()); }
                    b.battler_mut(side, 0).stages.accuracy = -6;
                    b.rng = EncounterRng::new(seed);
                    let mut expected = b.rng.clone(); let hits = expected.next(100) < 33;
                    let mut action = assist_action(side); action.move_name = reflect.into();
                    b.messages.clear(); b.execute_action(&d, &c, &action);
                    assert_eq!(b.battler(side.other(), 0).mon.hp, 500);
                    assert_eq!(b.messages.iter().any(|m| m.contains("attack missed")), !hits);
                    assert_eq!(b.messages.iter().any(|m| m.contains("doesn't affect")), hits && immune);
                    assert_eq!(b.messages.iter().any(|m| m.contains("damage with WONDER GUARD")), hits && !immune);
                    assert_eq!(b.rng.next(65536), expected.next(65536));
                    missed |= !hits; landed |= hits;
                }
                assert!(missed && landed);
            }
        }
    }
}

#[test]
fn pp_pressure_never_charges_the_move_users_own_ability() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "REST", 50));
    b.player[0].mon.ability = Some("PRESSURE".into());
    let mut a = assist_action(Side::Player); a.move_name = "REST".into();
    a.target_side = Side::Player; a.target = 0;
    b.execute_action(&d, &c, &a);
    assert_eq!(b.player[0].persistent_moves()[0].1, 39);
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "SWAGGER", 50));
    b.player[1].mon.ability = Some("PRESSURE".into());
    a.move_name = "SWAGGER".into(); a.target = 1;
    b.execute_action(&d, &c, &a);
    assert_eq!(b.player[0].persistent_moves()[0].1, 38,
        "a different targeted battler still applies Pressure");
}

#[test]
fn double_explosion_damp_on_any_of_four_slots_blocks_hp_and_targets_after_pp() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] { for slot in 0..2 {
        for holder in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
            for name in ["SELF_DESTRUCT", "EXPLOSION"] {
                let mut b = fixture();
                for (s, sl) in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
                    b.battler_mut(s, sl).mon.ability = None;
                }
                let a = b.battler_mut(side, slot);
                a.mon.moves = vec![(name.into(), 40)]; a.party_moves = a.mon.moves.clone();
                b.battler_mut(holder.0, holder.1).mon.ability = Some("DAMP".into());
                let hp = [b.player[0].mon.hp, b.enemy[0].mon.hp, b.player[1].mon.hp, b.enemy[1].mon.hp];
                let mut action = assist_action(side); action.slot = slot; action.move_name = name.into();
                b.messages.clear(); b.execute_action(&d, &c, &action);
                assert_eq!([b.player[0].mon.hp, b.enemy[0].mon.hp, b.player[1].mon.hp, b.enemy[1].mon.hp], hp);
                assert_eq!(b.battler(side, slot).persistent_moves()[0].1, 39);
                assert_eq!(b.messages.iter().filter(|m| m.contains("DAMP prevents")).count(), 1);
                assert!(!b.messages.iter().any(|m| m.ends_with("fainted!")));
            }
        }
    } }
}
