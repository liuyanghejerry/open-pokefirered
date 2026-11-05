use super::*;
use firered_data::native_mail::{NativeMail, NativeMailBank};

fn mail_game_with_mon(species: &str) -> FireRedGame {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.party = vec![firered_data::Mon::new(
        &firered_data::Pokedex::load(),
        species,
        12,
        &["TACKLE"],
    )];
    game.bag = firered_data::Bag::default();
    game
}

fn give_and_open(game: &mut FireRedGame, item: &str) {
    assert!(game.bag.add(item, 1));
    let slot = game
        .bag
        .slots
        .iter()
        .position(|(name, _)| name == item)
        .unwrap();
    let message = game.give_held_item(0, slot);
    assert!(message.contains("holding"), "{message}");
    game.open_mail_write(0, item, true);
    assert!(game.easy_chat.is_some());
}

#[test]
fn native_mail_real_game_give_replays_all_1024_original_c_allocation_cases() {
    fn bank_from_hex(text: &str) -> NativeMailBank {
        assert_eq!(text.len(), 16 * 34 * 2);
        let mut bank = NativeMailBank::cleared();
        for (at, byte) in bank
            .0
            .iter_mut()
            .flat_map(|raw| raw.0.iter_mut())
            .enumerate()
        {
            *byte = u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).unwrap();
        }
        bank
    }
    let names = [
        "ORANGE_MAIL",
        "HARBOR_MAIL",
        "GLITTER_MAIL",
        "MECH_MAIL",
        "WOOD_MAIL",
        "WAVE_MAIL",
        "BEAD_MAIL",
        "SHADOW_MAIL",
        "TROPIC_MAIL",
        "DREAM_MAIL",
        "FAB_MAIL",
        "RETRO_MAIL",
    ];
    let mut game = mail_game_with_mon("BULBASAUR");
    let mut cases = 0;
    for line in
        include_str!("../../../../assets/recreation-mailbox/oracle/data-original-002/run-1.jsonl")
            .lines()
    {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        if row["group"] != "allocate" {
            continue;
        }
        cases += 1;
        let item = row["input"]["item"].as_u64().unwrap() as usize;
        let name = names[item - 121];
        let owner_length = row["input"]["owner_length"].as_u64().unwrap() as usize;
        game.player_name = "ABCDEFG"[..owner_length].into();
        game.trainer_id = u32::from_le_bytes([0x91, 0xa8, 0xbf, 0xd6]);
        let species = row["before_mon"]["species"].as_u64().unwrap() as u16;
        game.party[0].species = game.pokedex.native_species_name(species).unwrap().into();
        game.party[0].personality = row["before_mon"]["personality"].as_u64().unwrap() as u32;
        game.party[0].held_item = None;
        game.party[0].mail_id = Some(0xff);
        game.party[0].mail = None;
        game.native_mail = Some(bank_from_hex(row["before_bank_hex"].as_str().unwrap()));
        game.bag = firered_data::Bag::default();
        assert!(game.bag.add(name, 1));
        let message = game.give_held_item(0, 0);
        let expected_id = row["result"].as_u64().unwrap() as u8;
        assert_eq!(
            game.native_mail.as_ref().unwrap(),
            &bank_from_hex(row["after_bank_hex"].as_str().unwrap()),
            "all raw bytes through actual Game give, case {}",
            row["case"]
        );
        assert_eq!(
            game.party[0].mail_id,
            Some(expected_id),
            "case {}",
            row["case"]
        );
        if expected_id == 0xff {
            assert!(message.contains("no space"));
            assert_eq!(game.party[0].held_item, None);
            assert_eq!(
                game.bag.count(name),
                1,
                "malformed full bank must not consume stationery"
            );
        } else {
            assert_eq!(game.party[0].held_item.as_deref(), Some(name));
            assert_eq!(game.bag.count(name), 0);
        }
    }
    assert_eq!(cases, 1024);
}

#[test]
fn native_mail_real_give_allocates_first_party_slot_and_retains_original_sender_padding() {
    let mut game = mail_game_with_mon("UNOWN");
    game.player_name = "LEAF".into();
    game.trainer_id = 0x7856_3412;
    game.party[0].personality = 0x0303_0303;
    let bank = game.native_mail.as_mut().unwrap();
    for raw in &mut bank.0[..3] {
        raw.set_item(122);
    }
    bank.0[3].0.fill(0x98);
    bank.0[3].set_item(0);
    let before = bank.clone();
    give_and_open(&mut game, "ORANGE_MAIL");
    assert_eq!(game.party[0].mail_id, Some(3));
    let bank = game.native_mail.as_ref().unwrap();
    assert_eq!(bank.0[..3], before.0[..3]);
    assert_eq!(bank.0[4..], before.0[4..]);
    let raw = bank.0[3];
    assert_eq!(raw.words(), [0xffff; 9]);
    // Original GiveMailToMon pads through byte5, writes EOS at6 and leaves7.
    assert_eq!(raw.sender(), &[0xc6, 0xbf, 0xbb, 0xc0, 0, 0, 0xff, 0x98]);
    assert_eq!(raw.trainer_id(), &[0x12, 0x34, 0x56, 0x78]);
    assert_eq!(
        raw.species(),
        30003,
        "Unown personality maps to original stored form"
    );
    assert_eq!(raw.item(), 121);
    assert_eq!(
        game.easy_chat
            .as_ref()
            .unwrap()
            .screen
            .committed_native_words(),
        [0xffff; 9]
    );
    assert_eq!(game.bag.count("ORANGE_MAIL"), 0);
}

#[test]
fn native_mail_game_submission_and_continue_keep_duplicate_ids_holes_none_and_invalid_words() {
    let mut game = mail_game_with_mon("PIKACHU");
    give_and_open(&mut game, "DREAM_MAIL");
    let mut write = game.easy_chat.take().unwrap();
    // Both PSYCHIC identities and literal NONE are independently proven by
    // the original C dictionary. Invalid raw IDs remain readable as ???.
    let words = [
        0x040e, 0xffff, 0x245e, 0xffff, 0x0215, 0xffff, 0xfffe, 0xffff, 0x142f,
    ];
    write.screen = write.screen.with_native_words(&words);
    write.screen.wrote = true;
    let id = game.party[0].mail_id.unwrap();
    let mut expected = game.native_mail.as_ref().unwrap().0[id as usize];
    expected.set_words(words);
    game.finish_mail_write(write);
    assert_eq!(game.native_mail.as_ref().unwrap().0[id as usize], expected);
    assert_eq!(game.bag.count("DREAM_MAIL"), 0);
    let saved = SaveState::from_json(&game.to_save().to_json()).unwrap();
    let mut continued = mail_game_with_mon("BULBASAUR");
    continued.load_save(&saved);
    assert_eq!(continued.party[0].mail_id, Some(id));
    assert_eq!(
        continued.native_mail.as_ref().unwrap().0[id as usize],
        expected
    );
    continued.open_mail_write(0, "DREAM_MAIL", false);
    let screen = &continued.easy_chat.as_ref().unwrap().screen;
    assert_eq!(screen.committed_native_words(), words);
    assert_eq!(screen.field_text(0), Some("PSYCHIC"));
    assert_eq!(screen.field_text(2), Some("PSYCHIC"));
    assert_eq!(screen.field_text(8), Some("NONE"));
    assert!(!screen.has_unresolved_legacy_words());
}

#[test]
fn native_mail_cancel_restores_swapped_item_and_clears_only_raw_item() {
    let mut game = mail_game_with_mon("PIKACHU");
    game.party[0].held_item = Some("POTION".into());
    assert!(game.bag.add("POTION", 3));
    give_and_open(&mut game, "HARBOR_MAIL");
    assert_eq!(game.bag.count("POTION"), 4);
    let write = game.easy_chat.take().unwrap();
    let id = game.party[0].mail_id.unwrap();
    let mut expected = game.native_mail.as_ref().unwrap().0[id as usize];
    expected.set_item(0);
    game.finish_mail_write(write);
    assert_eq!(game.party[0].held_item.as_deref(), Some("POTION"));
    assert_eq!(game.party[0].mail_id, Some(0xff));
    assert!(game.party[0].mail.is_none());
    assert_eq!(game.bag.count("POTION"), 3);
    assert_eq!(game.bag.count("HARBOR_MAIL"), 1);
    assert_eq!(game.native_mail.as_ref().unwrap().0[id as usize], expected);
}

#[test]
fn native_mail_held_letter_cannot_be_swapped_and_invalid_full_bank_does_not_consume_items() {
    let mut game = mail_game_with_mon("PIKACHU");
    give_and_open(&mut game, "ORANGE_MAIL");
    game.easy_chat = None;
    assert!(game.bag.add("HARBOR_MAIL", 1));
    let slot = game
        .bag
        .slots
        .iter()
        .position(|(name, _)| name == "HARBOR_MAIL")
        .unwrap();
    let before = game.to_save();
    assert_eq!(
        game.give_held_item(0, slot),
        "MAIL must be removed before\nholding an item."
    );
    assert!(game.pending_mail_give.is_none());
    let after = game.to_save();
    assert_eq!(after.party, before.party);
    assert_eq!(after.bag, before.bag);
    assert_eq!(after.native_mail, before.native_mail);
    game.party[0].held_item = None;
    game.party[0].mail_id = Some(0xff);
    for raw in &mut game.native_mail.as_mut().unwrap().0[..6] {
        raw.set_item(121);
    }
    let before = game.to_save();
    assert_eq!(
        game.give_held_item(0, slot),
        "There is no space for more MAIL."
    );
    let after = game.to_save();
    assert_eq!(after.party, before.party);
    assert_eq!(after.bag, before.bag);
    assert_eq!(after.native_mail, before.native_mail);
}

#[test]
fn missing_native_bank_never_rebinds_an_existing_reference_in_any_saved_mon_container() {
    for container in ["box", "daycare", "daycare2", "egg", "legacy_pc_mons"] {
        let mut game = mail_game_with_mon("PIKACHU");
        let mut foreign = game.party[0].clone();
        foreign.mail_id = Some(0);
        foreign.held_item = Some("HARBOR_MAIL".into());
        game.native_mail = None;
        match container {
            "box" => game.pc_boxes[0].mons.push(foreign),
            "daycare" => {
                game.daycare = Some(firered_data::DaycareSlot {
                    mail: None,
                    mon: foreign,
                    steps: 0,
                })
            }
            "daycare2" => {
                game.daycare2 = Some(firered_data::DaycareSlot {
                    mail: None,
                    mon: foreign,
                    steps: 0,
                })
            }
            "egg" => game.daycare_egg = Some(foreign),
            "legacy_pc_mons" => {
                let mut save = game.to_save();
                save.pc_boxes.clear();
                save.pc_mons.push(foreign);
                game.load_save(&SaveState::from_json(&save.to_json()).unwrap());
            }
            _ => unreachable!(),
        }
        assert!(game.bag.add("ORANGE_MAIL", 1));
        let before = game.to_save();
        let slot = game
            .bag
            .slots
            .iter()
            .position(|(name, _)| name == "ORANGE_MAIL")
            .unwrap();
        assert_eq!(
            game.give_held_item(0, slot),
            "There is no space for more MAIL.",
            "{container}"
        );
        let after = game.to_save();
        assert_eq!(after.native_mail, None, "{container}");
        assert_eq!(after.party, before.party, "{container}");
        assert_eq!(after.pc_boxes, before.pc_boxes, "{container}");
        assert_eq!(after.daycare, before.daycare, "{container}");
        assert_eq!(after.daycare2, before.daycare2, "{container}");
        assert_eq!(after.daycare_egg, before.daycare_egg, "{container}");
        assert_eq!(after.bag, before.bag, "{container}");
    }
}

#[test]
fn mixed_legacy_mail_editor_identity_hints_survive_game_submission_and_continue() {
    let mut game = mail_game_with_mon("PIKACHU");
    game.native_mail = None;
    game.party[0].mail_id = None;
    game.party[0].held_item = Some("ORANGE_MAIL".into());
    let words = [
        "OLD UNKNOWN TEXT",
        "PSYCHIC",
        "",
        "PSYCHIC",
        "",
        "",
        "",
        "",
        "NONE",
        "overflow",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut mail = firered_data::pokedex::MonMail::new(words.clone());
    let mut hints = [None; 9];
    hints[1] = Some(0x040e);
    hints[3] = Some(0x245e);
    hints[8] = Some(0x142f);
    mail.native_word_hints = Some(hints);
    game.party[0].mail = Some(mail);
    game.open_mail_write(0, "ORANGE_MAIL", false);
    let mut write = game.easy_chat.take().unwrap();
    assert_eq!(
        write.screen.unresolved_legacy_words(),
        vec![(0, "OLD UNKNOWN TEXT"), (9, "overflow")]
    );
    assert_eq!(write.screen.committed_native_words()[1], 0x040e);
    assert_eq!(write.screen.committed_native_words()[3], 0x245e);
    write.screen.wrote = true;
    game.finish_mail_write(write);
    assert_eq!(
        game.native_mail, None,
        "legacy content does not invent a sender or bank"
    );
    let saved = SaveState::from_json(&game.to_save().to_json()).unwrap();
    let mut continued = mail_game_with_mon("BULBASAUR");
    continued.load_save(&saved);
    assert_eq!(continued.party[0].mail.as_ref().unwrap().words, words);
    continued.open_mail_write(0, "ORANGE_MAIL", false);
    let screen = &continued.easy_chat.as_ref().unwrap().screen;
    assert_eq!(screen.committed_native_words()[1], 0x040e);
    assert_eq!(screen.committed_native_words()[3], 0x245e);
    assert_eq!(screen.field_text(0), Some("OLD UNKNOWN TEXT"));
    assert_eq!(screen.committed()[9], "overflow");
}

#[test]
fn native_mail_complete_raw_bank_and_independent_mon_id_survive_game_save_restore() {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut bank = NativeMailBank::cleared();
    for (slot, mail) in bank.0.iter_mut().enumerate() {
        for (byte, value) in mail.0.iter_mut().enumerate() {
            *value = (slot * 37 + byte * 11) as u8;
        }
        // Native clearing removes only the item, retaining all other bytes.
        if slot % 2 == 0 {
            mail.set_item(0);
        }
    }
    assert!(bank
        .0
        .iter()
        .any(|mail| mail.item() == 0 && *mail != NativeMail::cleared()));
    game.native_mail = Some(bank.clone());
    let dex = firered_data::Pokedex::load();
    let mut mon = firered_data::Mon::new(&dex, "PIKACHU", 12, &["TACKLE"]);
    mon.held_item = Some("ORANGE_MAIL".into());
    mon.mail_id = Some(5);
    game.party = vec![mon.clone()];
    let decoded = SaveState::from_json(&game.to_save().to_json()).unwrap();
    let mut continued = FireRedGame::new("PalletTown").unwrap();
    continued.load_save(&decoded);
    assert_eq!(continued.native_mail.as_ref(), Some(&bank));
    assert_eq!(continued.party[0].mail_id, Some(5));
    assert_eq!(continued.party[0], mon);
    assert_eq!(continued.to_save().native_mail, Some(bank));
}

#[test]
fn legacy_missing_mail_identity_and_all_legacy_slots_are_preserved_without_sender_invention() {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let dex = firered_data::Pokedex::load();
    let mut mon = firered_data::Mon::new(&dex, "PIKACHU", 12, &["TACKLE"]);
    mon.held_item = Some("HARBOR_MAIL".into());
    mon.mail_id = None;
    let words = [
        "PSYCHIC",
        "",
        "NOT IN THE NATIVE DICTIONARY",
        "NONE",
        "",
        "",
        "",
        "",
        "",
        "legacy overflow",
    ]
    .map(str::to_owned)
    .to_vec();
    mon.mail = Some(firered_data::pokedex::MonMail::new(words.clone()));
    game.party = vec![mon];
    game.native_mail = None;
    let json = game.to_save().to_json();
    assert!(!json.contains("\"native_mail\""));
    assert!(!json.contains("\"mail_id\""));
    let decoded = SaveState::from_json(&json).unwrap();
    let mut continued = FireRedGame::new("PalletTown").unwrap();
    continued.load_save(&decoded);
    assert_eq!(continued.native_mail, None);
    assert_eq!(continued.party[0].mail_id, None);
    assert_eq!(continued.party[0].mail.as_ref().unwrap().words, words);
    assert_eq!(
        continued.to_save().party[0].mail.as_ref().unwrap().words,
        words
    );
}

#[test]
fn native_mail_game_held_read_uses_saved_sender_and_keeps_real_payload_until_saved_callback() {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let dex = firered_data::Pokedex::load();
    let mut mon = firered_data::Mon::new(&dex, "PIKACHU", 12, &["TACKLE"]);
    mon.held_item = Some("ORANGE_MAIL".into());
    mon.mail_id = Some(0);
    game.party = vec![mon];
    game.player_name = "RED".into();
    let mut raw = NativeMail::cleared();
    raw.set_item(121);
    raw.set_species(25);
    raw.0[18..26].copy_from_slice(&[0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xff, 0x99]);
    raw.0[26..30].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
    game.native_mail.as_mut().unwrap().0[0] = raw;
    let mut menu = game.new_start_menu();
    menu.state = crate::battle::MenuState::MailMenu { row: 0 };
    menu.sub_cursor = 2; // MAIL was selected in the mon's old action window.
    game.menu = Some(menu);
    let before = game.to_save();
    game.read_held_mail(0);
    assert!(
        game.mail_view.is_none(),
        "native references do not use legacy string rendering"
    );
    assert!(!game
        .native_mail_view
        .as_ref()
        .unwrap()
        .reader
        .owns_display());
    let idle = InputState::from_explicit_channels(0, 0, 0);
    game.update_processed(&idle);
    let initial = game
        .native_mail_view
        .as_ref()
        .unwrap()
        .reader
        .debug_snapshot();
    assert_eq!(initial["init_entries"], 1);
    assert_eq!(
        initial["init_steps"], 19,
        "non-link native Init loops inside one callback"
    );
    assert_eq!(
        initial["author_bytes"][0], 0xbb,
        "raw saved sender ABCDEF, not current RED"
    );
    for _ in 0..80 {
        if game
            .native_mail_view
            .as_ref()
            .unwrap()
            .reader
            .debug_snapshot()["show_callback"]
            == "ShowMailCB_WaitButton"
        {
            break;
        }
        game.update_processed(&idle);
    }
    assert_eq!(
        game.native_mail_view
            .as_ref()
            .unwrap()
            .reader
            .debug_snapshot()["show_callback"],
        "ShowMailCB_WaitButton"
    );
    let button = GbButton::B.bit_mask();
    game.update_processed(&InputState::from_explicit_channels(button, 0, button));
    let mut saw_teardown_boundary = false;
    for _ in 0..100 {
        let Some(view) = &game.native_mail_view else {
            break;
        };
        if view.reader.resources_freed() {
            saw_teardown_boundary = true;
            assert!(
                view.reader.owns_display(),
                "Mail display remains owned until saved callback"
            );
            assert_eq!(view.reader.debug_snapshot()["vblank"], "VBlankCB_ShowMail");
        }
        game.update_processed(&idle);
    }
    assert!(saw_teardown_boundary);
    assert!(game.native_mail_view.is_none());
    assert!(matches!(
        game.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MonMenu
    ));
    // Original party_menu.c3640 ->3055 ->3044 recreates SELECTWINDOW_ACTIONS
    // with cursor0. A single B must leave the action window for Party, rather
    // than back out of an incorrectly restored READ/TAKE submenu first.
    assert_eq!(game.menu.as_ref().unwrap().sub_cursor, 0);
    game.update_processed(&InputState::from_explicit_channels(button, 0, button));
    assert!(matches!(game.menu.as_ref().unwrap().state, crate::battle::MenuState::Party));
    let after = game.to_save();
    assert_eq!(after.native_mail, before.native_mail);
    assert_eq!(after.party, before.party);
    assert_eq!(after.bag, before.bag);
    assert_eq!(after.pc_boxes, before.pc_boxes);
    assert_eq!(after.flags, before.flags);
    assert_eq!(after.vars, before.vars);
    assert!(after.play_frames > before.play_frames);
}
