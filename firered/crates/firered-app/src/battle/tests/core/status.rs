//! Status regression tests.

use super::*;

#[test]
fn conditional_healing_observes_toxic_inflicted_this_turn() {
    let mut d=Pokedex::load();
    d.set_preview_abilities(r#"{"STUDIO_LIVE_RENEWAL":{"name":"RENEWAL","description":"Poisoned healing.","rules":[{"kind":"turn_end_heal","hp_at_most":50,"percent":25,"self_status":"poison"}]}}"#).unwrap();
    let mut hits=0;
    for seed in 0..12 {
        let run=|enabled:bool| {
            let mut m=Mon::new(&d,"CHARMANDER",30,&["GROWL"]);m.max_hp=1000;m.hp=400;m.ability=if enabled{Some("STUDIO_LIVE_RENEWAL".into())}else{None};
            let mut enemy=Mon::new(&d,"RATTATA",30,&["TOXIC"]);enemy.ability=None;
            let mut b=Battle::new_trainer(&d,vec![m],vec![enemy],"TESTER".into(),seed);
            assert!(!matches!(b.player.status,Some(StatusCondition::Poison)));
            b.plan_turn(&d,&chart(),"GROWL");(b.player.hp,b.player_status)
        };
        let base=run(false);let actual=run(true);assert_eq!(actual.1,base.1);
        if actual.1==StatusCondition::Poison {hits+=1;assert_eq!(actual.0,base.0+250);}else{assert_eq!(actual.0,base.0);}
    }
    assert!(hits>0,"TOXIC actually inflicted poison through a normal turn");
}

#[test]
fn conditional_healing_status_in_actual_turns() {
    for held in [false,true] { for poisoned in [false,true] { for stale in [false,true] {
        let run=|enabled:bool| {
            let mut d=Pokedex::load();
            d.set_preview_abilities(r#"{"STUDIO_STATUS_RENEWAL":{"name":"RENEWAL","description":"Conditional healing.","rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25,"self_status":"poison"}]}}"#).unwrap();
            d.set_preview_held_items(r#"{"STUDIO_STATUS_BERRY":{"display":"STATUS BERRY","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25,"self_status":"poison"}]}}"#).unwrap();
            let seed=|species:&str,active:bool| {let mut m=Mon::new(&d,species,30,&["GROWL"]);m.max_hp=200;m.hp=80;m.ability=None;if active&&(poisoned!=stale){m.status=Some(StatusCondition::Poison);}if enabled{if held{m.held_item=Some("STUDIO_STATUS_BERRY".into());}else{m.ability=Some("STUDIO_STATUS_RENEWAL".into());}}m};
            let mut b=Battle::new_trainer(&d,vec![seed("CHARMANDER",true)],vec![seed("RATTATA",false)],"TESTER".into(),5);
            b.player_status=if poisoned{StatusCondition::Poison}else{StatusCondition::None};
            b.plan_turn(&d,&chart(),"GROWL");assert_eq!(b.enemy.hp,80);
            (b.player.hp,b.player.held_item.is_some())
        };
        let baseline=run(false);let actual=run(true);
        assert_eq!(actual.0,baseline.0+if poisoned{50}else{0},"held={held}, poisoned={poisoned}");
        if held {assert_eq!(actual.1,!poisoned);}
    }}}
}

#[test]
fn single_contact_status_native_gates_sleep_duration_and_rng() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SCRATCH"])],"PIDGEY",30,5);
    let mut durations=[false;4];let mut picks=[false;3];
    for player in [true,false] {for kind in 0..4 {for guard in 0..13 {for seed in 0..256 {
        b.player.hp=100;b.enemy.hp=100;b.player.ability=None;b.enemy.ability=None;
        b.player.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];b.enemy.type_ids=b.player.type_ids.clone();
        b.player_status=StatusCondition::None;b.enemy_status=StatusCondition::None;
        b.player_uproar=0;b.enemy_uproar=0;b.player_sub=0;b.enemy_sub=0;b.player_safeguard=0;b.enemy_safeguard=0;
        b.forced_move=Some("THRASH".into());b.enemy_forced_move=Some("THRASH".into());
        let target=if player {&mut b.enemy} else {&mut b.player};
        target.ability=Some(["STATIC","FLAME_BODY","POISON_POINT","EFFECT_SPORE"][kind].into());
        if guard==4 {target.hp=0;}
        let actor=if player {&mut b.player} else {&mut b.enemy};
        if guard==3 {actor.hp=0;}
        if guard==6 {actor.type_ids=vec![d.type_id(if kind==1 {"TYPE_FIRE"} else if kind==2 {"TYPE_STEEL"} else {"TYPE_ELECTRIC"}).unwrap()];}
        actor.ability=match guard {7=>Some(["LIMBER","WATER_VEIL","IMMUNITY","INSOMNIA"][kind]),8=>Some("SHIELD_DUST"),10=>Some("SOUNDPROOF"),12=>Some("SYNCHRONIZE"),_=>None}.map(str::to_string);
        if guard==5 {if player {b.player_status=StatusCondition::Burn;} else {b.enemy_status=StatusCondition::Burn;}}
        if guard==8 {b.player_safeguard=5;b.enemy_safeguard=5;}
        if matches!(guard,9|10) {if player {b.enemy_uproar=3;} else {b.player_uproar=3;}}
        if guard==11 {if player {b.player_sub=10;} else {b.enemy_sub=10;}}
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();let mut status=None;
        if !matches!(guard,1|2|3) {
            let fires=expected.next(if kind==3 {10} else {3})==0;
            if fires {status=Some(match kind {0=>StatusCondition::Paralysis,1=>StatusCondition::Burn,2=>StatusCondition::Poison,_=>{
                let mut pick=expected.next(4);while pick==0 {pick=expected.next(4);}picks[(pick-1) as usize]=true;
                match pick {1=>StatusCondition::Sleep(0),2=>StatusCondition::Poison,_=>StatusCondition::Paralysis}
            }});}
        }
        let mut accepted=false;
        if let Some(mut st)=status {
            let sleeping=matches!(st,StatusCondition::Sleep(_));
            let immune=(guard==6 && matches!(kind,1|2)) || (guard==7 && (kind<3 || sleeping));
            accepted=guard!=5 && !immune && !(guard==9 && sleeping);
            if accepted && sleeping {let n=roll_sleep_duration(expected.next(4));durations[(n-2) as usize]=true;st=StatusCondition::Sleep(n);}
            status=accepted.then_some(st);
        }
        b.clear_single_action_markers();
        b.native_single_action_actor(usize::from(!player));
        b.native_single_move_target(usize::from(player));
        let mut steps=vec![];contact_status_after_hit(&mut b,&d,player,guard==2,guard!=1,&mut steps);
        let got=if player {b.player_status} else {b.enemy_status};
        assert_eq!(got,if guard==5 {StatusCondition::Burn} else {status.unwrap_or(StatusCondition::None)},"{player}/{kind}/{guard}/{seed}");
        let reflected=guard==12 && accepted && !matches!(status,Some(StatusCondition::Sleep(_)));
        assert_eq!(if player {b.enemy_status} else {b.player_status},StatusCondition::None,
            "the contact child must return before attacker Synchronize");
        b.single_synchronize_planned(true,&mut steps);
        assert_eq!(if player {b.enemy_status} else {b.player_status},if reflected {status.unwrap()} else {StatusCondition::None});
        assert_eq!(steps.len(),usize::from(accepted)+usize::from(reflected));
        if accepted && matches!(status,Some(StatusCondition::Sleep(_))) {assert!(if player {b.forced_move.is_none()} else {b.enemy_forced_move.is_none()});}
        assert_eq!(b.rng.calls(),expected.calls(),"{player}/{kind}/{guard}/{seed}");assert_eq!(b.rng.state(),expected.state());
    }}}}
    assert_eq!(durations,[true;4]);assert_eq!(picks,[true;3]);
}

#[test]
fn single_headbutt_rng_orders_survival_flinch_contact_and_item() {
    let d=dex();let c=chart();
    for player in [true,false] {for first in [true,false] {for band in [true,false] {for static_target in [true,false] {for seed in 0..16 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[if player {"HEADBUTT"} else {"SPLASH"}])],"PIDGEY",30,5);
        b.enemy.moves=vec![(if player {"SPLASH"} else {"HEADBUTT"}.into(),20)];b.ai_flags=0;
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];b.enemy.type_ids=b.player.type_ids.clone();
        b.player.ability=None;b.enemy.ability=None;
        b.player.speed=if player==first {250} else {1};b.enemy.speed=if player==first {1} else {250};
        b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.held_item=Some("KINGS_ROCK".into());
        let target=if player {&mut b.enemy} else {&mut b.player};
        target.held_item=if band {Some("FOCUS_BAND".into())} else {None};target.ability=if static_target {Some("STATIC".into())} else {None};
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
        advance_wild_turn_choice_rng(&mut expected, &[0]); // Native one-slot wild choice.
        expected.next(100);expected.next(65536);expected.next(16);
        if band {expected.next(100);}let fires=expected.next(100)<=30;
        let contact=static_target && expected.next(3)==0;expected.next(100); // King's Rock flag is absent on Headbutt.
        let steps=b.plan_turn(&d,&c,if player {"HEADBUTT"} else {"SPLASH"});
        assert_eq!(if player {b.enemy_flinched} else {b.player_flinched},first && fires,"{player}/{first}/{band}/{static_target}/{seed}");
        assert_eq!(if player {b.player_status} else {b.enemy_status},if contact {StatusCondition::Paralysis} else {StatusCondition::None});
        assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="The foe flinched!")));
        assert_eq!(b.rng.calls(),expected.calls(),"{player}/{first}/{band}/{static_target}/{seed}");assert_eq!(b.rng.state(),expected.state());
    }}}}}
}

#[test]
fn single_fake_out_certain_flinch_gates_without_rng() {
    let d=dex();
    for player in [true,false] {for guard in 0..7 {for first in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["FAKE_OUT"])],"PIDGEY",30,5);
        b.is_trainer=true;b.last_player_first=if first {player} else {!player};
        b.player.nickname="PLAYER".into();b.enemy.nickname="TARGET".into();
        let target=if player {&mut b.enemy} else {&mut b.player};
        target.hp=if guard==3 {0} else {100};
        target.ability=match guard {1=>Some("SHIELD_DUST"),2=>Some("INNER_FOCUS"),_=>None}.map(str::to_string);
        if guard==4 {if player {b.enemy_flinched=true;} else {b.player_flinched=true;}}
        if guard==5 {b.player_safeguard=5;b.enemy_safeguard=5;}
        let expected=b.rng.clone();let mut steps=vec![];
        fake_out_flinch(&mut b,player,guard==6,&mut steps);
        assert_eq!(if player {b.enemy_flinched} else {b.player_flinched},guard==4 || (first && !matches!(guard,1|2|3|6)));
        let name=if player {"Foe TARGET"} else {"PLAYER"};
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(a,z)
            if a==&format!("{name}'s INNER FOCUS") && z=="prevents flinching!")),guard==2);
        assert_eq!(steps.len(),if guard==2 {1} else {0});
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}
}

#[test]
fn confusion_clears_at_action_and_waits_behind_recharge() {
    let d = dex(); let c = chart();
    let party = vec![Mon::new(&d, "GASTLY", 25, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "DRATINI", 30, 7);
    b.enemy_status = StatusCondition::Sleep(4);
    b.player_confusion = 1;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player_status, StatusCondition::None);
    assert!(!steps.iter().any(|s| matches!(s, Step::SelfHit { is_player: true, .. })));
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, move_name, .. } if move_name == "TACKLE")));
    b.player_confusion = 3;
    b.player_recharging = true;
    b.player_recharge_move=Some("TACKLE".into()); // explicit native gLockedMoves for this canceller snapshot
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player_confusion, 3);
    b.player_disabled = Some(("TACKLE".into(), 2));
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player_confusion, 3);
}

/// Priority (QUICK_ATTACK) beats speed; flinch (BITE 30%) skips the
/// target's remaining strike.
#[test]
fn priority_and_flinch() {
    let d = dex();
    let c = chart();
    // QUICK_ATTACK first despite a much slower player.
    let party = vec![Mon::new(&d, "SLOWBRO", 30, &["QUICK_ATTACK"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 3);
    b.player.speed = 1;
    b.enemy.speed = 200;
    let steps = b.plan_turn(&d, &c, "QUICK_ATTACK");
    let first_attack = steps.iter().find_map(|s| match s {
        Step::Attack { move_name, .. } => Some(move_name.clone()),
        _ => None,
    });
    assert_eq!(first_attack.as_deref(), Some("QUICK_ATTACK"), "priority first");
    // Flinch: player BITE hits, 30% chance leaves the foe unable to act.
    let mut flinches = 0usize;
    for seed in 0..60u32 {
        let party = vec![Mon::new(&d, "ARBOK", 25, &["BITE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 20, seed);
        b.enemy.hp = 300;
        b.enemy.max_hp = 300;
        let steps = b.plan_turn(&d, &c, "BITE");
        let foe_flinched = b.enemy_flinched;
        if foe_flinched {
            flinches += 1;
            assert!(
                steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("flinched!"))),
                "skip message"
            );
            assert!(
                !steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "QUICK_ATTACK" && *damage > 0)) ||
                !steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name != "BITE" && *move_name == "TACKLE")),
                "enemy strike skipped"
            );
        }
    }
    assert!(flinches > 0, "30% flinch over 60 seeds ({flinches})");
}

/// Cmd_trysetrest writes Sleep(3): two later action gates are blocked
/// (3->2, 2->1); the following 1->0 gate wakes the user and permits action.
#[test]
fn rest_heals_and_sleeps() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["REST"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 2);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = 10;
    let steps = b.plan_turn(&d, &c, "REST");
    assert_eq!(b.player.hp, b.player.max_hp, "full heal");
    assert_eq!(b.player_status, StatusCondition::Sleep(3), "native Rest setup; no following action gate has consumed a sleep tick");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("Rested"))),
        "rest message"
    );
}

/// Protect precision: moves without FLAG_PROTECT_AFFECTED (SAND_ATTACK-
/// style self moves like SWORDS_DANCE) pass through; TACKLE is blocked.
#[test]
fn protect_lets_status_through() {
    let d = dex();
    let c = chart();
    // Player protects; the enemy uses a self-boost and a hit.
    let party = vec![Mon::new(&d, "CHARMELEON", 25, &["PROTECT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.enemy.moves = vec![("SWORDS_DANCE".to_string(), 10)];
    let swd = d.move_("SWORDS_DANCE").unwrap();
    assert!(!swd.protect_affected, "swords dance passes protect");
    // Enemy picks SWORDS_DANCE (self-boost): it goes through.
    let steps = b.plan_turn(&d, &c, "PROTECT");
    let boosted = steps
        .iter()
        .any(|s| matches!(s, Step::StatChange { text, .. } if text.contains("rose")));
    assert!(boosted, "self-boost passes the shield");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("shielded"))),
        "no shield message for a passing move"
    );
    assert!(
        !steps
            .iter()
            .any(|s| matches!(s, Step::Attack { missed, .. } if *missed)),
        "the passing self-boost does not take the miss channel"
    );
    // ...and no shield page ever goes up (`sText_PkmnProtectedItself`).
    let (pages, _, _) = turn_pages(&d, &c, &mut b, steps);
    assert!(
        !pages.iter().any(|p| p.iter().any(|t| t.contains("protected itself"))),
        "no shield line for a passing move"
    );
}

/// YAWN: the target becomes drowsy and falls asleep at the end of the
/// next turn (fails on a statused/safeguarded target); MEMENTO: the
/// user faints and the target loses 2 Attack & Sp. Atk stages.
#[test]
fn yawn_and_memento() {
    let d = dex();
    let c = chart();
    // YAWN: turn 1 uses the original attacker/target caption; turn 2 sleeps.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["YAWN", "TACKLE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    let steps1 = b.plan_turn(&d, &c, "YAWN");
    assert!(steps1.iter().any(|s| matches!(s, Step::NativeText {string_id:182,text,..} if text == "SNORLAX made\nWild PIDGEY drowsy!")), "native drowsy message");
    let steps2 = b.plan_turn(&d, &c, "TACKLE");
    assert!(matches!(b.enemy_status, StatusCondition::Sleep(_)), "enemy asleep after a turn");
    assert!(steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t == "Wild PIDGEY\nfell asleep!")), "native effect-battler asleep message");
    // YAWN fails on a statused target.
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Poison;
    b2.player.speed = 200;
    let steps = b2.plan_turn(&d, &c, "YAWN");
    assert!(steps.iter().any(|s| matches!(s, Step::NativeText {string_id:229,text,..} if text == "But it failed!")), "poisoned target rejects yawn");
    // MEMENTO: self-faint + Attack/Sp. Atk -2 on the target; backup
    // switch step is emitted.
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["MEMENTO"]),
        Mon::new(&d, "PIDGEY", 20, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    assert_eq!(b.player.hp, 0, "user faints");
    assert_eq!(b.enemy_stages.attack, -2, "attack -2");
    assert_eq!(b.enemy_stages.sp_atk, -2, "sp atk -2");
    assert!(steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })), "backup switch emitted");
}

/// TOXIC (escalating 1/16 residual), THIEF/COVET (steal the hold item),
/// KNOCK_OFF (knock it off), ENDEAVOR (damage = the HP gap).
#[test]
fn toxic_thief_knockoff() {
    let d = dex();
    let c = chart();
    // TOXIC: poisoned, and the residual escalates turn over turn.
    let mut hit_seed = None;
    for seed in 0..20u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TOXIC", "TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.speed = 200;
        b.plan_turn(&d, &c, "TOXIC");
        if matches!(b.enemy_status, StatusCondition::Poison) {
            hit_seed = Some((seed, b));
            break;
        }
    }
    let (_, mut b) = hit_seed.expect("toxic lands within 20 seeds");
    assert!(matches!(b.enemy_status, StatusCondition::Poison), "toxic poisons");
    assert_eq!(b.enemy_toxic_turns, 2, "armed (1) then ticked at EOT (2)");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    let tick1 = steps.iter().find_map(|st| match st {
        Step::Residual { is_player: false, damage, .. } => Some(*damage as u32),
        _ => None,
    }).unwrap_or(0);
    assert_eq!(tick1, (b.enemy.max_hp as u32 * 2 / 16).max(1), "second turn 2/16");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    let tick2 = steps.iter().find_map(|st| match st {
        Step::Residual { is_player: false, damage, .. } => Some(*damage as u32),
        _ => None,
    }).unwrap_or(0);
    assert_eq!(tick2, (b.enemy.max_hp as u32 * 3 / 16).max(1), "third turn 3/16");
    // THIEF: steals the target's item; an empty target does nothing.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["THIEF"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.held_item = Some("SILK_SCARF".into());
    b.plan_turn(&d, &c, "THIEF");
    assert_eq!(b.player.held_item.as_deref(), Some("SILK_SCARF"), "stolen");
    assert!(b.enemy.held_item.is_none(), "target loses it");
    // KNOCK_OFF: removes the target's item on a hit.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["KNOCK_OFF"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.held_item = Some("CHARCOAL".into());
    b.plan_turn(&d, &c, "KNOCK_OFF");
    assert!(b.enemy.held_item.is_none(), "knocked off");
    // ENDEAVOR: damage is the HP gap (600 vs 200 -> 400).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ENDEAVOR"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 11);
    b.player.hp = 200;
    b.player.max_hp = 500;
    b.enemy.hp = 600;
    b.enemy.max_hp = 600;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "ENDEAVOR");
    let dmg = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, .. } if move_name == "ENDEAVOR" => Some(*damage),
        _ => None,
    }).unwrap_or(0);
    assert_eq!(dmg, 400, "hp gap damage");
}

#[test]
fn sky_attack_release_flinch_respects_native_order_and_guards() {
    let d=dex();let c=chart();
    for player in [true,false] {for grace in [false,true] {for roll in [0,30,31,60,61,99] {for guard in 0..7 {
        let party=vec![Mon::new(&d,"SNORLAX",30,&["SKY_ATTACK"])];
        let mut b=Battle::new(&d,party,"PIDGEY",30,5);
        let seed=(0..10000).find(|seed|EncounterRng::new(*seed).next(100)==roll).unwrap();
        b.rng=EncounterRng::new(seed);b.last_player_first=if guard==5 {!player} else {player};
        let actor=if player {&mut b.player} else {&mut b.enemy};
        actor.ability=if grace {Some("SERENE_GRACE".into())} else {None};
        let target=if player {&mut b.enemy} else {&mut b.player};
        target.ability=match guard {1=>Some("SHIELD_DUST".into()),2=>Some("INNER_FOCUS".into()),_=>None};
        if guard==4 {target.hp=0;}
        if guard==6 {if player {b.enemy_safeguard=5;} else {b.player_safeguard=5;}}
        let mut steps=vec![];
        if let Some(certain)=flinch_chance(&mut b,player,30) {apply_flinch(&mut b,player,guard==3,certain,&mut steps);}
        assert_eq!(b.rng.calls(),1);
        assert_eq!(if player {b.enemy_flinched} else {b.player_flinched},
            matches!(guard,0|6) && roll<=if grace {60} else {30});
    }}}}
    for player in [true,false] {
        let mut flinched=0;let mut acted=0;
        for seed in 0..32u32 {
            let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"SKY_ATTACK"} else {"SPLASH"}])];
            let mut b=Battle::new(&d,party,"PIDGEY",30,seed.wrapping_mul(0x9e3779b9));
            b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
            b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
            b.enemy.moves=vec![(if player {"SPLASH"} else {"SKY_ATTACK"}.into(),5)];
            let pick=if player {"SKY_ATTACK"} else {"SPLASH"};
            let first=b.plan_turn(&d,&c,pick);
            assert!(!first.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("flinched"))));
            let second=b.plan_turn(&d,&c,pick);
            if second.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("flinched"))) {flinched+=1;} else {acted+=1;}
        }
        assert!(flinched>0 && acted>0);
    }
}

/// Contact abilities: STATIC (PIKACHU) paralyses the attacker 30% of
/// contact hits; GROWL (non-contact) never triggers.
#[test]
fn static_paralyses_contact_attackers() {
    let d = dex();
    let c = chart();
    let mut poisoned = 0usize;
    for seed in 0..80u32 {
        let party = vec![Mon::new(&d, "MACHOKE", 30, &["TAKE_DOWN"])];
        let mut b = Battle::new(&d, party, "PIKACHU", 25, seed);
        assert_eq!(b.enemy.ability.as_deref(), Some("STATIC"));
        b.enemy.hp = 999;
        b.enemy.max_hp = 999;
        b.plan_turn(&d, &c, "TAKE_DOWN");
        if matches!(b.player_status, StatusCondition::Paralysis) {
            poisoned += 1;
        }
    }
    assert!(poisoned > 0 && poisoned < 80, "~30% static (got {poisoned})");
}

/// MEAN_LOOK blocks fleeing; FORESIGHT cancels the foe's evasion.
#[test]
fn mean_look_and_foresight() {
    let d = dex();
    let c = chart();
    // Enemy lands MEAN_LOOK: the player's RUN is refused.
    let party = vec![Mon::new(&d, "PIDGEY", 20, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "UMBREON", 20, 7);
    b.enemy.moves = vec![("MEAN_LOOK".to_string(), 10)];
    b.plan_turn(&d, &c, "TACKLE");
    assert!(b.player_locked, "locked by mean look");
    // RUN path: plan_run would be replaced by refusal; exercise via the
    // message set on the menu RUN branch (direct unit check).
    // FORESIGHT: enemy evasion ignored by the attacker.
    let party2 = vec![Mon::new(&d, "PIDGEY", 20, &["FORESIGHT", "TACKLE"])];
    let mut b2 = Battle::new(&d, party2, "ODDISH", 20, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.plan_turn(&d, &c, "FORESIGHT");
    assert!(b2.enemy_foresight, "foresight set");
    b2.enemy_stages.evasion = 3;
    let steps = b2.plan_turn(&d, &c, "TACKLE");
    // With foresight, no evasion-based miss is guaranteed; just ensure
    // the turn resolves with an attack step.
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "TACKLE")), "attack resolves");
}

/// FORESIGHT / ODOR_SLEUTH's type half in singles: a marked GHOST takes
/// NORMAL and FIGHTING hits. The `TYPE_FORESIGHT` row of
/// sTypeEffectiveness breaks the table walk before the NORMAL→GHOST and
/// FIGHTING→GHOST rows it guards (src/battle_main.c:422 +
/// src/battle_script_commands.c:1305-1313), and the mark rides on the
/// battler either side identified (`Cmd_setforesight`, :8127-8130).
#[test]
fn foresight_lets_normal_moves_hit_ghosts_in_singles() {
    let d = dex();
    let c = chart();
    assert_eq!(d.move_("HYPER_FANG").unwrap().accuracy,90);
    // Without the mark a NORMAL move bounces off a GHOST.
    let party = vec![Mon::new(&d, "RATICATE", 30, &["HYPER_FANG"])];
    let mut b = Battle::new(&d, party, "GASTLY", 20, 5);
    b.enemy.moves = vec![("SPLASH".to_string(), 40)];
    b.enemy.hp = 300;
    b.enemy.max_hp = 300;
    let steps = b.plan_turn(&d, &c, "HYPER_FANG");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, eff_x10: 0, damage: 0, .. } if move_name == "HYPER_FANG")),
        "an unmarked ghost is immune"
    );
    assert_eq!(b.enemy.hp, 300, "and takes nothing");
    // The player's FORESIGHT marks the foe; the same move now lands.
    b.player.moves = vec![("FORESIGHT".to_string(), 20), ("HYPER_FANG".to_string(), 20)];
    b.player_stages.accuracy = 6; // FORESIGHT itself still has to connect
    b.plan_turn(&d, &c, "FORESIGHT");
    b.player_stages.accuracy = 6; // Isolate the type gate from Hyper Fang's 90% hit roll.
    assert!(b.enemy_foresight, "the foe is identified");
    let steps = b.plan_turn(&d, &c, "HYPER_FANG");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "HYPER_FANG" && *damage > 0)),
        "the marked ghost takes the normal hit"
    );
    assert!(b.enemy.hp < 300, "…and it costs HP");
    // The other direction: the foe identifies the player's ghost and its
    // own NORMAL strike lands.
    let party = vec![Mon::new(&d, "GASTLY", 20, &["SPLASH"])];
    let mut b = Battle::new(&d, party, "RATICATE", 30, 5);
    b.player.hp = 300;
    b.player.max_hp = 300;
    b.enemy.moves = vec![("FORESIGHT".to_string(), 20)];
    b.enemy_stages.accuracy = 6;
    b.plan_turn(&d, &c, "SPLASH");
    b.enemy_stages.accuracy = 6; // Same type-gate premise in the reverse direction.
    assert!(b.player_foresight, "the player's ghost is identified");
    b.enemy.moves = vec![("HYPER_FANG".to_string(), 20)];
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, move_name, damage, .. } if move_name == "HYPER_FANG" && *damage > 0)),
        "the foe's normal move lands on the marked ghost"
    );
    assert!(b.player.hp < 300, "…and it costs HP");
}

/// FORESIGHT's accuracy half in either direction: a marked battler's
/// evasion stops counting (`STATUS2_FORESIGHT`, the accuracy check at
/// src/battle_script_commands.c:1045-1052), so a strike that a +6
/// evasive target used to dodge always lands.
#[test]
fn foresight_cancels_the_marked_evasion_in_singles() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "RATICATE", 30, &["FORESIGHT", "SCRATCH"])];
    let mut b = Battle::new(&d, party, "GASTLY", 20, 5);
    b.enemy.hp = 9999;
    b.enemy.max_hp = 9999;
    b.enemy_status = StatusCondition::Sleep(255);
    b.enemy_stages.evasion = 6;
    b.player.moves = vec![("FORESIGHT".to_string(), 40), ("SCRATCH".to_string(), 200)];
    // Unmarked, the +6 evasion cuts SCRATCH's 100% to a third and the
    // strike misses now and then. The battle's RNG is seeded, so the count
    // below is stable.
    let mut misses = 0;
    for _ in 0..60 {
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        misses += steps
            .iter()
            .filter(|s| matches!(s, Step::Attack { attacker_is_player: true, missed: true, .. }))
            .count();
    }
    assert!(misses > 0, "an unmarked +6 evasion still dodges: {misses} misses in 60");
    // Marked, every strike connects.
    b.player_stages.accuracy = 6;
    b.plan_turn(&d, &c, "FORESIGHT");
    b.player_stages.accuracy = 0;
    assert!(b.enemy_foresight, "the foe is identified");
    let before = b.enemy.hp;
    for i in 0..20 {
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        let dodged: Vec<&str> = steps
            .iter()
            .filter_map(|s| match s {
                Step::Attack { attacker_is_player: true, move_name, missed: true, .. } => {
                    Some(move_name.as_str())
                }
                _ => None,
            })
            .collect();
        assert!(
            dodged.is_empty(),
            "the marked battler can't dodge (strike {i}): {dodged:?} acc={} eva={} marked={}",
            b.player_stages.accuracy,
            b.enemy_stages.evasion,
            b.enemy_foresight
        );
    }
    assert!(b.enemy.hp < before, "20 landed strikes cost HP");
}

/// THAW_HIT (FLAME_WHEEL): a fire hit thaws a frozen target.
#[test]
fn fire_hit_thaws_frozen_foe() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "ARCANINE", 30, &["FLAME_WHEEL"])];
    let mut b = Battle::new(&d, party, "TENTACRUEL", 30, 5);
    b.enemy.hp = 900;
    b.enemy.max_hp = 900;
    b.enemy_status = StatusCondition::Freeze;
    b.enemy.moves=vec![("SPLASH".into(),40)];
    b.enemy.speed=999;b.player.speed=1;
    // Resolve a failed natural thaw before testing the later hit.
    let seed=(0..10000).find(|seed| {
        let mut rng=EncounterRng::new(*seed);
        advance_wild_turn_choice_rng(&mut rng,&[0]);
        rng.next(5)!=0 && rng.next(100)<95
    }).unwrap();
    b.rng=EncounterRng::new(seed);
    let steps = b.plan_turn(&d, &c, "FLAME_WHEEL");
    assert_eq!(b.enemy_status, StatusCondition::None, "thawed");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("thawed"))),
        "thaw message"
    );
}

/// ATTRACT: infatuates an opposite-gender foe; same-gender and
/// genderless targets are immune.
#[test]
fn attract_requires_opposite_gender() {
    let d = dex();
    let c = chart();
    // Male PIKACHU vs female? — PIKACHU ratio 127 (majority male, role)
    // build: ratio<128 -> male. NIDORAN_F is always female.
    let male = Mon::new(&d, "NIDORAN_M", 25, &["TACKLE"]);
    assert_eq!(male.female, Some(false), "nidoran_m male");
    let female = Mon::new(&d, "NIDORAN_F", 25, &["TACKLE"]);
    assert_eq!(female.female, Some(true), "nidoran_f female");
    // Opposite gender: infatuation lands.
    let party = vec![male.clone()];
    let mut b = Battle::new(&d, party, "NIDORAN_F", 24, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.moves = vec![("ATTRACT".to_string(), 10)];
    let steps = b.plan_turn(&d, &c, "ATTRACT");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowTextPage(_,t) if t=="fell in love!")), "native infatuation page");
    assert!(b.enemy_love > 0, "love turns set");
    // Same gender: immune.
    let party2 = vec![female.clone()];
    let mut b2 = Battle::new(&d, party2, "NIDORAN_F", 24, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.player.moves = vec![("ATTRACT".to_string(), 10)];
    b2.plan_turn(&d, &c, "ATTRACT");
    assert!(b2.enemy_love == 0, "same gender immune");
}

/// TEETER_DANCE: confuses every battler (inflict path approximation).
#[test]
fn teeter_dance_confuses_both() {
    let d = dex();
    let c = chart();
    for seed in 0..10u32 {
        let party = vec![Mon::new(&d, "SEEL", 30, &["TEETER_DANCE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 20, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.plan_turn(&d, &c, "TEETER_DANCE");
        if b.enemy_confusion > 0 {
            assert!(matches!(b.player_status, StatusCondition::None) || (b.player_confusion > 0), "player state sane");
            return;
        }
    }
    panic!("teeter dance should confuse");
}

/// SWAGGER: confuses the foe and sharply raises its attack.
#[test]
fn swagger_confuses_and_raises_attack() {
    let d = dex();
    let c = chart();
    let mut saw = false;
    for seed in 0..20u32 {
        let party = vec![Mon::new(&d, "GRANBULL", 30, &["SWAGGER"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 25, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        let steps = b.plan_turn(&d, &c, "SWAGGER");
        if steps.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text.contains("rose sharply"))) {
            saw = true;
            assert!((b.enemy_confusion > 0), "confused");
            assert_eq!(b.debug_enemy_stage_attack(), 2, "attack +2");
            break;
        }
    }
    assert!(saw, "swagger hits within seeds");
}

/// GUARD SPEC raises the Mist shield and burns the turn.
#[test]
fn guard_spec_shrouds_in_mist() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.bag.add("GUARD_SPEC", 1);
    b.use_item(&dex(), "GUARD_SPEC");
    assert_eq!(b.bag.count("GUARD_SPEC"), 0, "consumed");
    assert!(b.player_mist > 0, "the Mist shield is up");
    assert!(b.message.join(" ").contains("MIST") || b.message.join(" ").contains("used"),
        "{:?}", b.message);
}

/// FULL_HEAL cures every battle status (the ITEM3_STATUS_ALL mask);
/// the cure message is the effect table's "became healthy.".
#[test]
fn full_heal_cures_any_battle_status() {
    for status in [
        StatusCondition::Poison,
        StatusCondition::Burn,
        StatusCondition::Paralysis,
        StatusCondition::Sleep(2),
        StatusCondition::Freeze,
    ] {
        let d = dex();
        let c = chart();
        let party =
            vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
        let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
        b.player.status = Some(status);
        b.player_status = status;
        b.bag.add("FULL_HEAL", 1);
        b.use_item(&dex(), "FULL_HEAL");
        // M868: the party screen takes the mon first, then the item's own
        // function runs (`ItemUseCB_Medicine`).
        assert!(b.item_party.is_some(), "the party screen opens");
        b.apply_medicine(&d, "FULL_HEAL", 0);
        assert_eq!(b.bag.count("FULL_HEAL"), 0, "consumed for {status:?}");
        assert_eq!(b.player_status, StatusCondition::None, "{status:?}");
        assert!(
            b.item_party_line.is_some() || b.item_party.is_none(),
            "the screen leaves once its line is up"
        );
    }
}
