use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = 400;
    m.hp = 400;
    m
}

/// Slot 0 carries the tested move and acts first; the other three
/// battlers are inert (SPLASH / SWORDS_DANCE) so the only HP movement
/// in a turn comes from the move under test.
fn session(seed: u32, player_moves: &[&str], enemy_moves: &[&str]) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", player_moves, 200),
        strong("SQUIRTLE", &["SWORDS_DANCE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", enemy_moves, 10),
            strong("RATTATA", enemy_moves, 20),
        ],
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

fn inert() -> DoubleBattle {
    session(42, &["SPLASH"], &["SPLASH"])
}

fn crit(b: &DoubleBattle) -> bool {
    b.messages.iter().any(|m| m.contains("critical hit"))
}

/// SURF (MOVE_TARGET_BOTH) halves both hits while both foes are up:
/// `damage /= 2` inside CalculateBaseDamage, pokemon.c:2553 (physical)
/// / 2604 (special), gated on CountAliveMonsInBattle(DEF_SIDE) == 2.
#[test]
fn target_both_halves_with_two_foes_up() {
    let d = dex();
    let c = chart();
    let surf = d.move_("SURF").unwrap().clone();
    for seed in 0..40u32 {
        let mut b = inert();
        b.player[0].mon.moves = vec![("SURF".to_string(), 15)];
        b.rng = firered_data::EncounterRng::new(seed * 31 + 5);
        let before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
        b.choose_action(&d, &c, 0, "SURF", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if crit(&b) {
            continue;
        }
        let hit0 = (before[0] - b.enemy[0].mon.hp) as u32;
        let hit1 = (before[1] - b.enemy[1].mon.hp) as u32;
        for (slot, hit) in [hit0, hit1].into_iter().enumerate() {
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
                &b.enemy[slot].mon, &b.enemy[slot].stages, &surf,
            );
            // In this neutral, non-STAB fixture CalculateBaseDamage divides
            // before adding the final two points; each foe has its own SpDef.
            let maximum = (u32::from(base) - 2) / 2 + 2;
            assert!((maximum * 85 / 100..=maximum).contains(&hit), "foe {slot}: {hit} of {maximum}");
        }
        return;
    }
    panic!("no crit-free SURF in 40 seeds");
}

/// CountAliveMonsInBattle counts occupied banks. A first-target knockout
/// leaves its bank occupied until HandleFaintedMonActions after the sweep.
#[test]
fn target_both_halving_survives_a_ko_during_the_same_move() {
    let d = dex();
    let c = chart();
    let surf = d.move_("SURF").unwrap().clone();
    for seed in 0..40u32 {
        let mut b = inert();
        b.player[0].mon.moves = vec![("SURF".to_string(), 15)];
        b.rng = firered_data::EncounterRng::new(seed * 31 + 5);
        b.enemy[0].mon.hp = 1; // the first target dies to the wave
        let before1 = b.enemy[1].mon.hp;
        b.choose_action(&d, &c, 0, "SURF", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if crit(&b) {
            continue;
        }
        assert_eq!(b.enemy[0].mon.hp, 0, "the first target fell");
        let hit1 = (before1 - b.enemy[1].mon.hp) as u32;
        let (base, _) = calc_damage_ctx(
            &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
            &b.enemy[1].mon, &b.enemy[1].stages, &surf,
        );
        let maximum = (u32::from(base) - 2) / 2 + 2;
        assert!((maximum * 85 / 100..=maximum).contains(&hit1), "later foe: {hit1} of {maximum}");
        return;
    }
    panic!("no crit-free SURF in 40 seeds");
}

/// EARTHQUAKE hits its own ally at the full roll: the ROM's `/2` names
/// MOVE_TARGET_BOTH only (pokemon.c:2553, 2604) — the FOES_AND_ALLY
/// class is unhalved.
#[test]
fn earthquake_ally_takes_the_full_roll() {
    let d = dex();
    let c = chart();
    let eq = d.move_("EARTHQUAKE").unwrap().clone();
    for seed in 0..40u32 {
        let mut b = inert();
        b.player[0].mon.moves = vec![("EARTHQUAKE".to_string(), 10)];
        b.rng = firered_data::EncounterRng::new(seed * 13 + 1);
        let ally = b.player[1].mon.hp;
        b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if crit(&b) {
            continue;
        }
        let ally_hit = (ally - b.player[1].mon.hp) as u32;
        let (base, _) = calc_damage_ctx(
            &d, &c, &b.player[0].mon, &b.player[0].stages, StatusCondition::None,
            &b.player[1].mon, &b.player[1].stages, &eq,
        );
        assert!(ally_hit > 0, "the ally is caught in the quake");
        assert_within_spread(ally_hit, base as u32, "the ally takes the whole roll");
        return;
    }
    panic!("no crit-free EARTHQUAKE in 40 seeds");
}

/// The hit-all sweep walks battler ids, skipping the attacker
/// (selectfirstvalidtarget + jumpifnexttargetvalid): for the
/// player's left battler that is opponent-left → player-right (the
/// ally) → opponent-right, so a three-way knockout announces the ally
/// between the two foes.
#[test]
fn earthquake_sweeps_the_ally_between_the_foes() {
    let d = dex();
    let c = chart();
    let mut b = inert();
    b.player[0].mon.moves = vec![("EARTHQUAKE".to_string(), 10)];
    for f in b.enemy.iter_mut() {
        f.mon.hp = 1;
    }
    b.player[1].mon.hp = 1;
    b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    let at = |needle: &str| {
        b.messages
            .iter()
            .position(|m| m.contains(needle))
            .unwrap_or_else(|| panic!("{needle} in {:?}", b.messages))
    };
    let (foe0, foe1, ally) = (
        at("MEOWTH fainted"),
        at("RATTATA fainted"),
        at("SQUIRTLE fainted"),
    );
    assert!(
        foe0 < ally && ally < foe1,
        "order is foe, ally, foe (got {foe0}/{ally}/{foe1}): {:?}",
        b.messages
    );
}

/// FOLLOW_ME takes every SELECTED attack of the opposite side for the
/// turn (Cmd_setforcedtarget, battle_script_commands.c:8702-8706;
/// redirect at battle_main.c:4027-4033), and only for that turn
/// (TurnValuesCleanUp, battle_main.c:3653-3654).
#[test]
fn follow_me_lures_the_foes_off_the_partner() {
    let d = dex();
    let c = chart();
    for seed in 0..40u32 {
        // Control run, same seed, no lure: does the AI aim at slot 1?
        let mut ctl = session(seed, &["SPLASH"], &["TACKLE"]);
        ctl.player[1].mon.hp = 1;
        ctl.choose_action(&d, &c, 0, "SPLASH", 0);
        ctl.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if ctl.player[1].alive() {
            continue; // this seed aims at slot 0 anyway — no signal
        }
        // Same board, same seed, now with the lure up: the attack must
        // be pulled onto it.
        let mut b = session(seed, &["FOLLOW_ME"], &["TACKLE"]);
        b.player[1].mon.hp = 1;
        b.choose_action(&d, &c, 0, "FOLLOW_ME", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("center of attention")),
            "the lure line shows: {:?}",
            b.messages
        );
        assert_eq!(b.player[1].mon.hp, 1, "the partner is untouched");
        assert!(b.player[0].mon.hp < 400, "the lure took the attacks");
        assert_eq!(b.followme, [None, None], "the lure lasts a single turn");
        return;
    }
    panic!("no seed in which the AI would have hit the partner to begin with");
}

/// LIGHTNING_ROD draws an Electric move to itself in a double battle
/// (battle_main.c:4035-4085) and announces it
/// (BattleScript_TookAttack, battle_script_commands.c:888-895); the
/// attack itself still lands.
#[test]
fn lightning_rod_draws_electric_moves() {
    let d = dex();
    let c = chart();
    let mut b = inert();
    b.player[0].mon.moves = vec![("THUNDERBOLT".to_string(), 15)];
    b.enemy[1].mon.ability = Some("LIGHTNING_ROD".to_string());
    let aimed_at = b.enemy[0].mon.hp;
    let rod = b.enemy[1].mon.hp;
    b.choose_action(&d, &c, 0, "THUNDERBOLT", 0); // aimed at slot 0
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert_eq!(b.enemy[0].mon.hp, aimed_at, "the chosen foe is spared");
    assert!(b.enemy[1].mon.hp < rod, "the rod took the hit");
    assert!(
        b.messages
            .iter()
            .any(|m| m.contains("LIGHTNING ROD took the attack")),
        "the draw is announced: {:?}",
        b.messages
    );
}

/// MOVE_TARGET_RANDOM (THRASH / PETAL_DANCE / OUTRAGE / UPROAR) rolls
/// `Random() & 1` between the two foes at use time instead of honouring
/// the pick (battle_main.c:4095-4115): over a dozen seeds both foes get
/// hit even though the action always names slot 0.
#[test]
fn random_target_moves_roll_between_the_foes() {
    let d = dex();
    let c = chart();
    let (mut hit0, mut hit1) = (0, 0);
    for seed in 0..128u32 {
        let mut b = inert();
        b.player[0].mon.moves = vec![("THRASH".to_string(), 20)];
        b.rng = firered_data::EncounterRng::new(seed * 97 + 11);
        let before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
        b.choose_action(&d, &c, 0, "THRASH", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if b.enemy[0].mon.hp < before[0] {
            hit0 += 1;
        }
        if b.enemy[1].mon.hp < before[1] {
            hit1 += 1;
        }
    }
    assert!(
        hit0 > 0 && hit1 > 0,
        "the roll reaches both foes ({hit0} left / {hit1} right)"
    );
}

/// The doubles AI elects its target with `Random() & BIT_FLANK` — a
/// coin flip between the two foes, flipped when the loser is absent
/// (BattleAI_SetupAIData, battle_ai_script_commands.c:316-323) — and
/// aims the move there (battle_controller_opponent.c:1377-1382). Both
/// player slots get attacked across seeds instead of slot 0 always
/// taking it.
#[test]
fn ai_elects_its_target_by_coin_flip() {
    let d = dex();
    let c = chart();
    let (mut hit0, mut hit1) = (0, 0);
    for seed in 0..16u32 {
        let mut b = session(seed, &["SPLASH"], &["TACKLE"]);
        let before = [b.player[0].mon.hp, b.player[1].mon.hp];
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if b.player[0].mon.hp < before[0] {
            hit0 += 1;
        }
        if b.player[1].mon.hp < before[1] {
            hit1 += 1;
        }
    }
    assert!(
        hit0 > 0 && hit1 > 0,
        "the coin reaches both player slots ({hit0} left / {hit1} right)"
    );
}

/// TEETER_DANCE (MOVE_TARGET_FOES_AND_ALLY) confuses *every* other
/// battler, its own ally included
/// (BattleScript_EffectTeeterDance, battle_scripts_1.s:2566-2589).
#[test]
fn teeter_dance_confuses_the_ally_too() {
    let d = dex();
    let c = chart();
    let mut b = inert();
    b.player[0].mon.moves = vec![("TEETER_DANCE".to_string(), 20)];
    b.choose_action(&d, &c, 0, "TEETER_DANCE", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert!(b.enemy[0].confusion > 0 && b.enemy[1].confusion > 0, "both foes dance");
    assert!(b.player[1].confusion > 0, "the ally is caught as well");
    assert_eq!(b.player[0].confusion, 0, "the user is not");
}
