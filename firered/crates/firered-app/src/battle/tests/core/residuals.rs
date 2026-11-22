//! Residuals regression tests.

use super::*;

#[test]
fn owned_battle_item_heals_player_and_trainer_with_draft_rules() {
    let mut d=Pokedex::load();let mut item=firered_data::ItemDb::shared().get("POTION").unwrap().clone();item.name="STUDIO_BATTLE_TONIC".into();item.display="DRAFT TONIC".into();
    d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
    d.set_preview_item_effects(r#"{"STUDIO_BATTLE_TONIC":{"kind":"heal","amount":77,"full":false,"cure_all":false}}"#).unwrap();
    let mut b=Battle::new_trainer(&d,vec![Mon::new(&d,"CHARMANDER",50,&["GROWL"])],vec![Mon::new(&d,"RATTATA",50,&["TACKLE"])],"TESTER".into(),5);
    b.player.hp=1;b.party[0].hp=1;b.bag.add_with_items(d.items(),"STUDIO_BATTLE_TONIC",2);
    b.apply_medicine(&d,"STUDIO_BATTLE_TONIC",0);
    for _ in 0..200 {b.tick_item_party_hp();}
    assert_eq!(b.player.hp,78);assert_eq!(b.bag.count("STUDIO_BATTLE_TONIC"),1);
    b.enemy.hp=1;b.trainer_items=TrainerItems::from_names(&["STUDIO_BATTLE_TONIC"]);
    assert_eq!(b.ai_should_use_item_for(&d),Some((0,AiItemType::HealHp)));
    let steps=b.try_enemy_item_for(&d);assert_eq!(b.enemy.hp,78);assert_eq!(b.trainer_items.len(),0);
    assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,line) if line.contains("DRAFT TONIC"))));
    assert!(b.try_enemy_item_for(&d).is_empty());assert_eq!(b.enemy.hp,78);
    assert!(firered_data::ItemDb::shared().get("STUDIO_BATTLE_TONIC").is_none());
}

#[test]
fn single_drain_actual_loss_ooze_records_and_dream_eater_exception() {
    let d=dex();
    for player in [true,false] {for move_name in ["ABSORB","DREAM_EATER","SCRATCH"] {for ooze in [true,false] {for physical in [true,false] {for dealt in [0,1,4,100,u16::MAX] {for hp in [1,100,159] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[move_name])],"PIDGEY",30,5);
        b.player.hp=hp;b.enemy.hp=hp;b.player.max_hp=160;b.enemy.max_hp=160;
        b.player_sub=10;b.enemy_sub=10;b.bide_phase=1;b.enemy_bide_phase=1;
        b.player_took_phys=17;b.enemy_took_phys=17;b.player_took_special=23;b.enemy_took_special=23;
        let target=if player {&mut b.enemy} else {&mut b.player};target.ability=ooze.then(||"LIQUID_OOZE".into());
        let rng=b.rng.clone();let mut steps=vec![];
        drain_before_target_faint(&mut b,player,d.move_(move_name).unwrap(),dealt,physical,&mut steps);
        let active=move_name!="SCRATCH";let harmful=active && ooze && move_name!="DREAM_EATER";
        let amount=(dealt/2).max(1);let after=if !active {hp} else if harmful {hp.saturating_sub(amount)} else {hp.saturating_add(amount).min(160)};
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},after);
        assert_eq!(if player {b.bide_stored} else {b.enemy_bide_stored},if harmful {u32::from(amount)} else {0});
        assert_eq!(if player {b.player_took_phys} else {b.enemy_took_phys},if harmful && physical {hp-after} else {17});
        assert_eq!(if player {b.player_took_special} else {b.enemy_took_special},if harmful && !physical {hp-after} else {23});
        assert_eq!(b.move_end_faints[usize::from(!player)],harmful && after==0);
        assert_eq!(steps.len(),usize::from(active)+usize::from(harmful && after==0));
        if active {assert!(matches!(steps[0],Step::ShowText(_)));}
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
    }}}}}}
}

#[test]
fn single_drain_transfer_precedes_grudge_destiny_and_team_resolution() {
    let d=dex();let c=chart();
    for player in [true,false] {for dream in [true,false] {for ooze in [true,false] {for hp in [1,100] {for sub in [true,false] {
        if dream && sub {continue;}
        let move_name=if dream {"DREAM_EATER"} else {"ABSORB"};
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {move_name} else {"SPLASH"}]),Mon::new(&d,"SNORLAX",30,&["SPLASH"])];
        let foes=vec![Mon::new(&d,"PIDGEY",30,&[if player {"SPLASH"} else {move_name}]),Mon::new(&d,"PIDGEY",30,&["SPLASH"])];
        let mut b=Battle::new_trainer(&d,party,foes,"TESTER".into(),5);b.ai_flags=0;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=hp;actor.max_hp=160;
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=1;target.ability=ooze.then(||"LIQUID_OOZE".into());
        if player {b.enemy_sub=u16::from(sub);b.enemy_grudge=true;b.enemy_destiny=true;if dream {b.enemy_status=StatusCondition::Sleep(3);}}
        else {b.player_sub=u16::from(sub);b.player_grudge=true;b.player_destiny=true;if dream {b.player_status=StatusCondition::Sleep(3);}}
        let steps=b.plan_turn(&d,&c,if player {move_name} else {"SPLASH"});
        let harmful=ooze && !dream;
        let transfer=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("liquid ooze") || t.contains("drained energy"))).unwrap();
        let actor_faint=steps.iter().position(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted!=player));
        assert_eq!(actor_faint.is_some(),!sub || harmful && hp==1);
        if let Some(f)=actor_faint {assert!(transfer<f);}
        let grudge=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("GRUDGE")));
        assert_eq!(grudge.is_some(),!sub && !(harmful && hp==1));
        if let Some(g)=grudge {assert!(transfer<g && g<actor_faint.unwrap());}
        let target_faint=steps.iter().position(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==player));
        assert_eq!(target_faint.is_some(),!sub);
        if let Some(f)=target_faint {assert!(actor_faint.unwrap()<f);}
        if sub && !(harmful && hp==1) {assert_eq!(if player {b.player.hp} else {b.enemy.hp},if harmful {hp-1} else {hp+1});}
        assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
    }}}}}
}

#[test]
fn single_drain_uses_survival_adjusted_loss_including_zero() {
    let d=dex();let c=chart();
    for player in [true,false] {for ooze in [true,false] {for hp in [1,4] {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"GIGA_DRAIN"} else {"ENDURE"}])];
        let mut b=Battle::new(&d,party,"PIDGEY",30,5);b.ai_flags=0;
        b.enemy.moves=vec![(if player {"ENDURE"} else {"GIGA_DRAIN"}.into(),30)];
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=100;actor.max_hp=160;actor.sp_atk=200;
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=hp;target.ability=ooze.then(||"LIQUID_OOZE".into());
        let steps=b.plan_turn(&d,&c,if player {"GIGA_DRAIN"} else {"ENDURE"});
        assert_eq!(if player {b.enemy.hp} else {b.player.hp},1);
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},if ooze {99} else {101});
        assert!(!steps.iter().any(|s|matches!(s,Step::Faint {..}|Step::End(_))));
    }}}
}

/// The end-turn chain runs in the ROM's `DoBattlerEndTurnEffects` order
/// (src/battle_util.c:722-741): **ITEMS1 (LEFTOVERS) comes before
/// POISON/BURN**. The order is what decides a mon that would faint: with
/// 5/160 HP it heals to 15 and then drops to 0 under the ROM's order, while
/// the other way round it would be brought back to 10 by the berry — the
/// example docs/analysis pinned when this port's chains were first read.
#[test]
fn the_end_turn_heals_before_it_poisons() {
    let mut b = test_battle(42);
    b.player.max_hp = 160;
    b.player.hp = 100;
    b.player.speed = 999;
    b.player.held_item = Some("LEFTOVERS".into());
    b.player_status = firered_data::StatusCondition::Poison;
    b.enemy.hp = b.enemy.max_hp;
    let steps = b.plan_turn(&dex(), &chart(), "TACKLE");
    // The heal is a `ShowText`; the poison's own bite is the player's
    // `Residual` step (its line is built when the step is applied).
    let heal = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.contains("LEFTOVERS")))
        .expect("a leftovers step");
    let poison = steps
        .iter()
        .position(|s| {
            matches!(
                s,
                Step::Residual { is_player: true, status: firered_data::StatusCondition::Poison, .. }
            )
        })
        .expect("a poison step");
    assert!(heal < poison, "LEFTOVERS before POISON ({heal} < {poison})");
}

/// SAND_VEIL cuts the foe's accuracy ×80/100 while its bearer stands in a
/// sandstorm (battle_script_commands.c:1071); outside one it does nothing.
#[test]
fn sand_veil_hides_in_a_sandstorm() {
    let d = dex();
    let c = chart();
    let misses = |ability: Option<&str>, weather: u8| -> usize {
        (0..40)
            .filter(|&seed| {
                let (_, steps) = ability_run(&d, &c, "RATTATA", &["TACKLE"], "RHYHORN", "TACKLE", seed, &|b| {
                    b.enemy.ability = ability.map(String::from);
                    b.player.speed = 999;
                    b.enemy.max_hp = 400;
                    b.enemy.hp = 400;
                    b.weather = weather;
                });
                steps.iter().any(|s| {
                    matches!(s, Step::Attack { attacker_is_player: true, missed: true, .. })
                })
            })
            .count()
    };
    let plain = misses(None, 3);
    let veil = misses(Some("SAND_VEIL"), 3);
    assert!(veil > plain, "SAND_VEIL costs the attacker hits ({veil} > {plain})");
    assert_eq!(misses(Some("SAND_VEIL"), 0), plain, "no sandstorm, no evasion");
}

/// EARLY_BIRD burns two sleep turns per round (battle_util.c:1281).
#[test]
fn early_bird_burns_two_sleep_turns() {
    let d = dex();
    let c = chart();
    let left = |ability: Option<&str>| -> u8 {
        let (b, _) = ability_run(&d, &c, "PIDGEY", &["TACKLE"], "RATTATA", "TACKLE", 9, &|b| {
            b.player.ability = ability.map(String::from);
            b.player_status = StatusCondition::Sleep(4);
            b.enemy.max_hp = 400;
            b.enemy.hp = 400;
        });
        match b.player_status {
            StatusCondition::Sleep(n) => n,
            _ => 0,
        }
    };
    assert_eq!(left(None), 3, "control: a plain sleeper loses one turn");
    assert_eq!(left(Some("EARLY_BIRD")), 2, "EARLY_BIRD loses two");
}

#[test]
fn cloud_nine_suppresses_every_weather_effect() {
    let d = dex();
    let c = chart();
    let water_damage = |enemy_ability: Option<&str>| -> u16 {
        let (_, steps) = ability_run(
            &d, &c, "SQUIRTLE", &["WATER_GUN"], "RATTATA", "WATER_GUN", 11,
            &|b| {
                b.enemy.ability = enemy_ability.map(String::from);
                b.weather = 1;
                b.weather_turns = 5;
                b.player.speed = 999;
                b.enemy.max_hp = 900;
                b.enemy.hp = 900;
            },
        );
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player: true, damage, .. } => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let plain = water_damage(None);
    let suppressed = water_damage(Some("CLOUD_NINE"));
    assert!(plain > suppressed, "the rain boost is gone ({plain} → {suppressed})");

    // Swift Swim is off too: the slower bearer no longer leads.
    let leads = |enemy_ability: Option<&str>| -> bool {
        let (_, steps) = ability_run(
            &d, &c, "POLIWAG", &["TACKLE"], "RATTATA", "TACKLE", 5,
            &|b| {
                b.player.ability = Some("SWIFT_SWIM".into());
                b.enemy.ability = enemy_ability.map(String::from);
                b.weather = 1;
                b.weather_turns = 5;
                b.player.speed = 50;
                b.enemy.speed = 90;
                b.enemy.max_hp = 400;
                b.enemy.hp = 400;
            },
        );
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player, .. } => Some(*attacker_is_player),
                _ => None,
            })
            .unwrap_or(false)
    };
    assert!(leads(None), "SWIFT_SWIM leads in the rain");
    assert!(!leads(Some("AIR_LOCK")), "AIR_LOCK switches it off");
}

/// RAIN_DISH: 1/16 max HP back at the end of a rainy turn
/// (battle_util.c:1822-1834) — and nothing in sunlight.
#[test]
fn rain_dish_heals_in_rain() {
    let d = dex();
    let c = chart();
    let hp_end = |weather: u8| -> u16 {
        let (b, _) = ability_run(
            &d, &c, "LOTAD", &["TACKLE"], "RATTATA", "TACKLE", 13,
            &|b| {
                b.player.ability = Some("RAIN_DISH".into());
                b.weather = weather;
                b.weather_turns = 5;
                b.player.speed = 999;
                b.player.max_hp = 320;
                b.player.hp = 160;
                b.enemy.max_hp = 900;
                b.enemy.hp = 900;
            },
        );
        b.player.hp
    };
    let rain = hp_end(1);
    let sun = hp_end(2);
    assert_eq!(rain, sun + 20, "1/16 of 320 = 20 back only in the rain");
}

/// LIQUID_OOZE (data/battle_scripts_1.s:347): a drain move's heal becomes
/// damage on the drainer.
#[test]
fn liquid_ooze_reverses_the_drain() {
    let d = dex();
    let c = chart();
    // Both runs share a seed, so the foe's counterstrike and the strike
    // itself are identical — only the drain's direction differs.
    let drain = |def_ability: Option<&str>| -> (u16, u16, bool) {
        let (b, steps) = ability_run(
            &d, &c, "ODDISH", &["ABSORB"], "TENTACOOL", "ABSORB", 17,
            &|b| {
                b.enemy.ability = def_ability.map(String::from);
                b.player.speed = 999;
                b.player.max_hp = 200;
                b.player.hp = 100;
                b.enemy.max_hp = 900;
                b.enemy.hp = 900;
            },
        );
        let dealt = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player: true, damage, .. } => Some(*damage),
                _ => None,
            })
            .unwrap_or(0);
        let msg = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("liquid ooze")));
        (b.player.hp, dealt, msg)
    };
    let (plain, dealt, msg) = drain(None);
    assert!(!msg, "control: no ooze line");
    let (ooze, dealt2, msg) = drain(Some("LIQUID_OOZE"));
    assert!(msg, "the ooze announces itself");
    assert_eq!(dealt, dealt2, "the same strike lands");
    let heal = (dealt as u32 / 2).max(1) as u16;
    assert_eq!(
        plain,
        ooze + heal * 2,
        "the heal ({heal}) became damage: {plain} vs {ooze}"
    );
}

/// ...and the LEECH SEED victim's ooze lands on the planter instead
/// (data/battle_scripts_1.s:3229).
#[test]
fn liquid_ooze_punishes_the_leech_seed_planter() {
    let d = dex();
    let c = chart();
    let after = |victim_ability: Option<&str>, seed: u32| -> (u16, bool, bool) {
        let (b, steps) = ability_run(
            &d, &c, "ODDISH", &["LEECH_SEED"], "TENTACOOL", "LEECH_SEED", seed,
            &|b| {
                b.enemy.ability = victim_ability.map(String::from);
                b.player.speed = 999;
                b.player.max_hp = 400;
                b.player.hp = 200;
                b.enemy.max_hp = 400;
                b.enemy.hp = 400;
            },
        );
        let msg = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("liquid ooze")));
        (b.player.hp, msg, b.enemy_seeded)
    };
    // LEECH_SEED is a 90%-accuracy move — find a seed where it lands
    // (the same seed lands in both runs: the ability changes no rolls).
    let seed = (0..40)
        .find(|&s| after(None, s).2)
        .expect("control: the seed lands within 40 seeds");
    let (plain, msg, seeded) = after(None, seed);
    assert!(seeded && !msg, "control: the seed saps quietly");
    let (ooze, msg, _) = after(Some("LIQUID_OOZE"), seed);
    assert!(msg, "the ooze line plays");
    // The victim's 1/8 (50) no longer feeds the planter — it costs him.
    assert_eq!(plain, ooze + 100, "the sap went the other way");
}

/// Confusion (Gen3): CONFUSE_RAY confuses; a confused battler hits
/// itself 50% of turns; OWN_TEMPO (SLOWPOKE) never gets confused.
#[test]
fn primary_wake_acts_same_turn_and_clears_nightmare() {
    let d = dex(); let c = chart();
    for (sleep, early) in [(1, false), (2, true)] {
        let mut mon = Mon::new(&d, "RATTATA", 25, &["TACKLE"]);
        mon.ability = if early { Some("EARLY_BIRD".into()) } else { None };
        let mut b = Battle::new(&d, vec![mon], "PIDGEY", 25, 9);
        b.player_status = StatusCondition::Sleep(sleep); b.player_nightmare = true;
        b.enemy_status = StatusCondition::Sleep(5);
        let steps = b.plan_turn(&d, &c, "TACKLE");
        assert_eq!(b.player_status, StatusCondition::None);
        assert!(!b.player_nightmare);
        let wake = steps.iter().position(|s| matches!(s, Step::ShowText(t) if t.contains("woke up"))).unwrap();
        let strike = steps.iter().position(|s| matches!(s, Step::Attack { attacker_is_player: true, .. })).unwrap();
        assert!(wake < strike);
    }
}

/// LEECH_SEED: the seeded side loses 1/8 max HP each turn and the
/// planter's side gains it; a first seed lands with "was seeded!".
#[test]
fn leech_seed_drains_between_sides() {
    let d = dex();
    let c = chart();
    // BULBASAUR plants it with LEECH_SEED (EFFECT_LEECH_SEED).
    let party = vec![Mon::new(&d, "BULBASAUR", 25, &["LEECH_SEED", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 9);
    b.player.hp = 10; // room to receive the drain
    let mut seeded = 0usize;
    let mut hits = 0usize;
    for seed in 0..30u32 {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "BULBASAUR", 25, &["LEECH_SEED"])], "PIDGEY", 24, seed);
        b.player.hp = 10;
        b.enemy_status = StatusCondition::Sleep(3); // no counterattack
        let enemy_before = b.enemy.hp;
        let player_before = b.player.hp;
        let steps = b.plan_turn(&d, &c, "LEECH_SEED");
        if steps
            .iter()
            .any(|s| matches!(s, Step::SeedPlant { .. }))
        {
            seeded += 1;
            assert!(b.enemy_seeded, "victim seeded");
            // The planting turn drains at end of turn (victim = enemy).
            if let Some(dr) = steps.iter().find_map(|s| match s {
                Step::SeedDrain { damage, .. } => Some(*damage),
                _ => None,
            }) {
                hits += 1;
                assert_eq!(enemy_before - b.enemy.hp, dr, "victim loses 1/8");
                assert_eq!(b.player.hp - player_before, dr, "planter gains 1/8");
            }
            if seeded > 4 {
                break;
            }
        }
    }
    assert!(seeded > 0, "seed lands within the seeds tested");
    assert!(hits > 0, "drain happens on the planting turn");
}

/// Gen3 rule: Grass types (IVYSAUR) are immune to LEECH_SEED.
#[test]
fn leech_seed_ignores_grass() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "BULBASAUR", 25, &["LEECH_SEED"])];
    let mut b = Battle::new(&d, party, "IVYSAUR", 24, 9);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_lock_enemy=2;
    let steps = b.plan_turn(&d, &c, "LEECH_SEED");
    assert!(!b.enemy_seeded, "grass victim not seeded");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowTextPage(t,_) if t=="It doesn't affect")),
        "immune message"
    );
}

/// TRAP (WRAP class): binds 3-6 turns, draining 1/16 max HP per turn;
/// the counter decrements and the victim is freed at zero.
#[test]
fn trap_binds_and_drains() {
    let d = dex();
    let c = chart();
    let mut landed = None;
    for seed in 0..40u32 {
        let party = vec![Mon::new(&d, "HYPNO", 30, &["WRAP", "TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 24, seed);
        b.enemy.hp = 1000;
        b.enemy.max_hp = 1000;
        b.enemy_status = StatusCondition::Sleep(2);
        let steps = b.plan_turn(&d, &c, "WRAP");
        if !steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("trapped")))
        {
            continue;
        }
        assert!(b.enemy_trapped > 0, "bound turns set");
        let before = b.enemy.hp;
        let steps2 = b.plan_turn(&d, &c, "GROWL");
        let drained = steps2.iter().find_map(|s| match s {
            Step::Chip { is_player: false, damage, .. } => Some(*damage),
            _ => None,
        });
        assert_eq!(drained, Some((b.enemy.max_hp / 16).max(1)), "1/16 drain");
        assert_eq!(b.enemy.hp, before - drained.unwrap(), "hp reduced");
        landed = Some(seed);
        break;
    }
    assert!(landed.is_some(), "WRAP lands within the seeds tested");
}

#[test]
fn leech_seed_cast_single_rng_and_native_failure_priority() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for seed in 0..32 {
        let make=|| {
            let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["LEECH_SEED"])],"SNORLAX",30,seed);
            b.player.speed=200;b.enemy.speed=100;b.player.ability=Some("HUSTLE".into());b.enemy.ability=None;
            b.enemy_stages.evasion=6;b.enemy.moves=vec![("SPLASH".into(),20)];b.enemy_status=StatusCondition::Sleep(3);b
        };
        let mut blocked=make();blocked.enemy_sub=20;blocked.player_lock_enemy=2;
        let steps=blocked.plan_turn(&d,&c,"LEECH_SEED");let calls=blocked.rng.calls();
        assert!(!blocked.enemy_seeded);assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="But it failed!")));
        let mut predicted=blocked.rng.clone();let hit=predicted.next(100)<29;
        for kind in 0..3 {
            let mut b=make();b.enemy_seeded=kind==2;
            if kind==1 || kind==2 {b.enemy.type_ids=vec![d.type_id("TYPE_GRASS").unwrap()];}
            let steps=b.plan_turn(&d,&c,"LEECH_SEED");
            assert_eq!(b.rng.calls(),calls+1,"accuracy is checked before repeat/Grass gates");
            assert_eq!(b.enemy_seeded,(hit && kind==0) || kind==2);
            assert_eq!(b.player.moves[0].1,d.move_("LEECH_SEED").unwrap().pp-1);
            if !hit || kind==2 {assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(head,tail) if head.ends_with("evaded") && tail=="the attack!")));}
            else if kind==1 {assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(head,_) if head=="It doesn't affect")));}
            else {assert!(steps.iter().any(|s|matches!(s,Step::SeedPlant {..})));}
        }
        saw_hit|=hit;saw_miss|=!hit;
    }
    assert!(saw_hit && saw_miss);
    for player in [false,true] {for sub in [false,true] {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"LEECH_SEED"} else {"PROTECT"}])];
        let mut b=Battle::new(&d,party,"SNORLAX",30,5);
        b.player.speed=200;b.enemy.speed=100;
        b.enemy.moves=vec![(if player {"PROTECT"} else {"LEECH_SEED"}.into(),5)];
        if sub {if player {b.enemy_sub=20;} else {b.player_sub=20;}}
        let steps=b.plan_turn(&d,&c,if player {"LEECH_SEED"} else {"PROTECT"});
        assert!(!b.player_seeded && !b.enemy_seeded);
        assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(head,tail) if (sub && tail=="protected itself!") || (!sub && head.ends_with("evaded") && tail=="the attack!"))),"protected substitute follows resultmessage; plain protect follows seed table");
    }}
}

/// PRESENT (random 40/80/120 or heal-1/4), NIGHTMARE (1/4 max drain
/// while sleeping) and TELEPORT (wild escape).
#[test]
fn present_nightmare_teleport() {
    let d = dex();
    let c = chart();
    // PRESENT: across 60 seeds we see damage (40/80/120 power class) and
    // occasionally a heal; the heal only happens below full HP.
    let mut damages = std::collections::BTreeSet::new();
    let mut heals = 0usize;
    for seed in 0..60u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["PRESENT"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 400;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "PRESENT");
        let dmg = steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == "PRESENT" => Some(*damage),
            _ => None,
        }).unwrap_or(0);
        if dmg > 0 {
            damages.insert(dmg);
        } else if b.enemy.hp > 400 {
            heals += 1;
        }
    }
    assert!(damages.len() >= 2, "present varies its power: {damages:?}");
    assert!(heals > 0, "present heals eventually ({heals}/60)");
    // NIGHTMARE: sleeping target loses 1/4 max per turn.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["NIGHTMARE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "NIGHTMARE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.ends_with("fell into a NIGHTMARE!"))), "nightmare set");
    let hp1 = b.enemy.hp;
    let steps = b.plan_turn(&d, &c, "NIGHTMARE");
    assert!(
        steps
            .iter()
            .any(|st| matches!(st, Step::ShowText(t) if t.ends_with("is locked\nin a NIGHTMARE!"))),
        "STRINGID_PKMNLOCKEDINNIGHTMARE on the tick"
    );
    let drop = hp1 - b.enemy.hp;
    assert_eq!(drop as u32, (b.enemy.max_hp / 4) as u32, "1/4 max drained");
    // And it fails against an awake target.
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.player.speed = 200;
    let steps = b2.plan_turn(&d, &c, "NIGHTMARE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "awake fails");
    // Original BattleScript_EffectTeleport writes outcome5.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TELEPORT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "TELEPORT");
    assert!(steps.iter().any(|st| matches!(st, Step::End(BattleOutcome::PlayerTeleported))), "wild teleport outcome5");
}

/// REFRESH (cure own poison/burn/paralysis), INGRAIN (1/16 max at
/// turn end) and SLEEP_TALK (asleep-only random other move).
#[test]
fn refresh_ingrain_sleeptalk() {
    let d = dex();
    let c = chart();
    // REFRESH: burn is cured; clean mon fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["REFRESH"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_status = StatusCondition::Burn;
    let steps = b.plan_turn(&d, &c, "REFRESH");
    assert!(matches!(b.player_status, StatusCondition::None), "burn cleared");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t)
        if t == "SNORLAX's status\nreturned to normal!")), "refresh text");
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3);
    let steps = b2.plan_turn(&d, &c, "REFRESH");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "clean fails");
    // INGRAIN: 1/16 recover each turn.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["INGRAIN", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.plan_turn(&d, &c, "INGRAIN");
    assert!(b.player_ingrain, "rooted");
    b.player.hp = (b.player.max_hp / 2).max(1);
    let before = b.player.hp;
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player.hp as u32 - before as u32, (b.player.max_hp / 16) as u32, "ingrain recover");
    // SLEEP_TALK: asleep uses a random other move; awake fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SLEEP_TALK", "TACKLE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_status = StatusCondition::Sleep(2);
    let steps = b.plan_turn(&d, &c, "SLEEP_TALK");
    assert!(steps.iter().any(|st| matches!(st, Step::Attack { damage, .. } if *damage > 0)), "asleep talks through");
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3);
    let steps = b2.plan_turn(&d, &c, "SLEEP_TALK");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "awake fails");
}

/// PERISH_SONG: both sides faint after three turns (SOUNDPROOF sides
/// are exempt; counting starts at the next turn end).
#[test]
fn perish_song_countdown() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PERISH_SONG", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "PERISH_SONG");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "All affected POKéMON will\nfaint in three turns!")), "song text");
    assert_eq!((b.player_perish, b.enemy_perish), (3, 3), "native3 displayed then stored2; encoded2+1");
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!((b.player_perish, b.enemy_perish), (2, 2), "native2 displayed then stored1; encoded1+1");
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!((b.player_perish,b.enemy_perish),(1,1),"native1 displayed; active native0 must survive until next end-pass");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    // At zero both sides faint: the enemy dies (Won) and the player is
    // dragged to 0 with the faint step.
    assert_eq!(b.enemy.hp, 0, "enemy perished");
    assert!(steps.iter().any(|st| matches!(st, Step::Faint { enemy_fainted: true })), "faint step");
    // SOUNDPROOF side: a soundproof enemy is not sung to.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PERISH_SONG"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.enemy.ability = Some("SOUNDPROOF".into());
    b.plan_turn(&d, &c, "PERISH_SONG");
    assert_eq!(b.enemy_perish, 0, "soundproof skips the enemy");
}

/// UPROAR (3-turn self-lock) and RAGE (each hit taken raises Attack).
#[test]
fn uproar_and_rage() {
    let d = dex();
    let c = chart();
    // UPROAR: set, then a selected TACKLE gets replaced by UPROAR while
    // the lock ticks (3 -> 2).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["UPROAR", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "UPROAR");
    assert!(
        steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "SNORLAX caused an UPROAR!")),
        "STRINGID_PKMNCAUSEDUPROAR"
    );
    // STATUS2_UPROAR_TURN((Random() & 3) + 2) is 2..5 (battle_script_commands
    // .c:2445), and ENDTURN_UPROAR burns one off at the turn's end.
    let set = b.player_uproar;
    assert!((1..=4).contains(&set), "2..5 minus the end-turn tick: {set}");
    let steps = b.plan_turn(&d, &c, "TACKLE");
    // The forced shout still plays; the enemy loses HP to the damage.
    assert!(steps.iter().any(|st| matches!(st, Step::Attack { move_name, .. } if move_name == "UPROAR")), "forced uproar");
    assert_eq!(b.player_uproar, set - 1, "one more tick");
    // RAGE: the player is hit and its Attack rises one stage.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["RAGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200; // rage first, then the enemy's hit lands
    b.plan_turn(&d, &c, "RAGE");
    assert!(b.player_rage, "raged");
    assert_eq!(b.player_stages.attack, 1, "attack rose after the hit");
}

#[test]
fn single_bide_skips_residuals_but_tracks_second_liquid_ooze_update() {
    let d=dex();
    for player in [true,false] {for kind in 0..10 {
        let party=vec![Mon::new(&d,"WOBBUFFET",30,&["BIDE"])];
        let mut b=Battle::new(&d,party,"SNORLAX",30,7);
        b.player.hp=2000;b.player.max_hp=2000;b.enemy.hp=2000;b.enemy.max_hp=2000;
        b.player.ability=None;b.enemy.ability=None;b.bide_phase=1;b.enemy_bide_phase=1;
        b.bide_stored=if player {37} else {13};b.enemy_bide_stored=if player {13} else {37};
        b.player_sub=1;b.enemy_sub=1;let mut steps=Vec::new();
        match kind {
            0|1|2=>{
                let status=if kind==1 {StatusCondition::Burn} else {StatusCondition::Poison};
                if player {b.player_status=status;if kind==2 {b.player_toxic_turns=3;}}
                else {b.enemy_status=status;if kind==2 {b.enemy_toxic_turns=3;}}
                b.ent_poison_burn(player,&mut steps);
            }
            3=>{if player {b.player_cursed=true;} else {b.enemy_cursed=true;}b.ent_curse(player,&mut steps);}
            4=>{if player {b.player_trapped=3;} else {b.enemy_trapped=3;}b.ent_wrap(player,&mut steps);}
            5|6=>{b.weather=if kind==5 {3} else {4};b.ent_weather_chip(&d,player,&mut steps);}
            7|8=>{if player {b.player_seeded=true;if kind==8 {b.player.ability=Some("LIQUID_OOZE".into());}}
                else {b.enemy_seeded=true;if kind==8 {b.enemy.ability=Some("LIQUID_OOZE".into());}}
                b.ent_leech_seed(player,&mut steps);}
            _=>{if player {b.player_status=StatusCondition::Sleep(2);b.player_nightmare=true;}
                else {b.enemy_status=StatusCondition::Sleep(2);b.enemy_nightmare=true;}b.ent_nightmares(player,&mut steps);}
        }
        assert!((if player {b.player.hp} else {b.enemy.hp})<2000);
        assert_eq!(if player {b.bide_stored} else {b.enemy_bide_stored},37,"{player}/{kind}");
        assert_eq!(if player {b.enemy_bide_stored} else {b.bide_stored},if kind==8 {263} else {13});
    }}
}

/// The compatibility planner must preserve Tri Attack's three-way choice
/// and Poison Fang's badly-poisoned counter as well as actual-input flow.
#[test]
fn tri_attack_and_poison_fang_secondaries() {
    let d = dex();
    let c = chart();
    let mut statuses = [false; 3];
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TRI_ATTACK"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.plan_turn(&d, &c, "TRI_ATTACK");
        match b.enemy_status {
            StatusCondition::Burn => statuses[0] = true,
            StatusCondition::Freeze => statuses[1] = true,
            StatusCondition::Paralysis => statuses[2] = true,
            _ => {},
        }
        if statuses.iter().all(|seen| *seen) { break; }
    }
    assert_eq!(statuses, [true; 3]);
    let mut poisons = false;
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["POISON_FANG"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.plan_turn(&d, &c, "POISON_FANG");
        if matches!(b.enemy_status, StatusCondition::Poison) {
            assert!(b.enemy_toxic_turns > 0, "Poison Fang inflicts escalating toxic poison");
            poisons = true;
            break;
        }
    }
    assert!(poisons, "POISON_FANG poison triggers in some grain");
}

/// M355: NATURE_POWER becomes the terrain's move (STUN_SPORE on
/// grass, SURF over water) and SECRET_POWER's secondary rides the
/// terrain (poison on grass, paralysis on plain ground).
#[test]
fn nature_power_and_secret_power_follow_terrain() {
    let d = dex();
    let c = chart();
    // Grass (the default): NATURE POWER turns into STUN_SPORE.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["NATURE_POWER"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 3);
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    let steps = b.plan_turn(&d, &c, "NATURE_POWER");
    assert!(
        steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "NATURE POWER turned into STUN_SPORE!")),
        "grass terrain calls STUN_SPORE"
    );
    // Water: NATURE POWER becomes SURF and connects.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["NATURE_POWER"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 3);
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    b.terrain = firered_data::battle::TERRAIN_WATER;
    let steps = b.plan_turn(&d, &c, "NATURE_POWER");
    assert!(
        steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "NATURE POWER turned into SURF!")),
        "water terrain calls SURF"
    );
    assert!(
        steps.iter().any(|st| matches!(st, Step::Attack { move_name, damage, .. } if move_name == "SURF" && *damage > 0)),
        "the called SURF connects"
    );
    assert_eq!(b.player.moves[0].1, d.move_("NATURE_POWER").unwrap().pp - 1, "the actual selected caller slot pays once");
    assert_eq!(b.player_last_move.as_deref(), Some("NATURE_POWER"), "MoveEnd preserves native ChosenMove separately from CurrentMove SURF");
    // SECRET_POWER poisons on grass (30% chance) in some grain.
    let mut poisoned = false;
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["SECRET_POWER"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.plan_turn(&d, &c, "SECRET_POWER");
        if matches!(b.enemy_status, StatusCondition::Poison) {
            poisoned = true;
            break;
        }
    }
    assert!(poisoned, "grass SECRET_POWER poisons in some grain");
    // On plain ground it paralyzes instead.
    let mut paralyzed = false;
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["SECRET_POWER"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.terrain = firered_data::battle::TERRAIN_PLAIN;
        b.plan_turn(&d, &c, "SECRET_POWER");
        if matches!(b.enemy_status, StatusCondition::Paralysis) {
            paralyzed = true;
            break;
        }
    }
    assert!(paralyzed, "plain SECRET_POWER paralyzes in some grain");
}

/// M355: CAMOUFLAGE grants the terrain's type (grass by default,
/// rock in caves) and fails when the user already has it.
#[test]
fn camouflage_matches_terrain_type() {
    let d = dex();
    let c = chart();
    let grass = d.type_id("TYPE_GRASS").unwrap_or(0);
    let rock = d.type_id("TYPE_ROCK").unwrap_or(0);
    let normal = d.type_id("TYPE_NORMAL").unwrap_or(0);
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CAMOUFLAGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.plan_turn(&d, &c, "CAMOUFLAGE");
    assert_eq!(b.player.type_ids, vec![grass], "grass terrain type");
    // Cave: rock.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CAMOUFLAGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.terrain = firered_data::battle::TERRAIN_CAVE;
    b.plan_turn(&d, &c, "CAMOUFLAGE");
    assert_eq!(b.player.type_ids, vec![rock], "cave terrain type");
    // Already that type: fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CAMOUFLAGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.terrain = firered_data::battle::TERRAIN_PLAIN;
    b.player.type_ids = vec![normal];
    let steps = b.plan_turn(&d, &c, "CAMOUFLAGE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "no redundant type change");
    assert_eq!(b.player.type_ids, vec![normal], "type untouched");
}

/// M1075: a weather move fails when its own weather is already up
/// (`Cmd_setrain`/`setsunny`/`setsandstorm`/`sethail`,
/// battle_script_commands.c:6427-6442 / :6894-6909 / :7202-7216 /
/// :7990-8005) — the *timer* is not reset either; a different weather
/// still replaces it.
#[test]
fn a_weather_move_fails_on_its_own_weather() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "PIKACHU", 30, &["RAIN_DANCE", "SUNNY_DAY"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 3);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.weather = 1;
    b.weather_turns = 3;
    b.weather_permanent = false;
    let steps = b.plan_turn(&d, &c, "RAIN_DANCE");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
        "rain on rain fails"
    );
    assert_eq!(b.weather, 1, "still raining");
    // End-turn tick only: a reset would have armed five fresh turns.
    assert_eq!(b.weather_turns, 2, "the timer was not reset");
    // A *different* weather is a legal replacement.
    let steps2 = b.plan_turn(&d, &c, "SUNNY_DAY");
    assert_eq!(b.weather, 2, "sun replaced the rain");
    assert_eq!(b.weather_turns, 4, "five armed, one spent");
    assert!(
        steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The sunlight turned harsh!")),
        "the sun line shows"
    );
}

/// M1075: SAND_VEIL's bearer takes no sandstorm chip
/// (`Cmd_weatherdamage`'s `ability != ABILITY_SAND_VEIL` arm,
/// battle_script_commands.c:7225) — including a bearer the types would
/// otherwise bill.
#[test]
fn sand_veil_shrugs_off_the_sandstorm() {
    let d = dex();
    let c = chart();
    let run = |ability: Option<&str>| -> i32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "GEODUDE", 30, 5);
        b.player.ability = ability.map(|s| s.to_string());
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.weather = 3;
        b.weather_turns = 5;
        b.weather_permanent = false;
        let before = b.player.hp as i32;
        b.plan_turn(&d, &c, "TACKLE");
        before - b.player.hp as i32
    };
    let billed = run(None);
    assert!(billed > 0, "the plain mon is buffeted ({billed})");
    assert_eq!(run(Some("SAND_VEIL")), 0, "SAND_VEIL shrugs it off");
}

/// Recoil is tracked; ordinary poison residual uses SKIP_DMG_TRACK.
#[test]
fn bide_banks_recoil_but_skips_poison_residual() {
    let d = dex();
    let c = chart();
    let board = |seed: u32| {
        let party = vec![Mon::new(&d, "WOBBUFFET", 30, &["BIDE", "TAKE_DOWN"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 30, seed);
        b.player.hp = 2000;
        b.player.max_hp = 2000;
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.player.speed = 200;
        b.enemy.moves = vec![("SPLASH".into(), 40)];
        b
    };
    // Recoil: a live BIDE (set directly — the lock itself would force the
    // charging move) and the user's own TAKE_DOWN.  The foe only SPLASHes,
    // so the 1/4 recoil is the turn's whole HP loss.
    let mut b = board(4);
    b.bide_phase = 1;
    let hp_before = b.player.hp;
    b.plan_turn(&d, &c, "TAKE_DOWN");
    let recoil = hp_before - b.player.hp;
    assert!(recoil > 0, "TAKE_DOWN's recoil bit");
    assert_eq!(b.bide_stored, recoil as u32, "the recoil is banked");
    // Residual: the poisoned bider's end-of-turn bite lands in the same
    // turn it arms the counter.
    let mut b2 = board(4);
    b2.player_status = StatusCondition::Poison;
    b2.plan_turn(&d, &c, "BIDE");
    assert_eq!(b2.player.hp,1750,"the poison still damages HP");
    assert_eq!(b2.bide_phase, 2, "armed, then the end-of-turn tick");
    assert_eq!(b2.bide_stored, 0, "the poison bite is skipped");
    // Control: the same bite with no BIDE live banks nothing.
    let mut b3 = board(4);
    b3.player_status = StatusCondition::Poison;
    b3.plan_turn(&d, &c, "TAKE_DOWN");
    assert_eq!(b3.bide_phase, 0);
    assert_eq!(b3.bide_stored, 0, "no bide, no counter");
}

/// All three sunlight heals share recoverbasedonsunlight (:8478):
/// clear=maxHP/2, sun=20*maxHP/30, other effective weather=maxHP/4.
#[test]
fn moonlight_weather_scaling() {
    let d = dex();
    let c = chart();
    let run = |weather: u8| {
        let party = vec![Mon::new(&d, "UMBREON", 30, &["MOONLIGHT"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, 3);
        b.enemy_status = StatusCondition::Sleep(3);
        b.weather = weather;
        b.weather_turns = 5;
        b.player.hp = 10;
        b.plan_turn(&d, &c, "MOONLIGHT");
        (b.player.hp - 10, b.player.max_hp)
    };
    let (rain, rain_max) = run(1);
    let (sun, sun_max) = run(2);
    let (none, none_max) = run(0);
    assert_eq!(none, none_max / 2, "original clear-weather integer recovery");
    assert_eq!(sun, (20 * u32::from(sun_max) / 30) as u16, "original sun integer recovery");
    assert_eq!(rain, rain_max / 4, "original rain integer recovery");
}

/// THUNDER accuracy by weather: perfect in rain, 50% in sun, base
/// 70 otherwise — over many seeds, rain never misses.
#[test]
fn thunder_weather_accuracy() {
    let d = dex();
    let c = chart();
    let mut rain_misses = 0usize;
    let mut sun_misses = 0usize;
    for seed in 0..40u32 {
        let party = vec![Mon::new(&d, "PIKACHU", 30, &["RAIN_DANCE", "THUNDER"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        b.enemy_status = StatusCondition::Sleep(3);
        b.plan_turn(&d, &c, "RAIN_DANCE");
        let steps = b.plan_turn(&d, &c, "THUNDER");
        if steps.iter().any(|s| matches!(s, Step::Attack { move_name, missed, .. } if move_name == "THUNDER" && *missed)) {
            rain_misses += 1;
        }
        let party2 = vec![Mon::new(&d, "PIKACHU", 30, &["SUNNY_DAY", "THUNDER"])];
        let mut b2 = Battle::new(&d, party2, "SNORLAX", 40, seed);
        b2.enemy.hp = 2000;
        b2.enemy.max_hp = 2000;
        b2.enemy_status = StatusCondition::Sleep(3);
        b2.plan_turn(&d, &c, "SUNNY_DAY");
        let steps2 = b2.plan_turn(&d, &c, "THUNDER");
        if steps2.iter().any(|s| matches!(s, Step::Attack { move_name, missed, .. } if move_name == "THUNDER" && *missed)) {
            sun_misses += 1;
        }
    }
    assert_eq!(rain_misses, 0, "thunder always hits in rain");
    assert!(sun_misses > 0, "thunder can miss in sun");
}

#[test]
fn weather_rain_and_sandstorm() {
    let d = dex();
    let c = chart();
    // Rain: water move boosted, fire halved.
    let party = vec![Mon::new(&d, "BLASTOISE", 30, &["RAIN_DANCE", "SURF", "FIRE_BLAST"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "RAIN_DANCE");
    assert_eq!(b.weather, 1, "rain set");
    assert_eq!(b.weather_turns, 4, "setting turn decrements");
    let steps = b.plan_turn(&d, &c, "SURF");
    let dmg = steps.iter().find_map(|s| match s {
        Step::Attack { move_name, damage, .. } if move_name == "SURF" => Some(*damage as u32),
        _ => None,
    });
    let steps_p = b.plan_turn(&d, &c, "FIRE_BLAST");
    let dmg_p = steps_p.iter().find_map(|s| match s {
        Step::Attack { move_name, damage, .. } if move_name == "FIRE_BLAST" => Some(*damage as u32),
        _ => None,
    });
    if let (Some(x), Some(y)) = (dmg, dmg_p) {
        assert!(x * 10 / 15 >= y.max(1), "water boosted over fire (w{x} f{y})");
    }
    // Sandstorm chips a PIKACHU but not a GROWLITHE? — use CLEFAIRY vs
    // a rock type: leftover drain steps appear for the victim.
    let party2 = vec![Mon::new(&d, "GRAVELER", 30, &["SANDSTORM"])];
    let mut b2 = Battle::new(&d, party2, "CLEFAIRY", 25, 8);
    b2.enemy.hp = 300;
    b2.enemy.max_hp = 300;
    b2.enemy_status = StatusCondition::Sleep(3);
    let player_hp = b2.player.hp;
    let steps2 = b2.plan_turn(&d, &c, "SANDSTORM");
    assert_eq!(b2.weather, 3);
    let chipped = steps2
        .iter()
        .find_map(|s| match s {
            Step::Chip { is_player: false, damage, text } => Some((*damage, text.clone())),
            _ => None,
        })
        .expect("sandstorm chips the victim on setup turn");
    // STRINGID_PKMNBUFFETEDBYSANDSTORM (this used to render as the seed's
    // "is felled by the seed!").
    assert!(
        chipped.1.starts_with("is buffeted by the sandstorm!"),
        "{:?}",
        chipped.1
    );
    assert!(b2.enemy.hp < 300, "victim hp lowered");
    // The player's GRAVELER is part ROCK: `Cmd_weatherdamage`'s type gate
    // (battle_script_commands.c:7227-7262) leaves it alone.
    assert_eq!(b2.player.hp, player_hp, "rock type is immune to sandstorm");
    assert!(
        !steps2.iter().any(|s| matches!(s, Step::Chip { is_player: true, .. })),
        "and gets no line either"
    );
}

/// `BattleScript_SideStatusWoreOff` / `BattleScript_SafeguardEnds`
/// (src/battle_util.c:505-590): the tick that tears a screen down prints
/// its line — the singles dropped all four in silence while the doubles
/// printed them.
#[test]
fn the_screens_announce_their_expiry() {
    let (d, c) = (dex(), chart());
    let mut b = test_battle(11);
    b.player_reflect = 1;
    b.enemy_safeguard = 1;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("Your REFLECT wore off!"))),
        "STRINGID_PKMNSXWOREOFF"
    );
    assert!(
        steps.iter().any(|s| matches!(
            s,
            Step::ShowText(t) if t.contains("The foe's party is no longer protected by SAFEGUARD!")
        )),
        "STRINGID_PKMNSAFEGUARDEXPIRED"
    );
    // The counters still tick down to zero and stay there.
    assert_eq!(b.player_reflect, 0);
    assert_eq!(b.enemy_safeguard, 0);
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        !steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("wore off!"))),
        "a torn-down screen does not announce itself twice"
    );
}

/// The field pass announces the weather it is in the middle of and gives it
/// its own farewell (battle_util.c:624-700, `gRainContinuesStringIds` /
/// `gSandstormHailEndStringIds`): the port used to print one generic
/// "The weather cleared out!".
#[test]
fn the_field_pass_announces_the_weather_each_turn() {
    let (d, c) = (dex(), chart());
    let mut b = test_battle(13);
    b.weather = 3;
    b.weather_turns = 3;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t == "The sandstorm rages.")),
        "the storm rages while it holds"
    );
    b.weather_turns = 1;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t == "The sandstorm subsided.")),
        "and says farewell in its own words"
    );
    assert_eq!(b.weather, 0, "and is gone");
}

/// Trainer mons are OT_ID_RANDOM_NO_SHINY (battle_main.c:1577) —
/// never shiny, whatever the seed or their IV-mixed personality.
#[test]
fn trainer_mons_are_never_shiny() {
    let d = dex();
    for seed in 0..200u32 {
        let party = vec![Mon::new(&d, "CHARMANDER", 20, &["SCRATCH"])];
        let foes = vec![
            Mon::new(&d, "PIDGEY", 10, &["TACKLE"]),
            Mon::new(&d, "RATTATA", 8, &["TACKLE"]),
        ];
        let b = Battle::new_trainer(&d, party, foes, "BUG CATCHER".into(), seed);
        assert!(!b.enemy.shiny, "lead shiny at seed {seed}");
        assert!(b.enemy_queue.iter().all(|m| !m.shiny), "queue shiny at seed {seed}");
    }
}

/// M881: `blit_bg` reads the terrain asset through its margin — at scroll
/// 0 the view is the asset's own middle (so those frames are unchanged),
/// and a shake scroll keeps to the margin instead of clamping.
#[test]
fn terrain_blit_uses_the_margin_then_clamps() {
    use firered_data::BattleTerrain;
    // Every asset is the 240-px view plus 16 px either side.
    for t in [
        BattleTerrain::Plain,
        BattleTerrain::Grass,
        BattleTerrain::Cave,
        BattleTerrain::Indoor1,
    ] {
        let img = t.image().unwrap();
        assert_eq!(img.margin(), 16, "{:?}", t);
        assert_eq!(img.width, 240 + 2 * img.margin());
        // The view's first pixel is the asset's column `margin`, not 0.
        let a = img.view_pixel(0, 0);
        let raw = &img.pixels[img.margin() * 4..img.margin() * 4 + 4];
        assert_eq!(a, [raw[0], raw[1], raw[2], raw[3]]);
        // …and the view's last column is the asset's `margin + 239`.
        let b = img.view_pixel(239, 0);
        let raw = &img.pixels[(img.margin() + 239) * 4..(img.margin() + 239) * 4 + 4];
        assert_eq!(b, [raw[0], raw[1], raw[2], raw[3]]);
    }
    let (margin, width) = (16i32, 272usize);
    // Scroll 0 reads the view itself, pixel for pixel.
    for x in [0i32, 1, 119, 239] {
        assert_eq!(terrain_column(margin, width, x, 0), (margin + x) as usize);
    }
    // The shake's whole range stays inside the margin — no clamping.
    for dx in -13..=13 {
        for x in [0i32, 239] {
            assert_eq!(terrain_column(margin, width, x, dx), (margin + x + dx) as usize);
        }
    }
    // Past the margin the art runs out and the read clamps to the edge.
    assert_eq!(terrain_column(margin, width, 0, -17), 0);
    assert_eq!(terrain_column(margin, width, 239, 17), width - 1);
}

/// M1034: the terrain's **vertical** scroll reaches the screen — the half
/// `AnimTask_ShakeBattleTerrain` walks (`gBattle_BG3_Y`) that M1027 pinned
/// as a number and nothing rendered. ROCK_TOMB's four `0,2,3,1` groups are
/// the fixture; the asset's new rows are what the shake has to show.
///
/// The assertion is on the *field's* pixels: the pixels a two-pixel scroll
/// can tell apart (the rows differ there), counted against the shifted and
/// the unshifted read of the same asset. The ROM's own frames of the same
/// beat differ from the port's by 9 994 px, all of them terrain
/// (`/tmp/m1027/sweep_after/report.json`: rom 37-40, bbox the whole field).
#[test]
fn the_terrain_field_rides_the_vertical_scroll() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["ROCK_TOMB"])];
    let mut b = Battle::new(&d, party, "SQUIRTLE", 5, 3);
    b.phase = BattlePhase::Menu;
    b.sendout_t = None;
    // The cave screen, whose rows differ row to row (the count below is
    // large only because the art has structure everywhere).
    b.terrain = firered_data::BattleTerrain::Cave.id();
    assert!(b.start_move_anim("ROCK_TOMB", true, None), "the script exists");
    let img = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
    let (w, margin, vmargin) = (img.width, img.margin(), img.vmargin());
    // The blit's own read: screen `(x, y)` at scroll `dy`.
    let at = |x: i32, y: i32, dy: i32| {
        let row = (vmargin as i32 + y + dy).clamp(0, img.height as i32 - 1) as usize;
        (row * w + margin + x as usize) * 4
    };
    // Tick to the first frame whose vertical register is non-zero (the
    // task's opening toggle of the `0,2,3,1` group writes `-yOffset`).
    let fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    let mut idle = InputState::new();
    let mut ticked = None;
    for _ in 0..60 {
        let mut f = fb();
        b.draw(&mut f);
        let y = b.move_anim.as_ref().unwrap().terrain_y();
        if y != 0 {
            ticked = Some((f, y));
            break;
        }
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let (f, dy) = ticked.expect("the terrain shake reached gBattle_BG3_Y");
    assert_eq!(dy, -2, "…as the task's own toggle writes it");
    let mut shifted_only = 0usize;
    let mut unshifted_only = 0usize;
    let mut can_tell = 0usize;
    for y in 0..SCREEN_H as i32 {
        for x in 0..SCREEN_W as i32 {
            let a = at(x, y, dy);
            let u = at(x, y, 0);
            if img.pixels[a..a + 3] == img.pixels[u..u + 3] {
                continue; // this pixel cannot tell the two rows apart
            }
            can_tell += 1;
            let o = (y as usize * SCREEN_W as usize + x as usize) * 4;
            if f.data[o..o + 3] == img.pixels[a..a + 3] {
                shifted_only += 1;
            } else if f.data[o..o + 3] == img.pixels[u..u + 3] {
                unshifted_only += 1;
            }
        }
    }
    assert!(can_tell > 5_000, "the shift is visible at all ({can_tell} px)");
    // The chrome (both healthboxes, the mon pictures, the message box)
    // covers ~10% of those pixels, so the field itself is what has to
    // account for the rest: 11 878 / 13 199 = 90.0% measured, and the
    // unshifted read is left with almost nothing.
    assert!(
        shifted_only * 5 >= can_tell * 4,
        "the field shows the shifted rows ({shifted_only}/{can_tell})"
    );
    assert!(
        unshifted_only * 10 < can_tell,
        "…and not the rows it started on ({unshifted_only}/{can_tell})"
    );
}

/// M379: the battle background is the terrain screen composed from the
/// ROM's battle_terrain art, not a flat colour — and the terrain the
/// battle runs with picks the image.
#[test]
fn battle_background_follows_the_terrain() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    let mut fb = || {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0))
    };
    // Plain terrain (the default) paints the plain screen: the top 8 rows
    // are pure background (no panel or sprite reaches there).
    let plain = firered_data::BattleTerrain::Plain.image().unwrap();
    let cave = firered_data::BattleTerrain::Cave.image().unwrap();
    let top_rows = |f: &FrameBuffer, img: &firered_data::battle_gen::BattleTerrainImage| {
        (0..8usize)
            .flat_map(|y| (0..SCREEN_W as usize).map(move |x| (y, x)))
            .filter(|&(y, x)| {
                let i = (y * SCREEN_W as usize + x) * 4;
                f.data[i..i + 3] == img.view_pixel(x, y)[..3]
            })
            .count()
    };
    let mut f = fb();
    b.draw(&mut f);
    assert_eq!(top_rows(&f, plain), 8 * 240, "plain terrain background");
    assert!(
        top_rows(&f, cave) < 8 * 240 * 3 / 4,
        "a plain battle is not painted with the cave screen"
    );
    // A cave battle swaps the whole screen.
    b.terrain = firered_data::BattleTerrain::Cave.id();
    let mut f2 = fb();
    b.draw(&mut f2);
    assert_eq!(top_rows(&f2, cave), 8 * 240, "cave terrain background");
    assert!(
        top_rows(&f2, plain) < 8 * 240 * 3 / 4,
        "a cave battle is not painted with the plain screen"
    );
    assert!(plain.pixels != cave.pixels);
}

/// ItemUse consumes before handleballthrow discovers the trainer branch
/// (item_use.c:737; battle_scripts_2.s:116 finishes the selected action).
#[test]
fn trainer_battle_blocks_balls_after_consuming() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let joey = vec![Mon::new(&d, "RATTATA", 4, &["TACKLE"])];
    let mut b = Battle::new_trainer(&d, party, joey, "JOEY".into(), 5);
    b.bag.add("POKE_BALL", 1); // starter bag already holds 5
    b.use_item(&dex(), "POKE_BALL");
    assert_eq!(b.bag.count("POKE_BALL"), 5, "ItemUse consumed the blocked ball");
    assert!(b.trainer_ball.is_some(),"the actual trainer-block script owns the throw");
    assert_eq!(b.single_action_owner.pending().unwrap().kind,action_finished::Kind::Item);
}
