//! Residuals regression tests.

use super::*;

#[test]
fn wrap_initializes_once_and_repeated_hits_preserve_source_and_duration() {
    let d=dex();let c=chart();let mut durations=std::collections::BTreeSet::new();
    for seed in 0..32 {
        let mut b=setup();b.player[0].mon.moves=vec![("WRAP".into(),20)];
        b.player[0].mon.ability=None;
        b.enemy[0].mon.ability=Some("SHIELD_DUST".into());
        b.enemy[0].mon.max_hp=10000;b.enemy[0].mon.hp=10000;
        b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
        b.rng=EncounterRng::new(seed);
        let action=Action {side:Side::Player,slot:0,move_name:"WRAP".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        let calls=b.rng.calls();let duration=b.enemy[0].bound;durations.insert(duration);
        assert!((3..=6).contains(&duration));assert_eq!(b.enemy[0].bound_by,Some((Side::Player,0)));
        b.rng=EncounterRng::new(seed);b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls()+1,calls,"repeat hit skips only duration draw");
        assert_eq!(b.enemy[0].bound,duration);
        let before=b.enemy[0].mon.hp;b.ent_wrap(Side::Enemy,0);
        assert_eq!(b.enemy[0].bound,duration-1);assert_eq!(b.enemy[0].mon.hp,before-625);
        b.enemy[0].bound=1;b.ent_wrap(Side::Enemy,0);
        assert_eq!(b.enemy[0].bound_by,None);assert_eq!(b.enemy[0].wrap_move,None);
    }
    assert_eq!(durations,std::collections::BTreeSet::from([3,4,5,6]));
}

#[test]
fn rapid_spin_clears_only_user_wrap_seed_and_own_side_spikes_on_landed_hits() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for guard in 0..6 {
        let mut b=setup();b.messages.clear();
        let actor=b.battler_mut(side,slot);
        actor.mon.moves=vec![("RAPID_SPIN".into(),10)];actor.mon.ability=None;
        actor.bound=4;actor.wrap_move=Some("BIND".into());actor.bound_by=Some((side.other(),1));
        actor.seeded=true;actor.seeded_by=Some((side.other(),1));actor.trapped=true;
        actor.trapped_by=Some((side.other(),1));actor.cursed=true;
        if guard==4 {actor.stages.accuracy=-6;}
        let target=b.battler_mut(side.other(),0);target.mon.ability=Some("SHIELD_DUST".into());target.mon.held_item=None;
        target.mon.max_hp=10000;target.mon.hp=if guard==5 {1} else {10000};
        target.mon.type_ids=vec![d.type_id(if guard==2 {"TYPE_GHOST"} else {"TYPE_NORMAL"}).unwrap()];
        target.sub_hp=if guard==1 {10000} else {0};target.protected=guard==3;
        let partner=b.battler_mut(side,1-slot);partner.bound=4;partner.seeded=true;
        let idx=usize::from(side==Side::Enemy);
        b.spikes[idx]=3;b.spikes[1-idx]=2;b.reflect[idx]=5;b.light_screen[idx]=5;
        if guard==4 {
            let seed=(0..100).find(|seed|EncounterRng::new(*seed).next(100)>=33).unwrap();
            b.rng=EncounterRng::new(seed);
        }
        let action=Action {side,slot,move_name:"RAPID_SPIN".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        let landed=matches!(guard,0|1|5);let actor=b.battler(side,slot);
        assert_eq!(actor.bound,if landed {0} else {4},"{side:?}/{slot}/{guard}");
        assert_eq!(actor.seeded,!landed);
        assert_eq!(actor.bound_by,(!landed).then_some((side.other(),1)));
        assert_eq!(actor.seeded_by,(!landed).then_some((side.other(),1)));
        assert_eq!(b.spikes[idx],if landed {0} else {3});assert_eq!(b.spikes[1-idx],2);
        assert_eq!(b.reflect[idx],5);assert_eq!(b.light_screen[idx],5);
        assert!(actor.trapped && actor.cursed);assert_eq!(actor.mon.moves[0].1,9);
        assert_eq!(b.battler(side,1-slot).bound,4);assert!(b.battler(side,1-slot).seeded);
        let pages:Vec<_>=b.messages.iter().filter(|m|m.contains("got free of") || m.contains("shed\nLEECH") || m.contains("blew away\nSPIKES")).collect();
        assert_eq!(pages.len(),if landed {3} else {0});
        if landed {assert!(pages[0].contains("got free of"));assert!(pages[1].contains("shed\nLEECH"));assert!(pages[2].contains("blew away\nSPIKES"));}
        if guard==5 {
            let spin=b.messages.iter().position(|m|m.contains("blew away\nSPIKES")).unwrap();
            let faint=b.messages.iter().position(|m|m.ends_with("fainted!")).unwrap();
            assert!(spin<faint,"certain user effect precedes target faint");
        }
        if guard==1 {assert_eq!(b.battler(side.other(),0).mon.hp,10000);}
    }}}
}

#[test]
fn leech_seed_cast_checks_sub_then_accuracy_before_repeat_and_grass() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for seed in 0..8 {for guard in 0..6 {for kind in 0..3 {
        let mut b=setup();b.messages.clear();b.rng=EncounterRng::new(seed);
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("LEECH_SEED".into(),5)];actor.mon.ability=Some("HUSTLE".into());
        let target=b.battler_mut(side.other(),0);target.mon.ability=None;target.mon.held_item=None;target.stages.evasion=6;
        target.mon.type_ids=vec![d.type_id(if kind==1 {"TYPE_GRASS"} else {"TYPE_NORMAL"}).unwrap()];
        target.seeded=kind==2;target.seeded_by=(kind==2).then_some((side,1-slot));
        target.sub_hp=if matches!(guard,1|4|5) {20} else {0};target.protected=guard==2 || guard==5;
        target.always_hit=if guard==3 || guard==4 {2} else {0};target.sure_hit_by=(guard==3 || guard==4).then_some((side,slot));
        let mut predicted=b.rng.clone();let hit=guard==3 || (guard==0 && predicted.next(100)<29);
        let action=Action {side,slot,move_name:"LEECH_SEED".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),u64::from(guard==0));
        let target=b.battler(side.other(),0);let success=hit && kind==0;
        assert_eq!(target.seeded,success || kind==2);
        assert_eq!(target.seeded_by,if success {Some((side,slot))} else if kind==2 {Some((side,1-slot))} else {None});
        assert_eq!(b.battler(side,slot).mon.moves[0].1,4);
        if guard==5 {assert!(b.messages.iter().any(|m|m.ends_with("protected itself!")));}
        else if guard==1 || guard==4 {assert!(b.messages.iter().any(|m|m=="But it failed!"));}
        else if !hit || kind==2 {assert!(b.messages.iter().any(|m|m.ends_with("evaded\nthe attack!")));}
        else if kind==1 {assert!(b.messages.iter().any(|m|m.starts_with("It doesn't affect\n")));}
        else {assert!(b.messages.iter().any(|m|m.ends_with("was seeded!")));}
        if guard==0 {saw_hit|=hit;saw_miss|=!hit;}
    }}}}}
    assert!(saw_hit && saw_miss);
}

#[test]
fn solar_beam_double_charge_respects_field_weather_suppression() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for weather in [0,1,2,3,4] {for suppress in 0..5 {
        let mut b=setup();b.messages.clear();b.weather=weather;b.weather_turns=5;
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.ability=None;}
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("SOLAR_BEAM".into(),1),("TACKLE".into(),35)];
        let target=b.battler_mut(side.other(),0);target.mon.hp=5000;target.mon.max_hp=5000;
        target.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];target.mon.ability=Some("BATTLE_ARMOR".into());
        target.always_hit=2;target.sure_hit_by=Some((side,slot));
        if suppress>0 {let (s,i)=match suppress {1=>(side,slot),2=>(side,slot^1),3=>(side.other(),0),_=>(side.other(),1)};
            b.battler_mut(s,i).mon.ability=Some(if suppress%2==0 {"AIR_LOCK"} else {"CLOUD_NINE"}.into());}
        let action=Action {side,slot,move_name:"SOLAR_BEAM".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);let instant=weather==2 && suppress==0;
        assert_eq!(b.battler(side.other(),0).mon.hp<5000,instant);
        assert_eq!(b.battler(side,slot).charging,!instant);assert!(b.battler(side,slot).semi_move().is_none());
        assert_eq!(b.battler(side,slot).mon.moves[0].1,0);
        if !instant {
            b.weather=2;
            let mut other=action.clone();other.move_name="TACKLE".into();other.target=1;
            let partner_hp=b.battler(side.other(),1).mon.hp;
            b.execute_action(&d,&c,&other);
            assert!(b.battler(side.other(),0).mon.hp<5000);
            assert_eq!(b.battler(side.other(),1).mon.hp,partner_hp);
            assert!(!b.battler(side,slot).charging);
            assert_eq!(b.battler(side,slot).mon.moves[0].1,0);
            assert_eq!(b.battler(side,slot).mon.moves[1].1,35);
        }
    }}}}
}

/// 回合末的顺序（`DoBattlerEndTurnEffects`，src/battle_util.c:722-741）：
/// **剩饭在中毒之前**（ENDTURN_ITEMS1 先于 ENDTURN_POISON）。数字取自
/// 那次审计里举的反例：满血上限 160、当前 5 HP、中毒 + 剩饭 —— 剩饭先
/// 回到 15，中毒再扣 20 → 0，**倒下**；不是"先扣中毒再被剩饭救活到 10"。
#[test]
fn the_end_turn_heals_before_it_poisons() {
    let d = dex();
    let mut b = setup();
    b.player[0].mon.max_hp = 160;
    b.player[0].mon.hp = 5;
    b.player[0].status = firered_data::StatusCondition::Poison;
    b.player[0].mon.held_item = Some("LEFTOVERS".into());
    b.player[0].mon.ability = Some("BLAZE".into());
    b.residual(&d);
    assert_eq!(
        b.player[0].mon.hp, 0,
        "剩饭在前、中毒在后：15 - 20 → 倒下"
    );
}

/// CLOUD_NINE / AIR_LOCK switch the weather effects off in doubles too:
/// the Swift Swim ally loses its doubled speed.
#[test]
fn cloud_nine_suppresses_weather_in_doubles() {
    let d = dex();
    let c = chart();
    let leader = |suppressor: Option<&str>| -> String {
        let mut p1 = battler(&d, "POLIWAG", 30, &["TACKLE"], 90);
        p1.ability = Some("SWIFT_SWIM".into());
        let player = vec![battler(&d, "CHARMANDER", 30, &["GROWL"], 100), p1];
        let mut e0 = battler(&d, "MEOWTH", 24, &["TACKLE"], 10);
        e0.ability = suppressor.map(String::from);
        let enemy = vec![e0, battler(&d, "RATTATA", 24, &["TACKLE"], 20)];
        let mut b = doubles_with(&d, &c, player, enemy, 42);
        b.weather = 1;
        b.weather_turns = 5;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        b.messages
            .iter()
            .find(|m| m.contains(" used "))
            .cloned()
            .unwrap_or_default()
    };
    assert!(leader(None).contains("POLIWAG"), "control: SWIFT_SWIM leads");
    assert!(
        leader(Some("CLOUD_NINE")).contains("CHARMANDER"),
        "CLOUD_NINE cancels it"
    );
}

/// RAIN_DISH reaches the doubles residual (battle_util.c:1822).
#[test]
fn rain_dish_reaches_doubles() {
    let d = dex();
    let c = chart();
    let hp_after = |weather: u8| -> u16 {
        let mut p0 = battler(&d, "LOTAD", 30, &["TACKLE"], 100);
        p0.ability = Some("RAIN_DISH".into());
        p0.max_hp = 320;
        p0.hp = 160;
        let player = vec![p0, battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90)];
        let enemy = vec![
            battler(&d, "MEOWTH", 24, &["TACKLE"], 10),
            battler(&d, "RATTATA", 24, &["TACKLE"], 20),
        ];
        let mut b = doubles_with(&d, &c, player, enemy, 42);
        b.weather = weather;
        b.weather_turns = 5;
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 0);
        b.player[0].mon.hp
    };
    let rain = hp_after(1);
    let sun = hp_after(2);
    assert!(rain > sun, "the rain fed it ({rain} > {sun})");
    assert!(
        (rain as i32 - sun as i32) >= 18,
        "1/16 of 320 = 20 (minus any damage) ({rain} vs {sun})"
    );
}
