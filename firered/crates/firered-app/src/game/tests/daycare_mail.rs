fn daycare_letter(item: u16, species: u16, sender: u8) -> firered_data::native_mail::NativeMail {
    let mut raw = firered_data::native_mail::NativeMail::cleared();
    raw.set_item(item);
    raw.set_species(species);
    // Original GREETINGS:HELLO, PEOPLE:FRIEND, GREETINGS:THANKS.
    raw.set_words([
        2063, 2611, 2048, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff,
    ]);
    raw.0[18..26].copy_from_slice(&[sender, 0xbb, 0xc6, 0xd0, 0xc3, 0xc8, 0xff, 0x66]);
    raw.0[26..30].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);
    raw
}

#[test]
fn daycare_mail_actual_counter_save_continue_and_party_read_keep_original_letter() {
    let mut g = daycare_counter();
    let original = daycare_letter(127, 4, 0xbd); // BEAD MAIL from CALVIN
    g.party[0].held_item = Some("BEAD_MAIL".into());
    g.party[0].mail_id = Some(0);
    g.native_mail.as_mut().unwrap().0[0] = original;
    daycare_open_picker(&mut g);
    field082_tap(&mut g, GbButton::A);
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "boarding a mon with native mail");
    let slot = g.daycare.as_ref().unwrap();
    assert_eq!(slot.mail.as_ref().unwrap().message, original);
    assert_eq!(slot.mon.held_item, None);
    assert_eq!(slot.mon.mail_id, Some(0xff));
    let mut freed = original;
    freed.set_item(0);
    assert_eq!(g.native_mail.as_ref().unwrap().0[0], freed);

    // A later-visit checkpoint has another party member using the old slot.
    // Its allocation goes through the same native bank used by letter writing.
    let mut checkpoint = g.to_save();
    let mut holder = g.mail_mon_snapshot(0).unwrap();
    let other = daycare_letter(121, 16, 0xbb);
    assert_eq!(
        checkpoint.native_mail.as_mut().unwrap().give_foreign(
            &mut holder,
            &g.native_mail_owner(),
            other,
            &mut Vec::new()
        ),
        0
    );
    checkpoint.party[0].held_item = Some("ORANGE_MAIL".into());
    checkpoint.party[0].mail_id = Some(holder.mail_id);
    g.load_save(&SaveState::from_json(&checkpoint.to_json()).unwrap());
    let money = g.money;
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "retrieve the mon with saved mail");
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "restore the letter after paid pickup");
    assert_eq!(g.money, money - 100);
    assert!(g.daycare.is_none());
    assert_eq!(g.party[1].held_item.as_deref(), Some("BEAD_MAIL"));
    assert_eq!(g.party[1].mail_id, Some(1));
    assert_eq!(g.native_mail.as_ref().unwrap().0[0], other);
    assert_eq!(g.native_mail.as_ref().unwrap().0[1], original);

    // START -> POKéMON -> selected mon -> MAIL -> READ, using actual inputs.
    press(&mut g, GbButton::Start);
    menu_cursor_to(&mut g, "POKéMON");
    press(&mut g, GbButton::A);
    pump_menu_entry(&mut g);
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::A);
    let refs: Vec<_> = g.party.iter().collect();
    let rows = g.menu.as_ref().unwrap().field_party_actions(&refs);
    let row = rows.iter().position(|(label, _)| label == "MAIL").unwrap();
    for _ in 0..row {
        press(&mut g, GbButton::Down);
    }
    press(&mut g, GbButton::A);
    press(&mut g, GbButton::A);
    for _ in 0..100 {
        if g.native_mail_view.as_ref().is_some_and(|view| {
            view.reader.debug_snapshot()["show_callback"] == "ShowMailCB_WaitButton"
        }) {
            break;
        }
        g.update(&InputState::default());
    }
    let shown = g
        .native_mail_view
        .as_ref()
        .expect("the native reader opens")
        .reader
        .debug_snapshot();
    assert_eq!(shown["show_callback"], "ShowMailCB_WaitButton");
    assert_eq!(
        shown["author_bytes"][0], 0xbd,
        "saved author, not the current player"
    );
    let printed = shown["line_bytes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            let bytes: Vec<_> = line
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.as_u64().unwrap() as u8)
                .collect();
            field082_decode(&bytes)
        })
        .collect::<Vec<_>>()
        .join(" ");
    for word in ["HELLO", "FRIEND", "THANKS"] {
        assert!(printed.contains(word), "{printed}");
    }
    let bank = g.native_mail.clone();
    daycare_capture(&mut g, "daycare-restored-letter");
    assert_eq!(g.native_mail, bank);
    press(&mut g, GbButton::B);
    for _ in 0..100 {
        if g.native_mail_view.is_none() {
            break;
        }
        g.update(&InputState::default());
    }
    assert!(g.native_mail_view.is_none());
    assert_eq!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::MonMenu
    );
    assert_eq!(g.native_mail, bank);
}

#[test]
fn daycare_mail_four_island_shift_keeps_each_letter_and_route5_ownership() {
    let mut g = daycare_counter();
    g.party
        .push(Mon::new(&g.pokedex, "ODDISH", 12, &["ABSORB"]));
    g.party
        .push(Mon::new(&g.pokedex, "PARAS", 15, &["SCRATCH"]));
    let originals: Vec<_> = (0..3)
        .map(|i| daycare_letter(121 + i, 1 + i, 0xbb + i as u8))
        .collect();
    for (i, raw) in originals.iter().enumerate() {
        let mon = &mut g.party[i + 1];
        mon.held_item = Some(["ORANGE_MAIL", "HARBOR_MAIL", "GLITTER_MAIL"][i].into());
        mon.mail_id = Some(i as u8);
        g.native_mail.as_mut().unwrap().0[i] = *raw;
    }
    g.vars.set("VAR_0x8004", 1);
    assert_eq!(g.value_special("PutMonInRoute5Daycare"), Some(0));
    for _ in 0..2 {
        assert_eq!(g.value_special("StoreSelectedPokemonInDaycare"), Some(0));
    }
    let route5 = g.daycare.clone();
    let second = g.daycare2.clone();
    assert_eq!(
        g.daycare_four_island
            .as_ref()
            .unwrap()
            .mail
            .as_ref()
            .unwrap()
            .message,
        originals[1]
    );
    let checkpoint = SaveState::from_json(&g.to_save().to_json()).unwrap();
    g.load_save(&checkpoint);
    g.vars.set("VAR_0x8004", 0);
    g.value_special("TakePokemonFromDaycare").unwrap();
    assert_eq!(g.daycare_four_island, second);
    assert_eq!(g.daycare, route5);
    assert_eq!(g.native_mail.as_ref().unwrap().0[0], originals[1]);
    g.value_special("TakePokemonFromRoute5Daycare").unwrap();
    assert_eq!(g.native_mail.as_ref().unwrap().0[1], originals[0]);
    assert_eq!(g.daycare_four_island, second);
    g.value_special("TakePokemonFromDaycare").unwrap();
    assert_eq!(g.native_mail.as_ref().unwrap().0[2], originals[2]);
    assert!(g.daycare.is_none() && g.daycare_four_island.is_none() && g.daycare2.is_none());
    assert_eq!(
        g.party.iter().map(|mon| mon.mail_id).collect::<Vec<_>>(),
        [Some(0xff), Some(0), Some(1), Some(2)]
    );
}

#[test]
fn daycare_mail_legacy_inline_letter_is_not_reencoded_or_assigned_a_bank_slot() {
    let mut g = daycare_counter();
    g.party[0].held_item = Some("ORANGE_MAIL".into());
    g.party[0].mail_id = None;
    g.party[0].mail = Some(firered_data::pokedex::MonMail::new(vec![
        "unresolved".into(),
        "".into(),
        "NONE".into(),
    ]));
    g.native_mail = None;
    let before = g.party[0].clone();
    g.vars.set("VAR_0x8004", 0);
    g.value_special("PutMonInRoute5Daycare").unwrap();
    assert!(g.daycare.as_ref().unwrap().mail.is_none());
    let checkpoint = SaveState::from_json(&g.to_save().to_json()).unwrap();
    g.load_save(&checkpoint);
    g.value_special("TakePokemonFromRoute5Daycare").unwrap();
    assert_eq!(g.party.last().unwrap(), &before);
    assert!(g.native_mail.is_none());
}

#[test]
fn daycare_mail_invalid_full_party_bank_stops_pickup_before_the_fee() {
    let mut g = daycare_counter();
    g.party[0].held_item = Some("ORANGE_MAIL".into());
    g.party[0].mail_id = Some(0);
    g.native_mail.as_mut().unwrap().0[0] = daycare_letter(121, 4, 0xbd);
    g.vars.set("VAR_0x8004", 0);
    g.value_special("PutMonInRoute5Daycare").unwrap();
    // An imported invalid checkpoint has six allocated letters and only one
    // party mon. It cannot occur after normal StorePokemonInDaycare.
    for record in &mut g.native_mail.as_mut().unwrap().0[..6] {
        record.set_item(121);
    }
    let before = (
        g.daycare.clone(),
        g.party.clone(),
        g.native_mail.clone(),
        g.money,
    );
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "pickup with an invalid imported bank");
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "failed mail restore stops the fee script");
    assert_eq!(
        (
            g.daycare.clone(),
            g.party.clone(),
            g.native_mail.clone(),
            g.money
        ),
        before
    );
    assert_eq!(
        g.notice.as_deref(),
        Some("The MAIL couldn't be transferred.")
    );
}
