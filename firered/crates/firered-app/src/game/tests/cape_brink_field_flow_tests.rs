//! Physical Game acceptance courses, derived from original move_tutors.inc,
//! field_specials.c and party_menu.c (next-002/original-functions.json).
//! Fixture writes stop before the first update. All later transitions use
//! physical InputState through Game.update; observations never run a callback.
//! Root owns registration and Cargo. These are authored courses, not a claim
//! of runtime or platform verification until the recorded gate runs them.
use super::*;
use firered_data::native_mail::{NativeMail, NativeMailBank, NO_MAIL};
use serde_json::{json, Value};

#[path = "cape_brink_field_flow_tests/task_compare_candidate.rs"]
mod tutor_stream_actual_game_tests;

#[path = "cape_brink_field_flow_tests/summary_latch.rs"]
mod summary_latch_tests;

const FAMILY: [&str; 3] = [
    "FLAG_TUTOR_FRENZY_PLANT",
    "FLAG_TUTOR_BLAST_BURN",
    "FLAG_TUTOR_HYDRO_CANNON",
];
const ALL: &str = "FLAG_LEARNED_ALL_MOVES_AT_CAPE_BRINK";
const TEMP: &str = "FLAG_TEMP_2";
const FULL: [&str; 4] = ["FLAMETHROWER", "SLASH", "SMOKESCREEN", "SCARY_FACE"];
const REPLACE: &str = "Task_HandleReplaceMoveYesNoInput";
const STOP: &str = "Task_HandleStopLearningMoveYesNoInput";
const LEARNED: &str = "Task_DoLearnedMoveFanfareAfterText";
const FANFARE: &str = "Task_LearnNextMoveOrClosePartyMenu";
const FORGOT: &str = "Task_PartyMenuReplaceMove";

fn mon(species: &str, friendship: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&Pokedex::load(), species, 50, moves);
    m.nickname = "AERO".into();
    m.friendship = friendship;
    m.mail_id = Some(NO_MAIL);
    m.pp_ups = [2, 3, 1, 2];
    for (i, (_, pp)) in m.moves.iter_mut().enumerate() {
        *pp = (i + 1) as u8;
    }
    m
}

fn fixture(party: Vec<Mon>) -> FireRedGame {
    init_keys();
    let mut g = FireRedGame::new("TwoIsland_CapeBrink_House").unwrap();
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.player_name = "RED".into();
    g.rival_name = "BLUE".into();
    g.trainer_id = 0x1234_5678;
    g.text_speed = 2;
    g.button_mode = 1;
    g.party = party;
    g.bag = firered_data::Bag::default();
    for (name, count) in [
        ("ANTIDOTE", 3),
        ("ORANGE_MAIL", 2),
        ("TM01", 1),
        ("ORAN_BERRY", 7),
    ] {
        assert!(g.bag.add(name, count));
    }
    let mut bank = NativeMailBank::cleared();
    // Every byte, including empty/stale sender words, is a protected payload.
    for (i, record) in bank.0.iter_mut().enumerate() {
        *record = NativeMail(std::array::from_fn(|j| (i * 37 + j * 11 + 19) as u8));
        record.set_item(0);
    }
    g.native_mail = Some(bank);
    let mut boxed = mon("PIKACHU", 99, &["THUNDER_SHOCK", "GROWL"]);
    boxed.nickname = "BOXGUARD".into();
    g.pc_boxes[2].insert_slot(17, boxed).unwrap();
    g.vars.set("VAR_0x8005", 0x5a5a);
    g.vars.set("VAR_0x8006", 0x6b6b);
    g.vars.set("VAR_RESULT", 1);
    g.teleport(4, 5);
    g.actor.set_facing(Direction::Up);
    g
}

fn step(g: &mut FireRedGame, buttons: &[GbButton]) {
    let mut input = InputState::new();
    for &b in buttons {
        input.press(b);
    }
    g.update(&input);
}
fn idle(g: &mut FireRedGame) {
    step(g, &[]);
}
fn tap(g: &mut FireRedGame, button: GbButton) {
    idle(g);
    step(g, &[button]);
}
fn host(g: &FireRedGame) -> Value {
    g.native_field_tutor
        .as_ref()
        .map_or(Value::Null, |h| h.debug())
}
fn state(g: &FireRedGame) -> Value {
    json!({"host":host(g), "result":g.vars.get("VAR_RESULT"),
        "field":g.native_field_message.debug(), "field_fault":g.legacy_field_text.fault,
        "script":g.script_run.as_ref().map(|r|json!({"label":r.label,"wait":format!("{:?}",r.wait),"frames":r.frames})),
        "dialogue":g.dialogue.as_ref().map(|d|json!({"text":d.text(),"choice":d.awaiting_choice(),"printer_done":d.printer_done()})),
        "menu":g.menu.as_ref().map(|m|format!("{:?}",m.state)),
        "fanfare":g.sfx.fanfare_task_active(), "locked":[g.script_lock,g.script_lock_all]})
}
fn payload(g: &FireRedGame) -> Value {
    let s = serde_json::to_value(g.to_save()).unwrap();
    json!({"party":s["party"], "bag":s["bag"], "mail":s["native_mail"],
        "boxes":s["pc_boxes"], "pc_mons":s["pc_mons"], "pc_items":s["pc_items"],
        "daycare":s["daycare"], "daycare2":s["daycare2"], "egg":s["daycare_egg"],
        "money":s["money"], "registered_item":s["registered_item"]})
}
fn expect_payload(g: &FireRedGame, expected: &Value) {
    assert_eq!(
        &payload(g),
        expected,
        "only original selected-slot writes are allowed: {}",
        state(g)
    );
}
fn taught_payload(before: &Value, slot: usize, move_slot: usize, name: &str, pp: u8) -> Value {
    let mut expected = before.clone();
    expected["party"][slot]["moves"][move_slot] = json!([name, pp]);
    expected["party"][slot]["pp_ups"][move_slot] = json!(0);
    expected
}
fn free_payload(before: &Value, slot: usize, name: &str) -> Value {
    let mut expected = before.clone();
    expected["party"][slot]["moves"]
        .as_array_mut()
        .unwrap()
        .push(json!([name, 5]));
    // pokemon.c GiveMoveToBoxMon writes MOVE and basePP only. Even the stale
    // PPbonus belonging to this previously empty slot remains untouched.
    expected
}
fn no_flags(g: &FireRedGame) {
    for flag in FAMILY.into_iter().chain([ALL, TEMP]) {
        assert!(!g.has_flag(flag), "premature {flag}: {}", state(g));
    }
}
fn false_pending(g: &FireRedGame) {
    assert_eq!(
        g.vars.get("VAR_RESULT"),
        0,
        "RESULT waits for learned/fanfare/fresh key: {}",
        state(g)
    );
    no_flags(g);
    assert!(
        g.native_field_tutor.is_some() && g.script_overlay.is_some(),
        "lesson retains ownership: {}",
        state(g)
    );
}

// Independent charmap subset: pokefirered/charmap.txt A=BB, a=D5, !=AB,
// space=00, newline=FE, EOS=FF. This checks original body and placeholders,
// rather than accepting an old g.notice banner or the adapter's own label.
fn native_ascii(text: &str) -> Vec<u8> {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' => 0xbb + (b - b'A'),
            b'a'..=b'z' => 0xd5 + (b - b'a'),
            b'0'..=b'9' => 0xa1 + (b - b'0'),
            b' ' => 0,
            b'\n' => 0xfe,
            b'!' => 0xab,
            b'.' => 0xad,
            b'?' => 0xac,
            _ => panic!("unqualified test charmap byte {b}"),
        })
        .collect()
}
fn printer_raw(g: &FireRedGame) -> Vec<u8> {
    host(g)["printer"]["raw"]
        .as_array()
        .map_or_else(Vec::new, |a| {
            a.iter().map(|b| b.as_u64().unwrap() as u8).collect()
        })
}
fn native_contains(g: &FireRedGame, text: &str) -> bool {
    let raw = printer_raw(g);
    let needle = native_ascii(text);
    raw.windows(needle.len()).any(|w| w == needle)
}
fn assert_learned_body(g: &FireRedGame, nickname: &str, move_name: &str) {
    let mut expected = native_ascii(&format!("{nickname} learned\n{move_name}!"));
    expected.push(0xff);
    assert_eq!(
        printer_raw(g),
        expected,
        "original gText_PkmnLearnedMove3: {}",
        state(g)
    );
}

// Observe the actual expanded input of the published field printer. As with
// the former Dialogue::text observation, this is the complete message body,
// not a claim that every glyph is already visible. Tutor-owned message tests
// below retain their independent native byte expectations.
fn script_text(g: &FireRedGame) -> Option<String> {
    if let Some(d) = &g.dialogue {
        return Some(d.text());
    }
    let p = g.native_field_message.debug();
    if p["frame_visible"].is_null() || p["printer"]["visible"] != true
        || p["printer_runs"].as_u64().unwrap_or(0) == 0 {
        return None;
    }
    let raw = p["printer"]["raw"].as_array()?.iter()
        .map(|b| b.as_u64().unwrap() as u8).collect::<Vec<_>>();
    Some(super::tests::field082_decode(&raw))
}
fn script_question_ready(g: &FireRedGame) -> bool {
    let p = g.native_field_message.debug();
    g.native_field_tasks.pool.slots.iter().any(|t|
        t.active && t.function == crate::field_tasks::Function::FieldYesNo && t.data[2] >= 5)
        && p["yes_no"]["visible_shown"] == true && p["yes_no"]["pending"] == false
}

fn text_step(g: &mut FireRedGame) {
    let h = host(g);
    if !h.is_null() {
        // Acknowledgements are sent only to a real paused native printer.
        // Neither inactive printers nor unready YESNO/Summary get auto-A.
        if h["printer"]["active"] == true
            && matches!(
                h["printer"]["state"].as_str(),
                Some("Wait" | "Clear" | "ScrollStart")
            )
        {
            tap(g, GbButton::A);
        } else {
            idle(g);
        }
        return;
    }
    let p = g.native_field_message.debug();
    // Never let automatic paragraph acknowledgements answer either script
    // question. Each course supplies its explicit YES/NO/B input below.
    if g.native_field_tasks.pool.slots.iter().any(|t|
        t.active && t.function == crate::field_tasks::Function::FieldYesNo) {
        idle(g);
        return;
    }
    let native_page = p["printer"]["active"] == true
        && matches!(p["printer"]["state"].as_str(), Some("Wait" | "Clear" | "ScrollStart"));
    let script_button = g.script_run.as_ref().is_some_and(|r| r.wait == ScriptWait::Button)
        || (g.native_script.primary.mode == native_script_game::Mode::Native
            && g.native_script.primary.native == Some(native_script_game::Predicate::Button));
    let page = g.dialogue.as_ref().is_some_and(|d| {
        d.box_landed()
            && !d.turn_pending
            && !d.scroll_running
            && !d.scroll_start
            && d.scroll_settle == 0
            && d.pause == 0
            && d.se_wait == 0
            && (d.wait_press
                || d.scroll_wait().is_some()
                || (d.finished_page() && d.page + 1 < d.pages.len())
                || (!d.script_question
                    && d.printer_done()
                    && g.script_run
                        .as_ref()
                        .is_some_and(|r| matches!(r.wait, ScriptWait::Box | ScriptWait::Button))))
    });
    if native_page || script_button || page {
        tap(g, GbButton::A);
    } else {
        idle(g);
    }
}
fn drive(
    g: &mut FireRedGame,
    label: &str,
    predicate: impl Fn(&FireRedGame) -> bool,
) -> Vec<String> {
    let mut said = Vec::new();
    let mut recent = std::collections::VecDeque::new();
    for _ in 0..12000 {
        if let Some(text) = script_text(g) {
            if said.last() != Some(&text) {
                said.push(text);
            }
        }
        let s = state(g);
        if recent.back() != Some(&s) {
            recent.push_back(s);
            if recent.len() > 10 {
                recent.pop_front();
            }
        }
        if predicate(g) {
            return said;
        }
        assert!(
            g.battle.is_none(),
            "{label}: unexpected battle; {recent:#?}"
        );
        assert!(g.legacy_field_text.fault.is_none() && g.native_script.error.is_none(),
            "{label}: actual script/printer fault; {recent:#?}");
        text_step(g);
    }
    panic!("{label}: physical course timed out; {recent:#?}");
}
fn wait(g: &mut FireRedGame, label: &str, predicate: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..12000 {
        if predicate(g) {
            return;
        }
        idle(g);
    }
    panic!("{label}: idle callback timeout: {}", state(g));
}
fn done(g: &FireRedGame) -> bool {
    g.native_field_tutor.is_none()
        && g.menu.is_none()
        && g.dialogue.is_none()
        && g.script_overlay.is_none()
        && g.script_run.is_none()
        && !g.script_lock
        && !g.script_lock_all
        && !g.has_active_movements()
        && g.native_field_message.debug()["frame_visible"].is_null()
}
fn finish(g: &mut FireRedGame) -> Vec<String> {
    drive(g, "original field script releases", done)
}
fn assert_field_visible(g: &mut FireRedGame) {
    assert!(
        done(g),
        "field ownership must return before visual assertion"
    );
    assert_eq!(
        g.fade_level,
        0.0,
        "the original field fade must finish: {}",
        state(g)
    );
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let mut colors = std::collections::BTreeSet::new();
    let mut nonblack = 0;
    for rgba in fb.data.chunks_exact(4) {
        let rgb = [rgba[0], rgba[1], rgba[2]];
        colors.insert(rgb);
        nonblack += usize::from(rgb != [0, 0, 0]);
    }
    // A real rebuilt room has multiple tile/object palette colors. Uniform
    // black/white fills and a stranded original FADE_TO_BLACK cannot pass.
    assert!(
        colors.len() > 8 && nonblack > 240 * 16,
        "returned map must actually draw visible room content: colors={} nonblack={nonblack}, {}",
        colors.len(),
        state(g)
    );
}
fn talk(g: &mut FireRedGame) {
    tap(g, GbButton::A);
    wait(g, "physical NPC interaction starts original scene", |g| {
        g.script_run.is_some() || g.dialogue.is_some() || g.native_field_tutor.is_some()
    });
}
fn offer(g: &mut FireRedGame) {
    talk(g);
    let hop_seen = std::cell::Cell::new(false);
    drive(g, "original first tutor question", |g| {
        if g.npcs
            .iter()
            .any(|npc| npc.script.ends_with("EventScript_StarterTutor") && npc.jump_z < 0)
        {
            hop_seen.set(true);
        }
        script_question_ready(g)
    });
    assert!(
        hop_seen.get(),
        "the original pre-offer movement hops on the spot"
    );
    let tutor = g
        .npcs
        .iter()
        .find(|npc| npc.script.ends_with("EventScript_StarterTutor"))
        .unwrap();
    assert!(!tutor.script_step, "a jump does not displace the NPC");
    assert_eq!(
        tutor.facing,
        Direction::Down,
        "face the player south of the tutor"
    );
    let text = script_text(g).expect("published first native question");
    assert!(
        text.contains("Will you allow") && text.contains("learn my"),
        "first original question: {text}"
    );
}
fn second_question(g: &mut FireRedGame) {
    tap(g, GbButton::A);
    drive(g, "distinct only-once question", |g| {
        script_question_ready(g)
    });
    let text = script_text(g).expect("published second native question");
    assert!(
        text.contains("This move can be learned only") && text.contains("once. Is that okay?"),
        "second original question: {text}"
    );
}
fn enter(g: &mut FireRedGame, before: &Value) {
    offer(g);
    expect_payload(g, before);
    no_flags(g);
    second_question(g);
    expect_payload(g, before);
    no_flags(g);
    tap(g, GbButton::A);
    drive(g, "real Tutor owner begins from original script", |g| {
        g.native_field_tutor.is_some()
    });
    expect_payload(g, before);
}
fn yn_ready(g: &FireRedGame, task: &str) -> bool {
    let h = host(g);
    h["task"] == task
        && h["ready"] == true
        && h["yes_no"]["visible"] == true
        && h["yes_no"]["pending"] != true
}
fn question(g: &mut FireRedGame, task: &str) {
    drive(g, task, |g| yn_ready(g, task));
    assert_eq!(host(g)["yes_no"]["cursor"], 0, "native menu starts YES");
}
fn no(g: &mut FireRedGame) {
    tap(g, GbButton::Down);
    tap(g, GbButton::A);
}
fn summary_ready(g: &FireRedGame) -> bool {
    host(g)["scene"] == "Summary"
        && g.menu.as_ref().is_some_and(|m| {
            m.summary_selection_setup.is_none()
                && m.summary_selection_return.is_none()
                && m.summary_selection_task
                    .as_ref()
                    .is_some_and(|t| t.input_ready())
                && !m.summary_palette_fade.as_ref().is_some_and(|f| f.active())
        })
}
fn summary(g: &mut FireRedGame) {
    question(g, REPLACE);
    tap(g, GbButton::A);
    drive(g, "native Summary setup and fade", summary_ready);
    assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row, 0);
}
fn summary_down(g: &mut FireRedGame) {
    let old = g.menu.as_ref().unwrap().summary_cursor_row;
    tap(g, GbButton::Down);
    wait(g, "Summary cursor buffer/upload", summary_ready);
    assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row, old + 1);
}
fn stop_after_summary(g: &mut FireRedGame, cancel_row: bool) {
    if cancel_row {
        for _ in 0..4 {
            summary_down(g);
        }
        tap(g, GbButton::A);
    } else {
        tap(g, GbButton::B);
    }
    question(g, STOP);
    assert!(
        native_contains(g, "Stop trying to teach\nBLAST BURN?"),
        "original stop text: {}",
        state(g)
    );
}
fn learned(g: &mut FireRedGame) {
    drive(g, "native learned printer starts", |g| {
        host(g)["task"] == LEARNED
    });
}
fn learned_after_real_loader(g: &mut FireRedGame, before: &Value) {
    let mut saw_loader = false;
    for _ in 0..4000 {
        let h = host(g);
        if h["task"] == LEARNED {
            assert!(
                saw_loader,
                "course must observe the actual Party initializer"
            );
            assert_eq!(h["owner"]["callback"], "RunParty");
            assert_eq!(h["resources"]["fade"]["active"], false);
            assert_eq!(h["resources"]["initialized"], true);
            return;
        }
        let loading =
            h["owner"]["callback"] != "RunParty" || h["resources"]["fade"]["active"] == true;
        if loading {
            saw_loader = true;
            expect_payload(g, before);
        }
        idle(g);
        if loading {
            // A loader callback which installs RunParty, or a fade tail which
            // becomes inactive, cannot also run tomorrow's TryTutor task.
            expect_payload(g, before);
        }
    }
    panic!(
        "free move was not gated by real initializer/fade: {}",
        state(g)
    );
}
fn close_success(g: &mut FireRedGame) -> Vec<String> {
    drive(g, "learned printer finishes before fanfare", |g| {
        host(g)["task"] == FANFARE
    });
    wait(g, "real Task_Fanfare destruction", |g| {
        !g.sfx.fanfare_task_active()
    });
    tap(g, GbButton::B);
    let said = finish(g);
    assert_field_visible(g);
    said
}
fn full_fixture() -> FireRedGame {
    fixture(vec![
        mon("CHARIZARD", 255, &FULL),
        mon("PIKACHU", 120, &["THUNDER_SHOCK", "GROWL"]),
    ])
}

#[test]
fn cape_field_01_exact_255_eligibility_preserves_failed_outputs() {
    for (species, friendship) in [
        ("CHARMANDER", 255),
        ("CHARIZARD", 150),
        ("CHARIZARD", 200),
        ("CHARIZARD", 254),
    ] {
        let mut g = fixture(vec![mon(species, friendship, &["FLAMETHROWER"])]);
        let before = payload(&g);
        talk(&mut g);
        let said = finish(&mut g);
        assert!(
            said.iter().any(|t| t.contains("I was just mistaken")),
            "{species}/{friendship}: {said:?}"
        );
        assert!(!said.iter().any(|t| t.contains("Will you allow")));
        assert_eq!(g.vars.get("VAR_0x8007"), 0);
        assert_eq!(g.vars.get("VAR_0x8005"), 0x5a5a);
        assert_eq!(g.vars.get("VAR_0x8006"), 0x6b6b);
        expect_payload(&g, &before);
        no_flags(&g);
    }
    for (species, tutor, move_label) in [
        ("VENUSAUR", 15, "FRENZY PLANT"),
        ("CHARIZARD", 16, "BLAST BURN"),
        ("BLASTOISE", 17, "HYDRO CANNON"),
    ] {
        let mut g = fixture(vec![mon(species, 255, &["TACKLE"])]);
        let before = payload(&g);
        offer(&mut g);
        assert_eq!(g.vars.get("VAR_0x8005"), tutor);
        assert_eq!(g.vars.get("VAR_0x8006"), 1);
        assert_eq!(g.vars.get("VAR_0x8009"), tutor);
        assert!(script_text(&g).unwrap().contains(species));
        assert!(script_text(&g).unwrap().contains(move_label));
        tap(&mut g, GbButton::B);
        finish(&mut g);
        expect_payload(&g, &before);
        no_flags(&g);
    }
}

#[test]
fn cape_field_02_first_non_egg_even_fainted_is_automatic_target() {
    let mut egg = mon("CHARMANDER", 255, &["SCRATCH"]);
    egg.is_egg = true;
    let mut target = mon("CHARIZARD", 255, &["FLAMETHROWER"]);
    target.hp = 0;
    let mut g = fixture(vec![egg, target, mon("BLASTOISE", 255, &["SURF"])]);
    let before = payload(&g);
    enter(&mut g, &before);
    learned(&mut g);
    assert_eq!(g.vars.get("VAR_0x8007"), 1);
    assert_eq!(host(&g)["party_slot"], 1);
    assert_ne!(
        host(&g)["task"],
        "Task_HandleChooseMonInput",
        "Cape has no arbitrary chooser"
    );
    false_pending(&g);
    assert_learned_body(&g, "AERO", "BLAST BURN");
    let expected = free_payload(&before, 1, "BLAST_BURN");
    expect_payload(&g, &expected);
    close_success(&mut g);
    expect_payload(&g, &expected);
    assert!(g.has_flag(FAMILY[1]) && g.has_flag(TEMP));
    assert!(!g.has_flag(FAMILY[0]) && !g.has_flag(FAMILY[2]) && !g.has_flag(ALL));
}

#[test]
fn cape_field_03_both_distinct_script_questions_accept_no_and_b() {
    for second in [false, true] {
        for cancel in [false, true] {
            let mut g = full_fixture();
            let before = payload(&g);
            offer(&mut g);
            if second {
                second_question(&mut g);
            }
            if cancel {
                tap(&mut g, GbButton::B);
            } else {
                no(&mut g);
            }
            let said = finish(&mut g);
            assert!(
                said.iter().any(|t| t.contains("You reject it")),
                "question2={second}/B={cancel}: {said:?}"
            );
            assert!(g.native_field_tutor.is_none() && g.menu.is_none());
            expect_payload(&g, &before);
            no_flags(&g);
        }
    }
}

#[test]
fn cape_field_04_free_slot_waits_printer_fanfare_and_fresh_key_before_script_stamp() {
    let mut g = fixture(vec![mon("CHARIZARD", 255, &["FLAMETHROWER"])]);
    let before = payload(&g);
    enter(&mut g, &before);
    learned_after_real_loader(&mut g, &before);
    assert_eq!(host(&g)["printer"]["active"], true);
    assert_learned_body(&g, "AERO", "BLAST BURN");
    let expected = free_payload(&before, 0, "BLAST_BURN");
    expect_payload(&g, &expected);
    false_pending(&g);
    // A fresh press while the printer is active can speed it, never stamp.
    step(&mut g, &[GbButton::A]);
    let mut saw_fanfare = false;
    for _ in 0..2400 {
        false_pending(&g);
        expect_payload(&g, &expected);
        saw_fanfare |= g.sfx.fanfare_task_active();
        if host(&g)["task"] == FANFARE && !g.sfx.fanfare_task_active() {
            break;
        }
        step(&mut g, &[GbButton::A]); // held across EOS and Task_Fanfare
    }
    assert!(saw_fanfare, "real MUS_LEVEL_UP Task_Fanfare must run");
    assert_eq!(host(&g)["task"], FANFARE);
    for _ in 0..12 {
        step(&mut g, &[GbButton::A]);
        false_pending(&g);
    }
    idle(&mut g); // release; still no new key
    false_pending(&g);
    step(&mut g, &[GbButton::A]);
    assert_eq!(g.vars.get("VAR_RESULT"), 1);
    assert!(
        !g.has_flag(FAMILY[1]),
        "script cannot stamp before field callback returns"
    );
    assert!(
        g.native_field_tutor.is_some(),
        "Party close still owns overlay"
    );
    let said = finish(&mut g);
    assert!(
        said.iter()
            .any(|t| t.contains("I didn't think I could teach")),
        "{said:?}"
    );
    assert!(g.has_flag(FAMILY[1]) && g.has_flag(TEMP));
    expect_payload(&g, &expected);
    assert_field_visible(&mut g);
    talk(&mut g);
    let said = finish(&mut g);
    assert!(
        said.iter().any(|t| t.contains("make the best")),
        "TEMP2 original revisit: {said:?}"
    );
    expect_payload(&g, &expected);
}

#[test]
fn cape_field_05_already_known_is_native_failure_with_false_result_no_once_flag() {
    let mut g = fixture(vec![mon("CHARIZARD", 255, &["FLAMETHROWER", "BLAST_BURN"])]);
    let before = payload(&g);
    enter(&mut g, &before);
    drive(&mut g, "original already-knows native printer", |g| {
        native_contains(g, "AERO already knows\nBLAST BURN.")
    });
    false_pending(&g);
    expect_payload(&g, &before);
    let said = finish(&mut g);
    assert!(said.iter().any(|t| t.contains("You reject it")), "{said:?}");
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
    expect_payload(&g, &before);
    no_flags(&g);
}

#[test]
fn cape_field_06_replace_no_or_b_then_stop_yes_keeps_all_four_moves() {
    for cancel in [false, true] {
        let mut g = full_fixture();
        let before = payload(&g);
        enter(&mut g, &before);
        question(&mut g, REPLACE);
        assert!(native_contains(
            &g,
            "Should a move be deleted and\nreplaced with BLAST BURN?"
        ));
        expect_payload(&g, &before);
        if cancel {
            tap(&mut g, GbButton::B);
        } else {
            no(&mut g);
        }
        question(&mut g, STOP);
        assert_eq!(host(&g)["scene"], "Party", "replace NO never opens Summary");
        false_pending(&g);
        tap(&mut g, GbButton::A);
        drive(&mut g, "native did-not-learn message", |g| {
            native_contains(g, "AERO did not learn the\nmove BLAST BURN.")
        });
        expect_payload(&g, &before);
        let said = finish(&mut g);
        assert!(said.iter().any(|t| t.contains("You reject it")), "{said:?}");
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        expect_payload(&g, &before);
        no_flags(&g);
    }
}

#[test]
fn cape_field_07_summary_cancel_stop_no_and_b_loop_to_replace_without_script_resume() {
    let mut g = full_fixture();
    let before = payload(&g);
    enter(&mut g, &before);
    for cancel_stop in [false, true] {
        summary(&mut g);
        stop_after_summary(&mut g, false);
        false_pending(&g);
        expect_payload(&g, &before);
        if cancel_stop {
            tap(&mut g, GbButton::B);
        } else {
            no(&mut g);
        }
        question(&mut g, REPLACE);
        false_pending(&g);
        expect_payload(&g, &before);
        assert!(g.script_run.is_some(), "original waitstate remains pending");
    }
    no(&mut g);
    question(&mut g, STOP);
    tap(&mut g, GbButton::A);
    finish(&mut g);
    expect_payload(&g, &before);
    no_flags(&g);
}

#[test]
fn cape_field_08_explicit_slot_two_waits_forgot_eos_and_preserves_pp_bonus_siblings() {
    let mut g = full_fixture();
    let before = payload(&g);
    enter(&mut g, &before);
    summary(&mut g);
    summary_down(&mut g);
    summary_down(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row, 2);
    tap(&mut g, GbButton::A);
    // Summary answer/fade, Party reload and forgot text must all retain old
    // moves. A legal Summary key itself is not the SetMonMoveSlot boundary.
    for _ in 0..4000 {
        expect_payload(&g, &before);
        if host(&g)["task"] == FORGOT {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(host(&g)["task"], FORGOT);
    assert_eq!(host(&g)["replace_slot"], 2);
    assert!(native_contains(&g, "AERO forgot how to\nuse SMOKESCREEN."));
    assert_eq!(host(&g)["printer"]["active"], true);
    let expected = taught_payload(&before, 0, 2, "BLAST_BURN", 5);
    for _ in 0..4000 {
        if host(&g)["task"] == LEARNED {
            break;
        }
        expect_payload(&g, &before);
        false_pending(&g);
        text_step(&mut g);
    }
    assert_eq!(host(&g)["task"], LEARNED);
    assert_learned_body(&g, "AERO", "BLAST BURN");
    false_pending(&g);
    expect_payload(&g, &expected);
    close_success(&mut g);
    expect_payload(&g, &expected);
    assert!(g.has_flag(FAMILY[1]) && g.has_flag(TEMP));
}

#[test]
fn cape_field_09_summary_b_or_cancel_row_then_stop_yes_is_retryable_failure() {
    for cancel_row in [false, true] {
        let mut g = full_fixture();
        let before = payload(&g);
        enter(&mut g, &before);
        summary(&mut g);
        stop_after_summary(&mut g, cancel_row);
        false_pending(&g);
        expect_payload(&g, &before);
        tap(&mut g, GbButton::A);
        let said = finish(&mut g);
        assert!(said.iter().any(|t| t.contains("You reject it")), "{said:?}");
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        expect_payload(&g, &before);
        no_flags(&g);
        offer(&mut g);
        assert!(script_text(&g).unwrap().contains("BLAST BURN"));
        expect_payload(&g, &before);
        tap(&mut g, GbButton::B);
        finish(&mut g);
        no_flags(&g);
    }
}

#[test]
fn cape_field_10_summary_blocks_seven_hms_but_permits_original_dive_exception() {
    for hm in [
        "CUT",
        "FLY",
        "SURF",
        "STRENGTH",
        "FLASH",
        "ROCK_SMASH",
        "WATERFALL",
    ] {
        let mut g = fixture(vec![mon(
            "CHARIZARD",
            255,
            &[hm, "SLASH", "SMOKESCREEN", "SCARY_FACE"],
        )]);
        let before = payload(&g);
        enter(&mut g, &before);
        summary(&mut g);
        tap(&mut g, GbButton::A);
        wait(&mut g, "original HM refusal publishes", |g| {
            g.menu.as_ref().is_some_and(|m| m.summary_hm_warning == 2)
        });
        assert_eq!(host(&g)["scene"], "Summary", "{hm}");
        assert!(g.menu.as_ref().unwrap().summary_selection_return.is_none());
        false_pending(&g);
        expect_payload(&g, &before);
        wait(&mut g, "HM refusal remains selectable", summary_ready);
        stop_after_summary(&mut g, false);
        tap(&mut g, GbButton::A);
        finish(&mut g);
        expect_payload(&g, &before);
        no_flags(&g);
    }
    let mut g = fixture(vec![mon(
        "CHARIZARD",
        255,
        &["DIVE", "SLASH", "SMOKESCREEN", "SCARY_FACE"],
    )]);
    let before = payload(&g);
    enter(&mut g, &before);
    summary(&mut g);
    tap(&mut g, GbButton::A);
    drive(&mut g, "DIVE reaches actual forgot printer", |g| {
        host(g)["task"] == FORGOT
    });
    expect_payload(&g, &before);
    assert_eq!(host(&g)["replace_slot"], 0);
    assert!(native_contains(&g, "AERO forgot how to\nuse DIVE."));
    learned(&mut g);
    let expected = taught_payload(&before, 0, 0, "BLAST_BURN", 5);
    expect_payload(&g, &expected);
    close_success(&mut g);
    expect_payload(&g, &expected);
}

#[test]
fn cape_field_11_seeded_third_family_save_reload_and_permanent_family_guard() {
    let mut g = fixture(vec![mon("BLASTOISE", 255, &["SURF"])]);
    // Explicit controlled completion fixture; not a claim to earn all three.
    g.set_flag(FAMILY[0]);
    g.set_flag(FAMILY[1]);
    let before = payload(&g);
    offer(&mut g);
    second_question(&mut g);
    tap(&mut g, GbButton::A);
    drive(&mut g, "third-family Tutor owner", |g| {
        g.native_field_tutor.is_some()
    });
    expect_payload(&g, &before);
    learned(&mut g);
    assert_eq!(g.vars.get("VAR_0x8005"), 17);
    assert_eq!(g.vars.get("VAR_0x8009"), 17);
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
    assert!(!g.has_flag(FAMILY[2]) && !g.has_flag(ALL));
    assert_learned_body(&g, "AERO", "HYDRO CANNON");
    let expected = free_payload(&before, 0, "HYDRO_CANNON");
    let said = close_success(&mut g);
    assert!(
        said.iter()
            .any(|t| t.contains("passed on everything I know")),
        "{said:?}"
    );
    for flag in FAMILY.into_iter().chain([ALL]) {
        assert!(g.has_flag(flag), "{flag}");
    }
    assert!(
        !g.has_flag(TEMP),
        "all-three branch differs from ordinary taught branch"
    );
    expect_payload(&g, &expected);
    let json = g.to_save().to_json();
    let saved = SaveState::from_json(&json).unwrap();
    let mut restored = FireRedGame::new(&saved.map).unwrap();
    restored.load_save(&saved);
    expect_payload(&restored, &expected);
    for flag in FAMILY.into_iter().chain([ALL]) {
        assert!(restored.has_flag(flag));
    }
    talk(&mut restored);
    let said = finish(&mut restored);
    assert!(
        said.iter().any(|t| t.contains("feel rejuvenated")),
        "actual restored script: {said:?}"
    );
    expect_payload(&restored, &expected);

    // A different eligible mon that never knew the move is rejected by the
    // permanent family flag. This fresh fixture intentionally has no TEMP2
    // or ALL guard; it isolates the real eligibility special's family branch.
    let mut other = fixture(vec![mon("BLASTOISE", 255, &["WATER_GUN"])]);
    other.set_flag(FAMILY[2]);
    let before_other = payload(&other);
    talk(&mut other);
    let said = finish(&mut other);
    assert!(
        said.iter().any(|t| t.contains("I was just mistaken")),
        "{said:?}"
    );
    assert_eq!(
        other.vars.get("VAR_0x8005"),
        17,
        "family ID writes before once guard"
    );
    assert_eq!(
        other.vars.get("VAR_0x8006"),
        0x6b6b,
        "once failure retains count"
    );
    assert_eq!(other.vars.get("VAR_0x8007"), 0);
    assert!(other.native_field_tutor.is_none());
    expect_payload(&other, &before_other);
    assert!(!other.has_flag(TEMP) && !other.has_flag(ALL));
}

#[test]
fn cape_bridge_12_bad_egg_species_and_count_channels_are_distinct() {
    // Bridge-only special API contract, deliberately not labelled physical UI.
    // CalculatePlayerPartyCount reads SPECIES (BadEgg=>EGG), whereas lead and
    // eligibility read SPECIES_OR_EGG. A genuine NONE terminates party count.
    for (stored, bad, raw_egg, expected_lead, accepted) in [
        ("CHARMANDER", true, false, 1, true),
        ("NONE", true, false, 1, true),
        ("NONE", false, false, 0, false),
        ("EGG", false, false, 1, true),
    ] {
        let mut head = mon("CHARMANDER", 255, &["SCRATCH"]);
        head.species = stored.into();
        head.is_bad_egg = bad;
        head.is_egg = raw_egg;
        let mut g = fixture(vec![head, mon("CHARIZARD", 255, &["FLAMETHROWER"])]);
        let before = payload(&g);
        assert_eq!(
            g.native_lead_mon_index(),
            expected_lead,
            "stored={stored} bad={bad}"
        );
        assert_eq!(
            g.value_special("CapeBrinkGetMoveToTeachLeadPokemon"),
            Some(u16::from(accepted))
        );
        assert_eq!(usize::from(g.vars.get("VAR_0x8007")), expected_lead);
        if accepted {
            assert_eq!(g.vars.get("VAR_0x8005"), 16);
            assert_eq!(g.vars.get("VAR_0x8006"), 1);
            assert_eq!(g.script_strings[1], "BLAST BURN");
        } else {
            assert_eq!(g.vars.get("VAR_0x8005"), 0x5a5a);
            assert_eq!(g.vars.get("VAR_0x8006"), 0x6b6b);
        }
        expect_payload(&g, &before);
        no_flags(&g);
    }
    let mut bad = mon("CHARIZARD", 255, &["FLAMETHROWER"]);
    bad.is_bad_egg = true;
    bad.is_egg = false;
    let mut g = fixture(vec![bad]);
    let before = payload(&g);
    assert_eq!(g.native_lead_mon_index(), 0, "no nonEgg fallback is zero");
    assert_eq!(
        g.value_special("CapeBrinkGetMoveToTeachLeadPokemon"),
        Some(0)
    );
    assert_eq!(g.vars.get("VAR_0x8007"), 0);
    assert_eq!(g.vars.get("VAR_0x8005"), 0x5a5a);
    assert_eq!(g.vars.get("VAR_0x8006"), 0x6b6b);
    expect_payload(&g, &before);
    no_flags(&g);
}

/// Existing ordinary-tutor regression calls this physical driver after its
/// original script fixture. It retains real picker, body, RESULT and return.
pub(super) fn ordinary_mega_punch_course(g: &mut FireRedGame) {
    ordinary_tutor_course(g,"MEGA_PUNCH","MEGA PUNCH",0,20);
}

pub(super) fn ordinary_tutor_course(g: &mut FireRedGame, move_key: &str, move_name: &str, tutor_id: u16, move_pp: u8) {
    drive(g, "ordinary first script question", |g| {
        script_question_ready(g)
    });
    tap(g, GbButton::A);
    drive(g, "ordinary once-only script question", |g| {
        script_question_ready(g)
    });
    assert!(script_text(g).unwrap().contains("once. Is that okay?"));
    tap(g, GbButton::A);
    drive(g, "ordinary native picker ready", |g| {
        host(g)["task"] == "Task_HandleChooseMonInput" && host(g)["ready"] == true
    });
    assert_eq!(g.vars.get("VAR_0x8005"), tutor_id, "original tutor identity");
    assert_eq!(
        g.vars.get("VAR_RESULT"),
        0,
        "native action boxes reset RESULT"
    );
    assert!(!g.party[0].moves.iter().any(|(n, _)| n == move_key));
    tap(g, GbButton::A);
    learned(g);
    assert!(g.party[0]
        .moves
        .iter()
        .any(|(n, pp)| n == move_key && *pp == move_pp));
    let nickname = if g.party[0].nickname.is_empty() {
        g.party[0].species.clone()
    } else {
        g.party[0].nickname.clone()
    };
    assert_learned_body(g, &nickname, move_name);
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
    drive(g, "ordinary learned EOS", |g| host(g)["task"] == FANFARE);
    wait(g, "ordinary real fanfare task ends", |g| {
        !g.sfx.fanfare_task_active()
    });
    tap(g, GbButton::A);
    assert_eq!(
        g.vars.get("VAR_RESULT"),
        1,
        "the native lesson answers TRUE"
    );
    wait(g, "ordinary Party closes through field callback", |g| {
        g.native_field_tutor.is_none()
    });
    assert!(g.menu.is_none(), "the native Party page closed");
    finish(g);
    assert!(g.party[0].moves.iter().any(|(n, _)| n == move_key));
}
