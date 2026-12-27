use super::*;

#[test]
fn rare_candy_stat_windows_match_original_c_draw_calls_and_vblank_publication() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../assets/rare_candy_native/window/cases.json")).unwrap();
    assert_eq!(cases.as_array().unwrap().len(), 1998);
    for (id, row) in cases.as_array().unwrap().iter().enumerate() {
        let mut c = Candy::new();
        c.before = serde_json::from_value(row[1].clone()).unwrap();
        c.after = serde_json::from_value(row[2].clone()).unwrap();
        c.stats_window(row[0].as_u64().unwrap() as u8).unwrap();
        assert!(c.visible.is_none());
        let mut expected = TextWindow::new(80, 88, 1);
        for call in row[3].as_array().unwrap() {
            let raw: Vec<u8> = serde_json::from_value(call[2].clone()).unwrap();
            crate::native_menu_text::walk_text(&raw, 2, [1, 2, 3], |x, y, c| {
                expected.set(call[0].as_i64().unwrap() as i32 + x, call[1].as_i64().unwrap() as i32 + y, c);
            }).unwrap();
        }
        c.vblank();
        let actual = c.visible.as_ref().unwrap();
        for y in 0..88 { for x in 0..80 {
            assert_eq!(actual.at(x, y), expected.at(x, y), "case {id}, pixel {x},{y}");
        }}
        c.queued = Some(None);
        assert!(c.visible.is_some()); c.vblank(); assert!(c.visible.is_none());
    }
}

#[test]
fn rare_candy_fanfare_counts_polls_instead_of_frames_or_task_lifetime() {
    let mut sound = crate::sfx::SfxBus::new();
    sound.bgm(firered_data::sfx::MUS_PALLET);
    sound.play_polled_fanfare(0);
    assert!(!sound.fanfare_task_active());
    for _ in 0..300 { sound.begin_suspended_frame(); sound.finish_suspended_frame(); }
    let frames = firered_data::sfx::fanfare(0).unwrap().frames;
    for _ in 0..frames { assert!(!sound.wait_polled_fanfare()); }
    assert!(sound.wait_polled_fanfare());
    assert!(!sound.music_paused());
}

#[test]
fn rare_candy_parent_callbacks_match_original_c_readiness_and_learning_results() {
    use CandyTask::*;
    let tasks = [Stats1, Stats2, TryFirst, TryNext, Skipped, FanfareAfterText, LearnedKey, ReplaceWait, Close];
    let cases: Vec<[u16; 12]> = serde_json::from_str(include_str!("../../../assets/rare_candy_native/parent/cases.json")).unwrap();
    assert_eq!(cases.len(), 1792);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    for (id, row) in cases.into_iter().enumerate() {
        let [task, busy, printing, keys, learn, target, next, page, removed, tried, sound, fanfare] = row;
        let level = if learn == 0 { 21 } else { 18 };
        let moves: &[&str] = match learn {
            1 => &["TACKLE", "TAIL_WHIP", "WATER_GUN", "WITHDRAW"],
            2 => &["BITE"], _ => &["TACKLE"],
        };
        let mut mon = Mon::new(&game.pokedex, "SQUIRTLE", level, moves);
        if target == 0 { mon.held_item = Some("EVERSTONE".into()); }
        game.party = vec![mon]; game.menu = Some(game.new_start_menu());
        *game.sfx = crate::sfx::SfxBus::new();
        if busy != 0 {
            if matches!(tasks[task as usize], Stats1 | TryFirst) { game.sfx.play_polled_fanfare(0); }
            else { game.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP); }
        }
        let audio_before = game.sfx.recent().len();
        let mut c = Candy::new(); c.task = tasks[task as usize];
        c.before = Candy::stats(&game.party[0]); c.after = c.before;
        if learn != 0 { c.moves = vec!["BITE".into()]; }
        let mut m = Medicine { stage: Stage::Party, task: MedicineTask::Candy,
            item: 68, name: "RARE_CANDY".into(), cursor: Cursor::new(),
            movie_requested: false, movie: None, printer: None, printer_task: printing != 0,
            keep_open: true, hp: 0, start_hp: 0, target_hp: 0, display_hp: None,
            message: String::new(), error: None, pp: None, candy: Some(c), stone: None, ash: None };
        let mut res = Resources::new(Screen::Party, Context::default());
        let mut input = InputState::new();
        for key in [GbButton::A, GbButton::B, GbButton::Up, GbButton::Down] {
            if keys & u16::from(key.bit_mask()) != 0 { input.press(key); }
        }
        m.candy_step(&mut game, &mut res, &input);
        assert!(m.error.is_none(), "case {id}: {:?}", m.error);
        let c = m.candy.as_ref().unwrap();
        let actual_next = if c.evolution.is_some() { 9 } else { tasks.iter().position(|t| *t == c.task).unwrap() };
        assert_eq!(actual_next, next as usize, "case {id}: {row:?}");
        assert_eq!(c.page, page as u8, "case {id}");
        assert_eq!(matches!(c.queued, Some(None)), removed != 0, "case {id}");
        assert_eq!(c.next_move, usize::from(tried != 0 && learn != 0), "case {id}");
        let audio: Vec<_> = game.sfx.recent().iter().skip(audio_before).collect();
        assert_eq!(audio.iter().filter(|e| e.id == firered_data::sfx::SE_SELECT).count(), sound as usize, "case {id}");
        assert_eq!(audio.iter().filter(|e| e.id == firered_data::sfx::MUS_LEVEL_UP).count(), fanfare as usize, "case {id}");
    }
}
