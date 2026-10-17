use super::*;
use crate::sfx::{SfxBus, SfxSource};
use FieldSummaryFlow as F;

fn party() -> Vec<Mon> {
    let dex = Pokedex::load();
    ["CHARMANDER", "ODDISH", "RATTATA", "PIDGEY", "HORSEA"].into_iter()
        .map(|name| Mon::new(&dex, name, 20, &["TACKLE", "GROWL"])).collect()
}

fn step(menu: &mut StartMenu, party: &[Mon], bus: &mut SfxBus, keys: &[GbButton]) {
    let mut input = InputState::new();
    for &key in keys { input.press(key); }
    let refs: Vec<_> = party.iter().collect();
    bus.begin_frame();
    assert!(menu.update(&input, &firered_data::Bag::starter(), &firered_data::ItemDb::load(),
        &[], &[], false, party.len(), &vec![false; party.len()], &refs, None, false, bus));
    bus.finish_frame();
}

fn sound_counts(bus: &SfxBus) -> [usize; 3] {
    let events = bus.recent();
    [events.iter().filter(|e| e.name == "SE_SELECT").count(),
        events.iter().filter(|e| e.source == SfxSource::Cry).count(),
        events.iter().filter(|e| matches!(e.source, SfxSource::CryStopClear | SfxSource::CryPollStopClear)).count()]
}

fn callback(menu: &StartMenu) -> &'static str {
    match menu.field_summary_flow {
        Some(F::PartyOut | F::PartyPopup | F::PartyIn) => "party_update",
        Some(F::Show) => "show_summary",
        Some(F::Setup(_)) => "summary_setup",
        Some(F::PartyReturn) => "return_cb",
        Some(F::PartyLoad) => "party_loader",
        Some(_) => "summary_update",
        None if menu.state == MenuState::MonMenu => "party_update",
        None => "summary_update",
    }
}

fn check_palette(menu: &StartMenu, row: &[&str]) {
    let active = menu.summary_palette_fade.as_ref().is_some_and(|f| f.active());
    assert_eq!(active, row[12] == "1", "{row:?}");
    if let Some(fade) = &menu.summary_palette_fade {
        assert_eq!([fade.y(), u8::from(!fade.next_is_bg()), fade.bg_coeff(), fade.obj_coeff()],
            [row[13], row[14], row[15], row[16]].map(|s| s.parse::<u8>().unwrap()), "{row:?}");
    }
}

fn screenshot(menu: &StartMenu, party: &[Mon], name: &str) {
    let Some(path) = std::env::var_os("FRLG_FIELD_SUMMARY_FLOW_SHOTS") else { return; };
    let path = std::path::PathBuf::from(path);
    std::fs::create_dir_all(&path).unwrap();
    let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
    if !menu.draw_field_summary_flow(&mut fb, party, "RED", 12345) {
        menu.draw_summary(&mut fb, party, "RED", 12345);
    }
    fb.save_png(&path.join(name)).unwrap();
}

#[test]
fn field_summary_flow_matches_original_callbacks_palette_and_return_popup() {
    let party = party();
    let mut menu = StartMenu::new(2, true);
    menu.state = MenuState::MonMenu;
    menu.party_cursor = 2;
    menu.party_page_open = true;
    let mut bus = SfxBus::default();
    let mut count = 0;
    for line in include_str!("../tests/fixtures/field_summary_flow_original.csv").lines().skip(1) {
        let row: Vec<_> = line.split(',').collect();
        if row[0] != "0" || row[2] != "callback_end" { continue; }
        let frame: u32 = row[1].parse().unwrap();
        let key = match frame { 0 => Some(GbButton::A), 75 => Some(GbButton::Down), 88 => Some(GbButton::B), _ => None };
        step(&mut menu, &party, &mut bus, &key.into_iter().collect::<Vec<_>>());
        assert_eq!(callback(&menu), row[3], "{line}");
        check_palette(&menu, &row);
        assert_eq!(sound_counts(&bus), [row[17], row[24], row[25]].map(|s| s.parse::<usize>().unwrap()), "{line}");
        if let Some(F::Setup(setup)) = menu.field_summary_flow {
            assert_eq!(setup.step, row[21].parse::<u8>().unwrap(), "{line}");
        }
        if let Some(F::Member { target, task, .. }) = menu.field_summary_flow {
            assert_eq!(task.step, row[22].parse::<u8>().unwrap(), "{line}");
            assert_eq!(target, row[23].parse::<usize>().unwrap(), "{line}");
        } else if frame >= 15 {
            assert_eq!(menu.party_cursor, row[23].parse::<usize>().unwrap(), "{line}");
        }
        if frame == 113 { assert_eq!(menu.party_age, 0); assert_eq!(menu.state, MenuState::Party); }
        if frame == 114 { assert_eq!(menu.party_age, 1); assert_eq!(menu.state, MenuState::MonMenu); }
        if frame == 128 { assert!(!menu.root_locked()); assert_eq!(menu.sub_cursor, 0); }
        let name = match frame {
            4 => Some("field-party-out-mixed.png"), 20 => Some("field-loader-black.png"),
            60 => Some("field-summary-in-mixed.png"), 76 => Some("field-member-old-body.png"),
            84 => Some("field-member-new-header.png"), 85 => Some("field-member-new-body.png"),
            86 => Some("field-member-new-picture.png"), 96 => Some("field-summary-out-mixed.png"),
            118 => Some("field-party-in-popup.png"), _ => None,
        };
        if let Some(name) = name { screenshot(&menu, &party, name); }
        count += 1;
    }
    assert_eq!(count, 129);
    assert_eq!(menu.party_cursor, 3);
    assert_eq!(menu.state, MenuState::MonMenu);

    // Original standalone return cases: normal, egg and invalid kept slot.
    // Link-active case 4 is retained as evidence but outside this field port.
    for case in 1..=3 {
        let mut party = party.clone();
        party[4].is_egg = case == 2;
        let mut menu = StartMenu::new(2, true);
        menu.state = MenuState::Summary;
        menu.party_cursor = if case == 3 { 5 } else { 4 };
        menu.field_summary_flow = Some(F::PartyReturn);
        let mut bus = SfxBus::default();
        for line in include_str!("../tests/fixtures/field_summary_flow_original.csv").lines().skip(1) {
            let row: Vec<_> = line.split(',').collect();
            if row[0].parse::<usize>().unwrap() != case || row[2] != "callback_end" { continue; }
            step(&mut menu, &party, &mut bus, &[]);
            assert_eq!(callback(&menu), row[3], "{line}");
            check_palette(&menu, &row);
            assert_eq!(menu.party_cursor, row[5].parse::<usize>().unwrap(), "{line}");
            assert_eq!(sound_counts(&bus), [0, 0, 0]);
            count += 1;
        }
        assert_eq!(menu.state, MenuState::MonMenu);
        assert_eq!(menu.sub_cursor, 0);
        assert!(!menu.root_locked());
    }
    assert_eq!(count, 180);
}

#[test]
fn field_summary_first_cry_returns_before_input_for_normal_weak_status_and_egg() {
    for (hp, status, egg, mode) in [
        (53, None, false, Some("normal")), (52, None, false, Some("weak")),
        (100, Some(firered_data::StatusCondition::Poison), false, Some("weak")),
        (100, None, true, None),
    ] {
        let mut party = party();
        party[2].max_hp = 100; party[2].hp = hp; party[2].status = status; party[2].is_egg = egg;
        let before = serde_json::to_value(&party).unwrap();
        let mut menu = StartMenu::new(2, true);
        menu.state = MenuState::MonMenu; menu.party_cursor = 2; menu.party_page_open = true;
        // Reopening must reset the previous page and picked row.
        menu.summary_page = crate::summary::Page::Skills; menu.summary_cursor_row = 3;
        let mut bus = SfxBus::default();
        step(&mut menu, &party, &mut bus, &[GbButton::A]);
        assert_eq!(sound_counts(&bus), [1, 0, 0]);
        let mut setup_count = 0;
        let mut ready = false;
        for _ in 0..200 {
            if matches!(menu.field_summary_flow, Some(F::Setup(_))) { setup_count += 1; }
            let cry_callback = matches!(menu.field_summary_flow, Some(F::WaitCry))
                && menu.summary_palette_fade.as_ref().is_some_and(|f| !f.active());
            // These inputs must not leak into a loader, or the first-cry pass.
            step(&mut menu, &party, &mut bus,
                &[GbButton::B, GbButton::A, GbButton::Down, GbButton::Right, GbButton::Start, GbButton::Select]);
            if cry_callback {
                assert!(menu.field_summary_flow.is_none());
                assert_eq!(menu.summary_page, crate::summary::Page::Info);
                assert_eq!(menu.summary_cursor_row, 0);
                assert_eq!(menu.party_cursor, 2);
                assert_eq!(menu.state, MenuState::Summary);
                ready = true; break;
            }
        }
        assert!(ready);
        assert_eq!(setup_count, if egg { 33 } else { 36 });
        let cries: Vec<_> = bus.recent().iter().filter(|e| e.source == SfxSource::Cry).collect();
        assert_eq!(cries.len(), usize::from(mode.is_some()));
        if let Some(mode) = mode { assert_eq!(cries[0].cry_mode, Some(mode)); assert_eq!(cries[0].pan, 0); }
        assert_eq!(serde_json::to_value(&party).unwrap(), before);
        step(&mut menu, &party, &mut bus, &[GbButton::Start]);
        assert!(menu.field_summary_flow.is_none());
        step(&mut menu, &party, &mut bus, &[GbButton::A]);
        assert!(matches!(menu.field_summary_flow, Some(F::ExitStart)));
        assert_eq!(sound_counts(&bus)[0], 2, "Info A selects exit; START does nothing");
    }
}

fn finish_member(menu: &mut StartMenu, party: &[Mon], bus: &mut SfxBus) {
    for _ in 0..20 {
        if menu.field_summary_flow.is_none() { return; }
        step(menu, party, bus, &[GbButton::B, GbButton::A, GbButton::Up, GbButton::Right]);
    }
    panic!("member task did not finish");
}

#[test]
fn field_summary_member_order_skips_eggs_off_info_and_locks_until_new_cry() {
    let mut party = party(); party[3].is_egg = true;
    party[2].max_hp = 100; party[2].hp = 52;
    let mut menu = StartMenu::new(2, true);
    menu.state = MenuState::Summary; menu.party_cursor = 2;
    menu.summary_page = crate::summary::Page::Skills;
    let mut bus = SfxBus::default();
    step(&mut menu, &party, &mut bus, &[GbButton::Down]);
    assert!(matches!(menu.field_summary_flow, Some(F::Member { old: 2, target: 4, task: crate::summary_transition::MemberSwitch { step: 1 } })));
    assert_eq!(sound_counts(&bus), [0, 0, 1]);
    assert_eq!(bus.recent().back().unwrap().source, SfxSource::CryStopClear);
    finish_member(&mut menu, &party, &mut bus);
    assert_eq!(menu.party_cursor, 4);
    assert_eq!(sound_counts(&bus), [0, 1, 1]);
    step(&mut menu, &party, &mut bus, &[GbButton::Down]);
    assert_eq!(sound_counts(&bus), [0, 1, 1], "last member does not wrap");
    step(&mut menu, &party, &mut bus, &[GbButton::Up]);
    finish_member(&mut menu, &party, &mut bus);
    assert_eq!(menu.party_cursor, 2);
    assert_eq!(bus.recent().back().unwrap().cry_mode, Some("weak"));
    menu.summary_page = crate::summary::Page::Info;
    step(&mut menu, &party, &mut bus, &[GbButton::Down]);
    finish_member(&mut menu, &party, &mut bus);
    assert_eq!(menu.party_cursor, 3);
    assert_eq!(sound_counts(&bus), [0, 2, 3], "Info accepts an egg without a cry");
    step(&mut menu, &party, &mut bus, &[GbButton::Right]);
    assert_eq!(menu.summary_page, crate::summary::Page::Info);
}

#[test]
fn field_summary_move_details_b_drops_pick_then_returns_to_moves_not_party() {
    let party = party();
    let mut menu = StartMenu::new(2, true);
    menu.state = MenuState::Summary; menu.summary_page = crate::summary::Page::Moves;
    let mut bus = SfxBus::default();
    step(&mut menu, &party, &mut bus, &[GbButton::A]);
    assert_eq!(menu.summary_page, crate::summary::Page::MovesInfo);
    step(&mut menu, &party, &mut bus, &[GbButton::A]);
    assert_eq!(menu.summary_swap, None, "entry callback ignores A");
    for _ in 0..32 {
        if menu.summary_details_transition.is_none() { break; }
        step(&mut menu, &party, &mut bus, &[]);
    }
    assert!(menu.summary_details_transition.is_none());
    step(&mut menu, &party, &mut bus, &[GbButton::A]);
    assert_eq!(menu.summary_swap, Some(0));
    step(&mut menu, &party, &mut bus, &[GbButton::B]);
    assert_eq!(menu.summary_swap, None);
    assert_eq!(menu.summary_page, crate::summary::Page::MovesInfo);
    step(&mut menu, &party, &mut bus, &[GbButton::B]);
    assert_eq!(menu.summary_page, crate::summary::Page::Moves);
    assert_eq!(menu.state, MenuState::Summary);
    assert!(menu.field_summary_flow.is_none());
    assert_eq!(sound_counts(&bus), [2, 0, 0]);
    step(&mut menu, &party, &mut bus, &[GbButton::B]);
    assert!(menu.field_summary_flow.is_none(), "return callback ignores B");
    for _ in 0..32 {
        if menu.summary_details_transition.is_none() { break; }
        step(&mut menu, &party, &mut bus, &[]);
    }
    assert!(menu.summary_details_transition.is_none());
    step(&mut menu, &party, &mut bus, &[GbButton::B]);
    assert!(matches!(menu.field_summary_flow, Some(F::ExitStart)));
    assert_eq!(sound_counts(&bus), [2, 0, 0]);
}
