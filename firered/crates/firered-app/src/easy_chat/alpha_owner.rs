// New owner-aware wrapper: original C rows unchanged; live buffer assertions use edited views.
fn alpha_original_rows(accept: impl Fn(&str) -> bool, mut visit: impl FnMut(serde_json::Value)) {
    use std::io::BufRead;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-mailbox/oracle/easy-chat-alpha-original-001/run-1.jsonl");
    for line in std::io::BufReader::new(std::fs::File::open(path).unwrap()).lines() {
        let line = line.unwrap();
        if accept(&line) {
            visit(serde_json::from_str(&line).unwrap());
        }
    }
}
fn alpha_config_chat(config: usize) -> EasyChat {
    let all_seen: Vec<String> = ec::WordDb::shared()
        .groups()
        .iter()
        .flat_map(|g| g.species_keys.iter().flatten().cloned())
        .collect();
    EasyChat::new(
        if config & 1 != 0 { &all_seen } else { &[] },
        config & 2 != 0,
        config & 4 != 0,
    )
}
fn native_snapshot(chat: &EasyChat) -> Vec<i32> {
    let state = match chat.stage {
        Stage::Field => 0,
        Stage::Footer => 1,
        Stage::Group => 2,
        Stage::Word => 3,
    };
    let mut v = vec![
        state,
        i32::from(chat.alpha_mode),
        chat.group_col,
        chat.group_row,
        chat.group_rows_above as i32,
        chat.groups.len().div_ceil(2) as i32,
        chat.word_col,
        chat.word_row,
        chat.word_rows_above as i32,
        chat.word_ids.len().saturating_sub(1) as i32 / 2,
    ];
    v.extend(chat.fields.iter().map(|&x| i32::from(x)));
    v
}
#[test]
fn native_alpha_and_group_inputs_replay_all270957_original_c_callbacks() {
    let db = ec::WordDb::shared();
    let mut chats: Vec<_> = (0..8).map(alpha_config_chat).collect();
    let lists: Vec<Vec<Vec<u16>>> = chats
        .iter()
        .map(|c| {
            (0..27)
                .map(|letter| db.alphabetical_words(letter, &c.groups, |s| c.seen.contains(&s)))
                .collect()
        })
        .collect();
    let mut counts = [0, 0, 0];
    alpha_original_rows(
        |s| {
            s.starts_with("{\"kind\":\"group_input\"")
                || s.starts_with("{\"kind\":\"group_held_repeat\"")
                || s.starts_with("{\"kind\":\"word_input\"")
        },
        |row| {
            let config = row["config"].as_u64().unwrap() as usize;
            let c = &mut chats[config];
            let before: Vec<i32> = serde_json::from_value(row["before"].clone()).unwrap();
            let after: Vec<i32> = serde_json::from_value(row["after"].clone()).unwrap();
            c.stage = if before[0] == 2 {
                Stage::Group
            } else {
                Stage::Word
            };
            c.alpha_mode = before[1] != 0;
            c.group_col = before[2];
            c.group_row = before[3];
            c.group_rows_above = before[4] as usize;
            c.word_col = before[6];
            c.word_row = before[7];
            c.word_rows_above = before[8] as usize;
            c.main_row = 2;
            c.main_col = 0;
            for i in 0..9 {
                c.fields[i] = before[10 + i] as u16;
            }
            let new = row["new"].as_u64().unwrap() as u16;
            let repeat = row["repeat"].as_u64().unwrap() as u16;
            let expected = row["action"].as_u64().unwrap() as u16;
            if before[0] == 3 {
                // The frozen C trace predates a letter label on word rows. All
                // lists are independently compared in the216 data cases above.
                // Length fully determines cursor rules; on a placement its raw
                // native field output identifies a matching original letter list.
                let count = row["displayed_count"].as_u64().unwrap() as usize;
                let at = (c.word_row as usize + c.word_rows_above) * 2 + c.word_col as usize;
                c.word_ids = lists[config]
                    .iter()
                    .find(|ids| {
                        ids.len() == count && (expected != 12 || ids[at] == after[14] as u16)
                    })
                    .unwrap()
                    .clone();
                c.words = c
                    .word_ids
                    .iter()
                    .map(|&id| db.word(id).unwrap().to_owned())
                    .collect();
            } else {
                c.word_ids.clear();
                c.words.clear();
            }
            assert_eq!(native_snapshot(c), before, "before {row}");
            let action = if before[0] == 2 {
                c.handle_group_keys(new, repeat)
            } else {
                c.handle_word_keys(new, repeat)
            };
            assert_eq!(action, expected, "action {row}");
            assert_eq!(native_snapshot(c), after, "after {row}");
            assert_eq!(
                c.word_ids.len(),
                row["displayed_count"].as_u64().unwrap() as usize,
                "displayed {row}"
            );
            counts[match row["kind"].as_str().unwrap() {
                "group_input" => 0,
                "group_held_repeat" => 1,
                _ => 2,
            }] += 1;
        },
    );
    assert_eq!(counts, [173056, 10140, 87761]);
}

struct OriginalModeLeaves {
    events: String,
    busy: u8,
    alpha: bool,
}
impl ModeServices for OriginalModeLeaves {
    fn destroy_cursor(&mut self) {
        self.events.push_str("DestroyRedRectangularCursor;");
    }
    fn hide_arrows(&mut self) {
        self.events.push_str("HideVerticalScrollArrowSprites;");
    }
    fn shrink_icons(&mut self) {
        self.events.push_str("ShrinkModeIconsSprite;");
    }
    fn start_frame(&mut self, a: u8) {
        self.events.push_str(&format!("StartFrame:{a};"));
    }
    fn frame_busy(&mut self) -> bool {
        let x = self.busy & 1;
        self.events.push_str(&format!("FrameBusy:{x};"));
        x != 0
    }
    fn icons_busy(&mut self) -> bool {
        let x = (self.busy >> 1) & 1;
        self.events.push_str(&format!("IconBusy:{x};"));
        x != 0
    }
    fn dma_busy(&mut self) -> bool {
        let x = (self.busy >> 2) & 1;
        self.events.push_str(&format!("DmaBusy:{x};"));
        x != 0
    }
    fn show_icons(&mut self) {
        self.events.push_str("ShowModeIconsSprite;");
    }
    fn update_arrows(&mut self) {
        self.events.push_str("UpdateVerticalScrollArrowVisibility;");
    }
    fn create_cursor(&mut self) {
        self.events
            .push_str("CreateRedRectangularCursorSpritePair;");
    }
    fn print_menu(&mut self) {
        self.events.push_str("InitBg2Scroll;FillWindow:2,17;");
        if self.alpha {
            for row in 0..4 {
                self.events
                    .push_str(&format!("PrintKeyRow:{row},2,1,10,{},255;", 96 + row * 16));
            }
        } else {
            self.events.push_str("PrintECGroupsMenu;");
        }
        self.events.push_str("CopyWindow:2,2;");
    }
}
#[test]
fn native_alpha_mode22_all80_busy_paths_and30_cursor_positions_match_original_c() {
    let mut counts = [0, 0];
    alpha_original_rows(
        |s| {
            s.starts_with("{\"kind\":\"command22_busy\"")
                || s.starts_with("{\"kind\":\"alpha_cursor_geometry\"")
        },
        |row| {
            if row["kind"] == "command22_busy" {
                let mut leaves = OriginalModeLeaves {
                    events: String::new(),
                    busy: row["busy"].as_u64().unwrap() as u8,
                    alpha: row["alpha"].as_u64().unwrap() != 0,
                };
                let mut cmd = ModeCommand {
                    state: row["state_before"].as_u64().unwrap() as u8,
                };
                let busy = cmd.run(&mut leaves);
                assert_eq!(
                    u8::from(busy),
                    row["result"].as_u64().unwrap() as u8,
                    "{row}"
                );
                assert_eq!(
                    cmd.state,
                    row["state_after"].as_u64().unwrap() as u8,
                    "{row}"
                );
                assert_eq!(leaves.events, row["events"].as_str().unwrap(), "{row}");
                counts[0] += 1;
            } else {
                let (x, y, anim) = alpha_cursor_geometry(
                    row["x"].as_i64().unwrap() as i32,
                    row["y"].as_i64().unwrap() as i32,
                );
                let coords = vec![x, y, i32::from(anim)];
                let right: Vec<i32> = serde_json::from_value(row["right"].clone()).unwrap();
                let left: Vec<i32> = serde_json::from_value(row["left"].clone()).unwrap();
                assert_eq!(coords, right);
                assert_eq!(coords, left);
                counts[1] += 1;
            }
        },
    );
    assert_eq!(counts, [80, 30]);
}
#[test]
fn physical_alpha_toggle_suppresses_keys_until_native_frame_and_icon_completion() {
    let mut chat = new_chat();
    press(&mut chat, GbButton::A);
    press(&mut chat, GbButton::Select);
    assert!(chat.alpha_mode);
    assert_eq!(chat.mode_command.as_ref().unwrap().state, 1);
    assert_eq!(
        (chat.group_col, chat.group_row, chat.group_rows_above),
        (0, 0, 0)
    );
    let mut callbacks = 0;
    while chat.mode_command.is_some() {
        // Even B+A+SELECT+D-pad cannot enter another screen during Task2.
        let all = InputState::from_explicit_channels(255, 0, 255);
        chat.update(&all);
        callbacks += 1;
        assert!(callbacks < 64);
        assert_eq!(chat.stage, Stage::Group);
        assert!(chat.alpha_mode);
        assert_eq!((chat.group_col, chat.group_row), (0, 0));
    }
    assert_eq!(chat.mode_graphics.frame_index, 18);
    assert!(chat.mode_graphics.icons.ended);
    assert!(chat.mode_graphics.cursor_visible);
    // The next callback, unlike the final busy one, accepts fresh A.
    press(&mut chat, GbButton::A);
    assert_eq!(chat.stage, Stage::Word);
    let expected =
        ec::WordDb::shared().alphabetical_words(1, &chat.groups, |s| chat.seen.contains(&s));
    assert_eq!(chat.word_ids, expected);
    press(&mut chat, GbButton::Select);
    assert_eq!(chat.word_rows_above, 4);
    press(&mut chat, GbButton::Start);
    assert_eq!(chat.word_rows_above, 0);
    press(&mut chat, GbButton::A);
    assert_eq!(chat.edited_native_words()[0], expected[0]);
    press(&mut chat, GbButton::A);
    assert!(chat.alpha_mode);
    // Left of A enters blue mode control; A switches back to groups.
    press(&mut chat, GbButton::Left);
    assert_eq!((chat.group_col, chat.group_row), (-1, 0));
    press(&mut chat, GbButton::A);
    assert!(!chat.alpha_mode);
}
#[test]
fn held_key_repeat_and_mixed_legacy_hints_keep_actual_identity() {
    let words: Vec<String> = [
        "PSYCHIC",
        "unknown Ω",
        "",
        "PSYCHIC",
        "NONE",
        "",
        "",
        "",
        "",
        "overflow",
        "",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let hints = [
        Some(0x040e),
        None,
        Some(0xfffe),
        Some(0x245e),
        Some(native::NONE),
        Some(0xffff),
        None,
        None,
        None,
    ];
    let mut chat =
        EasyChat::new(&[], true, false).with_words_and_native_hints(&words, Some(&hints));
    assert_eq!(
        chat.edited_native_hints(),
        [
            Some(0x040e),
            None,
            Some(0xfffe),
            Some(0x245e),
            Some(native::NONE),
            Some(0xffff),
            Some(0xffff),
            Some(0xffff),
            Some(0xffff)
        ]
    );
    assert_eq!(
        chat.unresolved_legacy_words(),
        vec![(1, "unknown Ω"), (9, "overflow"), (10, "")]
    );
    // A native duplicate replacement in another field must survive alongside
    // the unresolved legacy word and every excess legacy position.
    chat.main_col = 1;
    chat.main_row = 1;
    pick_native_through_physical_menus(&mut chat, 0x040e);
    let payload = chat.edited();
    let identities = chat.edited_native_hints();
    let restored =
        EasyChat::new(&[], true, false).with_words_and_native_hints(&payload, Some(&identities));
    assert_eq!(restored.committed_native_hints(), identities);
    assert_eq!(restored.committed(), payload);
    assert_eq!(payload[1], "unknown Ω");
    assert_eq!(payload[9..], ["overflow", ""]);
    let mut chat = new_chat();
    press(&mut chat, GbButton::A);
    let down = GbButton::Down.bit_mask();
    let fresh = InputState::from_explicit_channels(down, 0, down);
    chat.update(&fresh);
    assert_eq!(chat.group_row, 1);
    let held = InputState::from_explicit_channels(down, down, 0);
    for _ in 0..39 {
        chat.update(&held);
        assert_eq!(chat.group_row, 1);
    }
    chat.update(&held);
    assert_eq!(chat.group_row, 2);
    for _ in 0..4 {
        chat.update(&held);
        assert_eq!(chat.group_row, 2);
    }
    chat.update(&held);
    assert_eq!(chat.group_row, 3);
}

#[test]
fn all80_native_task_busy_callbacks_suppress_new_keys_including_final_callback() {
    let mut counts = 0;
    alpha_original_rows(
        |s| s.starts_with("{\"kind\":\"task_busy_input_suppressed\""),
        |row| {
            let mut c = alpha_config_chat(7);
            c.stage = Stage::Group;
            c.alpha_mode = row["alpha"].as_u64().unwrap() != 0;
            c.main_row = 2;
            let before: Vec<i32> = serde_json::from_value(row["before"].clone()).unwrap();
            for i in 0..9 {
                c.fields[i] = before[i + 10] as u16;
            }
            assert_eq!(native_snapshot(&c), before);
            let mut leaves = OriginalModeLeaves {
                events: String::new(),
                busy: row["busy"].as_u64().unwrap() as u8,
                alpha: c.alpha_mode,
            };
            let mut command = Some(ModeCommand {
                state: row["graphic_before"].as_u64().unwrap() as u8,
            });
            if !run_mode_task(&mut command, &mut leaves) {
                c.handle_group_keys(255, 255);
            }
            let after: Vec<i32> = serde_json::from_value(row["after"].clone()).unwrap();
            assert_eq!(native_snapshot(&c), after, "{row}");
            assert_eq!(
                if command.is_some() { 2 } else { 1 },
                row["task_after"].as_u64().unwrap(),
                "{row}"
            );
            assert_eq!(
                command.map(|c| c.state).unwrap_or(4),
                row["graphic_after"].as_u64().unwrap() as u8,
                "{row}"
            );
            let events = format!(
                "RunTasks;{}AnimateSprites;BuildOamBuffer;UpdatePaletteFade;",
                leaves.events
            );
            assert_eq!(events, row["events"].as_str().unwrap(), "{row}");
            counts += 1;
        },
    );
    assert_eq!(counts, 80);
}
