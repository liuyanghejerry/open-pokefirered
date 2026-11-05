use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn fixture(full_party: bool, bill: bool, full_box: bool) -> FireRedGame {
    let mut g = FireRedGame::new("Route1").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.set_flag("FLAG_SYS_POKEDEX_GET");
    g.player_name = "RED".into();
    g.player_female = false;
    g.rival_name = "BLUE".into();
    g.text_speed = 2;
    g.party = vec![Mon::new(&g.pokedex, "BLASTOISE", 70, &["TACKLE"])];
    // Native Pokemon.status is a present u32 word, initialized STATUS1_NONE(0).
    g.party[0].status = Some(firered_data::StatusCondition::None);
    if full_party {
        while g.party.len() < 6 {
            g.party.push(g.party[0].clone());
        }
    }
    g.bag = firered_data::Bag::default();
    g.bag.add("MASTER_BALL", 1);
    g.dex_caught.push("RATTATA".into());
    g.dex_seen.push("RATTATA".into());
    if bill {
        g.set_flag("FLAG_SYS_NOT_SOMEONES_PC");
    }
    g.pc_boxes[0].name = "OLD".into();
    g.pc_boxes[1].name = "NEW".into();
    g.pc_box_cursor = 0;
    if full_box {
        for slot in 0..firered_data::save::PC_BOX_CAPACITY {
            g.pc_boxes[0].insert_slot(slot, g.party[0].clone()).unwrap();
        }
    }
    // Only initial fixture setup chooses a battle. Every subsequent action is
    // an actual Game.update input; no injected phase/HP/outcome/timer/printer.
    g.start_wild_battle("RATTATA", 7);
    g
}
fn frame(g: &mut FireRedGame, pad: &InputState) {
    g.update(pad);
}
fn idle(g: &mut FireRedGame) {
    frame(g, &InputState::new());
}
fn tap(g: &mut FireRedGame, key: GbButton) {
    idle(g);
    let mut edge = InputState::new();
    edge.press(key);
    frame(g, &edge);
    idle(g);
}
fn phase(g: &FireRedGame) -> Option<&str> {
    g.battle.as_ref().map(|b| b.debug_phase())
}
fn printer(g: &FireRedGame) -> Option<serde_json::Value> {
    g.battle.as_ref().and_then(|b| b.native_text_debug())
}
fn wait(g: &mut FireRedGame, label: &str, done: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..12000 {
        if done(g) {
            return;
        }
        idle(g);
    }
    panic!("{label}: phase={:?} printer={:?}", phase(g), printer(g));
}
fn window(g: &mut FireRedGame) -> Vec<u8> {
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    g.battle.as_mut().expect("live window owner").draw(&mut fb);
    (120..152)
        .flat_map(|y| fb.data[(y * 240 + 8) * 4..(y * 240 + 232) * 4].to_vec())
        .collect()
}
fn expected_captured_origin(g: &FireRedGame, mut mon: Mon) -> Mon {
    // Native GiveMonToPlayer host origin adapter; all other fields retain the
    // pre-delivery capture snapshot. No expected values come from the placed PC Mon.
    mon.ot_name = "RED".into();
    mon.ot_id = g.trainer_id;
    mon.ot_female = Some(false); // original GiveMonToPlayer also writes OT_GENDER
    mon.met_level = 7;
    mon.met_place = firered_data::region_map::native_section_name("Route1")
        .unwrap()
        .into();
    mon.met_game = firered_data::summary_egg::VERSION_FIRE_RED;
    mon.met_location =
        firered_data::quest_log::native_map_section("Route1").and_then(|id| u8::try_from(id).ok());
    mon
}
fn catch_to_nickname(g: &mut FireRedGame) {
    // Explicit legacy opening compatibility only, not native sendout proof.
    for _ in 0..12000 {
        if phase(g) == Some("menu") {
            break;
        }
        tap(g, GbButton::B);
    }
    assert_eq!(phase(g), Some("menu"));
    tap(g, GbButton::Right);
    tap(g, GbButton::A);
    wait(g, "battle Bag", |g| phase(g) == Some("bag"));
    tap(g, GbButton::Right);
    assert_eq!(g.battle.as_ref().unwrap().bag_state.pocket, 1);
    tap(g, GbButton::A);
    assert!(g.battle.as_ref().unwrap().bag_state.menu.is_some());
    tap(g, GbButton::A);
    wait(g, "Gotcha paragraph", |g| {
        printer(g).is_some_and(|p| p["string_id"] == 267 && p["waiting_new_ab"] == true)
    });
    tap(g, GbButton::B);
    wait(g, "native nickname ready", |g| {
        printer(g).is_some_and(|p| p["string_id"] == 269 && p["input_ready"] == true)
    });
    assert!(
        g.battle.as_ref().unwrap().dex_info.is_none(),
        "already-caught skips registration"
    );
}
#[test]
fn real_game_no_nickname_keeps_published269_through_delivery_and_actual_field_exit() {
    let mut g = fixture(false, false, false);
    let siblings = g.party.clone();
    catch_to_nickname(&mut g);
    let captured = expected_captured_origin(&g, g.battle.as_ref().unwrap().caught.clone().unwrap());
    let published = window(&mut g);
    tap(&mut g, GbButton::B);
    assert_eq!(g.party, siblings); // NO's following case4 only branches.
    idle(&mut g); // givecaughtmon.
    assert_eq!(g.party.len(), 2);
    assert_eq!(g.party[0], siblings[0]);
    assert_eq!(g.party[1], captured, "same captured Mon delivered once");
    assert_eq!(
        window(&mut g),
        published,
        "NO/Give/End must preserve actual full224x32 pixels"
    );
    let mut saw_exit = false;
    for _ in 0..600 {
        if g.battle.is_none() {
            break;
        }
        assert_eq!(
            window(&mut g),
            published,
            "window survives until actual cleanup"
        );
        saw_exit |= g.battle_exit_fade.is_some();
        idle(&mut g);
    }
    assert!(saw_exit && g.battle.is_none());
    assert_eq!(g.party.len(), 2);
    assert_eq!(g.bag.count("MASTER_BALL"), 0);
    assert!(g.script_overlay.is_none());
}
#[test]
fn real_game_full_party_delivers_to_original_pc_slot_and_pages_all_four_native_templates() {
    for bill in [false, true] {
        for full in [false, true] {
            let mut g = fixture(true, bill, full);
            let siblings = g.party.clone();
            let mut boxes = g.pc_boxes.clone();
            let captures = g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
            catch_to_nickname(&mut g);
            let captured =
                expected_captured_origin(&g, g.battle.as_ref().unwrap().caught.clone().unwrap());
            let prior = window(&mut g);
            let id = 367 + u16::from(bill) + 2 * u16::from(full);
            idle(&mut g);
            let mut no = InputState::new();
            no.press(GbButton::B);
            frame(&mut g, &no);
            assert_eq!(g.pc_boxes, boxes);
            assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
            idle(&mut g); // trygivecaughtmonnick case4.
            assert_eq!(g.pc_boxes, boxes);
            assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
            idle(&mut g); // givecaughtmon.
            assert_eq!(
                window(&mut g),
                prior,
                "current givecaughtmon callback retains269"
            );
            assert_eq!(g.party, siblings);
            let destination = usize::from(full);
            boxes[destination].insert_slot(0, captured.clone()).unwrap();
            assert_eq!(
                g.pc_boxes, boxes,
                "actual PC result preserves all metadata and other physical cells"
            );
            assert!(g.battle.as_ref().unwrap().caught_was_delivered());
            idle(&mut g); // original next-CB printfromtable
            assert_eq!(
                window(&mut g),
                prior,
                "new CPU printer must not publish before actual Game VBlank"
            );
            assert_eq!(printer(&g).unwrap()["string_id"], id);
            idle(&mut g);
            assert_ne!(window(&mut g), prior);
            wait(&mut g, "native PC paragraph", |g| {
                printer(g).is_some_and(|p| p["string_id"] == id && p["waiting_new_ab"] == true)
            });
            for _ in 0..4 {
                idle(&mut g);
                assert_eq!(printer(&g).unwrap()["waiting_new_ab"], true);
            }
            tap(&mut g, GbButton::B);
            wait(&mut g, "real PC text EOS/controller", |g| {
                printer(g).is_some_and(|p| p["string_id"] == id && p["controller_pending"] == false)
            });
            let final_pixels = window(&mut g);
            for _ in 0..600 {
                if g.battle.is_none() {
                    break;
                }
                assert_eq!(
                    window(&mut g),
                    final_pixels,
                    "PC window persists through waitmessage/exit"
                );
                idle(&mut g);
            }
            assert!(g.battle.is_none());
            assert_eq!(g.party, siblings);
            assert_eq!(g.pc_boxes, boxes);
            assert_eq!(g.bag.count("MASTER_BALL"), 0);
            assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures + 1);
            assert_eq!(g.vars.get("VAR_PC_BOX_TO_SEND_MON"), destination as u16);
            assert_eq!(g.flags.get("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE"), Some(full));
        }
    }
}
