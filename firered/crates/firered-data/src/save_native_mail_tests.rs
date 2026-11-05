#[test]
fn native_mail_save_retains_raw_bank_and_independent_references_in_every_mon_container() {
    let mut state = sample_state();
    let bank = crate::native_mail::NativeMailBank(std::array::from_fn(|slot| {
        let mut raw = std::array::from_fn(|i| (slot * 43 + i * 29) as u8);
        if slot % 2 == 0 {
            raw[32..34].fill(0);
        }
        crate::native_mail::NativeMail(raw)
    }));
    state.native_mail = Some(bank.clone());
    state.party[0].mail_id = Some(4);
    state.party[0].mail = Some(crate::pokedex::MonMail::new(vec![
        "PSYCHIC".into(),
        "".into(),
        "unresolved identity".into(),
        "NONE".into(),
        "".into(),
        "".into(),
        "".into(),
        "".into(),
        "".into(),
        "overflow".into(),
    ]));
    let mon = state.party[0].clone();
    state.pc_mons = vec![mon.clone()];
    state.pc_boxes[0].mons = vec![mon.clone()];
    state.pc_boxes[0].slot_positions = vec![29];
    state.daycare = Some(DaycareSlot {
        mail: None,
        mon: mon.clone(),
        steps: 9,
    });
    state.daycare2 = Some(DaycareSlot {
        mail: None,
        mon: mon.clone(),
        steps: 13,
    });
    state.daycare_egg = Some(mon);
    let before_json = state.to_json();
    let restored = SaveState::from_json(&before_json).unwrap();
    assert_eq!(restored, state);
    assert_eq!(restored.native_mail, Some(bank));
    assert_eq!(restored.to_json(), before_json);
}

#[test]
fn native_mail_save_legacy_absence_does_not_invent_bank_sender_or_word_ids() {
    let mut state = sample_state();
    state.party[0].held_item = Some("ORANGE_MAIL".into());
    state.party[0].mail_id = None;
    let words = vec![
        "PSYCHIC".into(),
        "".into(),
        "unknown spelling".into(),
        "NONE".into(),
    ];
    state.party[0].mail = Some(crate::pokedex::MonMail::new(words.clone()));
    let value = serde_json::to_value(&state).unwrap();
    assert!(value.get("native_mail").is_none());
    assert!(value["party"][0].get("mail_id").is_none());
    let restored = SaveState::from_json(&value.to_string()).unwrap();
    assert_eq!(restored.native_mail, None);
    assert_eq!(restored.party[0].mail_id, None);
    assert_eq!(restored.party[0].mail.as_ref().unwrap().words, words);
    assert_eq!(restored, state);
    // An explicitly present bank is retained even if a legacy holder's slot
    // is unknown; neither representation may fabricate the missing link.
    state.native_mail = Some(crate::native_mail::NativeMailBank::cleared());
    let restored = SaveState::from_json(&state.to_json()).unwrap();
    assert_eq!(restored, state);
    assert_eq!(restored.party[0].mail_id, None);
    // Conversely, retain an explicit raw reference with an absent bank.
    state.native_mail = None;
    state.party[0].mail_id = Some(15);
    assert_eq!(SaveState::from_json(&state.to_json()).unwrap(), state);
}

#[test]
fn native_mail_save_rejects_malformed_bank_instead_of_discarding_it() {
    let state = sample_state();
    for length in [0, 6, 15, 17] {
        let mut bad = serde_json::to_value(&state).unwrap();
        bad["native_mail"] = serde_json::json!(vec![vec![0; 34]; length]);
        assert!(
            SaveState::from_json(&bad.to_string()).is_err(),
            "bank {length}"
        );
    }
    for length in [0, 33, 35] {
        let mut bad = serde_json::to_value(&state).unwrap();
        bad["native_mail"] = serde_json::json!(vec![vec![0; 34]; 16]);
        bad["native_mail"][5] = serde_json::json!(vec![0; length]);
        assert!(
            SaveState::from_json(&bad.to_string()).is_err(),
            "record {length}"
        );
    }
    for value in [
        serde_json::json!(-1),
        serde_json::json!(256),
        serde_json::json!(true),
    ] {
        let mut bad = serde_json::to_value(&state).unwrap();
        bad["native_mail"] = serde_json::json!(vec![vec![0; 34]; 16]);
        bad["native_mail"][15][33] = value;
        assert!(SaveState::from_json(&bad.to_string()).is_err());
    }
}
