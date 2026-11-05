use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&dex(), species, level, moves);
    m.speed = 50;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// A doubles board with a caller-chosen pair up front and the foe roster
/// behind it (the first two rows are the actives, the rest the bench).
fn board(player: [&str; 2], foes: Vec<Mon>, seed: u32) -> DoubleBattle {
    let d = dex();
    let c = chart();
    let players: Vec<Mon> = player
        .iter()
        .map(|s| mon(s, 20, &["BUBBLE", "TACKLE", "GROWL"]))
        .collect();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &players,
        "COOLTRAINER_GEORGE",
        "COOLTRAINER GEORGE",
        20,
        foes,
        seed,
    );
    settle_intro(&mut b, &d, &c);
    b
}

fn said(b: &DoubleBattle, needle: &str) -> bool {
    b.messages.iter().any(|m| m.contains(needle))
}

/// `ShouldSwitchIfPerishSong` (battle_ai_switch_items.c:17-30) reaches
/// `GetMostSuitableMonToSwitchInto` (:428-544): the doomed battler changes
/// out and the mon that steps in is the one the typing scan likes best
/// (:475-489) *and* that answers super effectively (:491-504) — not the
/// first bench row.
#[test]
fn a_doomed_foe_switches_into_the_type_preferred_mon() {
    let d = dex();
    let c = chart();
    // The player's side is GRASS/POISON, so each candidate is measured by
    // how hard those types bite it: GRASS does 20 to PSYDUCK's WATER but
    // only 10 then 5 to PIDGEY's NORMAL/FLYING. Both can answer back super
    // effectively (CONFUSION on the POISON half, GUST on the GRASS half),
    // so the typing is the only thing separating them.
    let mut b = board(
        ["BULBASAUR", "BULBASAUR"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["TACKLE"]),
            mon("PIDGEY", 20, &["GUST"]),
            mon("PSYDUCK", 20, &["CONFUSION"]),
        ],
        558,
    );
    b.enemy[0].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(
        said(&b, "withdrew MEOWTH!"),
        "the trainer recalls the mon on its last perish turn ({:?})",
        b.messages
    );
    assert!(
        said(&b, "sent\nout PSYDUCK!"),
        "…and sends in the one the type scan prefers ({:?})",
        b.messages
    );
    assert_eq!(b.enemy[0].mon.species, "PSYDUCK");
    assert!(
        b.enemy_bench.iter().any(|m| m.species == "MEOWTH"),
        "the outgoing mon stays in the roster"
    );
}

/// `FindMonWithFlagsAndSuperEffective` (:236-300) off the move that last
/// landed on the battler (`gLastLandedMoves`, set by the strike at
/// battle_script_commands.c:4261-4281): BUBBLE does 10 to the normal-typed
/// foe, but the bench mon shrugs it off at 5 and hits the thrower back.
#[test]
fn a_countered_foe_switches_into_its_resist() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["GROWL"]),
            mon("ODDISH", 20, &["RAZOR_LEAF", "VINE_WHIP", "ABSORB"]),
        ],
        558,
    );
    // The receiver has already completed its own action when both
    // Water hits arrive. Its incoming record therefore legitimately
    // survives to the next selection; no round-end clear is allowed.
    b.enemy[0].mon.speed=300;
    b.player[0].mon.speed=100;b.player[1].mon.speed=90;
    b.choose_action(&d, &c, 0, "BUBBLE", 0);
    b.choose_action(&d, &c, 1, "BUBBLE", 0);
    assert_eq!(b.last_order,[1,0,2,3]);
    assert_eq!(b.enemy[0].last_hit_move.as_deref(), Some("BUBBLE"));
    assert!(
        matches!(b.enemy[0].last_hit_by, Some((Side::Player, _))),
        "the thrower is remembered ({:?})",
        b.enemy[0].last_hit_by
    );
    // Page the first turn out so the menu comes back for the second.
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(
        said(&b, "withdrew MEOWTH!"),
        "the foe that shrugs the move off changes out ({:?})",
        b.messages
    );
    assert_eq!(b.enemy[0].mon.species, "ODDISH");
}

#[test]
fn a_later_foe_action_clears_the_old_hit_before_the_next_switch_decision() {
    let d=dex();let c=chart();
    let mut b=board(["SQUIRTLE","SQUIRTLE"],vec![
        mon("MEOWTH",20,&["TACKLE"]),mon("RATTATA",20,&["GROWL"]),
        mon("ODDISH",20,&["RAZOR_LEAF","VINE_WHIP","ABSORB"]),
    ],558);
    b.player[0].mon.speed=300;b.player[1].mon.speed=200;
    b.enemy[0].mon.speed=10;b.enemy[1].mon.speed=1;
    b.choose_action(&d,&c,0,"BUBBLE",0);
    b.choose_action(&d,&c,1,"BUBBLE",0);
    assert_eq!(b.last_order,[0,2,1,3]);
    assert!(b.enemy[0].mon.hp<200,"the actual Water hits landed");
    assert!(b.enemy[0].last_hit_move.is_none() && b.enemy[0].last_hit_type.is_none());
    assert!(b.enemy[0].last_hit_by.is_some(),"AF preserves the independent source bank");
    while matches!(b.phase,DPhase::Resolve) {b.page();}
    b.choose_action(&d,&c,0,"GROWL",0);
    b.choose_action(&d,&c,1,"GROWL",0);
    assert_eq!(b.enemy[0].mon.species,"MEOWTH");
    assert!(!said(&b,"withdrew MEOWTH!"),"an expired LastLanded record cannot drive this AI switch: {:?}",b.messages);
}

/// `AI_TrySwitchOrUseItem` (:358-394) spends the battler's whole turn on
/// the change (`B_ACTION_SWITCH`): the outgoing mon never strikes and the
/// fresh one has no action of its own this turn.
#[test]
fn the_switching_foe_spends_its_turn() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["GROWL"]),
            mon("PIDGEY", 20, &["TACKLE"]),
        ],
        558,
    );
    b.enemy[0].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
    assert!(said(&b, "sent\nout PIDGEY!"), "{:?}", b.messages);
    assert!(
        !said(&b, "MEOWTH used") && !said(&b, "PIDGEY used"),
        "neither the mon that left nor the one that came in attacked ({:?})",
        b.messages
    );
    assert_eq!(
        b.player[0].mon.hp, b.player[0].mon.max_hp,
        "the only other foe had GROWL, so nothing landed"
    );
    assert_eq!(b.player[1].mon.hp, b.player[1].mon.max_hp);
}

/// The partner is a battler of its own — it keeps its action while its
/// ally changes out (:358-400 runs per battler).
#[test]
fn the_partner_still_acts_while_its_ally_switches() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["TACKLE"]),
            mon("PIDGEY", 20, &["TACKLE"]),
        ],
        558,
    );
    b.enemy[0].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
    assert!(
        said(&b, "RATTATA used TACKLE!"),
        "the partner's own move still went off ({:?})",
        b.messages
    );
    let (h0, h1) = (b.player[0].mon.hp, b.player[1].mon.hp);
    assert!(
        h0 < b.player[0].mon.max_hp || h1 < b.player[1].mon.max_hp,
        "…and it landed ({h0}/{h1})"
    );
}

/// Nothing to send in means no switch (:342-343), however doomed the mon
/// is.
#[test]
fn a_foe_with_an_empty_bench_stays() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![mon("MEOWTH", 20, &["TACKLE"]), mon("RATTATA", 20, &["TACKLE"])],
        558,
    );
    b.enemy[0].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(!said(&b, "withdrew"), "{:?}", b.messages);
    assert_eq!(b.enemy[0].mon.species, "MEOWTH");
}

/// The gates at battle_ai_switch_items.c:308-312 hold in doubles too:
/// a rooted battler can't leave, and neither can one pinned by the *other
/// side's* SHADOW_TAG — the same board without either gate does switch,
/// which is what makes the two negatives mean something.
#[test]
fn the_roots_and_the_trappers_hold_a_foe_in() {
    let d = dex();
    let c = chart();
    let foes = || {
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["TACKLE"]),
            mon("PIDGEY", 20, &["TACKLE"]),
        ]
    };
    let mut b = board(["SQUIRTLE", "SQUIRTLE"], foes(), 558);
    b.enemy[0].perish = 1;
    b.enemy[0].rooted = true;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(!said(&b, "withdrew"), "STATUS3_ROOTED ({:?})", b.messages);

    let mut b = board(["SQUIRTLE", "SQUIRTLE"], foes(), 558);
    b.enemy[0].perish = 1;
    b.player[0].mon.ability = Some("SHADOW_TAG".to_string());
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(
        !said(&b, "withdrew"),
        "the ally's SHADOW_TAG pins the whole side ({:?})",
        b.messages
    );

    let mut b = board(["SQUIRTLE", "SQUIRTLE"], foes(), 558);
    b.enemy[0].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
}

/// Both battlers may want out on the same turn, and the doubles rule
/// (:337-338) keeps them from claiming the same party row — the two
/// actives end up swapped and the two rows they left hold the old pair.
#[test]
fn two_switching_foes_never_claim_the_same_row() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["TACKLE"]),
            mon("PIDGEY", 20, &["TACKLE"]),
            mon("ODDISH", 20, &["TACKLE"]),
        ],
        558,
    );
    b.enemy[0].perish = 1;
    b.enemy[1].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    let mut in_play = [
        b.enemy[0].mon.species.clone(),
        b.enemy[1].mon.species.clone(),
    ];
    in_play.sort();
    assert_eq!(in_play, ["ODDISH", "PIDGEY"], "{:?}", b.messages);
    let mut benched: Vec<String> = b.enemy_bench.iter().map(|m| m.species.clone()).collect();
    benched.sort();
    assert_eq!(benched, ["MEOWTH", "RATTATA"]);
}

/// The order inside `AI_TrySwitchOrUseItem` (:364-399): the change comes
/// first, and only a battler that stays drinks — the tray is untouched.
#[test]
fn the_switch_comes_before_the_item_tray() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["TACKLE"]),
            mon("PIDGEY", 20, &["TACKLE"]),
        ],
        558,
    );
    b.trainer_items = crate::battle::TrainerItems::from_names(&["HYPER_POTION"]);
    // Well inside AI_ITEM_HEAL_HP's own trigger, so the tray *would* fire
    // if the switch did not come first.
    b.enemy[0].mon.hp = 40;
    b.enemy[0].perish = 1;
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(said(&b, "withdrew MEOWTH!"), "{:?}", b.messages);
    assert!(
        !said(&b, "HYPER POTION"),
        "the potion waits for a turn without a switch ({:?})",
        b.messages
    );
    assert_eq!(b.trainer_items.len(), 1, "the slot is kept");
}

/// And with nothing to react to — a healthy battler, no landed move, no
/// perish countdown — the same board never changes out.
#[test]
fn a_healthy_foe_keeps_its_mon() {
    let d = dex();
    let c = chart();
    let mut b = board(
        ["SQUIRTLE", "SQUIRTLE"],
        vec![
            mon("MEOWTH", 20, &["TACKLE"]),
            mon("RATTATA", 20, &["TACKLE"]),
            mon("PIDGEY", 20, &["TACKLE"]),
        ],
        558,
    );
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(!said(&b, "withdrew"), "{:?}", b.messages);
    assert_eq!(b.enemy[0].mon.species, "MEOWTH");
    assert_eq!(b.enemy[1].mon.species, "RATTATA");
}
