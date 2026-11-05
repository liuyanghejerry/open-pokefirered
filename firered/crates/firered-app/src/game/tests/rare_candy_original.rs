// Controlled fixtures use the same native field Bag/Party callbacks as play.
fn candy_fixture(species: &str, level: u8, moves: &[&str]) -> FireRedGame {
    let mut g = field_bag_fixture(); g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.party[0] = Mon::new(&g.pokedex, species, level, moves);
    assert!(g.bag.add("RARE_CANDY", 2)); g
}
fn candy_state(g: &FireRedGame) -> serde_json::Value { medicine_state(g)["candy"].clone() }
fn candy_drive(g: &mut FireRedGame, label: &str, done: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..2500 {
        if done(g) { return; }
        let m = medicine_state(g);
        assert!(m["error"].is_null(), "{label}: {m}");
        if matches!(m["printer"]["state"].as_str(), Some("Wait" | "Clear" | "ScrollStart")) {
            press(g, GbButton::A);
        } else { g.update(&InputState::new()); }
    }
    panic!("{label}: {}", medicine_state(g));
}
fn candy_apply(g: &mut FireRedGame) {
    medicine_open(g, "RARE_CANDY"); press(g, GbButton::A);
    tm_field_wait(g, "Candy PSA", |g| medicine_state(g)["stage"] == "Movie");
    press(g, GbButton::B);
    tm_field_wait(g, "Candy effect", |g| candy_state(g)["task"] == "Stats1");
    // Candy exists while choosing too; the effect is complete only at Candy.
    tm_field_wait(g, "Candy returned to Party", |g| medicine_state(g)["task"] == "Candy");
}
fn candy_pages(g: &mut FireRedGame) {
    candy_drive(g, "level printer", |g| medicine_state(g)["printer_task"] == false);
    for _ in 0..200 { g.update(&InputState::new()); }
    press(g, GbButton::A); assert_eq!(candy_state(g)["page"], 1);
    press(g, GbButton::B); assert_eq!(candy_state(g)["page"], 2);
    press(g, GbButton::A);
}
fn candy_question(g: &mut FireRedGame, task: &str) {
    candy_drive(g, task, |g| candy_state(g)["task"] == task && candy_state(g)["yes_no"]["visible"] == true);
}
fn candy_summary_ready(g: &FireRedGame) -> bool {
    medicine_state(g)["stage"] == "Summary" && g.menu.as_ref().is_some_and(|m|
        m.summary_selection_setup.is_none() && m.summary_selection_return.is_none()
        && m.summary_selection_task.as_ref().is_some_and(|task| task.input_ready())
        && !m.summary_palette_fade.as_ref().is_some_and(|fade| fade.active()))
}
fn candy_learned(g: &mut FireRedGame) {
    candy_drive(g, "learned fanfare", |g| candy_state(g)["task"] == "LearnedKey" && !g.sfx.fanfare_task_active());
    press(g, GbButton::A);
}

#[test]
fn rare_candy_defers_effect_then_revives_and_waits_for_both_stat_pages() {
    let mut g = candy_fixture("BLASTOISE", 20, &["TACKLE", "TAIL_WHIP"]);
    g.party[0].hp = 0; g.party[0].friendship = 99;
    g.party[0].held_item = Some("SOOTHE_BELL".into());
    g.party[0].pokeball = 11;
    g.party[0].met_location = Some(firered_data::quest_log::native_map_section(g.map.name()).unwrap() as u8);
    let before = g.party.clone();
    medicine_open(&mut g, "RARE_CANDY"); press(&mut g, GbButton::A);
    tm_field_wait(&mut g, "Candy PSA before effect", |g| medicine_state(g)["stage"] == "Movie");
    assert_eq!(g.party, before); assert_eq!(g.bag.count("RARE_CANDY"), 2);
    assert!(field_bag_used_item_events(&g).is_empty());
    press(&mut g, GbButton::B);
    tm_field_wait(&mut g, "Candy applied", |g| medicine_state(g)["task"] == "Candy");
    assert_eq!(g.party[0].level, 21);
    assert_eq!(g.party[0].hp, g.party[0].max_hp - before[0].max_hp);
    assert_eq!(g.party[0].exp, g.pokedex.growth().exp_for_level("BLASTOISE", 21));
    assert_eq!(g.party[0].moves, before[0].moves);
    assert_eq!(g.party[0].friendship, 108);
    assert_eq!(g.bag.count("RARE_CANDY"), 1); assert_eq!(field_bag_used_item_events(&g).len(), 1);
    assert!(!g.sfx.fanfare_task_active());
    press(&mut g, GbButton::A); assert_eq!(candy_state(&g)["page"], 0, "early key must not open stats");
    candy_pages(&mut g);
    field_bag_ready(&mut g);
    assert_eq!(g.bag.count("RARE_CANDY"), 1);
}

#[test]
fn rare_candy_level_cap_egg_and_cancel_leave_party_bag_and_history_unchanged() {
    for (level, egg) in [(100, false), (99, true), (50, false)] {
        let mut g = candy_fixture("SQUIRTLE", level, &["TACKLE"]); g.party[0].is_egg = egg;
        let before = g.party.clone(); medicine_open(&mut g, "RARE_CANDY");
        if level == 100 { press(&mut g, GbButton::A); medicine_ack(&mut g); }
        else { if egg { press(&mut g, GbButton::A); assert_eq!(medicine_state(&g)["task"], "Choose"); }
            press(&mut g, GbButton::B); field_bag_ready(&mut g); }
        assert_eq!(g.party, before); assert_eq!(g.bag.count("RARE_CANDY"), 2);
        assert!(field_bag_used_item_events(&g).is_empty());
    }
}

#[test]
fn rare_candy_two_moves_at_same_level_wait_for_pages_and_each_fanfare() {
    let mut g = candy_fixture("BULBASAUR", 14, &["TACKLE", "GROWL"]);
    g.party[0].pp_ups = [0, 0, 2, 1];
    candy_apply(&mut g); assert_eq!(g.party[0].moves.len(), 2);
    candy_pages(&mut g);
    assert_eq!(g.party[0].moves[2], ("POISON_POWDER".into(), 35));
    assert_eq!(g.party[0].moves.len(), 3);
    candy_learned(&mut g);
    assert_eq!(g.party[0].moves[3], ("SLEEP_POWDER".into(), 15));
    candy_learned(&mut g); field_bag_ready(&mut g);
    assert_eq!(g.party[0].pp_ups, [0, 0, 2, 1]);
    assert_eq!(g.bag.count("RARE_CANDY"), 1); assert_eq!(field_bag_used_item_events(&g).len(), 1);
}

#[test]
fn rare_candy_summary_cancel_retry_replace_and_decline_do_not_reconsume() {
    let mut g = candy_fixture("BULBASAUR", 14, &["CUT", "TACKLE", "GROWL", "LEECH_SEED"]);
    g.party[0].pp_ups = [1, 3, 2, 1]; let before = g.party[0].moves.clone();
    candy_apply(&mut g); candy_pages(&mut g); candy_question(&mut g, "ReplaceInput");
    press(&mut g, GbButton::A); candy_drive(&mut g, "Candy Summary", candy_summary_ready);
    press(&mut g, GbButton::B); candy_question(&mut g, "StopInput");
    press(&mut g, GbButton::B); candy_question(&mut g, "ReplaceInput");
    press(&mut g, GbButton::A); candy_drive(&mut g, "Candy retry Summary", candy_summary_ready);
    press(&mut g, GbButton::A); // CUT cannot be forgotten here.
    assert_eq!(g.party[0].moves, before);
    tm_field_wait(&mut g, "HM warning input", |g| g.menu.as_ref().is_some_and(|m| m.summary_hm_warning != 0));
    press(&mut g, GbButton::A); tm_field_wait(&mut g, "Summary after HM", candy_summary_ready);
    press(&mut g, GbButton::Down); tm_field_wait(&mut g, "Candy replacement slot", candy_summary_ready);
    press(&mut g, GbButton::A);
    candy_drive(&mut g, "forgot printer begins", |g| candy_state(g)["task"] == "ReplaceAfterText");
    assert_eq!(g.party[0].moves, before, "selection alone cannot replace before Poof");
    candy_learned(&mut g); candy_question(&mut g, "ReplaceInput");
    assert_eq!(g.party[0].moves[1], ("POISON_POWDER".into(), 35));
    assert_eq!(g.party[0].pp_ups, [1, 0, 2, 1]);
    press(&mut g, GbButton::B); candy_question(&mut g, "StopInput");
    press(&mut g, GbButton::A); candy_drive(&mut g, "Candy declined second move", |g| medicine_state(g).is_null());
    field_bag_ready(&mut g);
    assert!(!g.party[0].moves.iter().any(|mv| mv.0 == "SLEEP_POWDER"));
    assert_eq!(g.bag.count("RARE_CANDY"), 1); assert_eq!(field_bag_used_item_events(&g).len(), 1);
}

#[test]
fn rare_candy_everstone_and_fainted_shedinja_keep_native_level_and_hp_rules() {
    for (species, level) in [("SQUIRTLE", 20), ("SHEDINJA", 99)] {
        let mut g = candy_fixture(species, level, &["TACKLE"]);
        g.party[0].hp = 0; g.party[0].held_item = Some("EVERSTONE".into());
        g.party[0].status = Some(firered_data::battle::StatusCondition::Poison);
        let status = g.party[0].status;
        candy_apply(&mut g); candy_pages(&mut g); field_bag_ready(&mut g);
        assert_eq!(g.party[0].species, species); assert_eq!(g.party[0].level, level + 1);
        assert_eq!(g.party[0].status, status);
        assert!(g.party[0].hp > 0);
        if species == "SHEDINJA" { assert_eq!(g.party[0].hp, 1); assert_eq!(g.party[0].max_hp, 1); }
        assert_eq!(g.bag.count("RARE_CANDY"), 1);
        assert!(g.evolution_scene.is_none());
    }
}

#[test]
fn rare_candy_evolution_accept_or_cancel_returns_to_native_bag_without_second_charge() {
    for cancel in [false, true] {
        let mut g = candy_fixture("CATERPIE", 6, &["TACKLE", "STRING_SHOT"]);
        g.party[0].nickname = "LEAF".into();
        candy_apply(&mut g); candy_pages(&mut g);
        assert_eq!(medicine_state(&g)["stage"], "Evolution");
        assert_ne!(g.evolution_scene.as_ref().unwrap().phase, EVO_PRE_TEXT);
        assert_eq!(g.bag.count("RARE_CANDY"), 1);
        let mut named_intro = false;
        for i in 0..5000 {
            if medicine_state(&g).is_null() { break; }
            let mut input = InputState::new();
            if cancel && g.evolution_scene.as_ref().is_some_and(|e| e.phase == EVO_WAIT_CYCLE_MON) {
                input.press(GbButton::B);
            } else if i % 2 == 0 { input.press(GbButton::A); }
            g.update(&input);
            if let Some(ev) = &g.evolution_scene {
                if ev.phase == EVO_INTRO_MSG && ev.t > 0 {
                    assert_eq!(ev.from, "CATERPIE", "sprite and cry still use species");
                    assert_eq!(ev.text, "What?\nLEAF is evolving!");
                    named_intro = true;
                }
            }
        }
        assert!(named_intro);
        assert!(g.evolution_scene.is_none(), "evolution stuck: {:?}", g.evolution_scene.as_ref().map(|e| (e.phase, e.t)));
        field_bag_ready(&mut g);
        assert_eq!(g.party[0].species, if cancel { "CATERPIE" } else { "METAPOD" });
        assert_eq!(g.party[0].level, 7);
        assert_eq!(g.party[0].nickname, "LEAF");
        assert_eq!(g.bag.count("RARE_CANDY"), 1); assert_eq!(field_bag_used_item_events(&g).len(), 1);
        assert_eq!(g.party[0].moves.iter().any(|m| m.0 == "HARDEN"), !cancel);
    }
}
