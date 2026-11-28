//! Shared fixtures and feature groups for `tests`.

use super::*;

/// M408: dismiss the intro message and run the healthbox entry slide out,
/// leaving the settled menu screen the drawing tests measure.
fn settle_intro(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    // The intro has a lead-in (the trainer pictures slide in for 120
    // frames) before the greeting and the tray appear; an A press skips
    // it, the next fast-forwards the typed text and the one after pages
    // the box away into the send-out ("Go! <mon>!", SEND_OUT_LEN frames
    // the ROM's battle script owns — presses are ignored until it is
    // done). Each pass runs a frame, so the loop bound covers the
    // timeline plus the presses.
    let mut a = InputState::new();
    for _ in 0..(2 * (SEND_OUT_LEN as usize + 140) + 40) {
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(d, c, &a);
        a.release(GbButton::A);
    }
    assert!(matches!(b.phase, BattlePhase::Menu), "the action menu came up");
    let mut idle = InputState::new();
    for _ in 0..24 {
        idle.begin_frame();
        b.update(d, c, &idle);
    }
}

/// Step the intro's send-out out. The ROM's battle script owns its frames
/// (presses are ignored), so tests that only care about the state behind it
/// advance the clock instead of pressing.
fn skip_sendout(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    let mut idle = InputState::new();
    // Each "…sent out…"/"Go!" line types out first (SEND_OUT_LEAD frames
    // past its last character), then that side's timeline runs: the foe's
    // throw, then the player's.
    for _ in 0..(2 * (SEND_OUT_LEAD + 64 + SEND_OUT_LEN + 8) + 32) {
        if b.sendout_t.is_some_and(|t| t >= SEND_OUT_LEN) {
            break;
        }
        idle.begin_frame();
        b.update(d, c, &idle);
    }
}

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

/// Damage falls within the FRLG 85-100% spread of the pre-spread
/// expectation, plus ±1 integer-ordering slop (the engine and the
/// test multiply in different orders).
fn assert_within_spread(got: u32, expected: u32, what: &str) {
    assert!(
        got + 1 >= expected * 85 / 100 && got <= expected + 1,
        "{what}: got {got}, expected ~{expected} (85-100% spread)"
    );
}

fn test_battle(seed: u32) -> Battle {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH", "TACKLE"])];
    Battle::new(&d, party, "PIDGEOT", 28, seed)
}

/// Frames a battle's own machine needs to reach the action menu again —
/// `None` means the turn never came back (the M1044 stall's shape).
fn frames_to_menu(b: &mut Battle, d: &Pokedex, c: &TypeChart, cap: u32) -> Option<u32> {
    for f in 0..cap {
        let mut a = InputState::new();
        a.begin_frame();
        a.press(GbButton::A);
        b.update(d, c, &a);
        a.release(GbButton::A);
        if matches!(b.phase, BattlePhase::Menu) {
            return Some(f);
        }
    }
    None
}

// ── M1046: the "fails before the animation" family ─────────────────────
//
// Each move below reaches its failure exit **before** the ROM's
// `attackanimation` (line numbers in each test's doc). The port used to
// push a `Step::Attack` there — the step that opens the strike chain
// (`StrikeBeat::Anim`) — so the beat waited on an animation the ROM never
// plays. The ROM prints its own lines and ends the move.

/// Plan the player's move and park the battle on its first script step,
/// the way `plan_turn`'s caller does.
fn plan_player_move(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
    b.script = b.plan_turn(d, c, mv);
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
}

/// A failure exit the ROM reaches before `attackanimation` must print its
/// lines and give the turn back: no `Step::Attack` for `blocked_move`
/// (nothing opens an animation gate), the attack string present/absent
/// exactly as the ROM's script has it, the ROM's own failure line, and the
/// menu back within bounded frames.
fn assert_fails_without_a_strike(
    b: &mut Battle,
    d: &Pokedex,
    c: &TypeChart,
    blocked_move: &str,
    attack_string: bool,
    fail_line: &str,
) {
    let label = format!("{}!", move_label(blocked_move));
    assert!(
        !b.script.is_empty(),
        "{blocked_move}: the plan has steps (a wrong move name would plan nothing)"
    );
    assert!(
        !b.script
            .iter()
            .any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == blocked_move)),
        "no `Step::Attack` for {blocked_move}: the ROM runs no `attackanimation` on this exit"
    );
    assert_eq!(
        b.script
            .iter()
            .any(|s| matches!(s, Step::ShowTextPage(_, t) if *t == label)
                || matches!(s, Step::NativeText {string_id:4,text,..} if text.lines().last()==Some(label.as_str()))),
        attack_string,
        "the attack string {label:?} on this exit"
    );
    assert!(
        b.script
            .iter()
            .any(|s| match s { Step::ShowText(t) => t == fail_line,
                Step::ShowTextPage(a, b) => format!("{a}\n{b}") == fail_line,
                Step::NativeText {text,..} => text == fail_line, _ => false }),
        "the ROM's failure line {fail_line:?} (script: {} steps)",
        b.script.len()
    );
    assert!(b.move_anim.is_none(), "nothing to animate");
    let frames = frames_to_menu(b, d, c, 1500);
    assert!(
        frames.is_some(),
        "the beat ends and the turn advances (phase {:?}, beat {:?})",
        b.debug_phase(),
        b.debug_beat()
    );
}

// ── M517: the ability batch ──────────────────────────────────────────────
//
// Each test runs the same battle twice — once with the ability under test
// and once with a neutral bearer — so the observation distinguishes
// "has it" from "doesn't". Reverting the ability's call site flips the
// asserted value back to the control's.

/// One wild battle with the player's chosen move: the shared harness for
/// the M517 ability tests (`tune` overrides stats/abilities/weather).
fn ability_run(
    d: &Pokedex,
    c: &TypeChart,
    player_species: &str,
    moves: &[&str],
    enemy_species: &str,
    player_move: &str,
    seed: u32,
    tune: &dyn Fn(&mut Battle),
) -> (Battle, Vec<Step>) {
    let party = vec![Mon::new(d, player_species, 30, moves)];
    let mut b = Battle::new(d, party, enemy_species, 30, seed);
    tune(&mut b);
    let steps = b.plan_turn(d, c, player_move);
    (b, steps)
}

// ── M518: the weather family, the drain/phase-out guards, PP ────────────

/// A battle whose intro has been settled (the switch-in abilities have
/// fired) — the M518 harness, with the abilities applied *before* the
/// send-out the way the ROM's entry effects are.
fn entry_battle(
    d: &Pokedex,
    c: &TypeChart,
    player_species: &str,
    player_moves: &[&str],
    player_ability: Option<&str>,
    enemy_species: &str,
    enemy_ability: Option<&str>,
    seed: u32,
) -> Battle {
    let party = vec![Mon::new(d, player_species, 30, player_moves)];
    let mut b = Battle::new(d, party, enemy_species, 30, seed);
    b.player.ability = player_ability.map(String::from);
    b.enemy.ability = enemy_ability.map(String::from);
    settle_intro(&mut b, d, c);
    b
}

/// Drive one planned turn with no input and collect every distinct box
/// content it puts up, plus how many frames the strike's animation was up
/// (M1051): the shield's line is `resultmessage`'s own, so it lives in the
/// box rather than in the plan's `Step` list.
fn turn_pages(
    d: &Pokedex,
    c: &TypeChart,
    b: &mut Battle,
    steps: Vec<Step>,
) -> (Vec<Vec<String>>, usize, Vec<String>) {
    b.script = steps;
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let mut idle = InputState::new();
    let mut pages: Vec<Vec<String>> = Vec::new();
    let mut anim_frames = 0usize;
    let mut anim_labels: Vec<String> = Vec::new();
    for _ in 0..2400 {
        idle.begin_frame();
        b.update(d, c, &idle);
        if let Some(anim) = b.move_anim.as_ref() {
            anim_frames += 1;
            let label = anim.script_label().to_string();
            if anim_labels.last() != Some(&label) {
                anim_labels.push(label);
            }
        }
        if pages.last() != Some(&b.message) {
            pages.push(b.message.clone());
        }
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
    }
    (pages, anim_frames, anim_labels)
}

fn roaming_board(d: &Pokedex, player_move: &str) -> Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"MAGIKARP",30,&[player_move])],"SUICUNE",50,7);
    b.roamer=true;b.enemy.moves=vec![("TACKLE".into(),20),("SPLASH".into(),40)];
    b.player.speed=1;b.enemy.speed=999;b.player.hp=5000;b.player.max_hp=5000;
    b.enemy.hp=5000;b.enemy.max_hp=5000;
    b
}

// The nickname cursor is created only after native printer/controller EOS.
// Drive real callbacks and publish their windows before inspecting pixels.
fn wait_for_capture_nickname_choice(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    for _ in 0..2000 {
        if let Some(p) = b.native_text_debug() {
            if p["string_id"] == 269 && p["input_ready"] == true {
                assert!(matches!(b.phase, BattlePhase::NicknameAsk {..}));
                assert_eq!(p["active"], false);
                assert_eq!(p["controller_pending"], false);
                return;
            }
        }
        b.update(d,c,&InputState::new());
        b.dex_registration_vblank();
    }
    panic!("nickname choice did not become ready: {:?}", b.native_text_debug());
}

/// The beat `BattleScript_SpikesOnFaintedBattler` runs for a walker the bill
/// killed, on either side: its own hurt line, then `tryfaintmon`'s faint
/// (data/battle_scripts_1.s:3371-3384), then the beat that follows where it
/// drops — its `getexp` on the foe's side (:3382-3384), the survivor's
/// send-out on the player's. The faint names the walker off the step —
/// `Step::FaintNamed` carries its name and species — because the field
/// already holds the mon behind it, which is the mon `Step::Faint` would
/// have named. `display` is the name the lines spell (`Foe RATTATA` for a
/// foe, a bare `RATTATA` for the player's own mon), `species` the cry it
/// carries, and `next_beat` the step the faint has to precede.
fn assert_walker_faints_where_it_drops(
    steps: &[Step],
    display: &str,
    species: &str,
    next_beat: usize,
) {
    let hurt = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t == &format!("{display} is hurt by SPIKES!")))
        .unwrap_or_else(|| panic!("{display}'s bill is printed where it lands"));
    let faint = steps
        .iter()
        .position(|s| matches!(s, Step::FaintNamed { name, .. } if name == display))
        .unwrap_or_else(|| panic!("{display}'s own faint is announced"));
    let cried = steps
        .iter()
        .find_map(|s| match s {
            Step::FaintNamed { name, species, .. } if name == display => Some(species.as_str()),
            _ => None,
        })
        .expect("the faint step carries a species");
    assert_eq!(cried, species, "the faint step cries the walker's own species");
    assert!(hurt < faint, "{display}'s faint runs after its bill ({hurt} < {faint})");
    assert!(
        faint < next_beat,
        "{display}'s faint runs before the beat that follows it ({faint} < {next_beat})"
    );
}

/// A battle with `move` in the lead's first slot, ready to be driven from
/// a script the test writes itself (M867's own chain tests).
fn strike_battle(move_name: &str) -> Battle {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &[move_name])];
    let mut b = Battle::new(&d, party, "PIDGEOT", 28, 7);
    b.enemy.hp = 200;
    b.enemy.max_hp = 200;
    b
}

// Native wild choice, accuracy, critical, variance, then contact draw.
fn contact_board_rng(seed: u32) -> EncounterRng {
    let mut rng=EncounterRng::new(seed);
    advance_wild_turn_choice_rng(&mut rng,&[0]);
    rng.next(100);rng.next(65536);rng.next(16);
    rng
}

#[path = "core/ability_effects.rs"]
mod ability_effects;
#[path = "core/ai_items.rs"]
mod ai_items;
#[path = "core/ai_moves.rs"]
mod ai_moves;
#[path = "core/ai_switching.rs"]
mod ai_switching;
#[path = "core/animation.rs"]
mod animation;
#[path = "core/audio.rs"]
mod audio;
#[path = "core/bag.rs"]
mod bag;
#[path = "core/capture.rs"]
mod capture;
#[path = "core/combat_effects.rs"]
mod combat_effects;
#[path = "core/copy_moves.rs"]
mod copy_moves;
#[path = "core/strike_effects.rs"]
mod strike_effects;
#[path = "core/damage.rs"]
mod damage;
#[path = "core/entry.rs"]
mod entry;
#[path = "core/experience.rs"]
mod experience;
#[path = "core/faints.rs"]
mod faints;
#[path = "core/future_attacks.rs"]
mod future_attacks;
#[path = "core/healing.rs"]
mod healing;
#[path = "core/held_items.rs"]
mod held_items;
#[path = "core/interception.rs"]
mod interception;
#[path = "core/menu.rs"]
mod menu;
#[path = "core/messages.rs"]
mod messages;
#[path = "core/move_rules.rs"]
mod move_rules;
#[path = "core/multi_hit.rs"]
mod multi_hit;
#[path = "core/options.rs"]
mod options;
#[path = "core/outcome.rs"]
mod outcome;
#[path = "core/party.rs"]
mod party;
#[path = "core/pp_and_locks.rs"]
mod pp_and_locks;
#[path = "core/render.rs"]
mod render;
#[path = "core/residuals.rs"]
mod residuals;
#[path = "core/status.rs"]
mod status;
#[path = "core/summary.rs"]
mod summary;
#[path = "core/trainer_card.rs"]
mod trainer_card;
#[path = "core/turn_order.rs"]
mod turn_order;
#[path = "core/tutorial.rs"]
mod tutorial;
#[path = "core/all_354_moves_bpre.rs"]
mod all_354_moves_bpre;
#[path = "core/all_77_abilities_bpre.rs"]
mod all_77_abilities_bpre;
