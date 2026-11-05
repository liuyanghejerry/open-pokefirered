use super::*;

fn owner() -> MailOwner {
    MailOwner {
        name: [0xbb, 0xbc, 0xff, 0x99, 0x88, 0x77, 0x66, 0xff],
        trainer_id: [1, 2, 3, 4],
    }
}

#[test]
fn daycare_mail_copies_raw_letter_releases_bank_and_reallocates_without_changing_author() {
    for item in 121..=132 {
        for free in 0..6 {
            let mut raw = NativeMail(std::array::from_fn(|byte| (byte * 17 + 3) as u8));
            raw.set_item(item);
            let mut bank = NativeMailBank([raw; 16]);
            let mut mon = MailMon {
                species: 25,
                personality: 999,
                held_item: item,
                mail_id: 3,
                guard: 0xaabbccdd,
            };
            let mut mail = DaycareMail::take(
                &mut mon,
                &mut bank,
                &owner(),
                [0xbc, 0xbd, 0xff, 1, 2, 3, 4, 5, 6, 7],
            )
            .unwrap()
            .unwrap();
            assert_eq!(mail.message, raw);
            assert_eq!(mail.ot_name, [0xbb, 0xbc, 0xff, 0, 0, 0, 0, 0]);
            assert_eq!(mail.mon_name, [0xbc, 0xbd, 0xff, 0, 0, 0, 0, 0, 0, 0, 0]);
            assert_eq!(
                (mon.held_item, mon.mail_id, mon.guard),
                (0, 0xff, 0xaabbccdd)
            );
            for (index, record) in bank.0.iter().enumerate() {
                let mut expected = raw;
                if index == 3 {
                    expected.set_item(0);
                }
                assert_eq!(*record, expected);
            }

            // Later the former bank slot may have been used by another letter.
            bank.0 = [NativeMail::cleared(); 16];
            for record in &mut bank.0[..free] {
                record.set_item(121);
            }
            let before = bank.clone();
            mail.languages = 0xba;
            assert_eq!(mail.restore(&mut mon, &mut bank, &owner()), free as u8);
            assert_eq!((mon.mail_id, mon.held_item), (free as u8, item));
            assert_eq!(
                bank.0[free], raw,
                "sender, words, icon species and padding are copied"
            );
            for index in 0..16 {
                if index != free {
                    assert_eq!(bank.0[index], before.0[index]);
                }
            }
            assert_eq!(mail.message, NativeMail::cleared());
            assert_eq!(mail.ot_name, [0; 8]);
            assert_eq!(mail.mon_name, [0; 11]);
            assert_eq!(
                mail.languages, 0xba,
                "ClearDaycareMonMail does not write language nibbles"
            );
        }
    }
}

#[test]
fn daycare_mail_predicate_and_bad_reference_do_not_mutate_the_bank() {
    let mut bank = NativeMailBank::cleared();
    for (item, id) in [(0, 2), (120, 2), (133, 2), (121, 0xff), (121, 16)] {
        let mut mon = MailMon {
            species: 1,
            personality: 0,
            held_item: item,
            mail_id: id,
            guard: 9,
        };
        let before = (mon, bank.clone());
        let result = DaycareMail::take(&mut mon, &mut bank, &owner(), [0xbb; 10]);
        if id == 16 {
            assert_eq!(result, Err(MailError::BankIndexOutOfRange(16)));
        } else {
            assert_eq!(result, Ok(None));
        }
        assert_eq!((mon, bank.clone()), before);
    }
}

#[test]
fn daycare_mail_replays_original_c_store_and_pickup_bytes() {
    fn bank() -> NativeMailBank {
        NativeMailBank(std::array::from_fn(|i| {
            NativeMail(std::array::from_fn(|j| (i * 43 + j * 29 + 37) as u8))
        }))
    }
    fn bytes(hash: u64, data: impl IntoIterator<Item = u8>) -> u64 {
        data.into_iter().fold(hash, |h, byte| {
            (h ^ u64::from(byte)).wrapping_mul(1099511628211)
        })
    }
    fn state(bank: &NativeMailBank, mail: &DaycareMail) -> u64 {
        let hash = bytes(14695981039346656037, bank.0.iter().flat_map(|mail| mail.0));
        let hash = bytes(hash, mail.message.0);
        let hash = bytes(hash, mail.ot_name);
        let hash = bytes(hash, mail.mon_name);
        bytes(hash, [mail.languages])
    }
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/daycare_mail/cases.csv").lines() {
        let row: Vec<_> = line.split(',').collect();
        let item: u16 = row[0].parse().unwrap();
        let old: u8 = row[1].parse().unwrap();
        let free: usize = row[2].parse().unwrap();
        let mut records = bank();
        records.0[usize::from(old)].set_item(item);
        let mut mon = MailMon {
            species: 25,
            personality: 999,
            held_item: item,
            mail_id: old,
            guard: 0,
        };
        let mut mail = DaycareMail::take(
            &mut mon,
            &mut records,
            &owner(),
            [0xbc, 0xbd, 255, 255, 255, 255, 255, 255, 255, 255],
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            state(&records, &mail),
            u64::from_str_radix(row[3], 16).unwrap(),
            "store {line}"
        );
        records = bank();
        for (i, record) in records.0[..6].iter_mut().enumerate() {
            record.set_item(if i == free { 0 } else { 121 });
        }
        mail.restore(&mut mon, &mut records, &owner());
        let held = mon.held_item.to_le_bytes();
        let result = bytes(state(&records, &mail), [held[0], held[1], mon.mail_id]);
        assert_eq!(
            result,
            u64::from_str_radix(row[4], 16).unwrap(),
            "pickup {line}"
        );
        count += 1;
    }
    assert_eq!(count, 504);
}
