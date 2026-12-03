// Controlled field fixtures; the printer's callback traces have a separate
// literal-original-C oracle. No runtime state setters are used by live probes.
fn fame_flags_assert_printing(g: &mut FireRedGame, can_ab: bool) {
    fame_wait(g, "Top");
    assert_eq!(fame_help_state(g)["text_flags"]["can_ab_speed_up"], can_ab);
    assert_eq!(fame_help_state(g)["text_flags"]["auto_scroll"], false);
    fame_field_key(g, &[GbButton::A]);
    fame_wait(g, "Flavor");
    tm_field_wait(g, "Fame glyph delay", |g| {
        let p = &fame_help_state(g)["printer"];
        p["state"] == "Glyph"
            && p["painted"].as_array().is_some_and(|a| a.len() >= 4)
            && p["delay"].as_u64().is_some_and(|d| d > 0)
    });
    assert_eq!(fame_help_state(g)["printer"]["sped_up"], false);
    fame_field_key(g, &[GbButton::A]);
    assert_eq!(fame_help_state(g)["printer"]["sped_up"], can_ab);
    // A still acknowledges a page when speedup is disabled.
    tm_field_wait(g, "Fame first page", |g| {
        fame_help_state(g)["printer"]["state"] == "Clear"
    });
    fame_field_key(g, &[GbButton::A]);
    assert_eq!(fame_help_state(g)["printer"]["state"], "Glyph");
}

#[test]
fn fame_text_flags_cold_field_and_bag_entry_do_not_enable_ab_speedup() {
    for bag in [false, true] {
        let mut g = fame_field_fixture();
        g.text_speed = 0;
        g.fame_checker_bank.grant(0, &mut 0);
        assert_eq!(g.native_text_flags(), Default::default());
        if bag {
            field_bag_root(&mut g);
            field_bag_select(&mut g, "FAME_CHECKER");
            field_bag_choice(&mut g, "USE");
        } else {
            fame_field_key(&mut g, &[GbButton::Select]);
        }
        fame_flags_assert_printing(&mut g, false);
    }
}

#[test]
fn fame_text_flags_bag_message_enables_later_fame_without_consuming_item() {
    let mut g = fame_field_fixture();
    g.text_speed = 0;
    g.fame_checker_bank.grant(0, &mut 0);
    assert!(g.bag.add("BICYCLE", 1));
    let inventory = g.bag.slots.clone();
    field_bag_root(&mut g);
    field_bag_select(&mut g, "BICYCLE");
    field_bag_choice(&mut g, "USE"); // indoors: Oak's refusal is a real Bag message
    tm_field_wait(&mut g, "Bag refusal", |g| {
        field_bag_state(g)["task"] == "BagWaitMessage"
    });
    assert!(g.native_text_flags().can_ab_speed_up);
    tm_field_wait(&mut g, "Bag refusal printed", |g| {
        field_bag_state(g)["resources"]["printer"]["active"] == false
    });
    press(&mut g, GbButton::A);
    field_bag_ready(&mut g);
    assert_eq!(g.bag.slots, inventory);
    assert!(!g.bike_riding);
    field_bag_select(&mut g, "FAME_CHECKER");
    field_bag_choice(&mut g, "USE");
    fame_flags_assert_printing(&mut g, true);
}

#[test]
fn fame_text_flags_dialogue_free_and_bag_init_preserve_speedup_until_map_init() {
    let mut g = fame_field_fixture();
    let raw = firered_data::field_text_native::literal("TEST").unwrap();
    assert!(g.native_show_field_message(raw, false).unwrap());
    assert!(g.native_text_flags().can_ab_speed_up);
    g.native_hide_field_message();
    g.native_free_field_message_windows();
    assert!(g.native_text_flags().can_ab_speed_up);
    // A controlled inherited autoScroll bit isolates GoToBagMenu's write.
    g.native_set_text_auto_scroll(true);
    field_bag_root(&mut g);
    assert!(g.native_text_flags().can_ab_speed_up);
    assert!(!g.native_text_flags().auto_scroll);
    field_bag_select(&mut g, "FAME_CHECKER");
    field_bag_choice(&mut g, "USE");
    fame_wait(&mut g, "Top");
    assert_eq!(fame_help_state(&g)["text_flags"]["can_ab_speed_up"], true);
    fame_field_key(&mut g, &[GbButton::B]);
    field_bag_ready(&mut g);
    assert!(g.native_text_flags().can_ab_speed_up);
    press(&mut g, GbButton::B);
    tm_field_wait(&mut g, "field reload after Bag", |g| {
        g.native_party_bag_parent.is_none()
    });
    assert_eq!(g.native_text_flags(), Default::default());
}

#[test]
fn fame_text_flags_save_prompt_enables_speedup_before_any_save_write() {
    let mut g = fame_field_fixture();
    assert!(!g.native_text_flags().can_ab_speed_up);
    g.menu = Some(g.new_start_menu());
    tm_field_wait(&mut g, "START ready", |g| {
        let d = g.debug_server_state();
        d["menu"]["state"] == "root" && d["menu"]["locked"] == false
    });
    let m = g.menu.as_mut().unwrap();
    m.cursor = m.root_items().iter().position(|r| *r == "SAVE").unwrap();
    press(&mut g, GbButton::A);
    assert!(g.save_dialog.is_some());
    assert!(g.native_text_flags().can_ab_speed_up);
    assert!(matches!(g.pending_choice, Some(ChoiceAction::SaveConfirm)));
    // The fixture ends at the unanswered prompt, before any storage operation.
}

#[test]
fn fame_text_flags_quest_log_final_callback_clears_only_auto_scroll() {
    let mut g = fame_field_fixture();
    g.native_enable_text_speedup();
    g.native_set_text_auto_scroll(true);
    let mut q = crate::quest_log_playback::QuestLogPlayback::new([1, 0, 0, 0]).unwrap();
    q.take_effects();
    // Declared already-loaded saved field; run the real final task and adapter.
    q.saved_field_started();
    g.quest_log_playback = Some(Box::new(q));
    g.apply_quest_log_effects();
    for _ in 0..500 {
        g.quest_log_playback.as_mut().unwrap().run_task_priority(
            255,
            &InputState::new(),
            false,
            false,
        );
        let done = g.quest_log_playback.as_ref().unwrap().is_done();
        assert!(g.native_text_flags().auto_scroll);
        g.apply_quest_log_effects();
        assert!(g.native_text_flags().can_ab_speed_up);
        if done {
            assert!(!g.native_text_flags().auto_scroll);
            return;
        }
    }
    panic!("Quest Log final task did not finish");
}
