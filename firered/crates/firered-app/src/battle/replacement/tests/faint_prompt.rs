//! Real selected attacks reach the native faint-replacement question.
use super::*;
use crate::battle::{action_finished::Stage, BattleOutcome};
use dotzuki_engine::render::{FrameBuffer, Rgba};

fn until(b: &mut Battle, d: &Pokedex, c: &TypeChart, ready: impl Fn(&Battle) -> bool) {
    for frame in 0..16000 {
        if ready(b) {
            return;
        }
        if b.single_party_debug().is_some() {
            b.update(d, c, &InputState::new());
        } else {
            tick(b, d, c, frame);
        }
    }
    panic!(
        "faint flow stalled: {:?} {:?}",
        b.message,
        b.single_replacement_debug()
    );
}

fn ready(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    until(b, d, c, |b| b.single_faint_decision_cursor().is_some());
    assert_eq!(b.single_faint_decision_cursor(), Some(0));
    assert!(b.native_text.as_ref().unwrap().complete());
}

fn capture(b: &mut Battle, name: &str) {
    let before = (
        b.frame,
        b.rng.state(),
        b.rng.calls(),
        b.single_replacement_debug(),
    );
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    b.draw(&mut fb);
    let pixels = fb.data.clone();
    b.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(
        before,
        (
            b.frame,
            b.rng.state(),
            b.rng.calls(),
            b.single_replacement_debug()
        )
    );
    if let Ok(path) = std::env::var("FIRERED_FAINT_PROMPT_CAPTURE") {
        let path = std::path::Path::new(&path);
        std::fs::create_dir_all(path).unwrap();
        fb.save_png(&path.join(format!("{name}.png"))).unwrap();
    }
}

fn required(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    until(b, d, c, |b| {
        b.single_party_debug()
            .is_some_and(|m| m["phase"] == "Picking")
    });
    assert_eq!(b.single_party_debug().unwrap()["purpose"], "Required");
}

fn wild(d: &Pokedex) -> Battle {
    let mut lead = Mon::new(d, "EEVEE", 30, &["SPLASH"]);
    lead.hp = 1;
    lead.speed = 1;
    lead.ability = None;
    let backup = Mon::new(d, "PIDGEY", 30, &["SPLASH"]);
    let mut b = Battle::new(d, vec![lead, backup], "RATTATA", 30, 5);
    b.enemy.moves = vec![("TACKLE".into(), 35)];
    b.enemy.speed = 200;
    b.enemy.ability = None;
    b.phase = BattlePhase::Menu;
    b.text_speed = 2;
    b.anim_on = false;
    b.obedience.exempt = true;
    b
}

fn reach_question(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    tap(b, d, c, GbButton::A);
    tap(b, d, c, GbButton::A);
    for frame in 0..16000 {
        if b.single_replacement_debug()
            .is_some_and(|r| r["reason"] == "UseNext")
        {
            return;
        }
        if b.single_party_debug().is_some() {
            break;
        }
        tick(b, d, c, frame);
    }
    panic!(
        "wild faint skipped Use next POKéMON: {:?} {:?}",
        b.message,
        b.single_party_debug()
    );
}

#[test]
fn wild_faint_asks_before_opening_the_required_party() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = wild(d);
    reach_question(&mut b, d, &c);
    assert_eq!(b.player.hp, 0);
    assert!(b.single_party_debug().is_none());
    assert!(b.single_action_owner.pending().is_some());
    ready(&mut b, d, &c);
    assert_eq!(b.message, ["Use next POKéMON?"]);
    let rng = (b.rng.state(), b.rng.calls());
    for _ in 0..60 {
        b.update(d, &c, &InputState::new());
    }
    assert_eq!(rng, (b.rng.state(), b.rng.calls()));
    assert_eq!(b.single_faint_decision_cursor(), Some(0));
    capture(&mut b, "use-next");
    tap(&mut b, d, &c, GbButton::A);
    required(&mut b, d, &c);
    tap(&mut b, d, &c, GbButton::B);
    assert_eq!(b.single_party_debug().unwrap()["phase"], "Picking");
    choose(&mut b, d, &c, 1);
    until(&mut b, d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "PIDGEY");
    assert_eq!(b.player.hp, b.player.max_hp);
    assert_eq!(b.party[1].hp, 0);
    assert_eq!(
        b.enemy.moves[0].1, 34,
        "replacement never grants another enemy action"
    );
    assert_eq!(
        b.party[1].moves[0].1, 40,
        "the fainted member's selected move was cancelled"
    );
    assert_eq!(b.run_tries, 0);
}

#[test]
fn wild_faint_no_bypasses_run_admission_and_skips_all_remaining_actions() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for item in [false, true] {
        let mut b = wild(d);
        if item {
            b.player.held_item = Some("SMOKE_BALL".into());
        } else {
            b.player.speed = 300;
        }
        b.enemy.ability = Some("SHADOW_TAG".into());
        reach_question(&mut b, d, &c);
        ready(&mut b, d, &c);
        let completed = b.single_action_owner.completed();
        let rng = (b.rng.state(), b.rng.calls());
        let mut keys = InputState::new();
        keys.press(GbButton::A);
        keys.press(GbButton::B); // original Cmd_yesnobox gives B priority
        b.update(d, &c, &keys);
        until(&mut b, d, &c, |b| b.outcome.is_some());
        assert_eq!(b.outcome, Some(BattleOutcome::Ran));
        assert_eq!(b.single_action_owner.native_attacker(),1);
        assert_eq!(b.native_text_debug().unwrap()["string_id"],223,
            "NO retains the enemy attacker, so it does not choose the player's Smoke Ball ending");
        assert_eq!(b.run_tries, if item { 0 } else { 1 });
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        assert_eq!(b.player.species, "EEVEE");
        assert!(b.single_party_debug().is_none());
        assert_eq!(b.single_action_owner.completed(), completed + 1);
        assert_eq!(b.enemy.moves[0].1, 34);
    }
}

#[test]
fn failed_faint_escape_waits_for_the_original_prompt_then_requires_a_replacement() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = wild(d);
    reach_question(&mut b, d, &c);
    ready(&mut b, d, &c);
    let calls = b.rng.calls();
    let mut keys = InputState::new();
    keys.press(GbButton::Down);
    keys.press(GbButton::A);
    b.update(d, &c, &keys);
    // speed=1/200, tries=0 gives threshold 0, so any actual RNG draw fails.
    for _ in 0..400 {
        assert!(b.single_party_debug().is_none());
        b.update(d, &c, &InputState::new());
    }
    assert_eq!(b.run_tries, 1);
    assert_eq!(b.rng.calls(), calls + 1);
    assert_eq!(b.message, ["Can't escape!"]);
    assert!(
        !b.native_text.as_ref().unwrap().complete(),
        "\\p waits for acknowledgement"
    );
    capture(&mut b, "cant-escape");
    tap(&mut b, d, &c, GbButton::A);
    required(&mut b, d, &c);
    choose(&mut b, d, &c, 1);
    until(&mut b, d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "PIDGEY");
    assert_eq!(b.enemy.moves[0].1, 34);
}

#[test]
fn wild_spikes_repeats_the_question_without_ending_the_switch_action() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut party: Vec<_> = ["EEVEE", "SQUIRTLE", "BULBASAUR", "PIDGEY"]
        .into_iter()
        .map(|name| Mon::new(d, name, 30, &["SPLASH"]))
        .collect();
    party[1].hp = 1;
    party[2].hp = 1;
    let mut b = Battle::new(d, party, "RATTATA", 30, 5);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy_spikes = 3;
    b.phase = BattlePhase::Menu;
    b.text_speed = 2;
    b.anim_on = false;
    tap(&mut b, d, &c, GbButton::Down);
    tap(&mut b, d, &c, GbButton::A);
    choose(&mut b, d, &c, 1);
    for (outgoing, slot) in [("SQUIRTLE", 2), ("BULBASAUR", 3)] {
        ready(&mut b, d, &c);
        assert_eq!(b.player.species, outgoing);
        let ticket = b.single_action_owner.pending().unwrap();
        assert_eq!(ticket.stage, Stage::Script);
        assert!(ticket.terminal.is_none());
        tap(&mut b, d, &c, GbButton::A);
        required(&mut b, d, &c);
        choose(&mut b, d, &c, slot);
    }
    until(&mut b, d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "PIDGEY");
    assert_eq!(b.player.hp, b.player.max_hp);
    assert_eq!(b.enemy.moves[0].1, 40);
}

#[test]
fn wild_last_member_faint_never_offers_use_next() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = wild(d);
    b.party.truncate(1);
    b.origin.truncate(1);
    tap(&mut b, d, &c, GbButton::A);
    tap(&mut b, d, &c, GbButton::A);
    for frame in 0..16000 {
        assert!(!b
            .single_replacement_debug()
            .is_some_and(|r| r["reason"] == "UseNext"));
        if b.outcome.is_some() {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert_eq!(b.outcome, Some(BattleOutcome::Lost));
}

#[test]
fn self_faint_escape_keeps_the_player_attacker_even_without_its_sprite() {
    let d=Pokedex::shared();let c=TypeChart::load();
    for animations in [false,true] {
        let mut b=wild(d);
        b.anim_on=animations;
        b.player.moves=vec![("SELF_DESTRUCT".into(),5)];
        b.player.speed=999;b.player.attack=1;
        b.player.held_item=Some("SMOKE_BALL".into());
        b.enemy.hp=999;b.enemy.max_hp=999;b.enemy.defense=999;
        b.enemy.speed=1;b.enemy.moves=vec![("SPLASH".into(),40)];
        reach_question(&mut b,d,&c);ready(&mut b,d,&c);
        assert_eq!(b.player.hp,0);
        assert_eq!(b.single_action_owner.native_attacker(),0);
        tap(&mut b,d,&c,GbButton::B);
        until(&mut b,d,&c,|b|b.outcome.is_some());
        assert_eq!(b.outcome,Some(BattleOutcome::Ran));
        assert_eq!(b.native_text_debug().unwrap()["string_id"],338);
        assert_eq!(b.enemy.moves[0].1,40,"the unused selected action must stay cancelled");
        assert_eq!(b.player.held_item.as_deref(),Some("SMOKE_BALL"));
    }
}
