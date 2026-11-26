use super::*;

fn key(raw: u16) -> InputState { crate::mon_markings::test_support::input(raw) }
fn tick(pc: &mut StorageRuntime, game: &mut FireRedGame, raw: u16) {
    pc.tick(&key(raw), raw, game);
}
fn seed() -> FireRedGame {
    let mut game=FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    let saved=firered_data::save::SaveState::from_json(include_str!("../../../../../assets/recreation-storage-items/runtime/native-002/workflow/actual-start-save.json")).unwrap();
    game.load_save(&saved);
    let mon=game.party[0].clone();
    game.party.resize(6,mon.clone());
    game.pc_boxes[13]=PcBox::new_default(13);
    game.pc_boxes[13].insert_slot(29,mon).unwrap();
    game.pc_box_cursor=13;
    game
}
fn state(pc:&StorageRuntime)->(i32,i32) {
    if pc.summary.is_some() || pc.naming.is_some() { return (-1,-1); }
    match pc.task {
        Task::Reopen(s,_) | Task::ItemReopen(s,_) =>(0,s as i32),
        Task::Reshow(s) | Task::ItemReshow(s)=>(3,s as i32),
        Task::Main=>(4,0),
        Task::ScreenChange(_) | Task::ItemNameChange =>(6,0),
        Task::Name(s) | Task::ItemNameFade(s)=>(10,s as i32),
        Task::Summary(s)=>(11,s as i32),
        _=>panic!("unexpected source task {:?}",pc.task),
    }
}

#[test]
fn pc_roundtrip_original_c_fades_change_screen_return_init_and_reshow_every_callback() {
    let mut fixture=None;
    let mut rows=0;
    for line in include_str!("../../../../../assets/recreation-storage-roundtrip/oracle/roundtrip-003/observations.csv").lines().skip(1) {
        let r:Vec<i32>=line.split(',').map(|s|s.parse().unwrap()).collect();
        let n=|i:usize|r[i];
        if n(1)==0 {
            let mut game=seed();
            let mut pc=StorageRuntime::new(n(2) as u8,game.party.len());
            let area=if n(3)==1 {Area::Title} else if n(4)==0 {Area::Box} else {Area::Party};
            let slot=if area==Area::Box {29} else if area==Area::Party {2} else {0};
            pc.cursor.restore_position(area,slot,n(5)!=0);
            pc.party_steps=if n(4)==0 {0}else{20};
            if n(5)!=0 {pc.held=Some(game.party[2].clone());}
            pc.initialize_box_graphics(13,&game.pc_boxes);
            pc.palette_obj_first=n(6)!=0;
            pc.task=if n(3)==0 {Task::Summary(0)} else if n(2)==3 {Task::ItemNameFade(0)} else {Task::Name(0)};
            crate::game::set_key_repeat_start_delay(20);
            fixture=Some((game,pc));
        }
        let (game,pc)=fixture.as_mut().unwrap();
        if n(1)!=0 {
            // This source fixture explicitly supplies immediate UI-return
            // services. Real UI owners are tested independently below.
            if pc.summary.is_some() || pc.naming.is_some() {
                pc.summary=None;pc.naming=None;pc.task=Task::ScreenReturn;
            }
            tick(pc,game,0);
        }
        assert_eq!(state(pc),(n(7),n(8)),"case {} callback {} {:?}",n(0),n(1),pc.debug());
        assert_eq!(pc.cursor.area() as i32,n(10));
        assert_eq!(pc.cursor.slot() as i32,n(11));
        assert_eq!(i32::from(pc.party_steps!=0),n(12));
        assert_eq!(crate::game::key_repeat_start_delay(),n(13));
        if n(7)==10 || n(7)==11 || n(7)==6 || n(7)==3 || n(7)==4 {
            let (bg,obj)=pc.item_palette_coefficients();
            let word=|c:u8|{let v=(31*(16-i32::from(c)))>>4;v|(v<<5)|(v<<10)};
            assert_eq!((word(bg),word(obj)),(n(15),n(16)),"case{} callback{}",n(0),n(1));
            assert_eq!(i32::from(pc.item_fade.as_ref().is_some_and(crate::fade::PaletteFade::active)),n(14));
        }
        rows+=1;
    }
    assert!(rows>3000);
}

#[test]
fn pc_roundtrip_exit_target_leaf_matches_all_original_c_normal_box_pairs() {
    let mut game=seed();
    let mut rows=0;
    for line in include_str!("../../../../../assets/recreation-storage-roundtrip/oracle/current-box-001/observations.tsv").lines().skip(1) {
        let r:Vec<_>=line.split('\t').collect();
        if r[0]!="exit" {continue;}
        let n=|i:usize|r[i].parse::<u16>().unwrap();
        let mut pc=StorageRuntime::new(2,game.party.len());
        pc.entry_box=Some(n(1) as u8);
        game.pc_box_cursor=n(2) as usize;
        game.set_flag_value("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE",n(3)!=0);
        game.vars.set("VAR_PC_BOX_TO_SEND_MON",n(4));
        let party=game.party.clone();let boxes=game.pc_boxes.clone();let bag=game.bag.clone();
        pc.commit_pc_exit(&mut game);
        assert_eq!(u16::from(game.flags.get("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE")==Some(true)),n(7));
        assert_eq!(game.vars.get("VAR_PC_BOX_TO_SEND_MON"),n(8));
        assert_eq!(game.pc_box_cursor,n(5) as usize);
        assert_eq!(game.party,party);assert_eq!(game.pc_boxes,boxes);assert_eq!(game.bag,bag);
        rows+=1;
    }
    assert_eq!(rows,2352);
}

#[test]
fn pc_roundtrip_box_naming_real_loader_locks_ok_until_pressed_callback_then_fades_and_reopens() {
    for option in 0..4 {
        for holding in [false,true] {
            let mut game=seed();
            let mut pc=StorageRuntime::new(option,game.party.len());
            pc.cursor.restore_position(Area::Title,0,holding);
            pc.party_steps=20;pc.quick=true;
            if holding {pc.held=Some(game.party[2].clone());}
            pc.initialize_box_graphics(13,&game.pc_boxes);
            let before=game.to_save();let held=pc.held.clone();
            pc.task=if option==3{Task::ItemNameFade(0)}else{Task::Name(0)};
            let mut saw_naming=false;
            for _ in 0..160 {
                if pc.naming.as_ref().is_some_and(|n|n.input_ready()) {break;}
                tick(&mut pc,&mut game,1); // A is ignored by every load/fade gate.
                saw_naming|=pc.naming.is_some();
            }
            assert!(saw_naming&&pc.naming.as_ref().unwrap().input_ready());
            assert_eq!(pc.naming.as_ref().unwrap().debug()["name"],"");
            assert_eq!(crate::game::key_repeat_start_delay(),16);
            tick(&mut pc,&mut game,1); // A types the original first key, A.
            tick(&mut pc,&mut game,8); // START selects OK.
            tick(&mut pc,&mut game,1); // OK input must not write destination yet.
            assert_eq!(game.pc_boxes[13].name,before.pc_boxes[13].name);
            tick(&mut pc,&mut game,0); // MainState_PressedOKButton / SaveInputText.
            assert_eq!(game.pc_boxes[13].name,"A");
            assert!(pc.naming.is_some());
            let mut saw_return=false;let mut saw_reopen=false;
            for _ in 0..180 {
                if pc.task==Task::Main {break;}
                tick(&mut pc,&mut game,1); // cannot type a second name or act in PC.
                saw_return|=pc.task==Task::ScreenReturn;
                saw_reopen|=matches!(pc.task,Task::Reopen(..)|Task::ItemReopen(..));
            }
            assert_eq!(pc.task,Task::Main);
            assert!(saw_return&&saw_reopen);
            assert_eq!(pc.cursor.area(),Area::Title);
            assert_eq!(pc.held,held);
            assert_eq!(pc.quick,true);assert_eq!(pc.party_steps,20);
            assert_eq!(pc.entry_box,Some(13));
            assert_eq!(crate::game::key_repeat_start_delay(),20);
            let mut expected=before;expected.pc_boxes[13].name="A".into();
            assert_eq!(game.to_save(),expected);
        }
    }
}
