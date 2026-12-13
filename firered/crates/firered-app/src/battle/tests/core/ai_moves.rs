//! Ai moves regression tests.

use super::*;

#[test]
fn endeavor_shake_inherits_the_ai_damage_calculation_without_rolling_again() {
    let d = dex();
    let c = chart();
    for (name, expected) in [("TACKLE", 35), ("WATER_GUN", 40), ("TAIL_WHIP", 0)] {
        let mut b = strike_battle("ENDEAVOR");
        b.ai_flags = 7;
        b.enemy.moves = vec![(name.into(), 10)];
        b.ai_score_moves(&d, &c);
        assert_eq!(b.last_calculated_power, expected);
        let before = b.rng.state();
        assert!(b.start_move_anim("ENDEAVOR", true, None));
        assert_eq!(u16::from(b.move_anim.as_ref().unwrap().move_power), expected);
        assert_eq!(b.rng.state(), before);
    }
}

/// CheckMoveLimitations as the AI reads it (battle_util.c:361-400 →
/// battle_ai_script_commands.c:302-311): DISABLE / TORMENT / TAUNT /
/// ENCORE zero the move's score, so it loses to anything still at 100.
#[test]
fn ai_move_limitations_gate() {
    let d = dex();
    let c = chart();
    let mk = |seed: u32| {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = Battle::new(&d, party, "RATTATA", 28, seed);
        b.ai_flags = 1; // CHECK_BAD_MOVE
        b.enemy.moves = vec![("TACKLE".into(), 35), ("GROWL".into(), 20)];
        b
    };
    // Both moves start at the decomp's flat 100.
    let scores = mk(3).debug_ai_scores(&d, &c);
    assert!(scores.iter().all(|(_, s)| *s == 100), "flat base ({scores:?})");
    let mut b = mk(3);
    b.enemy_disabled = Some(("TACKLE".into(), 2));
    let scores = b.debug_ai_scores(&d, &c);
    let tackle = scores.iter().find(|(n, _)| n == "TACKLE").unwrap().1;
    assert_eq!(tackle, 0, "a disabled move scores 0 ({scores:?})");
    assert_eq!(b.pick_enemy_move(&d, &c), "GROWL", "so the other move wins");
    let mut b = mk(3);
    b.enemy_tormented = true;
    b.enemy_last_move = Some("TACKLE".into());
    assert_eq!(b.pick_enemy_move(&d, &c), "GROWL", "torment bars the repeat");
    let mut b = mk(3);
    b.enemy_taunted = 2;
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE", "taunt bars the status move");
    let mut b = mk(3);
    b.enemy_encore = Some(("GROWL".into(), 2));
    b.enemy_encore_pos=1;
    assert_eq!(b.pick_enemy_move(&d, &c), "GROWL", "the encore lock leaves one move");
}

#[test]
fn ai_bad_move_discouraged_power_skips_immunity_before_effect_checks() {
    let d = dex(); let c = chart();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "GASTLY", 30, &["TACKLE"])], "SNORLAX", 30, 5);
    b.player.ability = None; b.enemy.ability = None;
    // The native power classification jumps past type checks for these
    // moves. Their own effect branches still apply (Explosion: -1).
    for (name, expected) in [("GROWL", 0), ("TAIL_WHIP", 0), ("SEISMIC_TOSS", 0), ("SONIC_BOOM", 0), ("EXPLOSION", -1), ("FOCUS_PUNCH", 0)] {
        let mv = d.move_(name).unwrap();
        assert_eq!(b.ai_check_bad_move_penalty(&d, &c, mv), expected, "{name}");
    }
    b.player_stages.attack = -6;
    assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_("GROWL").unwrap()), -10, "skip type veto, not the effect script");
    b.player_stages.attack = 0;
    assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_("TACKLE").unwrap()), -10);
    b.player_foresight = true;
    assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_("TACKLE").unwrap()), 0, "TypeCalc honors Foresight");
    b.player.ability = Some("SOUNDPROOF".into());
    for name in ["GROWL", "ROAR", "SING", "SUPERSONIC", "SCREECH", "SNORE", "UPROAR", "METAL_SOUND", "GRASS_WHISTLE"] {
        assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_(name).unwrap()), -10, "{name} is in the native AI sound list");
    }
    for name in ["HYPER_VOICE", "HEAL_BELL", "PERISH_SONG"] {
        assert_eq!(b.ai_check_bad_move_penalty(&d, &c, d.move_(name).unwrap()), 0, "{name} has no AI Soundproof veto even though runtime blocks it");
    }
}

#[test]
fn ai_bad_move_scores_and_power_comparison_include_exhausted_slots() {
    let d = dex(); let c = chart();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, 5);
    b.enemy.ability = None; b.player.ability = None;
    b.player.hp = 4000; b.player.max_hp = 4000;
    b.enemy.moves = vec![("TACKLE".into(), 10), ("BODY_SLAM".into(), 0)]; b.ai_flags = 4;
    let scores = b.debug_ai_scores(&d, &c);
    assert_eq!(scores, vec![("TACKLE".into(), 99), ("BODY_SLAM".into(), 0)]);
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE", "exhausted slots influence power classification but cannot win here");
    b.ai_flags = 1; b.player.ability = Some("WATER_ABSORB".into());
    b.enemy.moves = vec![("SURF".into(), 10), ("GROWL".into(), 10)];
    assert_eq!(b.debug_ai_scores(&d, &c), vec![("SURF".into(), 88), ("GROWL".into(), 100)]);
    assert_eq!(b.pick_enemy_move(&d, &c), "GROWL");
}

#[test]
fn ai_check_bad_move_refuses_wasted_moves() {
    let d = dex();
    let c = chart();
    let mk = |moves: [&str; 2]| {
        let party = vec![Mon::new(&d, "GEODUDE", 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 28, 4);
        b.ai_flags = 1; // CHECK_BAD_MOVE
        b.enemy.moves = vec![(moves[0].into(), 35), (moves[1].into(), 20)];
        b
    };
    let score_of = |b: &mut Battle, name: &str| -> i32 {
        b.debug_ai_scores(&d, &c)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s)
            .unwrap()
    };
    // AI_CBM_AttackDown (:278-282): the target's Attack is already at the
    // floor (the decomp's stage 0, this port's -6) → -10.
    let mut b = mk(["TACKLE", "GROWL"]);
    assert_eq!(score_of(&mut b, "GROWL"), 100, "control: a fresh GROWL is unnudged");
    let mut b = mk(["TACKLE", "GROWL"]);
    b.player_stages.attack = -6;
    assert_eq!(score_of(&mut b, "GROWL"), 90, "a floored stat is -10");
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE", "…and loses to the hit");
    // AI_CBM_LightScreen (:357-359) / AI_CBM_RainDance (:495-498).
    let mut b = mk(["TACKLE", "LIGHT_SCREEN"]);
    b.enemy_light_screen = 3;
    assert_eq!(score_of(&mut b, "LIGHT_SCREEN"), 92, "an up screen is -8");
    let mut b = mk(["TACKLE", "RAIN_DANCE"]);
    b.weather = 1;
    b.weather_turns = 3;
    assert_eq!(score_of(&mut b, "RAIN_DANCE"), 92, "the same weather is -8");
    // AI_CBM_LeechSeed (:414-420).
    let mut b = mk(["TACKLE", "LEECH_SEED"]);
    b.player_seeded = true;
    assert_eq!(score_of(&mut b, "LEECH_SEED"), 90, "already seeded -10");
    let seeded = |species: &str| {
        let party = vec![Mon::new(&d, species, 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 28, 4);
        b.ai_flags = 1;
        b.enemy.moves = vec![("SAND_ATTACK".into(), 15), ("LEECH_SEED".into(), 10)];
        b
    };
    assert_eq!(score_of(&mut seeded("CHARMANDER"), "LEECH_SEED"), 100, "control");
    assert_eq!(score_of(&mut seeded("BULBASAUR"), "LEECH_SEED"), 90, "Grass types -10");
    // AI_CBM_Disable (:422-424) / Encore (:426-428) / Torment (:531-533).
    let mut b = mk(["TACKLE", "DISABLE"]);
    b.player_disabled = Some(("TACKLE".into(), 2));
    assert_eq!(score_of(&mut b, "DISABLE"), 92, "already disabled -8");
    let mut b = mk(["TACKLE", "ENCORE"]);
    b.player_encore = Some(("TACKLE".into(), 2));
    assert_eq!(score_of(&mut b, "ENCORE"), 92, "already encored -8");
    let mut b = mk(["TACKLE", "TORMENT"]);
    b.player_tormented = true;
    assert_eq!(score_of(&mut b, "TORMENT"), 90, "already tormented -10");
    // AI_CBM_Substitute (:409-412): the doll's two penalties.
    let mut b = mk(["TACKLE", "SUBSTITUTE"]);
    b.enemy_sub = 10;
    assert_eq!(score_of(&mut b, "SUBSTITUTE"), 92, "a doll is already out -8");
    let mut b = mk(["TACKLE", "SUBSTITUTE"]);
    b.enemy.hp = b.enemy.max_hp / 5;
    assert_eq!(score_of(&mut b, "SUBSTITUTE"), 90, "below 26% HP -10");
    // AI_CBM_Confuse (:390-395): OWN_TEMPO -10, already confused -5.
    let mut b = mk(["TACKLE", "CONFUSE_RAY"]);
    b.player.ability = Some("OWN_TEMPO".into());
    assert_eq!(score_of(&mut b, "CONFUSE_RAY"), 90, "OWN_TEMPO -10");
    let mut b = mk(["TACKLE", "CONFUSE_RAY"]);
    b.player_confusion = 2;
    assert_eq!(score_of(&mut b, "CONFUSE_RAY"), 95, "already confused -5");
    // AI_CBM_Roar (:337-342): no usable target bench OR SUCTION_CUPS → -10.
    for move_name in ["ROAR", "WHIRLWIND"] {
        let mut no_bench = mk(["TACKLE", move_name]);
        assert_eq!(score_of(&mut no_bench, move_name), 90, "{move_name}: no bench -10");
        let with_bench = |ability: Option<&str>| {
            let mut lead = Mon::new(&d, "OCTILLERY", 25, &["TACKLE"]);
            lead.ability = ability.map(str::to_string);
            let bench = Mon::new(&d, "PIDGEY", 20, &["GUST"]);
            let mut b = Battle::new(&d, vec![lead, bench], "RATTATA", 28, 4);
            b.ai_flags = 1;
            b.enemy.moves = vec![("TACKLE".into(), 35), (move_name.into(), 20)];
            b
        };
        assert_eq!(score_of(&mut with_bench(None), move_name), 100, "{move_name}: bench + normal ability 0");
        assert_eq!(score_of(&mut with_bench(Some("SUCTION_CUPS")), move_name), 90, "{move_name}: SUCTION_CUPS -10");
    }
    // AI_CBM_Explosion (:224-235): the losing trade is -10, the both-last
    // case only -1.
    let mk_boom = |own_bench: bool, foe_bench: bool| {
        let mut party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        if foe_bench {
            party.push(Mon::new(&d, "PIDGEY", 20, &["GUST"]));
        }
        let mut b = Battle::new(&d, party, "RATTATA", 28, 4);
        b.ai_flags = 1;
        b.enemy.moves = vec![("TACKLE".into(), 35), ("SELF_DESTRUCT".into(), 5)];
        if own_bench {
            b.admit_test_enemy(Mon::new(&d, "PIDGEY", 20, &["GUST"]));
        }
        b
    };
    let mut b = mk_boom(false, true);
    assert_eq!(score_of(&mut b, "SELF_DESTRUCT"), 90, "last mon into a bench -10");
    let mut b = mk_boom(false, false);
    assert_eq!(score_of(&mut b, "SELF_DESTRUCT"), 99, "both last -1");
    let mut b = mk_boom(true, true);
    assert_eq!(score_of(&mut b, "SELF_DESTRUCT"), 99, "a bench backs it -1");
}

/// AI_TryToFaint (data/battle_ai_scripts.s:2767-2789) as a bonus on the
/// flat base: a KO move banks +4 (+2 more for a priority strike), the
/// self-KO moves bank nothing (:2781), and a move that neither KOs nor is
/// the strongest loses 1 (:2769-2770).
#[test]
fn ai_try_to_faint_bonus_respects_the_gates() {
    let d = dex();
    let c = chart();
    let mk = |flags: u8, player_hp: u16, moves: [&str; 2]| {
        let party = vec![
            Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"]),
            Mon::new(&d, "PIDGEY", 25, &["GUST"]),
        ];
        let mut b = Battle::new(&d, party, "RATTATA", 28, 8);
        b.ai_flags = flags;
        b.enemy.moves = vec![(moves[0].into(), 35), (moves[1].into(), 25)];
        b.player.hp = player_hp;
        b
    };
    let score_of = |b: &mut Battle, name: &str| -> i32 {
        b.debug_ai_scores(&d, &c)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s)
            .unwrap()
    };
    // Both moves KO the 1-HP target: the plain hit banks +4 while the
    // self-KO move is exempt — the old early-return took whichever KO
    // move sat first in the moveset.
    let mut b = mk(0b100, 1, ["SELF_DESTRUCT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "TACKLE"), 104, "the KO bonus");
    assert_eq!(score_of(&mut b, "SELF_DESTRUCT"), 100, "no bonus for the boom");
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE");
    // Without TRY_TO_FAINT the two tie at 100 — the flag decides.
    let mut b = mk(0, 1, ["SELF_DESTRUCT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "TACKLE"), 100);
    // A KO move with the flag beats a status move; without it they tie.
    let mut b = mk(0b100, 1, ["TACKLE", "GROWL"]);
    assert_eq!(score_of(&mut b, "TACKLE"), 104, "KO over setup");
    assert_eq!(score_of(&mut b, "GROWL"), 100);
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE");
    let mut b = mk(0, 1, ["TACKLE", "GROWL"]);
    assert_eq!(score_of(&mut b, "TACKLE"), 100, "no flag, no bonus");
    // Only SELF_DESTRUCT can KO: it is exempt from the bonus, so it stays
    // at 100 and the plain hit is not penalised either (the boom is
    // excluded from the "most powerful" ranking).
    let mut b = mk(0b100, 40, ["SELF_DESTRUCT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "SELF_DESTRUCT"), 100);
    assert_eq!(score_of(&mut b, "TACKLE"), 100, "the boom doesn't count as stronger");
    // CHECK_BAD_MOVE's veto still reaches it: the last-mon trade is -10.
    let mut b = mk(0b101, 40, ["SELF_DESTRUCT", "TACKLE"]);
    b.admit_test_enemy_bench(Vec::new());
    assert_eq!(score_of(&mut b, "SELF_DESTRUCT"), 90);
    assert_eq!(b.pick_enemy_move(&d, &c), "TACKLE", "the vetoed boom loses");
    // The "not the strongest" -1 (:2769-2770).
    let mut b = mk(0b100, 400, ["TACKLE", "BODY_SLAM"]);
    assert_eq!(score_of(&mut b, "TACKLE"), 99, "weakest non-KO move is -1");
    assert_eq!(score_of(&mut b, "BODY_SLAM"), 100);
    let mut b = mk(0, 400, ["TACKLE", "BODY_SLAM"]);
    assert_eq!(score_of(&mut b, "TACKLE"), 100, "no flag, no -1");
}

/// AI_CV_* — a batch of the per-effect nudges on the flat base, each read
/// off its own script label (the mapping is tabulated in
/// docs/regression-m514/notes.md). `fast` is the player-faster board
/// (PIDGEY 45 vs RATTATA 10), `slow` the player-slower one.
#[test]
fn ai_viability_nudges_follow_the_scripts() {
    let d = dex();
    let c = chart();
    let board = |player_level: u8, enemy_level: u8, moves: [&str; 2]| {
        let party = vec![Mon::new(&d, "PIDGEY", player_level, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", enemy_level, 7);
        b.ai_flags = 3; // CHECK_BAD_MOVE | CHECK_VIABILITY
        b.enemy.moves = vec![(moves[0].into(), 35), (moves[1].into(), 20)];
        b
    };
    let fast = |moves: [&str; 2]| board(45, 10, moves);
    let slow = |moves: [&str; 2]| board(5, 40, moves);
    let score_of = |b: &mut Battle, name: &str| -> i32 {
        b.debug_ai_scores(&d, &c)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s)
            .unwrap()
    };
    assert!(fast(["TACKLE", "TACKLE"]).ai_target_faster());
    assert!(!slow(["TACKLE", "TACKLE"]).ai_target_faster());
    // AI_CV_SuperFang (:1514-1519): -1 once the target is at half HP.
    let mut b = fast(["TACKLE", "SUPER_FANG"]);
    assert_eq!(score_of(&mut b, "SUPER_FANG"), 100, "healthy target");
    let mut b = fast(["TACKLE", "SUPER_FANG"]);
    b.player.hp = b.player.max_hp / 2;
    assert_eq!(score_of(&mut b, "SUPER_FANG"), 99, "half HP target -1");
    // AI_CV_Paralyze (:1622-1633): +3 against a faster target — with the
    // script's 8% `if_random_less_than 20` no-op showing up across seeds.
    let mut paralysed = std::collections::BTreeSet::new();
    for seed in 0..32u32 {
        let party = vec![Mon::new(&d, "PIDGEY", 45, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 10, seed);
        b.ai_flags = 3;
        b.enemy.moves = vec![("TACKLE".into(), 35), ("THUNDER_WAVE".into(), 20)];
        paralysed.insert(score_of(&mut b, "THUNDER_WAVE"));
    }
    assert_eq!(
        paralysed,
        std::collections::BTreeSet::from([100, 103]),
        "faster target: +3, or 0 on the script's 8% branch"
    );
    let mut b = slow(["TACKLE", "THUNDER_WAVE"]);
    assert_eq!(score_of(&mut b, "THUNDER_WAVE"), 100, "slower target above 70% HP");
    let mut b = slow(["TACKLE", "THUNDER_WAVE"]);
    b.enemy.hp = b.enemy.max_hp / 2;
    assert_eq!(score_of(&mut b, "THUNDER_WAVE"), 99, "slower target below 70%: -1");
    // AI_CV_SpeedUp (:973-983) and AI_CV_SpeedDown (:1186-1196).
    let mut b = slow(["TACKLE", "AGILITY"]);
    assert_eq!(score_of(&mut b, "AGILITY"), 97, "a slower user's agility -3");
    // SCARY_FACE is the *target's* speed: a faster player is worth +2
    // (73%), and the user already being faster is the -3 case.
    let mut scary = std::collections::BTreeSet::new();
    for seed in 0..32u32 {
        let party = vec![Mon::new(&d, "PIDGEY", 45, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 10, seed);
        b.ai_flags = 3;
        b.enemy.moves = vec![("TACKLE".into(), 35), ("SCARY_FACE".into(), 20)];
        scary.insert(score_of(&mut b, "SCARY_FACE"));
    }
    assert_eq!(
        scary,
        std::collections::BTreeSet::from([100, 102]),
        "a faster target is worth +2"
    );
    let mut b = slow(["TACKLE", "SCARY_FACE"]);
    assert_eq!(score_of(&mut b, "SCARY_FACE"), 97, "the user already leads: -3");
    // AI_CV_Recharge (:1694-1708).
    let mut b = slow(["TACKLE", "HYPER_BEAM"]);
    assert_eq!(score_of(&mut b, "HYPER_BEAM"), 100, "slower user above 60% HP");
    let mut b = fast(["TACKLE", "HYPER_BEAM"]);
    assert_eq!(score_of(&mut b, "HYPER_BEAM"), 99, "faster user above 40% HP -1");
    // AI_CV_Snore (:1894-1896).
    let mut b = fast(["TACKLE", "SNORE"]);
    b.enemy_status = StatusCondition::Sleep(2);
    assert_eq!(score_of(&mut b, "SNORE"), 102, "+2 while asleep");
    // AI_CV_HealBell (:1956-1962): -5 with nothing to cure.
    let mut b = fast(["TACKLE", "HEAL_BELL"]);
    assert_eq!(score_of(&mut b, "HEAL_BELL"), 95, "nothing to cure -5");
    // AI_CV_Toxic (:1428-1448) — LEECH_SEED lands on the same script, and
    // its 50/50 arms never push the score above the base.
    let mut b = fast(["TACKLE", "LEECH_SEED"]);
    assert!(score_of(&mut b, "LEECH_SEED") <= 100, "Toxic's -3 arms");
    // AI_CV_HighCrit (:1535-1547): SLASH can bank +1, never a penalty.
    let mut b = fast(["TACKLE", "SLASH"]);
    assert!(score_of(&mut b, "SLASH") >= 100);
    // AI_CV_OneHitKO (:1511-1512) is an empty script: with the CV pass
    // alone FISSURE keeps the flat base.
    let mut b = fast(["TACKLE", "FISSURE"]);
    b.ai_flags = 2; // CHECK_VIABILITY alone
    assert_eq!(score_of(&mut b, "FISSURE"), 100, "the CV pass adds nothing");
    // AI_CV_EvasionDown (:1296-1309) — SWEET_SCENT, and the "wasted move"
    // side of it: the target's evasion is already floored.
    let mut b = fast(["TACKLE", "SWEET_SCENT"]);
    assert!(score_of(&mut b, "SWEET_SCENT") <= 100);
    b.player_stages.evasion = -6;
    assert_eq!(score_of(&mut b, "SWEET_SCENT"), 90 - 2, "CBM's floor -10 then CV's -2");
}

/// M557: the second half of the `AI_CV_*` family. Each assertion pins the
/// script's own numbers (the arms in `ai_check_viability_penalty` name
/// their `data/battle_ai_scripts.s` line ranges). The CV pass runs alone
/// (`ai_flags = 2`), so a neutral move scores exactly 100.
#[test]
fn ai_cv_family_two_fixed_scores() {
    let d = dex();
    let c = chart();
    // `fast`: the player leads (PIDGEY 45 vs RATTATA 10) → `faster` is
    // true / `if_user_faster` false. `slow` flips both.
    let mk = |player_level: u8, enemy_level: u8, moves: [&str; 2]| {
        let party = vec![Mon::new(&d, "PIDGEY", player_level, &["TACKLE"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", enemy_level, &["TACKLE"])],
            "TESTER".into(),
            7,
        );
        b.ai_flags = 2; // CHECK_VIABILITY alone
        b.enemy.moves = vec![(moves[0].into(), 30), (moves[1].into(), 30)];
        b
    };
    let fast = |moves: [&str; 2]| mk(45, 10, moves);
    let slow = |moves: [&str; 2]| mk(5, 40, moves);
    let score_of = |b: &mut Battle, name: &str| -> i32 {
        b.debug_ai_scores(&d, &c)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s)
            .unwrap()
    };
    // AI_CV_Bide (:1350-1355): -2 unless the user is above 90% HP.
    let mut b = fast(["BIDE", "TACKLE"]);
    assert_eq!(score_of(&mut b, "BIDE"), 100, "healthy bider");
    let mut b = fast(["BIDE", "TACKLE"]);
    b.enemy.hp = b.enemy.max_hp / 2;
    assert_eq!(score_of(&mut b, "BIDE"), 98, "hurt bider -2");
    // AI_CV_BellyDrum (:2202-2210).
    let mut b = fast(["BELLY_DRUM", "TACKLE"]);
    b.enemy.hp = b.enemy.max_hp / 2;
    assert_eq!(score_of(&mut b, "BELLY_DRUM"), 98);
    // AI_CV_Endure (:2081-2094).
    let mut b = fast(["ENDURE", "TACKLE"]);
    assert_eq!(score_of(&mut b, "ENDURE"), 100, "healthy: no nudge");
    let mut b = fast(["ENDURE", "TACKLE"]);
    b.enemy.hp = (b.enemy.max_hp / 50).max(1);
    assert_eq!(score_of(&mut b, "ENDURE"), 99, "about to die -1");
    // AI_CV_FakeOut (:2374-2376) / AI_CV_SleepTalk (:1905-1908): flat +2.
    let mut b = fast(["FAKE_OUT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "FAKE_OUT"), 102);
    let mut b = fast(["SLEEP_TALK", "TACKLE"]);
    assert_eq!(score_of(&mut b, "SLEEP_TALK"), 102);
    // AI_CV_Refresh (:2658-2666): the *foe's* HP is the gate.
    let mut b = fast(["REFRESH", "TACKLE"]);
    assert_eq!(score_of(&mut b, "REFRESH"), 100);
    b.player.hp = b.player.max_hp / 2;
    assert_eq!(score_of(&mut b, "REFRESH"), 99, "hurt foe -1");
    // AI_CV_Endeavor (:2615-2631).
    let mut b = slow(["ENDEAVOR", "TACKLE"]);
    b.enemy.hp = b.enemy.max_hp / 4;
    assert_eq!(score_of(&mut b, "ENDEAVOR"), 101, "hurt user, healthy foe: +1");
    let mut b = fast(["ENDEAVOR", "TACKLE"]);
    assert_eq!(score_of(&mut b, "ENDEAVOR"), 99, "user leads but is hurt");
    // AI_CV_BrickBreak (:2595-2603).
    let mut b = slow(["BRICK_BREAK", "TACKLE"]);
    assert_eq!(score_of(&mut b, "BRICK_BREAK"), 100, "no screen up");
    let mut b = slow(["BRICK_BREAK", "TACKLE"]);
    b.player_reflect = 3;
    assert_eq!(score_of(&mut b, "BRICK_BREAK"), 101, "the foe's REFLECT +1");
    // AI_CV_Roar (:1357-1371) / AI_CV_Haze (:1311-1348): both read the
    // foe's / the user's raised stats.
    let mut b = slow(["ROAR", "TACKLE"]);
    assert_eq!(score_of(&mut b, "ROAR"), 97, "nothing boosted: -3");
    let mut b = slow(["ROAR", "TACKLE"]);
    b.player_stages.attack = 5;
    assert!(matches!(score_of(&mut b, "ROAR"), 100 | 102), "a boosted foe");
    let mut b = slow(["HAZE", "TACKLE"]);
    assert_eq!(score_of(&mut b, "HAZE"), 100, "nothing to reset");
    // AI_CV_MudSport/WaterSport (:2701-2717 / :2735-2751).
    let electric = |moves: [&str; 2]| {
        let party = vec![Mon::new(&d, "PIKACHU", 20, &["TACKLE"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 20, &["TACKLE"])],
            "TESTER".into(),
            7,
        );
        b.ai_flags = 2;
        b.enemy.moves = vec![(moves[0].into(), 30), (moves[1].into(), 30)];
        b
    };
    assert_eq!(score_of(&mut electric(["MUD_SPORT", "TACKLE"]), "MUD_SPORT"), 101,
        "an Electric foe is worth the mud");
    assert_eq!(score_of(&mut fast(["MUD_SPORT", "TACKLE"]), "MUD_SPORT"), 99,
        "no Electric foe: -1");
    assert_eq!(score_of(&mut electric(["WATER_SPORT", "TACKLE"]), "WATER_SPORT"), 99,
        "no Fire foe: -1");
    // AI_CV_DragonDance (:2753-2764): only the faster-target branch is
    // deterministic.
    let mut b = slow(["DRAGON_DANCE", "TACKLE"]);
    assert_eq!(score_of(&mut b, "DRAGON_DANCE"), 100, "healthy user");
    // AI_CV_Thief (:1964-1975) and AI_CV_Recycle (:2562-2573): the empty
    // cases are the deterministic halves.
    let mut b = fast(["THIEF", "TACKLE"]);
    assert_eq!(score_of(&mut b, "THIEF"), 98, "bare-handed foe: -2");
    let mut b = fast(["RECYCLE", "TACKLE"]);
    assert_eq!(score_of(&mut b, "RECYCLE"), 98, "nothing eaten: -2");
    // AI_CV_Trick (:2448-2470): a Choice Band for a plain item is +5.
    let mut b = fast(["TRICK", "TACKLE"]);
    b.enemy.held_item = Some("CHOICE_BAND".into());
    b.player.held_item = Some("LEFTOVERS".into());
    assert_eq!(score_of(&mut b, "TRICK"), 105);
    let mut b = fast(["TRICK", "TACKLE"]);
    assert_eq!(score_of(&mut b, "TRICK"), 97, "nothing to give: -3");
    // AI_CV_Conversion (:1373-1383).
    let mut b = fast(["CONVERSION", "TACKLE"]);
    assert_eq!(score_of(&mut b, "CONVERSION"), 100, "full HP, first turn");
    let mut b = fast(["CONVERSION", "TACKLE"]);
    b.enemy.hp = b.enemy.max_hp / 2;
    assert_eq!(score_of(&mut b, "CONVERSION"), 98, "hurt user -2");
    // AI_CV_KnockOff (:2605-2613) / AI_CV_Imprison (:2649-2656): the first
    // turn takes the deterministic path.
    let mut b = fast(["KNOCK_OFF", "TACKLE"]);
    assert_eq!(score_of(&mut b, "KNOCK_OFF"), 100, "first turn");
    let mut b = fast(["IMPRISON", "TACKLE"]);
    assert_eq!(score_of(&mut b, "IMPRISON"), 100, "first turn");
    // AI_CV_Protect (:2014-2060): a fresh shield against a foe with no
    // LOCK_ON is +2 (Protect4 returns early while the counter is 0).
    let mut b = fast(["PROTECT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "PROTECT"), 102);
    let mut b = fast(["PROTECT", "TACKLE"]);
    b.enemy_protect_uses = 2;
    assert_eq!(score_of(&mut b, "PROTECT"), 98, "a third shield in a row -2");
    // AI_CV_Counter (:1725-1779) / AI_CV_MirrorCoat (:2243-2297): a
    // helpless foe cannot be countered (-1).
    let mut b = fast(["COUNTER", "TACKLE"]);
    b.player_status = StatusCondition::Sleep(2);
    assert_eq!(score_of(&mut b, "COUNTER"), 99);
    let mut b = fast(["MIRROR_COAT", "TACKLE"]);
    b.player_status = StatusCondition::Sleep(2);
    assert_eq!(score_of(&mut b, "MIRROR_COAT"), 99);
    // AI_CV_SemiInvulnerable (:2324-2366): -1 while the foe has no
    // PROTECT to hide from.
    let mut b = fast(["FLY", "TACKLE"]);
    assert_eq!(score_of(&mut b, "FLY"), 99);
    // AI_CV_ChargeUpMove (:2310-2322). SOLAR_BEAM is 0.25× against a
    // Flying target, so this board uses an Electric one (neutral) to
    // reach the HP half of the script.
    let neutral = |moves: [&str; 2]| {
        let party = vec![Mon::new(&d, "PIKACHU", 20, &["TACKLE"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 20, &["TACKLE"])],
            "TESTER".into(),
            7,
        );
        b.ai_flags = 2;
        b.enemy.moves = vec![(moves[0].into(), 30), (moves[1].into(), 30)];
        b
    };
    let mut b = neutral(["SOLAR_BEAM", "TACKLE"]);
    assert_eq!(score_of(&mut b, "SOLAR_BEAM"), 100, "healthy user");
    let mut b = neutral(["SOLAR_BEAM", "TACKLE"]);
    b.enemy.hp = b.enemy.max_hp / 4;
    assert_eq!(score_of(&mut b, "SOLAR_BEAM"), 99, "hurt user -1");
    // …and the resisted case is the -2 arm.
    let mut b = fast(["SOLAR_BEAM", "TACKLE"]);
    assert_eq!(score_of(&mut b, "SOLAR_BEAM"), 98, "0.25× against the foe -2");
    // AI_CV_SpitUp (:2378-2385).
    let mut b = fast(["SPIT_UP", "TACKLE"]);
    assert_eq!(score_of(&mut b, "SPIT_UP"), 100, "no stockpile");
    // AI_CV_VitalThrow (:1635-1646) and AI_CV_AlwaysHit (:1112-1127).
    let mut b = fast(["VITAL_THROW", "TACKLE"]);
    assert_eq!(score_of(&mut b, "VITAL_THROW"), 100, "the user leads");
    let mut b = fast(["SWIFT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "SWIFT"), 100, "neutral accuracy/evasion");
    // AI_CV_Foresight (:2062-2079): a non-Ghost seer sees nothing.
    let mut b = fast(["FORESIGHT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "FORESIGHT"), 98);
    // AI_CV_SpeedDownFromChance (:1180-1196): only ICY_WIND & co. reach
    // the SpeedDown body — useless while the foe is already slower, worth
    // +2 on 73% of the draws when it leads.
    let mut b = slow(["ICY_WIND", "TACKLE"]);
    assert_eq!(score_of(&mut b, "ICY_WIND"), 97, "the user already leads: -3");
    let mut icy = std::collections::BTreeSet::new();
    for seed in 0..24u32 {
        let party = vec![Mon::new(&d, "PIDGEY", 45, &["TACKLE"])];
        let mut b = Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 10, &["TACKLE"])],
            "TESTER".into(),
            seed,
        );
        b.ai_flags = 2;
        b.enemy.moves = vec![("ICY_WIND".into(), 30), ("TACKLE".into(), 30)];
        icy.insert(score_of(&mut b, "ICY_WIND"));
    }
    assert_eq!(
        icy,
        std::collections::BTreeSet::from([100, 102]),
        "the foe leads: +2 (or the script's 27% no-op)"
    );
    // AI_CV_Pursuit (:2139-2157) and AI_CV_DestinyBond (:1910-1928).
    let mut b = fast(["PURSUIT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "PURSUIT"), 100, "first turn: no nudge");
    let mut b = fast(["DESTINY_BOND", "TACKLE"]);
    assert_eq!(score_of(&mut b, "DESTINY_BOND"), 99, "the foe leads: -1");
    // AI_CV_BatonPass (:2096-2137): nothing raised, nothing to pass.
    let mut b = fast(["BATON_PASS", "TACKLE"]);
    assert_eq!(score_of(&mut b, "BATON_PASS"), 98);
    // AI_CV_Facade (:2405-2411) and AI_CV_SmellingSalt (:2438-2446): the
    // Vanilla quirks — Facade reads the *foe's* status.
    let mut b = fast(["FACADE", "TACKLE"]);
    assert_eq!(score_of(&mut b, "FACADE"), 100, "clean foe");
    let mut b = fast(["FACADE", "TACKLE"]);
    b.player_status = StatusCondition::Poison;
    assert_eq!(score_of(&mut b, "FACADE"), 101, "a statused foe (the quirk)");
    let mut b = fast(["SMELLING_SALT", "TACKLE"]);
    b.player_status = StatusCondition::Paralysis;
    assert_eq!(score_of(&mut b, "SMELLING_SALT"), 101);
    // AI_CV_Eruption (:2633-2647) over the HpScaled family: the *foe's*
    // HP is the gate (the user's own HP is what powers the move).
    let mut b = slow(["ERUPTION", "TACKLE"]);
    assert_eq!(score_of(&mut b, "ERUPTION"), 100, "healthy foe");
    let mut b = slow(["ERUPTION", "TACKLE"]);
    b.player.hp = b.player.max_hp / 2;
    assert_eq!(score_of(&mut b, "ERUPTION"), 99, "hurt foe: -1");
    // AI_CV_Overheat (:2719-2733) / AI_CV_Superpower (:2522-2537): the
    // self-drop is only worth it while the user is healthy.
    let mut b = slow(["OVERHEAT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "OVERHEAT"), 100, "the user leads and is healthy");
    let mut b = fast(["OVERHEAT", "TACKLE"]);
    assert_eq!(score_of(&mut b, "OVERHEAT"), 100, "the foe leads: Overheat2, still healthy");
    let mut b = slow(["OVERHEAT", "TACKLE"]);
    b.enemy.hp = b.enemy.max_hp / 2;
    assert_eq!(score_of(&mut b, "OVERHEAT"), 99, "hurt user, the user leads: -1");
    let mut b = slow(["SUPERPOWER", "TACKLE"]);
    b.enemy_stages.attack = -1; // < neutral +6 in the decomp's scale
    assert_eq!(score_of(&mut b, "SUPERPOWER"), 99, "a lowered Attack -1");
}

/// M557: the same family where the scripts' own `if_random_less_than`
/// decides — the score *sets* across seeds are the assertion.
#[test]
fn ai_cv_family_two_seeded() {
    let d = dex();
    let c = chart();
    // `scores(move, player_level, enemy_level, tweak)` scans seeds and
    // returns every score the CV pass produced for that move.
    let scores = |name: &str,
                  player_level: u8,
                  enemy_level: u8,
                  tweak: &dyn Fn(&mut Battle)|
     -> std::collections::BTreeSet<i32> {
        let mut out = std::collections::BTreeSet::new();
        for seed in 0..24u32 {
            let party = vec![Mon::new(&d, "PIDGEY", player_level, &["TACKLE"])];
            let mut b = Battle::new_trainer(
                &d,
                party,
                vec![Mon::new(&d, "RATTATA", enemy_level, &["TACKLE"])],
                "TESTER".into(),
                seed,
            );
            b.ai_flags = 2; // CHECK_VIABILITY alone
            b.enemy.moves = vec![(name.into(), 30), ("TACKLE".into(), 30)];
            tweak(&mut b);
            out.insert(
                b.debug_ai_scores(&d, &c)
                    .into_iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, s)| s)
                    .unwrap(),
            );
        }
        out
    };
    let set = |v: &[i32]| v.iter().copied().collect::<std::collections::BTreeSet<i32>>();
    // 45 vs 10: the player leads. 5 vs 40: the player trails.
    let fast = 45;
    let slow = 5;
    // AI_CV_LockOn (:1898-1903).
    assert_eq!(scores("LOCK_ON", fast, 10, &|_| {}), set(&[100, 102]));
    // AI_CV_Encore (:1793-1809): a harmless last move is never worth
    // encoring, and a leading target is refused outright.
    assert_eq!(scores("ENCORE", fast, 10, &|_| {}), set(&[98]), "the foe leads: -2");
    assert_eq!(
        scores("ENCORE", slow, 40, &|b: &mut Battle| b.debug_set_player_last_move("TOXIC")),
        set(&[100, 103]),
        "a resisted setup move is worth +3 on 89% of the draws"
    );
    // AI_CV_MirrorMove (:844-859).
    assert_eq!(
        scores("MIRROR_MOVE", slow, 40, &|b: &mut Battle| b
            .debug_set_player_last_move("TOXIC")),
        set(&[100, 102])
    );
    assert_eq!(
        scores("MIRROR_MOVE", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("TOXIC")),
        set(&[100]),
        "the foe leads: no +2"
    );
    assert_eq!(
        scores("MIRROR_MOVE", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("TACKLE")),
        set(&[99, 100]),
        "nothing worth copying"
    );
    // AI_CV_ChangeSelfAbility (:2486-2501).
    assert_eq!(
        scores("SKILL_SWAP", fast, 10, &|b: &mut Battle| b.player.ability =
            Some("WONDER_GUARD".into())),
        set(&[100, 102])
    );
    assert_eq!(scores("SKILL_SWAP", fast, 10, &|_| {}), set(&[100]), "nothing to take");
    assert_eq!(
        scores("SKILL_SWAP", fast, 10, &|b: &mut Battle| b.enemy.ability =
            Some("SPEED_BOOST".into())),
        set(&[99]),
        "my own ability is already good: -1"
    );
    // AI_CV_MagicCoat (:2539-2560): a hurt foe, past the first turn.
    assert_eq!(
        scores("MAGIC_COAT", fast, 10, &|b: &mut Battle| {
            b.battle_turn = 3;
            b.player.hp = b.player.max_hp / 5;
        }),
        set(&[98, 99, 100])
    );
    // AI_CV_PsychUp (:2212-2241). A neutral stat counts as "less than 7"
    // in the decomp's 0..12 scale, so the user's own line decides which
    // of the three tails runs.
    let foe_pumped = |b: &mut Battle| {
        b.player_stages.attack = 5; // the foe is at +5
        b.enemy_stages.attack = 2; // …and my own four are already up
        b.enemy_stages.defense = 2;
        b.enemy_stages.sp_atk = 2;
        b.enemy_stages.sp_def = 2;
    };
    assert_eq!(
        scores("PSYCH_UP", fast, 10, &|b: &mut Battle| {
            foe_pumped(b);
        }),
        set(&[101]),
        "only Evasion is still behind: +1"
    );
    assert_eq!(
        scores("PSYCH_UP", fast, 10, &|b: &mut Battle| {
            foe_pumped(b);
            b.enemy_stages.evasion = 1;
        }),
        set(&[98, 100]),
        "nothing left to copy: the 19% no-op or -2"
    );
    assert_eq!(scores("PSYCH_UP", fast, 10, &|_| {}), set(&[98]), "an unboosted foe -2");
    // AI_CV_Curse (:1987-2012): the Ghost half is deterministic, the
    // Defence half walks its own ladder.
    let ghost_type = d.type_id("TYPE_GHOST").unwrap();
    let ghost = |b: &mut Battle| b.enemy.type_ids = vec![ghost_type];
    assert_eq!(scores("CURSE", fast, 10, &ghost), set(&[100]), "a Ghost at full health");
    assert_eq!(
        scores("CURSE", fast, 10, &|b: &mut Battle| {
            ghost(b);
            b.enemy.hp = b.enemy.max_hp / 2;
        }),
        set(&[99]),
        "a hurt Ghost curses the foe"
    );
    assert_eq!(
        scores("CURSE", fast, 10, &|_| {}),
        set(&[100, 101, 102, 103]),
        "a non-Ghost trades Speed for Defence, up to three points"
    );
    // AI_CV_SpitUp (:2378-2385) / AI_CV_Recycle (:2562-2573) /
    // AI_CV_Thief (:1964-1975).
    assert_eq!(
        scores("SPIT_UP", fast, 10, &|b: &mut Battle| b.enemy_stockpile = 2),
        set(&[100, 102])
    );
    assert_eq!(
        scores("RECYCLE", fast, 10, &|b: &mut Battle| b.enemy_last_consumed =
            Some("LUM_BERRY".into())),
        set(&[100, 101])
    );
    assert_eq!(
        scores("THIEF", fast, 10, &|b: &mut Battle| b.player.held_item =
            Some("LEFTOVERS".into())),
        set(&[100, 101])
    );
    // AI_CV_Pursuit (:2139-2157) past the first turn, and AI_CV_KnockOff
    // (:2605-2613) / AI_CV_Imprison (:2649-2656) on turn 2.
    let ghost_pursuit = |b: &mut Battle| {
        b.battle_turn = 2;
        b.player.type_ids = vec![ghost_type];
    };
    assert_eq!(scores("PURSUIT", fast, 10, &ghost_pursuit), set(&[100, 101]));
    assert_eq!(
        scores("KNOCK_OFF", fast, 10, &|b: &mut Battle| b.battle_turn = 2),
        set(&[100, 101])
    );
    assert_eq!(
        scores("IMPRISON", fast, 10, &|b: &mut Battle| b.battle_turn = 2),
        set(&[100, 102])
    );
    // AI_CV_Roar (:1357-1371) against a boosted foe.
    assert_eq!(
        scores("ROAR", slow, 40, &|b: &mut Battle| b.player_stages.attack = 5),
        set(&[100, 102])
    );
    // AI_CV_Foresight (:2062-2079): a Ghost seer has something to do.
    assert_eq!(
        scores("FORESIGHT", fast, 10, &|b: &mut Battle| b.enemy.type_ids = vec![ghost_type]),
        set(&[100, 102]),
        "a Ghost seer has something to do"
    );
    // AI_CV_Protect (:2014-2060): LOCK_ON pierces it, a statused foe does
    // not.
    assert_eq!(
        scores("PROTECT", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("LOCK_ON")),
        set(&[100]),
        "nothing to shield against"
    );
    assert_eq!(
        scores("PROTECT", fast, 10, &|b: &mut Battle| {
            b.debug_set_player_last_move("LOCK_ON");
            // The script's STATUS1_TOXIC_POISON, which this port keeps as
            // the toxic accumulator (a plain poison leaves it at 0).
            b.player_status = StatusCondition::Poison;
            b.player_toxic_turns = 1;
        }),
        set(&[102]),
        "a badly poisoned foe that cannot pierce it: +2"
    );
    // AI_CV_SemiInvulnerable (:2324-2366): the foe having used PROTECT
    // opens the script; a poisoned foe is worth the stall.
    assert_eq!(
        scores("FLY", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("PROTECT")),
        set(&[100])
    );
    assert_eq!(
        scores("FLY", fast, 10, &|b: &mut Battle| {
            b.debug_set_player_last_move("PROTECT");
            b.player_toxic_turns = 1;
        }),
        set(&[100, 101])
    );
    // AI_CV_ChargeUpMove (:2310-2322): a foe with PROTECT in its history
    // is the -2 arm.
    assert_eq!(
        scores("SOLAR_BEAM", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("PROTECT")),
        set(&[98])
    );
    // AI_CV_Counter (:1725-1779) / AI_CV_MirrorCoat (:2243-2297): the last
    // move's side decides.
    assert_eq!(
        scores("COUNTER", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("TACKLE")),
        set(&[100, 101]),
        "a physical last move can be countered"
    );
    assert_eq!(
        scores("MIRROR_COAT", fast, 10, &|b: &mut Battle| b
            .debug_set_player_last_move("TACKLE")),
        set(&[99]),
        "…and cannot be mirrored"
    );
    // AI_CV_FocusPunch (:2413-2436) and AI_CV_Endure (:2081-2094).
    assert_eq!(
        scores("FOCUS_PUNCH", fast, 10, &|b: &mut Battle| b.player_status =
            StatusCondition::Sleep(2)),
        set(&[101])
    );
    assert_eq!(scores("FOCUS_PUNCH", fast, 10, &|_| {}), set(&[100]), "turn 1");
    assert_eq!(
        scores("ENDURE", fast, 10, &|b: &mut Battle| b.enemy.hp = b.enemy.max_hp / 5),
        set(&[100, 101])
    );
    // AI_CV_Flail (:1930-1954) and AI_CV_DestinyBond (:1910-1928).
    assert_eq!(
        scores("FLAIL", fast, 10, &|b: &mut Battle| b.enemy.hp = b.enemy.max_hp / 3),
        set(&[100, 101])
    );
    // …and the same script's user-faster half wants the HP between 8%
    // and 20% before the draw decides.
    assert_eq!(
        scores("REVERSAL", slow, 40, &|b: &mut Battle| b.enemy.hp = b.enemy.max_hp / 7),
        set(&[100, 101])
    );
    assert_eq!(
        scores("REVERSAL", slow, 40, &|b: &mut Battle| b.enemy.hp = b.enemy.max_hp / 3),
        set(&[100]),
        "32% is above the 20% line: nothing to gain yet"
    );
    assert_eq!(
        scores("DESTINY_BOND", slow, 40, &|b: &mut Battle| b.enemy.hp =
            b.enemy.max_hp / 5),
        set(&[99, 100, 101, 102, 103]),
        "the -1 opens, then each HP step adds a point (plus the last +2)"
    );
    // AI_CV_Snatch (:2668-2699) on turn 2.
    assert_eq!(
        scores("SNATCH", slow, 40, &|b: &mut Battle| b.battle_turn = 2),
        set(&[98, 100])
    );
}

/// A soft A/B for the flat-model rewrite: with CHECK_BAD_MOVE alone the
/// un-penalised moves all sit at 100, so the pick is a draw; the script's
/// penalties are what steers it.
#[test]
fn ai_picks_randomly_among_the_unpenalised() {
    let d = dex();
    let c = chart();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..32u32 {
        let party = vec![Mon::new(&d, "GEODUDE", 25, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "RATTATA", 28, seed);
        b.ai_flags = 1;
        b.enemy.moves = vec![("GROWL".into(), 20), ("TAIL_WHIP".into(), 30)];
        seen.insert(b.pick_enemy_move(&d, &c));
    }
    assert!(
        seen.contains("GROWL") && seen.contains("TAIL_WHIP"),
        "the flat 100 base makes every un-penalised move equally likely ({seen:?})"
    );
}

/// The AI's damage estimates carry the 85..100% `simulatedRNG` roll
/// (battle_ai_script_commands.c:305-311) — it decides the TryToFaint arms,
/// so the same board can flip across seeds.
#[test]
fn ai_damage_estimates_roll() {
    let d = dex();
    let c = chart();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..64u32 {
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = Battle::new(&d, party, "RATTATA", 28, seed);
        b.ai_flags = 0b100; // TRY_TO_FAINT alone
        b.enemy.moves = vec![("TACKLE".into(), 25), ("GROWL".into(), 20)];
        // Park the target's HP inside the roll's band: the KO (+4) lands
        // only on the high draws of `simulatedRNG`
        // (battle_ai_script_commands.c:1500-1503).
        let mv = d.move_("TACKLE").unwrap().clone();
        let target = badge_boosted(&b.player, true, b.badges);
        let (dmg, _) = firered_data::battle::calc_damage_ctx(
            &d, &c, &b.enemy, &b.enemy_stages, b.enemy_status, &target,
            &b.player_stages, &mv,
        );
        b.player.hp = (dmg as f64 * 0.92) as u16;
        seen.insert(b.pick_enemy_move(&d, &c));
    }
    assert!(seen.contains("TACKLE"), "the high rolls KO ({seen:?})");
    assert!(seen.contains("GROWL"), "the low rolls tie instead ({seen:?})");
}

#[test]
fn action_menu_preselects_turn_number_and_opponent_ai_before_move_selection() {
    let d = dex();
    let c = chart();
    let mut b = Battle::new_trainer(
        &d,
        vec![Mon::new(&d, "CHARMANDER", 5, &["SAND_ATTACK", "GROWL"])],
        vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE", "TAIL_WHIP"])],
        "RIVAL".into(),
        3,
    );
    b.configure_early_rival(3);
    b.player.speed = 20;
    b.enemy.speed = 10;
    b.phase = BattlePhase::Menu;
    let before_menu = b.rng.calls();
    b.update(&d, &c, &InputState::new());
    let after_preselect = b.rng.calls();
    assert!(after_preselect > before_menu, "HandleTurnActionSelectionState runs turn number + opponent AI");
    // Cursor moves, FIGHT, and B-cancel back to Action Menu must not re-roll.
    let mut input = InputState::new();
    input.press(GbButton::A); // FIGHT
    b.update(&d, &c, &input);
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    assert_eq!(b.rng.calls(), after_preselect, "opening FIGHT draws no RNG");
    let mut cancel = InputState::new();
    cancel.press(GbButton::B);
    b.update(&d, &c, &cancel);
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.rng.calls(), after_preselect, "cancelling back to Action Menu does not re-roll AI");
    let mut fight = InputState::new();
    fight.press(GbButton::A);
    b.update(&d, &c, &fight);
    let mut confirm = InputState::new();
    confirm.press(GbButton::A); // select SAND_ATTACK
    b.update(&d, &c, &confirm);
    assert_eq!(b.rng.calls(), after_preselect, "confirming SAND_ATTACK in Oak tutorial draws 0 extra RNG");
}
