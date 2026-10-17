// Revision002: phase-typed native requests; original registration and close assertions retained.
use super::*;

fn capture_at_dex_command(species: &str, national: bool) -> Battle {
    let dex = Pokedex::shared();
    let mut battle = Battle::new(
        dex,
        vec![Mon::new(dex, "SQUIRTLE", 40, &["SPLASH"])],
        species,
        40,
        0,
    );
    battle.national_dex_enabled = national;
    battle.enemy.apply_personality(0x12345678, dex);
    battle.caught_new_dex = true;
    battle.start_ball_anim(
        "MASTER_BALL".into(),
        firered_data::CatchOutcome::Caught,
        false,
        false,
    );
    battle.finish_ball_throw(dex);
    battle.script_pos = battle
        .script
        .iter()
        .position(|s| matches!(s, Step::DexInfo { .. }))
        .unwrap();
    battle.apply_step_text();
    battle
}

/// The capture script and original Mon identity reach the gate through the
/// same Step used by live captures. This is controlled integration, not a
/// claim of a naturally encountered DEOXYS or CHIMECHO.
#[test]
fn locked_non_kanto_capture_registers_once_and_resumes_without_a_dex_page() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for species in ["CHIMECHO", "DEOXYS", "UNOWN"] {
        let mut battle = capture_at_dex_command(species, false);
        assert!(battle.dex_registration_gate_state().is_some());
        assert!(!battle.national_dex_enabled);
        let mut requests = Vec::new();
        for _ in 0..128 {
            battle.dex_registration_vblank();
            battle.update(dex, &chart, &InputState::new());
            if let Some(request) = battle.take_dex_registration_request() {
                requests.push(request);
            }
            if battle.dex_info.is_none() {
                break;
            }
            assert_eq!(
                battle.dex_info.as_ref().unwrap().screen.t,
                0,
                "no registration page clock"
            );
        }
        assert_eq!(requests.len(), 1);
        assert!(matches!(&requests[0], DexFlagRequest::RegisterScreen { species: actual } if actual == species),
            "displaydexinfo registers Seen+Owned, not CaughtOnly");
        assert!(battle.take_dex_registration_request().is_none());
        assert!(battle.dex_info.is_none());
        assert!(battle.caught_backdrop);
        assert!(matches!(
            battle.phase,
            BattlePhase::NicknameAsk { cursor: 0 }
        ));
        assert_eq!(battle.caught.as_ref().unwrap().species, species);
        assert_eq!(battle.caught.as_ref().unwrap().personality, 0x12345678);
    }
}

#[test]
fn kanto_and_unlocked_national_captures_keep_the_existing_page_and_close_owner() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    for (species, national) in [("PIDGEY", false), ("CHIMECHO", true), ("DEOXYS", true)] {
        let mut battle = capture_at_dex_command(species, national);
        assert!(battle.dex_registration_gate_state().is_none());
        let mut registrations = 0;
        for _ in 0..600 {
            let before_inactive = !battle.dex_info.as_ref().unwrap().fade.active();
            battle.update(dex, &chart, &InputState::new());
            if let Some(request) = battle.take_dex_registration_request() {
                assert!(before_inactive, "Cmd state1 reads old white fade inactive");
                assert!(matches!(request, DexFlagRequest::RegisterScreen { species: ref actual } if actual == species));
                registrations += 1;
            }
            if battle.dex_info.as_ref().unwrap().screen.ready() { break; }
        }
        assert_eq!(registrations, 1, "both native displaydex branches register once");
        assert!(
            battle.dex_info.as_ref().unwrap().screen.ready(),
            "the original page still waits for A/B"
        );
        assert!(
            battle.take_dex_registration_request().is_none(),
            "the registration event is emitted and consumed exactly once"
        );
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        battle.update(dex, &chart, &input);
        for _ in 0..100 {
            if battle.dex_info.is_none() {
                break;
            }
            battle.update(dex, &chart, &InputState::new());
        }
        assert!(battle.dex_info.is_none());
        assert!(matches!(
            battle.phase,
            BattlePhase::NicknameAsk { cursor: 0 }
        ));
    }
}

#[test]
fn locked_registration_battle_vblank_is_independent_of_callback_grants() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut battle = capture_at_dex_command("CHIMECHO", false);
    battle.dex_registration_vblank();
    battle.update(dex, &chart, &InputState::new());
    let cpu = battle.dex_registration_gate_state().unwrap();
    assert_eq!(cpu["cpu_bg"], 2);
    assert_eq!(cpu["visible_bg"], 0);
    // An opening HELP frame grants VBlank but not the battle callback.
    battle.dex_registration_vblank();
    let opening = battle.dex_registration_gate_state().unwrap();
    assert_eq!(opening["state"], cpu["state"]);
    assert_eq!(opening["visible_bg"], cpu["cpu_bg"]);
    assert_eq!(opening["pending"], 0);
    // The closing HELP callback is granted without an earlier battle VBlank.
    battle.update(dex, &chart, &InputState::new());
    let closing = battle.dex_registration_gate_state().unwrap();
    assert_eq!(closing["cpu_obj"], 2);
    assert_eq!(closing["visible_obj"], 0);
    battle.dex_registration_vblank();
    assert_eq!(
        battle.dex_registration_gate_state().unwrap()["visible_obj"],
        2
    );
}
