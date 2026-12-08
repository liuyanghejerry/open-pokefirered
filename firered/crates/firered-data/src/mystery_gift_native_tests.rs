use super::*;

const AURORA: &[u8; 1420] = include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-eng-us.wc3");
const MYSTIC: &[u8; 1420] = include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-eng-us.wc3");

#[test]
fn saved_wonder_news_uses_the_full_crc_and_only_changes_reward_metadata() {
    let mut original = MysteryGiftSave876::cleared();
    original.0[4..6].copy_from_slice(&1u16.to_le_bytes());
    let crc = u32::from(calc_crc16(&original.0[4..0x1c0]));
    original.0[..4].copy_from_slice(&crc.to_le_bytes());
    assert!(original.validate_saved_wonder_news());
    original.0[0x340] = 2;
    original.0[0x341] = 16; // RAZZ BERRY
    let mut invalid = original.clone();
    invalid.0[3] = 1;
    let before = invalid.clone();
    assert_eq!(invalid.wonder_news_reward(true), (0, None));
    assert_eq!(invalid, before);
    let before = original.clone();
    assert_eq!(original.wonder_news_reward(false), (0, None));
    assert_eq!(original, before);
    let mut expected = original.clone();
    expected.0[0x340] = 1 << 5;
    expected.0[0x341] = 0;
    assert_eq!(original.wonder_news_reward(true), (2, Some(148)));
    assert_eq!(original, expected);
    assert_eq!(original.wonder_news_reward(true), (3, None));
    assert_eq!(original, expected);
}

#[test]
fn fifth_wonder_news_reward_blocks_a_queued_gift_until_the_five_hundredth_step() {
    let mut gift = MysteryGiftSave876::cleared();
    gift.0[4] = 1;
    let crc = u32::from(calc_crc16(&gift.0[4..0x1c0]));
    gift.0[..4].copy_from_slice(&crc.to_le_bytes());
    for (i, branch) in [4, 4, 4, 5, 4].into_iter().enumerate() {
        gift.0[0x340] |= 3; // another send, as already recorded in the save
        gift.0[0x341] = 1;
        assert_eq!(gift.advance_wonder_news_steps(0), None);
        assert_eq!(gift.wonder_news_reward(true), (branch, Some(133)));
        assert_eq!(usize::from(gift.0[0x340] >> 5), i + 1);
    }
    gift.0[0x340] |= 1; // a friend receipt waiting behind the limit
    gift.0[0x341] = 18;
    assert_eq!(gift.wonder_news_reward(true), (6, None));
    for step in 0..499 {
        assert_eq!(gift.advance_wonder_news_steps(step), Some(step + 1));
    }
    assert_eq!(gift.wonder_news_reward(true), (6, None));
    assert_eq!(gift.advance_wonder_news_steps(499), Some(0));
    assert_eq!(gift.0[0x340], 5);
    assert_eq!(gift.wonder_news_reward(true), (1, Some(150)));
}

#[test]
fn original_c_received_card_and_ram_banks_match_both_preserved_us_cards() {
    let cases: [(&[u8; 1420], u16, u32, &[u8; 876], &[u8; 1004]); 2] = [
        (AURORA, 0xd06c, 0x755b,
            include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-native-receive-gift-bank.bin"),
            include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-native-receive-ram.original-c.bin")),
        (MYSTIC, 0xd0f2, 0x0884,
            include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-native-receive-gift-bank.bin"),
            include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-native-receive-ram.original-c.bin")),
    ];
    for (packet, card_crc, ram_crc, gift_expected, ram_expected) in cases {
        let receipt = Wc3Receipt::parse(packet).unwrap();
        assert_eq!(calc_crc16(receipt.card), card_crc);
        let donor = RamScript1004(Box::new(*receipt.donor_ram));
        assert!(!donor.validate(), "donor tool CRC must not redefine original C");
        assert_eq!(donor.calculate_checksum(), ram_crc);
        let mut gift = MysteryGiftSave876::cleared();
        let mut ram = RamScript1004::cleared();
        assert!(receipt.receive(&mut gift, &mut ram));
        assert_eq!(&*gift.0, gift_expected, "native card, metadata, IDs and questionnaire byte layout");
        assert_eq!(&*ram.0, ram_expected, "frozen original C emitted these 1004 bytes");
        assert!(gift.validate_saved_wonder_card(&ram));
        assert_eq!(gift.saved_ram_script_if_valid(&ram).unwrap(), receipt.script);
    }
}

#[test]
fn original_validator_keeps_full_u32_crc_and_does_not_validate_icon_or_metadata_crc() {
    let receipt = Wc3Receipt::parse(AURORA).unwrap();
    assert_eq!(WonderCardRef(receipt.card).icon_species(), 0xffff);
    assert!(WonderCardRef(receipt.card).validate());
    let mut gift = MysteryGiftSave876::cleared();
    let mut ram = RamScript1004::cleared();
    assert!(receipt.receive(&mut gift, &mut ram));
    assert_eq!(gift.card().flag_id(), 1000);
    assert_eq!(gift.card().background(), 2);
    gift.0[0x310..0x314].copy_from_slice(&0xdeadbeefu32.to_le_bytes());
    assert!(gift.validate_saved_wonder_card(&ram), "C does not inspect metadata CRC here");
    gift.0[0x1c2] = 1;
    assert!(!gift.validate_saved_wonder_card(&ram), "cardCrc is compared as u32");
    assert!(gift.saved_ram_script_if_valid(&ram).is_none());
}

#[test]
fn native_field_limits_are_exact_and_invalid_save_never_clears_previous_banks() {
    let receipt = Wc3Receipt::parse(AURORA).unwrap();
    let mut gift = MysteryGiftSave876(Box::new(std::array::from_fn(|i| (i * 13 + 7) as u8)));
    let mut ram = RamScript1004(Box::new(std::array::from_fn(|i| (i * 17 + 9) as u8)));
    for (offset, value) in [(0, 0), (8, 3), (8, 8 << 2), (8, 3 << 6), (9, 8)] {
        let mut card = *receipt.card;
        if offset == 0 { card[..2].fill(0); } else { card[offset] = value; }
        let before = (gift.clone(), ram.clone());
        assert!(!gift.save_wonder_card(&card, &mut ram));
        assert_eq!((gift.clone(), ram.clone()), before);
    }
    let mut card = *receipt.card;
    card[..2].copy_from_slice(&0xffffu16.to_le_bytes());
    card[8] = 2 | (7 << 2) | (2 << 6);
    card[9] = 7;
    assert!(WonderCardRef(&card).validate(), "flag range applies to receipt lookup, not field validation");
    assert!(gift.save_wonder_card(&card, &mut ram));
    assert_eq!(ram, RamScript1004::cleared(), "SaveWonderCard clears the old RAM before its later receive");
}

#[test]
fn receive_and_discard_clear_only_card_related_regions_and_keep_questionnaire_news_padding() {
    let receipt = Wc3Receipt::parse(MYSTIC).unwrap();
    let mut gift = MysteryGiftSave876(Box::new(std::array::from_fn(|i| (i * 19 + 23) as u8)));
    let original = gift.clone();
    let mut ram = RamScript1004(Box::new([0xaa; 1004]));
    assert!(receipt.receive(&mut gift, &mut ram));
    assert_eq!(&gift.0[..0x1c0], &original.0[..0x1c0]);
    assert_eq!(&gift.0[0x338..0x344], &original.0[0x338..0x344]);
    assert_eq!(&gift.0[0x344..], &[0; 40]);
    assert_eq!(&gift.0[0x310..0x31a], &[0; 10]);
    assert_eq!(&gift.0[0x31a..0x31c], &0xffffu16.to_le_bytes());
    gift.clear_saved_wonder_card_and_related(&mut ram);
    assert_eq!(&gift.0[0x1c0..0x338], &[0; 376]);
    assert_eq!(&gift.0[..0x1c0], &original.0[..0x1c0]);
    assert_eq!(&gift.0[0x338..0x344], &original.0[0x338..0x344]);
    assert_eq!(ram, RamScript1004::cleared());
    assert_eq!(MYSTERY_GIFT_TEMP_FLAGS, std::array::from_fn(|i| 0x3d8 + i as u16));
    assert!(!MYSTERY_GIFT_TEMP_FLAGS.contains(&0x2a7));
    assert_eq!(received_gift_flag(1000), Some(0x2a7));
    assert_eq!(received_gift_flag(1019), Some(0x2ba));
    assert_eq!(received_gift_flag(1020), None);
    assert_eq!(received_gift_flag(999), None);
}

#[test]
fn clear_initializes_four_ffff_words_and_word_edits_preserve_all_other_bytes() {
    let fresh = MysteryGiftSave876::cleared();
    assert_eq!(fresh.questionnaire_words(), [0xffff; 4]);
    assert!(fresh.0[..0x338].iter().all(|b| *b == 0));
    assert!(fresh.0[0x340..].iter().all(|b| *b == 0));
    let mut opaque = MysteryGiftSave876(Box::new(std::array::from_fn(|i| i as u8)));
    let before = opaque.clone();
    opaque.set_questionnaire_words([0, 0xffff, 0xabcd, 1]);
    assert_eq!(opaque.questionnaire_words(), [0, 0xffff, 0xabcd, 1]);
    assert_eq!(&opaque.0[..0x338], &before.0[..0x338]);
    assert_eq!(&opaque.0[0x340..], &before.0[0x340..]);
    opaque.clear();
    assert_eq!(opaque, fresh);
}

#[test]
fn receive_envelope_rejects_wrong_width_card_crc_and_fields_before_mutation() {
    for length in [0, 1419, 1421] { assert!(Wc3Receipt::parse(&vec![0; length]).is_err()); }
    let mut packet = *AURORA;
    packet[2] = 1;
    assert!(Wc3Receipt::parse(&packet).is_err(), "u32 CRC high bits are significant");
    packet = *AURORA;
    packet[4 + 9] = 8;
    let crc = u32::from(calc_crc16(&packet[4..336]));
    packet[..4].copy_from_slice(&crc.to_le_bytes());
    assert!(Wc3Receipt::parse(&packet).is_err());
    packet = *AURORA;
    packet[336..424].fill(0xa5);
    packet[1419] = 0x73;
    let receipt = Wc3Receipt::parse(&packet).unwrap();
    let mut gift = MysteryGiftSave876::cleared();
    let mut ram = RamScript1004::cleared();
    assert!(receipt.receive(&mut gift, &mut ram), "receive uses only packet card and script, not donor header/metadata");
    assert!(gift.validate_saved_wonder_card(&ram));
    assert_eq!(ram.0[1003], 0);
}

#[test]
fn raw_banks_serialize_every_byte_without_repair_and_enforce_exact_width() {
    let gift = MysteryGiftSave876(Box::new(std::array::from_fn(|i| (i * 37) as u8)));
    let ram = RamScript1004(Box::new(std::array::from_fn(|i| (i * 43) as u8)));
    let gift_json = serde_json::to_string(&gift).unwrap();
    let ram_json = serde_json::to_string(&ram).unwrap();
    assert_eq!(serde_json::from_str::<MysteryGiftSave876>(&gift_json).unwrap(), gift);
    assert_eq!(serde_json::from_str::<RamScript1004>(&ram_json).unwrap(), ram);
    for length in [875, 877] { assert!(serde_json::from_value::<MysteryGiftSave876>(serde_json::json!(vec![0; length])).is_err()); }
    for length in [1003, 1005] { assert!(serde_json::from_value::<RamScript1004>(serde_json::json!(vec![0; length])).is_err()); }
    let mut bytes = serde_json::to_value(&gift).unwrap(); bytes[3] = serde_json::json!(256);
    assert!(serde_json::from_value::<MysteryGiftSave876>(bytes).is_err());
}

#[test]
fn stamp_card_records_unique_species_tid_pairs_up_to_max_stamps_and_send_type_1_disables_resend() {
    let receipt = Wc3Receipt::parse(AURORA).unwrap();
    let mut card = *receipt.card;
    // card_type = 1 (STAMP), bg = 2, sendType = 2 (shareable unlimited), maxStamps = 3
    card[8] = CARD_TYPE_STAMP | (2 << 2) | (SEND_TYPE_ALLOWED_ALWAYS << 6);
    card[9] = 3;
    let mut gift = MysteryGiftSave876::cleared();
    let mut ram = RamScript1004::cleared();
    assert!(gift.save_wonder_card(&card, &mut ram));
    ram.init_no_object_event(receipt.script);
    assert!(gift.validate_saved_wonder_card(&ram));
    assert_eq!(gift.card().send_type(), SEND_TYPE_ALLOWED_ALWAYS);
    assert_eq!(gift.card().max_stamps(), 3);
    assert_eq!(gift.num_stamps(), 0);
    assert!(!gift.is_stamp_card_complete());

    assert_eq!(gift.try_save_stamp(25, 0x1111), StampResult::Added);
    assert_eq!(gift.try_save_stamp(25, 0x1111), StampResult::AlreadyHad);
    // Same species with distinct trainer ID is accepted; same trainer ID with distinct species completes 3/3.
    assert_eq!(gift.try_save_stamp(25, 0x2222), StampResult::Added);
    assert_eq!(gift.try_save_stamp(133, 0x1111), StampResult::AddedComplete);
    assert_eq!(gift.num_stamps(), 3);
    assert!(gift.is_stamp_card_complete());
    assert_eq!(
        gift.stamps(),
        vec![(25, 0x1111), (25, 0x2222), (133, 0x1111)]
    );
    assert_eq!(gift.try_save_stamp(150, 0x3333), StampResult::Full);
    assert_eq!(gift.card_stat(&ram, 0), 3); // CARD_STAT_NUM_STAMPS
    assert_eq!(gift.card_stat(&ram, 1), 3); // CARD_STAT_MAX_STAMPS

    // `DisableWonderCardSending` clears sendType bits on the transmitted copy before saving.
    let mut once_card = card;
    once_card[8] = CARD_TYPE_GIFT | (2 << 2) | (SEND_TYPE_ALLOWED << 6);
    once_card[9] = 0;
    assert_eq!(WonderCardRef(&once_card).send_type(), SEND_TYPE_ALLOWED);
    MysteryGiftSave876::disable_wonder_card_sending(&mut once_card);
    assert!(gift.save_wonder_card(&once_card, &mut ram));
    ram.init_no_object_event(receipt.script);
    assert!(gift.validate_saved_wonder_card(&ram));
    assert_eq!(gift.card().send_type(), SEND_TYPE_DISALLOWED);
}

