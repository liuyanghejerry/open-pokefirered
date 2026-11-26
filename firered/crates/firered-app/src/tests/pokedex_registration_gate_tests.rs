use super::*;

/// Complete original Cmd_displaydexinfo/normal-palette/BattleMainCB2/dummy
/// replay. This fixture observes graphics resource leaves, not their pixels.
#[test]
fn registration_gate_replays_original_command_palette_and_dummy_rows() {
    let csv = include_str!("../../../../../assets/recreation-pokedex-native/oracle/registration-host-002/run-a.csv");
    let mut lines = csv.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let mut gate = None;
    let mut scenario = u32::MAX;
    let mut rows = 0;
    let mut requests = 0;
    for line in lines {
        let values: Vec<u64> = line.split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(values.len(), header.len());
        if values[0] != u64::from(scenario) {
            if gate.is_some() {
                assert_eq!(requests, 1);
            }
            scenario = values[0] as u32;
            gate = Some(RegistrationGate::new(scenario & 1 != 0));
            requests = 0;
            assert_eq!(values[1], 0);
        } else {
            gate.as_mut()
                .unwrap()
                .advance(values[2] != 0, values[3] != 0, true);
        }
        let gate = gate.as_mut().unwrap();
        let actual = gate.debug_state();
        for (key, expected) in header.iter().zip(&values).skip(4).take(19) {
            let actual = &actual[*key];
            let value = actual
                .as_u64()
                .or_else(|| actual.as_bool().map(u64::from))
                .unwrap_or_else(|| panic!("missing scalar {key}: {actual}"));
            assert_eq!(
                value, *expected,
                "scenario {scenario}, tick {}, {key}",
                values[1]
            );
        }
        // C writes both raw facts in Register. The host gate emits the Game
        // request on that exact callback; it does not own persistent flags.
        assert_eq!(values[23], u64::from(gate.registrations != 0));
        assert_eq!(values[24], values[23]);
        requests += u32::from(gate.take_registration());
        assert!(
            !gate.take_registration(),
            "one-shot event must not duplicate"
        );
        rows += 1;
    }
    assert_eq!(requests, 1);
    assert_eq!(scenario, 7);
    assert_eq!(rows, 404);
}

#[test]
fn registration_waits_for_battle_owner_and_dma_but_never_for_page_input() {
    let mut gate = RegistrationGate::new(false);
    while gate.state == 1 {
        gate.advance(true, false, true);
    }
    assert_eq!(gate.state, 2);
    assert_eq!(gate.registrations, 1);
    assert_eq!(
        gate.dummy_callbacks, 1,
        "RunTasks destroys the dummy in the registration callback"
    );
    assert!(!gate.task_active);
    for _ in 0..8 {
        gate.advance(true, false, false);
    }
    assert_eq!(
        gate.state, 2,
        "Cmd state2 also waits for BattleMainCB2 ownership"
    );
    gate.advance(true, false, true);
    assert_eq!(gate.state, 3);
    gate.advance(true, false, true);
    assert_eq!(gate.state, 4);
    for _ in 0..8 {
        gate.advance(true, true, true);
    }
    assert!(!gate.rebuilt());
    assert!(gate.cleared_frame());
    gate.advance(true, false, true);
    assert!(gate.rebuilt());
    assert!(
        !gate.mon_visible(),
        "new OAM is visible only after the following VBlank"
    );
    gate.advance(true, false, true);
    assert!(gate.mon_visible());
    for _ in 0..64 {
        gate.vblank();
        if gate.tick(false) {
            break;
        }
    }
    assert!(gate.done);
    assert_eq!((gate.bg_coeff(), gate.obj_coeff()), (0, 0));
    assert_eq!((gate.registrations, gate.dummy_callbacks), (1, 1));
}

#[test]
fn registration_callback_does_not_fabricate_a_vblank_transfer() {
    let mut gate = RegistrationGate::new(false);
    assert_ne!(gate.pending, 0);
    let before = gate.debug_state();
    for _ in 0..4 {
        gate.tick(false);
        assert_eq!(
            gate.debug_state(),
            before,
            "a granted callback without VBlank cannot clear the transfer gate"
        );
    }
    gate.vblank();
    assert_eq!(gate.pending, 0);
    gate.tick(false);
    assert_eq!(gate.cpu_bg, 2);
    assert_eq!(
        gate.visible_bg, 0,
        "CB2 changed CPU BG only; display publishes at the next real VBlank"
    );
}

#[test]
fn registration_help_open_and_restore_keep_the_outer_vblank_boundary() {
    // main.c does VBlank before RunHelpSystemCallback. Opening HELP saves and
    // nulls the callbacks; closing state8 restores them after that frame's
    // VBlank already passed. Controlled grants below reproduce that order.
    let mut gate = RegistrationGate::new(false);
    gate.vblank();
    gate.tick(false);
    assert_eq!((gate.cpu_bg, gate.cpu_obj), (2, 0));
    assert_eq!((gate.visible_bg, gate.visible_obj), (0, 0));
    let state = gate.state;
    gate.vblank(); // The opening frame still has the real battle VBlank.
    assert_eq!((gate.visible_bg, gate.visible_obj), (2, 0));
    assert_eq!(
        gate.state, state,
        "HELP suppresses CB1/CB2, not that preceding VBlank"
    );

    // HELP owns the intervening frames; there are no screen grants. State8
    // resumes the callback but does not retrospectively run its VBlank.
    gate.tick(false);
    assert_eq!((gate.cpu_bg, gate.cpu_obj), (2, 2));
    assert_eq!((gate.visible_bg, gate.visible_obj), (2, 0));
    assert_eq!(gate.state, state);
    gate.vblank();
    assert_eq!((gate.visible_bg, gate.visible_obj), (2, 2));
}
