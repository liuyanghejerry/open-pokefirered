//! Copy moves regression tests.

use super::*;

/// MIMIC/SKETCH: the user's slot becomes the target's last move;
/// RAPID_SPIN clears the user's own bind/leech seed on a hit.
#[test]
fn mimic_and_rapid_spin() {
    let d = dex();
    let c = chart();
    // MIMIC copies the target's LAST move into the user's MIMIC slot.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIMIC", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.moves = vec![("GROWL".into(), 30), ("GUST".into(), 20)];
    // Cmd_mimicattackcopy copies gLastMoves[target] — the move the target
    // actually used last, not the tail of its moveset.
    b.enemy_last_move = Some("GUST".into());
    b.player.speed = 200; b.enemy.speed = 1; // consume prior LastMove before target sleeping MoveEnd invalidates it
    b.plan_turn(&d, &c, "MIMIC");
    assert_eq!(b.player.moves[0], ("GUST".into(), 5), "slot replaced with 5 PP");
    assert_eq!(b.player.moves[1], ("TACKLE".into(), b.player.moves[1].1), "other slot untouched");
    // SKETCH shares the effect mapping.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SKETCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 6);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.moves = vec![("EMBER".into(), 25)];
    b.enemy_last_printed_move = Some("EMBER".into());
    b.plan_turn(&d, &c, "SKETCH");
    assert_eq!(b.player.moves[0], ("EMBER".into(), d.move_("EMBER").unwrap().pp), "sketch copies full PP");
    // RAPID_SPIN: a hit clears the user's own bind and leech seed.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["RAPID_SPIN"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_trapped = 3;
    b.player_seeded = true;
    b.plan_turn(&d, &c, "RAPID_SPIN");
    assert_eq!(b.player_trapped, 0, "bind cleared by rapid spin");
    assert!(!b.player_seeded, "seed cleared by rapid spin");
}

/// METRONOME: the move randomly becomes another (non-forbidden) move;
/// its own PP is still consumed.
#[test]
fn metronome_randomizes() {
    let d = dex();
    let c = chart();
    let mut picked = std::collections::BTreeSet::new();
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["METRONOME"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let steps = b.plan_turn(&d, &c, "METRONOME");
        if let Some(dmg) = steps.iter().find_map(|st| match st {
            Step::Attack { damage, .. } => Some(*damage),
            _ => None,
        }) {
            picked.insert(dmg);
        }
    }
    assert!(picked.len() >= 3, "metronome varies its outcome: {picked:?}");
}

/// M354: TRANSFORM copies the target's species, stats (except HP),
/// types, ability, stat stages and moves (5 PP); a transformed target
/// can't be transformed again (decomp Cmd_transformdataexecution).
#[test]
fn transform_pp_ignores_target_exhaustion_and_keeps_actor_bonuses() {
    let d = dex(); let c = chart();
    for actor_player in [true, false] {
        let mut actor = Mon::new(&d, "SMEARGLE", 40, &["TRANSFORM"]);
        actor.ivs = [0; 6];
        actor.pp_ups = [3, 2, 1, 0]; actor.speed = 250;
        let mut target = Mon::new(&d, "MAGIKARP", 40,
            &["TACKLE", "RECOVER", "SKETCH", "SPLASH"]);
        for (slot, (_, pp)) in target.moves.iter_mut().enumerate() { *pp = [0, 1, 0, 4][slot]; }
        target.ivs = [31; 6];
        target.speed = 1;
        let player = if actor_player { actor.clone() } else { target.clone() };
        let reserve = Mon::new(&d, "SQUIRTLE", 40, &["SPLASH"]);
        let mut party = vec![player, reserve];
        let mut b = Battle::new(&d, party.clone(), "MAGIKARP", 40, 0);
        b.enemy = if actor_player { target } else { actor };
        b.plan_turn(&d, &c, if actor_player { "TRANSFORM" } else { "SPLASH" });
        let live = if actor_player { &b.player } else { &b.enemy };
        assert_eq!(live.moves.iter().map(|(_, pp)| *pp).collect::<Vec<_>>(), [5, 5, 1, 5]);
        assert_eq!(live.pp_ups, [3, 2, 1, 0]);
        assert_eq!(live.ivs, [31; 6]);
        let hidden = dynamic_move_view(&d, d.move_("HIDDEN_POWER").unwrap(), &live.ivs, 0).unwrap();
        assert_eq!((hidden.power, hidden.type_id), (70, 17), "copied IVs drive DARK Hidden Power");
        if actor_player {
            let mut without_switch = party.clone();
            b.finish(&mut without_switch, &mut firered_data::Bag::default());
            assert_eq!(without_switch[0].ivs, [0; 6], "battle-end writeback preserves original IVs");
            b.try_switch_with(1, false).unwrap();
            b.finish(&mut party, &mut firered_data::Bag::default());
            assert_eq!(party[0].species, "SMEARGLE");
            assert_eq!(party[0].ivs, [0; 6], "copied IVs never enter the original party");
            assert_eq!(party[0].moves, [("TRANSFORM".into(), 9)]);
            assert_eq!(party[0].pp_ups, [3, 2, 1, 0]);
        }
    }
}

#[test]
fn transform_picture_uses_target_form_and_own_palette_in_singles() {
    let d = dex(); let c = chart();
    for actor_player in [false, true] { for shiny in [false, true] {
        let mut actor = Mon::new(&d, "UNOWN", 40, &["TRANSFORM"]);
        actor.personality = 0; actor.shiny = shiny; actor.speed = 250;
        let mut target = Mon::new(&d, "UNOWN", 40, &["SPLASH"]);
        target.personality = 1; target.shiny = !shiny; target.speed = 1;
        let player = if actor_player { actor.clone() } else { target.clone() };
        let mut b = Battle::new(&d, vec![player, Mon::new(&d,"SQUIRTLE",40,&["SPLASH"])], "UNOWN",40,0);
        b.enemy = if actor_player { target } else { actor };
        settle_intro(&mut b, &d, &c);
        let framebuffer = || FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
        let mut before = framebuffer(); b.draw(&mut before); // cache original shiny letter A
        b.plan_turn(&d,&c,if actor_player { "TRANSFORM" } else { "SPLASH" });
        let live = if actor_player { &b.player } else { &b.enemy };
        assert_eq!(live.personality, 0); assert_eq!(live.shiny, shiny);
        let mut actual = framebuffer(); b.draw(&mut actual);
        if actor_player {
            assert_eq!(b.player_picture_personality, Some(1));
            b.player_picture_personality = None; b.player.personality = 1; b.player_shiny = None;
        } else {
            assert_eq!(b.enemy_picture_personality, Some(1));
            b.enemy_picture_personality = None; b.enemy.personality = 1; b.enemy_shiny = None;
        }
        let mut expected = framebuffer(); b.draw(&mut expected);
        let (ox,oy) = if actor_player { firered_data::battle_bg::player_pic_origin("UNOWN") }
            else { firered_data::battle_bg::enemy_pic_origin("UNOWN") };
        for y in oy.max(0)..(oy+64).min(114) { for x in ox.max(0)..(ox+64).min(240) {
            let i = (y as usize*240+x as usize)*4;
            assert_eq!(&actual.data[i..i+4],&expected.data[i..i+4]);
        } }
        if actor_player {
            b.player.personality = 0; b.player_picture_personality = Some(1);
            b.try_switch_with(1,false).unwrap();
            assert_eq!(b.player_picture_personality, None);
            assert_eq!(b.party[1].personality, 0);
        }
    } }
}

#[test]
fn transform_name_keeps_actor_and_reports_target_species() {
    let d = dex(); let c = chart();
    for actor_player in [false, true] { for nickname in ["", "INK"] {
        let mut actor = Mon::new(&d, "SMEARGLE", 40, &["TRANSFORM"]);
        actor.nickname = nickname.into(); actor.speed = 250;
        let mut target = Mon::new(&d, "MAGIKARP", 40, &["SPLASH"]);
        target.nickname = "BUBBLES".into(); target.speed = 1;
        let player = if actor_player { actor.clone() } else { target.clone() };
        let mut party = vec![player, Mon::new(&d, "SQUIRTLE",40,&["SPLASH"])];
        let mut b = Battle::new(&d, party.clone(), "MAGIKARP",40,0);
        b.enemy = if actor_player { target } else { actor };
        let name = if nickname.is_empty() { "SMEARGLE" } else { nickname };
        let steps = b.plan_turn(&d,&c,if actor_player { "TRANSFORM" } else { "SPLASH" });
        let prefix = if actor_player { "" } else { "Wild " };
        assert!(steps.iter().any(|s| matches!(s,Step::ShowText(t) if t == &format!("{prefix}{name} transformed into MAGIKARP!"))));
        let live = if actor_player { &b.player } else { &b.enemy };
        assert_eq!(live.display_name(), name);
        let steps = b.plan_turn(&d,&c,"SPLASH");
        let at = steps.iter().position(|s| matches!(s,Step::Attack { attacker_is_player, move_name, .. }
            if *attacker_is_player == actor_player && move_name == "SPLASH")).unwrap();
        b.script = steps; b.script_pos = at; b.apply_step_text();
        assert!(b.message.join(" ").contains(name));
        if actor_player {
            b.finish(&mut party,&mut firered_data::Bag::default());
            assert_eq!(party[0].nickname, nickname);
            b.try_switch_with(1,false).unwrap();
            b.finish(&mut party,&mut firered_data::Bag::default());
            assert_eq!(party[0].nickname, nickname);
            assert_eq!(party[0].species,"SMEARGLE");
        }
    } }
}

#[test]
fn transform_copies_the_target() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TRANSFORM"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.hp = b.player.max_hp / 2;
    b.player.speed = 200;
    b.enemy.moves = vec![("GROWL".into(), 30), ("TACKLE".into(), 35)];
    b.enemy.type_ids = vec![0, 1];
    b.enemy_stages.attack = 2;
    b.enemy_stages.defense = -1;
    b.plan_turn(&d, &c, "TRANSFORM");
    assert_eq!(b.player.species, "PIDGEY", "species copied");
    assert_eq!(b.player.attack, b.enemy.attack, "stats copied");
    assert_eq!(b.player.type_ids, vec![0, 1], "types copied");
    assert_eq!(b.player_stages.attack, 2, "stat stages copied");
    assert_eq!(b.player_stages.defense, -1);
    assert_eq!(
        b.player.moves.iter().map(|(_, pp)| *pp).collect::<Vec<_>>(),
        vec![5, 5],
        "copied moves cap at 5 PP"
    );
    assert_ne!(b.player.hp, 500, "HP wasn't copied from the target");
    assert!(b.player_transformed, "flag set");
    // A transformed target can't be transformed again.
    b.enemy.moves = vec![("TRANSFORM".into(), 10)];
    b.enemy.hp = 500;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "no double transform");
    assert_eq!(b.enemy.species, "PIDGEY", "enemy stayed itself");
}

/// MIRROR_MOVE only copies moves flagged FLAG_MIRROR_MOVE_AFFECTED;
/// PROTECT never enters the incoming-history bank.
#[test]
fn mirror_move_rejects_unflagged_moves() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIRROR_MOVE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.enemy.moves = vec![("PROTECT".into(), 30)];
    // Turn 1: the foe's PROTECT is recorded as its last move.
    b.plan_turn(&d, &c, "TACKLE");
    let steps = b.plan_turn(&d, &c, "MIRROR_MOVE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "The MIRROR MOVE failed!")),
            "unflagged move is not copyable");
}

/// MIRROR_MOVE copies the last eligible move received by its user.
#[test]
fn mirror_move_copies() {
    let d = dex();
    let c = chart();
    // Turn 1: the foe acts first (GROWL, recorded), then turn 2 the
    // player mirrors it: the copied GROWL lands on the foe.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIRROR_MOVE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("GROWL".into(), 30)];
    b.player.speed = 1; // the foe moves first on both turns
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player_stages.attack, -1, "foe's own growl landed");
    b.plan_turn(&d, &c, "MIRROR_MOVE");
    // The mirrored GROWL is used BY the player against the foe.
    assert_eq!(b.enemy_stages.attack, -1, "mirrored growl hits the foe");
    // No prior record: a fresh battle with the player first fails.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIRROR_MOVE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "MIRROR_MOVE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "The MIRROR MOVE failed!")), "no record fails");
}
