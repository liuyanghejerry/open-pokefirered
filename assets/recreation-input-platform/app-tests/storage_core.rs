use super::*;

#[test]
fn input_platform_storage_acknowledges_explicit_a_even_when_it_was_held() {
    let input = InputState::from_explicit_channels(0x201, 1, 0x201);
    assert_eq!(input.raw_current() & !input.raw_previous(), 0x200);
    assert!(StorageRuntime::acknowledge(&input));
}

#[test]
fn input_platform_storage_core_uses_saved_lr_mode_in_box_title_and_group() {
    for mode in [0, 1, 2, 255] {
        for area in [Area::Box, Area::Title] {
            for (key, direction) in [(0x200, -1), (0x100, 1)] {
                let mut game = FireRedGame::new("PalletTown").unwrap();
                game.button_mode = mode;
                let mut runtime = StorageRuntime::new(2, game.party.len());
                runtime.fixture_cursor(area, 0);
                let held = InputState::from_explicit_channels(key, key, 0);
                assert!(!runtime.tick(&held, 0, &mut game));
                assert_eq!(runtime.task, if mode == 1 { Task::Scroll(direction, 0) }
                    else { Task::Main }, "mode {mode}, area {area:?}, key {key}");
            }
        }
        for (key, direction) in [(0x200, -1), (0x100, 1)] {
            let mut game = FireRedGame::new("PalletTown").unwrap();
            game.button_mode = mode;
            let mut runtime = StorageRuntime::new(2, game.party.len());
            runtime.fixture_cursor(Area::Box, 1);
            let mut group = GroupMove::new();
            group.begin_selection();
            // Source mode 1 releases a rectangle away from its origin into
            // mode 2. No payload is needed to test the LR input dispatch.
            assert_eq!(group.input_raw(0, 0, 0, false, &mut runtime.cursor,
                game.pc_box_cursor, false, &game.pc_boxes), GroupInput::Grab);
            assert_eq!(group.mode(), 2);
            runtime.group = Some(Box::new(group));
            let held = InputState::from_explicit_channels(key, key, 0);
            assert!(!runtime.tick(&held, 0, &mut game));
            assert_eq!(runtime.task, if mode == 1 { Task::Scroll(direction, 0) }
                else { Task::Main }, "group mode {mode}, key {key}");
        }
    }
}
