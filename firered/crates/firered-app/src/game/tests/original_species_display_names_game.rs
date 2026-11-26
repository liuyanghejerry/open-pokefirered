//! Only initial private fixture seeding. Every subsequent transition is a real
//! Game.update physical key; draw/getters only observe the actual owners.
use super::*;
use dotzuki_engine::render_config::RenderConfig;
#[derive(serde::Deserialize)]
struct OriginalCapture {species:String,display:String,expanded:std::collections::BTreeMap<String,Vec<u8>>}
fn rows()->Vec<OriginalCapture> {serde_json::from_str(include_str!("../../../../../../assets/recreation-navel-rock/drafts/species-display-names-game-next-002/original-capture-name-vectors.json")).unwrap()}
fn fixture(species:&str)->FireRedGame {
    let mut g=FireRedGame::new("Route1").unwrap();
    for flag in ["oak_intro_seen","pika_intro_seen","starter_chosen"] {g.story_flags.push(flag.into());}
    g.set_flag("FLAG_SYS_POKEMON_GET");g.set_flag("FLAG_SYS_POKEDEX_GET");
    g.player_name="RED".into();g.rival_name="BLUE".into();g.text_speed=2;
    g.party=vec![Mon::new(&g.pokedex,"BLASTOISE",70,&["TACKLE"])];
    g.party[0].status=Some(firered_data::StatusCondition::None);
    g.bag=firered_data::Bag::default();g.bag.add("MASTER_BALL",1);
    g.dex_seen.clear();g.dex_caught.clear();
    g.start_wild_battle(species,10);g
}
fn idle(g:&mut FireRedGame) {g.update(&InputState::new());}
fn tap(g:&mut FireRedGame,key:GbButton) {
    idle(g);let mut edge=InputState::new();edge.press(key);g.update(&edge);idle(g);
}
fn printer(g:&FireRedGame)->Option<serde_json::Value> {g.battle.as_ref().and_then(|b|b.native_text_debug())}
fn wait(g:&mut FireRedGame,label:&str,predicate:impl Fn(&FireRedGame)->bool) {
    for _ in 0..12000 {if predicate(g){return;}idle(g);}
    panic!("{label}: {:?}",g.debug_server_state());
}
fn raw(g:&FireRedGame)->Vec<u8> {g.battle.as_ref().unwrap().debug_native_message_raw_for_name_test().unwrap()}
fn glyphs_match_actual_game_enemy_hud(g:&mut FireRedGame,row:&OriginalCapture) {
    let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut actual);
    let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    let mut wrong=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    let rgb=firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
    let shadow=firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK_SHADOW);
    let ink=Rgba::rgb(rgb[0],rgb[1],rgb[2]);let shadow=Rgba::rgb(shadow[0],shadow[1],shadow[2]);
    // Original single-opponent healthbox nickname origin. Font assets are
    // shared; the independent original expected string selects the glyphs.
    crate::battle::draw_text_small(&mut expected,20,17,&row.display,ink,shadow);
    crate::battle::draw_text_small(&mut wrong,20,17,&row.species,ink,shadow);
    let mut checked=0;let mut differs_from_identifier=0;
    for y in 17..33 {for x in 20..76 {
        let at=(y*240+x)*4;let want=&expected.data[at..at+3];
        if want!=[0,0,0] {
            assert_eq!(&actual.data[at..at+3],want,"{} actual Game HUD glyph ({x},{y})",row.species);
            checked+=1;
            if want!=&wrong.data[at..at+3] {differs_from_identifier+=1;}
        }
    }}
    assert!(checked>20);assert!(differs_from_identifier>0,"HUD assertion must distinguish canonical key from original name");
}
fn course(row:OriginalCapture) {
    let mut g=fixture(&row.species);let sibling=serde_json::to_value(&g.party[0]).unwrap();
    // Existing legacy intro owns these explicit B keys; this is not an
    // automatic-opening or exact original intro-controller timing claim.
    for _ in 0..12000 {
        if g.battle.as_ref().is_some_and(|b|b.debug_phase()=="menu") {break;}
        tap(&mut g,GbButton::B);
    }
    wait(&mut g,"legacy action menu",|g|g.battle.as_ref().is_some_and(|b|b.debug_phase()=="menu"));
    let enemy=&g.battle.as_ref().unwrap().enemy;
    assert_eq!(enemy.species,row.species);assert!(enemy.nickname.is_empty());
    assert_eq!(enemy.display_name(),row.display);
    glyphs_match_actual_game_enemy_hud(&mut g,&row);
    tap(&mut g,GbButton::Right);tap(&mut g,GbButton::A);
    wait(&mut g,"real battle Bag",|g|g.battle.as_ref().is_some_and(|b|b.debug_phase()=="bag"));
    tap(&mut g,GbButton::Right);assert_eq!(g.battle.as_ref().unwrap().bag_state.pocket,1);
    tap(&mut g,GbButton::A);assert!(g.battle.as_ref().unwrap().bag_state.menu.is_some());
    tap(&mut g,GbButton::A);
    for id in [267u64,271] {
        wait(&mut g,"native capture paragraph",|g|printer(g).is_some_and(|p|p["string_id"]==id&&p["waiting_new_ab"]==true));
        assert_eq!(raw(&g),row.expanded[&id.to_string()],"{} exact original expanded raw{id}",row.species);
        assert_eq!(g.dex_caught.iter().any(|name|name==&row.species),id==271,
            "canonical Caught write is after Gotcha acknowledgement");
        let first=raw(&g);idle(&mut g);assert_eq!(raw(&g),first,"raw window owner remains the actual same prompt");
        tap(&mut g,GbButton::B);
    }
    let kanto=g.pokedex.national_no(&row.species).is_some_and(|national|national<=151);
    let mut registration_answered=false;
    for _ in 0..12000 {
        if printer(&g).is_some_and(|p|p["string_id"]==269&&p["input_ready"]==true) {break;}
        let page_ready=g.battle.as_ref().and_then(|b|b.dex_info.as_ref()).is_some_and(|info|
            !info.uses_registration_gate() && info.close.is_none()
                && info.screen.ready() && !info.fade.active());
        if page_ready {
            assert!(kanto,"only the actual visible Kanto registration page accepts this A");
            assert!(!registration_answered,"the existing page needs exactly one fresh acknowledgement");
            assert_eq!(g.battle.as_ref().unwrap().dex_info.as_ref().unwrap().screen.species,row.species);
            tap(&mut g,GbButton::A);
            registration_answered=true;
            assert!(g.battle.as_ref().unwrap().dex_info.as_ref().is_none_or(|info|info.close.is_some()),
                "real page A must enter its real close/rebuild owner");
        } else {idle(&mut g);}
    }
    wait(&mut g,"nickname original EOS/controller/input leaf after real registration return",|g|
        printer(g).is_some_and(|p|p["string_id"]==269&&p["input_ready"]==true));
    assert_eq!(registration_answered,kanto,"Kanto page needs A; non-Kanto dummy gate receives no page key");
    assert!(g.battle.as_ref().unwrap().dex_info.is_none(),"original registration owner really retired");
    assert_eq!(raw(&g),row.expanded["269"],"{} exact original expanded raw269",row.species);
    assert_eq!(g.party.len(),1);tap(&mut g,GbButton::B);
    wait(&mut g,"actual caught party delivery",|g|g.party.len()==2);
    assert_eq!(serde_json::to_value(&g.party[0]).unwrap(),sibling,"existing sibling identity unchanged");
    assert_eq!(g.party[1].species,row.species);assert!(g.party[1].nickname.is_empty());
    assert_eq!(g.party[1].display_name(),row.display);assert_eq!(g.party[1].pokeball,1);
    assert_eq!(g.bag.count("MASTER_BALL"),0);
    assert!(g.dex_seen.contains(&row.species)&&g.dex_caught.contains(&row.species));
    assert!(!g.dex_seen.contains(&row.display)&&!g.dex_caught.contains(&row.display),"display names cannot replace canonical dex keys");
    let saved=serde_json::to_value(&g.party[1]).unwrap();assert_eq!(saved["species"],row.species);
}
#[test] fn actual_game_farfetchd_hud_and_capture_raw_use_the_original_apostrophe() {course(rows().remove(0));}
#[test] fn actual_game_mr_mime_hud_and_capture_raw_use_the_original_period_and_space() {course(rows().remove(1));}
#[test] fn actual_game_ho_oh_hud_and_capture_raw_use_the_original_hyphen() {course(rows().remove(2));}
