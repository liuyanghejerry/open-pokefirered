fn sacred_ash_state(g:&FireRedGame)->serde_json::Value {medicine_state(g)["ash"].clone()}
fn sacred_ash_open(g:&mut FireRedGame) {
    field_bag_root(g);field_bag_select(g,"SACRED_ASH");field_bag_choice(g,"USE");
}

#[test]
fn sacred_ash_automatically_animates_each_fainted_mon_and_charges_after_last_message() {
    let mut g=field_bag_fixture();g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    assert!(g.bag.add("SACRED_ASH",2));g.party[0].hp=5;
    let mut first=Mon::new(&g.pokedex,"RATTATA",15,&["TACKLE"]);
    first.hp=0;first.max_hp=40;first.status=Some(firered_data::StatusCondition::Poison);
    first.friendship=71;first.moves[0].1=3;
    let mut between=Mon::new(&g.pokedex,"CUBONE",15,&["GROWL"]);between.hp=1;
    let mut last=Mon::new(&g.pokedex,"SHEDINJA",15,&["SCRATCH"]);last.hp=0;
    let mut egg=Mon::new(&g.pokedex,"PIKACHU",5,&["THUNDERSHOCK"]);egg.is_egg=true;
    g.party.extend([first,between,last,egg]);let before=g.party.clone();
    sacred_ash_open(&mut g);
    tm_field_wait(&mut g,"automatic first Sacred Ash effect",|g|sacred_ash_state(g)["phase"]=="Hp");
    assert_eq!(sacred_ash_state(&g)["slot"],1);
    assert_eq!(sacred_ash_state(&g)["hp"],0);
    assert_eq!(g.party[1].hp,40,"original table mutation precedes the HP redraw task");
    assert_eq!(medicine_state(&g)["display_hp"],0);
    assert!(medicine_state(&g)["movie"].is_null(),"Sacred Ash never starts PSA");
    assert!(!g.menu.as_ref().unwrap().message.contains("Use on which"));
    // Original SetPartyMonAilmentGfx runs before the first HP redraw: the
    // retained poison icon must already replace FNT while displayed HP is 0.
    let mut actual=dotzuki_engine::render::FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240,160),dotzuki_engine::render::Rgba::BLACK);
    let mut expected_icon=actual.clone();let mut fainted_icon=actual.clone();
    g.draw(&mut actual);
    let fade=crate::fade::PaletteFade::begin(0,0,0,crate::fade::FadeColor::Black,false);
    g.menu.as_ref().unwrap().draw_give_party_faded(&mut expected_icon,&g.party,&fade,false);
    let mut fainted=g.party.clone();fainted[1].hp=0;
    g.menu.as_ref().unwrap().draw_give_party_faded(&mut fainted_icon,&fainted,&fade,false);
    let coords=firered_data::party_menu::Layout::Single.sprite_coords(1);
    let mut differs=0;
    for y in coords[5]-4..coords[5]+4 {for x in coords[4]-16..coords[4]+16 {
        let at=(y as usize*240+x as usize)*4;
        assert_eq!(&actual.data[at..at+4],&expected_icon.data[at..at+4],"ailment ({x},{y})");
        differs+=usize::from(expected_icon.data[at..at+4]!=fainted_icon.data[at..at+4]);
    }}
    assert!(differs>20,"the control image must distinguish FNT from poison");
    for hp in 1..=40 {
        let mut input=InputState::new();
        if hp==2 {input.press(GbButton::B);input.press(GbButton::Down);input.press(GbButton::Start);}
        g.update(&input);
        assert_eq!(g.party[1].hp,hp);assert_eq!(medicine_state(&g)["display_hp"],hp);
        assert_eq!(g.bag.count("SACRED_ASH"),2);
    }
    medicine_result(&mut g);
    assert_eq!(medicine_state(&g)["message"],"RATTATA's HP was restored\nby 40 point(s).");
    assert!(field_bag_used_item_events(&g).is_empty());assert_eq!(g.party[3].hp,0);
    for _ in 0..40 {g.update(&InputState::new());}
    assert_eq!(g.party[3].hp,0,"each restored message waits for confirmation");
    press(&mut g,GbButton::B);
    tm_field_wait(&mut g,"second Sacred Ash message",|g|medicine_state(g)["message"]=="SHEDINJA's HP was restored\nby 1 point(s).");
    medicine_result(&mut g);assert_eq!(g.bag.count("SACRED_ASH"),2);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor,3,"healthy and egg slots do not steal the highlight");
    assert!(field_bag_used_item_events(&g).is_empty());
    press(&mut g,GbButton::A);field_bag_ready(&mut g);
    let mut expected=before;expected[1].hp=40;expected[3].hp=1;
    assert_eq!(g.party,expected);assert_eq!(g.bag.count("SACRED_ASH"),1);
    assert_eq!(field_bag_used_item_events(&g),vec![firered_data::quest_log::UsedItem {
        item:g.items.index_of("SACRED_ASH").unwrap() as u16,
        species:g.pokedex.native_species_id("RATTATA").unwrap(),param:0xffff}]);
    assert_eq!(field_bag_state(&g)["bag_pocket"],0);
}

#[test]
fn sacred_ash_no_fainted_members_refuses_without_target_input_or_consumption() {
    let mut g=field_bag_fixture();g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.party[0].hp=1;g.party[0].status=Some(firered_data::StatusCondition::Burn);
    assert!(g.bag.add("SACRED_ASH",1));let before=g.party.clone();
    sacred_ash_open(&mut g);medicine_result(&mut g);
    assert_eq!(sacred_ash_state(&g)["phase"],"Close");
    assert_eq!(medicine_state(&g)["message"],"It won't have any effect.");
    assert_eq!(g.party,before);assert_eq!(g.bag.count("SACRED_ASH"),1);
    assert!(field_bag_used_item_events(&g).is_empty());
    press(&mut g,GbButton::B);field_bag_ready(&mut g);
    assert_eq!(g.party,before);assert_eq!(g.bag.count("SACRED_ASH"),1);
}

#[test]
fn sacred_ash_all_six_slots_use_one_item_and_the_first_revived_species() {
    let mut g=field_bag_fixture();g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.party=(0..6).map(|i|{let mut m=Mon::new(&g.pokedex,if i==0{"SQUIRTLE"}else{"RATTATA"},10,&["TACKLE"]);m.hp=0;m.max_hp=i+1;m}).collect();
    assert!(g.bag.add("SACRED_ASH",1));let before=g.party.clone();
    sacred_ash_open(&mut g);
    for slot in 0..6 {
        tm_field_wait(&mut g,"next Sacred Ash receipt",|g|sacred_ash_state(g)["slot"]==slot&&medicine_state(g)["printer"]["state"]=="Wait");
        assert_eq!(g.bag.count("SACRED_ASH"),1);
        assert_eq!(g.party[slot].hp,g.party[slot].max_hp);
        for later in slot+1..6 {assert_eq!(g.party[later].hp,0);}
        press(&mut g,if slot%2==0 {GbButton::A}else{GbButton::B});
    }
    field_bag_ready(&mut g);assert_eq!(g.bag.count("SACRED_ASH"),0);
    for (actual,mut expected) in g.party.iter().zip(before) {expected.hp=expected.max_hp;assert_eq!(*actual,expected);}
    let events=field_bag_used_item_events(&g);assert_eq!(events.len(),1);
    assert_eq!(events[0].species,g.pokedex.native_species_id("SQUIRTLE").unwrap());
}

#[test]
fn sacred_ash_empty_party_stays_in_the_native_bag() {
    let mut g=field_bag_fixture();g.party.clear();assert!(g.bag.add("SACRED_ASH",1));
    sacred_ash_open(&mut g);
    tm_field_wait(&mut g,"empty Party rejection",|g|field_bag_state(g)["task"]=="BagWaitMessage");
    assert!(medicine_state(&g).is_null());assert!(g.party.is_empty());
    assert_eq!(g.bag.count("SACRED_ASH"),1);
}
