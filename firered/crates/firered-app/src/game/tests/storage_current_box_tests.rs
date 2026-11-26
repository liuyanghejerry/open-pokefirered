use super::*;

fn private_seed() -> SaveState {
    SaveState::from_json(include_str!("../../../../../../assets/recreation-storage-items/runtime/native-002/workflow/actual-start-save.json"))
    .unwrap()
}

fn game() -> FireRedGame {
    let mut game = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    game.load_save(&private_seed());
    game
}

#[test]
fn current_box_save_continue_restores_every_real_box_and_full_storage_payload() {
    let mut game = game();
    let baseline = game.to_save();
    for box_id in 0..firered_data::save::TOTAL_PC_BOXES {
        game.pc_box_cursor = box_id;
        let saved = game.to_save();
        assert_eq!(saved.pc_current_box, box_id as u8);
        let mut expected = serde_json::to_value(&baseline).unwrap();
        expected["pc_current_box"] = serde_json::json!(box_id);
        assert_eq!(serde_json::to_value(&saved).unwrap(), expected,
            "browsing a different box must change no other saved field");
        let loaded = SaveState::from_json(&saved.to_json()).unwrap();
        let mut continued = FireRedGame::new("PalletTown").unwrap();
        continued.load_save(&loaded);
        assert_eq!(continued.pc_box_cursor, box_id);
        let after = continued.to_save();
        assert_eq!(after.pc_current_box, box_id as u8);
        assert_eq!(after.party, saved.party);
        assert_eq!(after.bag, saved.bag);
        assert_eq!(after.pc_boxes, saved.pc_boxes);
        assert_eq!(after.pc_items, saved.pc_items);
        assert_eq!(after.vars, saved.vars);
        assert_eq!(after.flags, saved.flags);
        assert_eq!(continued.pc_catch_destination(), game.pc_catch_destination());
    }
}

#[test]
fn current_box_legacy_continue_defaults_to_first_and_partial_boxes_cannot_select_missing_bank() {
    let mut raw = serde_json::to_value(private_seed()).unwrap();
    raw.as_object_mut().unwrap().remove("pc_current_box");
    let mut save = SaveState::from_json(&raw.to_string()).unwrap();
    let mut game = game();
    game.pc_box_cursor = 13;
    game.load_save(&save);
    assert_eq!(game.pc_box_cursor, 0);
    assert_eq!(game.pc_boxes, save.pc_boxes);
    save.pc_boxes.truncate(1);
    save.pc_current_box = 13;
    game.load_save(&save);
    assert_eq!(game.pc_box_cursor, 0);
    assert_eq!(game.pc_boxes, save.pc_boxes);
    // Direct in-memory callers can bypass JSON's typed boundary too.
    save.pc_current_box = 255;
    game.load_save(&save);
    assert_eq!(game.pc_box_cursor, 0);
}

#[test]
fn current_box_catch_delivery_never_changes_browsed_box_even_on_full_box_wrap() {
    for box_id in 0..firered_data::save::TOTAL_PC_BOXES {
        for full_current in [false, true] {
            let mut game = game();
            game.pc_box_cursor = box_id;
            let mon = game.party[0].clone();
            game.party.resize(6, mon.clone());
            let mut current = firered_data::save::PcBox::new_default(box_id);
            if full_current {
                for slot in 0..firered_data::save::PC_BOX_CAPACITY {
                    current.insert_slot(slot, mon.clone()).unwrap();
                }
            }
            game.pc_boxes[box_id] = current;
            let target = if full_current { (box_id + 1) % firered_data::save::TOTAL_PC_BOXES } else { box_id };
            game.pc_boxes[target] = if target == box_id { game.pc_boxes[target].clone() }
                else { firered_data::save::PcBox::new_default(target) };
            assert_eq!(game.pc_catch_destination().map(|(id, _)| id), Some(target));
            let mut caught = mon.clone();
            caught.nickname = format!("C{box_id:02}");
            caught.personality ^= 0x7a8b_9cad;
            let slot = game.pc_boxes[target].first_free_slot().unwrap();
            let mut expected = game.to_save();
            let mut boxed=caught.clone();
            // Original SendMonToPC calls MonRestorePP before copying the
            // BoxPokemon. The input seed deliberately has spent move PP.
            for (i,(name,pp)) in boxed.moves.iter_mut().enumerate().take(4) {
                let base=u16::from(game.pokedex.move_(name).unwrap().pp);
                *pp=(base+base*20*u16::from(boxed.pp_ups[i])/100) as u8;
            }
            expected.pc_boxes[target].insert_slot(slot, boxed).unwrap();
            game.pending_catch_box = Some(target);
            game.send_caught_mon_to_pc(caught);
            assert_eq!(game.pc_box_cursor, box_id);
            assert_eq!(game.to_save(), expected,
                "delivery normalizes PP only in its caught Mon cell; currentBox is distinct from target");
        }
    }
}

#[test]
fn current_box_gift_destination_scan_and_full_pc_refusal_preserve_browsed_box() {
    let mut game = game();
    let mon = game.party[0].clone();
    game.pc_box_cursor = 13;
    game.pc_boxes[13] = firered_data::save::PcBox::new_default(13);
    for slot in 0..firered_data::save::PC_BOX_CAPACITY {
        game.pc_boxes[13].insert_slot(slot, mon.clone()).unwrap();
    }
    game.pc_boxes[0] = firered_data::save::PcBox::new_default(0);
    assert_eq!(game.pc_store_mon(mon.clone()), Some((0, 0)));
    assert_eq!(game.pc_box_cursor, 13);
    for storage in &mut game.pc_boxes {
        for slot in 0..firered_data::save::PC_BOX_CAPACITY {
            if storage.get_slot(slot).is_none() {
                storage.insert_slot(slot, mon.clone()).unwrap();
            }
        }
    }
    let before = game.to_save();
    assert_eq!(game.pc_store_mon(mon.clone()), None);
    assert_eq!(game.pc_catch_destination(), None);
    game.send_caught_mon_to_pc(mon);
    assert_eq!(game.to_save(), before);
}

#[test]
fn current_box_gift_full_message_flag_compares_previous_delivery_target_not_browsed_box() {
    for full_current in [false, true] {
        let destination = if full_current { 0 } else { 13 };
        for previous_target in [0u16, 13, 255, 65535] {
            for initially_shown in [false, true] {
                let mut game = game();
                let mon = game.party[0].clone();
                game.pc_box_cursor = 13;
                game.pc_boxes[13] = firered_data::save::PcBox::new_default(13);
                game.pc_boxes[0] = firered_data::save::PcBox::new_default(0);
                if full_current {
                    for slot in 0..firered_data::save::PC_BOX_CAPACITY {
                        game.pc_boxes[13].insert_slot(slot, mon.clone()).unwrap();
                    }
                }
                game.vars.set("VAR_PC_BOX_TO_SEND_MON", previous_target);
                game.set_flag_value("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE", initially_shown);
                assert_eq!(game.pc_store_mon(mon), Some((destination, 0)));
                assert_eq!(game.pc_box_cursor, 13);
                assert_eq!(game.has_flag("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE"),
                    initially_shown && previous_target == destination as u16);
                // Gift callers write the destination after this storage helper.
                assert_eq!(game.vars.get("VAR_PC_BOX_TO_SEND_MON"), previous_target);
            }
        }
    }
}
