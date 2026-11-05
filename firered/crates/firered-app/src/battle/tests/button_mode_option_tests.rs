use super::*;

fn ready(saved: u8, row: usize) -> StartMenu {
    crate::game::init_keys();
    crate::game::set_input_button_mode(saved);
    let _ = crate::game::read_keys(&InputState::new());
    let mut menu = StartMenu::new(1, true);
    menu.state = MenuState::Option;
    menu.fade.active = false;
    menu.opt_cursor = row;
    menu.set_button_mode(saved);
    menu
}

fn tick(menu: &mut StartMenu, buttons: &[GbButton]) {
    let mut raw = InputState::new();
    for &button in buttons { raw.press(button); }
    let mapped = crate::game::read_keys(&raw);
    menu.update_option(&mapped);
}

#[test]
fn option_button_mode_selection_keeps_source_order_and_input_priority() {
    let mut menu = ready(0, 4);
    assert_eq!(OPTION_BUTTON_MODE_LABELS[menu.button_mode as usize], "HELP");
    tick(&mut menu, &[GbButton::Right, GbButton::Down, GbButton::A]);
    assert_eq!(menu.button_mode, 1);
    assert_eq!(OPTION_BUTTON_MODE_LABELS[menu.button_mode as usize], "LR");
    assert_eq!(menu.opt_cursor, 4, "RIGHT wins over DOWN");
    assert_eq!(menu.option_close, None, "RIGHT wins over new A");
    assert_eq!(menu.take_completed_button_mode(), None);
    tick(&mut menu, &[]);
    tick(&mut menu, &[GbButton::Right, GbButton::Left, GbButton::B]);
    assert_eq!(menu.button_mode, 2, "RIGHT wins over LEFT and B");
    assert_eq!(OPTION_BUTTON_MODE_LABELS[menu.button_mode as usize], "L=A");
    assert_eq!(menu.option_close, None);
    tick(&mut menu, &[]);
    tick(&mut menu, &[GbButton::Right]);
    assert_eq!(menu.button_mode, 0, "RIGHT from L=A wraps to HELP");
    tick(&mut menu, &[]);
    tick(&mut menu, &[GbButton::Left]);
    assert_eq!(menu.button_mode, 2, "LEFT from HELP wraps to L=A");
    tick(&mut menu, &[]);
    tick(&mut menu, &[GbButton::Up, GbButton::Down]);
    assert_eq!(menu.opt_cursor, 3, "UP wins over DOWN");
    assert_eq!(menu.take_completed_button_mode(), None,
        "selection only changes the local option copy");
}

#[test]
fn option_a_and_b_save_only_after_the_source_fade_gate_on_every_row() {
    for button in [GbButton::A, GbButton::B] {
        for row in 0..7 {
            let mut menu = ready(2, row);
            tick(&mut menu, &[button]);
            assert_eq!(menu.option_close, Some(OptionCloseStage::BeginFade));
            assert!(!menu.fade.active, "input only schedules task state 3");
            assert_eq!(menu.take_completed_button_mode(), None);
            tick(&mut menu, &[]);
            assert_eq!(menu.option_close, Some(OptionCloseStage::WaitFade));
            assert!(menu.fade.active, "task state 3 starts the fade");
            for _ in 0..3 {
                tick(&mut menu, &[GbButton::Left, GbButton::A]);
                assert_eq!(menu.option_close, Some(OptionCloseStage::WaitFade));
                assert_eq!(menu.button_mode, 2, "closing owns all input");
                assert_eq!(menu.take_completed_button_mode(), None);
            }
            // Drive the same external active gate as Task_OptionMenu:
            // observing it false only advances state 4 to state 5.
            menu.fade = crate::game::PaletteFade::begin(16, 16);
            menu.fade.active = false;
            tick(&mut menu, &[]);
            assert_eq!(menu.option_close, Some(OptionCloseStage::Commit));
            assert_eq!(menu.state, MenuState::Option);
            assert_eq!(menu.take_completed_button_mode(), None);
            tick(&mut menu, &[]);
            assert_eq!(menu.state, MenuState::Root);
            assert_eq!(menu.take_completed_button_mode(), Some(2));
            assert_eq!(menu.take_completed_button_mode(), None, "single handoff");
        }
    }
}

#[test]
fn opening_option_sanitizes_only_the_local_mode() {
    for saved in [0, 1, 2, 3, 255] {
        let mut menu = ready(saved, 4);
        assert_eq!(menu.button_mode, if saved < 3 { saved } else { 0 });
        assert_eq!(menu.take_completed_button_mode(), None,
            "opening does not commit the sanitized byte");
    }
}

#[test]
fn option_close_and_numeric_labels_match_the_unchanged_c_oracle() {
    let labels = include_str!("../../../../../../assets/recreation-input-platform/oracle/fixtures/button-labels.csv");
    for row in labels.lines().skip(1) {
        let (mode, label) = row.split_once(',').unwrap();
        assert_eq!(OPTION_BUTTON_MODE_LABELS[mode.parse::<usize>().unwrap()], label);
    }
    let trace = include_str!("../../../../../../assets/recreation-input-platform/oracle/fixtures/options.csv");
    let mut lines = trace.lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').collect();
    let mut menu = ready(0, 0);
    let mut saved = 0;
    let (mut scenarios, mut task_ticks) = (0, 0);
    let engine_mask = |gba: u16| {
        [(0x001, GbButton::A), (0x002, GbButton::B),
         (0x004, GbButton::Select), (0x008, GbButton::Start),
         (0x010, GbButton::Right), (0x020, GbButton::Left),
         (0x040, GbButton::Up), (0x080, GbButton::Down),
         (0x100, GbButton::R), (0x200, GbButton::L)]
            .into_iter().filter(|(bit, _)| gba & bit != 0)
            .fold(0, |mask, (_, button)| mask | button.bit_mask())
    };
    for line in lines {
        let row: Vec<_> = line.split(',').collect();
        let column = |name| row[headers.iter().position(|&h| h == name).unwrap()];
        let n = |name| column(name).parse::<i32>().unwrap();
        if column("action") == "init" {
            saved = n("saved_mode") as u8;
            menu = ready(saved, 0);
            assert_eq!(i32::from(menu.button_mode), n("local_mode"), "{line}");
            assert_eq!(menu.take_completed_button_mode(), None);
            scenarios += 1;
        }
        // The shared page loader owns entry states 0/1. This comparison
        // covers the input/close states and keeps its active gate external.
        if n("task_state_before") < 2 { continue; }
        if column("action") == "local_right" {
            menu.opt_cursor = n("cursor") as usize; // Oracle's controlled cursor.
        }
        let native_state = match menu.option_close {
            None => 2,
            Some(OptionCloseStage::BeginFade) => 3,
            Some(OptionCloseStage::WaitFade) => 4,
            Some(OptionCloseStage::Commit) => 5,
        };
        assert_eq!(native_state, n("task_state_before"), "{line}");
        if native_state == 4 && n("palette_active_before") == 0 {
            // The adapter supplies fade completion, hence the black
            // frame the saved callback receives after the option closes.
            menu.fade = crate::game::PaletteFade::begin(16, 16);
        }
        menu.fade.active = n("palette_active_before") != 0;
        let current = engine_mask(n("held") as u16);
        // JOY_NEW is the C fixture's explicit channel, independent of held.
        let input = InputState::from_explicit_channels(current, current,
            engine_mask(n("new") as u16));
        let repeated = n("repeated") as u16;
        menu.update_option_task(&input, [0x10, 0x20, 0x40, 0x80]
            .map(|bit| repeated & bit != 0));
        let completion = menu.take_completed_button_mode();
        if let Some(mode) = completion { saved = mode; }
        assert_eq!(i32::from(saved), n("saved_mode"), "{line}");
        if n("local_mode") < 0 {
            assert!(completion.is_some(), "{line}");
            assert_eq!(menu.state, MenuState::Root, "{line}");
            assert_eq!(menu.take_completed_button_mode(), None, "{line}");
        } else {
            assert_eq!(menu.fade.active, n("palette_active") != 0, "{line}");
            assert_eq!(completion, None, "{line}");
            assert_eq!(i32::from(menu.button_mode), n("local_mode"), "{line}");
            assert_eq!(menu.opt_cursor, n("cursor") as usize, "{line}");
            let state = match menu.option_close {
                None => 2,
                Some(OptionCloseStage::BeginFade) => 3,
                Some(OptionCloseStage::WaitFade) => 4,
                Some(OptionCloseStage::Commit) => 5,
            };
            assert_eq!(state, n("load_state"), "{line}");
        }
        task_ticks += 1;
    }
    assert_eq!((scenarios, task_ticks), (5, 30));
}
