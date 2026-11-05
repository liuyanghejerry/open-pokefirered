fn poster_blocks(g: &FireRedGame) -> [u16; 5] {
    [(15, 2), (16, 2), (17, 2), (16, 3), (17, 3)]
        .map(|(x, y)| g.map.block_at(x, y))
}

#[test]
fn game_corner_poster_waits_for_original_text_then_unlocks_once() {
    let mut g = game_on("CeladonCity_GameCorner", 11, 2);
    field082_tap(&mut g, GbButton::Up);
    idle_frames(&mut g, 10); // finish the real in-place turn
    let closed = poster_blocks(&g);
    let unlock_id = firered_data::sfx::id_of("SE_UNLOCK").unwrap();
    let unlocks = |g: &FireRedGame| g.sfx.recent().iter()
        .filter(|event| event.id == unlock_id).count();
    let before = unlocks(&g);
    field082_tap(&mut g, GbButton::A);
    let text = field082_read_text(&mut g, "poster original message");
    assert!(text.contains("switch"), "{text}");
    assert!(!g.has_flag("FLAG_OPENED_ROCKET_HIDEOUT"), "message precedes opening");
    assert_eq!(g.flags.get("FLAG_OPENED_ROCKET_HIDEOUT"), Some(false));
    assert_eq!(poster_blocks(&g), closed);
    idle_frames(&mut g, 1200); // printing/terminal wait never opens the switch
    assert!(!g.has_flag("FLAG_OPENED_ROCKET_HIDEOUT"));
    assert_eq!(poster_blocks(&g), closed);
    assert_eq!(unlocks(&g), before);
    field082_finish(&mut g, "acknowledge original poster message");
    assert_eq!(g.flags.get("FLAG_OPENED_ROCKET_HIDEOUT"), Some(true));
    assert_eq!(unlocks(&g), before + 1);
    // ScrCmd_setmetatile preserves elevation and sets both collision bits
    // for every nonzero isImpassable argument (scrcmd.c:2103-2116).
    assert_eq!(poster_blocks(&g), [0x329d, 0x0e9e, 0x0e9f, 0x0ea6, 0x0ea7]);
    assert!(!g.script_lock && !g.script_lock_all);
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "poster repeated interaction");
    assert_eq!(unlocks(&g), before + 1, "call_if_unset skips the repeated effect");
    assert_eq!(poster_blocks(&g), [0x329d, 0x0e9e, 0x0e9f, 0x0ea6, 0x0ea7]);
}

#[test]
fn game_corner_onload_uses_original_layout_elevations_and_saved_open_flag() {
    let closed = game_on("CeladonCity_GameCorner", 11, 2);
    assert_eq!(poster_blocks(&closed), [0x3292, 0x0292, 0x0292, 0x0ecf, 0x0ecf]);
    // The original map layout is already open. OnLoad only hides it when
    // FLAG_OPENED_ROCKET_HIDEOUT is unset, including old SAVE aliases.
    for legacy in [false, true] {
        let mut g = game_on("CeladonCity", 34, 22);
        if legacy { g.story_flags.push("opened_rocket_hideout".into()); }
        else { g.flags.set("FLAG_OPENED_ROCKET_HIDEOUT"); }
        g.enter_map("CeladonCity_GameCorner", 11, 2);
        assert_eq!(poster_blocks(&g), [0x329d, 0x069e, 0x069f, 0x06a6, 0x06a7], "legacy={legacy}");
    }
}
