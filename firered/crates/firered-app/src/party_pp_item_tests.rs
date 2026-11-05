use super::*;

#[test]
fn pp_items_native_numeric_and_friendship_match_original_c() {
    let inputs = include_bytes!("../../../assets/pp_items_native/numeric-inputs.bin");
    let expected = include_bytes!("../../../assets/pp_items_native/numeric-expected.bin");
    assert_eq!(inputs.len() / 18, 69_376);
    assert_eq!(expected.len(), inputs.len() / 18 * 11);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let names = ["ETHER", "MAX_ETHER", "ELIXIR", "MAX_ELIXIR", "PP_UP", "PP_MAX"];
    let mut mon = Mon::new(&game.pokedex, "SQUIRTLE", 20, &["TACKLE", "GROWL", "SKETCH", "FIRE_BLAST"]);
    mon.met_location = Some(firered_data::quest_log::native_map_section("PalletTown").unwrap() as u8);
    game.party = vec![mon.clone()];
    let mut moves: std::collections::HashMap<u8,String> = [1,5,10,15,20,25,30,35,40].into_iter()
        .map(|pp| (pp, game.pokedex.all_moves().find(|m|m.pp==pp).unwrap().name.clone())).collect();
    moves.insert(0,"NONE".into());
    for (case,(data,want)) in inputs.chunks_exact(18).zip(expected.chunks_exact(11)).enumerate() {
        let mut pp = PpItem::new(&game,names[data[0] as usize]).unwrap();
        pp.slot = data[1];
        mon.friendship = data[2];
        mon.held_item = if data[3]!=0 {Some("SOOTHE_BELL".into())} else {None};
        mon.pokeball = if data[4]!=0 {11} else {4};
        mon.met_location = Some(if data[5]!=0 {firered_data::quest_log::native_map_section("PalletTown").unwrap() as u8} else {250});
        for i in 0..4 { mon.moves[i]=(moves[&data[6+i]].clone(),data[10+i]);mon.pp_ups[i]=data[14+i]; }
        let before = mon.clone();
        let no_effect = pp.no_effect(&mon,&game.pokedex);
        assert_eq!(mon,before,"preflight mutated case {case}");
        let changed = pp.apply(&mut mon,&game.pokedex);
        game.party[0]=mon.clone();
        if changed && matches!(pp.kind,Kind::Boost {..}) {game.adjust_friendship(0,FriendshipEvent::Vitamin);}
        let got: Vec<u8> = [no_effect as u8,(!changed) as u8,game.party[0].friendship].into_iter()
            .chain(mon.moves.iter().map(|m|m.1)).chain(mon.pp_ups.iter().copied()).collect();
        assert_eq!(got,want,"case {case}: {data:?}");
    }
}

#[test]
fn pp_items_native_move_input_matches_original_c_for_all_new_key_combinations() {
    let inputs = include_bytes!("../../../assets/pp_items_native/menu-inputs.bin");
    let expected = include_bytes!("../../../assets/pp_items_native/menu-expected.bin");
    assert_eq!(inputs.len()/4,10_240);
    assert_eq!(inputs.len(),expected.len());
    for (data,want) in inputs.chunks_exact(4).zip(expected.chunks_exact(4)) {
        let key = u16::from_le_bytes([data[0],data[1]]);
        let mut cursor = data[3];
        let action = move_input(&mut cursor,data[2],key);
        let code = match action {MoveInput::None=>0,MoveInput::Choose=>1,MoveInput::Cancel=>2,MoveInput::Moved=>3};
        assert_eq!([code,cursor],[want[0],want[1]],"new={key:04x}, count={}, cursor={}",data[2],data[3]);
    }
}
