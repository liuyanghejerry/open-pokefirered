use super::*;
use serde_json::{json, Value};

fn opaque_bank() -> NativeMailBank {
    NativeMailBank(std::array::from_fn(|slot| {
        let mut raw = std::array::from_fn(|byte| (slot * 61 + byte * 37 + 19) as u8);
        // An unoccupied record is still a complete record with stale identity.
        if slot % 2 == 0 {
            raw[32..34].fill(0);
        }
        NativeMail(raw)
    }))
}

#[test]
fn native_mail_serde_preserves_all_544_bytes_including_empty_stale_records() {
    let bank = opaque_bank();
    let value = serde_json::to_value(&bank).unwrap();
    assert_eq!(value.as_array().unwrap().len(), MAIL_SLOTS);
    for (slot, row) in value.as_array().unwrap().iter().enumerate() {
        assert_eq!(row.as_array().unwrap().len(), MAIL_BYTES);
        assert_eq!(row, &json!(bank.0[slot].0.to_vec()));
    }
    let decoded: NativeMailBank = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, bank);
    assert_eq!(
        serde_json::from_str::<NativeMailBank>(&serde_json::to_string(&bank).unwrap()).unwrap(),
        bank
    );
    assert_eq!(
        (PARTY_SLOTS, PC_SLOTS, MAIL_SLOTS, MAIL_BYTES, MAIL_WORDS),
        (6, 10, 16, 34, 9)
    );
}

#[test]
fn native_mail_record_and_bank_serde_reject_every_wrong_shape_or_byte_type() {
    for length in [0, 1, 18, 33, 35, 68] {
        assert!(
            serde_json::from_value::<NativeMail>(json!(vec![0; length])).is_err(),
            "record length {length}"
        );
    }
    for invalid in [
        json!(-1),
        json!(256),
        json!(1.5),
        json!(true),
        Value::Null,
        json!("255"),
    ] {
        for index in [0, 18, 26, 30, 33] {
            let mut raw = json!(vec![0; MAIL_BYTES]);
            raw[index] = invalid.clone();
            assert!(
                serde_json::from_value::<NativeMail>(raw).is_err(),
                "byte {index}: {invalid}"
            );
        }
    }
    for length in [0, 6, 15, 17] {
        assert!(
            serde_json::from_value::<NativeMailBank>(json!(vec![vec![0; MAIL_BYTES]; length]))
                .is_err(),
            "bank length {length}"
        );
    }
    for invalid in [
        Value::Null,
        json!({"0": vec![0; MAIL_BYTES]}),
        json!("mail"),
    ] {
        assert!(serde_json::from_value::<NativeMail>(invalid.clone()).is_err());
        assert!(serde_json::from_value::<NativeMailBank>(invalid).is_err());
    }
    let mut bad_bank = serde_json::to_value(opaque_bank()).unwrap();
    bad_bank[15][33] = json!(256);
    assert!(serde_json::from_value::<NativeMailBank>(bad_bank).is_err());
}

#[test]
fn native_mail_item_clear_then_serde_keeps_stale_sender_words_and_unknown_species() {
    let mut bank = opaque_bank();
    bank.0[15].set_species(201); // Preserve even the unencoded native UB input.
    let before = bank.0[15];
    bank.clear_item(15).unwrap();
    assert_eq!(&bank.0[15].0[..32], &before.0[..32]);
    assert_eq!(bank.0[15].item(), 0);
    let restored: NativeMailBank =
        serde_json::from_str(&serde_json::to_string(&bank).unwrap()).unwrap();
    assert_eq!(restored, bank);
    assert_eq!(restored.slot(15).unwrap().species(), 201);
    assert_eq!(
        mail_species_to_icon_species(restored.0[15].species()),
        Err(MailError::UnencodedUnownIcon)
    );
    assert_eq!(restored.slot(16), Err(MailError::BankIndexOutOfRange(16)));
}

#[test]
fn native_mail_nine_word_access_cannot_read_or_overwrite_sender_bytes() {
    let mut mail = opaque_bank().0[1];
    let identity = mail.0[18..].to_vec();
    let words = [0x142f, 0xffff, 0xfffe, 0x040e, 0x245e, 0, 1, 2, 3];
    mail.set_words(words);
    assert_eq!(mail.words(), words);
    assert_eq!(&mail.0[18..], identity.as_slice());
    assert!(std::panic::catch_unwind(|| mail.word(9)).is_err());
    let before = mail;
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mail.set_word(9, 0))).is_err()
    );
    assert_eq!(mail, before);
}

#[test]
fn native_mail_mon_legacy_unknown_and_native_no_mail_are_distinct_without_word_loss() {
    let dex = crate::Pokedex::load();
    let mut mon = crate::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]);
    assert_eq!(mon.mail_id, Some(NO_MAIL));
    let words = vec![
        "PSYCHIC",
        "",
        "unknown exact Ω",
        "NONE",
        "",
        "WATER",
        "",
        "",
        "",
        "overflow",
        "last",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    mon.mail = Some(crate::pokedex::MonMail::new(words.clone()));
    assert_eq!(mon.mail.as_ref().unwrap().words, words);
    let mut legacy = serde_json::to_value(&mon).unwrap();
    legacy.as_object_mut().unwrap().remove("mail_id");
    let unknown: crate::Mon = serde_json::from_value(legacy).unwrap();
    assert_eq!(unknown.mail_id, None);
    assert_eq!(unknown.mail.as_ref().unwrap().words, words);
    let value = serde_json::to_value(&unknown).unwrap();
    assert!(value.get("mail_id").is_none());
    assert_eq!(
        serde_json::from_value::<crate::Mon>(value).unwrap(),
        unknown
    );
    let mut explicit = unknown.clone();
    explicit.mail_id = Some(NO_MAIL);
    assert_ne!(explicit, unknown);
    let restored: crate::Mon =
        serde_json::from_str(&serde_json::to_string(&explicit).unwrap()).unwrap();
    assert_eq!(restored, explicit);
    assert_eq!(restored.mail.unwrap().words, words); // Known no-mail is not permission to erase legacy data.
}

#[test]
fn native_mail_mon_reference_retains_all_raw_u8_values_and_rejects_non_bytes() {
    let dex = crate::Pokedex::load();
    let mut mon = crate::Mon::new(&dex, "PIDGEY", 5, &["TACKLE"]);
    for id in 0..=u8::MAX {
        mon.mail_id = Some(id);
        let restored: crate::Mon =
            serde_json::from_str(&serde_json::to_string(&mon).unwrap()).unwrap();
        assert_eq!(restored.mail_id, Some(id));
    }
    for invalid in [json!(-1), json!(256), json!(1.5), json!(true), json!("255")] {
        let mut value = serde_json::to_value(&mon).unwrap();
        value["mail_id"] = invalid;
        assert!(serde_json::from_value::<crate::Mon>(value).is_err());
    }
    let mut value = serde_json::to_value(mon).unwrap();
    value["mail_id"] = Value::Null;
    assert_eq!(
        serde_json::from_value::<crate::Mon>(value).unwrap().mail_id,
        None
    );
}
