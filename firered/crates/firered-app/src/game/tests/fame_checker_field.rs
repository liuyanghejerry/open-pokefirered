// Controlled callback fixtures, distinct from genuine-save progression probes.
fn fame_field_task(g: &FireRedGame) -> String {
    g.native_fame_checker
        .as_ref()
        .map(|owner| owner.debug()["task"].as_str().unwrap().to_owned())
        .unwrap_or_default()
}
fn fame_field_key(g: &mut FireRedGame, keys: &[GbButton]) {
    init_keys();
    let mut input = InputState::new();
    for key in keys {
        input.press(*key);
    }
    g.update(&input);
}
fn fame_wait(g: &mut FireRedGame, task: &str) {
    for _ in 0..400 {
        if fame_field_task(g) == task {
            return;
        }
        g.update(&InputState::new());
    }
    panic!(
        "Fame expected {task}, got {}",
        g.debug_server_state()["fame_checker_native"]
    );
}
fn fame_field_fixture() -> FireRedGame {
    let mut g = game_on("CeruleanCity_Mart", 2, 5);
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.bag.add("FAME_CHECKER", 1);
    g.registered_item = Some("FAME_CHECKER".into());
    g
}
#[test]
fn fame_registered_use_records_once_and_keeps_field_owned_through_both_fades() {
    let mut g = fame_field_fixture();
    let bag = g.bag.slots.clone();
    let tile = g.actor.tile();
    let item = g.items.index_of("FAME_CHECKER").unwrap() as u16;
    let event = firered_data::quest_log::UsedItem {
        item,
        species: 0xffff,
        param: 0xffff,
    };
    assert!(field_bag_used_item_events(&g).is_empty());
    fame_field_key(&mut g, &[GbButton::Select, GbButton::Right]);
    assert_eq!(fame_field_task(&g), "FieldEntry");
    assert_eq!(field_bag_used_item_events(&g), vec![event]);
    assert!(g.script_lock);
    assert!(g.menu.is_none());
    assert_eq!(g.actor.tile(), tile);
    let mut coefficients = Vec::new();
    for _ in 0..100 {
        if fame_field_task(&g) != "FieldEntry" {
            break;
        }
        coefficients.push(g.fame_checker_field_coeffs().unwrap());
        fame_field_key(
            &mut g,
            &[
                GbButton::A,
                GbButton::Select,
                GbButton::Start,
                GbButton::Right,
            ],
        );
        assert!(g.script_lock);
        assert!(g.menu.is_none());
        assert_eq!(g.actor.tile(), tile);
    }
    assert!(
        coefficients.iter().any(|(bg, obj)| bg != obj),
        "field fade retains separate hardware banks"
    );
    assert!(
        coefficients.contains(&(16, 16)),
        "entry reaches black before loading scene assets"
    );
    fame_wait(&mut g, "Top");
    assert!(g.script_lock);
    // The item return must keep the current music instead of ContinueScript's
    // PlaySpecialMapMusic. A deliberate different BGM makes that observable.
    g.sfx.bgm(321);
    let music = g.sfx.current_bgm();
    fame_field_key(&mut g, &[GbButton::Select]);
    fame_wait(&mut g, "ReturnCallback");
    assert!(g.script_lock);
    assert_eq!(g.fame_checker_field_coeffs(), Some((16, 16)));
    g.update(&InputState::new());
    assert_eq!(g.native_fame_checker.as_ref().unwrap().debug()["state"], 0);
    for state in 1..=5 {
        fame_field_key(&mut g, &[GbButton::Start, GbButton::Right]);
        assert_eq!(
            g.native_fame_checker.as_ref().unwrap().debug()["state"],
            state
        );
        assert!(g.script_lock);
        assert!(g.menu.is_none());
        assert_eq!(g.actor.tile(), tile);
    }
    let mut frames = 0;
    while g.native_fame_checker.is_some() && frames < 100 {
        fame_field_key(&mut g, &[GbButton::Start, GbButton::Right]);
        assert!(g.menu.is_none());
        assert_eq!(g.actor.tile(), tile, "unlock frame cannot replay CB1 input");
        frames += 1;
    }
    assert!(frames > 16 && frames < 100);
    assert!(g.native_fame_checker.is_none());
    assert!(!g.script_lock);
    assert_eq!(g.sfx.current_bgm(), music);
    assert!(g
        .npcs
        .iter()
        .filter(|n| n.active)
        .all(|n| n.frozen_frame.is_none()));
    assert_eq!(g.bag.slots, bag);
    assert_eq!(field_bag_used_item_events(&g), vec![event]);
    fame_field_key(&mut g, &[GbButton::Start]);
    assert!(g.menu.is_some(), "next CB1 accepts field input");
}
#[test]
fn fame_bag_use_records_before_fade_without_duplicate_after_loading_or_return() {
    let mut g = field_bag_fixture();
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.bag.add("FAME_CHECKER", 1);
    field_bag_root(&mut g);
    field_bag_select(&mut g, "FAME_CHECKER");
    field_bag_choice(&mut g, "USE");
    let expected = firered_data::quest_log::UsedItem {
        item: g.items.index_of("FAME_CHECKER").unwrap() as u16,
        species: 0xffff,
        param: 0xffff,
    };
    assert_eq!(field_bag_used_item_events(&g), vec![expected]);
    fame_wait(&mut g, "Top");
    assert_eq!(field_bag_used_item_events(&g), vec![expected]);
    fame_field_key(&mut g, &[GbButton::B]);
    field_bag_ready(&mut g);
    assert_eq!(field_bag_used_item_events(&g), vec![expected]);
    assert_eq!(field_bag_state(&g)["bag_pocket"], 1);
}
#[test]
fn fame_item_return_waits_for_weather_without_running_continue_script() {
    for weather in [0, 3, 6, 11] {
        let mut g = fame_field_fixture();
        let mut returning = super::field_party_return::FieldReturn::new();
        for _ in 0..3 {
            assert!(!returning.step_item(&mut g));
        }
        g.field_weather = weather;
        g.quest_log_field.disable_stairs = true;
        let overlay = ScriptOverlay::PartyPick;
        g.script_overlay = Some(overlay);
        assert!(!returning.step_item(&mut g));
        assert!(!g.quest_log_field.disable_stairs);
        assert!(g.script_lock);
        assert!(g
            .npcs
            .iter()
            .filter(|n| n.active)
            .any(|n| n.frozen_frame.is_some()));
        assert!(!returning.step_item(&mut g));
        let mut callbacks = 0;
        loop {
            returning.vblank(&mut g);
            let weather_was_ready = !returning.weather_fading_in;
            let done = returning.step_item(&mut g);
            assert_eq!(
                done, weather_was_ready,
                "Task_ItemUseWaitForFade reads the previous weather flag"
            );
            callbacks += 1;
            if done {
                break;
            }
            assert!(g.script_lock);
            assert!(callbacks < 100);
        }
        assert!(!g.script_lock);
        assert!(
            g.script_overlay.is_some(),
            "item callback must not run ContinueScript cleanup"
        );
        assert!(callbacks > 16);
    }
}

#[test]
fn fame_field_callbacks_match_original_c_normal_palette_publication_and_unlock() {
    let rows=include_str!("../../../../../assets/fame_checker_native/original/field-cases.csv");
    let mut g=fame_field_fixture();
    let color=|coefficient|u32::from(crate::fade::blend5(255,0,coefficient)>>3);
    for line in rows.lines().skip(1).filter(|line|line.starts_with("entry,")) {
        let row:Vec<u32>=line.split(',').skip(1).map(|v|v.parse().unwrap()).collect();
        if row[0]==0 {fame_field_key(&mut g,&[GbButton::Select]);}
        else {g.update(&InputState::new());}
        let debug=g.native_fame_checker.as_ref().unwrap().debug();
        assert_eq!(u32::from(debug["task"]!="FieldEntry"),row[1],"{line}");
        assert_eq!(u32::from(g.script_lock),row[5],"{line}");
        if row[1]==0 {
            assert_eq!(debug["fade_active"],row[2]!=0,"{line}");
            let (bg,obj)=g.fame_checker_field_coeffs().unwrap();
            assert_eq!((color(bg),color(obj)),(row[3],row[4]),"{line}");
        }
        let events=field_bag_used_item_events(&g);assert_eq!(events.len(),row[7] as usize,"{line}");
        assert_eq!(events[0],firered_data::quest_log::UsedItem{item:row[8] as u16,species:row[9] as u16,param:row[10] as u16});
    }
    fame_wait(&mut g,"Top");fame_field_key(&mut g,&[GbButton::B]);fame_wait(&mut g,"ReturnCallback");
    for line in rows.lines().skip(1).filter(|line|line.starts_with("return,")) {
        let row:Vec<u32>=line.split(',').skip(1).map(|v|v.parse().unwrap()).collect();
        g.update(&InputState::new());
        if row[5]!=0 {assert_eq!(g.native_fame_checker.as_ref().unwrap().debug()["state"],row[1],"{line}");}
        else {assert!(g.native_fame_checker.is_none(),"{line}");}
        assert_eq!(u32::from(g.script_lock),row[5],"{line}");
        let (bg,obj)=g.fame_checker_field_coeffs().unwrap_or((0,0));
        assert_eq!((color(bg),color(obj)),(row[3],row[4]),"{line}");
        if row[1]>=4 {assert_eq!(g.npcs.iter().filter(|n|n.active).any(|n|n.frozen_frame.is_some()),row[6]!=0,"{line}");}
    }
    assert!(!g.script_lock);
}
