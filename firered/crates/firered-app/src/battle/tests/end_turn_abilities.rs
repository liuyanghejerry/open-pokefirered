use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn says(steps: &[Step], needle: &str) -> bool {
    steps
        .iter()
        .any(|s| matches!(s, Step::ShowText(t) if t.contains(needle)))
}

fn at(steps: &[Step], needle: &str) -> usize {
    steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.contains(needle)))
        .unwrap_or_else(|| panic!("no {needle:?} among {} steps", steps.len()))
}

fn test_battle(seed: u32) -> Battle {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, seed);
    b.player.hp = 400;
    b.player.max_hp = 400;
    b.enemy.hp = 400;
    b.enemy.max_hp = 400;
    b.player.speed = 999;
    b
}

/// ENDTURN_LOCK_ON / ENDTURN_CHARGE (battle_util.c:1017-1026): both marks
/// are two-turn clocks the end-turn pass runs down. Neither is spent by a
/// strike — the ROM only ever clears them on the clock — and neither
/// prints anything when it lapses.
#[test]
fn lock_on_and_charge_run_down_on_the_clock() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(21);
    b.player_lock_enemy = 2;
    b.player_charged = 2;
    // TACKLE is neither electric nor the locked strike: nothing consumes
    // the marks, but the turn's own end ticks both.
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(
        (b.player_lock_enemy, b.player_charged),
        (1, 1),
        "one end-turn tick each"
    );
    assert!(
        !says(&steps, "took aim") && !says(&steps, "charging power"),
        "the marks lapse without a line"
    );
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(
        (b.player_lock_enemy, b.player_charged),
        (0, 0),
        "both lapse on the clock even though no move spent them"
    );
    assert!(
        !says(&steps, "disabled no more") && !says(&steps, "ENCORE ended"),
        "and still no expiry line — the ROM prints nothing here"
    );
}

/// ENDTURN_DISABLE / ENDTURN_ENCORE (battle_util.c:975-1016): the tick
/// before zero is silent, the zero tick clears the lock and prints the
/// script's line — DISABLE before ENCORE, in chain order.
#[test]
fn disable_and_encore_announce_their_expiry() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(22);
    b.player_disabled = Some(("TACKLE".into(), 2));
    b.player_encore = Some(("SLASH".into(), 2));
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert_eq!(
        b.player_disabled.as_ref().map(|(_, t)| *t),
        Some(1),
        "disable ticked"
    );
    assert_eq!(
        b.player_encore.as_ref().map(|(_, t)| *t),
        Some(1),
        "encore ticked"
    );
    assert!(
        !says(&steps, "disabled no more") && !says(&steps, "ENCORE ended"),
        "a lock that still runs says nothing"
    );
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert!(b.player_disabled.is_none(), "disable cleared");
    assert!(b.player_encore.is_none(), "encore cleared");
    // STRINGID_PKMNMOVEDISABLEDNOMORE = "{X} is disabled no more!"
    // STRINGID_PKMNENCOREENDED = "{X}'s ENCORE ended!"
    let disabled_at = at(&steps, "CHARMELEON is disabled no more!");
    let encore_at = at(&steps, "CHARMELEON's ENCORE ended!");
    assert!(
        disabled_at < encore_at,
        "DISABLE at {disabled_at} should beat ENCORE at {encore_at}"
    );
}

/// ENDTURN_TAUNT (battle_util.c:1027-1031): the timer runs down with no
/// line at all — the ROM has no "taunt ended" message.
#[test]
fn taunt_lapses_in_silence() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(23);
    b.player_taunted = 1;
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert_eq!(b.player_taunted, 0, "taunt ran out");
    assert!(
        !steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.to_lowercase().contains("taunt"))),
        "no taunt line anywhere"
    );
}

fn residual_at(steps: &[Step], is_player: bool) -> usize {
    steps
        .iter()
        .position(|s| matches!(s, Step::Residual { is_player: p, .. } if *p == is_player))
        .unwrap_or_else(|| panic!("no residual for player={is_player}"))
}

/// ENDTURN_ITEMS1 / ENDTURN_ITEMS2 (battle_util.c:780-788): the second item
/// pass runs with moveTurn set, which switches off the pinch berries but
/// leaves the status berries — so a mon slept by YAWN a moment earlier
/// eats its CHESTO right there at the chain's tail.
#[test]
fn items2_is_the_status_berrys_second_chance() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(31);
    b.player.held_item = Some("CHESTO_BERRY".into());
    b.player_yawn = 1;
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert!(b.player_status.is_none(), "the berry woke it again");
    assert_eq!(b.player.held_item, None, "berry eaten");
    assert_eq!(b.player_last_consumed.as_deref(), Some("CHESTO_BERRY"));
    let asleep_at = at(&steps, "CHARMELEON\nfell asleep!");
    let berry_at = at(&steps, "It ate its CHESTO_BERRY!");
    assert!(
        asleep_at < berry_at,
        "YAWN at {asleep_at} should beat ITEMS2's berry at {berry_at}"
    );
}

/// ENDTURN_ORDER (battle_util.c:485-509) is a fresh `GetWhoStrikesFirst`
/// pass, coin included: on a speed tie the residuals can run in the other
/// order than the strikes did, and both orders show up across seeds.
#[test]
fn endturn_order_rerolls_a_speed_tie() {
    let d = dex();
    let c = chart();
    let (mut player_first, mut enemy_first, mut disagreed) = (0usize, 0usize, 0usize);
    for seed in 0..40u32 {
        let mut b = test_battle(seed);
        b.player.speed = 50;
        b.enemy.speed = 50;
        b.player_status = StatusCondition::Poison;
        b.enemy.held_item = Some("LEFTOVERS".into());
        b.enemy.hp = b.enemy.max_hp / 2;
        let steps = b.plan_turn(&d, &c, "SLASH");
        let strike_player_first = steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { attacker_is_player, .. } => Some(*attacker_is_player),
                _ => None,
            })
            .expect("both sides strike");
        let residual_player_first = residual_at(&steps, true) < at(&steps, "LEFTOVERS");
        if residual_player_first {
            player_first += 1;
        } else {
            enemy_first += 1;
        }
        if residual_player_first != strike_player_first {
            disagreed += 1;
        }
    }
    assert!(
        player_first > 0 && enemy_first > 0,
        "the tie really flips ({player_first} vs {enemy_first})"
    );
    assert!(
        disagreed > 0,
        "the end-turn coin is drawn again, not copied from the strike order"
    );
}

/// ENDTURN_WRAP (battle_util.c:869-900): the turn counter drops before the
/// bite, so a bind with n turns left bites n-1 times and the emptying tick
/// is the one that announces the escape.
#[test]
fn wrap_bites_then_announces_the_escape() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(32);
    b.player_trapped = 2;
    b.player_wrap_move = Some("WRAP".into());
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert_eq!(b.player_trapped, 1, "one turn left");
    let bite = steps
        .iter()
        .find_map(|s| match s {
            Step::Chip { is_player: true, text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("the bind bites while it has turns left");
    // STRINGID_PKMNHURTBY = "{X} is hurt by {MOVE}!" — not the seed's line.
    assert!(bite.starts_with("is hurt by WRAP!"), "{bite:?}");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("freed from"))),
        "not free yet"
    );
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert_eq!(b.player_trapped, 0, "bind over");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::SeedDrain { is_player: true, .. })),
        "the emptying tick does not bite"
    );
    // STRINGID_PKMNFREEDFROM = "{X} was freed from {MOVE}!"
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "CHARMELEON was freed\nfrom WRAP!")),
        "the escape is announced"
    );
}

/// The chain's tail, in the ROM's order (battle_util.c:722-741):
/// WRAP → UPROAR → THRASH → DISABLE → ENCORE → LOCK_ON → CHARGE → TAUNT →
/// YAWN. The three silent slots between ENCORE and YAWN cannot print, but
/// the announcing ones must still bracket them.
#[test]
fn wrap_uproar_and_thrash_keep_their_chain_order() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["UPROAR", "SLASH"])];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, 33);
    b.player.hp = 400;
    b.player.max_hp = 400;
    b.enemy.hp = 400;
    b.enemy.max_hp = 400;
    b.player.speed = 999;
    b.player_trapped = 3;
    b.player_wrap_move = Some("WRAP".into());
    b.player_uproar = 2;
    b.player_rampage = 1;
    b.player_encore = Some(("UPROAR".into(), 1));
    let steps = b.plan_turn(&d, &c, "SLASH");
    let wrap = steps
        .iter()
        .position(|s| matches!(s, Step::Chip { is_player: true, .. }))
        .expect("the bind bites");
    let uproar = at(&steps, "is making an UPROAR!");
    let thrash = at(&steps, "became confused due to fatigue!");
    let encore = at(&steps, "ENCORE ended!");
    assert!(wrap < uproar, "WRAP at {wrap} should beat UPROAR at {uproar}");
    assert!(uproar < thrash, "UPROAR at {uproar} should beat THRASH at {thrash}");
    assert!(thrash < encore, "THRASH at {thrash} should beat ENCORE at {encore}");
}

/// YAWN is the chain's last slot before ITEMS2, so an expiring ENCORE
/// announces first and the sleep lands after it.
#[test]
fn yawn_is_the_last_announcing_slot() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(34);
    b.player_encore = Some(("SLASH".into(), 1));
    b.player_yawn = 1;
    let steps = b.plan_turn(&d, &c, "SLASH");
    let encore = at(&steps, "ENCORE ended!");
    let yawn = at(&steps, "CHARMELEON\nfell asleep!");
    assert!(encore < yawn, "ENCORE at {encore} should beat YAWN at {yawn}");
    assert!(
        matches!(b.player_status, StatusCondition::Sleep(_)),
        "the sleep lands"
    );
}
