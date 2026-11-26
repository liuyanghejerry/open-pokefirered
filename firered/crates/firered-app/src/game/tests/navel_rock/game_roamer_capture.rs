// Original: StartRoamerBattle sets ROAMER, which BattleIntroRecordMonsToDex
// does not exclude. All successful balls share trysetcaught -> displaydexinfo
// -> givecaughtmon. Expectations below come from that original control flow.
// Only initial fixtures are written; progress uses Game.update and physical keys.
use super::*;

fn fixture() -> FireRedGame {
    let mut g = game_on("Route1", 10, 6);
    g.roamer = Some(firered_data::roamer::RoamerState {
        species: "SUICUNE".into(),
        level: firered_data::roamer::ROAMER_LEVEL,
        ivs: [0; 6],
        hp: Mon::new(&g.pokedex, "SUICUNE", 50, &["BUBBLE"]).max_hp,
        personality: Some(0x1234_5678),
        status: None,
        active: true,
        location: "Route1".into(),
        history: Default::default(),
    });
    g
}

#[test]
fn roamer_capture_original_intro_seen_precedes_effective_caught_snapshot() {
    for owned_suicune in [false, true] {
        let mut g = fixture();
        // DITTO's owned bit without Seen is not effective FLAG_GET_CAUGHT.
        // SUICUNE's intro Seen occurs before the catch script's own getter.
        g.dex_caught = vec!["MAGIKARP".into(), "DITTO".into()];
        g.dex_seen = vec!["MAGIKARP".into()];
        if owned_suicune { g.dex_caught.push("SUICUNE".into()); }
        g.start_roamer_battle();
        assert!(!g.dex_seen.iter().any(|s| s == "SUICUNE"), "admission precedes DrawTrainers");
        march_to_menu(&mut g);
        let b = g.battle.as_ref().unwrap();
        assert!(b.roamer);
        assert!(g.dex_seen.iter().any(|s| s == "SUICUNE"));
        let mut expected = vec!["MAGIKARP".to_string()];
        if owned_suicune { expected.push("SUICUNE".into()); }
        assert_eq!(b.caught_species, expected);
        assert_eq!(b.caught_new_dex, !owned_suicune);
    }
}

#[test]
fn roamer_capture_original_suicune_registers_before_real_delivery() {
    let mut g = fixture();
    g.bag.add("MASTER_BALL", 1);
    g.pending_encounter = Some(("RATTATA".into(), 3));
    g.pending_roamer = true;
    let initial_party_len = g.party.len();
    let mut input = InputState::new();
    input.begin_frame();
    g.update(&input);
    pump_encounter(&mut g);
    march_to_menu(&mut g);
    let b = g.battle.as_ref().expect("real pending encounter selected the roamer");
    assert!(b.roamer);
    assert_eq!(b.enemy.species, "SUICUNE");
    assert!(b.caught_new_dex);
    assert!(g.dex_seen.iter().any(|s| s == "SUICUNE"), "roamer intro records Seen");
    assert!(!g.dex_caught.iter().any(|s| s == "SUICUNE"));
    battle_bag_use(&mut g, "MASTER_BALL");
    let mut registration_before_delivery = false;
    for _ in 0..8000 {
        if let Some(b) = g.battle.as_ref() {
            if g.dex_caught.iter().any(|s| s == "SUICUNE") {
                registration_before_delivery |= !b.caught_was_delivered()
                    && g.party.len() == initial_party_len;
            }
        } else { break; }
        mash_frame(&mut g, GbButton::A);
    }
    assert!(registration_before_delivery,
        "trysetcaught writes Caught during the battle, before givecaughtmon");
    assert!(g.battle.is_none(), "real catch script and exit fade completed");
    assert_eq!(g.party.len(), initial_party_len + 1);
    assert_eq!(g.party.last().unwrap().species, "SUICUNE");
    assert!(g.dex_caught.iter().any(|s| s == "SUICUNE"));
    assert!(g.dex_seen.iter().any(|s| s == "SUICUNE"));
    assert!(!g.roamer.as_ref().unwrap().active);
    assert_eq!(g.battle_outcome, 7);
    assert_eq!(g.vars.get("VAR_RESULT"), 7);
}
