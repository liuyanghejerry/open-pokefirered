fn original_silph_fixture(door: &firered_data::silph_doors::SilphDoor,
    point: usize, picked: bool, card: bool, opened: bool) -> FireRedGame {
    let mut g=game_on(&door.map,0,0);
    // Isolate the background-event owner from a trainer sight line. This is
    // declared fixture state before the first actual interaction callback.
    g.defeated_trainers=g.npcs.iter().filter_map(|n|n.trainer_id.clone()).collect();
    if picked {g.set_flag("FLAG_HIDE_SILPH_CO_5F_CARD_KEY");}
    if card {g.bag.add("CARD_KEY",1);}
    if opened {g.flags.set(&door.flag);g.enter_map(&door.map,0,0);}
    let signs:Vec<_>=g.events.bg_events.iter().filter(|s|s.script==door.lock_script)
        .map(|s|(s.x,s.y)).collect();
    let (x,y)=signs[point];
    let (sx,sy,face)=[(x-1,y,Direction::Right),(x+1,y,Direction::Left),
        (x,y+1,Direction::Up),(x,y-1,Direction::Down)].into_iter()
        .find(|&(sx,sy,_)|!g.map.is_blocked(sx,sy)
            &&!g.npcs.iter().any(|n|n.active&&n.tile()==(sx,sy)))
        .expect("original door has a walkable interaction side");
    g.teleport(sx,sy);g.actor.set_facing(face);g
}
fn original_silph_begin(g:&mut FireRedGame,source:&str)->String {
    field082_tap(g,GbButton::A);
    assert!(g.script_run.is_some(),"original door script owns interaction");
    assert!(g.dialogue.is_none(),"no replacement Dialogue");
    let text=field082_read_text(g,"original Silph door text");
    assert_eq!(g.native_field_message.debug()["source"],source);text
}
#[test]
fn original_silph_all_eighty_entry_points_wait_for_message_and_unlock_sound_then_save_flag() {
    let mut points=0;
    for (index,door) in firered_data::silph_doors::doors().iter().enumerate() {
        let base=game_on(&door.map,0,0);
        let count=base.events.bg_events.iter().filter(|s|s.script==door.lock_script).count();
        for point in 0..count {
            points+=1;
            let mut g=original_silph_fixture(door,point,true,true,false);
            let before:Vec<_>=door.open.iter().map(|t|g.map.block_at(t.x,t.y)).collect();
            original_silph_begin(&mut g,"Text_CardKeyOpenedDoor");
            assert_eq!(g.vars.get("VAR_TEMP_1"),index as u16+1);
            assert_eq!(g.vars.get("VAR_0x8004"),g.flags.num(&door.flag).unwrap());
            assert_eq!(g.flags.get(&door.flag),Some(false));
            idle_frames(&mut g,1200);
            assert_eq!(door.open.iter().map(|t|g.map.block_at(t.x,t.y)).collect::<Vec<_>>(),before);
            assert_eq!(g.flags.get(&door.flag),Some(false),"text still owns completion");
            field029_drive_until(&mut g,"original door tile edits",|g|
                door.open.iter().all(|t|g.map.block_at(t.x,t.y)&0xfff==door.block(t)));
            assert_eq!(g.flags.get(&door.flag),Some(false),"unlock SE precedes flag");
            field082_finish(&mut g,"original Silph unlock finishes");
            assert_eq!(g.flags.get(&door.flag),Some(true));
            assert_eq!(g.bag.count("CARD_KEY"),1);
            for (i,t) in door.open.iter().enumerate() {
                assert_eq!(g.map.block_at(t.x,t.y),(before[i]&0xf000)|door.block(t));
            }
            let sfx=|g:&FireRedGame,name:&str|g.sfx.recent().iter().filter(|e|e.name==name).count();
            assert_eq!(sfx(&g,"MUS_LEVEL_UP"),1);assert_eq!(sfx(&g,"SE_UNLOCK"),1);
            // The original special sets a numeric flag, without needing an
            // invented readable story marker. Debug exposes that real store.
            assert!(g.debug_server_state()["native_flags"].as_array().unwrap()
                .iter().any(|n|n==&door.flag));
            original_silph_begin(&mut g,"Text_TheDoorIsOpen");
            field082_finish(&mut g,"original already open door");
            assert_eq!(sfx(&g,"MUS_LEVEL_UP"),1);assert_eq!(sfx(&g,"SE_UNLOCK"),1);
            let save=g.to_save();let mut loaded=FireRedGame::new(&door.map).unwrap();loaded.load_save(&save);
            assert_eq!(loaded.flags.get(&door.flag),Some(true));
            for t in &door.open {assert_eq!(loaded.map.block_at(t.x,t.y)&0xfff,door.block(t));}
        }
    }
    assert_eq!(points,80);
}
#[test]
fn original_silph_card_pickup_flag_controls_all_twenty_doors_independently_of_inventory() {
    for door in firered_data::silph_doors::doors() {
        for card in [false,true] {
            let mut g=original_silph_fixture(&door,0,false,card,false);
            let before:Vec<_>=door.open.iter().map(|t|g.map.block_at(t.x,t.y)).collect();
            original_silph_begin(&mut g,"Text_ItNeedsCardKey");
            field082_finish(&mut g,"no original card pickup flag");
            assert_eq!(g.flags.get(&door.flag),Some(false));
            assert_eq!(door.open.iter().map(|t|g.map.block_at(t.x,t.y)).collect::<Vec<_>>(),before);
            assert_eq!(g.bag.count("CARD_KEY"),u16::from(card));
        }
        let mut g=original_silph_fixture(&door,0,true,false,false);
        original_silph_begin(&mut g,"Text_CardKeyOpenedDoor");
        field082_finish(&mut g,"pickup flag without bag entry");
        assert_eq!(g.flags.get(&door.flag),Some(true));assert_eq!(g.bag.count("CARD_KEY"),0);
        let mut g=original_silph_fixture(&door,0,false,false,true);
        original_silph_begin(&mut g,"Text_TheDoorIsOpen");
        field082_finish(&mut g,"open flag has priority over card pickup");
        assert_eq!(g.flags.get(&door.flag),Some(true));
    }
}
#[test]
fn original_silph_door_metadata_matches_native_collision_arguments() {
    for door in firered_data::silph_doors::doors() {
        let g=game_on(&door.map,0,0);
        for t in &door.close {
            let expected=t.id|if t.imp!=0 {0xc00}else{0};
            assert_eq!(door.block(t),expected,"{} ({},{})",door.map,t.x,t.y);
            assert_eq!(g.map.block_at(t.x,t.y)&0xfff,expected);
        }
    }
}
