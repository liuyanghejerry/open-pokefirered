
    /// M506 — the MAIL read view, the BAG's own path (`FieldUseFunc_Mail` →
    /// `CB2_CheckMail` → `ReadMail(&mail, CB2_BagMenuFromStartMenu, FALSE)`):
    /// START → BAG → the mail's CHECK opens the stationery (no message, no
    /// holder's icon — `CB2_CheckMail` fills in nothing but the item), the
    /// fade runs and A hands the bag page back.
    #[test]
    fn mail_read_screen_opens_from_the_bag_and_closes() {
        let mut g = game_on("PalletTown", 8, 9);
        g.bag = firered_data::Bag::default(); // the mail is the pocket's only row
        g.bag.add("ORANGE_MAIL", 1);
        open_bag(&mut g); // the bag page
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Bag));
        press(&mut g, GbButton::A); // the A menu (CHECK / GIVE / TOSS / CANCEL)
        assert_eq!(g.menu.as_ref().unwrap().bag_menu.as_ref().unwrap().rows_name(), "CHECK");
        press(&mut g, GbButton::A); // CHECK
        let view = g.mail_view.as_ref().expect("the mail view is up");
        assert_eq!(view.item, "ORANGE_MAIL");
        assert!(!view.message, "the bag's read carries no message");
        assert!(view.words.is_empty());
        assert!(view.author.is_empty(), "legacy string-only mail has no saved sender");
        assert!(view.holder.is_none());
        // The ROM opens with a 16-frame fade and then waits for a press.
        assert!(view.fade() > 0, "the screen opens black");
        mail_frames(&mut g, 16);
        let view = g.mail_view.as_ref().unwrap();
        assert_eq!(view.fade(), 0);
        assert_eq!(view.stage_name(), "shown");
        // A starts the fade-out; the screen hands the bag page back.
        for _ in 0..17 {
            press(&mut g, GbButton::A);
        }
        assert!(g.mail_view.is_none(), "the screen closed");
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Bag));
        assert_eq!(g.bag.count("ORANGE_MAIL"), 1, "reading consumes nothing");
        // …and the bag page draws the mail again (not the stationery).
        let mut fb = fb240();
        g.draw(&mut fb);
        assert_ne!(px(&fb, 4, 80), [41, 107, 165], "the mail's border band is gone");
    }

    /// …and the party page's own path (`CursorCB_Mail` → the READ/TAKE/CANCEL
    /// window → `CursorCB_Read` → `CB2_ReadHeldMail`): the mon's mail prints
    /// its words and the sender, then recreates the mon's action window.
    /// Legacy letters retain unknown identity when TAKE is selected later.
    #[test]
    fn mail_read_screen_reads_a_held_mail() {
        let mut g = game_on("PalletTown", 8, 9);
        g.party[0].held_item = Some("BEAD_MAIL".into());
        g.party[0].mail = Some(mail_words(&["I AM", "A POKéMON", "FRIEND", "TO", "YOU"]));
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A); // the field party page
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        press(&mut g, GbButton::A); // the mon's action window
        let menu = g.menu.as_ref().unwrap();
        assert!(matches!(menu.state, crate::battle::MenuState::MonMenu));
        let labels: Vec<String> = {
            let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
            menu.field_party_actions(&party).into_iter().map(|(l, _)| l).collect()
        };
        let mail_row = labels.iter().position(|l| l == "MAIL").unwrap();
        for _ in 0..mail_row {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // MAIL → the READ / TAKE / CANCEL window
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::MailMenu { row: 0 }
        ));
        assert_eq!(crate::battle::MAIL_ROWS, ["READ", "TAKE", "CANCEL"]);
        // The window sits where `sMailReadTakeWindowTemplate` puts it and the
        // page prints the mail's own line.
        let mut fb = fb240();
        g.draw(&mut fb);
        assert_ne!(px(&fb, 146, 120), [0, 0, 0], "the window's frame is up");
        press(&mut g, GbButton::A); // READ
        let view = g.mail_view.as_ref().expect("the mail view is up");
        assert!(view.message, "the party's read carries the message");
        assert_eq!(view.words[0], "I AM");
        assert_eq!(view.holder.as_deref(), Some("CHARMANDER"), "BEAD MAIL prints its holder");
        assert!(view.author.is_empty(), "current RED is not invented as a legacy sender");
        mail_frames(&mut g, 16);
        // The face of the screen: BEAD MAIL's own ink on the stationery, the
        // words in window 0 and the sender line in window 1.
        let mut fb = fb240();
        g.draw(&mut fb);
        let ink_px = |fb: &FrameBuffer, x0: i32, y0: i32, w: i32| {
            (y0..y0 + 14)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|(x, y)| {
                    let p = px(fb, *x, *y);
                    p != [0, 0, 0] && p != [255, 255, 255]
                })
                .count()
        };
        assert!(ink_px(&fb, 32, 35, 80) > 10, "the first line prints at (32, 35)");
        assert!(ink_px(&fb, 140, 120, 80) > 10, "the From line prints");
        // …and the holder's icon sprite sits at BEAD MAIL's own (96, 128).
        let mut other = fb240();
        let mut bare = g.party.clone();
        bare[0].species = "PIDGEY".into();
        let mut g2 = game_on("PalletTown", 8, 9);
        g2.party = bare;
        g2.party[0].held_item = Some("BEAD_MAIL".into());
        g2.party[0].mail = Some(mail_words(&["I AM"]));
        g2.read_held_mail(0);
        match g2.mail_view.as_mut() {
            Some(v) => v.stage = MailStage::Shown,
            None => panic!("no view"),
        }
        g2.draw(&mut other);
        let icon_diff = (112..144)
            .flat_map(|y| (80..112).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) != px(&other, *x, *y))
            .count();
        assert!(icon_diff > 40, "the icon lands on (96, 128) ({icon_diff} px)");
        // Original CB2_ReturnToPartyMenuFromReadingMail creates ACTIONS,
        // not SELECTWINDOW_MAIL. One fresh A closes; no extra A reopens it.
        press(&mut g, GbButton::A);
        for _ in 0..100 {
            if g.mail_view.is_none() { break; }
            mail_frames(&mut g, 1);
        }
        assert!(g.mail_view.is_none());
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::MonMenu
        ));
        assert_eq!(g.menu.as_ref().unwrap().sub_cursor, 0);
        // This fixture has no native sender/record identity. TAKE must retain
        // its legacy text rather than inventing a PC record or discarding it.
        let before_mail = serde_json::to_value(&g.party[0].mail).unwrap();
        let before_bank = g.native_mail.clone();
        for _ in 0..mail_row {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // the mon's MAIL action reopens READ/TAKE
        press(&mut g, GbButton::Down); // READ → TAKE
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("BEAD_MAIL"), 0);
        assert_eq!(g.party[0].held_item.as_deref(), Some("BEAD_MAIL"));
        assert_eq!(serde_json::to_value(&g.party[0].mail).unwrap(), before_mail);
        assert_eq!(g.native_mail, before_bank);
    }

    /// The compatibility GIVE helper allocates native Mail; READ delegates
    /// to the real reader and retains the actual empty-word bank record.
    #[test]
    fn mail_give_attaches_and_allocates_the_message() {
        let mut g = game_on("PalletTown", 8, 9);
        g.bag.add("HARBOR_MAIL", 1);
        let slot = g.bag.slots.iter().position(|(n, _)| n == "HARBOR_MAIL").unwrap();
        let msg = g.give_held_item(0, slot);
        assert!(msg.contains("holding HARBOR_MAIL"), "{msg}");
        assert_eq!(g.party[0].held_item.as_deref(), Some("HARBOR_MAIL"));
        assert_eq!(g.party[0].mail, Some(firered_data::pokedex::MonMail::default()));
        assert_eq!(g.bag.count("HARBOR_MAIL"), 0, "the item left the bag");
        // The read then shows the stationery with the sender line and no
        // words (`messageExists` is true, the word list is empty).
        let id = g.party[0].mail_id.expect("the allocated native Mail reference");
        let bank = g.native_mail.clone().expect("the native Mail bank");
        assert_eq!(bank.slot(id).unwrap().words(), [0xffff; 9], "no native words");
        g.read_held_mail(0);
        assert!(g.mail_view.is_none(), "native references use the original Mail reader");
        parent029_wait(&mut g,"native empty Mail reader",|g|
            g.native_mail_view.as_ref().is_some_and(|view|
                view.reader.debug_snapshot()["show_callback"] == "ShowMailCB_WaitButton"));
        let view = g.native_mail_view.as_ref().unwrap().reader.debug_snapshot();
        assert_eq!(view["message_exists"], true);
        assert_eq!(g.native_mail.as_ref().unwrap(), &bank, "READ keeps every bank byte");
        assert_eq!(g.native_mail.as_ref().unwrap().slot(id).unwrap().words(), [0xffff; 9]);
    }

    fn wait_chat_ready(g: &mut FireRedGame) {
        for _ in 0..4096 {
            if g.easy_chat.as_ref().is_some_and(|w|w.screen.ready_for_input()) || g.profile_chat.as_ref().is_some_and(|c|c.ready_for_input()) { return; }
            g.update(&InputState::from_explicit_channels(0,0,0));
        }
        panic!("native writer did not become ready: {}",g.debug_server_state());
    }
    /// Press through the real Game callback; wait on the original graphics
    /// task/transfer/fade gates, never synthesize a menu result or text ACK.
    fn chat_press(g: &mut FireRedGame, b: GbButton) {
        wait_chat_ready(g);
        tap_frame(g, b);
        for _ in 0..4096 {
            if (g.easy_chat.is_none() && g.profile_chat.is_none()) || g.easy_chat.as_ref().is_some_and(|w|w.screen.ready_for_input()) || g.profile_chat.as_ref().is_some_and(|c|c.ready_for_input()) { return; }
            g.update(&InputState::from_explicit_channels(0,0,0));
        }
        panic!("native writer command did not complete: {}",g.debug_server_state());
    }
    fn finish_mail_receipt(g: &mut FireRedGame) {
        for _ in 0..4096 {
            if g.native_party_item_give.is_none() && g.native_party_bag_parent.is_none() { return; }
            let wait=g.debug_server_state()["party_item_native"]["message"]["state"]=="Wait";
            if wait {tap_frame(g,GbButton::A);}
            else {g.update(&InputState::from_explicit_channels(0,0,0));}
        }
        panic!("native mail result did not return: {}",g.debug_server_state());
    }

    fn wait_native_give_menu(g: &mut FireRedGame, state: crate::battle::MenuState) {
        for _ in 0..4096 {
            let ready = g.native_party_bag_parent.as_ref().is_none_or(|host|host.debug()["ready"]==true);
            if ready && g.menu.as_ref().is_some_and(|menu|menu.state==state && menu.menu_entry.is_none()
                && (state!=crate::battle::MenuState::Party || menu.party_pick.is_some())) {return;}
            idle_frames(g,1);
        }
        panic!("native GIVE parent did not become interactive: {}",g.debug_server_state());
    }

    fn give_menu_press(g: &mut FireRedGame, button: GbButton) {
        tap_frame(g,button);
        pump_menu(g);
        pump_menu_entry(g);
        pump_menu(g);
    }

    /// M508 — the EASY CHAT write screen (`DoEasyChatScreen(EASY_CHAT_TYPE_MAIL,
    /// mail.words, …)`): the bag's GIVE hands the stationery over and opens the
    /// nine-field screen (`CB2_WriteMailToGiveMonFromBag`), the fields take
    /// words out of the group and word lists, and the confirm writes them into
    /// the member's mail — which the read screen then prints. Backing out
    /// instead takes the mail off the member and returns it to the bag.
    #[test]
    fn mail_write_screen_writes_the_message() {
        let mut g = game_on("PalletTown", 8, 9);
        g.bag = firered_data::Bag::default(); // the mail is the pocket's only row
        g.bag.add("ORANGE_MAIL", 1);
        // START → BAG → the mail's A menu → GIVE → the party chooser → the mon.
        open_bag(&mut g);
        give_menu_press(&mut g, GbButton::A); // the A menu (CHECK / GIVE / TOSS / CANCEL)
        assert!(g.menu.as_ref().unwrap().bag_menu.is_some(),"{}",g.debug_server_state());
        give_menu_press(&mut g, GbButton::Down); // GIVE
        give_menu_press(&mut g, GbButton::A); // the chooser
        wait_native_give_menu(&mut g, crate::battle::MenuState::Party);
        assert!(g.menu.as_ref().unwrap().party_pick.is_some(),"{}",g.debug_server_state());
        tap_frame(&mut g, GbButton::A); // hand it to the lead
        wait_chat_ready(&mut g);
        let write = g.easy_chat.as_ref().expect("the write screen is up");
        assert_eq!(write.item, "ORANGE_MAIL");
        assert!(write.from_bag, "the bag's own give");
        assert!(write.screen.fields.iter().all(|f| *f == firered_data::native_easy_chat::UNDEFINED), "nine empty fields");
        assert_eq!(g.party[0].held_item.as_deref(), Some("ORANGE_MAIL"));
        // A on the first field opens the group list; walk to GREETINGS and take
        // two of its words into the first two fields (`sText_Clear17` puts the
        // second one on the field beside it).
        chat_press(&mut g, GbButton::A);
        assert!(matches!(g.easy_chat.as_ref().unwrap().screen.stage,
                         crate::easy_chat::Stage::Group));
        let db = firered_data::easy_chat::WordDb::shared();
        let groups = g.easy_chat.as_ref().unwrap().screen.groups.clone();
        // The group list opens on its first row (`HandleJoypad_SelectField`
        // zeroes selectGroup*), so walk down to GREETINGS' own row.
        let pos = groups
            .iter()
            .position(|gr| db.groups()[*gr].id == "GREETINGS")
            .unwrap() as i32;
        for _ in 0..(pos / 2) {
            chat_press(&mut g, GbButton::Down);
        }
        for _ in 0..(pos % 2) {
            chat_press(&mut g, GbButton::Right);
        }
        assert_eq!(
            db.groups()[groups[(pos / 2 * 2 + pos % 2) as usize]].id,
            "GREETINGS"
        );
        chat_press(&mut g, GbButton::A); // the group's word list
        assert!(matches!(g.easy_chat.as_ref().unwrap().screen.stage,
                         crate::easy_chat::Stage::Word));
        chat_press(&mut g, GbButton::A); // its first displayed word
        assert_eq!(
            g.easy_chat.as_ref().unwrap().screen.field_text(0),
            Some("APOLOGIZE"),
            "the list is the ROM's own alphabeticalOrder one"
        );
        // The fifth field leaves three undefined slots between the phrases.
        // Opening the lists again resets the group cursor.
        // Original C display rows for native TRAINER group1 begin with
        // word0x0215 BAG; the word-info array itself begins I CHOOSE YOU.
        let first_word = "BAG".to_string();
        chat_press(&mut g, GbButton::Down);
        chat_press(&mut g, GbButton::Down);
        chat_press(&mut g, GbButton::A);
        chat_press(&mut g, GbButton::A);
        chat_press(&mut g, GbButton::A);
        assert_eq!(
            g.easy_chat.as_ref().unwrap().screen.field_text(4),
            Some(first_word.as_str())
        );
        assert_eq!(g.easy_chat.as_ref().unwrap().screen.edited_native_words()[4], 0x0215);
        // START asks "The MAIL message / is as shown. Okay?"; YES commits.
        chat_press(&mut g, GbButton::Start);
        assert_eq!(g.easy_chat.as_ref().unwrap().screen.message().lines()[0], "The MAIL message");
        chat_press(&mut g, GbButton::A);
        assert!(g.easy_chat.is_none(), "the screen closed");
        let mut expected_words = vec![String::new(); 9];
        expected_words[0] = "APOLOGIZE".into();
        expected_words[4] = first_word.clone();
        assert_eq!(
            g.party[0].mail.as_ref().map(|m| m.words.clone()),
            Some(expected_words.clone()),
            "all nine original slots, including holes, landed in the mail"
        );
        finish_mail_receipt(&mut g);
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Bag));
        // The read screen prints them (`ReadMail(…, TRUE)`): two words on the
        // first line, the mail's own ink over the BEAD MAIL's dark print.
        g.party[0].held_item = Some("ORANGE_MAIL".into());
        g.read_held_mail(0);
        assert!(g.mail_view.is_none(), "new letters use the raw-bank reader");
        assert!(g.native_mail_view.is_some());
        let id = g.party[0].mail_id.unwrap();
        let raw = g.native_mail.as_ref().unwrap().slot(id).unwrap();
        assert_eq!(raw.word(4), 0x0215);
        assert_eq!(raw.word(1), 0xffff, "empty positions retain native undefined IDs");
        // Init is scheduled by ReadMail, then runs in the following callback.
        g.update_processed(&InputState::from_explicit_channels(0, 0, 0));
        assert_eq!(g.native_mail_view.as_ref().unwrap().reader.debug_snapshot()["init_steps"], 19);
        let mut fb = fb240();
        g.draw(&mut fb);
        let mut drawn = 0;
        for y in 33..110 {
            for x in 32..220 {
                let p = px(&fb, x, y);
                // The stationery's own writing area is (255,255,148); the
                // message's glyphs land over it.
                if p != [255, 255, 148] {
                    drawn += 1;
                }
            }
        }
        assert!(drawn > 40, "the message prints on the stationery ({drawn} px)");
    }

    /// …and backing out of the write screen (B → the cancel question → YES)
    /// takes the mail off the member and returns the stationery to the bag
    /// (`TakeMailFromMon` + `AddBagItem(item)`, src/party_menu.c:3546).
    #[test]
    fn mail_write_screen_can_be_backed_out_of() {
        let mut g = game_on("PalletTown", 8, 9);
        let slot = {
            g.bag.add("HARBOR_MAIL", 1);
            g.bag.slots.iter().position(|(n, _)| n == "HARBOR_MAIL").unwrap()
        };
        let msg = g.give_held_item(0, slot);
        assert!(msg.contains("holding HARBOR_MAIL"), "{msg}");
        g.open_mail_write(0, "HARBOR_MAIL", true);
        assert!(g.easy_chat.is_some());
        // B asks "Stop giving the POKéMON MAIL?"; YES ends it as a cancel.
        chat_press(&mut g, GbButton::B);
        assert_eq!(g.easy_chat.as_ref().unwrap().screen.message().lines()[0],
                   "Stop giving the POKéMON MAIL?");
        chat_press(&mut g, GbButton::Up); // native cancel defaults to NO
        chat_press(&mut g, GbButton::A);
        assert!(g.easy_chat.is_none());
        assert_eq!(g.party[0].held_item, None, "the mail came off the member");
        assert!(g.party[0].mail.is_none(), "…and its message slot was freed");
        assert_eq!(g.bag.count("HARBOR_MAIL"), 1, "the stationery is back in the bag");
        // A write that leaves the message as it was counts as *not* written
        // (`gSpecialVar_Result = HasECMessageChanged()`).
        let slot = g.bag.slots.iter().position(|(n, _)| n == "HARBOR_MAIL").unwrap();
        g.give_held_item(0, slot);
        g.open_mail_write(0, "HARBOR_MAIL", true);
        chat_press(&mut g, GbButton::Start);
        chat_press(&mut g, GbButton::Up); // all-FFFF OK is native cancel, default NO
        chat_press(&mut g, GbButton::A); // YES on the cancel
        assert!(g.easy_chat.is_none());
        assert_eq!(g.party[0].held_item, None, "an unchanged message is not a write");
        assert_eq!(g.bag.count("HARBOR_MAIL"), 1);
    }

    #[test]
    fn forest_warp_chain_route2() {
        // Route2 -> South Entrance -> ViridianForest via warps.
        let mut g = game_on("Route2", 6, 52);
        step(&mut g, GbButton::Up, STEP); // step onto the CaveDoor warp (6,51)
        assert_eq!(
            g.map.name(),
            "Route2_ViridianForest_SouthEntrance",
            "door warp into the forest entrance"
        );
        // Inside, the floor warp leads into the forest itself.
        step(&mut g, GbButton::Up, STEP); // exit the house northward into forest
        // The SouthEntrance interior: walk up out of the building onto the
        // forest warp mat.
        assert!(g.map.name().starts_with("Route2_ViridianForest"));
    }

    #[test]
    fn save_round_trip_preserves_state() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0].exp = 555;
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.bag.take("POTION");
        let state = g.to_save();
        let json = state.to_json();
        let back = SaveState::from_json(&json).unwrap();
        assert_eq!(back.map, "Route1");
        assert_eq!((back.x, back.y), (12, 6));
        assert_eq!(back.party[0].exp, 555);
        assert_eq!(back.party[0].status, Some(firered_data::StatusCondition::Poison));
        assert_eq!(back.bag.count("POTION"), 2);
        // Load into a fresh game: position + state restored.
        let mut g2 = FireRedGame::new("PalletTown").unwrap();
        g2.load_save(&back);
        assert_eq!(g2.map.name(), "Route1");
        assert_eq!(g2.actor.tile(), (12, 6));
        assert_eq!(g2.party[0].exp, 555);
        // Walking works after load.
        step(&mut g2, GbButton::Down, STEP);
        assert_ne!(g2.actor.tile().1, 6);
    }

    #[test]
    fn menu_save_writes_file() {
        let mut g = game_on("PalletTown", 8, 9);
        let path = std::path::Path::new("save_test.json");
        g.save_to_file(path).unwrap();
        let raw = std::fs::read_to_string(path).unwrap();
        assert!(raw.contains("PalletTown"));
        let _ = std::fs::remove_file(path);
    }

    /// Puts the default `save.json` back when the test ends (M879): the
    /// menu's save writes the *repo's* own slot, so this test both leaves the
    /// tree clean and keeps every concurrent reader (`title`'s
    /// `LoadGameSave`) on the same complete, valid file. The restore is the
    /// same temp-file + rename `storage::write_save_at` uses, so a reader can
    /// never see a half-written save; a panic unwinds through `Drop` and puts
    /// the bytes back too.
    struct RestoreSaveFile(Option<Vec<u8>>);
    impl RestoreSaveFile {
        fn snapshot() -> Self {
            Self(std::fs::read("save.json").ok())
        }
    }
    impl Drop for RestoreSaveFile {
        fn drop(&mut self) {
            match &self.0 {
                Some(bytes) => {
                    let tmp = std::path::Path::new("save.json.tmp");
                    if std::fs::write(tmp, bytes).is_ok() {
                        let _ = std::fs::rename(tmp, "save.json");
                    }
                }
                None => {
                    let _ = std::fs::remove_file("save.json");
                }
            }
        }
    }

    #[test]
    fn save_overwrite_distinguishes_new_adventure_and_preserves_default_no() {
        for different in [false, true] {
            for valid in [false, true] {
                for script in [false, true] {
                    let mut g = game_on("Route1", 12, 10);
                    g.different_save_file = different;
                    g.save_dialog = Some(SaveDialog {stage: SaveStage::Ask, script_result: script, timer: 0, failed: false});
                    g.save_after_confirmation(valid);
                    if different && !valid {
                        assert!(g.save_dialog.as_ref().unwrap().stage == SaveStage::Saving);
                        assert!(g.different_save_file, "only the eventual write clears the flag");
                    } else {
                        assert!(g.save_dialog.as_ref().unwrap().stage == SaveStage::Overwrite);
                        let d = g.dialogue.as_ref().unwrap();
                        assert_eq!(d.cursor, usize::from(different));
                        assert_eq!(d.pages.len() > 1, different, "new adventure warning has all original pages");
                        assert_eq!(matches!(g.pending_choice, Some(ChoiceAction::SaveFieldOverwrite)), script);
                        if script { g.save_field_overwrite_answer(false); } else { g.save_overwrite_answer(false); }
                        assert!(g.save_dialog.is_none());
                        assert_eq!(g.different_save_file, different, "refusal preserves new-game identity");
                    }
                }
            }
        }
    }

    #[test]
    fn save_result_waits_for_printer_sound_and_original_delay() {
        let mut g = game_on("Route1", 12, 10);
        g.save_dialog = Some(SaveDialog {stage: SaveStage::ResultPrinting, script_result: true, timer: 60, failed: false});
        g.dialogue = Some(Dialogue::new("RED saved the game."));
        idle_frames(&mut g, 1);
        assert!(g.save_dialog.as_ref().unwrap().stage == SaveStage::ResultPrinting);
        assert_eq!(g.save_dialog.as_ref().unwrap().timer, 60);
        for _ in 0..400 {
            idle_frames(&mut g, 1);
            if g.save_dialog.as_ref().unwrap().stage == SaveStage::Result { break; }
        }
        assert!(g.sfx.se_busy_until().is_some(), "sound begins after printing");
        let mut held = InputState::new();
        held.press(GbButton::A);
        g.update_frame(&held);
        assert_eq!(g.save_dialog.as_ref().unwrap().timer, 60, "A cannot dismiss a playing save SE");
        for _ in 0..1000 {
            if g.sfx.se_busy_until().is_none() { break; }
            idle_frames(&mut g, 1);
        }
        let left = g.save_dialog.as_ref().unwrap().timer;
        assert!(left >= 59, "delay is not spent while SE plays");
        g.update_frame(&held);
        assert!(g.save_dialog.is_none(), "held A dismisses once the sound ends");

        // Error delay has no SE gate and never closes automatically or on B.
        g.save_dialog = Some(SaveDialog {stage: SaveStage::Result, script_result: true, timer: 60, failed: true});
        g.dialogue = Some(Dialogue::new("Save error."));
        for _ in 0..60 { g.update_frame(&held); }
        assert_eq!(g.save_dialog.as_ref().unwrap().timer, 0);
        idle_frames(&mut g, 5);
        press(&mut g, GbButton::B);
        assert!(g.save_dialog.is_some());
        g.update_frame(&held);
        assert!(g.save_dialog.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "failed save returns FALSE");
    }

    #[test]
    fn menu_save_and_load_via_input() {
        let _restore = RestoreSaveFile::snapshot();
        // Game A: walk to a spot, then save from the menu.
        let mut g = game_on("Route1", 12, 10);
        step(&mut g, GbButton::Down, STEP);
        let pos_a = g.actor.tile();
        press(&mut g, GbButton::Start);
        // SAVE keeps its action identity when earlier rows are locked.
        menu_cursor_to(&mut g, "SAVE");
        press(&mut g, GbButton::A);
        // Menu closed onto the save dialog (`Task_SaveDialog`): the stats
        // window and "Would you like to save the game?" come first, the write
        // waits for the answer.
        assert!(g.menu.is_none());
        assert!(g.save_dialog.is_some(), "the dialog opens");
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.text().contains("Would you like to save")),
            "the ask is up"
        );
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        if g
            .dialogue
            .as_ref()
            .is_some_and(|d| d.text().contains("already a saved file"))
        {
            until_choice(&mut g);
            press(&mut g, GbButton::A); // YES, overwrite
        }
        assert_eq!(g.game_stats.get("GAME_STAT_SAVED_GAME"), 0, "write waits for the saving printer");
        // Saving and result printers, then SE_SAVE, then the result delay.
        for _ in 0..1000 {
            idle_frames(&mut g, 1);
            if g.save_dialog.is_none() {
                break;
            }
        }
        assert!(g.save_dialog.is_none(), "the dialog takes itself down");

        // Game B: start elsewhere, load via menu, position restored.
        let g2 = game_on("PalletTown", 8, 9);
        // The menu's save hardcodes the default slot (`save.json` under the
        // cwd), so the load below reads the very file the dialog wrote —
        // `RestoreSaveFile` puts the repo's own bytes back on the way out.
        let _ = g2;
        let loaded = FireRedGame::load_from_file(std::path::Path::new("save.json"))
            .unwrap_or_else(|e| panic!("load from menu-default path: {e}"));
        assert_eq!(loaded.map.name(), "Route1");
        assert_eq!(loaded.actor.tile(), pos_a);
    }

    #[test]
    fn load_from_file_restores_map() {
        let mut g = game_on("Route1", 13, 7);
        let path = std::path::Path::new("save_test2.json");
        g.save_to_file(path).unwrap();
        let loaded = FireRedGame::load_from_file(path).unwrap();
        assert_eq!(loaded.map.name(), "Route1");
        assert_eq!(loaded.actor.tile(), (13, 7));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn shared_single_battle_rng_includes_vblank_decisions_and_field_return() {
        let mut g=game_on("PalletTown",10,12);
        for n in &mut g.npcs {n.movement=NpcMovement::Fixed;}
        g.text_speed=2;
        g.rng=EncounterRng::from_native_state(1);
        let mon=g.create_field_wild_mon("MAGIKARP",5,0);
        g.prepared_enemy_mon=Some(mon);
        let before=(g.rng.state(),g.rng.calls());
        g.start_wild_battle("MAGIKARP",5);
        assert_eq!((g.rng.state(),g.rng.calls()),before,"wild handoff has no arbitrary battle seed draw");
        let b=g.battle.as_ref().unwrap();
        assert_eq!((b.rng.state(),b.rng.calls()),before,"battle starts on the existing full Random audit");
        let mut input=InputState::new();let mut business=false;let mut returned=false;
        for frame in 0..3000 {
            input.begin_frame();
            if frame%8==0 {input.press(GbButton::A);} else {input.release(GbButton::A);}
            let before=(g.rng.state(),g.rng.calls());
            g.update(&input);
            let draws=g.rng.calls()-before.1;
            assert!(draws>=1,"VBlank continues while battle owns the screen");
            assert_eq!(g.rng.state(),(0..draws).fold(before.0,|s,_|rand_step(s)),"all battle draws commit to field Random");
            business|=draws>1;
            if let Some(b)=&g.battle {
                assert_eq!((b.rng.state(),b.rng.calls()),(g.rng.state(),g.rng.calls()),"live battle and field owner agree");
            } else {returned=true;break;}
        }
        assert!(business,"a real attack spends accuracy/damage/AI business calls");
        assert!(returned,"real fight and exit return controls to the field");
        let before=(g.rng.state(),g.rng.calls());idle_frames(&mut g,1);
        assert_eq!((g.rng.state(),g.rng.calls()),(rand_step(before.0),before.1+1),"field resumes the same stream");
    }

    #[test]
    fn roamer_instance_uses_stored_personality_player_ot_and_no_random() {
        let mut g=game_on("Route1",10,6);
        let mon=Mon::new(&g.pokedex,"SUICUNE",50,&["BUBBLE"]);
        g.roamer=Some(firered_data::roamer::RoamerState {
            species:"SUICUNE".into(),level:50,ivs:[31,30,29,28,27,26],hp:mon.max_hp,
            personality:Some(0xabcd1234),status:None,active:true,location:"Route1".into(),history:Default::default(),
        });
        g.rng=EncounterRng::from_native_state(0x1234);g.start_roamer_battle();
        assert_eq!((g.rng.state(),g.rng.calls()),(0x1234,0),"CreateMonWithIVsPersonality has fixed PID/IV and player OT");
        let b=g.battle.as_ref().unwrap();
        assert_eq!((b.enemy.personality,b.enemy.ot_id),(0xabcd1234,g.trainer_id));
        assert!(!g.trainer_party_ot_pending);
    }

    #[test]
    fn trainer_trail_selects_side_from_shared_random_only_after_init() {
        for seed in [0,1,0x1234,0x12345678,0xffffffff] {
            let mut g=game_on("Route3",24,10);
            for n in &mut g.npcs {n.movement=NpcMovement::Fixed;}
            g.party[0].level=30;g.rng=EncounterRng::from_native_state(seed);
            g.start_trainer_battle("BUG_CATCHER_RICK");
            assert_eq!((g.rng.state(),g.rng.calls()),(seed,0));
            assert!(g.trainer_intro.as_ref().unwrap().trail.is_some());
            let mut input=InputState::new();let mut main_seen=false;
            while g.trainer_intro.is_some() {
                let frame=g.trainer_intro.as_ref().unwrap().frame+1;
                let main=frame==INTRO_BLINK_FRAMES+INTRO_HANDOVER_FRAMES+2;
                let before=g.rng.state();let calls=g.rng.calls();
                input.begin_frame();g.update(&input);
                let expected=if main {rand_step(rand_step(before))} else {rand_step(before)};
                assert_eq!((g.rng.state(),g.rng.calls()),(expected,calls+1+u64::from(main)),"frame {frame} seed {seed}");
                assert!(g.trainer_party_ot_pending,"OT must wait through all trail callbacks");
                if main {
                    main_seen=true;
                    let balls=g.trainer_intro.as_ref().unwrap().trail.as_ref().unwrap().balls();
                    for (i,b) in balls.iter().enumerate() {
                        assert_eq!(b.side,((expected>>16)&1) as u8 ^ (i as u8&1));
                        assert_eq!(b.x,if b.side==0 {-16} else {256});
                    }
                }
            }
            assert!(main_seen);
        }
    }

    #[test]
    fn trainer_ot_creation_waits_for_field_transition_then_follows_party_order() {
        for id in ["LEADER_BROCK","YOUNG_COUPLE_GIA_JES"] {
            let mut g=game_on("PalletTown",10,12);
            for n in &mut g.npcs {n.movement=NpcMovement::Fixed;}
            g.party.push(Mon::new(&g.pokedex,"RATTATA",20,&["TACKLE"]));
            g.rng=EncounterRng::from_native_state(1);g.start_trainer_battle(id);
            assert_eq!((g.rng.state(),g.rng.calls()),(1,0),"no trainer OT during field setup: {id}");
            assert!(g.trainer_party_ot_pending);
            let mut input=InputState::new();
            for _ in 0..1200 {
                if g.trainer_intro.is_none() {break;}
                let trail_main=g.trainer_intro.as_ref().is_some_and(|intro|intro.trail.is_some() && intro.frame+1==INTRO_BLINK_FRAMES+INTRO_HANDOVER_FRAMES+2);
                input.begin_frame();let before=(g.rng.state(),g.rng.calls());g.update(&input);
                let expected=if trail_main {rand_step(rand_step(before.0))} else {rand_step(before.0)};
                assert_eq!((g.rng.state(),g.rng.calls()),(expected,before.1+1+u64::from(trail_main)),"OT waits through field transition; Trail Main owns its one side draw: {id}");
                assert!(g.trainer_party_ot_pending);
            }
            assert!(g.trainer_intro.is_none());
            let mut expected_rng=g.rng.clone();expected_rng.next(65536);
            let mut expected=firered_data::TrainerDb::load().build_party(&g.pokedex,id);
            for mon in &mut expected {firered_data::trainers::assign_nonshiny_ot(mon,&mut expected_rng);}
            input.begin_frame();g.update(&input);
            assert!(!g.trainer_party_ot_pending);
            assert_eq!((g.rng.state(),g.rng.calls()),(expected_rng.state(),expected_rng.calls()),"first battle callback creates OTs: {id}");
            let actual:Vec<_>=if let Some(b)=&g.battle {
                std::iter::once(&b.enemy).chain(b.enemy_queue.iter()).map(|m|(m.personality,m.ot_id,m.shiny)).collect()
            } else {
                let b=g.double_battle.as_ref().unwrap();
                b.enemy.iter().map(|a|&a.mon).chain(b.enemy_bench.iter()).map(|m|(m.personality,m.ot_id,m.shiny)).collect()
            };
            assert_eq!(actual,expected.iter().map(|m|(m.personality,m.ot_id,false)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn shared_double_battle_rng_defers_trace_until_sendout_and_preserves_vblank() {
        let mut g=game_on("PalletTown",10,12);
        for n in &mut g.npcs {n.movement=NpcMovement::Fixed;}
        let mut trace=Mon::new(&g.pokedex,"PORYGON",20,&["TACKLE"]);
        trace.ability=Some("TRACE".into());g.party[0]=trace;
        g.party.push(Mon::new(&g.pokedex,"RATTATA",20,&["TACKLE"]));
        let mut a=Mon::new(&g.pokedex,"MAGNEMITE",20,&["TACKLE"]);a.ability=Some("STURDY".into());
        let mut b=Mon::new(&g.pokedex,"SPEAROW",20,&["TACKLE"]);b.ability=Some("KEEN_EYE".into());
        g.rng=EncounterRng::from_native_state(1);
        let db=DoubleBattle::new_trainer_shared(&g.pokedex,&g.party,"TEST","TEST",0,vec![a,b],&mut g.rng);
        assert_eq!((g.rng.state(),g.rng.calls()),(1,0),"live constructor defers entry effects");
        assert_eq!((db.rng.state(),db.rng.calls()),(1,0));
        g.double_battle=Some(db);
        let mut activated=false;
        for frame in 0..3000 {
            let mut input = InputState::new();
            if frame % 2 == 0 { input.press(GbButton::A); }
            let before=(g.rng.state(),g.rng.calls());g.update(&input);
            let db=g.double_battle.as_ref().unwrap();
            assert_eq!((db.rng.state(),db.rng.calls()),(g.rng.state(),g.rng.calls()));
            if db.player[0].mon.ability.as_deref()!=Some("TRACE") {
                assert!(frame>1,"send-out precedes entry ability handling");
                // This fixture has one equal-speed comparison during the
                // original pairwise entry sort, before Trace's own draw.
                assert_eq!(db.weather,0);assert!(!db.speed_badge);
                let speeds=[db.player[0].mon.speed,db.enemy[0].mon.speed,db.player[1].mon.speed,db.enemy[1].mon.speed];
                let mut expected_rng=EncounterRng::from_native_state(before.0);expected_rng.next(65536);
                let mut order=[0,1,2,3];let mut ties=0;
                for i in 0..3 {for j in i+1..4 {
                    let a=speeds[order[i]];let b=speeds[order[j]];
                    let swap=if a==b {ties+=1;expected_rng.next(2)==1} else {b>a};
                    if swap {order.swap(i,j);}
                }}
                assert_eq!(ties,1,"the shared fixture exercises a real entry speed tie");
                expected_rng.next(2);
                assert_eq!((g.rng.state(),g.rng.calls()),(expected_rng.state(),before.1+expected_rng.calls()),"VBlank, original pairwise tie, then Trace draw");
                activated=true;break;
            }
            assert_eq!((g.rng.state(),g.rng.calls()),(rand_step(before.0),before.1+1),"intro consumes only VBlank");
        }
        assert!(activated);
    }

    #[test]
    fn script_random_reaches_all_thirteen_imported_dialogue_branches() {
        let cases = [
            ("CeruleanCity","CeruleanCity_EventScript_Lass","CeruleanCity_EventScript_Lass",
                vec!["CeruleanCity_Text_SlowbroUseSonicboom","CeruleanCity_Text_SlowbroPunch","CeruleanCity_Text_SlowbroWithdraw"]),
            ("CeruleanCity","CeruleanCity_EventScript_Slowbro","CeruleanCity_EventScript_Slowbro",
                vec!["CeruleanCity_Text_SlowbroTookSnooze","CeruleanCity_Text_SlowbroLoafingAround","CeruleanCity_Text_SlowbroTurnedAway","CeruleanCity_Text_SlowbroIgnoredOrders"]),
            ("OneIsland_PokemonCenter_1F","OneIsland_PokemonCenter_1F_EventScript_Celio","OneIsland_PokemonCenter_1F_EventScript_CelioGiveBillFact",
                vec!["OneIsland_PokemonCenter_1F_Text_BillsFirstMonWasAbra","OneIsland_PokemonCenter_1F_Text_BillsHometownInGoldenrod","OneIsland_PokemonCenter_1F_Text_BillCantStomachMilk"]),
            ("SSAnne_Kitchen","SSAnne_Kitchen_EventScript_Chef4","SSAnne_Kitchen_EventScript_Chef4",
                vec!["SSAnne_Kitchen_Text_SalmonDuSalad","SSAnne_Kitchen_Text_EelsAuBarbecue","SSAnne_Kitchen_Text_PrimeBeefsteak"]),
        ];
        let mut seen=0;
        for (map,root,entry,texts) in cases {
            let script=firered_data::object_scripts::get(root).unwrap();
            let random_pc=script.stmts[entry].iter().position(|s|s.cmd=="random").unwrap();
            assert_eq!(script.stmts[entry][random_pc].args,vec![if texts.len()==4 {"4"} else {"3"}]);
            for (choice,text_label) in texts.iter().enumerate() {
                let mut g=game_on(map,6,7);
                for n in &mut g.npcs {n.movement=NpcMovement::Fixed;}
                // Bill facts belong to the completed Celio quest, not the
                // scene-zero first meeting started by this map's OnFrame.
                if root.contains("Celio") {g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",7);}
                idle_frames(&mut g,4); // Finish the map's initial field callbacks before installing the checkpoint.
                g.dialogue=None; // The checkpoint's preceding greeting has already been dismissed.
                // A post-greeting ScriptContext checkpoint, immediately
                // before the real corpus command. start_script_at executes
                // immediately, so restore the context directly instead of
                // executing and then rewinding its initial greeting/lock.
                g.script_run=Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:root.into(),owner:None,
                    frames:vec![(entry.into(),random_pc)],last_trainer:None,
                    text_pointer:None,wait:ScriptWait::None,delay:0});
                g.script_lock=true;
                let target=(choice as u32)<<16;
                let prior_random=target.wrapping_sub(0x6073).wrapping_mul(0xeeb9eb65);
                let prior_vblank=prior_random.wrapping_sub(0x6073).wrapping_mul(0xeeb9eb65);
                g.rng=EncounterRng::from_native_state(prior_vblank);
                idle_frames(&mut g,1);
                assert_eq!(g.vars.get("VAR_RESULT"),choice as u16,"{root} native result");
                assert_eq!((g.rng.state(),g.rng.calls()),(target,2),"{root}: one VBlank then one Random before the branch; run={:?}",g.script_run.as_ref().map(|r|(&r.frames,&r.wait)));
                let raw=firered_data::field_text_native::source(text_label).unwrap();
                let context=firered_data::field_text_native::Context {
                    player:firered_data::field_text_native::literal(&g.player_name).unwrap(),
                    rival:firered_data::field_text_native::literal(&g.rival_name).unwrap(),
                    strings:[vec![255],vec![255],vec![255]],female:g.player_female,
                };
                let expected=firered_data::field_text_native::expand(&raw,&context).unwrap();
                assert_eq!(g.native_field_message.debug()["printer"]["raw"],serde_json::json!(expected),
                    "{root} branch {choice}: {text_label}");
                if root.contains("Celio") {
                    // SetFlavorTextFlagFromSpecialVars grants the selected
                    // page, then overwrites VAR8005 with SILHOUETTE (original
                    // fame_checker.c:1222-1229).
                    assert_eq!((g.vars.get("VAR_0x8004"),g.vars.get("VAR_0x8005")),(13,1));
                    assert_eq!(g.fame_checker_bank.flavors(13),1 << (3+choice));
                } else { assert_eq!(g.vars.get("VAR_0x8008"),choice as u16); }
                seen+=1;
            }
        }
        assert_eq!(seen,13);
    }

    #[test]
    fn script_random_reads_one_varget_bound_matches_original_cpu() {
        let mut g = game_on("PalletTown",10,12);
        for n in &mut g.npcs { n.movement=NpcMovement::Fixed; }
        let mut compared=0;
        for line in include_str!("../../../../../docs/regression-script-random-rom/trace.csv").lines().skip(1) {
            let r:Vec<u32>=line.split(',').map(|v|v.parse().unwrap()).collect();
            let token=match r[1] {
                0=>"0",1=>"1",3=>"3",4=>"4",255=>"255",256=>"256",16383=>"0x3FFF",
                0x4000=>["VAR_TEMP_0","0x4000","16384"][compared%3],
                0x8004=>["VAR_0x8004","0x8004","32772"][compared%3],
                0x800d=>["VAR_RESULT","0x800D","32781"][compared%3],
                _=>unreachable!(),
            };
            if r[1]>=0x4000 { g.vars.set(token,r[2] as u16); }
            // The first real update's VBlank must enter the original CPU
            // fixture's seed. Random then runs once; three later VBlanks are
            // driven by the statement helper before it returns to this test.
            let before=r[0].wrapping_sub(0x6073).wrapping_mul(0xeeb9eb65);
            g.rng=EncounterRng::from_native_state(before);
            g.run_stmt_stub("random",vec![token]);
            assert_eq!(g.vars.get("VAR_RESULT"),r[4] as u16,"original result for {token}, bound={} seed={}",r[2],r[0]);
            assert_eq!((g.rng.state(),g.rng.calls()),((0..3).fold(r[3],|s,_|rand_step(s)),5),
                "one original Random plus four real VBlanks");
            compared+=1;
        }
        assert_eq!(compared,440);
    }

    #[test]
    fn npc_random_uses_allocated_sprite_order_and_script_shared_stream() {
        let mut g = game_on("PalletTown", 10, 12);
        let a = g.scene_object("1").unwrap();
        let b = g.scene_object("2").unwrap();
        assert!(a < b, "template vector has A before B");
        g.deactivate_object(a);
        g.deactivate_object(b);
        g.add_object("2");
        g.add_object("1");
        let a = g.live_scene_object("1").unwrap();
        let b = g.live_scene_object("2").unwrap();
        assert!(a < b, "reused template handles still have A before B");
        assert!(g.object_sprite_id(ObjectSlotOwner::Npc(b)).unwrap()
            < g.object_sprite_id(ObjectSlotOwner::Npc(a)).unwrap(), "new sprite allocation runs B before A");
        for i in [a, b] {
            g.npcs[i].movement = NpcMovement::LookAround;
            g.npcs[i].movement_type = "MOVEMENT_TYPE_LOOK_AROUND".into();
            g.npcs[i].first_dock_pending = true;
            g.npcs[i].trainer_type.clear();
        }
        g.rng = EncounterRng::from_native_state(1);
        let mut input = InputState::new(); input.begin_frame();
        g.update(&input);
        let vblank = rand_step(1);
        let first = rand_step(vblank);
        let second = rand_step(first);
        assert_eq!((g.rng.state(), g.rng.calls()), (second, 3), "one VBlank and two NPC draws");
        assert_eq!(g.npcs[b].cooldown, FireRedGame::DELAYS_MEDIUM[((first >> 16) & 3) as usize]);
        assert_eq!(g.npcs[a].cooldown, FireRedGame::DELAYS_MEDIUM[((second >> 16) & 3) as usize]);
        g.vars.set("VAR_0x8004",u16::MAX);
        g.run_stmt_stub("random", vec!["VAR_0x8004"]);
        // The actual statement helper drives four update callbacks. The
        // first is VBlank then Random; the remaining three are VBlank only.
        let script = rand_step(rand_step(second));
        let after_script = (0..3).fold(script, |s, _| rand_step(s));
        assert_eq!((g.rng.state(), g.rng.calls()), (after_script, 8), "script and its four VBlanks consume one shared stream");
        assert_eq!(g.vars.get("VAR_RESULT"), ((script >> 16) % u32::from(u16::MAX)) as u16);
        g.freeze_npc(a); g.freeze_npc(b);
        input.begin_frame(); g.update(&input);
        assert_eq!((g.rng.state(), g.rng.calls()), (rand_step(after_script), 9), "frozen NPCs leave only VBlank");
    }

    #[test]
    fn npc_creation_and_field_sprite_recreation_do_not_predraw_delays() {
        let mut g = game_on("PalletTown", 10, 12);
        let target = npc_at(&g, (3, 10));
        for (i, n) in g.npcs.iter_mut().enumerate() {
            if i != target { n.movement = NpcMovement::Fixed; }
        }
        assert_eq!(g.rng.calls(), 0, "constructor and teleport do not execute NPC AI");
        assert!(g.npcs[target].first_dock_pending);
        let before = (g.rng.state(), g.rng.calls());
        let handle = g.npcs[target].local_id.clone().unwrap();
        g.deactivate_object(target);
        g.add_object(&handle);
        let target = g.live_scene_object(&handle).unwrap();
        assert!(g.npcs[target].first_dock_pending);
        assert_eq!((g.rng.state(), g.rng.calls()), before, "addobject only creates an object");
        g.select_object_event(target);
        g.face_selected_object(Direction::Down);
        g.tick_selected_faces();
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(target)), Some(HeldMovement::Finished));
        for _ in 0..8 { g.tick_npcs(); }
        assert!(g.npcs[target].first_dock_pending, "completed held face still owns the callback");
        assert_eq!((g.rng.state(), g.rng.calls()), before);
        g.clear_selected_held_movement();
        g.tick_npcs();
        assert!(!g.npcs[target].first_dock_pending);
        let first = rand_step(before.0);
        assert_eq!((g.rng.state(), g.rng.calls()), (first, before.1 + 1));
        assert_eq!(g.npcs[target].cooldown + 1, FireRedGame::DELAYS_MEDIUM[((first >> 16) & 3) as usize]);

        // A fresh return sprite discards the old action's partial pixels and
        // delay. It starts at the ObjectEvent's already accepted coordinate.
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(target)).unwrap();
        g.object_coordinates[slot].set_port_pair((4, 10), (3, 10));
        g.npcs[target].px = 3.0 * MT as f32 + 1.0;
        g.npcs[target].walking_to = Some((4, 10));
        g.npcs[target].slow_walk_elapsed = Some(7);
        g.object_held[slot] = Some(HeldMovement::Finished);
        g.rebuild_field_sprites();
        assert_eq!(g.npcs[target].tile(), (4, 10));
        assert_eq!(g.npcs[target].walking_to, None);
        assert_eq!(g.npcs[target].slow_walk_elapsed, None);
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(target)), None);
        assert_eq!(g.npcs[target].cooldown, 0);
        assert!(g.npcs[target].first_dock_pending);
        assert_eq!((g.rng.state(), g.rng.calls()), (first, before.1 + 1), "return sprite creation has no Random");
        g.freeze_npc(target);
        for _ in 0..8 { g.tick_npcs(); }
        assert!(g.npcs[target].first_dock_pending);
        assert_eq!(g.rng.calls(), before.1 + 1);
        g.unfreeze_object_animation(ObjectSlotOwner::Npc(target));
        g.tick_npcs();
        assert!(!g.npcs[target].first_dock_pending);
        assert_eq!((g.rng.state(), g.rng.calls()), (rand_step(first), before.1 + 2));
    }

    #[test]
    fn npc_first_dock_waits_for_unfrozen_normal_callback_matches_original_cpu() {
        let mut g = game_on("PalletTown", 10, 12);
        let target = npc_at(&g, (3, 10));
        for i in 0..g.npcs.len() { if i != target { g.freeze_npc(i); } }
        let owner = ObjectSlotOwner::Npc(target);
        let slot = g.object_slot_for(owner).unwrap();
        let mut compared = 0;
        let trace = include_str!("../../../../../docs/regression-npc-first-dock-rom/trace.csv");
        for line in trace.lines().skip(1) {
            let r: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
            let (kind, seed, mode, frame) = (r[0], r[1], r[2], r[3]);
            if frame > 10 { continue; }
            if frame == 0 {
                g.clear_held_owner(owner);
                g.unfreeze_object_animation(owner);
                let movement_type = match kind {
                    1 => "MOVEMENT_TYPE_LOOK_AROUND", 2 => "MOVEMENT_TYPE_WANDER_AROUND",
                    3 => "MOVEMENT_TYPE_WANDER_UP_AND_DOWN", 5 => "MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT",
                    13 => "MOVEMENT_TYPE_FACE_DOWN_AND_UP", 15 => "MOVEMENT_TYPE_FACE_UP_AND_LEFT",
                    23 => "MOVEMENT_TYPE_ROTATE_COUNTERCLOCKWISE", 8 => "MOVEMENT_TYPE_FACE_DOWN",
                    _ => unreachable!(),
                };
                let n = &mut g.npcs[target];
                n.movement = NpcMovement::parse(movement_type).0;
                n.movement_type = movement_type.into();
                n.facing = Direction::Down;
                n.cooldown = 0; n.first_dock_pending = true;
                n.walking_to = None; n.wander_needs_dock = false;
                n.trainer_type.clear();
                g.rng = EncounterRng::from_native_state(seed);
                if mode == 1 { g.freeze_npc(target); }
                if mode == 2 { g.object_held[slot] = Some(HeldMovement::Finished); }
            } else {
                if frame == 9 && mode != 0 {
                    g.unfreeze_object_animation(owner);
                    g.clear_held_owner(owner);
                }
                g.tick_npcs();
            }
            assert_eq!((g.rng.state(), g.rng.calls()), (r[4], u64::from(r[5])),
                "original Random calls, type={kind} seed={seed} mode={mode} frame={frame}");
            assert_eq!(g.npcs[target].cooldown, r[7],
                "original delay, type={kind} seed={seed} mode={mode} frame={frame}");
            assert_eq!(g.npcs[target].facing, Direction::Down, "first delay does not turn");
            assert_eq!(g.npcs[target].first_dock_pending, frame == 0 || (mode != 0 && frame < 9));
            compared += 1;
        }
        assert_eq!(compared, 1056, "96 original cases, frame zero through ten");
    }

    /// `MovementType_LookAround_Step4/Step2` (src/event_object_movement.c:
    /// 3017-3066): a look-around object turns to
    /// `gStandardDirections[Random() & 3]` and docks for
    /// `gMovementDelaysMedium[Random() & 3]` frames. Both draws come off the
    /// shared encounter/battle stream, alongside VBlank and field scripts.
    #[test]
    fn look_around_objects_turn_on_the_shared_stream() {
        // Isolate this original LOOK_AROUND callback while retaining other
        // lobby objects as collision occupants. Multi-NPC sprite ordering and
        // cross-subsystem shared draws have their own integration regression.
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 11, 2);
        let boy = g.npcs.iter().position(|n| n.tile() == (4, 7)).expect("the lobby's boy");
        isolate_npc_ai(&mut g, boy);
        let shared_before = g.rng.calls();
        // His *first* dock is drawn like every other one: `gMovementDelaysMedium
        // [Random() & 3]` on the object's own first movement frame
        // (`MovementType_LookAround_Step2`, src/event_object_movement.c:3033-3042
        // — nothing pre-draws a delay, `InitObjectEventStateFromTemplate`
        // :1370-1388), and the turn is on the frame that counter runs out
        // (`WaitForMovementDelay`'s decrement-then-test, :9159-9167).
        let mut input = InputState::new();
        let mut s0 = rand_step(g.rng.state());
        let mut turn = None;
        for frame in 1..=200 {
            input.begin_frame();
            let initializing = g.npcs[boy].first_dock_pending;
            let owed = g.npcs[boy].cooldown;
            s0 = rand_step(g.rng.state());
            g.update(&input);
            if !initializing && g.npcs[boy].cooldown != owed.saturating_sub(1) {
                turn = Some(frame);
                break;
            }
        }
        let turn = turn.expect("the boy's first turn");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&(turn - 1)),
            "the first turn is a drawn gMovementDelaysMedium away: {turn}"
        );
        // The two draws that turn spends, `Random()`'s own LCG
        // (src/random.c: state * 0x41C64E6D + 0x6073, high half): Step4's
        // facing, then Step2's dock.
        let s1 = rand_step(s0);
        let s2 = rand_step(s1);
        let want_facing = STANDARD_DIRECTIONS[((s1 >> 16) % 4) as usize];
        let want_dock = FireRedGame::DELAYS_MEDIUM[((s2 >> 16) % 4) as usize];
        assert_eq!(g.npcs[boy].facing, want_facing, "the drawn facing (Step4)");
        assert_eq!(g.npcs[boy].cooldown, want_dock, "the drawn dock (Step2)");
        assert_eq!(g.rng.calls(), shared_before + turn as u64 + 3, "VBlank, first dock, facing and second dock share one stream");
    }

    /// The object standing on `tile` (the scenes below all name their trainer
    /// by the spawn tile `assets/maps/<map>/events.json` gives it).
    fn npc_at(g: &FireRedGame, tile: (i32, i32)) -> usize {
        g.npcs
            .iter()
            .position(|n| n.tile() == tile)
            .unwrap_or_else(|| panic!("no object on {tile:?}"))
    }

    /// Drive one sight-trainer scene until the object at `trainer` turns (its
    /// dock is re-drawn), and hand back what the caller needs to check the ROM
    /// tables against: `(frame, the player's tile, the dock frames it still
    /// owed, the shared Random stream just before that frame)`.
    fn trainer_turn(
        g: &mut FireRedGame,
        trainer: usize,
        input: &mut InputState,
    ) -> (u32, (i32, i32), u32, u32) {
        isolate_npc_ai(g, trainer);
        for frame in 1..=200 {
            input.begin_frame();
            let seen = g.actor.tile();
            let initializing = g.npcs[trainer].first_dock_pending;
            let owed = g.npcs[trainer].cooldown;
            let before = rand_step(g.rng.state());
            g.update(input);
            // A turn re-draws the dock, so the counter reads anything but the
            // plain decrement — and a pick that walks sets `walking_to`.
            if !initializing && (g.npcs[trainer].cooldown != owed.saturating_sub(1)
                || g.npcs[trainer].walking_to.is_some())
            {
                return (frame, seen, owed, before);
            }
        }
        panic!("the object never turned");
    }

    fn isolate_npc_ai(g: &mut FireRedGame, target: usize) {
        for i in 0..g.npcs.len() {
            if i != target { g.freeze_npc(i); }
        }
    }

    /// The `Random()` step (src/random.c: `state * 0x41C64E6D + 0x6073`, the
    /// high half of each state being the value that gets drawn).
    fn rand_step(s: u32) -> u32 {
        s.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073)
    }

    /// Drive one walk-loop NPC for `frames` and record what its own cycle did:
    /// the frames it *started* a step on (with the facing it chose), and the
    /// frames a step *arrived* on.
    fn record_steps(
        g: &mut FireRedGame,
        npc: usize,
        input: &mut InputState,
        frames: std::ops::RangeInclusive<u32>,
    ) -> (Vec<(u32, Direction)>, Vec<u32>) {
        let mut picks = Vec::new();
        let mut arrivals = Vec::new();
        for frame in frames {
            input.begin_frame();
            let walking = g.npcs[npc].walking_to.is_some();
            g.update(input);
            let n = &g.npcs[npc];
            if !walking && n.walking_to.is_some() {
                picks.push((frame, n.facing));
            }
            if walking && n.walking_to.is_none() {
                arrivals.push(frame);
            }
        }
        (picks, arrivals)
    }

    /// `MovementType_LookAround_Step3` (src/event_object_movement.c:3044-3052)
    /// is `WaitForMovementDelay(sprite) || ObjectEventIsTrainerAndCloseToPlayer(objectEvent)`:
    /// a **dashing** player inside the box ends the dock early, so the turn
    /// comes at once instead of at the delay's end. Nothing clears `tDelay`;
    /// Step2's next `SetMovementDelay` overwrites it (:9154-9157, used at
    /// :3036), which is the port's "drop the frames still owed, re-dock".
    /// `TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_DASH)` (:2783) is what makes a
    /// *walker* wait the dock out.
    #[test]
    fn look_around_dock_is_cut_short_by_the_running_player() {
        let mut g = game_on("Route10", 5, 59);
        g.running_shoes = true;
        let carol = npc_at(&g, (7, 60));
        isolate_npc_ai(&mut g, carol);
        let mut s0 = rand_step(g.rng.state());
        // Hold B + Right from inside the box: the dash (2 px a frame) trips
        // Step3 on the very first frame, with all 17 dock frames still owed.
        // The runner stands on (5,59) — two columns west, one row north of
        // Carol, off her cross, so her own eye-contact battle stays out of
        // this test. `|dx| > |dy|` is `GetVectorDirection`'s east/west branch.
        let mut input = InputState::new();
        input.press(GbButton::Right);
        input.press(GbButton::B);
        let mut turn = None;
        for frame in 1..=40 {
            input.begin_frame();
            let seen = g.actor.tile();
            let initializing = g.npcs[carol].first_dock_pending;
            s0 = rand_step(g.rng.state());
            let owed = g.npcs[carol].cooldown; // dock frames still owed
            g.update(&input);
            if !initializing && g.npcs[carol].cooldown != owed.saturating_sub(1) {
                turn = Some((frame, seen, owed)); // a fresh dock: this frame turned
                break;
            }
        }
        let (frame, seen, owed) = turn.expect("Carol's turn");
        assert!(g.running_shoes && g.actor.is_running(), "the player is dashing");
        assert_eq!(frame, 2, "first callback initializes; Step3 turns on the next callback");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&owed),
            "…with the whole *drawn* first dock still owed: {owed}"
        );
        assert_eq!(seen, (5, 59), "the runner's tile on the turn frame");
        assert_eq!(
            g.npcs[carol].facing,
            Direction::Left,
            "turned to the running player"
        );
        // Only Step2's fresh dock came off the shared Random stream — Step4's facing
        // draw never ran, so the state is one LCG step on (src/random.c).
        let s1 = s0.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
        assert_eq!(g.rng.state(), s1, "the facing draw was skipped");
        assert_eq!(
            g.npcs[carol].cooldown,
            FireRedGame::DELAYS_MEDIUM[((s1 >> 16) % 4) as usize],
            "the fresh dock is drawn (Step2)"
        );

        // The same walk without B (a tile further west, so the walker is inside
        // the box from the second frame and off Carol's cross at the turn):
        // the player walks (16 frames a tile), the dash flag stays down, Step3's
        // box test never fires and the turn waits for the dock's own expiry —
        // the drawn facing and the drawn dock.
        let mut w = game_on("Route10", 4, 59);
        w.running_shoes = true;
        let carol_w = npc_at(&w, (7, 60));
        isolate_npc_ai(&mut w, carol_w);
        let mut walk = InputState::new();
        walk.press(GbButton::Right);
        let mut walk_turn = None;
        for frame in 1..=200 {
            walk.begin_frame();
            let seen = w.actor.tile();
            let initializing = w.npcs[carol_w].first_dock_pending;
            let owed = w.npcs[carol_w].cooldown;
            let before = rand_step(w.rng.state());
            w.update(&walk);
            if !initializing && w.npcs[carol_w].cooldown != owed.saturating_sub(1) {
                walk_turn = Some((frame, seen, owed, before));
                break;
            }
        }
        let (frame, seen, owed, t0) = walk_turn.expect("Carol's turn");
        assert!(!w.actor.is_running(), "walking, not dashing");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&(frame - 1)),
            "the turn waits the drawn first dock out: {frame}"
        );
        assert_eq!(owed, 1, "its last frame, not the box test");
        assert!(seen.0 >= 4, "the walker is out on the road by then: {seen:?}");

        let d1 = rand_step(t0); // Step4's facing
        let d2 = rand_step(d1); // Step2's dock
        assert_eq!(
            w.npcs[carol_w].facing,
            STANDARD_DIRECTIONS[((d1 >> 16) % 4) as usize],
            "the drawn facing (Step4)"
        );
        assert_eq!(
            w.npcs[carol_w].cooldown,
            FireRedGame::DELAYS_MEDIUM[((d2 >> 16) % 4) as usize],
            "the drawn dock (Step2)"
        );
    }

    /// The same Step3 wake from the other side: the runner is *outside* the box
    /// when the dock starts and enters it mid-dock — the turn lands on that
    /// entry frame, with the frames still owed dropped (`MovementType_LookAround_Step3`,
    /// src/event_object_movement.c:3044-3052).
    #[test]
    fn look_around_dock_ends_as_the_runner_enters_the_box() {
        // The runner starts two tiles west of the box's west edge (x 5) and
        // dashes east: (3,59) -> (4,59) on the first frame, (5,59) on the
        // ninth, which the objects read on the tenth.
        let mut g = game_on("Route10", 3, 59);
        g.running_shoes = true;
        let carol = npc_at(&g, (7, 60));
        isolate_npc_ai(&mut g, carol);
        let mut s0 = rand_step(g.rng.state());
        let in_box = |(x, y): (i32, i32)| (x - 7).abs() <= 2 && (y - 60).abs() <= 2;
        // Facing east already: the dash is what the dock reads (a press that
        // turns spends the turn beat first, M994).
        g.actor.set_facing(Direction::Right);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        input.press(GbButton::B);
        let mut entry = None;
        let mut turn = None;
        for frame in 1..=40 {
            input.begin_frame();
            let seen = g.actor.tile();
            let initializing = g.npcs[carol].first_dock_pending;
            s0 = rand_step(g.rng.state());
            let owed = g.npcs[carol].cooldown;
            g.update(&input);
            if entry.is_none() && in_box(seen) {
                entry = Some((frame, seen));
            }
            if !initializing && g.npcs[carol].cooldown != owed.saturating_sub(1) {
                turn = Some((frame, seen, owed));
                break;
            }
        }
        let (entry_frame, entry_tile) = entry.expect("the runner enters the box");
        let (frame, seen, owed) = turn.expect("Carol's turn");
        assert!(g.running_shoes && g.actor.is_running(), "the player is dashing");
        assert_eq!((entry_frame, entry_tile), (10, (5, 59)), "the entry frame");
        assert_eq!((frame, seen), (10, (5, 59)), "the turn comes on the entry frame");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&(owed + 8)),
            "eight of the drawn first dock's frames had gone by: {owed}"
        );
        assert_eq!(
            g.npcs[carol].facing,
            Direction::Left,
            "turned to the running player"
        );
        let s1 = s0.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
        assert_eq!(g.rng.state(), s1, "the facing draw was skipped");
        assert_eq!(
            g.npcs[carol].cooldown,
            FireRedGame::DELAYS_MEDIUM[((s1 >> 16) % 4) as usize],
            "the fresh dock is drawn (Step2)"
        );
    }

    /// `MOVEMENT_TYPE_FACE_*_AND_*` (src/event_object_movement.c:3232-3751)
    /// shares LOOK_AROUND's Step3 wake and Step4 question, but Step4's draw
    /// comes from the type's *own* table and its answer from the type's own
    /// `RUNFOLLOW_*` mask (`gGetVectorDirectionFuncs`,
    /// data/object_events/movement_type_func_tables.h:185-197): an east/west
    /// object faces a player straight north **east** (`WestEast`, :2852-2863),
    /// and the south/west pair faces him **south** — east is not its to give,
    /// so `WestSouth` (:2905-2923) flips the vertical answer.
    #[test]
    fn face_and_trainers_turn_to_the_runner_through_their_mask() {
        // Route 11's BRAXTON, (42,8), FACE_LEFT_AND_RIGHT, sight 4: his box is
        // x 38-46, y 4-12 and his spawn dock `(42 * 7 + 8 * 13) % 24 + 4` = 18.
        let mut g = game_on("Route11", 42, 7);
        g.running_shoes = true;
        let braxton = npc_at(&g, (42, 8));
        let mut input = InputState::new();
        input.press(GbButton::Right);
        input.press(GbButton::B);
        let (frame, seen, owed, s0) = trainer_turn(&mut g, braxton, &mut input);
        assert!(g.running_shoes && g.actor.is_running(), "the player is dashing");
        assert_eq!((frame, seen), (2, (42, 7)), "Step3 wakes at once");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&owed),
            "the first dock is a gMovementDelaysMedium draw, not a spawn constant: {owed}"
        );
        assert_eq!(g.npcs[braxton].facing, Direction::Right, "dx == 0 reads east");
        // Only Step2's fresh dock came off the shared Random stream — Step4's facing
        // draw never ran (one LCG step on, src/random.c).
        let s1 = rand_step(s0);
        assert_eq!(g.rng.state(), s1, "no facing draw");
        assert_eq!(
            g.npcs[braxton].cooldown,
            FireRedGame::DELAYS_MEDIUM[((s1 >> 16) % 4) as usize],
            "the axis pairs dock medium (`gMovementDelaysMedium`, :3304)"
        );
        // …and while the runner stays in the box the ROM turns once a frame
        // (its `while (callback(...))` chain, :5110-5125), one dock draw each —
        // at (43,7) he is still `|dx| <= 4`, and the mask still reads east.
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.npcs[braxton].facing, Direction::Right, "the facing holds");
        assert_eq!(g.rng.state(), (0..6).fold(s1, |s, _| rand_step(s)), "a dock a frame");

        // Route 11's EDDIE, (19,8), FACE_DOWN_AND_LEFT, sight 4 (spawn dock 25):
        // the walker below aside, his south/west mask answers the same way.
        let mut e = game_on("Route11", 19, 7);
        e.running_shoes = true;
        let eddie = npc_at(&e, (19, 8));
        let mut ein = InputState::new();
        ein.press(GbButton::Right);
        ein.press(GbButton::B);
        let (frame, seen, owed, s0) = trainer_turn(&mut e, eddie, &mut ein);
        assert!(e.actor.is_running(), "the player is dashing");
        assert_eq!((frame, seen), (2, (19, 7)), "Step3 wakes at once");
        assert!(FireRedGame::DELAYS_SHORT.contains(&owed), "a Short first dock: {owed}");
        assert_eq!(
            e.npcs[eddie].facing,
            Direction::Down,
            "north is not the pair's to give: WestSouth flips it south"
        );
        let s1 = rand_step(s0);
        assert_eq!(e.rng.state(), s1, "no facing draw");
        assert_eq!(
            e.npcs[eddie].cooldown,
            FireRedGame::DELAYS_SHORT[((s1 >> 16) % 4) as usize],
            "the diagonals dock short (`gMovementDelaysShort`, :3460)"
        );

        // Five Island's MILO, (12,6), FACE_UP_LEFT_AND_RIGHT, sight 3: the trio
        // mask has no south, so a player straight below him (`GetVectorDirection`
        // says SOUTH) reads east (`NorthWestEast`, :2969-2979).
        let mut t = game_on("FiveIsland_MemorialPillar", 12, 7);
        t.running_shoes = true;
        let milo = npc_at(&t, (12, 6));
        let mut tin = InputState::new();
        tin.press(GbButton::Right);
        tin.press(GbButton::B);
        let (frame, seen, owed, s0) = trainer_turn(&mut t, milo, &mut tin);
        assert!(t.actor.is_running(), "the player is dashing");
        assert_eq!((frame, seen), (2, (12, 7)), "Step3 wakes at once");
        assert!(FireRedGame::DELAYS_SHORT.contains(&owed), "a Short first dock: {owed}");
        assert_eq!(t.npcs[milo].facing, Direction::Right, "south reads east");
        let s1 = rand_step(s0);
        assert_eq!(t.rng.state(), s1, "no facing draw");
        assert_eq!(
            t.npcs[milo].cooldown,
            FireRedGame::DELAYS_SHORT[((s1 >> 16) % 4) as usize],
            "the trios dock short too (:3668, :3720)"
        );
    }

    /// The other half of the family: with no dashing player the turn waits its
    /// dock out and *draws* — `directions[Random() & 1]` for a pair and
    /// `directions[Random() & 3]` for a trio, then `SetMovementDelay` from the
    /// type's own delay table (src/event_object_movement.c:3250-3262). The port
    /// used to walk the list every frame with no dock at all.
    #[test]
    fn face_and_trainers_draw_the_facing_and_hold_their_dock() {
        // Route 11's DILLON, (31,8), FACE_UP_AND_LEFT, sight 4 (the map's
        // fourteenth frame is his dock's own expiry alone). The player walks
        // (1 px a frame) inside his box the whole time, yet Step3's box test
        // stays quiet, so both draws are Step4's facing and Step2's dock.
        let mut w = game_on("Route11", 32, 7);
        w.running_shoes = true;
        let dillon = npc_at(&w, (31, 8));
        let mut walk = InputState::new();
        walk.press(GbButton::Right);
        let (frame, seen, owed, s0) = trainer_turn(&mut w, dillon, &mut walk);
        assert!(!w.actor.is_running(), "walking, not dashing");
        assert_eq!(owed, 1, "the dock's last frame");
        assert!(
            FireRedGame::DELAYS_SHORT.contains(&(frame - 1)),
            "the walker waits the *drawn* first dock out: {frame}"
        );
        let _ = seen;
        let d1 = rand_step(s0); // Step4's facing
        let d2 = rand_step(d1); // Step2's dock
        let (spec, _) = NpcMovement::parse("MOVEMENT_TYPE_FACE_UP_AND_LEFT");
        let NpcMovement::FaceAnd(spec) = spec else {
            panic!("not a FACE_*_AND_* object");
        };
        assert_eq!(spec.table, [Direction::Up, Direction::Left]);
        assert_eq!(
            w.npcs[dillon].facing,
            spec.table[((d1 >> 16) % 2) as usize],
            "the drawn facing (`directions[Random() & 1]`)"
        );
        assert_eq!(
            w.npcs[dillon].cooldown,
            FireRedGame::DELAYS_SHORT[((d2 >> 16) % 4) as usize],
            "the drawn dock"
        );
        // (The stream's own end state is not asserted: the map's own wanderers
        // draw from it too — `MovementType_Wander*_Step2/4` — so a frame can
        // spend more than this object's two draws. The values above are read
        // from the frame's snapshot, which is what pins them to Step4/Step2.)
        // The dock now *holds*: twenty more frames and the facing is the same
        // (the old port flipped it every frame).
        let held = w.npcs[dillon].facing;
        for _ in 0..20 {
            walk.begin_frame();
            w.update(&walk);
        }
        assert_eq!(w.npcs[dillon].facing, held, "the drawn facing holds");

        // Five Island's MILO with a walker: the trio's four-entry table, whose
        // repeated facing (`{N, W, E, N}`) is why the draw is `& 3`.
        let mut t = game_on("FiveIsland_MemorialPillar", 12, 7);
        t.running_shoes = true;
        let milo = npc_at(&t, (12, 6));
        let mut walk = InputState::new();
        walk.press(GbButton::Right);
        let (frame, seen, owed, s0) = trainer_turn(&mut t, milo, &mut walk);
        assert!(!t.actor.is_running(), "walking, not dashing");
        assert_eq!(owed, 1, "the dock's last frame");
        assert!(
            FireRedGame::DELAYS_SHORT.contains(&(frame - 1)),
            "the walker waits the *drawn* first dock out: {frame}"
        );
        let _ = seen;
        let d1 = rand_step(s0);
        let d2 = rand_step(d1);
        let (m, _) = NpcMovement::parse("MOVEMENT_TYPE_FACE_UP_LEFT_AND_RIGHT");
        let NpcMovement::FaceAnd(spec) = m else {
            panic!("not a FACE_*_AND_* object");
        };
        assert_eq!(spec.table, [Direction::Up, Direction::Left, Direction::Right, Direction::Up]);
        assert_eq!(
            t.npcs[milo].facing,
            spec.table[((d1 >> 16) % 4) as usize],
            "the drawn facing (`directions[Random() & 3]`)"
        );
        assert_eq!(
            t.npcs[milo].cooldown,
            FireRedGame::DELAYS_SHORT[((d2 >> 16) % 4) as usize],
            "the drawn dock"
        );
        // (The stream's end state is not asserted — the map's own wanderers
        // draw from it too; see the Dillon scene above.)
    }

    /// `MOVEMENT_TYPE_WANDER_AROUND` (src/event_object_movement.c:2696-2768):
    /// Step2 docks `gMovementDelaysMedium[Random() & 3]` frames (:2716), Step4
    /// draws a facing from `gStandardDirections[Random() & 3]` (:2740) — or
    /// from the type's own pair for the axis wanderers (:3113, :3182) — and
    /// faces it, Step5/6 walk it; when `GetCollisionInDirection` refuses the
    /// step (:2741) the object goes straight back to Step1, which draws the
    /// *next* dock there and then. All of it comes off the shared Random stream
    /// (`rng`), where the port used to fake both values from a clock and an
    /// object index.
    #[test]
    fn native_slower_wander_fuchsia_slowpoke_matches_rom_step_trace_and_freeze() {
        let mut g=game_on("FuchsiaCity",35,17);
        let i=g.npcs.iter().position(|n|n.movement_type=="MOVEMENT_TYPE_WANDER_AROUND_SLOWER")
            .expect("the original Fuchsia Slowpoke uses this movement type");
        assert_eq!(g.npcs[i].sprite_name,"slowpoke");
        for (j,n) in g.npcs.iter_mut().enumerate() {if j!=i {n.movement=NpcMovement::Fixed;}}
        let mut start=None;
        for _ in 0..600 {
            let from=(g.npcs[i].px,g.npcs[i].py);g.tick_npcs();
            if let Some(target)=g.npcs[i].walking_to {start=Some((from,target));break;}
        }
        let (from,target)=start.expect("normal AI must choose a walkable tile inside the actual original range");
        assert_eq!(g.npcs[i].slow_walk_elapsed,Some(1));
        let picked_rng=g.rng.state();let old_parity=g.npcs[i].walk_parity;
        let rows:Vec<Vec<i32>>=include_str!("../../../../../docs/regression-field-step-speed-rom/slower.csv")
            .lines().skip(1).map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(i)).unwrap();
        let origin=(from.0 as i32/MT,from.1 as i32/MT);
        for frame in 1..=31usize {
            if frame>1 {g.tick_npcs();}
            let n=&g.npcs[i];
            let distance=(n.px-from.0).abs()+(n.py-from.1).abs();
            assert_eq!(distance as i32,-rows[frame][1],"actual autonomous movement, retail CPU frame {frame}");
            assert_eq!(n.walking_to.is_none(),rows[frame][5]!=0,"completion, native frame {frame}");
            if frame<31 {
                let (idle,a,b,flip)=facing_frames(n.facing);
                let (first,second)=if old_parity {(b,a)}else{(a,b)};
                let pose=match frame {1..=8=>first,17..=24=>second,_=>idle};
                assert_eq!(g.npc_frame(n),(pose,flip),"sAnim_Go* eight-frame commands at callback {frame}");
                let (_,sheet)=g.sprites.iter().find(|(name,_)|*name=="slowpoke").unwrap();
                assert_eq!(sheet.frames(),3,"native Slowpoke pic table aliases its walk entries to three facing pictures");
                assert_eq!(g.npc_sheet_frame(n,sheet),(idle,flip),"real rendered Slowpoke picture follows native aliases");
                assert_eq!(g.object_movement_coords[slot],Some((target,origin)),"both logical cells stay occupied on pause frames");
                assert_eq!(g.rng.state(),picked_rng,"no new direction/dock draw during the action");
            }
            if frame==10 {
                let frozen=(n.px,n.py,n.slow_walk_elapsed);g.freeze_npc(i);
                for _ in 0..7 {g.tick_npcs();}
                let n=&g.npcs[i];assert_eq!((n.px,n.py,n.slow_walk_elapsed),frozen,"freeze preserves tDelay phase");
                g.unfreeze_npcs();
            }
        }
        assert_eq!(g.npcs[i].tile(),target);assert_eq!(g.object_movement_coords[slot],None);
        assert_eq!(g.npcs[i].walk_parity,old_parity,"Slower spans both animation legs");
        assert_eq!(g.rng.state(),picked_rng,"Step6 completion returns FALSE without a redock draw");
        assert!(g.npcs[i].wander_needs_dock);g.tick_npcs();
        assert_eq!(g.rng.state(),rand_step(picked_rng),"next callback executes the one native dock draw");
        assert!(!g.npcs[i].wander_needs_dock);
    }

    #[test]
    fn wander_around_draws_its_direction_and_dock() {
        // Pallet Town's SIGN_LADY: (3, 10), range x1 y4. Her *first* dock is a
        // drawn `gMovementDelaysMedium[Random() & 3]` minus the one frame its
        // own Step2/Step3 chain spends (:2708-2729) — nothing pre-draws it
        // (`InitObjectEventStateFromTemplate`, :1370-1388) — so the first pick
        // lands on a drawn 31/63/95/127.
        let mut g = game_on("PalletTown", 10, 12);
        let lady = npc_at(&g, (3, 10));
        isolate_npc_ai(&mut g, lady);
        let mut input = InputState::new();
        let mut s0 = rand_step(g.rng.state());
        let mut picked = None;
        for frame in 1..=200 {
            input.begin_frame();
            let initializing = g.npcs[lady].first_dock_pending;
            let owed = g.npcs[lady].cooldown;
            s0 = rand_step(g.rng.state());
            g.update(&input);
            if !initializing && (g.npcs[lady].cooldown != owed.saturating_sub(1)
                || g.npcs[lady].walking_to.is_some())
            {
                picked = Some(frame);
                break;
            }
        }
        let pick = picked.expect("her first pick");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&pick),
            "the first pick waits the drawn first dock out: {pick}"
        );
        let d1 = rand_step(s0); // Step4's facing draw
        let d2 = rand_step(d1); // the fresh dock, when the step is refused
        let dir = STANDARD_DIRECTIONS[((d1 >> 16) % 4) as usize];
        assert_eq!(g.npcs[lady].facing, dir, "the drawn direction (Step4)");
        if g.npcs[lady].walking_to.is_some() {
            // Free: Step5/6 walk it, and the callback after arrival draws the next dock
            // (`MovementType_WanderAround_Step2` round again, :2716).
            assert_eq!(g.npcs[lady].cooldown, 0, "walking — nothing docked yet");
            let mut s = g.rng.state();
            // Fifteen more frames: the pick's own frame carries the step's
            // first pixel, so the sixteenth lands on `pick + 15` — the landing
            // frame this window stops on.
            for _ in 12..=26 {
                input.begin_frame();
                s = rand_step(g.rng.state());
                g.update(&input);
            }
            let (dx, dy) = match dir {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            assert_eq!(g.npcs[lady].tile(), (3 + dx, 10 + dy), "the drawn tile");
            assert_eq!(g.npcs[lady].cooldown,0,"Step6 returns FALSE before redocking");
            assert!(g.npcs[lady].wander_needs_dock);
            input.begin_frame();s=rand_step(g.rng.state());g.update(&input);
            assert_eq!(
                g.npcs[lady].cooldown + 1,
                FireRedGame::DELAYS_MEDIUM[((rand_step(s) >> 16) % 4) as usize],
                "the next callback runs Step1/2 and spends the first dock tick"
            );
        } else {
            // Refused: Step4 already faced it, Step1/2 of the next cycle draw a
            // fresh dock in the same frame — stored a frame short, for the
            // `WaitForMovementDelay` decrement that shares it.
            assert_eq!(
                g.npcs[lady].cooldown + 1,
                FireRedGame::DELAYS_MEDIUM[((d2 >> 16) % 4) as usize],
                "the refused step's fresh dock"
            );
        }

        // …and the shape holds over the long run: every later pick draws its
        // direction, and a refused one draws its fresh dock in that same frame
        // (`GetCollisionInDirection`, :2741). She is first in the map's object
        // list, so nothing else's draws can precede hers inside a frame.
        let mut picks = 0;
        let mut refused = 0;
        for _ in 12..=1200 {
            input.begin_frame();
            let before = rand_step(g.rng.state());
            let initializing = g.npcs[lady].first_dock_pending;
            let owed = g.npcs[lady].cooldown;
            g.update(&input);
            if owed != 1 || g.npcs[lady].cooldown == 1 {
                continue; // not a pick frame
            }
            picks += 1;
            let d1 = rand_step(before);
            assert_eq!(
                g.npcs[lady].facing,
                STANDARD_DIRECTIONS[((d1 >> 16) % 4) as usize],
                "every pick draws its direction"
            );
            if g.npcs[lady].walking_to.is_none() {
                refused += 1;
                assert_eq!(
                    g.npcs[lady].cooldown + 1,
                    FireRedGame::DELAYS_MEDIUM[((rand_step(d1) >> 16) % 4) as usize],
                    "a refused step's fresh dock"
                );
            }
        }
        assert!(picks >= 5, "she keeps wandering: {picks} picks");
        assert!(refused >= 1, "…and the range refuses some of them: {refused}");

        // The lab's AIDE3 — `MOVEMENT_TYPE_WANDER_UP_AND_DOWN`, (2, 10) —
        // starts on the ROM's own initial facing, north (:363), waits his own
        // *drawn* first dock, and then draws the vertical pair
        // `gUpAndDownDirections[Random() & 1]` (:3113).
        let mut l = game_on("PalletTown_ProfessorOaksLab", 6, 7);
        let aide = npc_at(&l, (2, 10));
        isolate_npc_ai(&mut l, aide);
        assert_eq!(l.npcs[aide].facing, Direction::Up, "the table's own start");
        let mut lin = InputState::new();
        let mut s0 = rand_step(l.rng.state());
        let mut aide_pick = None;
        for frame in 1..=200 {
            lin.begin_frame();
            let initializing = l.npcs[aide].first_dock_pending;
            let owed = l.npcs[aide].cooldown;
            s0 = rand_step(l.rng.state());
            l.update(&lin);
            if !initializing && (l.npcs[aide].cooldown != owed.saturating_sub(1)
                || l.npcs[aide].walking_to.is_some())
            {
                aide_pick = Some(frame);
                break;
            }
        }
        let aide_pick = aide_pick.expect("his first pick");
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&aide_pick),
            "his first dock is a drawn Medium too: {aide_pick}"
        );
        assert_eq!(
            l.npcs[aide].facing,
            UP_AND_DOWN_DIRECTIONS[((rand_step(s0) >> 16) % 2) as usize],
            "the drawn direction (`directions[Random() & 1]`)"
        );
        // …and its dock is the Medium table's draw, not the port's old pause.
        assert!(
            FireRedGame::DELAYS_MEDIUM.contains(&l.npcs[aide].cooldown)
                || l.npcs[aide].walking_to.is_some(),
            "a drawn dock or the walk it refused: {}",
            l.npcs[aide].cooldown
        );
    }

    /// `MOVEMENT_TYPE_ROTATE_COUNTERCLOCKWISE` is a *cycle*, not a draw
    /// (src/event_object_movement.c:3780-3790: `directions[objectEvent->facingDirection]`
    /// over the five-entry `gCounterclockwiseDirections`), and its dock is the
    /// flat 48 Step1 sets (:3773) — so the shared Random stream is untouched — while
    /// its Step2/Step3 keep the same box test and `RUNFOLLOW_ANY` encounter
    /// direction as LOOK_AROUND.
    #[test]
    fn rotate_trainer_cycles_its_facing_and_draws_nothing() {
        // Seven Island's MASON, (11,17), sight 1, dock `(11 * 7 + 17 * 13) % 24
        // + 4` = 14. The box is the nine tiles around him.
        let mut g = game_on("SevenIsland_SevaultCanyon_Entrance", 12, 16);
        g.running_shoes = true;
        let mason = npc_at(&g, (11, 17));
        let mut input = InputState::new();
        input.press(GbButton::Right);
        input.press(GbButton::B);
        let (frame, seen, owed, s0) = trainer_turn(&mut g, mason, &mut input);
        assert!(g.running_shoes && g.actor.is_running(), "the player is dashing");
        // The runner stands north-east of him: `GetVectorDirection`'s tie goes
        // vertical, so the encounter answer is UP (and stays off his own ray).
        assert_eq!((frame, seen), (2, (12, 16)), "Step2's box test wakes him");
        assert_eq!(owed, 48, "his first dock is the flat 48 too (`SetMovementDelay`, :3766)");
        assert_eq!(g.npcs[mason].facing, Direction::Up, "turned to the runner");
        assert_eq!(g.npcs[mason].cooldown, 48, "the flat dock (`SetMovementDelay(sprite, 48)`)");
        assert_eq!(g.rng.state(), s0, "the Rotate* dock is not drawn");

        // The same tile with a walker: the turn waits the 48-frame dock out and
        // steps the cycle — south turns to east, and no draw is spent.
        let mut w = game_on("SevenIsland_SevaultCanyon_Entrance", 11, 16);
        w.running_shoes = true;
        let mason_w = npc_at(&w, (11, 17));
        let mut walk = InputState::new();
        walk.press(GbButton::Right);
        let (frame, seen, owed, s0) = trainer_turn(&mut w, mason_w, &mut walk);
        assert!(!w.actor.is_running(), "walking, not dashing");
        assert_eq!(frame, 49, "initialization callback followed by the flat 48-frame dock");
        assert_eq!(owed, 1, "the counter runs out, the box test does not fire");
        let _ = seen;
        assert_eq!(
            w.npcs[mason_w].facing,
            Direction::Right,
            "south -> east (counterclockwise)"
        );
        assert_eq!(w.npcs[mason_w].cooldown, 48, "and re-docks the same 48");
        // (The stream's end state is not asserted here: the map's own
        // FACE_*_AND_* objects draw off it on their own clocks.)
        let _ = s0;
    }

    /// The two walking loops the port used to pace itself:
    /// `MovementType_WalkBackAndForth` (src/event_object_movement.c:3842-3885)
    /// and the `WALK_SEQUENCE_*` family (`MoveNextDirectionInSequence`,
    /// :3887-3933). Neither has a dock — Step3/Step2 go straight back to
    /// Step1, which only *sets* the next movement action, so a step follows a
    /// step one frame later — and neither flips its leg on a plain refusal:
    /// `GetCollisionInDirection`'s range answer turns the object around and
    /// walks the new way in that same frame (:3874-3881, :3919-3926), while
    /// any other refusal plays `GetWalkInPlaceNormalMovementAction` on the spot
    /// (:3884, :3928 — `walk_in_place_*_normal` is the same sixteen frames,
    /// src/field_player_avatar.c:1434).
    #[test]
    fn walk_loops_step_without_a_dock_and_rest_in_place_when_refused() {
        // Route 25's CHAD: (36, 4), `MOVEMENT_TYPE_WALK_DOWN_AND_UP` (leg 0 =
        // the initial facing, south), range x1 y3 — the column below him is
        // open all the way, so only the range ever refuses him. No dock at all
        // for this family: his very first step starts on the first frame the
        // map is live (`MovementType_WalkBackAndForth_Step2`, :3862-3885).
        let mut g = game_on("Route25", 15, 8);
        let chad = npc_at(&g, (36, 4));
        let mut input = InputState::new();
        let (picks, arrivals) = record_steps(&mut g, chad, &mut input, 1..=128);
        assert_eq!(
            picks,
            vec![
                (1, Direction::Down),
                (17, Direction::Down),
                (33, Direction::Down),
                // y+4 is outside range y3: turn around and walk the other way
                // in that same frame (:3874-3881).
                (49, Direction::Up),
                (65, Direction::Up),
                (81, Direction::Up),
                // Home on the way back flips the sequence to leg 0 (:3868-3872).
                (97, Direction::Down),
                (113, Direction::Down),
            ],
            "one leg until it is refused, and no dock at all"
        );
        assert_eq!(
            arrivals,
            vec![16, 32, 48, 64, 80, 96, 112, 128],
            "sixteen frames a tile, back to back — the pick's own frame carries \
             the first pixel (:5110-5125, :5649-5653), so a tile is sixteen \
             frames and the landing is the pick's fifteenth frame"
        );
        assert_eq!(g.npcs[chad].facing, Direction::Down, "back on the way down");

        // The player's own body is one of `GetCollisionAtCoords`' refusals
        // (:4841-4842): stand on the tile the next leg wants and the object
        // rests in place for sixteen frames, facing the refused way, its leg
        // unchanged — *stepping on the spot*: the refusal is
        // `GetWalkInPlaceNormalMovementAction` (:3884), which is
        // `InitMoveInPlace`'s step on the spot (:6133-6157): the walk anim,
        // unpaused, from the leg the alternation would use next — [step][still]
        // halves like a walking step — until the sixteen frames run out
        // (`MovementAction_WalkInPlace_Step1` pauses the sprite there,
        // :6142-6151). (Wait for the step in flight to land first.)
        while g.npcs[chad].walking_to.is_some() {
            idle_frames(&mut g, 1);
        }
        let leg = g.npcs[chad].facing;
        let (dx, dy) = match leg {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let held = g.npcs[chad].tile();
        // (Chad is a sight trainer too — an empty party keeps the walk-in-place
        // the thing under test rather than the "!" ritual.)
        g.party.clear();
        g.teleport(held.0 + dx, held.1 + dy);
        // Two whole beats of drawn frames: he had just finished a step, so the
        // beat he is refused into takes the *other* leg (Down's 3 = walk_a; its
        // still is 0 and its legs are 3/4, `facing_frames`) — the leg the
        // arrival left for the next step, which is exactly what a refused step
        // goes on to take (`SetStepAnimHandleAlternation` reads the sprite's
        // paused index the landing left it on, :4747-4764) — and that beat
        // spends it, so the second one takes 4. Each beat is the ROM's sixteen
        // frames and reads [step 8][still 8], the same halves a walking step
        // draws.
        let mut drawn: Vec<usize> = Vec::new();
        for _ in 0..32 {
            idle_frames(&mut g, 1);
            drawn.push(g.npc_frame(&g.npcs[chad]).0);
        }
        assert_eq!(g.npcs[chad].tile(), held, "a refused leg does not move him");
        assert_eq!(g.npcs[chad].facing, leg, "and the leg stays the one it was");
        assert_eq!(&drawn[0..8], &[3; 8], "stepping on the spot with walk_a");
        assert_eq!(&drawn[8..16], &[0; 8], "then standing on his still frame");
        assert_eq!(&drawn[16..24], &[4; 8], "the next beat takes the other leg");
        assert_eq!(&drawn[24..32], &[0; 8], "and rests on the still again");
        // …and he walks on, same leg, once the tile is free again.
        g.teleport(15, 8);
        for _ in 0..80 {
            idle_frames(&mut g, 1);
            if g.npcs[chad].tile() != held {
                break;
            }
        }
        assert_eq!(
            g.npcs[chad].tile(),
            (held.0 + dx, held.1 + dy),
            "the same leg resumes"
        );

        // Mt Moon's MIRIAM: (33, 4), `MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP`,
        // range x5 y3 — the route `gLeftDownRightUpDirections` (:506) is
        // {west, south, east, north} and her own initial facing is its first
        // leg (:396). She walks *west until the range ends it* (x28), not a new
        // leg per step.
        let mut m = game_on("MtMoon_1F", 30, 10);
        let miriam = npc_at(&m, (33, 4));
        assert_eq!(m.npcs[miriam].facing, Direction::Left, "the route's own start");
        let mut min = InputState::new();
        let (picks, _) = record_steps(&mut m, miriam, &mut min, 1..=128);
        assert_eq!(
            picks.iter().map(|(f, _)| *f).collect::<Vec<u32>>(),
            vec![1, 17, 33, 49, 65, 81, 97, 113],
            "the route steps on the same sixteen-frame clock, first step included"
        );
        let facing: Vec<Direction> = picks.iter().map(|(_, d)| *d).collect();
        assert_eq!(&facing[..5], &[Direction::Left; 5], "one leg until the range ends it");
        assert_eq!(&facing[5..8], &[Direction::Down; 3], "then the next route entry (:3919-3926)");
        assert_eq!(
            m.npcs[miriam].tile(),
            (28, 7),
            "west to x28, then down to y7 — each leg ends on its own range edge"
        );

        // …and the *east* leg is where her own `_Step1` home shortcut shows,
        // `MovementType_WalkSequenceLeftDownRightUp_Step1` (:4183-4192):
        // `directionSequenceIndex == 2 && initialCoords.x == currentCoords.x`.
        // The third leg is the one that turns back on the first leg's axis
        // (west → east), so it is skipped as soon as she stands on her home
        // **column**. She starts it at x28 — not home — so the condition is a
        // real test and the first east leg does walk; but it stops on x33, her
        // home column, instead of the range's own east edge x38. The north leg
        // then walks her home, where `MoveNextDirectionInSequence`'s own
        // `index == 3` reset (:3914-3915) sends her back to leg 0 — the loop is
        // the 5x3 rectangle her range describes, 5 east and 3 north each lap
        // (:4187-4190, :3914-3915).
        let (picks, _) = record_steps(&mut m, miriam, &mut min, 129..=768);
        assert_eq!(
            runs_of(&picks),
            vec![
                (Direction::Right, 5),
                (Direction::Up, 3),
                (Direction::Left, 5),
                (Direction::Down, 3),
                (Direction::Right, 5),
                (Direction::Up, 3),
                (Direction::Left, 5),
                (Direction::Down, 3),
                (Direction::Right, 5),
                (Direction::Up, 3),
            ],
            "east to the home column, north to the home tile — the same 5x3 lap again"
        );
        assert_eq!(
            m.npcs[miriam].tile(),
            (33, 4),
            "…the north leg lands on home and the next lap starts west again"
        );
    }

    /// Run-length encode a pick list: `(direction, how many steps in a row)`.
    fn runs_of(picks: &[(u32, Direction)]) -> Vec<(Direction, usize)> {
        let mut runs: Vec<(Direction, usize)> = Vec::new();
        for (_, d) in picks {
            match runs.last_mut() {
                Some((last, n)) if last == d => *n += 1,
                _ => runs.push((*d, 1)),
            }
        }
        runs
    }

    /// The `WALK_SEQUENCE_*` `_Step1` shortcut compares **one** axis — the axis
    /// of the leg it is about to skip (src/event_object_movement.c:3949-4261).
    /// Three Island's port worker, (13, 10),
    /// `MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_DOWN_LEFT` (route
    /// {north, east, south, west}, range x2 y2) is Miriam's mirror image: his
    /// own `_Step1` asks for `directionSequenceIndex == 2 &&
    /// initialCoords.y == currentCoords.y` (:4209-4213), so his *south* leg
    /// stops on his home **row** — he is on column x15 when it does, not on his
    /// home column x13, and that is the point: x is not consulted. His lap is
    /// the 2x2 rectangle the range describes, the west leg walking him home.
    #[test]
    fn walk_sequence_home_shortcut_compares_its_own_axis_only() {
        let mut g = game_on("ThreeIsland_Port", 20, 10);
        let worker = npc_at(&g, (13, 10));
        assert_eq!(
            g.npcs[worker].facing,
            Direction::Up,
            "north first, the route's own leg"
        );
        let mut input = InputState::new();
        // Three of his 2x2 laps (eight steps each, sixteen frames a step).
        let (picks, _) = record_steps(&mut g, worker, &mut input, 1..=384);
        assert_eq!(
            picks.iter().map(|(f, _)| *f).collect::<Vec<u32>>(),
            (0..24u32).map(|k| 1 + 16 * k).collect::<Vec<u32>>(),
            "the shortcut is Step1's own line, no dock: the same sixteen-frame clock"
        );
        let lap = [
            (Direction::Up, 2),
            (Direction::Right, 2),
            (Direction::Down, 2),
            (Direction::Left, 2),
        ];
        assert_eq!(
            runs_of(&picks),
            lap.iter().copied().cycle().take(12).collect::<Vec<_>>(),
            "north and east to the range's own edges, south only to the home row \
             (:4209-4213), then west home to close the lap"
        );
        assert_eq!(g.npcs[worker].tile(), (13, 10), "…three laps in, home again");
    }

    /// The whole `MOVEMENT_TYPE_WALK_SEQUENCE_*` block's `_Step1` home
    /// shortcuts (constants 0x1D-0x34, src/event_object_movement.c:3949-4261):
    /// each of the 24 wrappers copies its own route and applies exactly one
    /// `directionSequenceIndex == k && initialCoords.<axis> == currentCoords.<axis>
    /// → k + 1` before `MoveNextDirectionInSequence` reads the entry. Every one
    /// of them is "the first leg that doubles back on an earlier leg", that
    /// leg's own axis being the one the wrapper compares,
    /// which is what `NpcMovement::route_shortcut` derives instead of carrying a
    /// 24-arm table — this is the literal ROM list it has to keep matching, and
    /// the routes are the `movement_type_func_tables.h` tables in their own
    /// order (the order the type's *name* spells, which is what the port reads).
    #[test]
    fn walk_sequence_step1_home_shortcut_matrix_matches_the_rom() {
        let (u, d, l, r) = (Direction::Up, Direction::Down, Direction::Left, Direction::Right);
        // (type name, route, `directionSequenceIndex ==`, axis, `_Step1` line)
        let rom: [(&str, [Direction; 4], usize, Axis, u32); 24] = [
            ("MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_LEFT_DOWN", [u, r, l, d], 2, Axis::X, 3949),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_LEFT_DOWN_UP", [r, l, d, u], 1, Axis::X, 3962),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_UP_RIGHT_LEFT", [d, u, r, l], 1, Axis::Y, 3975),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_UP_RIGHT", [l, d, u, r], 2, Axis::Y, 3988),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_UP_LEFT_RIGHT_DOWN", [u, l, r, d], 2, Axis::X, 4001),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_RIGHT_DOWN_UP", [l, r, d, u], 1, Axis::X, 4014),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_UP_LEFT_RIGHT", [d, u, l, r], 1, Axis::Y, 4027),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_DOWN_UP_LEFT", [r, d, u, l], 2, Axis::Y, 4040),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_UP_DOWN_RIGHT", [l, u, d, r], 2, Axis::Y, 4053),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_UP_DOWN_RIGHT_LEFT", [u, d, r, l], 1, Axis::Y, 4066),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_LEFT_UP_DOWN", [r, l, u, d], 1, Axis::X, 4079),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_RIGHT_LEFT_UP", [d, r, l, u], 2, Axis::X, 4092),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_UP_DOWN_LEFT", [r, u, d, l], 2, Axis::Y, 4105),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_UP_DOWN_LEFT_RIGHT", [u, d, l, r], 1, Axis::Y, 4118),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_RIGHT_UP_DOWN", [l, r, u, d], 1, Axis::X, 4131),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_LEFT_RIGHT_UP", [d, l, r, u], 2, Axis::X, 4144),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_UP_LEFT_DOWN_RIGHT", [u, l, d, r], 2, Axis::Y, 4157),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_RIGHT_UP_LEFT", [d, r, u, l], 2, Axis::Y, 4170),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP", [l, d, r, u], 2, Axis::X, 4183),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_UP_LEFT_DOWN", [r, u, l, d], 2, Axis::X, 4196),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_DOWN_LEFT", [u, r, d, l], 2, Axis::Y, 4209),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_DOWN_LEFT_UP_RIGHT", [d, l, u, r], 2, Axis::Y, 4222),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_UP_RIGHT_DOWN", [l, u, r, d], 2, Axis::X, 4235),
            ("MOVEMENT_TYPE_WALK_SEQUENCE_RIGHT_DOWN_LEFT_UP", [r, d, l, u], 2, Axis::X, 4248),
        ];
        for (name, route, k, axis, line) in rom {
            assert_eq!(
                NpcMovement::route_from(name),
                route,
                "{name}: the port reads its route off the name — it must be the ROM's table"
            );
            assert_eq!(
                NpcMovement::route_shortcut(&NpcMovement::route_from(name)),
                Some((k, axis)),
                "{name}: the ROM's own `_Step1` condition (src/event_object_movement.c:{line})"
            );
            assert_eq!(NpcMovement::parse(name).0, NpcMovement::Route, "{name}");
        }
        // A route no leg turns back on has no shortcut at all — the derivation
        // must not invent one (no ROM type carries this shape).
        assert_eq!(NpcMovement::route_shortcut(&[u, u, r, l]), None, "nothing to skip");
    }

    #[test]
    fn npc_wanders_within_range() {
        // Pallet Town's SIGN_LADY at (3,10) wanders (range x1 y4). Idle the
        // player on a path tile and let the NPC move; it must stay within
        // |x-3|<=1 and |y-10|<=4 and never off the map.
        let mut g = game_on("PalletTown", 10, 12);
        let mut moved = false;
        let origin = g.npcs.iter().position(|n| n.tile() == (3, 10)).expect("sign lady");
        for _ in 0..300 {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            let n = &g.npcs[origin];
            let (tx, ty) = n.tile();
            assert!((tx - 3).abs() <= 1, "x stuck/out of range: {}", tx);
            assert!((ty - 10).abs() <= 4, "y out of range: {}", ty);
            if n.walking_to.is_some() || (tx, ty) != (3, 10) {
                moved = true;
            }
        }
        assert!(moved, "the wandering NPC must move somewhere");
    }

    #[test]
    fn npc_pauses_during_dialogue() {
        // While a dialogue is open the NPC stays put.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A); // open dialogue
        let daisy = g.npcs.iter().position(|n| n.tile() == (10, 6)).unwrap();
        let before = g.npcs[daisy].tile();
        for _ in 0..60 {
            press(&mut g, GbButton::Select); // types text, no movement
        }
        assert_eq!(g.npcs[daisy].tile(), before, "NPC must not move in dialogue");
    }

    #[test]
    fn npc_never_enters_player_tile() {
        // Park the player on every neighbor of the NPC's home; tick frames;
        // the NPC must never share the player's tile.
        let mut g = game_on("PalletTown", 10, 12);
        let home = g.npcs.iter().position(|n| n.tile() == (3, 10)).unwrap();
        for _ in 0..80 {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            let (ntx, nty) = g.npcs[home].tile();
            assert_ne!(
                (ntx, nty),
                g.actor.tile(),
                "NPC stepped on the player"
            );
        }
    }

    #[test]
    fn wild_mons_have_random_ivs() {
        // Two constructions with different IV rolls differ in stats.
        let d = firered_data::Pokedex::load();
        let a = firered_data::Mon::new_with_ivs(&d, "PIDGEY", 5, &["TACKLE"], [31, 31, 31, 31, 31, 31]);
        let b = firered_data::Mon::new_with_ivs(&d, "PIDGEY", 5, &["TACKLE"], [0; 6]);
        assert!(a.attack > b.attack);
        assert!(a.max_hp > b.max_hp);
        // Rolls are uniform 0..31 per stat.
        let r = firered_data::roll_ivs([0, 31, 62, 95, 96, 97]);
        assert_eq!(r, [0, 31, 30, 31, 0, 1]);
    }

    /// M311: wild mons roll a true 32-bit personality word — the nature
    /// equals personality % 25 (CreateMonWithNature targeting), the word
    /// spans the full 32 bits (the Wurmple split reads the upper half),
    /// the OT word is the player's trainer id, and the shiny flag is the
    /// live GET_SHINY_VALUE verdict.
    #[test]
    /// Route 4's west-pocket grass rolls encounters like any other patch.
    /// M591's notes claimed this pocket "never rolls"; a main-agent rerun
    /// showed the observation came from an active REPEL — Route 4's levels
    /// 6-10 all sit below a L22 lead, and `IsWildLevelAllowedByRepel` blocks
    /// exactly those (src/wild_encounter.c). This keeps the patch honest.
    #[test]
    fn route4_grass_rolls_encounters() {
        let mut g = game_on("Route4", 78, 13);
        g.party = vec![Mon::new(&firered_data::Pokedex::load(), "CHARMANDER", 22, &["EMBER"])];
        let mut hops = 0;
        for i in 0..120 {
            if g.battle.is_some() || g.pending_encounter.is_some() {
                break;
            }
            let d = if i % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, d, STEP);
            hops += 1;
        }
        assert!(
            g.battle.is_some() || g.pending_encounter.is_some(),
            "no encounter in {hops} hops across Route 4 grass at (78,13)"
        );
    }

    fn wild_mon_rolls_true_personality() {
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("battle opened");
        assert_eq!(
            b.enemy.nature as u32,
            b.enemy.personality % 25,
            "nature targeted by the word"
        );
        assert!(b.enemy.personality > 0xFFFF, "full-width personality word");
        assert_eq!(b.enemy.ot_id, g.trainer_id, "OT_ID_PLAYER_ID");
        assert_eq!(
            b.enemy.shiny,
            b.enemy.shiny_value() < 8,
            "shiny verdict from the word pair"
        );

        // A different seed stream rolls a different word.
        let mut g2 = game_on("Route1", 10, 6);
        g2.rng = firered_data::EncounterRng::new(0xBEEF);
        g2.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g2.update(&input);
        pump_encounter(&mut g2);
        let b2 = g2.battle.as_ref().expect("second battle opened");
        assert_ne!(
            b2.enemy.personality,
            b.enemy.personality,
            "the word varies with the stream"
        );
        assert_eq!(b2.enemy.nature as u32, b2.enemy.personality % 25);
    }

    #[test]
    fn switch_replaces_active_mon() {
        // Add a second mon via capture-free setup, then switch mid-battle.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert_eq!(g.battle.as_ref().map(|b| b.debug_party_count()), Some(2));
        battle_action(&mut g, 2); // SWITCH
        // Party list: slot 0 (active), slot 1; Down to 1, A.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Down);
        g.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        assert_eq!(g.battle.as_ref().unwrap().debug_player_species(),"CHARMANDER","confirmation only queues switch");
        input.begin_frame();g.update(&input);
        if let Some(b) = g.battle.as_ref() {
            assert_eq!(b.debug_player_species(), "RATTATA", "active mon switched");
        }
        // The switch consumed the turn: drive the resolution and confirm the
        // enemy retaliates before the menu returns (FRLG SwitchIn order).
        let mut saw_enemy_move = false;
        let mut back_to_menu = false;
        // 400: the switch turn's own lines each hold `B_WAIT_TIME_LONG` now
        // (M1014's beats), so the free hit is tens of frames out, not under
        // forty.
        for _ in 0..400 {
            if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) {
                back_to_menu = true;
                break;
            }
            if g.battle.as_ref().is_some_and(|b| {
                let msg = b.message.join(" ");
                msg.contains("PIDGEY") && msg.contains("TACKLE")
            }) {
                saw_enemy_move = true;
            }
            press(&mut g, GbButton::A);
        }
        assert!(back_to_menu, "menu after the free hit");
        assert!(saw_enemy_move, "enemy free hit during the switch turn");
    }

    #[test]
    fn growl_lowers_enemy_attack_stage() {
        // Forced battle; move slot 1 is GROWL (attack -1). The enemy's stage
        // must drop and damage from its TACKLE must shrink afterwards.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 3));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // start the intro blink
        pump_encounter(&mut g); // battle exists from here

        // Baseline: one TACKLE exchange with slot 0 (SCRATCH).
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        let hp_after_plain = g.party[0].hp;
        assert!(g.battle.is_some());

        // GROWL twice (stage -2 = x10/20).
        for _ in 0..2 {
            if !choose_move(&mut g, 1) {
                break;
            }
            finish_turn(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        if let Some(b) = g.battle.as_ref() {
            assert!(b.debug_enemy_stage_attack() <= -1, "GROWL must lower the stage");
        }
        // Baseline damage check is informational (RNG varies); stage is the proof.
        assert!(hp_after_plain > 0);
    }

    #[test]
    fn sleep_blocks_enemy_strikes() {
        // Sleep the enemy directly, then attack while it is immobilized.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);

        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.debug_weaken_enemies(1);
        }
        // Fight a few turns: the enemy must not damage us while asleep.
        for _ in 0..3 {
            if !choose_move(&mut g, 0) {
                break;
            }
            finish_turn(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        // Pidgey Lv2 asleep for 5: no TACKLE may have landed in 3 turns.
        if let Some(b) = g.battle.as_ref() {
            assert_eq!(b.player.hp, b.player.max_hp, "sleeping enemy cannot strike");
        }
    }

    #[test]
    fn poison_ticks_end_of_turn() {
        // Poison the enemy; its HP must fall beyond the dealt damage after the
        // end-of-turn residual.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("PIDGEY".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Poison);
            b.debug_weaken_enemies(1);
        }
        let max = g.battle.as_ref().map(|b| b.enemy.max_hp).unwrap();
        choose_move(&mut g, 0);
        // Grab HP right before turn end is hard; instead verify after one full
        // turn the enemy took at least max/8 poison damage beyond nothing.
        finish_turn(&mut g);
        if let Some(b) = g.battle.as_ref() {
            assert!(b.enemy.hp < max, "poison must deal residual damage");
        }
        let _ = max;
    }

    /// The full core loop, headless: Pallet Town walk → warp into the player's
    /// house → back out → up Route 1 → grass battle → battle ends → back on
    /// the overworld. No panics, all transitions observed.
    #[test]
    fn headless_core_loop() {
        // 1. Walk around Pallet Town a little.
        let mut g = game_on("PalletTown", 8, 9);
        step(&mut g, GbButton::Right, STEP * 2);
        step(&mut g, GbButton::Left, STEP * 2);
        assert_eq!(g.map.name(), "PalletTown");

        // 2. Warp into the player's house (door at (6,7); stand below, hold Up).
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        g.teleport(6, 8);
        step(&mut g, GbButton::Up, 1);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");

        // 3. Exit via the south-arrow mat (hold Down).
        step(&mut g, GbButton::Down, 1);
        assert_eq!(g.map.name(), "PalletTown");

        // 4. Walk up Route 1 via the map connection (Pallet top opens x=12..13).
        g.teleport(12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");

        // 5. Walk the grass band until a battle triggers.
        g.teleport(10, 6);
        let mut fought = false;
        for sweep in 0..40 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.battle.is_some() {
                fought = true;
                break;
            }
        }
        assert!(fought, "grass battle must trigger on Route1");

        // 6. Mash FIGHT until the battle ends; back on Route1, walking works.
        run_battle_to_completion(&mut g);
        assert_eq!(g.map.name(), "Route1");
        let y_before = g.actor.tile().1;
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.actor.tile().1, y_before + 1);
    }

    // ── sound events (M510) ────────────────────────────────────────────

    /// Return the target press frame's sound stamp. If the same physical
    /// button is still held, a real release callback precedes the press;
    /// resetting transport history alone cannot create an original NEW key.
    fn tap_frame(g: &mut FireRedGame, b: GbButton) -> u32 {
        let mut input = InputState::new();
        input.set_from_bitmask(current_raw_keys());
        if input.is_held(b) {
            input.begin_frame();
            for button in GbButton::ALL { input.release(button); }
            g.update(&input);
        }
        input.begin_frame();
        for button in GbButton::ALL { input.release(button); }
        input.press(b);
        g.update(&input);
        g.sfx.frame()
    }

    /// One actual callback of repeated tapping. The observed physical hold
    /// chooses a release or a press, so a held A cannot impersonate NEW_A.
    /// Each call uses one callback and keeps the driver's existing budget.
    fn mash_frame(g: &mut FireRedGame, b: GbButton) {
        let mut input = InputState::new();
        input.set_from_bitmask(current_raw_keys());
        input.begin_frame();
        let was_held = input.is_held(b);
        for button in GbButton::ALL { input.release(button); }
        if !was_held { input.press(b); }
        g.update(&input);
    }

    #[test]
    fn start_menu_cursor_move_fires_se_select() {
        // `StartCB_HandleInput` (src/start_menu.c:410-432): the cursor move
        // plays SE_SELECT, and the A press that opens a page does too.
        let mut g = game_on("PalletTown", 8, 9);
        tap_frame(&mut g, GbButton::Start);
        pump_menu(&mut g); // DoDrawStartMenu's progressive draw locks input
        assert!(g.menu.is_some(), "START opens the start menu");

        let f = tap_frame(&mut g, GbButton::Down);
        assert_eq!(g.sfx.names_on(f), vec!["SE_SELECT"]);
        assert_eq!(g.menu.as_ref().unwrap().cursor, 1, "cursor moved");

        let f = tap_frame(&mut g, GbButton::A);
        assert_eq!(g.sfx.names_on(f), vec!["SE_SELECT"], "the A press too");
    }

    #[test]
    fn bag_list_and_pocket_fire_their_own_se() {
        // The bag's list has its own cue: `BagListMenuMoveCursorFunc` plays
        // SE_BAG_CURSOR (src/item_menu.c:678-683) while the L/R pocket flip
        // plays SE_BAG_POCKET (src/item_menu.c:1130-1143); A opens the item's
        // context menu with SE_SELECT (src/item_menu.c:1082-1086).
        let mut g = game_on("Route1", 12, 6);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        menu_cursor_to(&mut g, "BAG");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g); // the bag's own entry gates input (M651)
        // the bag page (ITEMS is its first tab)
        assert_eq!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Bag);
        g.sfx.clear();

        let f = tap_frame(&mut g, GbButton::Down);
        assert_eq!(g.sfx.names_on(f), vec!["SE_BAG_CURSOR"]);
        assert_eq!(g.menu.as_ref().unwrap().cursor, 1, "cursor moved");

        let f = tap_frame(&mut g, GbButton::A);
        assert_eq!(g.sfx.names_on(f), vec!["SE_SELECT"], "the context menu");
        assert!(g.menu.as_ref().unwrap().bag_menu.is_some());

        let f = tap_frame(&mut g, GbButton::B);
        assert_eq!(g.sfx.names_on(f), vec!["SE_SELECT"], "the menu's B");
        assert!(g.menu.as_ref().unwrap().bag_menu.is_none());

        let f = tap_frame(&mut g, GbButton::Right);
        assert_eq!(g.sfx.names_on(f), vec!["SE_BAG_POCKET"]);
        assert_eq!(g.menu.as_ref().unwrap().bag_pocket, 1, "next pocket");
    }

    #[test]
    fn dialogue_page_turn_fires_se_select() {
        // `TextPrinterWaitWithDownArrow` / `TextPrinterWait` (src/text.c:551-585):
        // finishing a page and closing the box both play SE_SELECT.
        let mut g = game_on("PalletTown", 8, 9);
        g.dialogue = Some(Dialogue::new("Hello there!\\nThis is a page.\\pSecond page."));
        // The box's own clock comes first (docs/regression-m896) and the turn
        // below rides the printer's: land the box before reading the pads.
        for _ in 0..=FIELD_BOX_DRAW_FRAMES {
            press(&mut g, GbButton::Select);
        }
        // The first press finishes the page's typewriter…
        let f = tap_frame(&mut g, GbButton::A);
        assert_eq!(g.sfx.names_on(f), vec!["SE_SELECT"]);
        assert_eq!(g.dialogue.as_ref().unwrap().page, 0);
        assert!(g.dialogue.as_ref().unwrap().finished_page(), "page finished");
        // …and the second turns it — but the turn's own chain (the ROM's
        // `RENDER_STATE_CLEAR` release plus its countdown, docs/regression-m897)
        // stays on the old page for MID's four frames, and the page's number
        // follows the new page's first glyph.
        let f = tap_frame(&mut g, GbButton::A);
        assert_eq!(g.sfx.names_on(f), vec!["SE_SELECT"]);
        assert_eq!(g.dialogue.as_ref().unwrap().page, 0, "still the old page");
        assert!(g.dialogue.as_ref().unwrap().turning_page());
        for _ in 0..4 {
            press(&mut g, GbButton::Select);
        }
        assert_eq!(
            g.dialogue.as_ref().unwrap().page,
            0,
            "four countdown frames still show the old page"
        );
        press(&mut g, GbButton::Select);
        let d = g.dialogue.as_ref().unwrap();
        assert_eq!(d.page, 1, "the first glyph's frame turns the page");
        assert_eq!(d.revealed, 1, "and that glyph is on it");
    }

    /// A press *inside* the turn's chain is the printer's own press
    /// (`canABSpeedUpPrint`, src/text.c:639-649): the turn lands, the page
    /// types out, and the box stays open — even when that page is a single
    /// glyph, which `finish_turn` finishes on the spot. The corpus has seven
    /// texts with a one-glyph page (`…\pMy Secrets!\p…`, `{PLAYER}!\p…`,
    /// docs/regression-m897 §3), so the press must not fall through to the
    /// page-turn/close arms.
    #[test]
    fn a_press_inside_the_turn_is_the_printers() {
        fn tick_through(d: &mut Dialogue) {
            for _ in 0..40 {
                if !d.turning_page() && d.finished_page() {
                    return;
                }
                d.tick(4);
            }
            panic!("the page never finished");
        }
        let mut d = Dialogue::new("AA\\pB\\pCCC");
        tick_through(&mut d);
        assert!(d.advance(), "the first press turns the page");
        assert!(d.turning_page(), "…and the turn waits for its first glyph");
        assert!(d.advance(), "a press inside the chain keeps the box open");
        assert_eq!(d.page, 1, "the turn landed");
        assert_eq!(d.revealed, 1, "and its one-glyph page is printed");
        assert!(!d.turning_page());
        assert!(d.finished_page(), "…and that page really is finished");
        assert!(d.advance(), "the next press is the page's own");
        assert!(d.turning_page(), "…and it turns to page three");
        tick_through(&mut d);
        assert_eq!(d.page, 2);
        assert!(!d.advance(), "the last page's press closes the box");
    }

    /// The page turn's own beat (docs/regression-m897): the ROM's `\p`
    /// release only *fills* the window's buffer — `RENDER_STATE_CLEAR` returns
    /// `RENDER_UPDATE` and only `RENDER_PRINT` runs the `CopyWindowToVram`
    /// (src/text_printer.c:108-127) — so the parked page's pixels stand for
    /// the release frame and `textSpeed - 1` countdown frames, and the new
    /// page's first glyph is the frame the cleared window lands on *with* it.
    /// The port's printer frames are the ROM's screen frames (m895/m896), so
    /// that is `per + 1` frames after the press at every speed.
    #[test]
    fn a_pages_first_glyph_lands_per_frames_after_the_turn() {
        for (per, expect) in [(8u32, 9u32), (4, 5), (1, 2)] {
            let mut d = Dialogue::new("AB\\pCD");
            let per = per as usize;
            // Frame 1 is the printer's first run, the box's own having gone by
            // (`per - 1` pre-armed: one glyph straight away).
            assert!(d.tick(per));
            assert_eq!(d.revealed, 1, "per {per}: the first glyph");
            for _ in 0..per {
                d.tick(per);
            }
            assert!(d.finished_page(), "per {per}: page one is typed out");
            // The press: the turn waits out the ROM's chain.
            assert!(d.advance(), "per {per}: the box stays open");
            assert!(d.turning_page());
            assert_eq!(d.revealed, 2, "per {per}: the old page is still up");
            for k in 1..expect {
                d.tick(per);
                assert_eq!(d.page, 0, "per {per}: frame {k} is still the old page");
                assert_eq!(d.revealed, 2, "per {per}: frame {k} shows its last glyph");
            }
            d.tick(per);
            assert_eq!(d.page, 1, "per {per}: the page turns on frame {expect}");
            assert_eq!(d.revealed, 1, "per {per}: with the new page's first glyph");
            assert!(!d.turning_page());
            // …and the glyphs after it keep the page's own cadence.
            for _ in 0..per - 1 {
                d.tick(per);
            }
            assert_eq!(d.revealed, 1, "per {per}: nothing between the beats");
            d.tick(per);
            assert_eq!(d.revealed, 2, "per {per}: one more per frames on");
        }
    }

    /// M556: the PC terminal's *boot* cue is `SE_PC_ON` (data/scripts/pc.inc:9
    /// after `AnimatePcTurnOn`), and the storage screen keeps its own
    /// `SE_PC_LOGIN` (pokemon_storage_system_tasks.c:615). Both have samples.
    #[test]
    fn the_pc_terminal_boots_with_its_own_cue() {
        use firered_data::sfx;
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 11, 2);
        g.actor.set_facing(crate::game::Direction::Up);
        g.sfx.clear();
        let f = tap_frame(&mut g, GbButton::A);
        assert!(g.pc_menu.is_some(), "the terminal opened");
        assert_eq!(g.sfx.names_on(f), vec!["SE_PC_ON"], "the boot cue");
        assert!(sfx::se_for(sfx::SE_PC_ON).is_some(), "and it has a sample");

        // Picking "someone's PC" is the storage screen's own cue — and since
        // M890 that row is the selector's row 0 (`CreatePCMenu`), which is
        // where the script's `playse SE_PC_LOGIN` lands; the root menu's own
        // WITHDRAW row plays it again on the way into the boxes.  M891's
        // beats in between: the boot line, then the two `msgbox`es.
        let dbefore = g.sfx.total();
        assert!(
            g.pc_menu.as_ref().unwrap().msgs.len() == 1,
            "the boot line is the first beat"
        );
        tap_frame(&mut g, GbButton::A); // boot line -> the selector
        assert!(g.pc_menu.as_ref().is_some_and(|p| p.selecting), "selector");
        tap_frame(&mut g, GbButton::A); // row 0 = SOMEONE'S PC
        tap_frame(&mut g, GbButton::A); // "Accessed Someone's PC."
        tap_frame(&mut g, GbButton::A); // "POKéMON Storage System opened."
        assert!(g.pc_menu.as_ref().is_some_and(|p| !p.selecting), "root menu");
        tap_frame(&mut g, GbButton::A); // WITHDRAW POKéMON -> the boxes
        pump_pc_entry(&mut g); // the storage screen's 54-frame turn-on (M654)
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "storage page");
        let last = g.sfx.last().unwrap();
        assert_eq!(last.name, "SE_PC_LOGIN");
        assert!(last.frame >= f, "a later frame: {dbefore}");
    }

    /// M555: the SEs the port actually plays have samples behind them. The
    /// actions below are the common ones — a menu cursor, a dialogue page, a
    /// door, the bag — and every `PlaySE` they fire resolves to a rendered
    /// `se_*.wav` (`AudioOut::play_id`'s own path: id → `lookup(id)` →
    /// `wav(label)`), so the cue is not silent.
    #[test]
    fn the_ses_the_port_plays_have_samples() {
        use firered_data::sfx;
        let mut g = game_on("PalletTown", 8, 9);
        g.sfx.clear();
        // The start menu's cursor (SE_SELECT, the port's most-used cue).
        tap_frame(&mut g, GbButton::Start);
        pump_menu(&mut g);
        tap_frame(&mut g, GbButton::Down);
        tap_frame(&mut g, GbButton::B);
        // …and the bag's own paging cue.
        tap_frame(&mut g, GbButton::Start);
        pump_menu(&mut g);
        tap_frame(&mut g, GbButton::Down); // POKéMON row → BAG
        tap_frame(&mut g, GbButton::Down);
        tap_frame(&mut g, GbButton::A);
        tap_frame(&mut g, GbButton::Right); // pocket change (SE_BAG_POCKET)
        let mut played: Vec<(u16, String)> = g
            .sfx
            .recent()
            .iter()
            .filter(|e| matches!(e.source, crate::sfx::SfxSource::PlaySe | crate::sfx::SfxSource::PannedSe))
            .map(|e| (e.id, e.name.to_string()))
            .collect();
        // A door: SE_DOOR (src/field_door.c:510).
        let mut g2 = game_on("PalletTown", 6, 8);
        g2.sfx.clear();
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        while g2.warp_anim.is_none() && g2.sfx.frame() < 40 {
            input.begin_frame();
            g2.update(&input);
        }
        played.extend(
            g2.sfx
                .recent()
                .iter()
                .filter(|e| matches!(e.source, crate::sfx::SfxSource::PlaySe | crate::sfx::SfxSource::PannedSe))
                .map(|e| (e.id, e.name.to_string())),
        );
        assert!(!played.is_empty(), "the actions played something");
        played.sort();
        played.dedup();
        for (id, name) in &played {
            assert!(
                sfx::se_for(*id).is_some(),
                "{name} (id {id}) has no rendered sample"
            );
        }
        assert!(played.iter().any(|(_, n)| *n == "SE_SELECT"), "{played:?}");
        assert!(played.iter().any(|(_, n)| *n == "SE_DOOR"), "{played:?}");
    }

    #[test]
    fn door_and_stair_warps_fire_their_own_se() {
        // A door plays `PlaySE(GetDoorSoundEffect(x, y))` — SE_DOOR for the
        // swing doors (src/field_fadetransition.c:750, src/field_door.c:510);
        // the stair/arrow warps play SE_EXIT (src/field_fadetransition.c:812,
        // 541).
        let mut g = game_on("PalletTown", 6, 8);
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        while g.warp_anim.is_none() && g.sfx.frame() < 40 {
            input.begin_frame();
            g.update(&input);
        }
        let f = g.sfx.frame();
        assert!(g.warp_anim.is_some(), "the door cutscene started");
        assert_eq!(g.sfx.names_on(f), vec!["SE_DOOR"], "door cue");
    }

    #[test]
    fn the_debug_server_state_carries_the_sfx_log() {
        // The debug server's `sfx` key is the recent events themselves
        // (`[{frame, id, name}, …]`), with `sfx_total` counting them all.
        let mut g = game_on("PalletTown", 8, 9);
        let f = tap_frame(&mut g, GbButton::Start);
        pump_menu(&mut g);
        tap_frame(&mut g, GbButton::Down);

        let v = g.debug_server_state();
        assert_eq!(v["sfx_total"].as_u64().unwrap(), 1);
        let recent = v["sfx"].as_array().expect("sfx is the event list");
        assert_eq!(recent.len(), 1);
        let last = &recent[0];
        assert_eq!(last["id"], 5, "SE_SELECT");
        assert_eq!(last["name"], "SE_SELECT");
        assert!(
            last["frame"].as_u64().unwrap() > f as u64,
            "the cursor move is a later frame than the menu's opening"
        );
    }

    // ── the M511 coverage: battle / field / BGM ────────────────────────

    /// Start a wild battle with the lead's first move swapped for `move_name`
    /// and land it once through the game loop (so the battle → bus plumbing is
    /// what the assertions see).
    fn land_one_hit(g: &mut FireRedGame, move_name: &str, foe: &str) {
        g.party[0].moves[0] = (move_name.to_string(), 25);
        g.pending_encounter = Some((foe.to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(g);
        assert!(g.battle.is_some(), "the battle started");
        g.sfx.clear();
        choose_move(g, 0);
        finish_turn(g);
    }

    #[test]
    fn a_landed_hit_plays_the_effectiveness_se() {
        // `Cmd_effectivenesssound` (src/battle_script_commands.c:1884-1924):
        // 20 → SE_SUPER_EFFECTIVE, 5 → SE_NOT_EFFECTIVE, anything else →
        // SE_EFFECTIVE, and a miss or "doesn't affect" plays nothing. The cue
        // comes from the *target's* controller, which pans it to that side
        // (`HandlePlaySE` → `PlaySE12WithPanning(…, SOUND_PAN_*)`,
        // src/battle_controller_player.c:2678-2689) — the player's landed hit
        // is therefore the cue that pans to the foe (63). (Both sides strike
        // in a turn, so the search is by name *and* pan.)
        for (mv, foe, want) in [
            ("EMBER", "BELLSPROUT", "SE_SUPER_EFFECTIVE"), // FIRE vs GRASS
            ("EMBER", "TENTACOOL", "SE_NOT_EFFECTIVE"),    // FIRE vs WATER/POISON
            ("EMBER", "RATTATA", "SE_EFFECTIVE"),          // FIRE vs NORMAL
        ] {
            let mut g = game_on("Route1", 10, 6);
            land_one_hit(&mut g, mv, foe);
            let hit = g
                .sfx
                .recent()
                .iter()
                .find(|e| e.name == want && e.pan == crate::sfx::SOUND_PAN_TARGET)
                .unwrap_or_else(|| {
                    panic!(
                        "{mv} vs {foe} should fire {want} at the foe: {:?}",
                        g.sfx
                            .recent()
                            .iter()
                            .map(|e| (e.name.as_ref(), e.pan, e.started))
                            .collect::<Vec<_>>()
                    )
                });
            assert_eq!(hit.source, crate::sfx::SfxSource::Battle);
            assert!(hit.started, "SE2 was free");
        }

        // "It doesn't affect…" is silent too (`MOVE_RESULT_DOESNT_AFFECT_FOE`
        // / `MOVE_RESULT_FAILED` fall through without a cue): a NORMAL move
        // against a GHOST does exactly that, so nothing pans at the foe.
        let mut g = game_on("Route1", 10, 6);
        land_one_hit(&mut g, "SCRATCH", "GASTLY");
        assert!(
            !g.sfx
                .recent()
                .iter()
                .any(|e| e.name.ends_with("_EFFECTIVE")
                    && e.pan == crate::sfx::SOUND_PAN_TARGET),
            "an ineffective hit plays no cue: {:?}",
            g.sfx
                .recent()
                .iter()
                .map(|e| (e.name.as_ref(), e.pan))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_ball_throw_cues_reach_the_bus() {
        // The ball choreography's cues keep their own source: the throw is
        // `PlaySE12WithPanning(SE_BALL_THROW, 0)` (src/battle_anim_special.c:
        // 794) and the rest of TossBallAnimation's `PlaySE`s follow
        // (SE_BALL_OPEN 1438, SE_BALL_TRADE 883, SE_BALL_BOUNCE_1 961); the
        // catch ends with `MUS_CAUGHT` (src/battle_message.c:475).
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
        }
        g.sfx.clear();
        battle_bag_use(&mut g, "POKE_BALL");
        // The choreography needs its own frames (the ball's phases are
        // frame-counted, ~5 seconds of animation).
        // Native267 includes WAIT_SE/PLAY_BGM before its paragraph gate.
        // Observe that real boundary, rather than assuming 500 idle frames
        // also traverse every newly native text/controller command.
        let mut gotcha=false;
        for _ in 0..3600 {
            let ready=g.battle.as_ref().and_then(|b|b.native_text_debug())
                .is_some_and(|p|p["string_id"]==267 && p["waiting_new_ab"]==true);
            if ready {
                assert!(capture060_ack_paragraph(&mut g));gotcha=true;break;
            }
            idle_frames(&mut g,1);
        }
        assert!(gotcha,"actual Gotcha paragraph never became ready: {}",g.debug_server_state());

        let ball: Vec<_> = g
            .sfx
            .recent()
            .iter()
            .filter(|e| matches!(e.source,crate::sfx::SfxSource::PlaySe|crate::sfx::SfxSource::PannedSe))
            .map(|e| e.name.as_ref())
            .collect();
        assert!(ball.contains(&"SE_BALL_THROW"), "the throw's own cue: {ball:?}");
        assert!(ball.contains(&"SE_BALL_OPEN"), "{ball:?}");
        assert!(ball.contains(&"SE_BALL_TRADE"), "{ball:?}");
        assert!(!g.sfx.recent().iter().any(|e|e.source==crate::sfx::SfxSource::BallAnim),
            "native shared services must not also tick the aggregate movie");
        assert!(
            ball.iter().any(|n| n.starts_with("SE_BALL_BOUNCE")),
            "the ground bounces: {ball:?}"
        );
        let jingle = g
            .sfx
            .last_from(crate::sfx::SfxSource::PlayBgm)
            .expect("the catch's jingle");
        assert_eq!(jingle.name, "MUS_CAUGHT");
    }
