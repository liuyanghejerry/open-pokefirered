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

/// Player slot 0 acts first and carries the move under test; the foes
/// carry `foe_moves`. Set the other slots' movesets with `set_moves`.
fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", p0_moves, 200),
        strong("SQUIRTLE", &["SWORDS_DANCE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", foe_moves, 10),
            strong("RATTATA", foe_moves, 20),
        ],
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

fn set_moves(b: &mut DoubleBattle, slot: usize, moves: &[&str]) {
    b.player[slot].mon.moves = moves.iter().map(|m| (m.to_string(), 20u8)).collect();
}

fn crit(b: &DoubleBattle) -> bool {
    b.messages.iter().any(|m| m.contains("critical hit"))
}

/// PROTECT shields its bearer only: the foe's SURF (MOVE_TARGET_BOTH)
/// sweeps both player slots, and the shielded one comes out untouched
/// while the other still eats the wave — the double-battle reading of
/// the shield (Cmd_attackcanceler, battle_script_commands.c:896-905).
#[test]
fn protect_shields_only_its_bearer() {
    let d = dex();
    let c = chart();
    let mut b = session(5, &["SWORDS_DANCE"], &["SURF"]);
    set_moves(&mut b, 1, &["PROTECT"]);
    b.choose_action(&d, &c, 0, "SWORDS_DANCE", 0);
    b.choose_action(&d, &c, 1, "PROTECT", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("protected itself")),
        "the shield line shows: {:?}",
        b.messages
    );
    assert_eq!(b.player[1].mon.hp, 400, "the shielded partner is untouched");
    assert!(
        b.player[0].mon.hp < 400,
        "the unprotected ally still takes the sweep"
    );
}

/// The odds decay across consecutive PROTECT-family uses
/// (sProtectSuccessRates = 100/50/25/12.5%, battle_script_commands.c:701):
/// a second PROTECT in a row lands sometimes and fails sometimes —
/// never "always" (the pre-M516 no-op) and never "always works".
#[test]
fn protect_decays_across_consecutive_uses() {
    let d = dex();
    let c = chart();
    let (mut ok, mut failed) = (0, 0);
    for seed in 0..24u32 {
        let mut b = session(seed * 7 + 1, &["PROTECT"], &["SPLASH"]);
        b.player[0].mon.moves = vec![("PROTECT".to_string(), 20)];
        b.choose_action(&d, &c, 0, "PROTECT", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        assert!(b.player[0].protected, "the first PROTECT works (seed {seed})");
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        b.choose_action(&d, &c, 0, "PROTECT", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if b.player[0].protected {
            ok += 1;
        } else {
            failed += 1;
        }
    }
    assert!(ok > 0, "the second PROTECT still lands sometimes");
    assert!(failed > 0, "…and fails the other half of the time");
}

/// LIGHT_SCREEN softens special hits by the *doubles* grade
/// `2 * (damage / 3)` — not the singles `/2` — and leaves physical hits
/// alone (physical branch pokemon.c:2543-2548, special :2594-2599, both
/// gated on the defending side still having two battlers).
#[test]
fn light_screen_softens_special_hits_only() {
    let d = dex();
    let c = chart();
    // Special (WATER GUN) and physical (TACKLE) runs, shield up.
    for special in [true, false] {
        let foe_move = if special { "WATER_GUN" } else { "TACKLE" };
        let mut clean = None;
        for seed in 0..40u32 {
            let mut b = session(seed * 13 + 3, &["LIGHT_SCREEN"], &[foe_move]);
            // Measure one known hit, rather than zero/two randomly elected targets.
            b.enemy[1].mon.moves = vec![("SPLASH".into(),40)];
            b.enemy[0].stages.accuracy = 6; b.followme[0] = Some(0);
            let before = b.player[0].mon.hp;
            b.choose_action(&d, &c, 0, "LIGHT_SCREEN", 0);
            b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
            if crit(&b) {
                continue;
            }
            let hit = (before - b.player[0].mon.hp) as u32;
            let mv = d.move_(foe_move).unwrap();
            let (base, _) = calc_damage_ctx(
                &d, &c, &b.enemy[0].mon, &b.enemy[0].stages, StatusCondition::None,
                &b.player[0].mon, &b.player[0].stages, mv,
            );
            let want = if special { 2 * (base as u32 / 3) } else { base as u32 };
            assert_within_spread(hit, want, foe_move);
            assert_eq!(b.light_screen[0], 4, "the screen was raised for five turns");
            clean = Some(hit);
            break;
        }
        assert!(clean.is_some(), "no crit-free {foe_move} in 40 seeds");
    }
}

/// SAFEGUARD covers the *whole* side: with it up on the player's side
/// neither active can be statused
/// (`jumpifsideaffecting BS_TARGET, SIDE_STATUS_SAFEGUARD`,
/// battle_scripts_1.s:296), and the block announces itself.
#[test]
fn safeguard_covers_the_whole_side() {
    let d = dex();
    let c = chart();
    for seed in 0..12u32 {
        let mut b = session(seed * 11 + 2, &["SPLASH"], &["THUNDER_WAVE"]);
        set_moves(&mut b, 1, &["SAFEGUARD"]);
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SAFEGUARD", 0);
        assert!(
            b.messages.iter().any(|m| m.contains("protected by SAFEGUARD")),
            "the veil line shows (seed {seed}): {:?}",
            b.messages
        );
        assert!(
            !matches!(b.player[0].status, StatusCondition::Paralysis)
                && !matches!(b.player[1].status, StatusCondition::Paralysis),
            "no paralysis sneaks through the veil (seed {seed})"
        );
    }
}

/// MIST guards both actives against stat drops
/// (Cmd_statbuffchange's mistTimer gate,
/// battle_script_commands.c:6680-6690): the foes' GROWL (a
/// MOVE_TARGET_BOTH move) reaches both player slots and lowers neither.
#[test]
fn mist_blocks_side_stat_drops() {
    let d = dex();
    let c = chart();
    let mut b = session(4, &["MIST"], &["GROWL"]);
    set_moves(&mut b, 1, &["SPLASH"]);
    b.choose_action(&d, &c, 0, "MIST", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].stages.attack, 0, "the user's ATTACK holds");
    assert_eq!(b.player[1].stages.attack, 0, "so does the ally's");
    assert!(
        b.messages.iter().filter(|m| m.contains("protected by MIST")).count() >= 1,
        "the mist line shows: {:?}",
        b.messages
    );
    assert_eq!(b.mist[0], 4, "MIST lasts five turns");
}

/// SUBSTITUTE: a quarter of max HP buys a doll that soaks the entire hit
/// (Cmd_datahpupdate, battle_script_commands.c:1715-1785) — the bearer's
/// HP doesn't move until the doll breaks.
#[test]
fn substitute_soaks_hits_then_breaks() {
    let d = dex();
    let c = chart();
    let mut b = session(6, &["SUBSTITUTE"], &["TACKLE"]);
    // Delay the sole attacker for the construction turn, then direct its
    // hits to the doll. A second attack after it breaks may hit the body.
    b.enemy[0].status = StatusCondition::Sleep(2);
    b.enemy[0].stages.accuracy = 6;
    b.enemy[1].mon.moves = vec![("SPLASH".into(),40)];
    b.followme[0] = Some(0);
    b.choose_action(&d, &c, 0, "SUBSTITUTE", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert_eq!(b.player[0].sub_hp, 100, "a quarter of 400 HP");
    assert_eq!(b.player[0].mon.hp, 300, "…paid for out of pocket");
    let mut turns = 0;
    while b.player[0].sub_hp > 0 && turns < 8 {
        turns += 1; b.followme[0] = Some(0);
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "SUBSTITUTE", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    }
    assert!(
        b.messages.iter().any(|m| m.contains("SUBSTITUTE faded")),
        "the doll breaks: {:?}",
        b.messages
    );
    assert_eq!(b.player[0].mon.hp, 300, "the bearer took no hits meanwhile");
}

/// Status infliction is now effect-driven: WILL_O_WISP burns (and Fire
/// types shrug it off), SING sleeps on its own 55% accuracy roll, both
/// missing from the old name-based list.
#[test]
fn status_family_is_effect_driven() {
    let d = dex();
    let c = chart();
    // WILL_O_WISP lands on a Normal foe.
    let mut burned = false;
    for seed in 0..40u32 {
        let mut b = session(seed * 5 + 1, &["WILL_O_WISP"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "WILL_O_WISP", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if matches!(b.enemy[0].status, StatusCondition::Burn)
            || matches!(b.enemy[1].status, StatusCondition::Burn)
        {
            burned = true;
            assert!(
                b.messages.iter().any(|m| m.contains("was burned")),
                "the burn line shows: {:?}",
                b.messages
            );
            break;
        }
    }
    assert!(burned, "WILL_O_WISP burns at least once in 40 seeds");
    // A Fire-type target is immune.
    let mut b = session(3, &["WILL_O_WISP"], &["SPLASH"]);
    let fire = d.type_id("TYPE_FIRE").unwrap();
    b.enemy[0].mon.type_ids = vec![fire];
    b.enemy[1].mon.type_ids = vec![fire];
    b.choose_action(&d, &c, 0, "WILL_O_WISP", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert!(matches!(b.enemy[0].status, StatusCondition::None)
        && matches!(b.enemy[1].status, StatusCondition::None), "Fire is immune");
    assert!(b.messages.iter().any(|m| m.contains("doesn't affect")));
}

/// SING carries its own 55% accuracy in the status path (the action's
/// `accuracycheck` runs before `seteffectprimary`): across seeds it both
/// puts a foe to sleep and misses.
#[test]
fn sing_rolls_its_own_accuracy() {
    let d = dex();
    let c = chart();
    let (mut slept, mut missed) = (0, 0);
    for seed in 0..20u32 {
        let mut b = session(seed * 23 + 5, &["SING"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "SING", 0);
        b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
        if matches!(b.enemy[0].status, StatusCondition::Sleep(_))
            || matches!(b.enemy[1].status, StatusCondition::Sleep(_))
        {
            slept += 1;
        }
        if b.messages.iter().any(|m| m.contains("attack missed")) {
            missed += 1;
        }
    }
    assert!(slept > 0, "SING connects sometimes ({slept}/20)");
    assert!(missed > 0, "and misses sometimes ({missed}/20)");
}

/// HAZE (Cmd_normalisebuffs) wipes every battler's stat stages — all
/// four of them, the user's side included.
#[test]
fn haze_clears_the_whole_field() {
    let d = dex();
    let c = chart();
    let mut b = session(8, &["HAZE"], &["SPLASH"]);
    for slot in 0..2 {
        b.player[slot].stages.attack = 3;
        b.enemy[slot].stages.defense = -2;
    }
    set_moves(&mut b, 1, &["SPLASH"]);
    b.choose_action(&d, &c, 0, "HAZE", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    for slot in 0..2 {
        assert_eq!(b.player[slot].stages.attack, 0, "player {slot} reset");
        assert_eq!(b.enemy[slot].stages.defense, 0, "foe {slot} reset");
    }
}

/// HEAL_BELL (Cmd_healpartystatus, battle_script_commands.c:7995-8100)
/// clears the status of both actives *and* the bench.
#[test]
fn heal_bell_cures_the_whole_side() {
    let d = dex();
    let c = chart();
    let mut b = session(9, &["HEAL_BELL"], &["SPLASH"]);
    b.player_party
        .push(Mon::new(&d, "PIDGEY", 20, &["TACKLE"]));
    b.player[0].status = StatusCondition::Poison;
    b.player[1].status = StatusCondition::Burn;
    b.player_party[2].status = Some(StatusCondition::Poison);
    b.choose_action(&d, &c, 0, "HEAL_BELL", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert!(matches!(b.player[0].status, StatusCondition::None), "user cured");
    assert!(matches!(b.player[1].status, StatusCondition::None), "ally cured");
    assert!(
        matches!(b.player_party[2].status, Some(StatusCondition::None)),
        "the bench is cured too"
    );
    assert!(b.messages.iter().any(|m| m.contains("A bell chimed")));
}

/// M1073: the doubles half of M1069 §4's SOUNDPROOF rule — that slice
/// pinned the single battle only.  `Cmd_healpartystatus`
/// (battle_script_commands.c:7995-8100) walks every member of the side
/// and skips the ones whose ability is SOUNDPROOF, printing the
/// `B_MSG_BELL_SOUNDPROOF_*` line for the first it skipped
/// ("{X}'s SOUNDPROOF blocks HEAL BELL!"); AROMATHERAPY has no such
/// exemption.
#[test]
fn heal_bell_skips_soundproof_members_in_doubles() {
    let d = dex();
    let c = chart();
    let mut b = session(9, &["HEAL_BELL"], &["SPLASH"]);
    b.player_party.push(Mon::new(&d, "PIDGEY", 20, &["TACKLE"]));
    // The ally on the field is SOUNDPROOF, asleep and nightmared; the
    // user and the bench are not.
    b.player[1].mon.ability = Some("SOUNDPROOF".into());
    b.player[0].status = StatusCondition::Poison;
    b.player[1].status = StatusCondition::Sleep(3);
    b.player[1].nightmare = true;
    b.player_party[2].status = Some(StatusCondition::Burn);
    b.choose_action(&d, &c, 0, "HEAL_BELL", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert!(matches!(b.player[0].status, StatusCondition::None), "the bell cures the user");
    assert!(
        matches!(b.player[1].status, StatusCondition::Sleep(_)),
        "SOUNDPROOF never hears it"
    );
    assert!(b.player[1].nightmare, "and its NIGHTMARE stays too");
    assert!(
        matches!(b.player_party[2].status, Some(StatusCondition::None)),
        "the bench is cured as usual"
    );
    assert!(
        b.messages.iter().any(|m| m.contains("SOUNDPROOF blocks HEAL BELL")),
        "the blocks line names the ability: {:?}",
        b.messages
    );
    // AROMATHERAPY ignores the ability: the same board, cured whole.
    let mut a = session(9, &["AROMATHERAPY"], &["SPLASH"]);
    a.player[1].mon.ability = Some("SOUNDPROOF".into());
    a.player[1].status = StatusCondition::Sleep(3);
    a.player[1].nightmare = true;
    a.choose_action(&d, &c, 0, "AROMATHERAPY", 0);
    a.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert!(
        matches!(a.player[1].status, StatusCondition::None),
        "the aroma cures SOUNDPROOF"
    );
    assert!(!a.player[1].nightmare, "and clears the nightmare");
    assert!(
        !a.messages.iter().any(|m| m.contains("SOUNDPROOF")),
        "no blocks line for the aroma: {:?}",
        a.messages
    );
}

/// The effect-id self boosts: DEFENSE_CURL (EFFECT_DEFENSE_CURL →
/// StatStage) and COSMIC_POWER (EFFECT_COSMIC_POWER → MultiBoost) used
/// to fall through the name-based stat parser and do nothing.
#[test]
fn effect_id_self_boosts_apply() {
    let d = dex();
    let c = chart();
    let mut b = session(2, &["DEFENSE_CURL"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "DEFENSE_CURL", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert_eq!(b.player[0].stages.defense, 1, "DEFENSE_CURL raises DEFENSE");
    b.phase = DPhase::Choose { slot: 0 };
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.player[0].mon.moves = vec![("COSMIC_POWER".to_string(), 20)];
    b.choose_action(&d, &c, 0, "COSMIC_POWER", 0);
    b.choose_action(&d, &c, 1, "SWORDS_DANCE", 0);
    assert_eq!(b.player[0].stages.defense, 2, "COSMIC_POWER stacks on DEFENSE");
    assert_eq!(b.player[0].stages.sp_def, 1, "…and lifts SP. DEF");
}
