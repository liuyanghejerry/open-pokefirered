const FOSSIL_ROOM: &str = "CinnabarIsland_PokemonLab_ExperimentRoom";
const FOSSIL_STATE: &str = "VAR_MAP_SCENE_CINNABAR_ISLAND_POKEMON_LAB_EXPERIMENT_ROOM_REVIVE_STATE";
const FOSSIL_KIND: &str = "VAR_MAP_SCENE_CINNABAR_ISLAND_POKEMON_LAB_EXPERIMENT_ROOM_WHICH_FOSSIL";
const FOSSIL_CASES: [(&str,&str,&str,&str,u16);3] = [
    ("HELIX_FOSSIL","OMANYTE","FLAG_GOT_HELIX_FOSSIL","FLAG_REVIVED_HELIX",1),
    ("DOME_FOSSIL","KABUTO","FLAG_GOT_DOME_FOSSIL","FLAG_REVIVED_DOME",2),
    ("OLD_AMBER","AERODACTYL","FLAG_GOT_OLD_AMBER","FLAG_REVIVED_AMBER",3),
];
fn fossil_original_fixture(indices:&[usize])->FireRedGame {
    let mut g=game_on(FOSSIL_ROOM,12,4);g.text_speed=2;g.actor.set_facing(Direction::Up);
    for &i in indices {let (item,_,got,_,_)=FOSSIL_CASES[i];assert!(g.bag.add(item,1));g.set_flag(got);}
    g
}
fn fossil_original_begin(g:&mut FireRedGame) {
    field082_tap(g,GbButton::A);
    assert!(g.script_run.is_some(),"the original fossil script owns the interaction");
    assert!(g.dialogue.is_none(),"no replacement Dialogue");
}
fn fossil_original_menu(g:&mut FireRedGame)->Vec<String> {
    field029_drive_until(g,"original fossil multichoice",|g|g.multichoice.is_some());
    idle_frames(g,30);
    g.multichoice.as_ref().unwrap().rows().into_iter().map(str::to_owned).collect()
}
fn fossil_original_choose(g:&mut FireRedGame,row:usize) {
    for _ in 0..row {field082_tap(g,GbButton::Down);}
    field082_tap(g,GbButton::A);
}
fn fossil_original_deposit(g:&mut FireRedGame,index:usize,row:usize) {
    let (item,species,_,revived,kind)=FOSSIL_CASES[index];
    let party=serde_json::to_value(&g.party).unwrap();
    fossil_original_begin(g);fossil_original_menu(g);fossil_original_choose(g,row);
    field082_wait_choice(g,"explicit fossil revival confirmation");
    idle_frames(g,600);
    assert_eq!(g.bag.count(item),1,"holding YES/NO cannot consume the fossil");
    assert_eq!(g.vars.get(FOSSIL_STATE),0);assert!(!g.has_flag(revived));
    let text=field082_answer(g,true,"accept fossil revival");
    assert!(text.contains("handed"),"{text}");
    assert_eq!(g.bag.count(item),1,"the handover message precedes removeitem");
    let said=field082_finish(g,"leave the fossil with the scientist").join(" ");
    assert!(said.contains("time"),"{said}");
    assert_eq!(g.bag.count(item),0);assert_eq!(g.vars.get(FOSSIL_STATE),1);assert_eq!(g.vars.get(FOSSIL_KIND),kind);
    assert!(!g.has_flag(revived));assert_eq!(serde_json::to_value(&g.party).unwrap(),party);
    assert!(!g.dex_caught.iter().any(|s|s==species));
}
fn fossil_original_return(g:&mut FireRedGame) {
    // Exercise the original entrance OnTransition, rather than assigning state2.
    g.enter_map("CinnabarIsland_PokemonLab_Entrance",25,5);
    assert_eq!(g.vars.get(FOSSIL_STATE),2);
    g.enter_map(FOSSIL_ROOM,12,4);g.actor.set_facing(Direction::Up);
}
fn fossil_original_collect(g:&mut FireRedGame,index:usize,full:bool) {
    let (_,species,_,revived,_)=FOSSIL_CASES[index];
    let party=g.party.len();let boxed=g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>();
    fossil_original_begin(g);
    let text=field082_read_text(g,"revived species announcement");
    assert!(text.contains("back to life"),"{text}");
    assert!(!g.has_flag(revived),"announcement is before givemon");
    field082_wait_choice(g,"nickname revived Pokemon");
    assert!(g.has_flag(revived));assert_eq!(g.vars.get(FOSSIL_STATE),0);
    field082_tap(g,GbButton::Down);field082_tap(g,GbButton::A);
    field082_finish(g,"receive revived Pokemon");
    let mon=if full {
        assert_eq!(g.party.len(),party);assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),boxed+1);
        g.pc_boxes.iter().flat_map(|b|b.mons.iter()).find(|m|m.species==species)
    }else{assert_eq!(g.party.len(),party+1);g.party.iter().find(|m|m.species==species)}.unwrap();
    assert_eq!(mon.level,5);assert_eq!(mon.met_level,5);assert!(g.dex_caught.iter().any(|s|s==species));
}
#[test]
fn fossil_original_offer_uses_obtained_flags_and_each_original_multichoice() {
    for (indices,expected) in [
        (vec![0],vec!["HELIX FOSSIL","EXIT"]),(vec![1],vec!["DOME FOSSIL","EXIT"]),
        (vec![2],vec!["OLD AMBER","EXIT"]),(vec![0,2],vec!["HELIX FOSSIL","OLD AMBER","EXIT"]),
        (vec![1,2],vec!["DOME FOSSIL","OLD AMBER","EXIT"]),
    ] {
        let mut g=fossil_original_fixture(&indices);let bag=serde_json::to_value(&g.bag).unwrap();
        fossil_original_begin(&mut g);assert_eq!(fossil_original_menu(&mut g),expected);
        field082_tap(&mut g,GbButton::B);field082_finish(&mut g,"cancel fossil list");
        assert_eq!(serde_json::to_value(&g.bag).unwrap(),bag);assert_eq!(g.vars.get(FOSSIL_STATE),0);
    }
    let mut g=fossil_original_fixture(&[]);g.bag.add("HELIX_FOSSIL",1);
    fossil_original_begin(&mut g);let said=field082_finish(&mut g,"inventory alone is not acquisition history").join(" ");
    assert!(said.contains("fossil"),"{said}");assert_eq!(g.bag.count("HELIX_FOSSIL"),1);assert_eq!(g.vars.get(FOSSIL_STATE),0);
}
#[test]
fn fossil_original_declining_revival_keeps_fossil_party_and_scene_unchanged() {
    let mut g=fossil_original_fixture(&[0]);let party=serde_json::to_value(&g.party).unwrap();
    fossil_original_begin(&mut g);fossil_original_menu(&mut g);fossil_original_choose(&mut g,0);
    field082_answer(&mut g,false,"decline scientist offer");field082_finish(&mut g,"declined revival");
    assert_eq!(g.bag.count("HELIX_FOSSIL"),1);assert_eq!(g.vars.get(FOSSIL_STATE),0);
    assert_eq!(serde_json::to_value(&g.party).unwrap(),party);assert!(!g.has_flag("FLAG_REVIVED_HELIX"));
}
#[test]
fn fossil_original_all_three_require_leaving_room_and_deliver_once_with_save_roundtrip() {
    for index in 0..3 {for full in [false,true] {
        let mut g=fossil_original_fixture(&[index]);
        if full {while g.party.len()<6 {g.party.push(g.party[0].clone());}}
        fossil_original_deposit(&mut g,index,0);
        fossil_original_begin(&mut g);let said=field082_finish(&mut g,"still reviving without leaving").join(" ");
        assert!(said.contains("time"),"{said}");assert_eq!(g.vars.get(FOSSIL_STATE),1);
        let save=g.to_save();let mut loaded=FireRedGame::new(FOSSIL_ROOM).unwrap();loaded.load_save(&save);
        assert_eq!(loaded.vars.get(FOSSIL_STATE),1,"Continue in this room is not a walk through the entrance");
        fossil_original_return(&mut loaded);fossil_original_collect(&mut loaded,index,full);
        let save=loaded.to_save();let mut g=FireRedGame::new(FOSSIL_ROOM).unwrap();g.load_save(&save);
        fossil_original_begin(&mut g);field082_finish(&mut g,"repeat after receipt");
        assert_eq!(g.party.iter().chain(g.pc_boxes.iter().flat_map(|b|b.mons.iter())).filter(|m|m.species==FOSSIL_CASES[index].1).count(),1);
    }}
}
#[test]
fn fossil_original_can_choose_amber_after_mt_moon_fossil_in_the_same_list() {
    let mut g=fossil_original_fixture(&[1,2]);fossil_original_deposit(&mut g,2,1);
    assert_eq!(g.bag.count("DOME_FOSSIL"),1);assert_eq!(g.vars.get(FOSSIL_KIND),3);
    fossil_original_return(&mut g);fossil_original_collect(&mut g,2,false);
    fossil_original_begin(&mut g);assert_eq!(fossil_original_menu(&mut g),["DOME FOSSIL","EXIT"]);
}
#[test]
fn fossil_original_legacy_receipts_migrate_without_inventing_obtained_history_or_touching_input_save() {
    for (index,legacy) in ["revived_helix","revived_dome","revived_amber"].into_iter().enumerate() {
        let g=fossil_original_fixture(&[]);let mut save=g.to_save();save.story_flags.push(legacy.into());
        let before=serde_json::to_value(&save).unwrap();let mut loaded=FireRedGame::new(FOSSIL_ROOM).unwrap();loaded.load_save(&save);
        assert!(loaded.has_flag(FOSSIL_CASES[index].3));assert!(!loaded.has_flag(FOSSIL_CASES[index].2));
        assert!(!loaded.story_flags.iter().any(|s|s==legacy));assert_eq!(serde_json::to_value(&save).unwrap(),before);
    }
}

#[test]
fn fossil_original_full_storage_retains_pending_revival_for_a_later_visit() {
    for (index, &(item, species, _, receipt, kind)) in FOSSIL_CASES.iter().enumerate() {
        let mut g = fossil_original_fixture(&[index]);
        g.party.resize(6, g.party[0].clone());
        assert_eq!(g.pc_boxes.len(), firered_data::save::TOTAL_PC_BOXES);
        for b in &mut g.pc_boxes {
            b.mons = vec![g.party[0].clone(); firered_data::save::PC_BOX_CAPACITY];
        }
        fossil_original_deposit(&mut g, index, 0);
        fossil_original_return(&mut g);
        for attempt in 0..2 {
            fossil_original_begin(&mut g);
            let text = field082_finish(&mut g, "full party and full PC").join(" ");
            assert!(text.contains("room"), "{species} attempt {attempt}: {text}");
            assert_eq!((g.vars.get(FOSSIL_STATE), g.vars.get(FOSSIL_KIND)), (2, kind));
            assert!(!g.has_flag(receipt));
            assert_eq!(g.bag.count(item), 0);
            let save = g.to_save();
            g = FireRedGame::new(FOSSIL_ROOM).unwrap();
            g.load_save(&save);
        }
        // Deliberately free one PC slot in the full-storage fixture.
        g.pc_boxes[0].mons.pop();
        fossil_original_collect(&mut g, index, true);
        assert!(g.has_flag(receipt));
        fossil_original_begin(&mut g);
        field082_finish(&mut g, "the collected fossil cannot be delivered again");
        assert_eq!(g.pc_boxes.iter().flat_map(|b| &b.mons).filter(|m| m.species == species).count(), 1);
    }
}
