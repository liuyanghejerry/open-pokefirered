//! Ability effects regression tests.

use super::*;

#[test]
fn single_color_change_runs_after_survival_and_rejects_struggle() {
    let d=dex();let c=chart();
    for player in [true,false] {for hp in [1,4] {for name in ["BITE","STRUGGLE"] {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {name} else {"ENDURE"}])];
        let mut b=Battle::new(&d,party,"SNORLAX",30,5);b.ai_flags=0;
        b.enemy.moves=vec![(if player {"ENDURE"} else {name}.into(),20)];
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=100;actor.max_hp=160;
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=hp;target.ability=Some("COLOR_CHANGE".into());
        let original=target.type_ids.clone();let steps=b.plan_turn(&d,&c,if player {name} else {"ENDURE"});
        let cc=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("COLOR CHANGE")));
        assert_eq!(cc.is_some(),hp>1 && name!="STRUGGLE");
        let types=if player {&b.enemy.type_ids} else {&b.player.type_ids};
        let expected=if hp>1 && name!="STRUGGLE" {vec![d.type_id("TYPE_DARK").unwrap()]} else {original};assert_eq!(types,&expected);
        if let Some(cc)=cc {let survived=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("endured the hit"))).unwrap();assert!(survived<cc);}
    }}}
}

#[test]
fn single_recoil_actual_loss_tracking_and_immunity() {
    let d=dex();
    for player in [true,false] {for move_name in ["TAKE_DOWN","DOUBLE_EDGE","STRUGGLE","SCRATCH"] {for rock in [true,false] {for dealt in [0,1,3,4,12,100] {for hp in [0,1,100] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[move_name])],"PIDGEY",30,5);
        b.player.hp=hp;b.enemy.hp=hp;b.player_sub=10;b.enemy_sub=10;
        b.player.ability=rock.then(||"ROCK_HEAD".into());b.enemy.ability=b.player.ability.clone();
        b.player_took_phys=17;b.enemy_took_special=23;b.bide_phase=1;b.enemy_bide_phase=1;
        let mv=d.move_(move_name).unwrap();let mut steps=vec![];let rng=b.rng.clone();
        recoil_before_target_faint(&mut b,player,mv,dealt,&mut steps);
        let fires=hp>0 && move_name!="SCRATCH" && (!rock || move_name=="STRUGGLE");
        let chip=(dealt/if move_name=="DOUBLE_EDGE" {3} else {4}).max(1);
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},if fires {hp.saturating_sub(chip)} else {hp});
        assert_eq!(if player {b.bide_stored} else {b.enemy_bide_stored},if fires {u32::from(chip)} else {0});
        assert_eq!((b.player_took_phys,b.enemy_took_special),(17,23));
        assert_eq!(b.move_end_faints[usize::from(!player)],fires && chip>=hp);
        if fires {assert!(matches!(steps[0],Step::ShowText(_)));}
        assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
    }}}}}
}

#[test]
fn single_faint_specials_precede_rough_skin_without_duplicate_faints() {
    let d=dex();let c=chart();
    for player in [true,false] {for grudge in [true,false] {for destiny in [true,false] {for skin_lethal in [true,false] {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"SCRATCH"} else {"SPLASH"}]),Mon::new(&d,"SNORLAX",30,&["SPLASH"])];
        let foes=vec![Mon::new(&d,"PIDGEY",30,&[if player {"SPLASH"} else {"SCRATCH"}]),Mon::new(&d,"PIDGEY",30,&["SPLASH"])];
        let mut b=Battle::new_trainer(&d,party,foes,"TESTER".into(),5);b.ai_flags=0;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=if skin_lethal {1} else {100};actor.max_hp=160;
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=1;target.ability=Some("ROUGH_SKIN".into());
        if player {b.enemy_grudge=grudge;b.enemy_destiny=destiny;} else {b.player_grudge=grudge;b.player_destiny=destiny;}
        let steps=b.plan_turn(&d,&c,if player {"SCRATCH"} else {"SPLASH"});
        assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
        let target=steps.iter().position(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==player)).unwrap();
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==player)).count(),1);
        let actor=steps.iter().position(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted!=player));
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted!=player)).count(),usize::from(destiny || skin_lethal));
        let skin=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("rough skin")));
        assert_eq!(skin.is_some(),!destiny);if let Some(skin)=skin {assert!(target<skin);if skin_lethal {assert!(skin<actor.unwrap());}}
        if destiny {assert!(actor.unwrap()<target);}
        if grudge {let g=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("lost all its PP due to the GRUDGE"))).unwrap();assert!(g<target);if destiny {assert!(g<actor.unwrap());}}
    }}}}
}

#[test]
fn single_rough_skin_substitute_hit_pipeline_distinguishes_both_dolls() {
    let d=dex();let c=chart();
    for player in [true,false] {for target_sub in [true,false] {for actor_sub in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[if player {"SCRATCH"} else {"SPLASH"}])],"PIDGEY",30,5);
        b.enemy.moves=vec![(if player {"SPLASH"} else {"SCRATCH"}.into(),30)];b.ai_flags=0;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=50;actor.max_hp=160;
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=5000;target.max_hp=5000;target.ability=Some("ROUGH_SKIN".into());
        b.player_sub=if player {if actor_sub {10} else {0}} else if target_sub {1} else {0};
        b.enemy_sub=if player {if target_sub {1} else {0}} else if actor_sub {10} else {0};
        let steps=b.plan_turn(&d,&c,if player {"SCRATCH"} else {"SPLASH"});
        assert_eq!(if player {b.player.hp} else {b.enemy.hp},if target_sub {50} else {40});
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t) if t.contains("rough skin"))).count(),usize::from(!target_sub));
        assert_eq!(if player {b.enemy_sub} else {b.player_sub},0);
        assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
    }}}
}

#[test]
fn single_cute_charm_requires_living_target_before_draw() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SCRATCH"])],"PIDGEY",30,5);
    for player in [true,false] {for guard in 0..9 {for seed in 0..24 {
        b.player.hp=100;b.enemy.hp=100;b.player.ability=None;b.enemy.ability=None;b.player_love=0;b.enemy_love=0;
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.female=if guard==5 {None} else {Some(false)};
        if guard==3 {actor.hp=0;}if guard==6 {actor.ability=Some("OBLIVIOUS".into());}
        let target=if player {&mut b.enemy} else {&mut b.player};target.ability=Some("CUTE_CHARM".into());target.female=Some(guard!=7);
        if guard==4 {target.hp=0;}if guard==8 {if player {b.player_love=1;} else {b.enemy_love=1;}}
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
        let fires=if matches!(guard,1|2|3|4) {false} else {expected.next(3)==0 && !matches!(guard,5|6|7|8)};
        let mut steps=vec![];contact_status_after_hit(&mut b,&d,player,guard==2,guard!=1,&mut steps);
        assert_eq!(if player {b.player_love} else {b.enemy_love},u8::from(fires || guard==8));
        assert_eq!(steps.len(),usize::from(fires));assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}
}

#[test]
fn single_flinch_chance_preserves_native_boundaries_and_immunity_draws() {
    let d=dex();
    let seeds:Vec<_>=[0,1,29,30,31,59,60,61,99].into_iter().map(|r|
        (0..10000).find(|s|EncounterRng::new(*s).next(100)==r).unwrap()).collect();
    for player in [true,false] {for grace in [false,true] {for chance in [0,30,60,100] {
        for guard in 0..7 {for first in [true,false] {for &seed in &seeds {
            let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["HEADBUTT"])],"PIDGEY",30,5);
            b.last_player_first=if first {player} else {!player};
            let actor=if player {&mut b.player} else {&mut b.enemy};actor.ability=if grace {Some("SERENE_GRACE".into())} else {None};
            let target=if player {&mut b.enemy} else {&mut b.player};target.hp=if guard==3 {0} else {100};
            target.ability=match guard {1=>Some("SHIELD_DUST"),2=>Some("INNER_FOCUS"),_=>None}.map(str::to_string);
            if guard==4 {if player {b.enemy_flinched=true;} else {b.player_flinched=true;}}
            if guard==5 {b.player_safeguard=5;b.enemy_safeguard=5;}
            b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
            let percent=u32::from(chance)*if grace {2} else {1};let fires=expected.next(100)<=percent;
            let mut steps=vec![];if let Some(certain)=flinch_chance(&mut b,player,chance) {apply_flinch(&mut b,player,guard==6,certain,&mut steps);}
            assert_eq!(if player {b.enemy_flinched} else {b.player_flinched},guard==4 || (fires && first && matches!(guard,0|5)));
            assert_eq!(steps.len(),if fires && percent>=100 && guard==2 {1} else {0});
            assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
        }}}
    }}}
}

#[test]
fn single_fake_out_hit_pipeline_respects_survival_substitute_and_immunity() {
    let d=dex();let c=chart();
    for player in [true,false] {for guard in 0..6 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[if player {"FAKE_OUT"} else {"SPLASH"}])],"PIDGEY",30,5);
        b.enemy.moves=vec![(if player {"SPLASH"} else {"FAKE_OUT"}.into(),10)];
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];b.enemy.type_ids=b.player.type_ids.clone();
        let target=if player {&mut b.enemy} else {&mut b.player};
        target.ability=match guard {1=>Some("SHIELD_DUST"),2=>Some("INNER_FOCUS"),_=>None}.map(str::to_string);
        if guard==3 {if player {b.enemy_sub=1;} else {b.player_sub=1;}}
        if guard==4 {if player {b.enemy.hp=1;} else {b.player.hp=1;}}
        if guard==5 {let t=if player {&mut b.enemy} else {&mut b.player};t.type_ids=vec![d.type_id("TYPE_GHOST").unwrap()];}
        let steps=b.plan_turn(&d,&c,if player {"FAKE_OUT"} else {"SPLASH"});
        assert_eq!(if player {b.enemy_flinched} else {b.player_flinched},guard==0,"{player}/{guard}");
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,z) if z=="prevents flinching!")),guard==2);
        if guard==3 {assert_eq!(if player {b.enemy_sub} else {b.player_sub},0);}
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},9);
    }}
}

#[test]
fn single_fake_out_late_failure_keeps_pp_and_pressure_cost() {
    let d=dex();let c=chart();
    for player in [true,false] {for pressure in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&[if player {"FAKE_OUT"} else {"SPLASH"}])],"PIDGEY",30,5);
        b.enemy.moves=vec![(if player {"SPLASH"} else {"FAKE_OUT"}.into(),10)];
        b.player.ability=None;b.enemy.ability=None;b.player_first_turn=0;b.enemy_first_turn=0;
        b.player.hp=1000;b.player.max_hp=1000;b.enemy.hp=1000;b.enemy.max_hp=1000;
        if pressure {let target=if player {&mut b.enemy} else {&mut b.player};target.ability=Some("PRESSURE".into());}
        let steps=b.plan_turn(&d,&c,if player {"FAKE_OUT"} else {"SPLASH"});
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},if pressure {8} else {9});
        assert_eq!(b.player.hp,1000);assert_eq!(b.enemy.hp,1000);
        assert_eq!(if player {b.player_last_move.as_deref()} else {b.enemy_last_move.as_deref()},Some("FAKE_OUT"));
        assert_eq!(if player {b.player_last_printed_move.as_deref()} else {b.enemy_last_printed_move.as_deref()},Some("FAKE_OUT"));
        if player {assert_eq!(b.party[0].moves[0].1,if pressure {8} else {9});}
        assert!(!b.player_flinched && !b.enemy_flinched);
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="But it failed!")));
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="FAKE_OUT")));
    }}
}

/// The ROM fixture's first four actions spend PP on turns one and three.
#[test]
fn truant_acts_every_other_turn() {
    let d = dex();
    let c = chart();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SLAKING", 40, &["SPLASH"])], "MAGIKARP", 40, 9);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.player.moves[0].1 = 40;
    for (turn, pp) in [39, 39, 38, 38].into_iter().enumerate() {
        let steps = b.plan_turn(&d, &c, "SPLASH");
        assert_eq!(b.player.moves[0].1, pp, "turn {}", turn + 1);
        assert_eq!(b.player_truant, turn % 2 == 0);
        assert_eq!(steps.iter().any(|s| matches!(s, Step::Immobile { is_player: true, reason: "is loafing around" })), turn % 2 == 1);
    }
}

/// WONDER_GUARD: only super effective strikes land.
#[test]
fn wonder_guard_sheds_nonsupereffective() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 50, &["SCRATCH"])]; // NORMAL move
    let mut b = Battle::new(&d, party, "SHEDINJA", 50, 5);
    assert_eq!(b.enemy.ability.as_deref(), Some("WONDER_GUARD"));
    b.player.level = 50;
    b.player.attack = 300;
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    let blocked = steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("super effective")));
    assert!(blocked, "scratching a Shedinja must be blocked");
    assert_eq!(b.enemy.hp, b.enemy.max_hp, "no damage landed");
}

/// PRESSURE: every move aimed at the holder costs 2 PP.
#[test]
fn pressure_doubles_pp_cost() {
    let mut b = test_battle(11);
    b.enemy.ability = Some("PRESSURE".into());
    b.enemy.speed = 0; // player acts first
    b.player.speed = 999;
    b.enemy.max_hp = 60000;
    b.enemy.hp = 60000;
    let pp_before = b.player.moves[0].1;
    b.plan_turn(&dex(), &chart(), "SLASH");
    let (_, pp) = b.player.moves[0];
    assert_eq!(pp, pp_before - 2, "PRESSURE doubles the cost");
}

/// ROUGH_SKIN: every contact hit costs the attacker maxHP/16 (min 1).
#[test]
fn rough_skin_hurts_contact_attackers() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 20, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "DITTO", 20, 5);
    b.enemy.ability = Some("ROUGH_SKIN".into());
    b.enemy.max_hp = 60000;
    b.enemy.hp = 60000;
    let before = b.player.hp;
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    assert!(b.player.hp < before, "attacker lost HP to rough skin");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("rough skin"))));
}

/// WATER_ABSORB: the water strike heals the defender 1/4 max HP.
#[test]
fn water_absorb_heals_quarter() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 30, &["WATER_GUN"])];
    let mut b = Battle::new(&d, party, "LAPRAS", 30, 5);
    b.enemy.ability = Some("WATER_ABSORB".into());
    b.enemy.hp = b.enemy.max_hp / 2;
    let half = b.enemy.hp;
    let _steps = b.plan_turn(&d, &c, "WATER_GUN");
    assert!(b.enemy.hp > half, "absorbed heal: {} -> {}", half, b.enemy.hp);
    assert_eq!(b.enemy.hp, half + (b.enemy.max_hp / 4).max(1));
}

/// CLEAR_BODY / WHITE_SMOKE refuse every stat drop, HYPER_CUTTER only the
/// Attack one, KEEN_EYE only the Accuracy one
/// (battle_script_commands.c:6705-6751) — GROWL and SAND_ATTACK are the
/// two probes.
#[test]
fn stat_drop_abilities_guard_their_stats() {
    let d = dex();
    let c = chart();
    let probe = |move_name: &str, ability: Option<&str>| -> (i8, bool) {
        let (b, steps) = ability_run(
            &d, &c, "CHARMANDER", &[move_name], "RATTATA", move_name, 3,
            &|b| {
                b.enemy.ability = ability.map(String::from);
                b.enemy.max_hp = 400;
                b.enemy.hp = 400;
                b.player.speed = 999;
            },
        );
        let guarded = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("prevents")));
        let stage = if move_name == "GROWL" {
            b.enemy_stages.attack
        } else {
            b.enemy_stages.accuracy
        };
        (stage, guarded)
    };
    // Control: the drops land on a plain RATTATA.
    assert_eq!(probe("GROWL", None).0, -1, "control: GROWL lowers ATTACK");
    assert_eq!(probe("SAND_ATTACK", None).0, -1, "control: SAND_ATTACK lowers ACCURACY");
    // CLEAR_BODY / WHITE_SMOKE: no drop at all, with the guard line.
    for ability in ["CLEAR_BODY", "WHITE_SMOKE"] {
        let (stage, msg) = probe("GROWL", Some(ability));
        assert_eq!(stage, 0, "{ability} refuses the ATTACK drop");
        assert!(msg, "{ability} prints its guard line");
    }
    // HYPER_CUTTER guards ATTACK only, KEEN_EYE ACCURACY only.
    assert_eq!(probe("GROWL", Some("HYPER_CUTTER")).0, 0, "HYPER_CUTTER holds ATTACK");
    assert_eq!(probe("SAND_ATTACK", Some("HYPER_CUTTER")).0, -1, "...but not ACCURACY");
    assert_eq!(probe("SAND_ATTACK", Some("KEEN_EYE")).0, 0, "KEEN_EYE holds ACCURACY");
    assert_eq!(probe("GROWL", Some("KEEN_EYE")).0, -1, "...but not ATTACK");
}

/// BATTLE_ARMOR / SHELL_ARMOR: `gCritMultiplier` stays 1
/// (battle_script_commands.c:1196). The seed that crits against a plain
/// foe is replayed against an armored one and must not crit.
#[test]
fn armor_abilities_forbid_crits() {
    let d = dex();
    let c = chart();
    let crits = |ability: Option<&str>, seed: u32| -> bool {
        let (_, steps) = ability_run(&d, &c, "CHARMANDER", &["SLASH"], "RATTATA", "SLASH", seed, &|b| {
            b.enemy.ability = ability.map(String::from);
            b.enemy.max_hp = 400;
            b.enemy.hp = 400;
            b.player.speed = 999;
        });
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t == "A critical hit!"))
    };
    let crit_seed = (0..120).find(|&s| crits(None, s));
    let seed = crit_seed.expect("control: SLASH crits within 120 seeds");
    for ability in ["SHELL_ARMOR", "BATTLE_ARMOR"] {
        assert!(
            !crits(Some(ability), seed),
            "{ability} must suppress the crit that seed {seed} produces"
        );
    }
}

/// ROCK_HEAD: the recoil move costs the user nothing
/// (data/battle_scripts_1.s:3901). Both runs share a seed, so the enemy's
/// counterstrike and the damage dealt are identical — only the recoil
/// differs.
#[test]
fn rock_head_skips_recoil() {
    let d = dex();
    let c = chart();
    let run = |ability: Option<&str>| -> (u16, u32) {
        let (b, steps) = ability_run(&d, &c, "RHYHORN", &["TAKE_DOWN"], "RATTATA", "TAKE_DOWN", 21, &|b| {
            b.player.ability = ability.map(String::from);
            b.player.speed = 999;
            b.player.max_hp = 400;
            b.player.hp = 400;
            b.enemy.max_hp = 400;
            b.enemy.hp = 400;
        });
        let dmg = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player: true, damage, .. } => Some(*damage as u32),
                _ => None,
            })
            .unwrap_or(0);
        (b.player.hp, dmg)
    };
    let (plain_hp, plain_dmg) = run(None);
    let (rock_hp, rock_dmg) = run(Some("ROCK_HEAD"));
    assert_eq!(plain_dmg, rock_dmg, "the same strike lands in both runs");
    let recoil = (plain_dmg / 4).max(1) as u16;
    assert_eq!(rock_hp, plain_hp + recoil, "ROCK_HEAD swallows the {recoil} recoil");
}

/// STURDY: an OHKO move is stopped before the level check
/// (battle_script_commands.c:7127). The control lands a FISSURE within
/// 80 seeds; the STURDY bearer survives all of them.
#[test]
fn sturdy_blocks_one_hit_ko_moves() {
    let d = dex();
    let c = chart();
    let fissure = |ability: Option<&str>, seed: u32| -> (bool, bool) {
        let (b, steps) = ability_run(&d, &c, "RHYHORN", &["FISSURE"], "RATTATA", "FISSURE", seed, &|b| {
            b.enemy.ability = ability.map(String::from);
            b.enemy.max_hp = 300;
            b.enemy.hp = 300;
            b.player.speed = 999;
        });
        let guarded = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("protected by STURDY")));
        (b.enemy.hp == 0, guarded)
    };
    assert!(
        (0..80).any(|s| fissure(None, s).0),
        "control: FISSURE lands within 80 seeds"
    );
    for seed in 0..80 {
        let (fainted, guarded) = fissure(Some("STURDY"), seed);
        assert!(!fainted, "STURDY survives FISSURE at seed {seed}");
        assert!(guarded, "STURDY announces itself at seed {seed}");
    }
}

/// SWIFT_SWIM / CHLOROPHYLL double the effective speed in their weather
/// (battle_main.c:3409-3421): the slower bearer leads the turn in rain /
/// sunlight and stays behind otherwise.
#[test]
fn weather_abilities_double_speed() {
    let d = dex();
    let c = chart();
    let player_leads = |ability: Option<&str>, weather: u8| -> bool {
        let (_, steps) = ability_run(&d, &c, "BELLSPROUT", &["TACKLE"], "RATTATA", "TACKLE", 5, &|b| {
            b.player.ability = ability.map(String::from);
            b.weather = weather;
            b.player.speed = 50;
            b.enemy.speed = 90;
            b.enemy.max_hp = 400;
            b.enemy.hp = 400;
        });
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player, .. } => Some(*attacker_is_player),
                _ => None,
            })
            .unwrap_or(false)
    };
    assert!(!player_leads(None, 1), "control: the faster foe leads");
    assert!(player_leads(Some("SWIFT_SWIM"), 1), "SWIFT_SWIM leads in rain");
    assert!(!player_leads(Some("SWIFT_SWIM"), 2), "...but not in sunlight");
    assert!(player_leads(Some("CHLOROPHYLL"), 2), "CHLOROPHYLL leads in sunlight");
    assert!(!player_leads(Some("CHLOROPHYLL"), 1), "...but not in rain");
}

/// COMPOUND_EYES lifts the attacker's accuracy ×130/100
/// (battle_script_commands.c:1069): TACKLE's 95 overflows the 0..100 roll
/// window and can never miss.
#[test]
fn compound_eyes_never_misses_tackle() {
    let d = dex();
    let c = chart();
    let misses = |ability: Option<&str>| -> usize {
        (0..40)
            .filter(|&seed| {
                let (_, steps) = ability_run(&d, &c, "BUTTERFREE", &["TACKLE"], "RATTATA", "TACKLE", seed, &|b| {
                    b.player.ability = ability.map(String::from);
                    b.player.speed = 999;
                    b.enemy.max_hp = 400;
                    b.enemy.hp = 400;
                });
                steps.iter().any(|s| {
                    matches!(s, Step::Attack { attacker_is_player: true, missed: true, .. })
                })
            })
            .count()
    };
    let plain = misses(None);
    assert!(plain > 0, "control: 95-accuracy TACKLE misses sometimes ({plain}/40)");
    assert_eq!(misses(Some("COMPOUND_EYES")), 0, "COMPOUND_EYES always lands");
}

/// SERENE_GRACE doubles the listed chance (battle_script_commands.c:2778):
/// BODY_SLAM's 30% paralysis becomes a certainty over the same seed set
/// that only partly paralyzes without it.
#[test]
fn serene_grace_doubles_the_rider_chance() {
    let d = dex();
    let c = chart();
    let paralyses = |ability: Option<&str>| -> usize {
        (0..40)
            .filter(|&seed| {
                let (b, _) = ability_run(&d, &c, "MACHOP", &["BODY_SLAM"], "RATTATA", "BODY_SLAM", seed, &|b| {
                    b.player.ability = ability.map(String::from);
                    b.player.speed = 999;
                    b.enemy.max_hp = 900;
                    b.enemy.hp = 900;
                });
                matches!(b.enemy_status, StatusCondition::Paralysis)
            })
            .count()
    };
    let plain = paralyses(None);
    let grace = paralyses(Some("SERENE_GRACE"));
    assert!(
        plain > 0 && plain < 30,
        "control: the 30% rider is partial ({plain}/40)"
    );
    assert!(
        grace > plain * 3 / 2,
        "SERENE_GRACE doubles the rate ({grace} vs {plain} of 40)"
    );
}

/// DAMP stops EXPLOSION/SELF_DESTRUCT outright
/// (battle_script_commands.c:6261-6289) — from either side of the field.
#[test]
fn damp_stops_explosion() {
    let d = dex();
    let c = chart();
    // `damp_on_user` puts DAMP on the exploding KOFFING, otherwise on the
    // RATTATA it is aimed at — the ROM sweeps every battler on the field.
    let blew_up = |damp_on_user: bool, ability: Option<&str>| -> (bool, bool) {
        let (b, steps) = ability_run(
            &d, &c, "KOFFING", &["SELF_DESTRUCT"], "RATTATA", "SELF_DESTRUCT", 4,
            &|b| {
                let holder = if damp_on_user { &mut b.player } else { &mut b.enemy };
                holder.ability = ability.map(String::from);
                b.player.speed = 999;
                b.enemy.max_hp = 400;
                b.enemy.hp = 400;
            },
        );
        let guarded = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("DAMP")));
        (b.player.hp == 0, guarded)
    };
    assert!(blew_up(true, None).0, "control: the user blows itself up");
    let (fainted, msg) = blew_up(true, Some("DAMP"));
    assert!(!fainted && msg, "DAMP on the user stops it");
    let (fainted, msg) = blew_up(false, Some("DAMP"));
    assert!(!fainted && msg, "DAMP on the target stops it too");
}

/// SUCTION_CUPS anchors its bearer against ROAR / WHIRLWIND
/// (data/battle_scripts_1.s:599).
#[test]
fn suction_cups_blocks_roar() {
    let d = dex();
    let c = chart();
    let roar = |def_ability: Option<&str>| -> (usize, bool) {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["ROAR"])];
        let foes = vec![
            Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
            Mon::new(&d, "PIDGEY", 20, &["TACKLE"]),
        ];
        let mut b = Battle::new_trainer(&d, party, foes, "YOUNGSTER".into(), 23);
        b.enemy.ability = def_ability.map(String::from);
        settle_intro(&mut b, &d, &c);
        let queued = b.enemy_queue.len();
        let original_slot = b.enemy_slot;
        b.player.speed = 999;
        b.enemy.max_hp = 900;
        b.enemy.hp = 900;
        let steps = b.plan_turn(&d, &c, "ROAR");
        let anchored = steps
            .iter()
            .any(|s| matches!(s, Step::NativeText {string_id:204,text,..} if text == "Foe RATTATA anchors\nitself with SUCTION CUPS!"));
        assert_eq!(b.enemy_queue.len(), queued, "Roar recalls a live member; it does not remove it from the party");
        (usize::from(b.enemy_slot != original_slot), anchored)
    };
    let (switched, anchored) = roar(None);
    assert_eq!(switched, 1, "control: ROAR drags the foe out");
    assert!(!anchored);
    let (switched, anchored) = roar(Some("SUCTION_CUPS"));
    assert_eq!(switched, 0, "SUCTION_CUPS holds its ground");
    assert!(anchored, "with the ROM's line");
}

/// OBLIVIOUS refuses ATTRACT outright (battle_script_commands.c:7297).
#[test]
fn oblivious_blocks_attract() {
    let d = dex();
    let c = chart();
    let in_love = |def_ability: Option<&str>| -> (u8, bool) {
        let (b, steps) = ability_run(
            &d, &c, "CHARMANDER", &["ATTRACT"], "RATTATA", "ATTRACT", 29,
            &|b| {
                b.enemy.ability = def_ability.map(String::from);
                b.player.personality = 255;
                b.enemy.personality = 0;
                b.player.speed = 999;
                b.enemy.max_hp = 900;
                b.enemy.hp = 900;
            },
        );
        let refused = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("OBLIVIOUS")) || matches!(s, Step::ShowTextPage(t,_) if t.contains("OBLIVIOUS")));
        (b.enemy_love, refused)
    };
    let (love, refused) = in_love(None);
    assert!(love > 0 && !refused, "control: the foe falls in love");
    let (love, refused) = in_love(Some("OBLIVIOUS"));
    assert_eq!(love, 0, "OBLIVIOUS shrugs it off");
    assert!(refused, "with the ROM's line");
}

/// FLASH_FIRE: the fire hit is swallowed and arms its bearer's own fire
/// moves for ×1.5 (battle_util.c:1918, pokemon.c:2644).
#[test]
fn flash_fire_absorbs_and_boosts() {
    let d = dex();
    let c = chart();
    // Phase 1: the incoming fire move is absorbed, the flag is armed.
    let party = vec![Mon::new(&d, "VULPIX", 30, &["EMBER"])];
    let foes = vec![Mon::new(&d, "CHARMANDER", 20, &["EMBER"])];
    let mut b = Battle::new_trainer(&d, party, foes, "YOUNGSTER".into(), 31);
    settle_intro(&mut b, &d, &c);
    b.enemy.max_hp = 900;
    b.enemy.hp = 900;
    let before = b.player.hp;
    b.player.speed = 0; // let the foe strike first
    let steps = b.plan_turn(&d, &c, "EMBER");
    assert_eq!(b.player.hp, before, "the fire hit is absorbed");
    assert!(b.player_flash_fire, "and arms the boost");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("FLASH FIRE"))));

    // Phase 2: the armed flag multiplies the bearer's own fire move.
    let damage = |armed: bool| -> u16 {
        let (_, steps) = ability_run(
            &d, &c, "VULPIX", &["EMBER"], "RATTATA", "EMBER", 37,
            &|b| {
                b.player_flash_fire = armed;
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
    let plain = damage(false);
    let boosted = damage(true);
    let want = plain as u32 * 15 / 10;
    assert!(
        boosted as u32 + 1 >= want && boosted as u32 <= want + 1,
        "FLASH FIRE ×1.5 ({plain} → {boosted}, want ~{want})"
    );
}

/// TRACE copies the opposing active's ability on entry
/// (battle_util.c:2231-2288).
#[test]
fn trace_copies_the_foe_ability() {
    let d = dex();
    let c = chart();
    let b = entry_battle(&d, &c, "PORYGON", &["TACKLE"], Some("TRACE"), "PIDGEY", Some("KEEN_EYE"), 41);
    assert_eq!(b.player.ability.as_deref(), Some("KEEN_EYE"), "the foe's ability");
    // Control: a foe with nothing to copy leaves TRACE in place.
    let b2 = entry_battle(&d, &c, "PORYGON", &["TACKLE"], Some("TRACE"), "PIDGEY", None, 41);
    assert_eq!(b2.player.ability.as_deref(), Some("TRACE"));
}

/// COLOR_CHANGE retypes the bearer to the striking type
/// (battle_script_commands.c:1967-1980).
#[test]
fn color_change_retypes_the_bearer() {
    let d = dex();
    let c = chart();
    let types_after = |ability: Option<&str>| -> Vec<u8> {
        let (b, _) = ability_run(
            &d, &c, "SQUIRTLE", &["WATER_GUN"], "RATTATA", "WATER_GUN", 43,
            &|b| {
                b.enemy.ability = ability.map(String::from);
                b.player.speed = 999;
                b.enemy.max_hp = 900;
                b.enemy.hp = 900;
            },
        );
        b.enemy.type_ids.clone()
    };
    let water = d.type_id("TYPE_WATER").unwrap();
    let plain = types_after(None);
    assert!(!plain.contains(&water), "control: a plain foe keeps its type");
    assert_eq!(types_after(Some("COLOR_CHANGE")), vec![water], "retyped");
}

/// LEVITATE (GENGAR): a Ground move is fully immune — the planned turn
/// reports "It doesn't affect" instead of damage.
#[test]
fn levitate_is_immune_to_ground() {
    let d = dex();
    let c = chart();
    // GENGAR (GHOST/POISON) has LEVITATE; EARTHQUAKE is TYPE_GROUND.
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["EARTHQUAKE", "TACKLE"])];
    let mut b = Battle::new(&d, party, "GENGAR", 27, 5);
    assert_eq!(b.enemy.ability.as_deref(), Some("LEVITATE"));
    let steps = b.plan_turn(&d, &c, "EARTHQUAKE");
    assert!(
        steps.iter().any(|s| matches!(
            s,
            Step::Attack { move_name, damage: 0, eff_x10: 0, .. } if move_name == "EARTHQUAKE"
        )),
        "immune move plans zero damage"
    );
    // The chart directly: RATTATA (normal slots) takes ground 1x;
    // GENGAR's LEVITATE blocks it outright.
    let rattata = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    let ground_id = d.type_id("TYPE_GROUND").unwrap();
    assert_eq!(c.effectiveness(&d, ground_id, &rattata), 10);
    let gengar = Mon::new(&d, "GENGAR", 5, &["SLUDGE_BOMB"]);
    assert_eq!(c.effectiveness(&d, ground_id, &gengar), 0, "levitate blocks");
}

/// INTIMIDATE (TAUROS) on entry: the wild foe's attack stage drops one.
#[test]
fn intimidate_lowers_enemy_attack() {
    let d = dex();
    let party = vec![Mon::new(&d, "TAUROS", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    assert_eq!(b.player.ability.as_deref(), Some("INTIMIDATE"));
    settle_intro(&mut b, &d, &chart());
    assert_eq!(b.debug_enemy_stage_attack(), -1, "foe attack lowered");
}

/// SHED_SKIN (Gen3): at turn end there's a 1/3 chance to cure its own
/// status; the poison residual still applies on non-shedding turns.
#[test]
fn shed_skin_cures_status_randomly() {
    let d = dex();
    let c = chart();
    let mut sheds = 0usize;
    for seed in 0..60u32 {
        // DRATINI (SHED_SKIN) poisoned by a player Toxic-style move.
        let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLUDGE_BOMB", "TACKLE"])];
        let mut b = Battle::new(&d, party, "DRATINI", 50, seed);
        assert_eq!(b.enemy.ability.as_deref(), Some("SHED_SKIN"));
        b.enemy_status = StatusCondition::Poison;
        let before = b.enemy.hp;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        let healed = b.enemy_status == StatusCondition::None;
        let residual = steps.iter().any(|s| matches!(s, Step::Residual { .. }));
        if healed {
            // ENDTURN_ABILITIES runs before ENDTURN_POISON (battle_util.c:
            // 722-741), so a shed status never takes the poison tick —
            // the old "residual always applies" assumption was the port's
            // own order leaking into the test.
            sheds += 1;
            assert!(!residual, "nothing left to poison");
            assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("SHED SKIN") && t.contains("cured its poison problem!"))));
        } else {
            assert!(residual, "the poison tick applies when it is not shed");
            assert!(b.enemy.hp < before, "poison damages when not shed");
        }
    }
    assert!(
        sheds > 0 && sheds < 60,
        "1/3 chance over 60 seeds ({sheds})"
    );
}

#[test]
fn confusion_and_own_tempo() {
    let d = dex();
    let c = chart();
    // Confused enemy: force confusion, then attack — 50% of seeds the
    // enemy hits itself, otherwise its own move goes through.
    let mut self_hits = 0usize;
    for seed in 0..40u32 {
        let party = vec![Mon::new(&d, "GASTLY", 25, &["CONFUSE_RAY", "TACKLE"])];
        let mut b = Battle::new(&d, party, "DRATINI", 30, seed);
        b.enemy_confusion = 4;
        let before = b.enemy.hp;
        let steps = b.plan_turn(&d, &c, "TACKLE");
        let confused_self_hit = steps.iter().any(|s| {
            matches!(s, Step::SelfHit { is_player: false, .. })
        });
        if confused_self_hit {
            self_hits += 1;
            assert!(b.enemy.hp < before, "confusion self-hit damages");
            assert!(
                steps
                    .iter()
                    .any(|s| matches!(s, Step::ShowText(t) if t.contains("confused"))),
                "confusion gate message"
            );
        } else {
            assert!(
                steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "TACKLE")),
                "normal move otherwise"
            );
        }
    }
    assert!(self_hits > 0 && self_hits < 40, "50% self-hit ({self_hits}/40)");
    // OWN_TEMPO: SLOWPOKE ignores CONFUSE_RAY.
    let party2 = vec![Mon::new(&d, "CHARMANDER", 20, &["CONFUSE_RAY"])];
    let mut b2 = Battle::new(&d, party2, "LICKITUNG", 15, 7);
    assert_eq!(b2.enemy.ability.as_deref(), Some("OWN_TEMPO"));
    let steps2 = b2.plan_turn(&d, &c, "CONFUSE_RAY");
    assert_eq!(b2.enemy_status, StatusCondition::None, "own-tempo immune");
    assert!(
        steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("OWN TEMPO"))),
        "immune message"
    );
}

#[test]
fn attract_single_accuracy_before_oblivious_passes_sub_and_has_no_duration_roll() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for seed in 0..32 {
        let make=|| {
            let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["ATTRACT"])],"SNORLAX",30,seed);
            b.player.personality=255;b.enemy.personality=0;
            b.player.speed=200;b.enemy.speed=100;b.player.ability=None;
            b.enemy.ability=Some("OBLIVIOUS".into());b.enemy_stages.evasion=6;
            b.enemy_sub=20;b.enemy.moves=vec![("SPLASH".into(),20)];b.enemy_status=StatusCondition::Sleep(3);b
        };
        let mut locked=make();locked.player_lock_enemy=2;
        let steps=locked.plan_turn(&d,&c,"ATTRACT");
        let calls=locked.rng.calls();let mut predicted=locked.rng.clone();let hit=predicted.next(100)<33;
        assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(head,_) if head.contains("OBLIVIOUS"))));
        let mut ordinary=make();let steps=ordinary.plan_turn(&d,&c,"ATTRACT");
        assert_eq!(ordinary.rng.calls(),calls+1);assert_eq!(ordinary.enemy_love,0);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(head,_) if head.contains("OBLIVIOUS"))),hit);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,tail) if tail=="attack missed!")),!hit);
        let mut compatible=make();compatible.enemy.ability=None;
        let steps=compatible.plan_turn(&d,&c,"ATTRACT");
        assert_eq!(compatible.rng.calls(),calls+1,"infatuation has no duration random draw");
        assert_eq!(compatible.enemy_love,u8::from(hit));assert_eq!(compatible.enemy_sub,20);
        assert_eq!(compatible.player.moves[0].1,14);
        assert_eq!(steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="ATTRACT")),hit);
        saw_hit|=hit;saw_miss|=!hit;
    }
    assert!(saw_hit && saw_miss);
    let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["ATTRACT"])],"SNORLAX",30,5);
    b.player.personality=255;b.enemy.personality=0;b.player.ability=None;b.enemy.ability=None;
    b.player.speed=200;b.enemy.speed=100;b.enemy.moves=vec![("SPLASH".into(),30)];
    // Both battlers currently show a genderless species. The original
    // Snorlax in the parties still have opposite genders.
    b.party[0] = b.player.clone();
    b.enemy_transform_original = Some(Box::new(b.enemy.clone()));
    b.player_transformed = true;
    b.enemy_transformed = true;
    b.player.species = "MAGNEMITE".into();
    b.enemy.species = "MAGNEMITE".into();
    b.plan_turn(&d,&c,"ATTRACT");assert_eq!(b.enemy_love,1);
    b.player.moves=vec![("SPLASH".into(),30)];
    for _ in 0..12 {b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.enemy_love,1,"turn ends cannot expire attraction");}
}

/// ARENA_TRAP only pins a runner that is grounded — not FLYING-typed and
/// not LEVITATE (battle_main.c:3026-3028) — and the pin's two lines name
/// the ability and its bearer (`STRINGID_PREVENTSESCAPE`,
/// `gText_PkmnsXPreventsSwitching`).
#[test]
fn arena_trap_spares_flyers_and_levitators() {
    let d = dex();
    let board = |species: &str, ability: Option<&str>| {
        let party = vec![Mon::new(&d, species, 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "DIGLETT", 22, 5);
        b.enemy.ability = Some("ARENA_TRAP".into());
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.speed = 200; // the speed formula never matters
        b.enemy.speed = 10;
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        if let Some(a) = ability {
            b.player.ability = Some(a.into());
        }
        b
    };
    // FLYING type: free to go.
    let mut fly = board("PIDGEY", None);
    assert!(fly.switch_refusal().is_none(), "a flyer switches out");
    assert!(
        fly.plan_run(&d, &chart()).iter().any(|s| matches!(s, Step::ExecutePlayerRun)),
        "a flyer flees"
    );
    // LEVITATE on a grounded type: free too.
    let mut lev = board("SNORLAX", Some("LEVITATE"));
    assert!(lev.switch_refusal().is_none(), "LEVITATE slips the trap");
    assert!(
        lev.plan_run(&d, &chart()).iter().any(|s| matches!(s, Step::ExecutePlayerRun)),
        "and flees"
    );
    // Grounded: pinned, with the ability's own lines on both menus.
    let mut ground = board("SNORLAX", None);
    ground.script = ground.plan_run(&d, &chart());
    assert!(matches!(
        ground.script.as_slice(),
        [Step::SingleSelectionRefusal(crate::battle::run::Refusal::Ability)]
    ));
    // The original refusal controller prints on subsequent callbacks; the
    // planner only selects it and must not spend a turn or advance RNG.
    let rng = (ground.rng.state(), ground.rng.calls());
    ground.phase = BattlePhase::Resolving { t: 0 };
    for _ in 0..1000 {
        ground.update(&d, &chart(), &InputState::new());
        if ground.native_text_debug().is_some() {
            break;
        }
    }
    assert_eq!(ground.native_text_debug().unwrap()["string_id"], 33);
    assert_eq!(
        ground.message.join(" "),
        "Wild DIGLETT prevents escape with ARENA TRAP!",
        "the ability line names the trapper"
    );
    assert_eq!((ground.rng.state(), ground.rng.calls()), rng);
    assert_eq!(ground.run_tries, 0);
    assert_eq!(
        ground.switch_refusal(),
        Some("Wild DIGLETT's ARENA_TRAP\nprevents switching!".into())
    );
}

/// SKILL_SWAP (swap abilities; fails on a NONE side) and ROLE_PLAY
/// (copy the foe's ability; fails on NONE or the same ability).
#[test]
fn ability_swaps() {
    let d = dex();
    let c = chart();
    // SKILL_SWAP: swap the two sides' abilities.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SKILL_SWAP"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.ability = Some("IMMUNITY".into());
    b.enemy.ability = Some("KEEN_EYE".into());
    b.plan_turn(&d, &c, "SKILL_SWAP");
    assert_eq!(b.player.ability.as_deref(), Some("KEEN_EYE"), "player got foe ability");
    assert_eq!(b.enemy.ability.as_deref(), Some("IMMUNITY"), "foe got player ability");
    // Fails when WONDER_GUARD is involved or both sides have no ability.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SKILL_SWAP"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.ability = Some("IMMUNITY".into());
    b.enemy.ability = Some("WONDER_GUARD".into());
    let steps = b.plan_turn(&d, &c, "SKILL_SWAP");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "wonder guard fails");
    // ROLE_PLAY: copy the foe's ability.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROLE_PLAY"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.ability = Some("IMMUNITY".into());
    b.enemy.ability = Some("INTIMIDATE".into());
    b.plan_turn(&d, &c, "ROLE_PLAY");
    assert_eq!(b.player.ability.as_deref(), Some("INTIMIDATE"), "copied");
    assert_eq!(b.enemy.ability.as_deref(), Some("INTIMIDATE"), "foe unchanged");
    // Fails against WONDER_GUARD (same ability is allowed in BPRE Cmd_trycopyability).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROLE_PLAY"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.ability = Some("IMMUNITY".into());
    b.enemy.ability = Some("WONDER_GUARD".into());
    let steps = b.plan_turn(&d, &c, "ROLE_PLAY");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "wonder guard fails");
}

#[test]
fn charge_family_locks_action_and_pays_pressure_only_on_preparation() {
    let d=dex();let c=chart();
    for player in [true,false] {for name in ["SKULL_BASH","RAZOR_WIND","SKY_ATTACK"] {for pressure in [false,true] {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {name} else {"SPLASH"}])];
        let mut b=Battle::new(&d,party,"PIDGEY",30,5);
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.ability=None;b.enemy.ability=None;
        if player {
            b.player.moves=vec![(name.into(),if pressure {2} else {1}),("TACKLE".into(),35)];
            b.enemy.moves=vec![("SPLASH".into(),40)];
            if pressure {b.enemy.ability=Some("PRESSURE".into());}
        } else {
            b.enemy.moves=vec![(name.into(),if pressure {2} else {1})];
            b.player.moves=vec![("SPLASH".into(),40)];
            if pressure {b.player.ability=Some("PRESSURE".into());}
        }
        let first=b.plan_turn(&d,&c,if player {name} else {"SPLASH"});
        assert!(!first.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,move_name,damage,..}
            if *attacker_is_player==player && move_name==name && *damage>0)));
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
        assert_eq!(if player {b.player_chargeup.as_deref()} else {b.enemy_chargeup.as_deref()},Some(name));
        assert_eq!(if player {b.player_stages.defense} else {b.enemy_stages.defense},if name=="SKULL_BASH" {1} else {0});
        if !player {b.enemy.moves.push(("TACKLE".into(),35));}
        let second=if player {
            b.phase=BattlePhase::Menu;
            b.update(&d,&c,&InputState::new());
            assert!(matches!(b.phase,BattlePhase::Resolving {..}));
            assert_eq!(b.player_chargeup.as_deref(),Some(name),"release waits for its action handler");
            single_test_tick_until(&mut b,&d,&c,|b|b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,move_name,damage,..} if move_name==name && *damage>0)));
            b.script.clone()
        } else {b.plan_turn(&d,&c,"SPLASH")};
        assert!(second.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,move_name,damage,..}
            if *attacker_is_player==player && move_name==name && *damage>0)),"{player}/{name}/{pressure}");
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
        assert_eq!(if player {b.player.moves[1].1} else {b.enemy.moves[1].1},35);
        assert!(if player {b.player_chargeup.is_none()} else {b.enemy_chargeup.is_none()});
        assert_eq!(if player {b.player_stages.defense} else {b.enemy_stages.defense},if name=="SKULL_BASH" {1} else {0});
    }}}
}

#[test]
fn single_bide_storing_ignores_protect_and_semi_invulnerability() {
    let d=dex();let c=chart();
    for player in [true,false] {for hidden in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"WOBBUFFET",30,&["BIDE"])],"SNORLAX",30,11);
        b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
        b.player.ability=None;b.enemy.ability=None;
        b.enemy.moves=vec![(if player {"PROTECT"} else {"BIDE"}.into(),20)];
        if hidden {if player {b.enemy_chargeup=Some("FLY".into());}
            else {b.invuln_lock=Some("FLY".into());b.invuln_phase=0;}}
        let steps=b.plan_turn(&d,&c,if player {"BIDE"} else {"PROTECT"});
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="Biding its time!")));
        assert_eq!(if player {b.bide_phase} else {b.enemy_bide_phase},2);
    }}
}

/// M1077: the immunity table and the sport halvers read the dynamic type
/// too — `CheckWonderGuardAndLevitate` (`battle_script_commands.c:1354`)
/// and `CalculateBaseDamage`'s two sport arms (`pokemon.c:2487-2490`).
#[test]
fn immunity_and_sports_read_the_dynamic_type() {
    let d = dex();
    let c = chart();
    // GEODUDE (ROCK/GROUND) resists NORMAL (0.5×) but is 4× weak to WATER:
    // under WONDER_GUARD only the rain blast is allowed through.
    let guard = |weather: u8| -> (u16, bool) {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["WEATHER_BALL"])];
        let mut b = Battle::new(&d, party, "GEODUDE", 30, 11);
        b.enemy.ability = Some("WONDER_GUARD".into());
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        let steps = b.plan_turn(&d, &c, "WEATHER_BALL");
        let dmg = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "WEATHER_BALL" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0);
        let blocked = steps.iter().any(|s| {
            matches!(s, Step::ShowText(t) if t.contains("can only be hit"))
        });
        (dmg, blocked)
    };
    let (clear_dmg, clear_blocked) = guard(0);
    assert!(clear_blocked, "NORMAL's 0.5× never passes WONDER_GUARD");
    assert_eq!(clear_dmg, 0, "blocked = no damage");
    let (rain_dmg, rain_blocked) = guard(1);
    assert!(!rain_blocked, "the retyped WATER blast is super effective");
    assert!(rain_dmg > 0, "and it lands ({rain_dmg})");
    // WATER SPORT halves FIRE strikes: a sunny WEATHER_BALL is FIRE, a
    // rain one is WATER and MUD SPORT (electric) leaves both alone.
    let sport = |weather: u8, water: u8, mud: u8| -> u16 {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["WEATHER_BALL"])];
        let mut b = Battle::new(&d, party, "RATTATA", 30, 11);
        b.player.attack = 100;
        b.player.sp_atk = 100;
        b.enemy.defense = 100;
        b.enemy.sp_def = 100;
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.weather = weather;
        b.weather_turns = 5;
        b.weather_permanent = false;
        b.enemy_water_sport = water;
        b.enemy_mud_sport = mud;
        let steps = b.plan_turn(&d, &c, "WEATHER_BALL");
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "WEATHER_BALL" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let sun_plain = sport(2, 0, 0);
    let sun_wet = sport(2, 5, 0);
    assert!(sun_wet < sun_plain, "WATER SPORT halves the FIRE blast");
    let want = sun_plain as i32 / 2;
    assert!(
        (sun_wet as i32 - want).abs() <= 2,
        "about half ({sun_plain} -> {sun_wet}, want ~{want})"
    );
    assert_eq!(
        sport(2, 0, 5),
        sun_plain,
        "MUD SPORT (electric) leaves the FIRE blast alone"
    );
    assert_eq!(
        sport(1, 5, 0),
        sport(1, 0, 0),
        "WATER SPORT leaves the WATER blast alone"
    );
}

/// SYNCHRONIZE: a statused defender mirrors poison/burn/paralysis
/// back onto the attacker.
#[test]
fn synchronize_mirrors_status() {
    let d = dex();
    let c = chart();
    let mut reflected = 0;
    for seed in 0..32 {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["SLUDGE_BOMB"])];
        let mut b = Battle::new(&d, party, "UMBREON", 30, seed);
        b.player.ability = None;
        assert_eq!(b.enemy.ability.as_deref(), Some("SYNCHRONIZE"));
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.moves = vec![("SPLASH".into(),40)];
        let steps = b.plan_turn(&d, &c, "SLUDGE_BOMB");
        if b.enemy_status == StatusCondition::Poison {
            reflected += 1;
            assert_eq!(b.player_status, StatusCondition::Poison);
            assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t)
                if t.contains("SYNCHRONIZE\npoisoned ALAKAZAM!"))));
        } else { assert_eq!(b.player_status, StatusCondition::None); }
    }
    assert!(reflected > 0, "the regression must actually exercise a reflected status");
}

/// CUTE_CHARM (battle_util.c:2065-2082): the contact roll only fires
/// between battlers of opposite, non-genderless sexes — the same gate
/// ATTRACT carries — and OBLIVIOUS shrugs it off.
#[test]
fn cute_charm_needs_opposite_genders() {
    let d = dex();
    let c = chart();
    let board = |attacker: &str, defender: &str, seed: u32| {
        let party = vec![Mon::new(&d, attacker, 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, defender, 24, seed);
        b.enemy.ability = Some("CUTE_CHARM".into());
        b.enemy.hp = 400;
        b.enemy.max_hp = 400;
        b.player.speed = 200;
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b
    };
    let charmed = |attacker: &str, defender: &str| -> usize {
        (0..40u32)
            .filter(|seed| {
                let mut b = board(attacker, defender, *seed);
                b.plan_turn(&d, &c, "TACKLE");
                b.player_love > 0
            })
            .count()
    };
    assert!(
        charmed("NIDORAN_M", "NIDORAN_F") > 0,
        "the opposite sex catches the charm"
    );
    assert_eq!(charmed("NIDORAN_F", "NIDORAN_F"), 0, "same sex is immune");
    assert_eq!(
        charmed("MAGNEMITE", "NIDORAN_F"),
        0,
        "a genderless attacker is immune"
    );
    // OBLIVIOUS shrugs the roll off whatever the genders are.
    let mut oblivious = 0;
    for seed in 0..40u32 {
        let mut b = board("NIDORAN_M", "NIDORAN_F", seed);
        b.player.ability = Some("OBLIVIOUS".into());
        b.plan_turn(&d, &c, "TACKLE");
        if b.player_love > 0 {
            oblivious += 1;
        }
    }
    assert_eq!(oblivious, 0, "OBLIVIOUS is immune");
}

/// CUTE_CHARM rolls Random()%3 == 0 after the hit.
#[test]
fn cute_charm_rolls_one_in_three() {
    let d = dex();
    let c = chart();
    let board = |seed: u32| {
        let party = vec![Mon::new(&d, "NIDORAN_M", 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "NIDORAN_F", 24, seed);
        b.enemy.ability = Some("CUTE_CHARM".into());
        b.enemy.hp = 400;
        b.enemy.max_hp = 400;
        b.player.speed = 200;
        b.player_stages.accuracy=6;
        b.enemy_status=StatusCondition::Sleep(9);
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b
    };
    let fires: Vec<u32> = (0..40u32)
        .filter(|seed| {
            let mut b = board(*seed);
            b.plan_turn(&d, &c, "TACKLE");
            b.player_love > 0
        })
        .collect();
    assert_eq!(
        fires,
        (0..40).filter(|seed|contact_board_rng(*seed).next(3)==0).collect::<Vec<_>>(),
        "the ROM's `% 3` fires this canonical set"
    );
    // The two rules part ways on these seeds, spelled out so a revert to
    // 30% is caught even if the set above is re-pinned carelessly.
    for seed in (0..40).filter(|seed| {let rng=contact_board_rng(*seed);rng.clone().next(3)==0 && rng.clone().next(10)>=3}) {
        let mut b = board(seed);
        b.plan_turn(&d, &c, "TACKLE");
        assert!(b.player_love > 0, "seed {seed} is `% 3`-only");
    }
    for seed in (0..40).filter(|seed| {let rng=contact_board_rng(*seed);rng.clone().next(3)!=0 && rng.clone().next(10)<3}) {
        let mut b = board(seed);
        b.plan_turn(&d, &c, "TACKLE");
        assert!(b.player_love == 0, "seed {seed} was 30%-only");
    }
}

/// Contact status abilities use the native one-in-three gate.
#[test]
fn the_contact_status_abilities_roll_one_in_three() {
    let d = dex();
    let c = chart();
    let board = |ability: &str, seed: u32| {
        let party = vec![Mon::new(&d, "NIDORAN_M", 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "NIDORAN_F", 24, seed);
        b.enemy.ability = Some(ability.into());
        b.enemy.hp = 400;
        b.enemy.max_hp = 400;
        b.player.speed = 200;
        b.player_stages.accuracy=6;
        b.enemy_status=StatusCondition::Sleep(9);
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b
    };
    let canonical:Vec<_>=(0..40).filter(|seed|contact_board_rng(*seed).next(3)==0).collect();
    for (ability, expected) in [
        ("STATIC", StatusCondition::Paralysis),
        ("FLAME_BODY", StatusCondition::Burn),
        ("POISON_POINT", StatusCondition::Poison),
    ] {
        let mut fires = Vec::new();
        for seed in 0..40u32 {
            let mut b = board(ability, seed);
            b.plan_turn(&d, &c, "TACKLE");
            if !matches!(b.player_status, StatusCondition::None) {
                assert_eq!(b.player_status, expected, "{ability} seed {seed}");
                fires.push(seed);
            }
        }
        assert_eq!(fires,if ability=="POISON_POINT" {vec![]} else {canonical.clone()},
            "{ability}: NIDORAN_M is Poison-type, so poison draws cannot inflict poison");
    }
    // The two rules part ways on these seeds, spelled out so a revert to
    // 30% is caught even if the set above is re-pinned carelessly.
    for seed in (0..40).filter(|seed| {let rng=contact_board_rng(*seed);rng.clone().next(3)==0 && rng.clone().next(10)>=3}) {
        let mut b = board("STATIC", seed);
        b.plan_turn(&d, &c, "TACKLE");
        assert!(!matches!(b.player_status, StatusCondition::None), "seed {seed} is `% 3`-only");
    }
    for seed in (0..40).filter(|seed| {let rng=contact_board_rng(*seed);rng.clone().next(3)!=0 && rng.clone().next(10)<3}) {
        let mut b = board("STATIC", seed);
        b.plan_turn(&d, &c, "TACKLE");
        assert!(matches!(b.player_status, StatusCondition::None), "seed {seed} was 30%-only");
    }
}

/// EFFECT_SPORE uses one-in-ten, rejects zero status picks, then rolls sleep duration.
#[test]
fn effect_spore_rolls_one_in_ten_then_the_and_three_loop() {
    let d = dex();
    let c = chart();
    let board = |seed: u32| {
        let party = vec![Mon::new(&d, "NIDORAN_M", 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "NIDORAN_F", 24, seed);
        b.enemy.ability = Some("EFFECT_SPORE".into());
        b.enemy.hp = 400;
        b.enemy.max_hp = 400;
        b.player.speed = 200;
        b.player_stages.accuracy=6;
        b.enemy_status=StatusCondition::Sleep(9);
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b
    };
    let status_of = |seed: u32| {
        let mut b = board(seed);
        b.plan_turn(&d, &c, "TACKLE");
        b.player_status
    };
    let mut fires = Vec::new();
    for seed in 0..40u32 {
        let st = status_of(seed);
        if !matches!(st, StatusCondition::None) {
            fires.push((seed, st));
        }
    }
    let expected:Vec<_>=(0..40).filter_map(|seed| {
        let mut rng=contact_board_rng(seed);
        if rng.next(10)!=0 {return None;}
        let pick=loop {let pick=rng.next(4);if pick!=0 {break pick;}};
        let status=match pick {
            1=>StatusCondition::Sleep(2+rng.next(4) as u8),
            2=>return None, // Poison-type immunity.
            _=>StatusCondition::Paralysis,
        };
        Some((seed,status))
    }).collect();
    assert_eq!(fires,expected,"native gate, rejection loop, immunity and sleep duration");
    assert!(!fires.is_empty());

}
