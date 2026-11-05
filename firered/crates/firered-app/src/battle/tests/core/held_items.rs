//! Held items regression tests.

use super::*;

#[test]
fn owned_held_healing_runs_in_single_turn_and_records_consumption() {
    let mut d=Pokedex::load();d.set_preview_held_items(r#"{"STUDIO_TURN_BERRY":{"display":"DRAFT BERRY","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":50,"percent":25}]}}"#).unwrap();
    let mut mon=Mon::new(&d,"CHARMANDER",30,&["GROWL"]);mon.max_hp=200;mon.hp=40;mon.held_item=Some("STUDIO_TURN_BERRY".into());
    let mut b=Battle::new_trainer(&d,vec![mon],vec![Mon::new(&d,"RATTATA",30,&["GROWL"])],"TESTER".into(),5);
    b.plan_turn(&d,&chart(),"GROWL");assert_eq!(b.player.hp,90);assert!(b.player.held_item.is_none());
    b.plan_turn(&d,&chart(),"GROWL");assert_eq!(b.player.hp,90);
}

#[test]
fn single_multi_shell_bell_retains_full_hp_substitute_record_until_healing() {
    let d=dex();let c=chart();
    for player in [true,false] {for full in [true,false] {for sub in [0,8] {
        let run=|bell:bool| {
            let party=vec![Mon::new(&d,"SNORLAX",40,&[if player {"TRIPLE_KICK"} else {"SPLASH"}])];
            let mut b=Battle::new(&d,party,"SNORLAX",40,5);b.ai_flags=0;b.enemy.moves=vec![(if player {"SPLASH"} else {"TRIPLE_KICK"}.into(),20)];
            b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
            let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=if full {160} else {100};actor.max_hp=160;actor.attack=200;actor.held_item=bell.then(||"SHELL_BELL".into());
            let target=if player {&mut b.enemy} else {&mut b.player};target.hp=20000;target.max_hp=20000;target.defense=50;target.ability=Some("ROUGH_SKIN".into());
            if player {b.enemy_sub=sub;} else {b.player_sub=sub;}
            let steps=b.plan_turn(&d,&c,if player {"TRIPLE_KICK"} else {"SPLASH"});(b,steps)
        };
        let (b,steps)=run(true);let (control,_)=run(false);
        let mut hp=if full {160u16} else {100};let mut record=0;let mut hits=0;let mut heals=0;
        for step in &steps {if let Step::MultiAttack {attacker_is_player,before_hp,after_hp,damage,..}=step {
            if *attacker_is_player!=player {continue;}
            let side=usize::from(!player);assert_eq!(before_hp[side],hp);
            let doll=hits==0 && sub>0;let loss=if doll {sub} else {*damage};
            if record==0 {record=loss;}if !doll {hp=hp.saturating_sub(10);}
            if record>0 && hp<160 {hp=hp.saturating_add((record/8).max(1)).min(160);record=0;heals+=1;}
            assert_eq!(after_hp[side],hp,"{player}/{full}/{sub}/{hits}");hits+=1;
        }}
        assert_eq!(hits,3);assert_eq!(if player {b.player.hp} else {b.enemy.hp},hp);
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowTextPage(t,_) if t.contains("SHELL BELL"))).count(),heals);
        assert_eq!(b.rng.calls(),control.rng.calls());assert_eq!(b.rng.state(),control.rng.state());
    }}}
}

#[test]
fn single_shell_bell_actual_loss_gates_caps_and_untracked_healing() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SCRATCH"])],"SNORLAX",30,5);
    for player in [true,false] {for dealt in [0,1,7,8,16,100,u16::MAX] {for hp in [0,100,159,160] {for held in [true,false] {
        b.player.hp=hp;b.enemy.hp=hp;b.player.max_hp=160;b.enemy.max_hp=160;
        b.player_sub=10;b.enemy_sub=10;b.bide_phase=1;b.enemy_bide_phase=1;b.bide_stored=37;b.enemy_bide_stored=37;
        b.player_took_phys=17;b.enemy_took_phys=17;b.player_took_special=23;b.enemy_took_special=23;
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.held_item=held.then(||"SHELL_BELL".into());
        let rng=b.rng.clone();let mut steps=vec![];shell_bell_after_hit(&mut b,player,dealt,&mut steps);
        let heals=dealt!=0 && dealt!=u16::MAX && hp>0 && hp<160 && held;
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},if heals {hp.saturating_add((dealt/8).max(1)).min(160)} else {hp});
        assert_eq!(steps.len(),usize::from(heals));
        if heals {assert!(matches!(&steps[0],Step::ShowTextPage(a,z) if a.contains("SHELL BELL") && z=="restored its HP a little!"));}
        assert_eq!((b.bide_stored,b.enemy_bide_stored,b.player_took_phys,b.enemy_took_special),(37,37,17,23));
        assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.rng.state(),rng.state());
    }}}}
}

#[test]
fn single_shell_bell_pipeline_uses_body_substitute_survival_and_source_faint_order() {
    let d=dex();let c=chart();
    for player in [true,false] {for scenario in 0..8 {
        let endure=matches!(scenario,1|2);let target_move=if endure {"ENDURE"} else {"SPLASH"};
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"SCRATCH"} else {target_move}])];
        let mut b=Battle::new(&d,party,"SNORLAX",30,5);b.ai_flags=0;
        b.enemy.moves=vec![(if player {target_move} else {"SCRATCH"}.into(),20)];
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=if scenario==6 {1} else {100};actor.max_hp=160;actor.attack=200;actor.held_item=Some("SHELL_BELL".into());
        let hp=match scenario {0|2|5=>1,1=>4,_=>1000};
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=hp;target.max_hp=1000;target.defense=100;target.ability=matches!(scenario,6|7).then(||"ROUGH_SKIN".into());
        if player {b.enemy_sub=if scenario==3 {1} else if scenario==4 {8} else {0};b.enemy_destiny=scenario==5;}
        else {b.player_sub=if scenario==3 {1} else if scenario==4 {8} else {0};b.player_destiny=scenario==5;}
        let steps=b.plan_turn(&d,&c,if player {"SCRATCH"} else {target_move});
        let nominal=steps.iter().find_map(|s|if let Step::Attack {move_name,damage,..}=s {if move_name=="SCRATCH" {Some(*damage)} else {None}} else {None}).unwrap();assert!(nominal>=8);
        let loss=match scenario {0|3=>1,1=>3,2=>0,4=>8,_=>nominal};
        let alive=!matches!(scenario,5|6);let expected=if !alive {0} else {(100u16-if scenario==7 {10} else {0}).saturating_add(if loss>0 {(loss/8).max(1)} else {0}).min(160)};
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},expected,"{player}/{scenario}");
        let bell=steps.iter().position(|s|matches!(s,Step::ShowTextPage(t,_) if t.contains("SHELL BELL")));
        assert_eq!(bell.is_some(),alive && loss>0);
        if scenario==7 {let skin=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("rough skin"))).unwrap();assert!(skin<bell.unwrap());}
        assert_eq!(if player {b.player.held_item.as_deref()} else {b.enemy.held_item.as_deref()},Some("SHELL_BELL"));
    }}
}

#[test]
fn single_zero_body_loss_skips_contact_abilities_color_change_and_kings_rock_rng() {
    let d=dex();let c=chart();
    for player in [true,false] {for sub in [0,1] {for ability in ["ROUGH_SKIN","STATIC","POISON_POINT","FLAME_BODY","EFFECT_SPORE","CUTE_CHARM","COLOR_CHANGE"] {for king in [true,false] {
        let run=|ability:Option<&str>,king:bool| {
            let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"BITE"} else {"ENDURE"}])];
            let mut b=Battle::new(&d,party,"SNORLAX",30,5);b.ai_flags=0;
            b.enemy.moves=vec![(if player {"ENDURE"} else {"BITE"}.into(),20)];
            b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=100;actor.max_hp=160;actor.female=Some(false);actor.held_item=king.then(||"KINGS_ROCK".into());
            let target=if player {&mut b.enemy} else {&mut b.player};target.hp=if sub>0 {4} else {1};target.ability=ability.map(String::from);target.female=Some(true);
            if player {b.enemy_sub=sub;} else {b.player_sub=sub;}
            let steps=b.plan_turn(&d,&c,if player {"BITE"} else {"ENDURE"});(b,steps)
        };
        let (control,_)=run(None,false);let (b,steps)=run(Some(ability),king);
        assert_eq!(b.rng.calls(),control.rng.calls(),"{player}/{sub}/{ability}/{king}");assert_eq!(b.rng.state(),control.rng.state());
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},100);
        assert_eq!(if player {b.enemy.hp} else {b.player.hp},if sub>0 {4} else {1});
        assert_eq!(if player {b.enemy.type_ids} else {b.player.type_ids},d.species("SNORLAX").unwrap().types.iter().filter_map(|t|d.type_id(t)).collect::<Vec<_>>());
        assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("rough skin") || t.contains("COLOR CHANGE"))));
    }}}}
}

#[test]
fn single_kings_rock_draws_before_flag_hp_and_immunity_checks() {
    let d=dex();let seeds:Vec<_>=[0,9,10,99].into_iter().map(|r|
        (0..10000).find(|s|EncounterRng::new(*s).next(100)==r).unwrap()).collect();
    for player in [true,false] {for flagged in [true,false] {for guard in 0..8 {for first in [true,false] {for &seed in &seeds {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SCRATCH"])],"PIDGEY",30,5);
        b.last_player_first=if first {player} else {!player};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.held_item=if guard==7 {None} else {Some("KINGS_ROCK".into())};
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=if guard==3 {0} else {100};
        target.ability=match guard {1=>Some("SHIELD_DUST"),2=>Some("INNER_FOCUS"),_=>None}.map(str::to_string);
        if guard==4 {if player {b.enemy_flinched=true;} else {b.player_flinched=true;}}
        if guard==5 {b.player_safeguard=5;b.enemy_safeguard=5;}
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
        let fires=if matches!(guard,6|7) {false} else {expected.next(100)<10 && flagged};
        let mut steps=vec![];kings_rock_flinch(&mut b,player,guard==6,flagged,&mut steps);
        assert_eq!(if player {b.enemy_flinched} else {b.player_flinched},guard==4 || (fires && first && matches!(guard,0|5)));
        assert!(steps.is_empty());assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}}}
}

/// LEFTOVERS: 1/16 max HP recovered at every turn end (HOLD_EFFECT).
#[test]
fn leftovers_heal_each_turn() {
    let mut b = test_battle(42);
    b.player.max_hp = 160;
    b.player.hp = 100;
    b.player.speed = 999; // act first: no enemy hit muddles the HP math
    b.player.held_item = Some("LEFTOVERS".into());
    b.enemy.hp = b.enemy.max_hp;
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    let healed = steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("LEFTOVERS")));
    assert!(healed, "leftovers heal text expected");
    assert!(b.player.hp < 110, "enemy's hit landed (100+10-17=93 path)");
}

#[test]
fn quick_claw_native_shared_u16_threshold_and_holder_changes() {
    let d=dex();let c=chart();
    for seed in 0..128 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,seed);
        b.player.held_item=Some("QUICK_CLAW".into());b.enemy.held_item=Some("QUICK_CLAW".into());
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();let draw=expected.next(65536);
        b.roll_quick_claw_flags();
        assert_eq!(u32::from(b.random_turn_number),draw);
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
        assert_eq!((b.player_quick_claw,b.enemy_quick_claw),(draw<13107,draw<13107));
        // A field/item change reuses the turn's draw; no second Random.
        b.enemy.held_item=None;b.refresh_quick_claw_flags();
        assert_eq!((b.player_quick_claw,b.enemy_quick_claw),(draw<13107,false));
        assert_eq!(b.rng.calls(),1);
        b.player.held_item=None;b.rng=EncounterRng::new(seed);b.roll_quick_claw_flags();
        assert_eq!(b.rng.calls(),1,"turn draw exists even without a holder");
    }
    let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,0);
    b.player.held_item=Some("QUICK_CLAW".into());b.enemy.held_item=Some("QUICK_CLAW".into());
    for (draw,active) in [(13106,true),(13107,false),(65535,false)] {
        b.random_turn_number=draw;b.refresh_quick_claw_flags();
        assert_eq!((b.player_quick_claw,b.enemy_quick_claw),(active,active));
    }
    b.random_turn_number=0;b.player.speed=1;b.enemy.speed=999;
    b.turn_player_move=Some("SPLASH".into());b.turn_enemy_move=Some("SPLASH".into());
    let mut orders=[false;2];
    for seed in 0..32 {
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();let first=expected.next(2)==0;
        assert_eq!(b.endturn_order(&d),if first {[true,false]} else {[false,true]});
        orders[usize::from(first)]=true;
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }
    assert_eq!(orders,[true,true],"both activated claws tie at UINT_MAX despite different base speeds");
    b.turn_player_move=Some("QUICK_ATTACK".into());b.rng=EncounterRng::new(1);
    assert_eq!(b.endturn_order(&d),[true,false]);assert_eq!(b.rng.calls(),0,"priority wins before speed ties");
    let _=c;
}

#[test]
fn quick_claw_native_turn_draw_precedes_choice_and_both_claws_tie() {
    let d=dex();let c=chart();let mut orders=[false;2];
    for seed in 0..128 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"MAGIKARP",30,&["SPLASH"])],"PIDGEY",30,seed);
        b.player.held_item=Some("QUICK_CLAW".into());b.enemy.held_item=Some("QUICK_CLAW".into());
        b.player.speed=1;b.enemy.speed=999;b.enemy.moves=vec![("SPLASH".into(),40)];
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();let turn=expected.next(65536);
        advance_wild_opponent_choice_rng(&mut expected,&[0]);
        let first=turn<13107 && expected.next(2)==0;
        if turn<13107 {expected.next(2);orders[usize::from(first)]=true;} // residual order's new tie
        b.plan_turn(&d,&c,"SPLASH");
        assert_eq!(b.last_player_first,first,"seed {seed}");
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }
    assert_eq!(orders,[true,true]);
}

/// Species-specific hold items (decomp CalculateBaseDamage):
/// THICK_CLUB ×2 attack, LIGHT_BALL/DEEP_SEA_TOOTH ×2 spAtk, SOUL_DEW
/// ×1.5 for the Lati twins; DEEP_SEA_SCALE halves the incoming hit.
#[test]
fn held_species_items() {
    let d = dex();
    let c = chart();
    let run = |species: &str, mv: &str, held: Option<&str>| -> u16 {
        let party = vec![Mon::new(&d, species, 30, &[mv])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, 23);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.held_item = held.map(|s| s.into());
        let steps = b.plan_turn(&d, &c, mv);
        steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == mv => Some(*damage),
            _ => None,
        }).unwrap_or(0)
    };
    assert_within_spread(run("MAROWAK", "BONE_CLUB", Some("THICK_CLUB")) as u32,
                         run("MAROWAK", "BONE_CLUB", None) as u32 * 2, "thick club doubles attack");
    assert_within_spread(run("PIKACHU", "THUNDERBOLT", Some("LIGHT_BALL")) as u32,
                         run("PIKACHU", "THUNDERBOLT", None) as u32 * 2, "light ball doubles spAtk");
    assert_within_spread(run("LATIOS", "DRAGON_BREATH", Some("SOUL_DEW")) as u32,
                         run("LATIOS", "DRAGON_BREATH", None) as u32 * 3 / 2, "soul dew ×1.5");
    // Defense side: CLAMPERL + DEEP_SEA_SCALE halves the special hit.
    let dealt = |held: Option<&str>| -> u16 {
        let party = vec![Mon::new(&d, "LATIOS", 40, &["DRAGON_BREATH"])];
        let mut b = Battle::new(&d, party, "CLAMPERL", 30, 31);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.enemy.held_item = held.map(|s| s.into());
        let steps = b.plan_turn(&d, &c, "DRAGON_BREATH");
        steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "DRAGON_BREATH" => Some(*damage),
            _ => None,
        }).unwrap_or(0)
    };
    assert_within_spread(dealt(Some("DEEP_SEA_SCALE")) as u32,
                         dealt(None) as u32 / 2, "sea scale halves special hit");
}

/// Battle hold items: QUICK_CLAW (20% first), KING'S_ROCK (10% flinch
/// on the damaged target), SCOPE_LENS (+1 crit stage), SHELL_BELL (the
/// attacker heals 1/8 of the damage dealt).
#[test]
fn battle_hold_items() {
    let d = dex();
    let c = chart();
    let player_first_at = |held: Option<&str>| -> Vec<bool> {
        let mut out = Vec::new();
        for seed in 0..120u32 {
            let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
            let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.player.speed = 1;
            b.enemy.speed = 100;
            b.player.held_item = held.map(|s| s.into());
            let steps = b.plan_turn(&d, &c, "TACKLE");
            // First strike = whichever side's Attack step comes first in
            // the turn script (missed attacks still count as a strike).
            let first = steps.iter().find_map(|st| match st {
                Step::Attack { attacker_is_player, .. } => Some(*attacker_is_player),
                _ => None,
            }).unwrap_or(false);
            out.push(first);
        }
        out
    };
    let plain = player_first_at(None);
    assert!(plain.iter().all(|f| !f), "slow player always second without the claw");
    let quick = player_first_at(Some("QUICK_CLAW"));
    let once = quick.iter().filter(|f| **f).count();
    assert!(once > 0 && once < quick.len(), "quick claw sometimes first (got {once}/120)");
    // KING'S_ROCK: 10% flinch appears on some seeds only.
    let mut flinches = 0usize;
    for seed in 0..300u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.speed=200;
        b.player.held_item = Some("KINGS_ROCK".into());
        let steps = b.plan_turn(&d, &c, "TACKLE");
        if b.enemy_flinched {
            flinches += 1;
        }
    }
    assert!(flinches > 0 && flinches < 300, "kings rock flinches sometimes ({flinches}/300)");
    // SCOPE_LENS: crit rate 1/16 -> 1/8 (measured over 600 seeds).
    let crits = |held: Option<&str>| -> usize {
        let mut n = 0usize;
        for seed in 0..600u32 {
            let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
            let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.enemy_status = StatusCondition::Sleep(3);
            b.player.held_item = held.map(|s| s.into());
            let steps = b.plan_turn(&d, &c, "TACKLE");
            if steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "A critical hit!")) {
                n += 1;
            }
        }
        n
    };
    let cp = crits(None);
    let cl = crits(Some("SCOPE_LENS"));
    assert!(cl > cp, "scope lens raises crit rate ({cp} -> {cl})");
    // SHELL_BELL: heals 1/8 of the damage dealt (rounded up to 1).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = (b.player.max_hp * 2 / 3).max(1);
    b.player.held_item = Some("SHELL_BELL".into());
    let steps = b.plan_turn(&d, &c, "TACKLE");
    let dmg = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, .. } if move_name == "TACKLE" => Some(*damage),
        _ => None,
    }).unwrap_or(0);
    let healed = b.player.hp as i32
        - (((b.player.max_hp * 2 / 3).max(1)) as i32);
    assert_eq!(healed as u16, (dmg / 8).max(1), "shell bell heals 1/8 ({dmg} dmg)");
}

#[test]
fn trick_swaps_items() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TRICK"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.held_item = Some("CHARCOAL".into());
    b.enemy.held_item = Some("SILK_SCARF".into());
    b.plan_turn(&d, &c, "TRICK");
    assert_eq!(b.player.held_item.as_deref(), Some("SILK_SCARF"), "player gets enemy item");
    assert_eq!(b.enemy.held_item.as_deref(), Some("CHARCOAL"), "enemy gets player item");
    // Double empty pair fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TRICK"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "TRICK");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "double empty fails");
    // STICKY_HOLD blocks.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TRICK"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.held_item = Some("CHARCOAL".into());
    b.enemy.ability = Some("STICKY_HOLD".into());
    let steps = b.plan_turn(&d, &c, "TRICK");
    assert_eq!(b.player.held_item.as_deref(), Some("CHARCOAL"), "sticky blocks");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowTextPage(head,tail) if head.contains("STICKY HOLD") && tail=="made TRICK ineffective!")), "sticky activation text");
}

/// WEATHER_BALL (100 power in weather), BRICK_BREAK (shatter the foe's
/// screens) and MAGIC_COAT (deflect a foe status move, simplified).
#[test]
fn weatherball_brick_magiccoat() {
    let d = dex();
    let c = chart();
    // WEATHER_BALL: the weather doubles the 50 power *and* retypes the
    // blast (`Cmd_setweatherballtype`, battle_script_commands.c:9345-9367),
    // so the doubling is only isolated when both sides of the retype stay
    // physical, neutral and STAB-free: SANDSTORM's ROCK against a plain
    // NORMAL target (ALAKAZAM carries neither type), with the two attack
    // stats and two defense stats pinned equal.
    let hit = |weather: u8| -> u16 {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["WEATHER_BALL"])];
        let mut b = Battle::new(&d, party, "RATTATA", 22, 5);
        b.player.attack = 200;
        b.player.sp_atk = 200;
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.defense = 100;
        b.enemy.sp_def = 100;
        b.enemy_status = StatusCondition::Sleep(3);
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        let steps = b.plan_turn(&d, &c, "WEATHER_BALL");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "WEATHER_BALL" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let plain = hit(0);
    let sandy = hit(3);
    assert!(sandy >= plain * 2 - 4 && sandy <= plain * 2 + 4, "weather doubling ({plain} -> {sandy})");
    // BRICK_BREAK: a hit clears the foe's reflect.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["BRICK_BREAK"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_reflect = 3;
    b.plan_turn(&d, &c, "BRICK_BREAK");
    assert_eq!(b.enemy_reflect, 0, "reflect shattered");
    // MAGIC_COAT: a foe GROWL bounces off the coated side.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MAGIC_COAT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    // The enemy must actually HAVE a status move: use GROWL only.
    b.enemy.moves = vec![("GROWL".into(), 30)];
    // The enemy's GROWL is bounced in the SAME turn the coat is armed
    // (the flag clears at the next turn start) — and the bounce is
    // reproduced: the GROWL strikes its own user.
    let steps = b.plan_turn(&d, &c, "MAGIC_COAT");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "It prepared a MAGIC COAT!")), "coat armed");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.contains("was bounced back by MAGIC COAT!"))), "bounced");
    assert_eq!(b.enemy_stages.attack, -1, "the bounced GROWL struck its own user");
    assert_eq!(b.player_stages.attack, 0, "coat holder unaffected");
}

/// M1075: the defender's EVASION_UP hold item — BRIGHT_POWDER (param 10)
/// and LAX_INCENSE (param 5) — scales the finished accuracy, the last step
/// of `Cmd_accuracycheck` (battle_script_commands.c:1085-1090).
#[test]
fn evasion_items_shave_the_accuracy() {
    let d = dex();
    let c = chart();
    let misses = |item: Option<&str>| -> usize {
        let mut n = 0usize;
        for seed in 0..200u32 {
            let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
            let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.enemy_status = StatusCondition::Sleep(3);
            b.enemy.held_item = item.map(|s| s.into());
            let steps = b.plan_turn(&d, &c, "TACKLE");
            if steps.iter().any(|s| matches!(s, Step::Attack { move_name, missed, .. } if move_name == "TACKLE" && *missed)) {
                n += 1;
            }
        }
        n
    };
    // TACKLE is a 95-accuracy move, so the bare misses are the baseline.
    let bare = misses(None);
    let powder = misses(Some("BRIGHT_POWDER"));
    let incense = misses(Some("LAX_INCENSE"));
    assert!(bare > 0, "the baseline whiffs at all ({bare}/200)");
    assert!(incense > bare, "LAX_INCENSE adds its 5% ({bare} -> {incense})");
    assert!(powder > incense, "BRIGHT_POWDER adds 10% ({incense} -> {powder})");
}

/// M1075: CHOICE_BAND — the physical Attack stat is ×1.5
/// (`CalculateBaseDamage`, src/pokemon.c:2463-2464) and the holder is
/// locked into the move it used (`MOVEEND_CHOICE_MOVE`,
/// battle_script_commands.c:4133-4162), a lock a switch clears.
#[test]
fn choice_band_boosts_and_locks() {
    let d = dex();
    let c = chart();
    let damage = |item: Option<&str>, mv: &str| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE", "EMBER"])];
        let mut b = Battle::new(&d, party, "GEODUDE", 30, 7);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.held_item = item.map(|s| s.into());
        let steps = b.plan_turn(&d, &c, mv);
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == mv => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let plain_phys = damage(None, "TACKLE");
    let band_phys = damage(Some("CHOICE_BAND"), "TACKLE");
    assert!(plain_phys > 0 && band_phys > plain_phys, "physical hit grows ({plain_phys} -> {band_phys})");
    assert!(band_phys <= plain_phys * 3 / 2 + 1, "…but only by half");
    // The special side reads spAttack, which the band does not touch.
    assert_eq!(
        damage(Some("CHOICE_BAND"), "EMBER"),
        damage(None, "EMBER"),
        "a special move is untouched"
    );
    // The lock: TACKLE first, then GROWL is answered with TACKLE.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE", "GROWL"])];
    let mut b = Battle::new(&d, party, "MAGIKARP", 5, 3);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.held_item = Some("CHOICE_BAND".into());
    b.player.speed = 500;
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player_choiced.as_deref(), Some("TACKLE"), "the band recorded the move");
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "TACKLE")),
        "the locked move is used"
    );
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowTextPage(_, t) if t.contains("GROWL"))),
        "GROWL never went out"
    );
    // A switch-in wipes the lock (`SwitchInClearSetData`,
    // src/battle_main.c:2426).
    b.switch_in_clear(true, false);
    assert!(b.player_choiced.is_none(), "the bench clears the choice");
}

/// M1075: the foe's own CHOICE_BAND locks it too — the AI's pick is
/// answered with the recorded move.
#[test]
fn the_foes_choice_band_locks_its_ai_pick() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "MAGIKARP", 30, 3);
    b.player.hp = 3000;
    b.player.max_hp = 3000;
    b.player.speed = 500;
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy.moves = vec![("TACKLE".into(), 30), ("SPLASH".into(), 30)];
    b.enemy.held_item = Some("CHOICE_BAND".into());
    b.enemy.speed = 1;
    b.plan_turn(&d, &c, "TACKLE");
    let locked = b.enemy_choiced.clone();
    assert!(locked.is_some(), "the foe locked something");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: false, move_name, .. } if Some(move_name) == locked.as_ref())),
        "the foe repeats its locked move"
    );
}

/// M1075: the sleep berries clear the NIGHTMARE with the sleep
/// (`HOLD_EFFECT_CURE_SLP` :2757-2762, `HOLD_EFFECT_CURE_STATUS`'s sleep
/// arm :2774-2779) — and LUM's *non*-sleep cures leave the flag alone.
#[test]
fn the_sleep_berries_clear_the_nightmare() {
    let d = dex();
    let run = |item: &str, status: StatusCondition, nightmare: bool| -> (StatusCondition, bool) {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player_status = status;
        b.player_nightmare = nightmare;
        b.player.held_item = Some(item.into());
        // Inspect the item arm itself. The later NIGHTMARE table slot
        // independently clears any awake battler's leftover flag.
        b.ent_items(true,false,&mut Vec::new());
        (b.player_status, b.player_nightmare)
    };
    assert_eq!(
        run("CHESTO_BERRY", StatusCondition::Sleep(2), true),
        (StatusCondition::None, false),
        "CHESTO wakes it and the nightmare goes"
    );
    assert_eq!(
        run("LUM_BERRY", StatusCondition::Sleep(2), true),
        (StatusCondition::None, false),
        "LUM's sleep arm does the same"
    );
    assert_eq!(
        run("LUM_BERRY", StatusCondition::Poison, true),
        (StatusCondition::None, true),
        "a poison cure is not a sleep cure"
    );
}

/// M1075: KING'S_ROCK's flinch needs `FLAG_KINGS_ROCK_AFFECTED`
/// (battle_script_commands.c:2995-3007 checks the flag *after* the 10%
/// draw, so the RNG stream is unchanged by the gate).
#[test]
fn kings_rock_needs_the_move_flag() {
    let d = dex();
    let c = chart();
    assert!(!d.move_("EMBER").unwrap().kings_rock, "EMBER carries no flinch flag");
    assert!(d.move_("TACKLE").unwrap().kings_rock, "TACKLE does");
    let flinches = |mv: &str| -> usize {
        let mut n = 0usize;
        for seed in 0..300u32 {
            let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE", "EMBER"])];
            let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.enemy_status = StatusCondition::Sleep(3);
            b.player.speed=200;
            b.player.held_item = Some("KINGS_ROCK".into());
            let steps = b.plan_turn(&d, &c, mv);
            if b.enemy_flinched {
                n += 1;
            }
        }
        n
    };
    assert!(flinches("TACKLE") > 0, "the flagged move flinches sometimes");
    assert_eq!(flinches("EMBER"), 0, "an unflagged move never does");
}

/// M1077: SEA_INCENSE is the type-boost family's own param-5 member
/// (`HOLD_EFFECT_WATER_POWER` → ×1.05, `src/data/items.json`:3525-3575 +
/// `sHoldEffectToType`, pokemon.c:1461-1480), and METAL_POWDER doubles an
/// (untransformed) DITTO's Defense on physical strikes (`pokemon.c:2476`).
#[test]
fn sea_incense_and_metal_powder_hold_items() {
    let d = dex();
    let c = chart();
    // The table itself: the param-5 water item, and nothing off-type.
    let mon = |item: &str, species: &str| {
        let mut m = Mon::new(&d, species, 30, &["TACKLE"]);
        m.held_item = Some(item.to_string());
        m
    };
    assert_eq!(held_type_boost(&mon("MYSTIC_WATER", "SNORLAX"), "TYPE_WATER"), 110);
    assert_eq!(held_type_boost(&mon("SEA_INCENSE", "SNORLAX"), "TYPE_WATER"), 105);
    assert_eq!(held_type_boost(&mon("SEA_INCENSE", "SNORLAX"), "TYPE_FIRE"), 100);
    // Damage: a water strike gets the ×1.05, and it is the smaller of the
    // two water items.
    let shot = |item: Option<&str>| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["WATER_GUN"])];
        let mut b = Battle::new(&d, party, "CHARMELEON", 30, 17);
        b.player.held_item = item.map(|s| s.to_string());
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "WATER_GUN");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "WATER_GUN" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let plain = shot(None);
    let incense = shot(Some("SEA_INCENSE"));
    let mystic = shot(Some("MYSTIC_WATER"));
    let want = plain as i32 * 105 / 100;
    assert!(
        (incense as i32 - want).abs() <= 1,
        "SEA_INCENSE ×1.05 ({plain} -> {incense}, want ~{want})"
    );
    assert!(mystic > incense, "MYSTIC_WATER ×1.1 stays bigger ({incense} -> {mystic})");
    // METAL_POWDER: a physical hit halves against DITTO, a special one does
    // not, and a non-DITTO keeper gets nothing.
    let ditto = |item: Option<&str>, mv: &str| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 40, &[mv])];
        let mut b = Battle::new(&d, party, "DITTO", 30, 23);
        b.enemy.held_item = item.map(|s| s.to_string());
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, mv);
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == mv => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let plain_phys = ditto(None, "TACKLE");
    let powder_phys = ditto(Some("METAL_POWDER"), "TACKLE");
    assert!(
        powder_phys < plain_phys,
        "METAL_POWDER's Defense ×2 cuts the physical hit ({plain_phys} -> {powder_phys})"
    );
    let half = plain_phys as i32 / 2;
    assert!(
        (powder_phys as i32 - half).abs() <= 2,
        "about half ({plain_phys} -> {powder_phys}, want ~{half})"
    );
    assert_eq!(
        ditto(Some("METAL_POWDER"), "WATER_GUN"),
        ditto(None, "WATER_GUN"),
        "the special side is untouched"
    );
    let rattata = |item: Option<&str>| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 40, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 30, 23);
        b.enemy.held_item = item.map(|s| s.to_string());
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "TACKLE");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "TACKLE" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    assert_eq!(
        rattata(Some("METAL_POWDER")),
        rattata(None),
        "only DITTO is doubled (pokemon.c:2476's species gate)"
    );
}

/// Hold-item berries: PECHA_BERRY cures poison, ORAN_BERRY heals 10 HP
/// at <= 1/4 max HP — both consumed at turn end.
#[test]
fn held_berries_auto_consume() {
    let d = dex();
    let c = chart();
    // Poisoned with a PECHA_BERRY: cured in one turn.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::None;
    b.player_status = StatusCondition::Poison;
    b.party[0].status = Some(StatusCondition::Poison);
    b.player.held_item = Some("PECHA_BERRY".into());
    b.player.ability = Some("THICK_FAT".into()); // IMMUNITY would cure before the berry.
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("PECHA_BERRY"))), "ate pecha");
    assert_eq!(b.player_status, StatusCondition::None, "poison cured");
    // HP crisis with ORAN_BERRY: +10 at turn end.
    let mut b2 = Battle::new(&d, vec![Mon::new(&d, "RATTATA", 10, &["TACKLE"])], "PIDGEY", 5, 6);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3);
    b2.player.hp = 10;
    b2.player.max_hp = 40;
    b2.player.held_item = Some("ORAN_BERRY".into());
    let before = b2.player.hp;
    let steps2 = b2.plan_turn(&d, &c, "TACKLE");
    if steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("ORAN_BERRY"))) {
        assert_eq!(b2.player.hp, before + 10, "+10 heal");
        assert!(b2.player.held_item.is_none(), "consumed");
    }
    // Gen3 threshold: ≤1/2 HP triggers (a 1/4 rule would not).
    let mut b3 = Battle::new(&d, vec![Mon::new(&d, "RATTATA", 10, &["TACKLE"])], "PIDGEY", 5, 6);
    b3.enemy.hp = 500;
    b3.enemy.max_hp = 500;
    b3.enemy_status = StatusCondition::Sleep(3);
    b3.player.hp = b3.player.max_hp * 45 / 100;
    b3.player.held_item = Some("ORAN_BERRY".into());
    let steps3 = b3.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps3.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("ORAN_BERRY"))),
        "45% hp eats the berry (<=1/2 rule)"
    );
    assert!(b3.player.held_item.is_none(), "consumed at half");
}

/// M1077: BERRY_JUICE is the same `HOLD_EFFECT_RESTORE_HP` branch with its
/// own param — 20 flat HP (`src/data/items.json`) — at ≤ 1/2 HP.
#[test]
fn berry_juice_heals_twenty_at_half_hp() {
    let d = dex();
    let c = chart();
    let run = |max_hp: u16, hp: u16| -> (u16, Option<String>, bool) {
        let party = vec![Mon::new(&d, "RATTATA", 10, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 5, 6);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.max_hp = max_hp;
        b.player.hp = hp;
        b.player.held_item = Some("BERRY_JUICE".into());
        let steps = b.plan_turn(&d, &c, "TACKLE");
        let named = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("BERRY_JUICE")));
        (b.player.hp, b.player.held_item.clone(), named)
    };
    // Positive: 50% HP (the crisis line) heals its 20 and consumes.
    let (hp, item, named) = run(100, 50);
    assert_eq!(hp, 70, "+20 from the crisis line");
    assert_eq!(item, None, "the juice was drunk");
    assert!(named, "the line names the item");
    // The cap: only the missing HP comes back (15 missing, 20 would heal).
    let (full, item2, _) = run(30, 15);
    assert_eq!(full, 30, "the heal caps at max HP");
    assert_eq!(item2, None, "still consumed");
    // Negative: above half HP nothing happens.
    let (hp3, item3, named3) = run(100, 60);
    assert_eq!(hp3, 60, "no heal above the line");
    assert_eq!(item3.as_deref(), Some("BERRY_JUICE"), "still held");
    assert!(!named3, "no line");
}
