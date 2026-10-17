// Revision003: actual native capture printer gates, with original flag ordering.
// Standalone Battle services: no live SE, existing real PaletteFade, explicit
// update(main+printer) then VBlank per controlled callback. No clock/state jumps.
use super::*;

fn caught_script(species: &str, national: bool, new_dex: bool) -> Battle {
    let dex = Pokedex::shared();
    let mut battle = Battle::new(
        dex,
        vec![Mon::new(dex, "SQUIRTLE", 40, &["SPLASH"])],
        species,
        40,
        0,
    );
    battle.national_dex_enabled = national;
    battle.enemy.apply_personality(0x76543210, dex);
    battle.caught_new_dex = new_dex;
    battle.start_ball_anim(
        "MASTER_BALL".into(),
        firered_data::CatchOutcome::Caught,
        false,
        false,
    );
    battle.finish_ball_throw(dex);
    battle
}

fn native_capture_callback(battle: &mut Battle, input: &InputState) {
    battle.update(Pokedex::shared(), &TypeChart::load(), input);
    battle.dex_registration_vblank();
}

fn native_capture_waits(battle: &Battle, id: u16) -> bool {
    battle.native_text_debug().is_some_and(|printer| {
        printer["string_id"] == id
            && printer["waiting_new_ab"] == true
            && printer["active"] == true
            && printer["controller_pending"] == true
    })
}

fn await_native_capture_gate(battle: &mut Battle, id: u16, step: usize) {
    for _ in 0..600 {
        if native_capture_waits(battle, id) {
            break;
        }
        native_capture_callback(battle, &InputState::new());
        assert!(
            battle.take_dex_registration_request().is_none(),
            "before explicit gate{id} ACK, no flag write; step={} printer={:?}",
            battle.script_pos,
            battle.native_text_debug()
        );
        assert_eq!(
            battle.script_pos, step,
            "printer{id} must hold its own step"
        );
    }
    assert!(
        native_capture_waits(battle, id),
        "native gate{id} missing: {:?}",
        battle.native_text_debug()
    );
    // Challenge the real waiting state without input; this is no guessed
    // duration or replacement for the actual printer/controller predicate.
    for _ in 0..2 {
        native_capture_callback(battle, &InputState::new());
        assert!(native_capture_waits(battle, id));
        assert_eq!(battle.script_pos, step);
        assert!(battle.take_dex_registration_request().is_none());
        assert!(battle.dex_info.is_none());
    }
}

fn acknowledge_native_capture_gate(battle: &mut Battle, id: u16, step: usize) {
    assert!(native_capture_waits(battle, id));
    let mut fresh = InputState::new();
    fresh.press(GbButton::B);
    native_capture_callback(battle, &fresh);
    assert_eq!(
        battle.script_pos, step,
        "CB1 ran before this callback's CB2 ACK"
    );
    assert!(battle.take_dex_registration_request().is_none());
    // The next controlled callback releases B. Actual EOS/controller flags,
    // rather than the old typed_frames heuristic, authorize later script work.
    native_capture_callback(battle, &InputState::new());
    assert!(battle.take_dex_registration_request().is_none());
}

/// Source data/battle_scripts_2.s:78 / Cmd_trysetcaughtmondexflags:
/// Gotcha267 has an original paragraph wait. The flag command may run only
/// after fresh ACK, printer EOS and controller completion, before271 registers.
#[test]
fn caught_dex_flag_command_runs_after_gotcha_before_data_added_for_both_domains() {
    for (species, national) in [("PIDGEY", false), ("CHIMECHO", false), ("DEOXYS", true)] {
        let mut battle = caught_script(species, national, true);
        assert_eq!(battle.script_pos, 0);
        assert!(battle.message[0].contains("Gotcha!"));
        assert!(
            matches!(&battle.script[0], Step::NativeText {string_id:267, suffix,..} if suffix.last()==Some(&0xfb))
        );
        assert!(
            battle.take_dex_registration_request().is_none(),
            "finish_ball_throw must not write early"
        );
        assert!(
            matches!(&battle.script[1], Step::TrySetCaughtDexFlags {species:s,personality:0x76543210} if s==species)
        );
        assert!(
            matches!(&battle.script[2], Step::NativeText {string_id:271,text,suffix} if text.contains("added to the POKéDEX") && suffix==&[0xfb])
        );
        assert!(matches!(&battle.script[3], Step::DexInfo {species:s} if s==species));
        await_native_capture_gate(&mut battle, 267, 0);
        acknowledge_native_capture_gate(&mut battle, 267, 0);
        let mut wrote = false;
        for _ in 0..600 {
            let previous_step = battle.script_pos;
            let printer_done = battle
                .native_text
                .as_ref()
                .is_some_and(|text| text.complete());
            native_capture_callback(&mut battle, &InputState::new());
            if let Some(request) = battle.take_dex_registration_request() {
                assert_eq!(previous_step, 0, "write belongs to callback after Gotcha");
                assert!(
                    printer_done,
                    "actual Gotcha printer/controller must be complete"
                );
                assert!(
                    matches!(request,DexFlagRequest::CaughtOnly {species:ref actual,personality:0x76543210} if actual==species),
                    "trysetcaught writes Owned/personality, not Seen registration"
                );
                assert_eq!(
                    battle.script_pos, 2,
                    "internal command does not occupy an extra beat"
                );
                assert!(battle.message.join("\n").contains("added to the POKéDEX"));
                assert!(
                    battle.dex_info.is_none(),
                    "registration page/gate not created yet"
                );
                let printer = battle
                    .native_text_debug()
                    .expect("DATA ADDED native printer");
                assert_eq!(printer["string_id"], 271);
                assert_eq!(printer["controller_pending"], true);
                assert!(battle.take_dex_registration_request().is_none());
                wrote = true;
                break;
            }
            assert_eq!(
                battle.script_pos, 0,
                "first write cannot lag until DATA ADDED or registration"
            );
        }
        assert!(
            wrote,
            "{species} capture did not reach flag command; printer={:?}",
            battle.native_text_debug()
        );
        await_native_capture_gate(&mut battle, 271, 2);
        acknowledge_native_capture_gate(&mut battle, 271, 2);
        for _ in 0..600 {
            native_capture_callback(&mut battle, &InputState::new());
            assert!(
                battle.take_dex_registration_request().is_none(),
                "DATA ADDED itself must not duplicate event"
            );
            if battle.dex_info.is_some() {
                break;
            }
        }
        let info = battle
            .dex_info
            .as_ref()
            .expect("native DATA ADDED ACK/EOS reaches displaydexinfo");
        assert_eq!(
            info.uses_registration_gate(),
            !national && species == "CHIMECHO"
        );
        assert_eq!(battle.caught.as_ref().unwrap().personality, 0x76543210);
    }
}

#[test]
fn already_registered_capture_skips_the_flag_command_and_data_added_page() {
    let mut battle = caught_script("UNOWN", false, false);
    assert!(battle.script.iter().all(|step| !matches!(
        step,
        Step::TrySetCaughtDexFlags { .. }
            | Step::DexInfo { .. }
            | Step::NativeText { string_id: 271, .. }
    )));
    assert!(matches!(battle.script[1], Step::NicknameAsk));
    await_native_capture_gate(&mut battle, 267, 0);
    acknowledge_native_capture_gate(&mut battle, 267, 0);
    for _ in 0..600 {
        native_capture_callback(&mut battle, &InputState::new());
        assert!(battle.take_dex_registration_request().is_none());
        if matches!(battle.phase, BattlePhase::NicknameAsk { .. }) {
            let printer = battle
                .native_text_debug()
                .expect("native nickname269 printer");
            assert_eq!(printer["string_id"], 269);
            assert_eq!(
                printer["input_ready"], false,
                "registration callback cannot consume nickname answer"
            );
            return;
        }
    }
    panic!(
        "known caught species never reached nickname ask; printer={:?}",
        battle.native_text_debug()
    );
}
