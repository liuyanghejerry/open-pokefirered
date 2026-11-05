//! Ai switching regression tests.

use super::*;

#[test]
fn roamer_native_choice_guards_and_rng() {
    let d=dex();let c=chart();
    for guard in 0..11 {for seed in 0..32 {
        let mut b=roaming_board(&d,"SPLASH");b.rng=EncounterRng::new(seed);
        match guard {
            1=>b.enemy_trapped=2,
            2=>b.enemy_locked=true,
            3=>b.player.ability=Some("SHADOW_TAG".into()),
            4|5|6=>b.player.ability=Some("ARENA_TRAP".into()),
            7=>b.player.ability=Some("MAGNET_PULL".into()),
            8=>b.enemy_ingrain=true,
            9=>b.enemy.moves[0].1=0,
            10=>b.enemy_disabled=Some(("TACKLE".into(),2)),
            _=>{},
        }
        if guard==5 {b.enemy.ability=Some("LEVITATE".into());}
        if guard==6 {b.enemy.type_ids=vec![d.type_id("TYPE_FLYING").unwrap()];}
        if guard==7 {b.enemy.type_ids=vec![d.type_id("TYPE_STEEL").unwrap()];}
        let blocked=matches!(guard,1|2|3|4|6);
        let mut expected=b.rng.clone();for _ in 0..4 {expected.next(16);}
        let choice=if blocked {
            let names=["TACKLE","SPLASH"];
            EnemyChoice::Move(names[expected.next(2) as usize].into())
        } else {EnemyChoice::Run};
        assert_eq!(b.choose_enemy_action(&d,&c),choice,"guard {guard} seed {seed}");
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}
    let mut b=roaming_board(&d,"SPLASH");b.enemy.moves[0].1=0;b.enemy.moves[1].1=0;
    let before=(b.rng.state(),b.rng.calls());
    assert_eq!(b.choose_enemy_action(&d,&c),EnemyChoice::Move("STRUGGLE".into()));
    assert_eq!((b.rng.state(),b.rng.calls()),before);
    let mut b=roaming_board(&d,"SPLASH");b.enemy_forced_move=Some("THRASH".into());
    let before=(b.rng.state(),b.rng.calls());
    assert_eq!(b.choose_enemy_action(&d,&c),EnemyChoice::Move("THRASH".into()));
    assert_eq!((b.rng.state(),b.rng.calls()),before);
}

#[test]
fn roamer_native_unknown_dual_ability_guesses_per_considered_slot() {
    let d=dex();let c=chart();let mut fled=false;let mut stayed=false;
    let abilities=&d.species("TRAPINCH").unwrap().abilities;
    assert_eq!(abilities.iter().map(String::as_str).collect::<Vec<_>>(),["HYPER_CUTTER","ARENA_TRAP"]);
    for count in 1..=4 {for leading_exhausted in [false,true] {for seed in 0..128 {
        if count==1 && leading_exhausted {continue;}
        let mut b=roaming_board(&d,"SPLASH");
        b.player=Mon::new(&d,"TRAPINCH",30,&["SPLASH"]);b.player.ability=Some("HYPER_CUTTER".into());
        b.enemy.moves=(0..count).map(|i|("TACKLE".into(),if leading_exhausted && i==0 {0} else {20})).collect();
        b.rng=EncounterRng::new(seed);
        let mut expected=b.rng.clone();for _ in 0..4 {expected.next(16);}
        let mut run=false;
        for slot in 0..count {
            if leading_exhausted && slot==0 {continue;}
            expected.next(2); // First get_ability tests SHADOW_TAG.
            if expected.next(2)!=0 {run=true;break;} // Second guess: Hyper Cutter runs.
        }
        let choice=if run {fled=true;EnemyChoice::Run} else {
            stayed=true;expected.next((count-usize::from(leading_exhausted)) as u32);
            EnemyChoice::Move("TACKLE".into())
        };
        assert_eq!(b.choose_enemy_action(&d,&c),choice,"slots {count} exhausted {leading_exhausted} seed {seed}");
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}
    assert!(fled && stayed,"unknown ability is guessed independently, not read from live HYPER_CUTTER");
}

#[test]
fn roamer_run_orders_against_moves_and_rechecks_only_escape_bits() {
    let d=dex();let c=chart();
    for status in [StatusCondition::None,StatusCondition::Sleep(4),StatusCondition::Freeze,StatusCondition::Paralysis] {
        let mut b=roaming_board(&d,"TACKLE");b.enemy_status=status;b.player_status=StatusCondition::Poison;
        let hp=[b.player.hp,b.enemy.hp];let pp=[b.player.moves[0].1,b.enemy.moves[0].1];
        let steps=b.plan_turn(&d,&c,"TACKLE");
        assert!(steps.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))));
        assert!(!steps.iter().any(|step|matches!(step,Step::Attack {..}|Step::Immobile {..})));
        assert_eq!([b.player.hp,b.enemy.hp],hp,"no moves or turn-end poison after flee");
        assert_eq!([b.player.moves[0].1,b.enemy.moves[0].1],pp);
        assert_eq!(b.enemy_status,status,"RUN skips attackcanceler");
        assert!(b.turn_enemy_move.is_none());
        b.script=steps;b.script_pos=b.script.len()-1;
        b.apply_step_text();
        assert!(b.outcome.is_none(), "the exit waits for the actual printer and wait64");
        let mut native = false;
        for _ in 0..2000 {
            native |= b.native_text_debug().is_some_and(|v|v["string_id"]==224);
            if b.outcome.is_some() {break;}
            b.update(&d,&c,&InputState::new());
        }
        assert!(native, "opponent text needs no paragraph confirmation");
        assert_eq!(b.outcome,Some(BattleOutcome::Fled));assert_eq!(b.outcome.unwrap().code(),6);
        assert_eq!(b.message,["Wild SUICUNE fled!"],"end2 adds no player-escape box");
    }
    let mut b=roaming_board(&d,"FOCUS_PUNCH");let pp=b.player.moves.clone();
    let steps=b.plan_turn(&d,&c,"FOCUS_PUNCH");
    assert!(steps.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))));
    assert!(!steps.iter().any(|step|matches!(step,Step::PlayLabelAnim {label:"General_FocusPunchSetUp",..})),
        "HITMARKER_RUN skips the complete Focus Punch preparation pass");
    assert_eq!(b.player.moves,pp);
    for name in ["MEAN_LOOK","BIND"] {
        let mut b=roaming_board(&d,name);b.player.speed=999;b.enemy.speed=1;b.player_stages.accuracy=6;
        let pp=b.enemy.moves.clone();
        let steps=b.plan_turn(&d,&c,name);
        assert!(!steps.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))));
        assert!(steps.iter().any(|step|matches!(step,Step::SingleRunFailure {player:false})));
        assert!(!steps.iter().any(|step|matches!(step,Step::Attack {attacker_is_player:false,..})));
        assert_eq!(b.enemy.moves,pp,"failed RUN does not turn into a move");
    }
    let mut b=roaming_board(&d,"QUICK_ATTACK");b.player_stages.accuracy=6;
    let steps=b.plan_turn(&d,&c,"QUICK_ATTACK");
    let attack=steps.iter().position(|step|matches!(step,Step::Attack {attacker_is_player:true,..})).unwrap();
    let flee=steps.iter().position(|step|matches!(step,Step::End(BattleOutcome::Fled))).unwrap();
    assert!(attack<flee,"a positive-priority move precedes RUN's MOVE_NONE priority");
    let mut b=roaming_board(&d,"TACKLE");b.player.speed=999;b.enemy.speed=1;b.player_stages.accuracy=6;b.enemy.hp=1;
    let steps=b.plan_turn(&d,&c,"TACKLE");
    assert!(steps.iter().any(|step|matches!(step,Step::End(BattleOutcome::Won))));
    assert!(!steps.iter().any(|step|matches!(step,Step::End(BattleOutcome::Fled))));
}

#[test]
fn ai_bad_move_absorb_and_wonder_guard_follow_native_score_branches() {
    let d = dex(); let c = chart();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, 5);
    b.enemy.ability = None;
    for (ability, name) in [("VOLT_ABSORB", "THUNDERBOLT"), ("WATER_ABSORB", "SURF"), ("FLASH_FIRE", "FLAMETHROWER")] {
        b.player.ability = Some(ability.into());
        assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_(name).unwrap()), -12, "the script's dedicated absorb veto");
    }
    b.player.type_ids = vec![d.type_id("TYPE_GROUND").unwrap()]; b.player.ability = Some("VOLT_ABSORB".into());
    assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_("THUNDERBOLT").unwrap()), -10, "type immunity exits before the absorb branch");
    b.player.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()]; b.player.ability = Some("LEVITATE".into());
    assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_("EARTHQUAKE").unwrap()), -10);
    b.player.ability = Some("WONDER_GUARD".into());
    for (types, expected) in [(vec!["TYPE_NORMAL"], -10), (vec!["TYPE_GRASS"], 0), (vec!["TYPE_GRASS", "TYPE_BUG"], -10)] {
        b.player.type_ids = types.into_iter().map(|name| d.type_id(name).unwrap()).collect();
        assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_("FLAMETHROWER").unwrap()), expected,
            "retail AI accepts exactly x2, including its x4 rejection");
    }
}

/// M514: the trainer switch AI follows `ShouldSwitch`
/// (battle_ai_switch_items.c:302-356). Its chains fire in the script's
/// order — PERISH_SONG's last turn and WONDER_GUARD come *before* the
/// "I still have a super-effective move" veto (:348) — and
/// `FindMonWithFlagsAndSuperEffective` (:236-300) needs the player's last
/// landed move to be one the bench mon shrugs off.
#[test]
fn ai_switch_chains_fire() {
    let d = dex();
    let c = chart();
    // A fresh battle per seed: a single board would faint the player and
    // end the turn chain after a handful of iterations.
    let switches = |mons: Vec<Mon>, setup: &dyn Fn(&mut Battle)| -> Option<Battle> {
        for seed in 0..30u32 {
            let party = vec![Mon::new(&d, "CHARMANDER", 30, &["EMBER"])];
            let mut b = Battle::new_trainer(&d, party, mons.clone(), "TESTER".into(), seed);
            b.ai_flags = 0b111;
            setup(&mut b);
            let steps = b.plan_turn(&d, &c, "EMBER");
            if steps
                .iter()
                .any(|s| matches!(s, Step::ShowText(t) if t.contains("switch out")))
            {
                return Some(b);
            }
        }
        None
    };
    let plain = || {
        vec![
            Mon::new(&d, "ODDISH", 28, &["TACKLE"]),
            Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
        ]
    };
    // ShouldSwitchIfPerishSong (:17-30): the countdown's last turn drags
    // the mon out (the only chain that fires with no move history).
    assert!(
        switches(plain(), &|b: &mut Battle| b.enemy_perish = 1).is_some(),
        "PERISH_SONG's last turn switches"
    );
    // ShouldSwitchIfWonderGuard (:32-80): the player walls the active mon,
    // so the bench counter (2/3 per candidate) comes in.
    assert!(
        switches(plain(), &|b: &mut Battle| {
            b.enemy.moves = vec![("ABSORB".into(), 20)];
            b.player.ability = Some("WONDER_GUARD".into());
        })
        .is_some(),
        "WONDER_GUARD drags a counter in"
    );
    // FindMonThatAbsorbsOpponentsMove (:82-144): the player's last landed
    // move was Fire and a bench mon carries FLASH_FIRE.
    assert!(
        switches(
            vec![
                Mon::new(&d, "ODDISH", 28, &["TACKLE"]),
                Mon::new(&d, "VULPIX", 28, &["QUICK_ATTACK"]),
            ],
            &|b: &mut Battle| {
                b.enemy_queue[0].ability = Some("FLASH_FIRE".into());
                b.player_last_move = Some("EMBER".into());
            }
        )
        .is_some(),
        "the Flash Fire absorber comes in"
    );
    // FindMonWithFlagsAndSuperEffective (:236-300, modulo 3): the player's
    // last move is 0.5× against the bench mon, which answers super
    // effectively (WATER_GUN vs the Fire player).
    let b = switches(plain(), &|b: &mut Battle| {
        b.player_last_move = Some("EMBER".into());
    })
    .expect("a resisted last move invites the counter");
    assert_eq!(b.enemy.species, "SQUIRTLE", "the water counter came in");
    assert_eq!(b.enemy_queue[0].species, "ODDISH", "and the active mon benched");
}

/// The gates (battle_ai_switch_items.c:307-318, :348-350): a rooted,
/// wrapped or pinned mon stays put, and a mon with the answer in hand (or
/// a raised stat line) does not switch either.
#[test]
fn ai_switch_gates_hold() {
    let d = dex();
    let c = chart();
    let fires = |setup: &dyn Fn(&mut Battle)| -> bool {
        (0..30u32).any(|seed| {
            let party = vec![Mon::new(&d, "CHARMANDER", 30, &["EMBER"])];
            let mut b = Battle::new_trainer(
                &d,
                party,
                vec![
                    Mon::new(&d, "ODDISH", 28, &["TACKLE"]),
                    Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
                ],
                "TESTER".into(),
                seed,
            );
            b.ai_flags = 0b111;
            // The FindMonWithFlags chain fires on this board...
            b.player_last_move = Some("EMBER".into());
            setup(&mut b);
            let steps = b.plan_turn(&d, &c, "EMBER");
            steps
                .iter()
                .any(|s| matches!(s, Step::ShowText(t) if t.contains("switch out")))
        })
    };
    assert!(fires(&|_| {}), "control: the resisted last move invites a switch");
    // :310 — ROOTED (INGRAIN) blocks it.
    assert!(!fires(&|b: &mut Battle| b.enemy_ingrain = true), "a rooted mon cannot leave");
    // :307 — WRAPPED blocks it.
    assert!(!fires(&|b: &mut Battle| b.enemy_trapped = 2), "a wrapped mon cannot leave");
    // :309 — SHADOW_TAG on the other side pins it.
    assert!(
        !fires(&|b: &mut Battle| b.player.ability = Some("SHADOW_TAG".into())),
        "SHADOW_TAG pins the foe"
    );
    // :348 — a super-effective move in hand keeps it in, modulo the
    // script's own 10% escape hatch (`if (noRng || (Random() % 10))`).
    let mut stayed = 0;
    for seed in 0..30u32 {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["EMBER"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![
                Mon::new(&d, "ODDISH", 28, &["TACKLE"]),
                Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
            ],
            "TESTER".into(),
            seed,
        );
        b.ai_flags = 0b111;
        b.player_last_move = Some("EMBER".into());
        b.enemy.moves = vec![("WATER_GUN".into(), 20)]; // SE vs the Fire player
        if b.ai_should_switch(&d, &c).is_none() {
            stayed += 1;
        }
    }
    assert!(stayed >= 25, "the SE veto holds ({stayed}/30)");
    // :349 — AreStatsRaised (:223-234): more than three stages above
    // neutral (the decomp's stage 6) is enough to sit still.
    assert!(
        !fires(&|b: &mut Battle| {
            b.enemy.moves = vec![("TACKLE".into(), 35)];
            b.enemy_stages.attack = 4; // +4
        }),
        "a set-up mon stays"
    );
}

/// `GetMostSuitableMonToSwitchInto` (battle_ai_switch_items.c:428-544):
/// the typing pass picks the bench mon the player's types hurt most, then
/// *rejects* it when it has no super-effective move and retries — so the
/// water counter comes in even though the Normal-type is the better
/// defensive match on paper.
#[test]
fn ai_switch_picks_the_counter() {
    let d = dex();
    let c = chart();
    let mk = |seed: u32| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["EMBER"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "ODDISH", 28, &["TACKLE"])],
            "TESTER".into(),
            seed,
        );
        b.ai_flags = 0b111;
        b.enemy = Mon::new(&d, "ODDISH", 28, &["TACKLE"]);
        b.admit_test_enemy_bench(vec![
            Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
            Mon::new(&d, "RATTATA", 28, &["TACKLE"]),
        ]);
        b.player_last_move = Some("EMBER".into());
        b
    };
    let mut picked = std::collections::BTreeSet::new();
    for seed in 0..40u32 {
        let mut b = mk(seed);
        let steps = b.plan_turn(&d, &c, "EMBER");
        if steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("switch out")))
        {
            picked.insert(b.enemy.species.clone());
        }
    }
    assert_eq!(
        picked,
        std::collections::BTreeSet::from(["SQUIRTLE".to_string()]),
        "only the water counter qualifies"
    );
}
