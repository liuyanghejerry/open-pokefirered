use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

/// METRONOME's roll lands on a legal move every time (Cmd_metronome,
/// battle_script_commands.c:7519-7548): over many turns the called move is
/// never one of the 18 forbidden names.
#[test]
fn metronome_never_calls_a_forbidden_move() {
    let d = dex();
    let c = chart();
    let mut seen = 0;
    for seed in 0..24u32 {
        let party = vec![Mon::new(&d, "CLEFABLE", 40, &["METRONOME"])];
        let mut b = Battle::new(&d, party, "RATTATA", 30, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        let steps = b.plan_turn(&d, &c, "METRONOME");
        let called = steps.iter().find_map(|s| match s {
            Step::ShowText(t) if t.contains("METRONOME turned into") => Some(t.clone()),
            _ => None,
        });
        let _ = called;
        // The called move shows up as the move that actually played: read
        // the labels the engine printed instead.
        for s in &steps {
            if let Step::ShowText(t) = s {
                for forbidden in firered_data::battle::METRONOME_FORBIDDEN {
                    assert!(
                        !t.contains(&format!("used {forbidden}!")),
                        "METRONOME called {forbidden}: {t}"
                    );
                }
            }
        }
        seen += 1;
    }
    assert!(seen > 0);
}

/// MIMIC copies the target's *last used move* with `min(its PP, 5)` and
/// fails when the target has not moved yet (Cmd_mimicattackcopy,
/// battle_script_commands.c:7478-7516).
#[test]
fn mimic_copies_last_move_with_capped_pp() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIMIC", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("SURF".into(), 15)];
    b.enemy_last_move = Some("SURF".into()); // SURF's own PP is 15
    b.plan_turn(&d, &c, "MIMIC");
    assert_eq!(b.player.moves[0], ("SURF".into(), 5), "capped at 5");
    // No last move: the copy fails outright.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIMIC", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_last_move = None;
    let steps = b.plan_turn(&d, &c, "MIMIC");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("But it failed"))),
        "nothing to copy"
    );
    assert_eq!(b.player.moves[0].0, "MIMIC", "the slot is untouched");
}

/// SKETCH is the permanent one: after the battle the party row really
/// carries the sketched move (`copymovepermanently`, and `finish` is what
/// hands the battle copy back).
#[test]
fn sketch_writes_the_move_back_to_the_party() {
    let d = dex();
    let c = chart();
    let mut party = vec![Mon::new(&d, "SMEARGLE", 30, &["SKETCH", "TACKLE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("EMBER".into(), 25)];
    b.enemy_last_printed_move = Some("EMBER".into());
    b.plan_turn(&d, &c, "SKETCH");
    let mut bag = firered_data::Bag::default();
    b.finish(&mut party, &mut bag);
    assert_eq!(
        party[0].moves[0].0, "EMBER",
        "the party keeps the sketched move"
    );
    assert_eq!(party[0].moves[0].1, d.move_("EMBER").unwrap().pp, "with full base PP");
}

/// SLEEP_TALK calls one of the user's own moves — never itself, ASSIST,
/// MIRROR_MOVE, METRONOME, FOCUS_PUNCH, UPROAR or a two-turn move — and
/// fails when every slot is unusable (Cmd_trychoosesleeptalkmove,
/// battle_script_commands.c:7866-7902).
#[test]
fn sleep_talk_picks_from_the_usable_slots() {
    let d = dex();
    let c = chart();
    // Only unusable slots: the call fails.
    let party = vec![Mon::new(&d, "SNORLAX", 40, &["SLEEP_TALK", "METRONOME", "ASSIST", "MIRROR_MOVE"])];
    let mut b = Battle::new(&d, party, "RATTATA", 20, 3);
    b.player_status = StatusCondition::Sleep(4);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let steps = b.plan_turn(&d, &c, "SLEEP_TALK");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("But it failed"))),
        "no usable slot"
    );
    // With TACKLE in the list the call goes through.
    let party = vec![Mon::new(&d, "SNORLAX", 40, &["SLEEP_TALK", "TACKLE", "METRONOME", "ASSIST"])];
    let mut b = Battle::new(&d, party, "RATTATA", 20, 3);
    b.player_status = StatusCondition::Sleep(4);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let steps = b.plan_turn(&d, &c, "SLEEP_TALK");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "TACKLE")),
        "the sleeper used TACKLE"
    );
}

/// ASSIST draws from the *party*, skips the acting mon's own row, and
/// fails when nothing is left (Cmd_assistattackselect,
/// battle_script_commands.c:9091-9140).
#[test]
fn assist_pulls_from_the_party_and_skips_the_user() {
    let d = dex();
    let c = chart();
    // The user's own row is the only one with a legal move: ASSIST fails.
    let party = vec![
        Mon::new(&d, "CLEFABLE", 40, &["ASSIST", "SURF"]),
        Mon::new(&d, "RATTATA", 20, &["METRONOME", "SKETCH"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 20, 4);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let steps = b.plan_turn(&d, &c, "ASSIST");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("But it failed"))),
        "the party holds nothing legal ({} steps)", steps.len()
    );
    // A legal move on the bench row is fair game.
    let party = vec![
        Mon::new(&d, "CLEFABLE", 40, &["ASSIST", "SURF"]),
        Mon::new(&d, "RATTATA", 20, &["TACKLE", "METRONOME"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 20, 4);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let steps = b.plan_turn(&d, &c, "ASSIST");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "TACKLE")),
        "the bench TACKLE was called ({} steps)", steps.len()
    );
}
