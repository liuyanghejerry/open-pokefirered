use crate::mailbox::*;
use firered_data::native_mail::NativeMail;

const READY: Facts = Facts {
    party_count: 1,
    fade_active: false,
    weather_ready: true,
};
fn bank(count: usize) -> NativeMailBank {
    let mut bank = NativeMailBank([NativeMail::cleared(); 16]);
    for i in 0..count {
        let mail = &mut bank.0[6 + i];
        mail.set_item(121 + i as u16 % 12);
        mail.0[18..26].copy_from_slice(&[0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 255, 0x99]);
        mail.0[26..30].copy_from_slice(&[1, 2, 3, i as u8]);
        mail.set_species(25 + i as u16);
        mail.set_word(0, 0x142f);
    }
    bank
}
fn tick(owner: &mut Mailbox, new: u16, repeated: u16) {
    owner
        .callback_channels(new, repeated, READY, &mut |_| {
            panic!("bag leaf must not be called")
        })
        .unwrap();
}
fn submenu(owner: &mut Mailbox) {
    tick(owner, 1, 0); // ListMenu A -> next PrintSelected task.
    assert_eq!(owner.core.task, Task::PrintSelected);
    tick(owner, 0, 0);
    assert_eq!(owner.core.task, Task::MessagePending);
    owner.acknowledge_message().unwrap();
    assert_eq!(owner.core.task, Task::SubmenuInput);
}
fn move_warning(owner: &mut Mailbox) {
    submenu(owner);
    tick(owner, 0, 0x80);
    assert_eq!(owner.menu_cursor, 1);
    owner.take_effects();
    tick(owner, 1, 0);
    let effects = owner.take_effects();
    assert_eq!(
        effects.iter().filter(|e| **e == Effect::Sound(5)).count(),
        2,
        "Menu_ProcessInput_other plus original task both select sound"
    );
    assert_eq!(owner.core.message, Some(controller::Text::LostWarning));
    owner.acknowledge_message().unwrap();
    assert_eq!(owner.core.task, Task::YesNoInput);
}

#[test]
fn mailbox_move_to_bag_success_clears_and_compacts_same_callback_but_message_is_async() {
    let original = bank(10);
    let mut owner = Mailbox::new(original.clone(), false, 0);
    tick(&mut owner, 0, 0);
    for _ in 0..9 {
        tick(&mut owner, 0, 0x80);
    }
    assert_eq!(
        (owner.core.manager.scroll(), owner.core.manager.row()),
        (3, 6)
    );
    move_warning(&mut owner);
    let selected = owner.bank().0[15];
    let mut calls = 0;
    owner
        .callback_channels(1, 0, READY, &mut |item| {
            calls += 1;
            assert_eq!(item, selected.item());
            true
        })
        .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(owner.core.manager.count(), 9);
    assert_eq!(
        (owner.core.manager.scroll(), owner.core.manager.row()),
        (2, 6)
    );
    assert_eq!(owner.core.message, Some(controller::Text::Erased));
    assert_eq!(owner.core.task, Task::MessagePending);
    assert!(owner.take_effects().contains(&Effect::BankChanged));
    let mut expected = original;
    expected.0[15].clear();
    expected.compact_pc();
    assert_eq!(
        owner.bank(),
        &expected,
        "all544bytes including stale empty slots"
    );
    for _ in 0..3 {
        tick(&mut owner, 1, 0);
        assert_eq!(owner.core.task, Task::MessagePending);
    }
    owner.acknowledge_message().unwrap();
    assert_eq!(owner.core.task, Task::RedrawList);
    tick(&mut owner, 0, 0);
    assert_eq!(owner.core.task, Task::ListInput);
}

#[test]
fn mailbox_bag_refusal_and_no_decline_do_not_erase_native_data() {
    for choice in [0, 1] {
        let original = bank(1);
        let mut owner = Mailbox::new(original.clone(), true, 0);
        tick(&mut owner, 0, 0);
        move_warning(&mut owner);
        if choice == 0 {
            owner
                .callback_channels(1, 0, READY, &mut |_| false)
                .unwrap();
            assert_eq!(owner.core.message, Some(controller::Text::BagFull));
            owner.acknowledge_message().unwrap();
        } else {
            tick(&mut owner, 0x80, 0);
            tick(&mut owner, 1, 0);
        }
        assert_eq!(owner.core.task, Task::RedrawList);
        assert_eq!(owner.bank(), &original);
        assert_eq!(owner.core.manager.count(), 1);
    }
}

#[test]
fn mailbox_read_handoff_waits_real_fade_and_real_field_load_before_weather_input() {
    let original = bank(1);
    let mut owner = Mailbox::new(original.clone(), false, 0);
    tick(&mut owner, 0, 0);
    submenu(&mut owner);
    owner.take_effects();
    tick(&mut owner, 1, 0);
    assert!(owner.take_effects().contains(&Effect::FadeOut));
    assert_eq!(owner.core.task, Task::WaitReadFade);
    owner
        .callback_channels(
            0,
            0,
            Facts {
                fade_active: true,
                ..READY
            },
            &mut |_| panic!(),
        )
        .unwrap();
    assert_eq!(owner.phase, Phase::Active);
    assert!(!owner
        .take_effects()
        .iter()
        .any(|e| matches!(e, Effect::Read { .. })));
    tick(&mut owner, 0, 0);
    assert_eq!(owner.phase, Phase::Read);
    assert!(!owner.core.active);
    assert!(owner.take_effects().contains(&Effect::Read { slot: 6 }));
    assert_eq!(owner.acknowledge_message(), Err(MailboxError::WrongOwner));
    assert_eq!(owner.field_loaded(), Err(MailboxError::WrongOwner));
    owner.complete_read().unwrap();
    assert_eq!(owner.phase, Phase::Reloading);
    assert!(owner.take_effects().contains(&Effect::ReturnToField));
    owner.field_loaded().unwrap();
    assert_eq!(owner.core.task, Task::WaitWeather);
    assert!(owner.take_effects().contains(&Effect::FadeIn));
    owner
        .callback_channels(
            1,
            0,
            Facts {
                weather_ready: false,
                fade_active: true,
                ..READY
            },
            &mut |_| panic!(),
        )
        .unwrap();
    assert_eq!(owner.core.task, Task::WaitWeather);
    tick(&mut owner, 1, 0);
    assert_eq!(owner.core.task, Task::ListInput);
    assert_eq!(owner.bank(), &original);
}

#[test]
fn mailbox_give_return_recounts_real_bank_and_preserves_cancel_then_adjusts_scroll() {
    for consumed in [false, true] {
        let original = bank(10);
        let mut owner = Mailbox::new(original.clone(), true, 0);
        tick(&mut owner, 0, 0);
        for _ in 0..9 {
            tick(&mut owner, 0, 0x80);
        }
        submenu(&mut owner);
        tick(&mut owner, 0, 0x80);
        tick(&mut owner, 0, 0x80);
        tick(&mut owner, 1, 0);
        tick(&mut owner, 0, 0);
        assert_eq!(owner.phase, Phase::Give);
        assert!(owner.take_effects().contains(&Effect::Give { slot: 15 }));
        let mut actual = original.clone();
        if consumed {
            actual.0[15].clear();
        }
        owner.return_from_party(actual.clone()).unwrap();
        assert_eq!(owner.bank(), &actual);
        owner.field_loaded().unwrap();
        actual.compact_pc();
        assert_eq!(owner.bank(), &actual);
        assert_eq!(owner.core.manager.count(), if consumed { 9 } else { 10 });
        assert_eq!(
            (owner.core.manager.scroll(), owner.core.manager.row()),
            (if consumed { 2 } else { 3 }, 6)
        );
    }
}

#[test]
fn mailbox_short_sender_is_real_international_name_and_empty_pc_message_stays_async() {
    let mut actual = bank(1);
    actual.0[6].0[18..26].copy_from_slice(&[0xbb, 0xbc, 0xbd, 255, 0x99, 0x88, 0x77, 0x66]);
    let mut owner = Mailbox::new(actual.clone(), false, 0);
    tick(&mut owner, 0, 0);
    submenu(&mut owner);
    assert_eq!(
        &owner.core.string_var1[..8],
        &[0xfc, 0x15, 0xbb, 0xbc, 0xbd, 0xfc, 0x16, 255]
    );
    assert_eq!(
        owner.bank(),
        &actual,
        "display conversion never rewrites saved sender"
    );
    let mut empty = Mailbox::new(bank(0), false, 0);
    tick(&mut empty, 0, 0);
    assert_eq!(empty.core.message, Some(controller::Text::NoMail));
    for _ in 0..8 {
        tick(&mut empty, 1, 0);
        assert_eq!(empty.core.message, Some(controller::Text::NoMail));
    }
    empty.acknowledge_message().unwrap();
    assert_eq!(empty.core.message, Some(controller::Text::WhatToDo));
    empty.acknowledge_message().unwrap();
    assert_eq!(empty.core.task, Task::TopInput);
}

#[test]
fn mailbox_give_without_party_waits_message_and_top_b_shutdown_runs_next_task() {
    let actual = bank(1);
    let mut owner = Mailbox::new(actual.clone(), true, 0);
    tick(&mut owner, 0, 0);
    submenu(&mut owner);
    tick(&mut owner, 0, 0x80);
    tick(&mut owner, 0, 0x80);
    owner.take_effects();
    owner
        .callback_channels(
            1,
            0,
            Facts {
                party_count: 0,
                ..READY
            },
            &mut |_| panic!(),
        )
        .unwrap();
    assert_eq!(owner.core.message, Some(controller::Text::NoPokemon));
    assert_eq!(owner.core.task, Task::MessagePending);
    assert!(!owner
        .take_effects()
        .iter()
        .any(|e| matches!(e, Effect::FadeOut | Effect::Give { .. })));
    assert_eq!(owner.bank(), &actual);
    owner.acknowledge_message().unwrap();
    assert_eq!(owner.core.task, Task::RedrawList);
    for room in [false, true] {
        let mut top = Mailbox::new_pc(bank(0), room, 0);
        assert_eq!(top.core.message, Some(controller::Text::WhatToDo));
        top.acknowledge_message().unwrap();
        assert_eq!(top.core.task, Task::TopInput);
        top.take_effects();
        tick(&mut top, 2, 0);
        assert_eq!(top.core.task, Task::TurnOff);
        assert!(!top
            .take_effects()
            .iter()
            .any(|e| matches!(e, Effect::TurnOff { .. })));
        tick(&mut top, 0, 0);
        assert_eq!(top.phase, Phase::Returned);
        assert!(top
            .take_effects()
            .contains(&Effect::TurnOff { not_in_room: room }));
    }
}
