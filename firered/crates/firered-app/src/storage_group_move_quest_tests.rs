//! Original TaskMain PLACE records event27 before the next callback's data
//! transfer. Run the actual normal runtime/input route and real scene writer.
use super::*;
use crate::storage_core::StorageRuntime;

fn frame(runtime: &mut StorageRuntime, game: &mut FireRedGame,
         input: &mut InputState, keys: &[GbButton]) {
    input.begin_frame();
    input.set_from_bitmask(keys.iter().fold(0, |mask, b| mask | b.bit_mask()));
    read_keys(input);
    let repeated = GbButton::ALL.iter().filter(|b| joy_rept(**b))
        .fold(0, |mask, b| mask | b.bit_mask());
    game.sfx.begin_frame();
    assert!(!runtime.tick(input, repeated, game));
}

fn settle(runtime: &mut StorageRuntime, game: &mut FireRedGame,
          input: &mut InputState, keys: &[GbButton]) {
    for _ in 0..128 {
        if runtime.debug()["task"] == "Main" { return; }
        frame(runtime, game, input, keys);
    }
    panic!("group callback did not finish: {}", runtime.debug());
}

fn group_events(game: &FireRedGame) -> Vec<Vec<u8>> {
    game.quest_log.scenes().iter()
        .flat_map(|scene| firered_data::quest_log::decode_script(scene.script()).commands)
        .filter_map(|command| match command {
            firered_data::quest_log::Command::Event {header, payloads, ..}
                if header & 0x0fff == 27 => Some(payloads),
            _ => None,
        }).flatten().collect()
}

#[test]
fn group_move_real_place_records_original_two_box_bytes_before_owner_commit() {
    init_keys();
    set_key_repeat_start_delay(20);
    let mut game = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    game.set_flag("FLAG_SYS_POKEDEX");
    game.party = vec![Mon::new(Pokedex::shared(), "BULBASAUR", 12, &["TACKLE"])];
    let mons = [
        Mon::new(Pokedex::shared(), "CHARIZARD", 20, &["GROWL"]),
        Mon::new(Pokedex::shared(), "ODDISH", 7, &["ABSORB"]),
    ];
    for b in &mut game.pc_boxes {
        let occupied: Vec<_> = b.occupied_slots().map(|(slot, _)| slot).collect();
        for slot in occupied { b.remove_slot(slot).unwrap(); }
    }
    game.pc_box_cursor = 0;
    for (slot, mon) in mons.iter().enumerate() {
        game.pc_boxes[0].insert_slot(slot, mon.clone()).unwrap();
    }
    let mut runtime = StorageRuntime::new(2, game.party.len());
    let mut input = InputState::new();
    frame(&mut runtime, &mut game, &mut input, &[GbButton::Select]);
    frame(&mut runtime, &mut game, &mut input, &[GbButton::A]);
    settle(&mut runtime, &mut game, &mut input, &[GbButton::A]);
    frame(&mut runtime, &mut game, &mut input, &[GbButton::A, GbButton::Right]);
    settle(&mut runtime, &mut game, &mut input, &[GbButton::A]);
    frame(&mut runtime, &mut game, &mut input, &[]);
    settle(&mut runtime, &mut game, &mut input, &[]);
    assert!(runtime.group().unwrap().owns_payload());
    assert!(game.pc_boxes[0].occupied_slots().next().is_none());
    // Move the 2x1 group to the right edge, then use the real edge-scroll
    // input. Source coordinates stay at columns4..5 in the incoming box.
    for _ in 0..5 {
        frame(&mut runtime, &mut game, &mut input, &[GbButton::Right]);
        settle(&mut runtime, &mut game, &mut input, &[]);
    }
    assert_eq!(game.pc_box_cursor, 1);
    assert_eq!(runtime.group().unwrap().source_box(), 0);
    assert!(group_events(&game).is_empty());

    frame(&mut runtime, &mut game, &mut input, &[GbButton::A]);
    assert_eq!(group_events(&game), [vec![0, 1]],
        "RecordEvent_SwitchedMultipleMons copies questLogData bytes4 and5");
    assert!(runtime.group().unwrap().owns_payload(),
        "PLACE input records the event before next callback copies data");
    assert!(game.pc_boxes[1].occupied_slots().next().is_none());

    frame(&mut runtime, &mut game, &mut input, &[]);
    assert!(!runtime.group().unwrap().owns_payload());
    assert_eq!(game.pc_boxes[1].get_slot(4), Some(&mons[0]));
    assert_eq!(game.pc_boxes[1].get_slot(5), Some(&mons[1]));
    settle(&mut runtime, &mut game, &mut input, &[]);
    assert_eq!(group_events(&game), [vec![0, 1]], "animation callbacks do not duplicate the event");
}
