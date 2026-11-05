//! Real storage owner, bag callback and sparse save integration. Pure task and
//! sprite oracle matrices live separately; these checks exercise their hosts.
use super::*;
use firered_data::Bag;

fn input(mask: u16) -> InputState { crate::mon_markings::test_support::input(mask) }
fn frame(pc: &mut StorageRuntime, game: &mut FireRedGame, mask: u16) {
    assert!(!pc.tick(&input(mask), mask, game));
}
fn wait(pc: &mut StorageRuntime, game: &mut FireRedGame, predicate: impl Fn(&StorageRuntime) -> bool) {
    for _ in 0..250 {
        if predicate(pc) { return; }
        frame(pc, game, 0);
    }
    panic!("bounded storage callback: {}", pc.debug());
}
fn finish(pc: &mut StorageRuntime, game: &mut FireRedGame) {
    for n in 0..250 {
        if pc.task == Task::Main { return; }
        frame(pc, game, if n % 2 == 0 { 1 } else { 0 });
    }
    panic!("bounded storage task: {}", pc.debug());
}
fn mon(item: Option<&str>, marker: u8) -> Mon {
    let mut mon = Mon::new(Pokedex::shared(), "PIKACHU", 17, &["THUNDER_SHOCK", "SURF"]);
    mon.held_item = item.map(str::to_owned);
    mon.moves[0].1 = 3;
    mon.moves[1].1 = 5;
    mon.pp_ups = [1, 2, 3, 0];
    mon.markings = marker;
    mon.pokerus = 0x70;
    mon.nickname = format!("OWNER{marker}");
    mon
}
fn fixture() -> (FireRedGame, StorageRuntime) {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.party = vec![mon(None, 5), mon(None, 1)];
    g.bag = Bag::default();
    g.bag.slots = vec![("POTION".into(), 2)];
    for b in &mut g.pc_boxes { b.mons.clear(); b.slot_positions.clear(); }
    g.pc_boxes[0].insert_slot(3, mon(Some("POTION"), 3)).unwrap();
    g.pc_boxes[0].insert_slot(4, mon(Some("SUPER_POTION"), 4)).unwrap();
    g.pc_boxes[13].insert_slot(29, mon(None, 29)).unwrap();
    let mut pc = StorageRuntime::new(3, g.party.len());
    pc.cursor.restore_position(Area::Box, 3, false);
    pc.initialize_box_graphics(0, &g.pc_boxes);
    pc.initialize_items(&g);
    wait(&mut pc, &mut g, |r| !r.items.as_ref().unwrap().animation_active());
    (g, pc)
}
fn select(pc: &mut StorageRuntime, g: &mut FireRedGame, area: Area, slot: u8) {
    let old = pc.cursor.clone();
    pc.items.as_mut().unwrap().try_hide_at(old.area() as u8, old.slot());
    pc.cursor.restore_position(area, slot, false);
    pc.refresh_item_display(g);
    pc.load_item_at(area, slot, g);
    wait(pc, g, |r| !r.items.as_ref().unwrap().animation_active());
}
fn bag_ready(pc: &mut StorageRuntime, g: &mut FireRedGame) {
    wait(pc, g, |r| r.item_bag.as_ref().is_some_and(|b| {
        let d = b.debug();
        d["task"] == "Main" && d["fade_active"] == false && d["win0_active"] == false
    }));
}
fn bag_open(pc: &mut StorageRuntime, g: &mut FireRedGame) {
    pc.item_action(Action::GiveFromBag, g);
    bag_ready(pc, g);
}
fn tap(pc: &mut StorageRuntime, g: &mut FireRedGame, mask: u16) {
    frame(pc, g, mask); frame(pc, g, 0);
}

#[test]
fn bag_navigation_storage_uses_global_positions_updates_them_live_and_keeps_other_pockets() {
    use crate::storage_item_bag::BagPosition;
    let (mut g,mut pc)=fixture();
    g.bag.add("ANTIDOTE",1);g.bag.add("SUPER_POTION",1);
    g.bag_menu_memory.pocket=2;
    g.bag_menu_memory.main[0]=BagPosition {row:1,scroll:0};
    g.bag_menu_memory.tm=BagPosition {row:3,scroll:5};
    g.bag_menu_memory.berry=BagPosition {row:4,scroll:6};
    let tm=g.bag_menu_memory.tm;let berry=g.bag_menu_memory.berry;
    select(&mut pc,&mut g,Area::Party,1);pc.party_steps=20;bag_open(&mut pc,&mut g);
    let d=pc.item_bag.as_ref().unwrap().debug();
    assert_eq!(d["pocket"],0,"storage explicitly requests OPEN_BAG_ITEMS");assert_eq!(d["row"],1);
    tap(&mut pc,&mut g,128);
    assert_eq!(g.bag_menu_memory.main[0],BagPosition {row:2,scroll:0},"live global must track the owner");
    tap(&mut pc,&mut g,2);wait(&mut pc,&mut g,|r|matches!(r.task,Task::ItemReopen(0,_)));
    assert_eq!(g.bag_menu_memory.main[0],BagPosition {row:2,scroll:0});
    assert_eq!((g.bag_menu_memory.tm,g.bag_menu_memory.berry),(tm,berry));
    assert!(!g.bag_menu_memory.bag_open);
}

#[test]
fn storage_items_real_take_switch_give_preserves_full_sparse_mons_and_stale_id_cannot_revive() {
    let (mut g, mut pc) = fixture();
    let mut expected = serde_json::to_value(g.to_save()).unwrap();
    pc.item_action(Action::TakeItem, &mut g);
    frame(&mut pc, &mut g, 0);
    assert_eq!(g.pc_boxes[0].get_slot(3).unwrap().held_item.as_deref(), Some("POTION"));
    frame(&mut pc, &mut g, 0); // source state1 changes the actual owner now
    assert!(g.pc_boxes[0].get_slot(3).unwrap().held_item.is_none());
    finish(&mut pc, &mut g);
    select(&mut pc, &mut g, Area::Box, 4);
    pc.item_action(Action::SwitchItem, &mut g);
    finish(&mut pc, &mut g);
    assert_eq!(g.pc_boxes[0].get_slot(4).unwrap().held_item.as_deref(), Some("POTION"));
    // Sparse physical party slot5 maps to Vec0, rather than Vec5.
    pc.party_positions = vec![5, 1]; pc.party_steps = 20;
    select(&mut pc, &mut g, Area::Party, 5);
    pc.item_action(Action::GiveItem, &mut g); finish(&mut pc, &mut g);
    assert_eq!(g.party[0].held_item.as_deref(), Some("SUPER_POTION"));
    assert!(!pc.items.as_ref().unwrap().is_active_item_moving());
    assert_ne!(pc.items.as_ref().unwrap().moving_item(), 0);
    expected["pc_boxes"][0]["mons"][0]["held_item"] = serde_json::Value::Null;
    expected["pc_boxes"][0]["mons"][1]["held_item"] = serde_json::json!("POTION");
    expected["party"][0]["held_item"] = serde_json::json!("SUPER_POTION");
    assert_eq!(serde_json::to_value(g.to_save()).unwrap(), expected);
    select(&mut pc, &mut g, Area::Party, 1);
    pc.quick = true;
    bag_open(&mut pc, &mut g); tap(&mut pc, &mut g, 2);
    wait(&mut pc, &mut g, |r| matches!(r.task, Task::ItemReopen(0, _)));
    assert_eq!(pc.item_saved_hand, 0);
    wait(&mut pc, &mut g, |r| r.task == Task::Main);
    assert_eq!((pc.cursor.area(), pc.cursor.slot(), pc.party_steps), (Area::Party, 1, 20));
    assert!(pc.quick);
    assert!(!pc.items.as_ref().unwrap().is_active_item_moving());
    assert_eq!(pc.items.as_ref().unwrap().moving_item(), 0);
    assert_eq!(serde_json::to_value(g.to_save()).unwrap(), expected);
    let save = firered_data::SaveState::from_json(&g.to_save().to_json()).unwrap();
    assert_eq!(serde_json::to_value(save).unwrap(), expected);
}

#[test]
fn storage_items_bag_commit_is_on_reopen_zero_and_cancel_keeps_payload_and_cursor_memory() {
    let (mut g, mut pc) = fixture();
    g.pc_box_cursor = 13;
    select(&mut pc, &mut g, Area::Box, 29);
    let baseline = serde_json::to_value(g.to_save()).unwrap();
    bag_open(&mut pc, &mut g);
    assert_eq!(pc.help_owner_context(), Some(9));
    tap(&mut pc, &mut g, 1);
    wait(&mut pc, &mut g, |r| matches!(r.task, Task::ItemReopen(0, _)));
    assert_eq!(serde_json::to_value(g.to_save()).unwrap(), baseline, "exit fade cannot commit early");
    frame(&mut pc, &mut g, 0);
    assert_eq!(g.pc_boxes[13].get_slot(29).unwrap().held_item.as_deref(), Some("POTION"));
    assert_eq!(g.bag.count("POTION"), 1);
    wait(&mut pc, &mut g, |r| r.task == Task::Main);
    assert_eq!((g.pc_box_cursor, pc.cursor.area(), pc.cursor.slot()), (13, Area::Box, 29));
    let after = serde_json::to_value(g.to_save()).unwrap();
    bag_open(&mut pc, &mut g); tap(&mut pc, &mut g, 128); // CLOSE BAG row
    tap(&mut pc, &mut g, 2);
    wait(&mut pc, &mut g, |r| r.task == Task::Main);
    assert_eq!(serde_json::to_value(g.to_save()).unwrap(), after);
    assert!(!g.bag_menu_memory.bag_open, "CloseBag returns Win0 ownership and clears bagOpen");
    assert_eq!(g.bag_menu_memory.main[0].row, 1);
    assert_eq!(serde_json::to_value(firered_data::SaveState::from_json(&g.to_save().to_json()).unwrap()).unwrap(), after);
}

#[test]
fn storage_items_tm_case_and_berry_parent_return_deliver_only_chosen_item() {
    for (item, expected_id) in [("TM02", 290), ("CHERI_BERRY", 133)] {
        let (mut g, mut pc) = fixture();
        g.bag = Bag::default();
        assert!(g.bag.add(item, 1));
        select(&mut pc, &mut g, Area::Party, 1);
        pc.party_steps = 20;
        bag_open(&mut pc, &mut g);
        tap(&mut pc, &mut g, 16); bag_ready(&mut pc, &mut g); // KEY ITEMS
        tap(&mut pc, &mut g, 1); // selects CASE / POUCH; callback opens it
        bag_ready(&mut pc, &mut g);
        assert_ne!(pc.item_bag.as_ref().unwrap().view().screen, crate::storage_item_bag::BagScreen::Main);
        tap(&mut pc, &mut g, 1);
        wait(&mut pc, &mut g, |r| matches!(r.task, Task::ItemReopen(0, _)));
        assert_eq!(pc.item_chosen_bag, expected_id);
        assert!(g.party[1].held_item.is_none());
        wait(&mut pc, &mut g, |r| r.task == Task::Main);
        assert_eq!(g.party[1].held_item.as_deref(), Some(item));
        assert_eq!(g.bag.count(item), 0);
        assert_eq!((pc.cursor.area(), pc.cursor.slot(), pc.party_steps), (Area::Party, 1, 20));
    }
}

#[test]
fn storage_items_full_bag_and_default_no_close_keep_real_item_owner() {
    let (mut g, mut pc) = fixture();
    g.bag.slots[0].1 = 999;
    let before = serde_json::to_value(g.to_save()).unwrap();
    pc.item_action(Action::ItemToBag, &mut g); frame(&mut pc, &mut g, 0);
    assert_eq!(pc.task, Task::Item(ItemTaskKind::ToBag, 3));
    assert_eq!(serde_json::to_value(g.to_save()).unwrap(), before);
    finish(&mut pc, &mut g);
    pc.item_action(Action::TakeItem, &mut g); finish(&mut pc, &mut g);
    frame(&mut pc, &mut g, 2); frame(&mut pc, &mut g, 0);
    assert_eq!(pc.task, Task::Item(ItemTaskKind::CloseHolding, 0));
    frame(&mut pc, &mut g, 0);
    assert_eq!(pc.choice, 1);
    frame(&mut pc, &mut g, 1);
    assert_eq!(pc.task, Task::Main);
    assert!(pc.items.as_ref().unwrap().is_active_item_moving());
    assert_eq!(g.bag.count("POTION"), 999);
}

#[test]
fn storage_items_first_berry_to_bag_sets_real_pouch_flag_and_keeps_every_other_mon_field() {
    let (mut g, mut pc) = fixture();
    g.bag = Bag::default();
    g.set_flag_value("FLAG_SYS_GOT_BERRY_POUCH",false);
    let owner = g.pc_boxes[0].get_slot_mut(3).unwrap();
    owner.held_item = Some("CHERI_BERRY".into());
    let mut expected = owner.clone(); expected.held_item = None;
    select(&mut pc, &mut g, Area::Box, 3);
    pc.item_action(Action::ItemToBag, &mut g);
    frame(&mut pc, &mut g, 0);
    assert_eq!(g.bag.count("CHERI_BERRY"),1);
    assert_eq!(g.bag.count("BERRY_POUCH"),1);
    assert!(g.to_save().flags.iter().any(|f| f == "FLAG_SYS_GOT_BERRY_POUCH"));
    assert_eq!(serde_json::to_value(g.pc_boxes[0].get_slot(3).unwrap()).unwrap(),serde_json::to_value(expected).unwrap());
}

#[test]
fn storage_items_reopen_matches_105_complete_original_cb2_task_scheduler_palette_and_owner_rows() {
    use std::io::{BufRead, BufReader};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-items/oracle/fixtures/lifecycle.csv");
    let mut lines = BufReader::new(std::fs::File::open(path).unwrap()).lines();
    let header: Vec<String> = lines.next().unwrap().unwrap().split(',').map(str::to_owned).collect();
    let mut fixture_state = None;
    let mut count = 0;
    for line in lines {
        let line = line.unwrap();
        let row: Vec<&str> = line.split(',').collect();
        let n = |key: &str| -> i32 { row[header.iter().position(|k| k == key).unwrap()].parse().unwrap() };
        let case = n("case");
        if !(1..=3).contains(&case) { continue; }
        if n("callback") == 0 {
            let (mut game, mut pc) = fixture();
            game.party = vec![mon(None, 5)];
            pc.party_positions = vec![5];
            pc.party_steps = if n("in_party") != 0 {20} else {0};
            game.pc_boxes[0].insert_slot(29, mon(None, 29)).unwrap();
            let area = if n("cursor_area") == 0 {Area::Box} else {Area::Party};
            pc.cursor.restore_position(area,n("cursor_pos") as u8,false);
            pc.item_saved_hand = n("cached_item") as u16;
            pc.item_chosen_bag = n("chosen_item") as u16;
            pc.items = None; pc.graphics = None; pc.item_display = None;
            pc.task = Task::ItemReopen(0,0);
            crate::game::set_key_repeat_start_delay(40);
            fixture_state = Some((game, pc));
        }
        let (game, pc) = fixture_state.as_mut().unwrap();
        if n("callback") != 0 { frame(pc, game, 0); }
        let (task,state) = match pc.task {
            Task::ItemReopen(s,_) => (0,s as i32),
            Task::ItemReshow(s) => (3,s as i32),
            Task::Main => (4,0),
            _ => panic!("source lifecycle unexpected {}",pc.debug()),
        };
        assert_eq!((task,state),(n("task"),n("state")),"case{case} callback{}",n("callback"));
        assert_eq!((pc.cursor.area() as i32,pc.cursor.slot() as i32),(n("cursor_area"),n("cursor_pos")));
        assert_eq!(i32::from(pc.party_steps != 0),n("in_party"));
        let owner = if pc.cursor.area() == Area::Party {&game.party[0]}
                    else {game.pc_boxes[0].get_slot(29).unwrap()};
        let actual_item = owner.held_item.as_deref().and_then(|s| firered_data::ItemDb::shared().index_of(s)).unwrap_or(0);
        assert_eq!(actual_item as i32,n("item"));
        assert_eq!(game.bag.count("POTION") as i32,n("bag_potion"));
        assert_eq!(crate::game::key_repeat_start_delay(),n("repeat_start"));
        let active = pc.items.as_ref().map_or(0,|i| i.icons().iter().filter(|i|i.active).count());
        let held = pc.items.as_ref().map_or(0,|i| i.icons().iter().filter(|i|i.active && i.area == 2).count());
        assert_eq!((active as i32,held as i32),(n("active_icons"),n("held_icons")));
        assert_eq!(pc.items.as_ref().map_or(0,|i| i.moving_item()) as i32,n("moving_item"));
        assert_eq!(i32::from(pc.item_fade.as_ref().is_some_and(crate::fade::PaletteFade::active)),n("fade_active"));
        if n("callback") >= 15 {
            let (bg,obj) = pc.item_palette_coefficients();
            let word = |c:u8| {let v=(31*(16-i32::from(c)))>>4; v|(v<<5)|(v<<10)};
            assert_eq!((word(bg),word(obj)),(n("bg0"),n("obj0")),"source shown BG/OBJ case{case} callback{}",n("callback"));
        }
        count += 1;
    }
    assert_eq!(count,105); // three entry snapshots plus34 callbacks each
}
