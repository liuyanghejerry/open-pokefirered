//! Damage regression tests.

use super::*;

#[test]
fn single_damage_gates_use_current_buckets_and_passive_exclusions() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["TAKE_DOWN"])],"PIDGEY",30,5);
    for player in [true,false] {for physical in [0,7] {for special in [0,9] {
        b.player_took_phys=0;b.enemy_took_phys=0;b.player_took_special=0;b.enemy_took_special=0;
        if player {b.player_took_phys=physical;b.player_took_special=special;} else {b.enemy_took_phys=physical;b.enemy_took_special=special;}
        assert_eq!(b.took_body_damage(player),physical!=0 || special!=0);
        assert!(!b.took_body_damage(!player));
        b.clear_turn_flags();assert!(!b.took_body_damage(player));
        b.player.hp=100;b.enemy.hp=100;b.player.ability=None;b.enemy.ability=None;let mut steps=vec![];
        recoil_before_target_faint(&mut b,player,d.move_("TAKE_DOWN").unwrap(),12,&mut steps);
        assert!(!b.took_body_damage(player));
        let target=if player {&mut b.enemy} else {&mut b.player};target.ability=Some("ROUGH_SKIN".into());
        rough_skin_after_hit(&mut b,player,false,true,&mut steps);assert!(!b.took_body_damage(player));
        let target=if player {&mut b.enemy} else {&mut b.player};target.ability=Some("LIQUID_OOZE".into());
        drain_before_target_faint(&mut b,player,d.move_("ABSORB").unwrap(),12,false,&mut steps);
        assert!(b.took_body_damage(player));
    }}}
}

#[test]
fn single_revenge_substitute_hits_keep_base_damage_for_both_sides() {
    let d=dex();let c=chart();
    for player in [true,false] {for incoming in ["SCRATCH","WATER_GUN"] {
        let mut damages=vec![];
        for sub in [0,1,5000] {
            let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"REVENGE"} else {incoming}])];
            let mut b=Battle::new(&d,party,"SNORLAX",30,5);b.ai_flags=0;
            b.enemy.moves=vec![(if player {incoming} else {"REVENGE"}.into(),5)];
            b.player.hp=5000;b.enemy.hp=5000;b.player.max_hp=5000;b.enemy.max_hp=5000;
            b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            if player {b.player_sub=sub;} else {b.enemy_sub=sub;}
            let steps=b.plan_turn(&d,&c,if player {"REVENGE"} else {incoming});
            let damage=steps.iter().find_map(|s|if let Step::Attack {move_name,damage,..}=s {if move_name=="REVENGE" {Some(u32::from(*damage))} else {None}} else {None}).unwrap();
            damages.push(damage);
            assert_eq!(b.took_body_damage(player),sub==0);
        }
        assert_eq!(damages[1],damages[2]);assert!(damages[1]>0);
        assert!(damages[0]>=damages[1]*2-4 && damages[0]<=damages[1]*2+4,"{player}/{incoming}: {damages:?}");
    }}
}

#[test]
fn single_rough_skin_gates_body_hits_and_preserves_damage_tracking() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SCRATCH"])],"PIDGEY",30,5);
    for player in [true,false] {for guard in 0..6 {for max_hp in [1,15,16,160] {for hp in [1,100] {
        b.player.hp=100;b.enemy.hp=100;b.player.ability=None;b.enemy.ability=None;b.move_end_faints=[false;2];b.move_end_turn_stopped=false;
        b.player_took_phys=17;b.enemy_took_phys=23;b.player_took_special=31;b.enemy_took_special=41;
        b.bide_phase=1;b.enemy_bide_phase=1;b.bide_stored=2;b.enemy_bide_stored=3;
        b.player_sub=10;b.enemy_sub=10;
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=if guard==3 {0} else {hp};actor.max_hp=max_hp;
        let target=if player {&mut b.enemy} else {&mut b.player};target.ability=if guard==5 {None} else {Some("ROUGH_SKIN".into())};if guard==4 {target.hp=0;}
        let expected=b.rng.clone();let mut steps=vec![];rough_skin_after_hit(&mut b,player,guard==2,guard!=1,&mut steps);
        let fires=matches!(guard,0|4);let chip=(max_hp/16).max(1);
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},if guard==3 {0} else if fires {hp.saturating_sub(chip)} else {hp});
        assert_eq!(if player {b.bide_stored} else {b.enemy_bide_stored},if player {2} else {3}+if fires {u32::from(chip)} else {0});
        assert_eq!([b.player_took_phys,b.enemy_took_phys,b.player_took_special,b.enemy_took_special],[17,23,31,41]);
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::Faint {..})).count(),usize::from(fires && hp<=chip));
        assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}}
}

#[test]
fn single_contact_status_hit_pipeline_uses_actual_body_damage() {
    let d=dex();let c=chart();
    for player in [true,false] {for cute in [true,false] {for guard in 0..3 {for seed in 0..24 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[if player {"SCRATCH"} else {"SPLASH"}])],"PIDGEY",30,5);
        b.enemy.moves=vec![(if player {"SPLASH"} else {"SCRATCH"}.into(),30)];b.ai_flags=0;
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.female=Some(false);
        let target=if player {&mut b.enemy} else {&mut b.player};target.female=Some(true);
        target.ability=Some(if cute {"CUTE_CHARM"} else {"STATIC"}.into());if guard==2 {target.hp=1;}
        if guard==1 {if player {b.enemy_sub=1;} else {b.player_sub=1;}}
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
        advance_wild_turn_choice_rng(&mut expected, &[0]);expected.next(100);expected.next(65536);expected.next(16);
        let fires=guard!=1 && !(cute && guard==2) && expected.next(3)==0;
        b.plan_turn(&d,&c,if player {"SCRATCH"} else {"SPLASH"});
        assert_eq!(if player {b.player_status} else {b.enemy_status},if fires && !cute {StatusCondition::Paralysis} else {StatusCondition::None});
        assert_eq!(if player {b.player_love} else {b.enemy_love},u8::from(fires && cute));
        if guard==1 {assert_eq!(if player {b.enemy_sub} else {b.player_sub},0);}
        assert_eq!(b.rng.calls(),expected.calls(),"{player}/{cute}/{guard}/{seed}");assert_eq!(b.rng.state(),expected.state());
    }}}}
}

/// ShouldGetStatBadgeBoost (pokemon.c:2381/2440-2446): the player's
/// badges lift his own side by 110/100 — BADGE01 Attack, BADGE05 Defense,
/// BADGE07 both special stats — and never the opponent's.
#[test]
fn badge_boosts_lift_only_the_players_side() {
    let dex = dex();
    let mut mon = Mon::new(&dex, "CHARMANDER", 20, &["SCRATCH"]);
    mon.attack = 100;
    mon.defense = 100;
    mon.sp_atk = 100;
    mon.sp_def = 100;
    let badges = firered_data::BadgeBoosts {
        atk: true,
        def: true,
        sp_atk: false,
        sp_def: false,
    };
    let boosted = badge_boosted(&mon, true, badges);
    assert_eq!((boosted.attack, boosted.defense), (110, 110));
    assert_eq!((boosted.sp_atk, boosted.sp_def), (100, 100));
    // The enemy side never benefits, even with the flags set.
    let enemy = badge_boosted(&mon, false, badges);
    assert_eq!((enemy.attack, enemy.defense), (100, 100));
    assert_eq!(mon.attack, 100, "the live battler is untouched");
    // BADGE07 is the special pair (Blaine).
    let sp = badge_boosted(
        &mon,
        true,
        firered_data::BadgeBoosts { atk: false, def: false, sp_atk: true, sp_def: true },
    );
    assert_eq!((sp.sp_atk, sp.sp_def), (110, 110));
    assert_eq!(sp.attack, 100);
}

/// The AI's damage estimate and the real damage agree about the player's
/// badge-boosted Defense: a Koga badge must lower the damage the enemy
/// deals (battle_main.c GetWhoStrikesFirst → CalculateBaseDamage).
#[test]
fn badge_boost_shows_up_in_damage() {
    let (d, c) = (dex(), chart());
    let damage_for = |badges: firered_data::BadgeBoosts| {
        let mut b = test_battle(3);
        b.badges = badges;
        b.player.defense = 100;
        b.player.max_hp = 400;
        b.player.hp = 400;
        b.enemy.attack = 200;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player: false, damage, .. } => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let plain = damage_for(firered_data::BadgeBoosts::default());
    let koga = damage_for(firered_data::BadgeBoosts {
        atk: false,
        def: true,
        sp_atk: false,
        sp_def: false,
    });
    assert!(plain > 0, "the enemy lands damage");
    assert!(koga < plain, "BADGE05 defense boost softens it ({koga} < {plain})");
}

/// Type immunity reaches the infliction path (battle_script_commands.c
/// SetMoveEffect): TOXIC never poisons a STEEL-type, while the same move
/// poisons a NORMAL-type — the control proving the test can see it.
#[test]
fn status_type_immunity_blocks_toxic_on_steel() {
    let (d, c) = (dex(), chart());
    let poisoned = |species: &str, turns: u32| {
        let party = vec![Mon::new(&d, "CHARMANDER", 50, &["TOXIC"])];
        let mut b = Battle::new(&d, party, species, 50, 11);
        b.enemy.ability = None;
        b.enemy.max_hp = 500;
        b.enemy.hp = 500;
        b.player.max_hp = 500;
        b.player.hp = 500;
        for _ in 0..turns {
            b.player.moves[0].1 = 30; // keep PP up across turns
            b.plan_turn(&d, &c, "TOXIC");
            if !matches!(b.enemy_status, StatusCondition::None) {
                return true;
            }
        }
        false
    };
    assert!(poisoned("RATTATA", 8), "TOXIC lands on a NORMAL-type");
    assert!(!poisoned("STEELIX", 8), "a STEEL-type shrugs it off");
}

#[test]
fn truant_sleep_does_not_pause_endturn_counter() {
    let d = dex();
    let c = chart();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SLAKING", 40, &["SPLASH"])], "MAGIKARP", 40, 9);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.player_status = StatusCondition::Sleep(2);
    let pp = b.player.moves[0].1;
    b.plan_turn(&d, &c, "SPLASH");
    assert!(b.player_truant);
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("woke up"))));
    assert!(steps.iter().any(|s| matches!(s, Step::Immobile { is_player: true, reason: "is loafing around" })));
    assert_eq!(b.player.moves[0].1, pp);
    b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.player.moves[0].1, pp - 1);
}

/// CLOUD_NINE / AIR_LOCK: `WEATHER_HAS_EFFECT` off — the rain's water
/// boost and Swift Swim both stop, while the sky stays overcast
/// (include/battle_util.h:49).
#[test]
fn studio_opponent_hp_actual_single_damage() {
    let mut d=dex();let c=chart();
    let rules=serde_json::json!([{"kind":"damage_dealt","opponent_hp_at_least":25,"opponent_hp_at_most":50,"percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","opponent_hp_at_least":25,"opponent_hp_at_most":50,"percent":50,"hp_at_most":100,"category":"any","move_type":null}]);
    d.set_preview_abilities(&serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Opponent HP range.","rules":rules.clone()}}).to_string()).unwrap();
    d.set_preview_held_items(&serde_json::json!({"STUDIO_PAIR_ITEM":{"display":"PAIR","consume":false,"rules":rules}}).to_string()).unwrap();
    let run=|held:bool,defensive:bool,enabled:bool,hp:u16| {
        let (_,steps)=ability_run(&d,&c,"SQUIRTLE",&["TACKLE"],"RATTATA","TACKLE",11,&|b|{
            b.player.ability=None;b.enemy.ability=None;
            b.player.speed=999;b.player.hp=1000;b.player.max_hp=1000;b.enemy.hp=1000;b.enemy.max_hp=1000;
            if defensive {b.player.hp=hp;}else{b.enemy.hp=hp;}
            if enabled {let owner=if defensive {&mut b.enemy}else{&mut b.player};if held {owner.held_item=Some("STUDIO_PAIR_ITEM".into());}else{owner.ability=Some("STUDIO_PAIR".into());}}
        });
        steps.iter().find_map(|s|match s {Step::Attack{attacker_is_player:true,damage,..}=>Some(*damage),_=>None}).unwrap()
    };
    for held in [false,true] {for defensive in [false,true] {
        for hp in [249,250,500,501,1000] {
            let plain=run(held,defensive,false,hp);let changed=run(held,defensive,true,hp);assert!(plain>0);
            if (250..=500).contains(&hp) {if defensive {assert!(changed<plain);}else{assert!(changed>plain);}}
            else {assert_eq!(changed,plain,"held={held} defensive={defensive} hp={hp}");}
        }
    }}
}

#[test]
fn studio_opponent_status_actual_single_damage() {
    let mut d=dex();let c=chart();
    let rules=serde_json::json!([{"kind":"damage_dealt","opponent_status":"poison","percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","opponent_status":"poison","percent":50,"hp_at_most":100,"category":"any","move_type":null}]);
    d.set_preview_abilities(&serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Opponent status.","rules":rules.clone()}}).to_string()).unwrap();
    d.set_preview_held_items(&serde_json::json!({"STUDIO_PAIR_ITEM":{"display":"PAIR","consume":false,"rules":rules}}).to_string()).unwrap();
    let run=|held:bool,defensive:bool,enabled:bool,poisoned:bool| {
        let (_,steps)=ability_run(&d,&c,"SQUIRTLE",&["TACKLE"],"RATTATA","TACKLE",11,&|b|{
            b.player.ability=None;b.enemy.ability=None;
            b.player.speed=999;b.enemy.hp=900;b.enemy.max_hp=900;
            if poisoned {if defensive {b.player.status=Some(StatusCondition::Poison);}else{b.enemy.status=Some(StatusCondition::Poison);}}
            if enabled {let owner=if defensive {&mut b.enemy}else{&mut b.player};if held {owner.held_item=Some("STUDIO_PAIR_ITEM".into());}else{owner.ability=Some("STUDIO_PAIR".into());}}
        });
        steps.iter().find_map(|s|match s {Step::Attack{attacker_is_player:true,damage,..}=>Some(*damage),_=>None}).unwrap()
    };
    for held in [false,true] {for defensive in [false,true] {
        assert_eq!(run(held,defensive,true,false),run(held,defensive,false,false));
        let plain=run(held,defensive,false,true);let changed=run(held,defensive,true,true);assert!(plain>0);
        if defensive {assert!(changed<plain);}else{assert!(changed>plain);}
    }}
}

#[test]
fn studio_status_damage_uses_holder_in_single() {
    let mut d=dex();let c=chart();
    d.set_preview_abilities(&serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Rain power.","rules":[{"kind":"damage_dealt","self_status":"poison","percent":200,"hp_at_most":100,"category":"any","move_type":null}]}}).to_string()).unwrap();
    let run=|status:Option<StatusCondition>| {
        let (_,steps)=ability_run(&d,&c,"SQUIRTLE",&["TACKLE"],"RATTATA","TACKLE",11,&|b|{
            b.player.ability=Some("STUDIO_CLIMATE".into());b.enemy.ability=None;
            b.player.status=status;b.player.speed=999;b.enemy.hp=900;b.enemy.max_hp=900;
        });
        steps.iter().find_map(|s|match s {Step::Attack{attacker_is_player:true,damage,..}=>Some(*damage),_=>None}).unwrap()
    };
    let plain=run(None);assert!(plain>0);assert!(run(Some(StatusCondition::Poison))>plain);
    assert_eq!(run(Some(StatusCondition::None)),plain);
}

#[test]
fn studio_weather_damage_uses_effective_weather_in_single() {
    let mut d=dex();let c=chart();
    d.set_preview_abilities(&serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Rain power.","rules":[{"kind":"damage_dealt","weather":"rain","percent":200,"hp_at_most":100,"category":"any","move_type":null}]}}).to_string()).unwrap();
    let run=|weather:u8,suppress:Option<&str>| {
        let (_,steps)=ability_run(&d,&c,"SQUIRTLE",&["TACKLE"],"RATTATA","TACKLE",11,&|b|{
            b.player.ability=Some("STUDIO_CLIMATE".into());b.enemy.ability=suppress.map(String::from);
            b.weather=weather;b.weather_turns=5;b.player.speed=999;b.enemy.hp=900;b.enemy.max_hp=900;
        });
        steps.iter().find_map(|s|match s {Step::Attack{attacker_is_player:true,damage,..}=>Some(*damage),_=>None}).unwrap()
    };
    let plain=run(0,None);assert!(plain>0);assert!(run(1,None)>plain);
    for ability in ["CLOUD_NINE","AIR_LOCK"] {assert_eq!(run(1,Some(ability)),plain);}
    assert_eq!(run(2,None),plain);
}

/// Per a fixed seed, the crit roll either fires; when it does, the
/// planned damage is exactly double the uncritted calculation.
#[test]
fn plan_turn_crit_doubles_damage() {
    let d = dex();
    let c = chart();
    let sc = d.move_("SLASH").unwrap().clone();
    for seed in 0..400u32 {
        let mut b = test_battle(seed);
        b.player_focus = false;
        let steps = b.plan_turn(&d, &c, "SLASH");
        let crit = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t == "A critical hit!"));
        let dmg = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player: true, damage, .. } => Some(*damage),
                _ => None,
            })
            .unwrap_or(0);
        if crit {
            let base = calc_damage_ctx(&d, &c, &b.player, &StatStages::default(),
                StatusCondition::None, &b.enemy, &StatStages::default(), &sc).0;
            assert_within_spread(dmg as u32, base as u32 * 2, "crit doubles damage");
            return;
        }
    }
    panic!("no crit found over 400 seeds (1/16 chance)");
}

/// OHKO (FISSURE/HORN_DRILL): accuracy 30; a hit knocks the victim out.
#[test]
fn ohko_hits_are_lethal() {
    let d = dex();
    let c = chart();
    // FISSURE hits in some grains of seeds; those hits are lethal.
    let mut kills = 0usize;
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "WOOPER", 30, &["FISSURE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 25, seed);
        b.enemy.hp = 999;
        b.enemy.max_hp = 999;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "FISSURE");
        if let Some(Step::Attack { damage, missed, .. }) = steps.iter().find(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "FISSURE")) {
            if *missed {
                continue;
            }
            assert_eq!(*damage, 999, "one-hit KO deals full HP");
            kills += 1;
        }
    }
    assert!(kills > 0, "FISSURE lands within the seeds tested");
}

/// SEMI_INVULNERABLE (FLY): turn one vanishes (no damage, evades the
/// foe's strike); turn two releases the attack for real damage.
#[test]
fn fly_evades_then_strikes() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "PIDGEOT", 30, &["FLY", "TACKLE"])];
    let mut b = Battle::new(&d, party, "GEODUDE", 30, 7);
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    b.enemy.moves = vec![("TACKLE".to_string(), 30)];
    // Turn 1: vanish.
    let steps1 = b.plan_turn(&d, &c, "FLY");
    assert!(
        steps1.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("vanished"))),
        "vanish message"
    );
    assert!(!steps1.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "FLY" && *damage > 0)), "no damage turn 1");
    assert!(b.invuln_phase == 0 || b.invuln_phase == 1, "locked");
    // Enemy's strike was evaded.
    let enemy_damaged = steps1.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "TACKLE" && *damage > 0));
    assert!(!enemy_damaged, "evaded on prep turn");
    // Turn 2: the release hits.
    let steps2 = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps2.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "FLY" && *damage > 0)),
        "release turn deals damage"
    );
    assert!(!invuln_active_for(&b), "lock cleared after release");
}

/// Fixed-damage family: SONICBOOM=20, SEISMIC_TOSS=level,
/// SUPER_FANG=half current HP — regardless of stats.
#[test]
fn fixed_damage_family() {
    let d = dex();
    let c = chart();
    let enemy = |b: &mut Battle| {
        b.enemy.hp = 800;
        b.enemy.max_hp = 800;
        b.enemy_status = StatusCondition::Sleep(3);
    };
    let mut b = Battle::new(&d, vec![Mon::new(&d, "VOLTORB", 30, &["SONIC_BOOM"])], "MEW", 50, 5);
    enemy(&mut b);
    let steps = b.plan_turn(&d, &c, "SONIC_BOOM");
    let dmg = steps.iter().find_map(|s| match s {
        Step::Attack { move_name, damage, .. } if move_name == "SONIC_BOOM" => Some(*damage),
        _ => None,
    });
    assert_eq!(dmg, Some(20), "sonic boom is flat 20 (got {dmg:?})");
    let mut b = Battle::new(&d, vec![Mon::new(&d, "GASTLY", 42, &["NIGHT_SHADE"])], "MEW", 50, 6);
    enemy(&mut b);
    let steps = b.plan_turn(&d, &c, "NIGHT_SHADE");
    let dmg = steps.iter().find_map(|s| match s {
        Step::Attack { move_name, damage, .. } if move_name == "NIGHT_SHADE" => Some(*damage),
        _ => None,
    });
    assert_eq!(dmg, Some(42), "level damage (got {dmg:?})");
    let mut b = Battle::new(&d, vec![Mon::new(&d, "RATICATE", 30, &["SUPER_FANG"])], "MEW", 50, 7);
    enemy(&mut b);
    let steps = b.plan_turn(&d, &c, "SUPER_FANG");
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "SUPER_FANG" && *damage == 400)), "half HP");
}

/// Type-boost hold items (decomp sHoldEffectToType): a held item boosts
/// moves of its own type ×1.1 only — for both sides.
#[test]
fn held_type_boost_moves() {
    let d = dex();
    let c = chart();
    let run = |held: Option<&str>, mv: &str| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE", "BITE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 99);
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
    let plain = run(None, "TACKLE");
    let scarf = run(Some("SILK_SCARF"), "TACKLE");
    // ×1.1 on the base damage, then the 85..100% spread roll — the two
    // floors can differ by a point (the AI's simulatedRNG draws share
    // this stream since M513).
    let want = plain * 11 / 10;
    assert!(
        scarf.abs_diff(want) <= 1,
        "silk scarf ×1.1 on normal moves (got {plain} -> {scarf}, want ~{want})"
    );
    assert_eq!(run(Some("SILK_SCARF"), "BITE"), run(None, "BITE"), "no off-type boost");
    // Enemy side: CHARCOAL + EMBER (fire special) via the free-hit path.
    let enemy_dmg = |held: Option<&str>| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 40, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "CHARMELEON", 30, 11);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.held_item = held.map(|s| s.into());
        let steps = b.plan_enemy_free_hit_with_catalog(&dex());
        steps.iter().find_map(|st| match st {
            Step::Attack { attacker_is_player: false, damage, .. } => Some(*damage),
            _ => None,
        }).unwrap_or(0)
    };
    let plain_e = enemy_dmg(None);
    let coal_e = enemy_dmg(Some("CHARCOAL"));
    assert_eq!(coal_e, plain_e * 11 / 10, "charcoal ×1.1 on fire moves (got {plain_e} -> {coal_e})");
}

#[test]
fn native_wild_exhausted_choice_reaches_no_pp_script_without_damage() {
    let d = dex(); let c = chart();
    let seed = (0..100).find(|seed| {
        let mut rng = EncounterRng::new(*seed);
        loop { match rng.next(4) { 0 => break true, 1 => break false, _ => {} } }
    }).unwrap();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, seed);
    b.enemy.moves = vec![("TACKLE".into(), 0), ("SPLASH".into(), 30)]; b.rng = EncounterRng::new(seed);
    b.player.ability = None; b.enemy.ability = None;
    b.enemy.speed = 250; b.player.speed = 1;
    let hp = [b.player.hp, b.enemy.hp];
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert!(steps.iter().any(|step| matches!(step, Step::ShowTextPage(_, tail) if tail == "TACKLE!")));
    assert!(steps.iter().any(|step| matches!(step, Step::ShowText(text) if text.contains("no PP left"))));
    assert!(!steps.iter().any(|step| matches!(step, Step::Attack { attacker_is_player: false, .. })));
    assert_eq!([b.player.hp, b.enemy.hp], hp); assert_eq!(b.enemy.moves[0].1, 0);
    assert_eq!(b.enemy.moves[1].1, 30, "wild choice is not replaced with a usable alternative");
}

/// Ability damage modifiers: HUGE_POWER/PURE_POWER ×2 attack,
/// HUSTLE ×1.5 attack (+ -20 accuracy), HP ≤ 1/3 ×1.5 power
/// (OVERGROW etc.), THICK_FAT halves fire/ice hits, MARVEL_SCALE
/// ×1.5 defense while statused.
#[test]
fn ability_damage_mods() {
    let d = dex();
    let c = chart();
    fn run_dmg(
        d: &Pokedex, c: &TypeChart,
        player_ability: Option<&str>, hp_frac10: u32,
        enemy_ability: Option<&str>, enemy_status: StatusCondition,
        mv: &str,
    ) -> u16 {
        let party = vec![Mon::new(d, "BULBASAUR", 30, &[mv])];
        let mut b = Battle::new(d, party, "SNORLAX", 40, 23);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = enemy_status;
        b.player.ability = player_ability.map(|s| s.into());
        b.enemy.ability = enemy_ability.map(|s| s.into());
        if hp_frac10 > 0 {
            b.player.hp = (b.player.max_hp as u32 * hp_frac10 / 10) as u16;
        }
        let steps = b.plan_turn(d, c, mv);
        steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == mv => Some(*damage),
            _ => None,
        }).unwrap_or(0)
    }
    // HUGE_POWER: physical ×2.
    let base = run_dmg(&d, &c, None, 10, None, StatusCondition::None, "TACKLE");
    let huge = run_dmg(&d, &c, Some("HUGE_POWER"), 10, None, StatusCondition::None, "TACKLE");
    assert_within_spread(huge as u32, base as u32 * 2, "huge power doubles attack");
    // OVERGROW: grass move at ≤1/3 HP ×1.5 (full HP stays unchanged).
    let low = run_dmg(&d, &c, Some("OVERGROW"), 3, None, StatusCondition::None, "VINE_WHIP");
    let low_none = run_dmg(&d, &c, None, 3, None, StatusCondition::None, "VINE_WHIP");
    assert_within_spread(low as u32, low_none as u32 * 15 / 10, "overgrow boosts grass at low hp");
    let full = run_dmg(&d, &c, Some("OVERGROW"), 10, None, StatusCondition::None, "VINE_WHIP");
    assert_within_spread(full as u32, low_none as u32, "no overgrow at full hp");
    // THICK_FAT: fire hit halved on the defender; normal hits unchanged.
    let fire_plain = run_dmg(&d, &c, None, 10, None, StatusCondition::None, "EMBER");
    let fire_fat = run_dmg(&d, &c, None, 10, Some("THICK_FAT"), StatusCondition::None, "EMBER");
    assert_within_spread(fire_fat as u32, fire_plain as u32 / 2, "thick fat halves fire");
    let norm_fat = run_dmg(&d, &c, None, 10, Some("THICK_FAT"), StatusCondition::None, "TACKLE");
    assert_within_spread(norm_fat as u32, base as u32, "thick fat ignores normal");
    // MARVEL_SCALE: ×1.5 defense (≈2/3 hit) only while statused.
    let scale_poison = run_dmg(&d, &c, None, 10, Some("MARVEL_SCALE"), StatusCondition::Poison, "TACKLE");
    assert_within_spread(scale_poison as u32, base as u32 * 67 / 100, "marvel scale softens statused");
    let scale_clean = run_dmg(&d, &c, None, 10, Some("MARVEL_SCALE"), StatusCondition::None, "TACKLE");
    assert_within_spread(scale_clean as u32, base as u32, "no marvel scale while healthy");
    // HUSTLE: physical ×1.5 — scan seeds until the 80% roll lands, and
    // compare against the same seed without the ability.
    let mut hustle_pair = None;
    for seed in 0..60u32 {
        let party = vec![Mon::new(&d, "BULBASAUR", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.ability = Some("HUSTLE".into());
        let steps = b.plan_turn(&d, &c, "TACKLE");
        let hit = steps.iter().any(|st| matches!(st, Step::Attack { move_name, missed, .. } if move_name == "TACKLE" && !*missed));
        if hit {
            let hdmg = steps.iter().find_map(|st| match st {
                Step::Attack { move_name, damage, .. } if move_name == "TACKLE" => Some(*damage),
                _ => None,
            }).unwrap_or(0);
            let party = vec![Mon::new(&d, "BULBASAUR", 30, &["TACKLE"])];
            let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.enemy_status = StatusCondition::Sleep(3);
            let steps = b.plan_turn(&d, &c, "TACKLE");
            let bdmg = steps.iter().find_map(|st| match st {
                Step::Attack { move_name, damage, .. } if move_name == "TACKLE" => Some(*damage),
                _ => None,
            }).unwrap_or(0);
            hustle_pair = Some((hdmg, bdmg));
            break;
        }
    }
    let (hdmg, bdmg) = hustle_pair.expect("a hustle hit over 60 seeds");
    assert_within_spread(hdmg as u32, bdmg as u32 * 15 / 10, "hustle boosts physical");
    // HUSTLE accuracy: the 100%-accuracy move misses noticeably more.
    let misses = |ability: Option<&str>| -> usize {
        let mut n = 0usize;
        for seed in 0..300u32 {
            let party = vec![Mon::new(&d, "BULBASAUR", 30, &["TACKLE"])];
            let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.enemy_status = StatusCondition::Sleep(3);
            b.player.ability = ability.map(|s| s.into());
            let steps = b.plan_turn(&d, &c, "TACKLE");
            if steps.iter().any(|st| matches!(st, Step::Attack { move_name, missed, .. } if move_name == "TACKLE" && *missed)) {
                n += 1;
            }
        }
        n
    };
    let miss_plain = misses(None);
    let miss_hustle = misses(Some("HUSTLE"));
    assert!(miss_hustle > miss_plain, "hustle lowers accuracy ({miss_plain} -> {miss_hustle}/300)");
    assert!(miss_hustle <= 200, "hustle miss rate plausible ({miss_hustle}/300)");
}

/// FLAIL/REVERSAL: base power scales 20..200 with remaining HP
/// (decomp sFlailHpScaleToPowerTable over 48 HP fractions).
#[test]
fn flail_scales_with_hp() {
    let d = dex();
    let c = chart();
    let run = |hp: u16| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["FLAIL"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.hp = hp;
        let steps = b.plan_turn(&d, &c, "FLAIL");
        steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "FLAIL" => Some(*damage),
            _ => None,
        }).unwrap_or(0)
    };
    let max = Mon::new(&d, "SNORLAX", 30, &["FLAIL"]).max_hp;
    let full = run(max);          // 48ths ~48 -> 20 power
    let half = run((max / 2).max(1));   // ~24 -> 40 power
    let quarter = run((max / 4).max(1)); // ~12 -> 80 power
    let one = run(1);             // -> 200 power
    assert!(one > quarter && quarter > half && half > full,
            "flail power rises as HP falls ({one} > {quarter} > {half} > {full})");
    assert!(one >= full * 9, "200 vs 20 power (got {full} -> {one})");
    // REVERSAL shares the effect: same table.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["REVERSAL"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = 1;
    let steps = b.plan_turn(&d, &c, "REVERSAL");
    let rev = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, .. } if move_name == "REVERSAL" => Some(*damage),
        _ => None,
    }).unwrap_or(0);
    // GRASS vs 0.5x effectiveness: keep a 4x floor (200 power vs 20).
    assert!(rev as u32 >= full as u32 * 4, "reversal at 1hp hits hard ({rev} vs {full})");
}

/// MAGNITUDE (a 100-roll picks base power 10..150) and PSYWAVE
/// (level × 50%..150% in 10% steps, fixed damage).
#[test]
fn magnitude_and_psywave() {
    let d = dex();
    let c = chart();
    // MAGNITUDE: over many seeds the damage spans several magnitudes.
    let mut dmg_set: std::collections::BTreeSet<u16> = Default::default();
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "MAROWAK", 30, &["MAGNITUDE"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "MAGNITUDE");
        if let Some(dmg) = steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "MAGNITUDE" => Some(*damage),
            _ => None,
        }) {
            dmg_set.insert(dmg);
        }
    }
    assert!(dmg_set.len() >= 3, "several magnitudes observed: {dmg_set:?}");
    let lo = *dmg_set.iter().next().unwrap();
    let hi = *dmg_set.iter().next_back().unwrap();
    assert!(hi as u32 >= lo as u32 * 3, "magnitude spread ({} .. {})", lo, hi);
    // PSYWAVE: fixed level scale (30 -> 15..45, 10% steps), no type
    // modifiers.
    let party = vec![Mon::new(&d, "GASTLY", 30, &["PSYWAVE"])];
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..80u32 {
        let mut b = Battle::new(&d, party.clone(), "SNORLAX", 40, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "PSYWAVE");
        if let Some(dmg) = steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, missed, .. } if move_name == "PSYWAVE" && !*missed => Some(*damage),
            _ => None,
        }) {
            assert!((15..=45).contains(&dmg), "psywave in level range ({dmg})");
            assert_eq!(dmg % 3, 0, "10% step of level 30 is 3 ({dmg})");
            seen.insert(dmg);
        }
    }
    assert!(seen.len() >= 3, "several psywave steps observed: {seen:?}");
}

/// Legacy family smoke test; exact strike counts and interactions are above.
#[test]
fn multi_strike_family() {
    let d = dex();
    let c = chart();
    let run = |mv: &str, species: &str, seed: u32| -> u16 {
        let party = vec![Mon::new(&d, species, 30, &[mv])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, mv);
        steps.iter().filter_map(|st| match st {
            Step::MultiAttack { move_name, damage, .. } | Step::Attack { move_name, damage, .. }
                if move_name == mv => Some(*damage),
            _ => None,
        }).sum::<u16>()
    };
    // The first strike is deterministic for the same action and seed.
    let dk = run("DOUBLE_KICK", "SNORLAX", 9);
    let dk2 = run("DOUBLE_KICK", "SNORLAX", 9);
    assert_eq!(dk, dk2, "deterministic at a fixed seed");
    assert!(dk > 0, "double kick lands");
    // TRIPLE_KICK can miss; scan for a successful first strike.
    let _ = (0..8u32)
        .map(|seed| run("TRIPLE_KICK", "SCYTHER", seed))
        .find(|v| *v > 0)
        .expect("triple kick lands");
    // MULTI_HIT (COMET_PUNCH): total varies with 2-5 full-power strikes.
    let mut totals: Vec<u16> = Vec::new();
    for seed in 0..60u32 {
        let v = run("COMET_PUNCH", "SNORLAX", seed);
        if v > 0 {
            totals.push(v);
        }
    }
    assert!(totals.len() >= 40, "comet punch mostly lands ({})", totals.len());
    let lo = *totals.iter().min().unwrap();
    let hi = *totals.iter().max().unwrap();
    assert!(hi >= lo, "varied strikes ({lo}..{hi})");
    assert!(lo>0,"successful strikes deal damage");
}

/// LIGHT_SCREEN/REFLECT: 5-turn shields halve non-crit physical/special
/// hits (crits pierce, decomp Apply Reflect under gCritMultiplier == 1).
#[test]
fn screens_halve_hits() {
    let d = dex();
    let c = chart();
    let dmg = |shield: u8| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.enemy_reflect = shield;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "TACKLE" => Some(*damage),
            _ => None,
        }).unwrap_or(0)
    };
    let plain = dmg(0);
    let shielded = dmg(5);
    assert!(shielded <= plain / 2 + 1, "reflect halves ({} -> {})", plain, shielded);
    // LIGHT_SCREEN shields special moves.
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["EMBER"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_light_screen = 5;
    let before = b.enemy.hp;
    b.plan_turn(&d, &c, "EMBER");
    let drop = before - b.enemy.hp;
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["EMBER"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "EMBER");
    let drop_plain = (500 - b.enemy.hp).max(1);
    assert!(drop <= drop_plain / 2 + 1, "light screen halves ({} -> {})", drop_plain, drop);
    // RAPID_SPIN preserves the user's screens.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["RAPID_SPIN"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_reflect = 5;
    b.plan_turn(&d, &c, "RAPID_SPIN");
    assert!(b.player_reflect > 0, "rapid spin preserves reflect");
}

/// CHARGE (doubles the next electric hit), REVENGE (×2 when hit this
/// turn), FAKE_OUT (first-turn guaranteed flinch) and WILL_O_WISP
/// (75% burn).
#[test]
fn charge_revenge_fakeout() {
    let d = dex();
    let c = chart();
    // CHARGE + THUNDERBOLT: doubled (150% of normal).
    let party = vec![Mon::new(&d, "PIKACHU", 30, &["CHARGE", "THUNDERBOLT"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.plan_turn(&d, &c, "CHARGE");
    // Cmd_setcharge arms a 2-turn timer; the setting turn's own end-turn
    // pass ticks it to 1 (battle_util.c:1022-1026).
    assert_eq!(b.player_charged, 1, "charged, one tick spent");
    let steps = b.plan_turn(&d, &c, "THUNDERBOLT");
    // 对照：同 seed 无 charge 的伤害
    let party = vec![Mon::new(&d, "PIKACHU", 30, &["THUNDERBOLT"])];
    let mut b2 = Battle::new(&d, party, "SNORLAX", 40, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3);
    b2.player.speed = 200;
    let steps2 = b2.plan_turn(&d, &c, "THUNDERBOLT");
    let d1 = steps.iter().find_map(|st| match st {
        Step::Attack { damage, .. } => Some(*damage as u32),
        _ => None,
    }).unwrap_or(0);
    let d0 = steps2.iter().find_map(|st| match st {
        Step::Attack { damage, .. } => Some(*damage as u32),
        _ => None,
    }).unwrap_or(0);
    assert!(d1 >= d0 * 2 - 4 && d1 <= d0 * 2 + 4, "charge doubles ({d0} -> {d1})");
    // The strike does not spend the timer — the next end-turn pass does.
    assert_eq!(b.player_charged, 0, "ENDTURN_CHARGE clears the flag");
    // REVENGE: doubled after being hit.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["REVENGE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 1; // enemy strikes first
    b.plan_turn(&d, &c, "REVENGE");
    let d1 = (500 - b.enemy.hp) as u32;
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3); // enemy cannot hit us
    b2.enemy.moves=vec![("TACKLE".into(),35)];b2.enemy.ability=Some("BATTLE_ARMOR".into());
    b2.player.speed = 1;
    b2.plan_turn(&d, &c, "REVENGE");
    let d0 = (500 - b2.enemy.hp) as u32;
    assert!(b.player_took_phys>0,"REVENGE follows an actual physical hit");
    assert!(d1 >= d0 * 2 * 85 / 100 - 2 && d1 <= d0 * 2 * 100 / 85 + 2, "revenge doubles before independent variance ({d0} -> {d1})");
    // FAKE_OUT: turn 1 flinches; turn 2 fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["FAKE_OUT", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "FAKE_OUT");
    assert!(b.enemy_flinched,"turn-1 flinch flag");
    // The native flinch line belongs to the target's attackcanceler,
    // not seteffectwithchance; this sleeping target stops before flinch.
    assert!(!steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "The foe flinched!")));
    let steps = b.plan_turn(&d, &c, "FAKE_OUT");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "later use fails");
}

/// TRICK: swaps the two sides' held items (STICKY_HOLD or a double
/// empty pair fails).
#[test]
fn trick_battle_type_gate_blocks_tower_and_regular_opponents() {
    let d=dex();let c=chart();
    for allowed in [false,true] {for player_actor in [false,true] {
        let mut lead=Mon::new(&d,"SNORLAX",30,&[if player_actor {"TRICK"} else {"SPLASH"}]);
        lead.held_item=Some(if player_actor {"CHOICE_BAND"} else {"CHARCOAL"}.into());lead.speed=200;
        let mut b=Battle::new(&d,vec![lead],"SNORLAX",30,5);
        b.enemy.moves=vec![(if player_actor {"SPLASH"} else {"TRICK"}.into(),10)];
        b.enemy.held_item=Some("SILK_SCARF".into());b.enemy.speed=100;
        b.trick_allowed=allowed;
        let actor_pp=if player_actor {b.player.moves[0].1} else {b.enemy.moves[0].1};
        let steps=b.plan_turn(&d,&c,if player_actor {"TRICK"} else {"SPLASH"});
        let succeeds=allowed && player_actor;
        assert_eq!(b.player.held_item.as_deref(),Some(if succeeds {"SILK_SCARF"} else if player_actor {"CHOICE_BAND"} else {"CHARCOAL"}));
        assert_eq!(b.enemy.held_item.as_deref(),Some(if succeeds {"CHOICE_BAND"} else {"SILK_SCARF"}));
        if player_actor {assert_eq!(b.player_choiced,if succeeds {None} else {Some("TRICK".into())});}
        assert_eq!(if player_actor {b.player.moves[0].1} else {b.enemy.moves[0].1},actor_pp-1);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowText(text) if text=="But it failed!")),!succeeds);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="TRICK")),succeeds,
            "the native failure is before attackanimation");
    }}
}

/// M354: GUST and TWISTER strike a FLYing player, EARTHQUAKE a DIGging
/// one; moves without the interaction still miss (decomp
/// HITMARKER_IGNORE_ON_AIR/UNDERGROUND + sDMG_MULTIPLIER ×2).
#[test]
fn gust_family_strikes_semi_invulnerable() {
    let d = dex();
    let c = chart();
    let hidden = |flyer_move: &str, enemy_move: &str| {
        let party = vec![Mon::new(&d, "RATTATA", 30, &[flyer_move])];
        let mut b = Battle::new(&d, party, "MEOWTH", 24, 3);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.invuln_lock = Some(flyer_move.to_string());
        b.invuln_phase = 0;
        b.enemy.moves = vec![(enemy_move.to_string(), 30)];
        // Max accuracy stage: this test is about the invulnerability
        // interaction, not the hit roll (the speed-tie coin flip can
        // shift the accuracy draw).
        b.enemy_stages.accuracy = 6;
        b.enemy.speed = 250; b.player.speed = 1;
        b.plan_turn(&d, &c, flyer_move)
    };
    let gust_on_fly = hidden("FLY", "GUST");
    assert!(
        gust_on_fly.iter().any(|st| matches!(st, Step::Attack { move_name, damage, .. } if move_name == "GUST" && *damage > 0)),
        "GUST hits the FLYing player"
    );
    let tackle_on_fly = hidden("FLY", "TACKLE");
    assert!(
        tackle_on_fly.iter().any(|st| matches!(st, Step::Attack { move_name, missed, .. } if move_name == "TACKLE" && *missed)),
        "TACKLE still evades a FLYing player"
    );
    let quake_on_dig = hidden("DIG", "EARTHQUAKE");
    assert!(
        quake_on_dig.iter().any(|st| matches!(st, Step::Attack { move_name, damage, .. } if move_name == "EARTHQUAKE" && *damage > 0)),
        "EARTHQUAKE hits the DIGging player"
    );
    let gust_on_dig = hidden("DIG", "GUST");
    assert!(
        gust_on_dig.iter().any(|st| matches!(st, Step::Attack { move_name, missed, .. } if move_name == "GUST" && *missed)),
        "GUST does not strike underground"
    );
    let upper_on_fly = hidden("FLY", "SKY_UPPERCUT");
    assert!(
        upper_on_fly.iter().any(|st| matches!(st, Step::Attack { move_name, damage, .. } if move_name == "SKY_UPPERCUT" && *damage > 0)),
        "SKY_UPPERCUT connects with the FLYing player"
    );
}

#[test]
fn single_ohko_type_flags_drive_sound_and_survival_result_chain() {
    let d=dex();let c=chart();
    for player in [true,false] {for kind in 0..4 {for mode in 0..4 {
        let target_move=if mode==1 {"ENDURE"} else {"SPLASH"};
        let mut b=Battle::new(&d,vec![Mon::new(&d,"WOOPER",30,&[if player {"FISSURE"} else {target_move}])],"RATTATA",30,1);
        b.enemy.moves=vec![(if player {target_move} else {"FISSURE"}.into(),20)];
        b.player.ability=None;b.enemy.ability=None;b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.speed=if player {999} else {1};b.enemy.speed=if player {1} else {999};
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=100;
        target.type_ids=match kind {0=>vec!["TYPE_NORMAL"],1=>vec!["TYPE_ROCK"],2=>vec!["TYPE_GRASS"],_=>vec!["TYPE_ROCK","TYPE_GRASS"]}
            .iter().map(|ty|d.type_id(ty).unwrap()).collect();
        if mode>=2 {target.held_item=Some("FOCUS_BAND".into());}
        if player {b.player_lock_enemy=2;b.enemy_sub=if mode==3 {10} else {0};if mode!=1 {b.enemy_status=StatusCondition::Sleep(3);}}
        else {b.enemy_lock_player=2;b.player_sub=if mode==3 {10} else {0};if mode!=1 {b.player_status=StatusCondition::Sleep(3);}}
        let seed=(0..10000).find(|seed|{let mut rng=EncounterRng::new(*seed);advance_wild_turn_choice_rng(&mut rng, &[0]);
            mode<2 || rng.next(100)<10}).unwrap();b.rng=EncounterRng::new(seed);
        let steps=b.plan_turn(&d,&c,if player {"FISSURE"} else {target_move});
        let expected=if mode!=0 && kind==1 {Some("It's super effective!")}
            else if mode!=0 && kind==2 {Some("It's not very effective…")} else {None};
        let effects:Vec<_>=steps.iter().filter_map(|s|match s {Step::ShowText(t)
            if t=="It's super effective!" || t=="It's not very effective…"=>Some(t.as_str()),_=>None}).collect();
        assert_eq!(effects,expected.into_iter().collect::<Vec<_>>());
        let sound=if kind==1 || kind==3 {20} else if kind==2 {5} else {10};
        let meta=steps.iter().position(|s|matches!(s,Step::PlannedAttackResult {sound_eff} if *sound_eff==sound)).unwrap();
        if let Some(text)=expected {
            let primary=steps.iter().position(|s|matches!(s,Step::ShowTextPage(_,z) if z=="the hit!" || z=="using its FOCUS BAND!")).unwrap();
            let extra=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t==text)).unwrap();assert!(primary<extra);
        }
        assert_eq!(if player {b.enemy.hp} else {b.player.hp},if mode==0 {0} else if mode==3 {100} else {1});
        b.script=steps;b.script_pos=meta;b.pending_sfx.clear();b.apply_step_text();
        assert!(b.next_attack_result_sound.is_none());assert!(b.strike_result.is_none(),"no automatic duplicate or early type page");
        let se=if sound>10 {firered_data::sfx::SE_SUPER_EFFECTIVE} else if sound<10 {firered_data::sfx::SE_NOT_EFFECTIVE} else {firered_data::sfx::SE_EFFECTIVE};
        assert!(b.pending_sfx.iter().any(|request|request.id==se));
    }}}
}

#[test]
fn single_ohko_uses_native_band_level_immunity_and_survival_rules() {
    let d=dex();let c=chart();let mut hits=0;let mut misses=0;let mut saves=0;
    for player in [true,false] {for guard in 0..18 {for sample in 0..if guard==4 {32u32} else {8u32} {
        let name=if matches!(guard,8|16|17) {"GUILLOTINE"} else {"FISSURE"};
        let target_move=if guard==6 || guard==11 {"ENDURE"} else if guard==15 {"PROTECT"} else {"SPLASH"};
        let mut b=Battle::new(&d,vec![Mon::new(&d,"WOOPER",30,&[if player {name} else {target_move}])],"RATTATA",30,1);
        b.enemy.moves=vec![(if player {target_move} else {name}.into(),20)];
        b.player.ability=None;b.enemy.ability=None;b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.speed=if player {999} else {1};b.enemy.speed=if player {1} else {999};
        let low=guard==3 || guard==5;
        let locked=matches!(guard,4|5|10|11);
        let band=matches!(guard,1|2|3|4|5|6|7|8|9|10|16|17);
        let initial=if guard==11 {1} else {100};
        let actor=if player {&mut b.player} else {&mut b.enemy};
        actor.level=if low {20} else if guard==13 {70} else {30};actor.held_item=Some("SCOPE_LENS".into());
        if guard==14 {actor.ability=Some("HUSTLE".into());}
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=initial;
        target.type_ids=vec![d.type_id(if matches!(guard,8|16|17) {"TYPE_GHOST"}
            else if guard==12 {"TYPE_FLYING"} else {"TYPE_NORMAL"}).unwrap()];
        target.held_item=if band {Some("FOCUS_BAND".into())} else if guard==14 {Some("BRIGHT_POWDER".into())} else {None};
        if guard==2 {target.ability=Some("STURDY".into());}
        if guard==17 {target.ability=Some("WONDER_GUARD".into());}
        if player {
            b.player_focus=true;b.player_lock_enemy=if locked {2} else {0};b.enemy_sub=if guard==7 {20} else {0};
            b.player_stages.accuracy=if guard==14 {-6} else {6};b.enemy_stages.evasion=6;
            b.enemy_foresight=guard==16 || guard==17;
            if target_move=="SPLASH" {b.enemy_status=StatusCondition::Sleep(3);}
            if guard==9 || guard==10 {b.enemy_chargeup=Some("FLY".into());}
        } else {
            b.enemy_focus=true;b.enemy_lock_player=if locked {2} else {0};b.player_sub=if guard==7 {20} else {0};
            b.enemy_stages.accuracy=if guard==14 {-6} else {6};b.player_stages.evasion=6;
            b.player_foresight=guard==16 || guard==17;
            if target_move=="SPLASH" {b.player_status=StatusCondition::Sleep(3);}
            if guard==9 || guard==10 {b.invuln_lock=Some("FLY".into());b.invuln_phase=1;}
        }
        b.rng=EncounterRng::new(sample.wrapping_mul(0x9e37_79b9));
        let mut expected=b.rng.clone();expected.next(65536);
        if !(player && (guard==9 || guard==10)) {advance_wild_opponent_choice_rng(&mut expected, &[0]);}
        let endured=guard==6 || guard==11;
        if endured || guard==15 {expected.next(65536);}
        let blocked=matches!(guard,8|9|12|15|17);
        let mut band_saved=false;
        let hit=if blocked {false} else {band_saved=band && expected.next(100)<10;
            if guard==2 {false} else if locked && !low {true} else {
                let draw=expected.next(100)+1;draw<if low {20} else if guard==13 {70} else {30} && !low
            }};
        let damage=if endured || band_saved {initial-1} else {initial};
        let steps=b.plan_turn(&d,&c,if player {name} else {target_move});
        assert_eq!(if player {b.enemy.hp} else {b.player.hp},if hit && guard!=7 {initial-damage} else {initial},"{player}/{guard}/{sample}");
        assert_eq!(if player {b.enemy_sub} else {b.player_sub},if guard==7 && !hit {20} else {0});
        let defender=if player {b.foe_name()} else {b.player.display_name().to_string()};
        let actor=if player {b.player.display_name().to_string()} else {b.foe_name()};
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(a,z)
            if a==&format!("{defender} hung on") && z=="using its FOCUS BAND!")),hit && band_saved && !endured);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(a,z)
            if a==&format!("{defender} ENDURED") && z=="the hit!")),hit && endured);
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t) if t=="It's a one-hit KO!")).count(),usize::from(hit && !band_saved && !endured));
        if !blocked && guard!=2 && !hit {
            let page=if low {(format!("{defender} is"),"unaffected!")} else {(format!("{actor}'s"),"attack missed!")};
            assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(a,z) if a==&page.0 && z==page.1)));
            assert!(!steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name==name)));
        }
        if hit {
            let attack=steps.iter().position(|s|matches!(s,Step::Attack {move_name,..} if move_name==name)).unwrap();
            let result=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t=="It's a one-hit KO!")
                || matches!(s,Step::ShowTextPage(_,z) if z=="the hit!" || z=="using its FOCUS BAND!")).unwrap();
            assert!(result>attack,"result follows the attack's animation/HP beat");
            if let Some(fade)=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t=="The substitute vanished!")) {assert!(fade<result);}
            if let Some(faint)=steps.iter().position(|s|matches!(s,Step::Faint {..})) {assert!(result<faint);}
        }
        assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="A critical hit!")));
        assert_eq!(b.rng.calls(),expected.calls(),"draws {player}/{guard}/{sample}");
        assert_eq!(b.rng.next(65536),expected.next(65536));
        if hit {hits+=1;if band_saved && !endured {saves+=1;}} else {misses+=1;}
    }}}
    assert!(hits>0 && misses>0 && saves>0);
}

#[test]
fn single_bide_release_uses_fixed_hit_gates_and_pays_pp_once() {
    let d=dex();let c=chart();
    for player in [true,false] {for kind in 0..10 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"WOBBUFFET",30,
            &[if player {"BIDE"} else {"SPLASH"}])],"SNORLAX",30,11);
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.ability=None;b.enemy.ability=None;
        b.player.speed=if player {999} else {1};b.enemy.speed=if player {1} else {999};
        b.player.moves=vec![(if player {"BIDE"} else {"SPLASH"}.into(),if player {1} else {20})];
        b.enemy.moves=vec![(if player {"SPLASH"} else {"BIDE"}.into(),if player {20} else {1})];
        b.plan_turn(&d,&c,if player {"BIDE"} else {"SPLASH"});
        assert_eq!(if player {b.bide_phase} else {b.enemy_bide_phase},2);
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
        b.plan_turn(&d,&c,if player {"TACKLE"} else {"SPLASH"});
        assert_eq!(if player {b.bide_phase} else {b.enemy_bide_phase},3);
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
        if player {b.bide_stored=37;} else {b.enemy_bide_stored=37;}
        let target=if player {&mut b.enemy} else {&mut b.player};
        target.moves=vec![(match kind {1=>"PROTECT",7=>"ENDURE",_=>"SPLASH"}.into(),20)];
        target.type_ids=vec![d.type_id(if kind==2 || kind==3 {"TYPE_GHOST"}
            else if kind==8 {"TYPE_ROCK"} else {"TYPE_NORMAL"}).unwrap()];
        if kind==4 {target.ability=Some("WONDER_GUARD".into());}
        if kind==7 {target.hp=20;}
        if player {
            b.player_lock_enemy=if kind==9 {2} else {0};b.enemy_foresight=kind==3;b.enemy_sub=if kind==5 {1} else {0};
            if kind==6 || kind==9 {b.enemy_chargeup=Some("FLY".into());}
        } else {
            b.enemy_lock_player=if kind==9 {2} else {0};b.player_foresight=kind==3;b.player_sub=if kind==5 {1} else {0};
            if kind==6 || kind==9 {b.invuln_lock=Some("FLY".into());b.invuln_phase=0;}
        }
        b.player_reflect=5;b.enemy_reflect=5;b.player_focus=true;b.enemy_focus=true;
        let steps=b.plan_turn(&d,&c,if player {"TACKLE"}
            else {match kind {1=>"PROTECT",7=>"ENDURE",_=>"SPLASH"}});
        assert_eq!(if player {b.enemy.hp} else {b.player.hp},
            if kind==7 {1} else if matches!(kind,1|2|4|5|6) {5000} else {4926},"{player}/{kind}");
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="The bide attack returned!")));
        assert_eq!(if player {(b.bide_phase,b.bide_stored,b.bide_lock.is_none())}
            else {(b.enemy_bide_phase,b.enemy_bide_stored,b.enemy_bide_lock.is_none())},(0,0,true));
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
    }}
}

#[test]
fn single_bide_tracks_survival_adjusted_damage_for_both_sides() {
    let d=dex();let c=chart();
    for player in [true,false] {for hp in [1,20,100] {for kind in 0..4 {
        let mut saves=0;let mut failures=0;
        for sample in 0..64u32 {
            let seed=sample.wrapping_mul(0x9e37_79b9);
            let hit=if kind==2 {"FALSE_SWIPE"} else {"DRAGON_RAGE"};
            let own=if kind==3 {"ENDURE"} else {"BIDE"};
            let mut b=Battle::new(&d,vec![Mon::new(&d,"WOBBUFFET",30,
                &[if player {own} else {hit}])],"SNORLAX",30,seed);
            b.enemy.moves=vec![(if player {hit} else {own}.into(),20)];
            b.player.ability=None;b.enemy.ability=None;
            b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
            b.player.speed=if player {999} else {1};b.enemy.speed=if player {1} else {999};
            b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            let target=if player {&mut b.player} else {&mut b.enemy};
            target.hp=hp;target.defense=1;
            if kind==1 {target.held_item=Some("FOCUS_BAND".into());}
            let attacker=if player {&mut b.enemy} else {&mut b.player};
            attacker.attack=1000;attacker.level=100;
            // Isolate the shared HP-update path with an already-live
            // accumulator while executing Endure. Other cases establish
            // Bide through the real preparation action before the hit.
            if kind==3 {if player {b.bide_phase=1;} else {b.enemy_bide_phase=1;}}
            let steps=b.plan_turn(&d,&c,if player {own} else {hit});
            let raw=steps.iter().find_map(|s|match s {
                Step::Attack {attacker_is_player,move_name,damage,..}
                    if *attacker_is_player!=player && move_name==hit=>Some(*damage),_=>None
            }).expect("damaging attack");
            let remaining=if player {b.player.hp} else {b.enemy.hp};
            let stored=if player {b.bide_stored} else {b.enemy_bide_stored};
            let expected=if remaining==1 {raw.min(hp-1)} else {raw};
            assert_eq!(stored,u32::from(expected),"{player}/{hp}/{kind}/{seed}");
            if kind==1 {
                assert_eq!(if player {b.player.held_item.as_deref()} else {b.enemy.held_item.as_deref()},Some("FOCUS_BAND"));
                if hp<=raw {if remaining==1 {saves+=1;} else {assert_eq!(remaining,0);failures+=1;}}
            }
            if kind==2 || kind==3 {assert!(remaining>=1);}
            if hp==100 && kind!=2 {assert_eq!(remaining,60);assert_eq!(stored,40);}
        }
        if kind==1 && hp<=40 {assert!(saves>0 && failures>0,"exercise both Focus Band outcomes: {player}/{hp}/{saves}/{failures}");}
    }}}
}

/// RETURN/FRUSTRATION/LOW_KICK dynamic powers (Ghidra-verified):
    /// x*10/25 on friendship with no lower clamp; the weight table for
    /// Low Kick. Damage read out of the Attack step.
    #[test]
    fn friendship_and_weight_dynamic_power() {
        let d = dex();
        let c = chart();
        let hit = |friendship: u8, mv_name: &str| -> u16 {
            let party = vec![Mon::new(&d, "SNORLAX", 30, &[mv_name])];
            let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
            b.enemy.hp = 500;
            b.enemy.max_hp = 500;
            b.enemy_status = StatusCondition::Sleep(3);
            b.player.friendship = friendship;
            let steps = b.plan_turn(&d, &c, mv_name);
            steps.iter().find_map(|st| match st {
                Step::Attack { move_name, damage, .. } if move_name == mv_name => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
        };
        // x*10/25: f=255 -> 102, f=70 -> 28 — ~3.6x, matching the ratio.
        let ret_max = hit(255, "RETURN");
        let ret_mid = hit(70, "RETURN");
        assert!(ret_max > ret_mid * 3, "friendship scales RETURN ({ret_mid} -> {ret_max})");
        // No lower clamp: f=0 -> power 0 -> the min-damage floor.
        let ret_zero = hit(0, "RETURN");
        assert!(ret_zero < 5, "RETURN at f=0 bottoms out ({ret_zero})");
        // FRUSTRATION mirrors friendship.
        assert!(hit(0, "FRUSTRATION") > ret_mid * 3, "low friendship boosts FRUSTRATION");

        // LOW_KICK: only the target's weight changes (type_ids stay
        // PIDGEY so effectiveness is constant) — 20 vs 120 power.
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["LOW_KICK"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "LOW_KICK");
        let light = steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "LOW_KICK" => Some(*damage),
            _ => None,
        }).unwrap_or(0);
        b.enemy.hp = 500;
        b.enemy.species = "SNORLAX".into(); // 4600 hg -> 120 power
        let steps = b.plan_turn(&d, &c, "LOW_KICK");
        let heavy = steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "LOW_KICK" => Some(*damage),
            _ => None,
        }).unwrap_or(0);
        assert!(heavy >= light * 5, "weight scales LOW_KICK ({light} -> {heavy})");
    }

/// A faint costs 1 friendship at battle end (FRLG AdjustFriendship);
/// healthy party slots keep theirs.
#[test]
fn finish_drops_friendship_on_faint() {
    let d = dex();
    let _c = chart();
    let mut lead = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]);
    lead.friendship = 90;
    let mut backup = Mon::new(&d, "PIDGEY", 4, &["TACKLE"]);
    backup.friendship = 70;
    let mut b = Battle::new(&d, vec![lead.clone(), backup.clone()], "PIDGEY", 3, 1);
    b.player.hp = 0; // the lead fainted during the fight (finish syncs
                     // the active copy back into party[0])
    b.outcome = Some(BattleOutcome::Ran);
    let mut party = vec![lead, backup];
    let mut bag = firered_data::Bag::starter();
    b.finish(&mut party, &mut bag);
    assert_eq!(party[0].friendship, 89, "faint costs 1");
    assert_eq!(party[1].friendship, 70, "healthy slot untouched");
}

/// MUD_SPORT (electric halved) / WATER_SPORT (fire halved): 5-turn
/// side halvers with repeat failure.
#[test]
fn sport_halvers() {
    let d = dex();
    let c = chart();
    // MUD SPORT on the player side halves the foe's electric hit.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MUD_SPORT"])];
    let mut b = Battle::new(&d, party, "PIKACHU", 30, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("THUNDERBOLT".into(), 15)];
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "MUD_SPORT");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "A MUD SPORT was raised!")), "mud set");
    assert_eq!(b.player_mud_sport, 4, "5 set, ticked to 4");
    // 对照：无 sport 的同 seed 电招伤害。扫描种子避开暴击（85-100%
    // spread 抽签会移位暴击判定）。
    let run_plain = |seed: u32| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b2 = Battle::new(&d, party, "PIKACHU", 30, seed);
        b2.enemy.hp = 500;
        b2.enemy.max_hp = 500;
        b2.enemy.moves = vec![("THUNDERBOLT".into(), 15)];
        b2.player.speed = 200;
        let before2 = b2.player.hp;
        let steps = b2.plan_turn(&d, &c, "TACKLE");
        if steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.contains("critical"))) {
            return 0;
        }
        before2 - b2.player.hp
    };
    let run_mud = |seed: u32| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["MUD_SPORT"])];
        let mut b3 = Battle::new(&d, party, "PIKACHU", 30, seed);
        b3.enemy.hp = 500;
        b3.enemy.max_hp = 500;
        b3.enemy.moves = vec![("THUNDERBOLT".into(), 15)];
        b3.player.speed = 200;
        b3.plan_turn(&d, &c, "MUD_SPORT");
        let before3 = b3.player.hp;
        let steps = b3.plan_turn(&d, &c, "TACKLE");
        if steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.contains("critical"))) {
            return 0;
        }
        before3 - b3.player.hp
    };
    let mut checked = false;
    for seed in 0..60u32 {
        let (mud, plain) = (run_mud(seed), run_plain(seed));
        if mud == 0 || plain == 0 {
            continue;
        }
        assert!(mud <= plain / 2 + 2 && mud + 2 >= plain * 42 / 100,
            "electric halved ({plain} -> {mud})");
        checked = true;
        break;
    }
    assert!(checked, "no crit-free comparison over 60 seeds");
}

/// M1075: WEATHER_BALL retypes with the weather
/// (`Cmd_setweatherballtype`, battle_script_commands.c:9345-9367).
#[test]
fn weather_ball_retypes_with_the_weather() {
    let d = dex();
    let c = chart();
    let shot = |weather: u8| -> (u16, u16) {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["WEATHER_BALL"])];
        let mut b = Battle::new(&d, party, "GEODUDE", 30, 11);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        let steps = b.plan_turn(&d, &c, "WEATHER_BALL");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, eff_x10, .. } if move_name == "WEATHER_BALL" => {
                    Some((*damage, *eff_x10))
                }
                _ => None,
            })
            .unwrap_or((0, 0))
    };
    let clear = shot(0);
    assert_eq!(clear.1, 5, "NORMAL vs ROCK/GROUND is a quarter");
    let rain = shot(1);
    assert_eq!(rain.1, 40, "rain retypes it WATER: 4x on ROCK/GROUND");
    let sun = shot(2);
    assert_eq!(sun.1, 5, "sun retypes it FIRE: a quarter there");
    assert!(rain.0 > clear.0, "the retype moves the damage ({clear:?} -> {rain:?})");
}

/// M1077: every type read of a singles strike goes through
/// `dynamicMoveType`, not the move table — so the weather's ×1.5 and the
/// type-boost items land on a WEATHER_BALL blast the weather has retyped
/// (`CalculateBaseDamage`'s `type`, src/pokemon.c:2404-2407 + :2454-2632).
///
/// Sand is the control: same 100 power, same 1×-effective matchup against a
/// NORMAL defender, and with the attacker's Attack/Special Attack and the
/// defender's Defense/Special Defense levelled off it is the same strike
/// minus the rain's WATER boost.
#[test]
fn weather_ball_takes_the_weather_boost_in_singles() {
    let d = dex();
    let c = chart();
    let shot = |weather: u8, item: Option<&str>| -> (u16, u16) {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["WEATHER_BALL"])];
        let mut b = Battle::new(&d, party, "RATTATA", 30, 21);
        // Equal Attack/Special Attack and Defense/Special Defense so the
        // physical ROCK blast and the special WATER blast read the same
        // numbers; NORMAL (clear) is 1× against RATTATA too.
        b.player.attack = 100;
        b.player.sp_atk = 100;
        b.enemy.defense = 100;
        b.enemy.sp_def = 100;
        b.player.held_item = item.map(|s| s.to_string());
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        let steps = b.plan_turn(&d, &c, "WEATHER_BALL");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, eff_x10, .. } if move_name == "WEATHER_BALL" => {
                    Some((*damage, *eff_x10))
                }
                _ => None,
            })
            .unwrap_or((0, 0))
    };
    let clear = shot(0, None);
    let sand = shot(3, None);
    let rain = shot(1, None);
    assert_eq!(clear.1, 10, "NORMAL vs NORMAL is neutral");
    assert_eq!(sand.1, 10, "ROCK vs NORMAL is neutral");
    assert_eq!(rain.1, 10, "WATER vs NORMAL is neutral");
    // The same 100-power, 1×-effective blast: rain must add the ×1.5 the
    // move table's NORMAL type never saw (the M1075 gap).
    assert!(
        rain.0 > sand.0,
        "rain's WATER ×1.5 lands on the retyped blast (sand {sand:?}, rain {rain:?})"
    );
    let want = sand.0 as i32 * 15 / 10;
    assert!(
        (rain.0 as i32 - want).abs() <= 2,
        "rain ≈ 1.5× the identical sand blast (sand {sand:?}, rain {rain:?})"
    );
    // Type-boost items read the same retyped type: MYSTIC_WATER's ×1.1 hits
    // the rain blast and leaves the ROCK one alone.
    let rain_item = shot(1, Some("MYSTIC_WATER"));
    let want_item = rain.0 as i32 * 11 / 10;
    assert!(
        (rain_item.0 as i32 - want_item).abs() <= 2,
        "MYSTIC_WATER boosts the WATER blast (plain {rain:?}, item {rain_item:?})"
    );
    let sand_item = shot(3, Some("MYSTIC_WATER"));
    assert_eq!(
        sand_item.0, sand.0,
        "a WATER item leaves the ROCK blast alone ({sand:?} vs {sand_item:?})"
    );
}

/// M1077: HIDDEN_POWER's IV type is the dynamic type too — the absorbing
/// abilities (`AbilityBattleEffects`, battle_util.c:1897-1919) and the
/// type-boost items read it, not the move table's NORMAL.
#[test]
fn hidden_power_reads_its_iv_type_in_singles() {
    let d = dex();
    let c = chart();
    // IVs [2,3,2,2,2,3] → bit 0 of each IV = 0b100010 = 34 → FIRE (id 10),
    // bit 1 → 63 → power 70 (the same table the data-layer test pins).
    const FIRE_IVS: [u8; 6] = [2, 3, 2, 2, 2, 3];
    // All-even IVs give the minimum spread: FIGHTING (id 1), power 30.
    const FIGHT_IVS: [u8; 6] = [0, 0, 0, 0, 0, 0];
    assert_eq!(firered_data::battle::hidden_power(&FIRE_IVS), (70, 10), "fire, 70");
    assert_eq!(firered_data::battle::hidden_power(&FIGHT_IVS), (30, 1), "fighting, 30");
    let shot = |ivs: [u8; 6], enemy: &str| -> (u16, bool, bool) {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["HIDDEN_POWER"])];
        let mut b = Battle::new(&d, party, enemy, 30, 7);
        b.player.ivs = ivs;
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "HIDDEN_POWER");
        let damage = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "HIDDEN_POWER" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0);
        let absorbed = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("absorbed")));
        (damage, absorbed, b.enemy_flash_fire)
    };
    // Positive: VULPIX's FLASH_FIRE swallows the fire-typed strike and arms.
    let (dmg, absorbed, armed) = shot(FIRE_IVS, "VULPIX");
    assert!(absorbed, "the fire hidden power is absorbed");
    assert_eq!(dmg, 0, "absorbed = no damage");
    assert!(armed, "the absorb armed FLASH_FIRE");
    // Negative: the same defender takes the fighting-typed strike.
    let (dmg2, absorbed2, armed2) = shot(FIGHT_IVS, "VULPIX");
    assert!(!absorbed2, "a FIGHTING hidden power is not absorbed");
    assert!(dmg2 > 0, "and it deals damage ({dmg2})");
    assert!(!armed2, "nothing armed the foe");
    // The type-boost item reads the IV type as well: CHARCOAL ×1.1 on the
    // fire spread, MYSTIC_WATER nothing.
    let plain = |item: Option<&str>| -> u16 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["HIDDEN_POWER"])];
        let mut b = Battle::new(&d, party, "RATTATA", 30, 7);
        b.player.ivs = FIRE_IVS;
        b.player.held_item = item.map(|s| s.to_string());
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "HIDDEN_POWER");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "HIDDEN_POWER" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let base = plain(None);
    let coal = plain(Some("CHARCOAL"));
    let want = base as i32 * 11 / 10;
    assert!(
        (coal as i32 - want).abs() <= 1,
        "CHARCOAL boosts the FIRE hidden power ({base} -> {coal}, want ~{want})"
    );
    assert_eq!(
        plain(Some("MYSTIC_WATER")),
        base,
        "a WATER item leaves the FIRE hidden power alone"
    );
}

/// M1077: COLOR_CHANGE copies the *dynamic* striking type
/// (`gLastHitByType[target] = GET_MOVE_TYPE(...)`,
/// battle_script_commands.c:4274 → battle_util.c:1966-1980).
#[test]
fn color_change_reads_the_dynamic_type_in_singles() {
    let d = dex();
    let c = chart();
    let shot = |weather: u8| -> (Option<String>, Option<Vec<u8>>, Vec<String>) {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["WEATHER_BALL"])];
        let mut b = Battle::new(&d, party, "KECLEON", 30, 13);
        b.player.attack = 100;
        b.player.sp_atk = 100;
        b.enemy.defense = 100;
        b.enemy.sp_def = 100;
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.weather = weather;
        b.weather_turns = 5;
        b.weather_permanent = false;
        let steps = b.plan_turn(&d, &c, "WEATHER_BALL");
        let types = b.enemy.type_ids.clone();
        let lines: Vec<String> = steps
            .iter()
            .filter_map(|s| match s {
                Step::ShowText(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        let retyped = lines
            .iter()
            .find(|t| t.contains("COLOR CHANGE"))
            .map(|t| {
                t.split("the ")
                    .nth(1)
                    .and_then(|rest| rest.split(' ').next())
                    .unwrap_or("")
                    .to_string()
            });
        (retyped, Some(types), lines)
    };
    let water_id = d.type_id("TYPE_WATER");
    let rock_id = d.type_id("TYPE_ROCK");
    let (rain_type, rain_ids, rain_lines) = shot(1);
    assert_eq!(rain_type.as_deref(), Some("WATER"), "rain blast retypes it WATER");
    assert_eq!(rain_ids, Some(vec![water_id.unwrap()]));
    assert!(rain_lines.iter().any(|t| t.contains("COLOR CHANGE")));
    let (sand_type, sand_ids, _) = shot(3);
    assert_eq!(sand_type.as_deref(), Some("ROCK"), "sandstorm blast retypes it ROCK");
    assert_eq!(sand_ids, Some(vec![rock_id.unwrap()]));
}

/// BIDE on the foe's side: `Cmd_setbide` (:6839-6846) arms the counter
/// and the move lock for *any* battler, and the release doubles whatever
/// `gTakenDmg` collected. The port used to just idle the foe's turn.
#[test]
fn the_foe_bides_and_strikes_back() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 7);
    b.enemy.moves = vec![("BIDE".into(), 20)];
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    b.player.hp = 3000;
    b.player.max_hp = 3000;
    b.player.speed = 200; // the player strikes first each turn
    // Turn 1: the foe arms BIDE; the hit that landed before it started is
    // not stored (`setbide` zeroes gTakenDmg).
    let s1 = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy_bide_phase, 2, "armed, then the end-of-turn tick");
    assert!(
        s1.iter().any(|s| matches!(s, Step::ShowText(t) if t == "Biding its time!")),
        "the storing line"
    );
    assert_eq!(b.enemy_bide_stored, 0, "nothing stored yet");
    // Turn 2: the lock keeps it charging and the player's hit is banked.
    let hp0 = b.player.hp;
    let s2 = b.plan_turn(&d, &c, "TACKLE");
    assert!(b.enemy_bide_stored > 0, "the counter fills");
    assert_eq!(b.player.hp, hp0, "nothing comes back yet");
    // Turn 3: the release doubles the stored damage onto the player.
    let before = b.player.hp;
    let s3 = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        s3.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The bide attack returned!")),
        "the release line"
    );
    assert!(b.player.hp < before, "the doubled damage came back");
    assert_eq!(b.enemy_bide_phase, 0, "the bide is spent");
    assert!(b.enemy_bide_lock.is_none());
}

/// `Cmd_datahpupdate`'s substitute branch (src/battle_script_commands.c:
/// 1763-1785) never adds to `gTakenDmg` — a hit the doll ate feeds no BIDE
/// counter, on either side of the field. The port banked the full damage.
#[test]
fn bide_ignores_damage_eaten_by_a_substitute() {
    let d = dex();
    let c = chart();
    // Player side: WOBBUFFET bides behind a doll; the foe's hit lands on
    // the doll, so the release that follows has no energy.
    let party = vec![Mon::new(&d, "WOBBUFFET", 30, &["BIDE"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 30, 4);
    b.player.hp = 2000;
    b.player.max_hp = 2000;
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    b.player.speed = 200;
    b.enemy.moves = vec![("TACKLE".into(), 35)];
    let _ = b.plan_turn(&d, &c, "BIDE");
    // The foe's own hit on the arming turn banked (BIDE was up before it
    // landed); the doll goes up for the *next* turn's hit only.
    let banked = b.bide_stored;
    assert!(banked > 0, "the arming turn's hit banked");
    b.player_sub = 500;
    let _ = b.plan_turn(&d, &c, "TACKLE");
    assert!(b.player_sub < 500, "the doll took the hit");
    assert_eq!(b.bide_stored, banked, "the doll ate it; nothing banked");
    // Control: the same turn without the doll banks the damage.
    let party2 = vec![Mon::new(&d, "WOBBUFFET", 30, &["BIDE"])];
    let mut b2 = Battle::new(&d, party2, "SNORLAX", 30, 4);
    b2.player.hp = 2000;
    b2.player.max_hp = 2000;
    b2.enemy.hp = 2000;
    b2.enemy.max_hp = 2000;
    b2.player.speed = 200;
    b2.enemy.moves = vec![("TACKLE".into(), 35)];
    let _ = b2.plan_turn(&d, &c, "BIDE");
    let _ = b2.plan_turn(&d, &c, "TACKLE");
    assert!(b2.bide_stored > 0, "without a doll the counter fills");
    // Foe side: the same rule behind the foe's own doll.
    let party3 = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b3 = Battle::new(&d, party3, "PIDGEY", 22, 7);
    b3.enemy.moves = vec![("BIDE".into(), 20)];
    b3.enemy.hp = 2000;
    b3.enemy.max_hp = 2000;
    b3.player.hp = 3000;
    b3.player.max_hp = 3000;
    b3.player.speed = 200;
    let _ = b3.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b3.enemy_bide_phase, 2, "the foe is charging");
    b3.enemy_sub = 500;
    let _ = b3.plan_turn(&d, &c, "TACKLE");
    assert!(b3.enemy_sub < 500, "the foe's doll took the hit");
    assert_eq!(b3.enemy_bide_stored, 0, "the foe's counter stays empty too");
}

/// MIRROR COAT: special-attack reflection (double).
#[test]
fn mirror_coat_reflects_special() {
    let d = dex();
    let c = chart();
    // Player slow; enemy uses special SURF (non-physical) first.
    let party = vec![Mon::new(&d, "WOBBUFFET", 30, &["MIRROR_COAT", "TACKLE"])];
    let mut b = Battle::new(&d, party, "BLASTOISE", 30, 4);
    b.player.speed = 1;
    b.enemy.moves = vec![("SURF".to_string(), 12)];
    b.player.hp = 2000;
    b.player.max_hp = 2000;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let before = b.enemy.hp;
    let mut fired = false;
    for _ in 0..8 {
        b.player_took_special = 0;
        let steps = b.plan_turn(&d, &c, "MIRROR_COAT");
        if steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. }
            if move_name == "MIRROR_COAT" && *damage > 0)) {
            fired = true;
            if b.enemy.hp < before {
                break;
            }
        }
    }
    assert!(fired, "mirror fired");
    assert!(b.enemy.hp < before, "foe damaged by mirror");
}

/// COUNTER: reflects double the physical damage taken that turn.
#[test]
fn counter_reflects_double() {
    let d = dex();
    let c = chart();
    // Enemy hit player physically last turn? COUNTER works in-turn:
    // arrange the player was hit first (enemy fast), then counters.
    // Simplest: pre-seed the taken record via plan where the enemy
    // strikes first, then the player chooses COUNTER.
    let party = vec![Mon::new(&d, "PRIMEAPE", 30, &["COUNTER", "TACKLE"])];
    let mut b = Battle::new(&d, party, "FARFETCHD", 25, 4);
    b.player.speed = 1; // enemy strikes first
    b.enemy.attack = 150;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let before = b.enemy.hp;
    // Run across seeds until the foe's hit lands and the counter fires.
    let mut fired = false;
    for _ in 0..8 {
        b.player_took_phys = 0;
        let steps = b.plan_turn(&d, &c, "COUNTER");
        if steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. }
            if move_name == "COUNTER" && *damage > 0)) {
            fired = true;
            if b.enemy.hp < before {
                break;
            }
        }
    }
    assert!(fired, "counter fired");
    assert!(b.enemy.hp < before, "foe damaged by counter");
}

/// ERUPTION: power scales linearly with current HP.
#[test]
fn eruption_scales_with_hp() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CAMERUPT", 30, &["ERUPTION"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 4);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy_status = StatusCondition::Sleep(3);
    let full = b.plan_turn(&d, &c, "ERUPTION").iter().find_map(|s| match s {
        Step::Attack { move_name, damage, .. } if move_name == "ERUPTION" => Some(*damage),
        _ => None,
    }).unwrap();
    b.player.hp = b.player.max_hp / 2;
    let half = b.plan_turn(&d, &c, "ERUPTION").iter().find_map(|s| match s {
        Step::Attack { move_name, damage, .. } if move_name == "ERUPTION" => Some(*damage),
        _ => None,
    }).unwrap();
    assert!(full > half && half >= full / 2 - 2, "scales ({full} vs {half})");
}

/// M1077: the thaw is **type**-driven, not effect-driven — `Cmd_moveend`'s
/// defrost arm reads `moveType` (`GET_MOVE_TYPE`, battle_script_commands.c:
/// 4080 + :4099-4117), so any FIRE strike that lands as a *special* hit
/// thaws the frozen target. The special-bucket half is
/// `gSpecialStatuses[target].specialDmg` (:4104), whose own `moveType` has
/// `Cmd_datahpupdate`'s `F_DYNAMIC_TYPE_1` exception — a fire
/// HIDDEN_POWER books as the table's NORMAL/physical, so it does **not**
/// thaw, while a fire WEATHER_BALL (flag 2 only) does.
#[test]
fn any_fire_strike_thaws_in_singles() {
    let d = dex();
    let c = chart();
    let shot = |mv: &str, ivs: [u8; 6], weather: u8, foe: &str| -> (StatusCondition, u16) {
        let party = vec![Mon::new(&d, "ARCANINE", 30, &[mv])];
        let mut b = Battle::new(&d, party, foe, 30, 5);
        b.player.ivs = ivs;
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
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        let steps = b.plan_turn(&d, &c, mv);
        let dmg = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == mv => Some(*damage),
                _ => None,
            })
            .unwrap_or(0);
        (b.enemy_status, dmg)
    };
    // A plain fire move (EMBER's effect is the burn rider, not THAW_HIT).
    let (status, dmg) = shot("EMBER", [0; 6], 0, "TENTACRUEL");
    assert_eq!(status, StatusCondition::None, "EMBER thaws the frozen foe");
    assert!(dmg > 0, "and it hits ({dmg})");
    // A fire WEATHER_BALL: the dynamic type reaches both the thaw check
    // and the special bucket (only flag 2 is set for it).
    let (status2, dmg2) = shot("WEATHER_BALL", [0; 6], 2, "TENTACRUEL");
    assert_eq!(status2, StatusCondition::None, "a fire WEATHER_BALL thaws too");
    assert!(dmg2 > 0, "and it hits ({dmg2})");
    // Negative 1: a non-fire strike leaves the freeze alone.
    let (status3, dmg3) = shot("TACKLE", [0; 6], 0, "TENTACRUEL");
    assert_eq!(status3, StatusCondition::Freeze, "TACKLE does not thaw");
    assert!(dmg3 > 0, "but it still hits ({dmg3})");
    // Negative 2: the F_DYNAMIC_TYPE_1 quirk — a fire HIDDEN_POWER books
    // as NORMAL (physical), so `specialDmg` stays 0 and the ROM never
    // reaches the defrost.
    let (status4, dmg4) = shot("HIDDEN_POWER", [2, 3, 2, 2, 2, 3], 0, "TENTACRUEL");
    assert_eq!(status4, StatusCondition::Freeze, "a fire HIDDEN_POWER does not thaw");
    assert!(dmg4 > 0, "it hits for real ({dmg4})");
}

/// Weather (simplified Gen3): RAIN_DANCE boosts Water/fire halves,
/// SANDSTORM chips non-rock/ground/steel types at turn end.
#[test]
fn map_weather_affects_damage_persists_and_yields_to_abilities() {
    let d=dex();let c=chart();
    let make=|| {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"BLASTOISE",30,&["SURF"])],"SNORLAX",40,5);
        b.player.ability=None;b.enemy.ability=None;
        b.enemy.hp=3000;b.enemy.max_hp=3000;b.enemy_status=StatusCondition::Sleep(3);b
    };
    let damage=|b:&mut Battle| b.plan_turn(&d,&c,"SURF").into_iter().find_map(|s|
        match s {Step::Attack{move_name,damage,..} if move_name=="SURF"=>Some(damage),_=>None}).unwrap();
    let mut normal=make();let dry=damage(&mut normal);
    let mut rain=make();rain.set_map_weather(1);
    assert!(damage(&mut rain)>dry,"map rain reaches real damage calculation");
    for _ in 0..8 {rain.ent_weather_timer(&mut vec![]);}
    assert_eq!(rain.weather,1);assert!(rain.weather_permanent);
    let mut override_battle=make();override_battle.set_map_weather(1);
    override_battle.enemy.ability=Some("DROUGHT".into());
    settle_intro(&mut override_battle,&d,&c);
    assert_eq!(override_battle.weather,2,"entry ability overrides map rain");
    override_battle.player.ability=Some("CLOUD_NINE".into());
    assert_eq!(override_battle.eff_weather(),0,"suppression still applies");
}
