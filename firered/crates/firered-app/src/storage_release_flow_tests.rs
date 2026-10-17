//! Actual storage popup/task/owner integration; all fixtures stay in memory.
use super::*;
use serde_json::Value;

fn bounded(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("storage-release-flow".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(run)
        .expect("fixture thread")
        .join();
    if let Err(panic) = result {
        std::panic::resume_unwind(panic);
    }
}

fn mon(tag: &str, moves: &[&str]) -> Mon {
    let mut mon = Mon::new(Pokedex::shared(), "HORSEA", 20, moves);
    mon.nickname = tag.into();
    mon.ot_id = 0x1234_abcd;
    mon.markings = 0xd9;
    mon.pokerus = 0x70;
    mon.pp_ups = [1, 2, 3, 0];
    mon
}

fn payload(mon: Option<&Mon>) -> Value {
    serde_json::to_value(mon).unwrap()
}

struct Rig {
    game: FireRedGame,
    pc: StorageRuntime,
    input: InputState,
}
impl Rig {
    fn new() -> Self {
        crate::game::init_keys();
        crate::game::set_key_repeat_start_delay(20);
        let mut game = FireRedGame::new("PalletTown").unwrap();
        game.party = vec![
            mon("PARTY0", &["TACKLE"]),
            mon("PARTY1", &["TACKLE"]),
            mon("PARTY2", &["TACKLE"]),
        ];
        assert_eq!(game.pc_boxes.len(), 14);
        assert!(game.pc_boxes.iter().all(|b| b.mons.is_empty()));
        let pc = StorageRuntime::new(2, game.party.len());
        Self {
            game,
            pc,
            input: InputState::new(),
        }
    }
    fn frame(&mut self, raw: u16) -> bool {
        self.input.begin_frame();
        self.input.set_from_bitmask(raw);
        crate::game::set_input_button_mode(self.game.button_mode);
        let processed = crate::game::read_keys(&self.input);
        let repeated = crate::game::repeated_keys();
        self.game.sfx.begin_frame();
        let exit = self.pc.tick(&processed, repeated, &mut self.game);
        self.game.sfx.finish_frame();
        exit
    }
    fn tap(&mut self, raw: u16) {
        self.frame(raw);
        self.frame(0);
    }
    fn until(&mut self, predicate: impl Fn(&StorageRuntime) -> bool) {
        for _ in 0..512 {
            if predicate(&self.pc) {
                return;
            }
            self.frame(0);
        }
        panic!("bounded task wait: {}", self.pc.debug());
    }
    fn action(&mut self, action: Action) {
        assert_eq!(self.pc.task, Task::Main);
        self.tap(1);
        self.until(|pc| pc.task == Task::Selected(2));
        for _ in 0..10 {
            let popup = self.pc.popup.as_ref().unwrap();
            if popup.rows()[popup.cursor()] == action {
                break;
            }
            self.tap(128);
        }
        assert_eq!(
            self.pc.popup.as_ref().unwrap().rows()[self.pc.popup.as_ref().unwrap().cursor()],
            action
        );
        self.tap(1);
    }
    fn release(&mut self) {
        self.action(Action::Release);
        assert_eq!(self.pc.task, Task::Release(1));
        assert_eq!(self.pc.choice, 1, "the actual confirmation defaults NO");
    }
    fn yes(&mut self) {
        self.tap(64);
        assert_eq!(self.pc.choice, 0);
        self.frame(1);
        assert_eq!(self.pc.task, Task::Release(2));
        self.frame(0);
    }
    fn finish_return(&mut self) {
        self.until(|pc| pc.task == Task::Release(9));
        self.tap(1);
        assert_eq!(self.pc.task, Task::Release(10));
        self.tap(1);
        assert_eq!(self.pc.task, Task::Release(11));
        self.until(|pc| pc.task == Task::Release(12));
        self.tap(1);
        assert_eq!(self.pc.task, Task::Release(13));
        self.tap(1);
        assert_eq!(self.pc.task, Task::Main);
    }
}

#[test]
fn storage_release_confirmation_cancel_preserves_payload_check_history_and_b_is_silent() {
    bounded(|| {
        for raw in [1, 2] {
            let mut rig = Rig::new();
            rig.game.pc_boxes[0]
                .insert_slot(11, mon("CANCEL", &["SURF"]))
                .unwrap();
            rig.pc.fixture_cursor(Area::Box, 11);
            let before = rig.game.to_save().to_json();
            let check_before = rig.pc.release_check.debug();
            rig.release();
            let sounds = rig.game.sfx.total();
            rig.frame(raw);
            assert_eq!(rig.pc.task, Task::Main);
            assert_eq!(rig.game.to_save().to_json(), before);
            assert_eq!(rig.pc.release_check.debug(), check_before);
            assert!(rig.pc.release.is_none() && rig.pc.release_snapshot.is_none());
            assert_eq!(rig.game.sfx.total() - sounds, if raw == 1 { 1 } else { 0 });
        }
    });
}

#[test]
fn storage_release_allowed_purges_one_sparse_box_owner_only_after_the_hide_boundary() {
    bounded(|| {
        let mut rig = Rig::new();
        for (box_id, slot, name) in [
            (0, 7, "BEFORE"),
            (0, 11, "TARGET"),
            (0, 29, "AFTER"),
            (13, 29, "LASTBOX"),
        ] {
            rig.game.pc_boxes[box_id]
                .insert_slot(slot, mon(name, &["TACKLE"]))
                .unwrap();
        }
        rig.pc.fixture_cursor(Area::Box, 11);
        let protected = serde_json::to_value(rig.game.to_save()).unwrap();
        let owners: Vec<_> = rig
            .game
            .pc_boxes
            .iter()
            .map(|b| {
                (0..30)
                    .map(|slot| payload(b.get_slot(slot)))
                    .collect::<Vec<_>>()
            })
            .collect();
        rig.release();
        rig.yes();
        assert_eq!(
            rig.pc.release.as_ref().unwrap().origin,
            ReleaseOrigin::Box(0, 11)
        );
        let mut shrinking_callbacks = 0;
        while rig.pc.task == Task::Release(2) {
            assert_eq!(payload(rig.game.pc_boxes[0].get_slot(11)), owners[0][11]);
            assert!(rig.pc.release_affine(ReleaseOrigin::Box(0, 7)).is_none());
            rig.frame(0);
            shrinking_callbacks += 1;
            assert!(shrinking_callbacks < 256);
        }
        assert!(
            shrinking_callbacks >= 119,
            "the shrink is not a one-frame deletion"
        );
        assert_eq!(rig.pc.task, Task::Release(3));
        assert_eq!(payload(rig.game.pc_boxes[0].get_slot(11)), owners[0][11]);
        rig.frame(0);
        assert_eq!(rig.pc.task, Task::Release(4));
        assert!(rig.pc.release_affine(ReleaseOrigin::Box(0, 11)).is_none());
        for (box_id, b) in rig.game.pc_boxes.iter().enumerate() {
            for slot in 0..30 {
                assert_eq!(
                    payload(b.get_slot(slot)),
                    if (box_id, slot) == (0, 11) {
                        Value::Null
                    } else {
                        owners[box_id][slot].clone()
                    }
                );
            }
        }
        let mut actual = serde_json::to_value(rig.game.to_save()).unwrap();
        actual["pc_boxes"] = protected["pc_boxes"].clone();
        assert_eq!(
            actual, protected,
            "all other persistent fields, including dex and Quest Log, are retained"
        );
        rig.frame(1);
        assert_eq!(rig.pc.task, Task::Release(5));
        for _ in 0..12 {
            rig.frame(1);
        }
        assert_eq!(
            rig.pc.task,
            Task::Release(5),
            "held A never acknowledges another page"
        );
        rig.frame(0);
        rig.frame(16);
        assert_eq!(rig.pc.task, Task::Release(7));
        rig.frame(0);
        assert_eq!(rig.pc.task, Task::Main);
        let save = firered_data::SaveState::from_json(&rig.game.to_save().to_json()).unwrap();
        assert!(save.pc_boxes[0].get_slot(11).is_none());
        assert_eq!(payload(save.pc_boxes[13].get_slot(29)), owners[13][29]);
    });
}

#[test]
fn storage_release_egg_empty_species_and_fifth_move_providers_do_not_prevent_return() {
    bounded(|| {
        for invalid_provider in 0..3 {
            let mut rig = Rig::new();
            rig.game.pc_boxes[0]
                .insert_slot(11, mon("SURFER", &["SURF"]))
                .unwrap();
            let mut provider = mon("INVALID", &["SURF"]);
            match invalid_provider {
                0 => provider.is_egg = true,
                1 => provider.species = "NONE".into(),
                _ => {
                    provider.moves = vec![("TACKLE".into(), 1); 4];
                    provider.moves.push(("SURF".into(), 15));
                }
            }
            rig.game.pc_boxes[13].insert_slot(29, provider).unwrap();
            rig.pc.fixture_cursor(Area::Box, 11);
            let before = rig.game.to_save().to_json();
            rig.release();
            rig.yes();
            rig.finish_return();
            assert_eq!(
                rig.pc.release_check.status,
                crate::storage_release::NOT_ALLOWED
            );
            assert_eq!(rig.game.to_save().to_json(), before);
            assert!(rig.pc.release_last_affine.as_ref().unwrap()["affine"]["pointer_set"] == false);
        }
    });
}

#[test]
fn storage_release_fainted_zero_pp_and_distinct_identical_providers_are_valid() {
    bounded(|| {
        for provider_kind in 0..3 {
            let mut rig = Rig::new();
            let target = mon("TWINS", &["SURF", "DIVE"]);
            let mut provider = target.clone();
            if provider_kind == 0 {
                provider.hp = 0;
            }
            if provider_kind == 1 {
                for (_, pp) in &mut provider.moves {
                    *pp = 0;
                }
            }
            rig.game.pc_boxes[0].insert_slot(11, target).unwrap();
            rig.game.pc_boxes[13].insert_slot(29, provider).unwrap();
            rig.pc.fixture_cursor(Area::Box, 11);
            let survivor = payload(rig.game.pc_boxes[13].get_slot(29));
            rig.release();
            rig.yes();
            rig.until(|pc| pc.task == Task::Release(4));
            assert_eq!(rig.pc.release_check.status, crate::storage_release::ALLOWED);
            assert!(rig.game.pc_boxes[0].get_slot(11).is_none());
            assert_eq!(payload(rig.game.pc_boxes[13].get_slot(29)), survivor);
        }
    });
}

#[test]
fn storage_release_real_held_return_retains_the_full_owner_and_the_underlying_cell() {
    bounded(|| {
        let mut rig = Rig::new();
        rig.game.pc_boxes[0]
            .insert_slot(11, mon("CARRIED", &["SURF"]))
            .unwrap();
        rig.game.pc_boxes[0]
            .insert_slot(29, mon("UNDERHAND", &["TACKLE"]))
            .unwrap();
        rig.pc.fixture_cursor(Area::Box, 11);
        rig.action(Action::Move);
        rig.until(|pc| pc.task == Task::Main);
        assert!(rig.game.pc_boxes[0].get_slot(11).is_none());
        let held = payload(rig.pc.held.as_ref());
        assert_eq!(held["moves"][0][1], 15, "BoxMonToMon preserves stored PP");
        let under = payload(rig.game.pc_boxes[0].get_slot(29));
        rig.pc.fixture_cursor(Area::Box, 29);
        rig.release();
        rig.yes();
        assert_eq!(rig.pc.release.as_ref().unwrap().origin, ReleaseOrigin::Held);
        assert!(rig.pc.release_affine(ReleaseOrigin::Box(0, 29)).is_none());
        rig.finish_return();
        assert_eq!(payload(rig.pc.held.as_ref()), held);
        assert_eq!(payload(rig.game.pc_boxes[0].get_slot(29)), under);
        assert_eq!(
            rig.pc.cursor.animation(),
            3,
            "the carried hand returns to its fist"
        );
        rig.pc.fixture_cursor(Area::Box, 12);
        rig.action(Action::Place);
        rig.until(|pc| pc.task == Task::Main);
        assert!(rig.pc.held.is_none());
        let reloaded = firered_data::SaveState::from_json(&rig.game.to_save().to_json()).unwrap();
        // SetPlacedMonData alone calls BoxMonRestorePP: SURF base15 plus
        // one PP Up becomes18. Every other returned owner field survives.
        let mut placed = held;
        placed["moves"][0][1] = serde_json::json!(18);
        assert_eq!(payload(reloaded.pc_boxes[0].get_slot(12)), placed);
        assert_eq!(payload(reloaded.pc_boxes[0].get_slot(29)), under);
    });
}

#[test]
fn storage_release_party_compaction_waits_before_portrait_mosaic_colors_and_main() {
    bounded(|| {
        let mut rig = Rig::new();
        rig.pc.party_steps = 20;
        rig.pc.fixture_cursor(Area::Party, 1);
        let following = payload(Some(&rig.game.party[2]));
        rig.release();
        rig.yes();
        rig.until(|pc| pc.task == Task::Release(4));
        assert_eq!(rig.pc.party_positions, [0, 2]);
        assert!(rig
            .pc
            .display_mon(&rig.game.party, &rig.game.pc_boxes, 0)
            .is_none());
        rig.tap(1);
        rig.frame(1);
        assert_eq!(rig.pc.task, Task::Release(6));
        assert_eq!(rig.pc.party_positions, [0, 1]);
        while rig.pc.party_compaction.is_some() {
            assert_eq!(rig.pc.task, Task::Release(6));
            assert!(
                rig.pc
                    .display_mon(&rig.game.party, &rig.game.pc_boxes, 0)
                    .is_none(),
                "cached empty portrait during compaction"
            );
            rig.frame(16);
        }
        assert_eq!(rig.pc.task, Task::Release(6));
        rig.frame(0);
        assert_eq!(rig.pc.task, Task::Release(7));
        assert_eq!(rig.pc.party_colors, 0b11);
        assert_eq!(
            rig.pc.display_mosaic, 9,
            "same-callback sprite pass advances the new mosaic"
        );
        assert_eq!(
            payload(rig.pc.display_mon(&rig.game.party, &rig.game.pc_boxes, 0)),
            following
        );
        rig.frame(0);
        assert_eq!(rig.pc.task, Task::Main);
    });
}

#[test]
fn storage_release_entry_distinguishes_bad_egg_display_from_raw_egg_provider_and_retains_history() {
    bounded(|| {
        let mut rig = Rig::new();
        let mut bad = mon("BADEGG", &["SURF"]);
        bad.is_bad_egg = true;
        rig.game.pc_boxes[0].insert_slot(11, bad).unwrap();
        rig.pc.fixture_cursor(Area::Box, 11);
        rig.pc.action(Action::Release, &mut rig.game);
        assert_eq!(rig.pc.task, Task::Error(1));
        assert_eq!(
            known_move_flags(rig.game.pc_boxes[0].get_slot(11).unwrap()),
            1
        );
        rig.pc.main();
        rig.game.pc_boxes[0].get_slot_mut(11).unwrap().is_bad_egg = false;
        rig.release();
        rig.yes();
        rig.finish_return();
        let old = rig.pc.release_check.debug();
        assert_eq!(rig.pc.release_check.box_id, 14);
        assert_eq!(
            rig.pc.release_check.status,
            crate::storage_release::NOT_ALLOWED
        );
        rig.release();
        rig.frame(2);
        assert_eq!(
            rig.pc.release_check.debug(),
            old,
            "cancel never initializes history"
        );
        rig.release();
        rig.tap(64);
        rig.frame(1);
        assert!(!rig.pc.release_check.resolved);
        assert_eq!(
            rig.pc.release_check.status,
            crate::storage_release::NOT_ALLOWED
        );
        assert_eq!(
            rig.pc.release_check.box_id, 14,
            "HM reinitialization keeps old box/position until first run"
        );
    });
}

#[test]
fn storage_release_shared_yes_no_b_has_no_select_and_keeps_each_exit_callers_pc_off() {
    bounded(|| {
        for close in [false, true] {
            let mut rig = Rig::new();
            rig.pc.task = Task::Exit(close, 2);
            rig.pc.choice = 0;
            let count = rig.game.sfx.total();
            rig.frame(2);
            assert_eq!(
                rig.game.sfx.total() - count,
                if close { 0 } else { 1 },
                "only OnBPressed emits PC_OFF"
            );
            assert_eq!(
                rig.pc.task,
                if close {
                    Task::Main
                } else {
                    Task::Exit(false, 3)
                }
            );
        }
    });
}

#[test]
fn storage_release_yes_no_new_keys_keep_a_b_up_priority_at_the_no_wrap_boundary() {
    bounded(|| {
        for cancel in [false, true] {
            let mut rig = Rig::new();
            rig.game.pc_boxes[0]
                .insert_slot(11, mon("PRIORITY", &["TACKLE"]))
                .unwrap();
            rig.pc.fixture_cursor(Area::Box, 11);
            rig.release();
            let count = rig.game.sfx.total();
            rig.frame(64 | 128);
            assert_eq!(rig.pc.choice, 0, "UP wins while both directions are new");
            assert_eq!(rig.game.sfx.total() - count, 1);
            rig.frame(0);
            let count = rig.game.sfx.total();
            rig.frame(64 | 128);
            assert_eq!(rig.pc.choice, 0, "UP at YES never falls through to DOWN");
            assert_eq!(rig.game.sfx.total(), count);
            rig.frame(0);
            let count = rig.game.sfx.total();
            if cancel {
                rig.frame(2 | 64 | 128);
                assert_eq!(rig.pc.task, Task::Main, "B wins over directions");
                assert_eq!(rig.game.sfx.total(), count, "cancel is silent");
            } else {
                rig.frame(1 | 2 | 64 | 128);
                assert_eq!(
                    rig.pc.task,
                    Task::Release(2),
                    "A wins over B and directions"
                );
                assert_eq!(rig.game.sfx.total() - count, 1);
            }
            assert!(rig.game.pc_boxes[0].get_slot(11).is_some());
        }
    });
}

#[test]
fn storage_release_all_twelve_original_mail_items_block_before_confirmation_without_payload_or_checker_changes(
) {
    bounded(|| {
        for item in [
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
        ] {
            let mut rig = Rig::new();
            assert_eq!(
                firered_data::ItemDb::shared()
                    .get(item)
                    .unwrap()
                    .item_type
                    .as_deref(),
                Some("MAIL")
            );
            let mut target = mon("MAILGUARD", &["SURF"]);
            target.held_item = Some(item.into());
            rig.game.pc_boxes[0].insert_slot(11, target).unwrap();
            rig.pc.fixture_cursor(Area::Box, 11);
            let save = rig.game.to_save().to_json();
            let check = rig.pc.release_check.debug();
            rig.action(Action::Release);
            assert_eq!(rig.pc.task, Task::Error(6), "{item}");
            assert_eq!(rig.pc.message, "Please remove the MAIL.");
            assert_eq!(rig.game.to_save().to_json(), save);
            assert_eq!(rig.pc.release_check.debug(), check);
            assert!(rig.pc.release.is_none() && rig.pc.release_snapshot.is_none());
        }
    });
}
