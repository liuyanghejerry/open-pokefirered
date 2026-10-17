//! JSON can represent original marker combinations 0/3/4/7. The other
//! header/substruct combinations in the C oracle are intentionally excluded.
use super::*;
use crate::summary::Page;
use crate::sfx::SfxBus;
use firered_data::summary_egg::EggOrigin;

fn make_mon(bits: u8) -> Mon {
    let mut mon = Mon::new(Pokedex::shared(), "CHARMANDER", 5, &["TACKLE"]);
    mon.is_egg = bits & 2 != 0;
    mon.is_bad_egg = bits & 4 != 0;
    mon.nickname = "タマゴ".into();
    mon.language = 1;
    mon.met_game = 4;
    mon.met_location = Some(253);
    mon.ot_id = 0x12345678;
    mon.ot_name = "RED".into();
    mon
}

// Independent original charmap subset used by the oracle's English resources.
// B4 prints the English apostrophe; FE is the original newline.
fn english(hex: &str) -> String {
    let mut out = String::new();
    for n in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[n..n+2], 16).unwrap();
        out.push(match byte {
            0 => ' ', 0x1b => 'é', 0xab => '!', 0xac => '?', 0xad => '.',
            0xae => '-', 0xb4 => '\'', 0xbb..=0xd4 => (b'A' + (byte - 0xbb)) as char,
            0xd5..=0xee => (b'a' + (byte - 0xd5)) as char, 0xfe => '\n',
            0xff => break, _ => panic!("unexpected original glyph {byte:x}"),
        });
    }
    out
}

fn step(menu: &mut StartMenu, party: &[Mon], bus: &mut SfxBus, keys: &[GbButton]) {
    let mut input = InputState::new();
    for &key in keys { input.press(key); }
    let refs: Vec<_> = party.iter().collect();
    bus.begin_frame();
    assert!(menu.update(&input, &firered_data::Bag::starter(), &firered_data::ItemDb::load(),
        &[], &[], false, party.len(), &vec![false; party.len()], &refs, None, false, bus));
    bus.finish_frame();
}

fn frame(menu: &StartMenu, party: &[Mon]) -> FrameBuffer {
    let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
    menu.draw_summary(&mut fb, party, "RED", 0x12345678);
    fb
}

#[test]
fn egg_summary_binding_matches_original_name_hint_origin_and_generic_portrait_requests() {
    let mut count = 0;
    for line in include_str!("../tests/fixtures/egg_view_original.csv").lines().skip(1) {
        let c: Vec<_> = line.split(',').collect();
        let bits: u8 = c[1].parse().unwrap();
        if ![3,4,7].contains(&bits) { continue; }
        let mut mon = make_mon(bits);
        mon.language = c[6].parse().unwrap();
        mon.nickname = ["タマゴ", "CUSTOM", "EGG"][c[7].parse::<usize>().unwrap()].into();
        mon.egg_steps = c[8].parse().unwrap();
        let before = serde_json::to_value(&mon).unwrap();
        let menu = StartMenu::new(1, true);
        let text = menu.summary_text(Some(&mon), "RED", 0x12345678);
        let name = english(c[10]);
        assert_eq!(text.name, name, "{line}");
        assert_eq!(text.is_egg, c[9] == "1", "{line}");
        let hint = match text.egg_cycles_left { 0..=5=>3, 6..=10=>2, 11..=40=>1, _=>0 };
        assert_eq!(hint, c[13].parse::<u8>().unwrap(), "{line}");
        assert_eq!(text.egg_origin.text(), english(c[16]), "{line}");
        assert_eq!((c[11],c[12],c[17],c[18],c[19]), ("412","412","1","0","1"));
        assert_eq!(&c[20..28], &["47","19","7","45","0","3","60","65"]);
        // This checks the production binding against original C resource
        // requests, using the shared renderer; it is not an ARM pixel oracle.
        let actual = frame(&menu, &[mon.clone()]);
        let mut expected = actual.clone();
        let mut reference = menu.summary_text(Some(&mon), "RED", 0x12345678);
        reference.name = &name;
        reference.is_egg = true;
        reference.egg_cycles_left = [255,40,10,5][hint as usize];
        reference.egg_origin = if c[15] == "0" { EggOrigin::DayCare } else { EggOrigin::TravelingMan };
        crate::summary::draw(&mut expected, "EGG", mon.personality, &reference, Page::Info);
        assert_eq!(actual.data, expected.data, "portrait/map/text binding: {line}");
        assert_eq!(serde_json::to_value(&mon).unwrap(), before, "getters keep the raw save: {line}");
        count += 1;
    }
    assert_eq!(count, 144);
}

#[test]
fn field_action_rows_match_original_raw_egg_branch_singleton_mail_and_all_move_slots() {
    const MOVES: [&str; 12] = ["FLASH","CUT","FLY","STRENGTH","SURF","ROCK_SMASH",
        "WATERFALL","TELEPORT","DIG","MILK_DRINK","SOFT_BOILED","SWEET_SCENT"];
    let mut count = 0;
    for line in include_str!("../tests/fixtures/egg_actions_original.csv").lines().skip(1) {
        let c: Vec<_> = line.split(',').collect();
        let bits: u8 = c[1].parse().unwrap();
        if ![0,3,4,7].contains(&bits) { continue; }
        let mut mon = make_mon(bits);
        let mv = c[8].parse::<usize>().unwrap();
        mon.moves = if mv == 13 { ["CUT","FLY","CUT","MILK_DRINK"].into_iter()
            .map(|name|(name.into(),10)).collect() }
            else { vec![(if mv==0 { "TACKLE" } else { MOVES[mv-1] }.into(),10)] };
        if c[7] == "1" { mon.held_item = Some("ORANGE_MAIL".into()); }
        let mut party = vec![mon];
        if c[6] == "2" { party.push(make_mon(0)); }
        let refs: Vec<_> = party.iter().collect();
        let rows = StartMenu::new(1,true).field_party_actions(&refs);
        assert_eq!(rows.len(), c[10].parse::<usize>().unwrap(), "{line}");
        assert_eq!(rows.iter().map(|(label,_)|label.as_str()).collect::<Vec<_>>().join("|"), c[11], "{line}");
        count += 1;
    }
    assert_eq!(count, 224);
}

#[test]
fn summary_member_seek_uses_raw_egg_while_screen_forces_bad_egg_like_original() {
    let mut count = 0;
    for line in include_str!("../tests/fixtures/egg_seek_original.csv").lines().skip(1) {
        let c: Vec<_> = line.split(',').collect();
        let bits: u8 = c[1].parse().unwrap();
        if ![0,3,4,7].contains(&bits) { continue; }
        let party = vec![make_mon(0),make_mon(bits),make_mon(0)];
        let refs: Vec<_> = party.iter().collect();
        let mut menu = StartMenu::new(1,true);
        menu.state = MenuState::Summary;
        menu.party_cursor = c[4].parse().unwrap();
        menu.summary_page = [Page::Info,Page::Skills,Page::Moves][c[3].parse::<usize>().unwrap()];
        let mut input = InputState::new();
        input.press(if c[5]=="1" {GbButton::Down} else {GbButton::Up});
        let mut bus = SfxBus::default();
        menu.update_normal_summary(&input, &refs, &mut bus);
        let target = c[6].parse::<i32>().unwrap();
        if target < 0 { assert!(menu.field_summary_flow.is_none(), "{line}"); }
        else {
            let Some(FieldSummaryFlow::Member{target:actual,..}) = menu.field_summary_flow else {panic!("{line}")};
            assert_eq!(actual,target as usize,"{line}");
            assert_eq!(menu.summary_text(Some(&party[actual]),"RED",0x12345678).is_egg,c[9]=="1","{line}");
        }
        assert_eq!(menu.summary_page,[Page::Info,Page::Skills,Page::Moves][c[10].parse::<usize>().unwrap()]);
        count+=1;
    }
    assert_eq!(count,48);
}

#[test]
fn singleton_egg_switch_grabs_and_cancel_returns_without_a_reorder() {
    let party = vec![make_mon(3)];
    let mut menu = StartMenu::new(1,true);
    menu.state = MenuState::MonMenu;
    menu.sub_cursor = 1;
    let mut bus = SfxBus::default();
    step(&mut menu,&party,&mut bus,&[GbButton::A]);
    assert_eq!(menu.state,MenuState::Party);
    assert_eq!(menu.party_grab,Some(0));
    assert!(menu.request.is_none());
    step(&mut menu,&party,&mut bus,&[GbButton::B]);
    assert_eq!(menu.state,MenuState::Party);
    assert_eq!(menu.party_grab,None);
    assert!(menu.request.is_none());
    // Both raw-egg and bad-only force the INFO screen to a single page.
    for bits in [3,4,7] {
        menu.state=MenuState::Summary;
        menu.summary_page=Page::Info;
        step(&mut menu,&[make_mon(bits)],&mut bus,&[GbButton::Right]);
        assert_eq!(menu.summary_page,Page::Info);
        assert!(menu.summary_flip.is_none());
    }
}

#[test]
fn field_action_menu_edge_inputs_match_original_priority_direction_mask_and_wrap_policy() {
    let mut count = 0;
    for line in include_str!("../tests/fixtures/egg_menu_input_original.csv").lines().skip(1) {
        let c: Vec<_> = line.split(',').collect();
        let keys: u8 = c[5].parse().unwrap();
        // Compare the sampled press edges. Held-key repeat timing is outside
        // this oracle, which supplies new/repeated d-pad masks together.
        if c[3] != "1" || keys & 0xf0 != c[6].parse::<u8>().unwrap() { continue; }
        let egg = c[1] == "3";
        let mut chosen = make_mon(if egg {3} else {0});
        chosen.moves = vec![("SURF".into(),15)];
        let party = vec![chosen,make_mon(0)];
        let mut menu = StartMenu::new(1,true);
        menu.state = MenuState::MonMenu;
        menu.sub_cursor = c[4].parse().unwrap();
        let selected = menu.sub_cursor;
        let buttons: Vec<_> = GbButton::ALL.into_iter().filter(|b| u16::from(keys) & b.bit_mask() != 0).collect();
        let mut bus = SfxBus::default();
        step(&mut menu,&party,&mut bus,&buttons);
        if keys & 1 != 0 {
            assert_eq!(c[13].parse::<usize>().unwrap(),selected,"original A precedes all other input: {line}");
            match (egg,selected) {
                (_,0) => assert!(matches!(menu.field_summary_flow,Some(FieldSummaryFlow::PartyOut))),
                (false,1) => assert!(matches!(menu.request,Some(MenuAction::FieldMove(_,0)))),
                (true,1) | (false,2) => assert_eq!(menu.party_grab,Some(0)),
                (true,2) | (false,4) => assert_eq!(menu.state,MenuState::Party),
                // CursorCB_Item opens the original GIVE / TAKE / CANCEL
                // selection window before GIVE closes Party for the Bag.
                (false,3) => assert_eq!(menu.state,MenuState::ItemMenu { row: 0 }),
                _ => panic!("{line}"),
            }
            // CANCEL executes the complete original callback; the other A
            // callbacks are spies, with their own PlaySE checked in source.
            assert_eq!(bus.recent().iter().filter(|e|e.name=="SE_SELECT").count(),1);
        } else {
            assert_eq!(menu.sub_cursor,c[8].parse::<usize>().unwrap(),"{line}");
            assert_eq!(bus.recent().iter().filter(|e|e.name=="SE_SELECT").count(),c[9].parse::<usize>().unwrap(),"{line}");
            assert_eq!(menu.state,if keys&2!=0 {MenuState::Party} else {MenuState::MonMenu},"{line}");
        }
        count+=1;
    }
    assert_eq!(count,512,"all edge masks at first/middle/last cursors");
}
