// GetInteractionScript in pokefirered 037335f4 field_control_avatar.c:
// a null object script still records LastTalked/Facing, then falls through
// to the background event. Both original letters have a scriptless clipboard.
#[test]
fn background_interaction_reads_original_letters_behind_scriptless_clipboards() {
    for (map, x, first, last) in [
        ("VermilionCity_House3", 6, "Dear PIPPI,", "VERMILION appears to be safe."),
        ("SaffronCity_House", 5, "I was given a PP UP as a gift.", "with only a few PP."),
    ] {
        let mut g = game_on(map, x, 3);
        g.actor.set_facing(Direction::Down);
        let slot = g.npcs.iter().position(|n| n.tile() == (x, 4)).unwrap();
        assert_eq!(g.npcs[slot].script, "0x0");
        let facing = g.npcs[slot].facing;
        let local_id = g.npcs[slot].local_id_num;
        field029_tap(&mut g, GbButton::A);
        assert_eq!(g.vars.get("VAR_LAST_TALKED"), local_id);
        assert_eq!(g.vars.get("VAR_FACING"), 1);
        let facing_after_press = g.npcs[slot].facing;
        let text = field082_finish(&mut g, "original background letter").join(" ");
        assert!(text.contains(first) && text.contains(last), "{map}: {text}");
        assert_eq!(facing_after_press, facing, "a null script has no faceplayer");
        assert_eq!(g.actor.tile(), (x, 3));

        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut loaded = FireRedGame::new(map).unwrap();
        loaded.load_save(&save);
        field029_tap(&mut loaded, GbButton::A);
        let repeated = field082_finish(&mut loaded, "reread letter after Continue").join(" ");
        assert!(repeated.contains(first) && repeated.contains(last), "{map}: {repeated}");
        assert_eq!(loaded.money, g.money);
        assert_eq!(loaded.party, g.party);
    }
}

#[test]
fn background_interaction_keeps_scripted_object_priority() {
    let mut g = game_on("VermilionCity_House3", 7, 5);
    // Put the existing letter event under the boy for this priority case;
    // original GetInteractionScript must return his non-null script first.
    g.events.bg_events[0].x = 7;
    g.events.bg_events[0].y = 4;
    g.actor.set_facing(Direction::Up);
    field029_tap(&mut g, GbButton::A);
    let text = field082_finish(&mut g, "boy's object script before background").join(" ");
    assert!(text.contains("getting my PIDGEY to fly"), "{text}");
    assert!(!text.contains("Dear PIPPI"), "{text}");
}

#[test]
fn background_interaction_scriptless_object_without_background_stays_silent() {
    let mut g = game_on("VermilionCity_House3", 6, 3);
    g.events.bg_events.clear();
    g.actor.set_facing(Direction::Down);
    let slot = g.npcs.iter().position(|n| n.tile() == (6, 4)).unwrap();
    let facing = g.npcs[slot].facing;
    field029_tap(&mut g, GbButton::A);
    assert!(g.script_run.is_none() && g.dialogue.is_none());
    assert!(!g.script_lock && !g.script_lock_all);
    assert_eq!(g.npcs[slot].facing, facing, "no script can turn this decoration");
    field029_tap(&mut g, GbButton::Right);
    assert_eq!(g.actor.facing(), Direction::Right, "the field keeps its input owner");
}
