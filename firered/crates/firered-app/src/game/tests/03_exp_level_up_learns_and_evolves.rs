
    #[test]
    fn exp_level_up_learns_and_evolves() {
        // Win a battle at low level: EXP must accumulate, EMBER learned at 7
        // (Charmander), stats recomputed; force an evolution by leveling the
        // copied growth path to 16.
        let mut g = game_on("Route1", 10, 6);
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        // Beat it fast: set its HP to 1 and strike.
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let lead = &g.party[0];
        assert!(lead.exp > 0, "exp must accumulate after a win");
        // Directly verify the growth pipeline works end-to-end on a clone.
        let mut mon = lead.clone();
        let gr = firered_data::Growth::load();
        let learned = gr.apply_level_up(&mut mon, &g.pokedex, 7);
        assert!(learned.contains(&"EMBER".to_string()));
        // Evolution at 16 on a fresh lv16 mon.
        let mut evo = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 16, &["SCRATCH"]);
        let evolved = gr.evolve(&mut evo, &g.pokedex);
        assert_eq!(evolved.as_deref(), Some("CHARMELEON"));
    }

    /// M475: an unhatched EGG's summary has just its own page — RIGHT does
    /// nothing — and that page prints the egg's lines ("No data" where the
    /// level line goes).
    #[test]
    fn an_egg_summary_stays_on_its_own_page() {
        let mut g = game_on("Route1", 10, 6);
        let mut egg = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        egg.is_egg = true;
        egg.egg_steps = 3;
        g.party[0] = egg;
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        {
            let m = g.menu.as_ref().unwrap();
            assert!(matches!(m.state, crate::battle::MenuState::Summary));
        }
        // RIGHT is refused: `IsPageFlipInput` returns FALSE for an egg.
        press(&mut g, GbButton::Right);
        let mut input = InputState::new();
        for _ in 0..40 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(
            g.menu.as_ref().unwrap().summary_page,
            crate::summary::Page::Info,
            "an egg has one page"
        );
        // The page's own lines are there: render and look for "No data".
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: i32, y: i32| -> [u8; 3] {
            let o = (y * SCREEN_W as i32 + x) as usize * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        assert_ne!(at(45, 22), [0, 0, 0], "the No data line");
    }

    /// M479/M770: Lavender's NAME RATER runs his **own corpus script** now
    /// (`LavenderTown_House2_EventScript_NameRater`) — the YES/NO greeting,
    /// `ChoosePartyMon`'s page, the "nicer name?" ask, the nickname keyboard —
    /// and the mon comes out renamed with the script's epilogue, which
    /// `NameRaterWasNicknameChanged` picks.
    #[test]
    fn the_name_rater_renames_a_party_mon() {
        let mut g = game_on("LavenderTown_House2", 3, 4);
        // The starter is the player's own OT (only those can be rated).
        g.party[0].ot_id = g.trainer_id;
        g.party[0].ot_name = g.player_name.clone();
        let species = g.party[0].species.clone();
        // He stands at (4,4) facing down: face him and press A.
        step(&mut g, GbButton::Right, 1);
        press(&mut g, GbButton::A);
        // Page the script's boxes: the greeting's YES, the "which one?" line,
        // the party page, the "nicer name?" YES — the keyboard then owns the
        // frame.
        let mut saw_greeting = false;
        let mut saw_which = false;
        let mut saw_nicer = false;
        let mut boxes: Vec<String> = Vec::new();
        for _ in 0..400 {
            if let Some(text) = field082_text_now(&g) {
                saw_greeting |= text.contains("rate the nicknames");
                saw_which |= text.contains("nickname should");
                saw_nicer |= text.contains("a nicer name");
                if !boxes.contains(&text) {
                    boxes.push(text.clone());
                }
            }
            if g.name_entry.is_some() || g.script_overlay_kind() == Some("naming") {
                break;
            }
            if g.script_run.is_none() && g.dialogue.is_none() && g.menu.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(saw_greeting, "the greeting ({boxes:?})");
        assert!(saw_which, "the which-POKéMON box ({boxes:?})");
        assert!(saw_nicer, "the nicer-name ask ({boxes:?})");
        // `ChangePokemonNickname`'s own overlay owns the screen (the script's
        // `waitstate` waits on it), and its keyboard entry lives inside it.
        assert_eq!(
            g.script_overlay_kind(),
            Some("naming"),
            "the script waits on the naming screen ({boxes:?})"
        );
        assert_eq!(
            g.party[0].display_name(),
            species,
            "nothing renamed yet"
        );
        field029_keyboard(&mut g, "Name Rater input");
        // The native entry starts empty. Use physical keys to type H and OK.
        for key in [GbButton::B, GbButton::Down, GbButton::Right,
            GbButton::A, GbButton::Start, GbButton::A] { field082_tap(&mut g, key); }
        field029_wait_until(&mut g, "Name Rater field return", |g|g.field_naming.is_none());
        assert_eq!(g.party[0].nickname, "H");
        assert_eq!(g.party[0].display_name(), "H");
        assert_eq!(g.party[0].species, species, "the species is untouched");
        // The epilogue the script picks: `NameRaterWasNicknameChanged` saw a
        // difference, so it is the changed-name one.
        let mut tail: Vec<String> = Vec::new();
        for _ in 0..200 {
            if let Some(text) = field082_text_now(&g) {
                if !tail.contains(&text) {
                    tail.push(text);
                }
            }
            if g.script_run.is_none() && g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(
            tail.iter().any(|t| t.contains("shall be known as H!")),
            "the changed-name epilogue ({tail:?})"
        );
    }

    /// The NAME RATER's refusals: an EGG and a mon whose OT is not the
    /// player's are turned away without the keyboard
    /// (`CheckCanRateMon`'s two branches), and backing out of the party page
    /// sees the player off.
    #[test]
    fn the_name_rater_refuses_eggs_and_other_trainers_mons() {
        let mut g = game_on("LavenderTown_House2", 3, 4);
        g.party[0].ot_id = g.trainer_id;
        g.party[0].ot_name = g.player_name.clone();
        // A traded mon: the OT *id* is somebody else's — the name is the
        // player's, so only `IsMonOTIDNotPlayers` can catch it (a plain
        // `special`, whose answer the port writes into VAR_RESULT itself,
        // M771).
        let mut traded = firered_data::Mon::new(&g.pokedex, "PSYDUCK", 10, &["SCRATCH"]);
        traded.ot_id = g.trainer_id ^ 0xFFFF;
        traded.ot_name = g.player_name.clone();
        g.party.push(traded);
        // An EGG.
        let mut egg = firered_data::Mon::new(&g.pokedex, "TOGEPI", 5, &["POUND"]);
        egg.is_egg = true;
        egg.ot_id = g.trainer_id;
        egg.ot_name = g.player_name.clone();
        let egg_nickname = egg.nickname.clone();
        let egg_species = egg.species.clone();
        g.party.push(egg);
        step(&mut g, GbButton::Right, 1); // face him at (4,4)

        /// Talk to him with YES and pick slot `want` on the party page; the
        /// boxes the script shows come back in order.
        fn talk_and_pick(g: &mut FireRedGame, want: usize, boxes: &mut Vec<String>) {
            field082_finish(g, "previous NAME RATER refusal must release before talking again");
            field082_tap(g, GbButton::A);
            field082_wait_choice(g, "name rater permission");
            if let Some(text) = field082_registered_text(g) { boxes.push(text); }
            field082_tap(g, GbButton::A);
            boxes.extend(field029_drive_until(g, "name rater party selection", |g| g.menu.is_some()));
            pump_menu_entry(g);
            for _ in 0..want { field082_tap(g, GbButton::Down); }
            field082_tap(g, GbButton::A);
            field029_wait_until(g, "name rater party return", |g| g.menu.is_none());
            boxes.extend(field082_finish(g, "name rater refusal releases the field"));
        }

        // The traded mon is told its name is impeccable (`IsMonOTIDNotPlayers`
        // answers TRUE).
        let mut boxes = Vec::new();
        talk_and_pick(&mut g, 1, &mut boxes);
        assert!(
            boxes.iter().any(|t| t.contains("truly impeccable name!")),
            "the traded-mon refusal ({boxes:?})"
        );
        assert!(!g.script_overlay_kind().is_some_and(|k| k == "naming"));
        // The EGG is merely an egg (`GetPartyMonSpecies` answers SPECIES_EGG).
        let mut boxes = Vec::new();
        talk_and_pick(&mut g, 2, &mut boxes);
        assert!(
            boxes.iter().any(|t| t.contains("merely an EGG!")),
            "the egg refusal ({boxes:?})"
        );
        assert_eq!(g.party[1].display_name(), "PSYDUCK", "nothing renamed");
        assert_eq!(g.party[2].display_name(), "EGG", "the egg nickname getter overrides its raw name");
        assert_eq!(g.party[2].nickname, egg_nickname, "refusal must not rename the egg");
        assert_eq!(g.party[2].species, egg_species, "refusal must not change the egg species");
    }

    /// M479: the NAME RATER's "nicer name?" can be answered NO, and the
    /// keyboard can be confirmed without changing anything — the script's
    /// other epilogue ("this is vastly superior!") comes out.
    ///
    /// Since M770 the counter runs its own corpus script, so this drives the
    /// **hand-written fallback** (`name_rater_interact` and friends) the way
    /// the day care's own fallback is kept: the shipped path is covered by
    /// the two corpus-driven tests above.
    #[test]
    fn the_name_rater_keeps_the_same_name_too() {
        let mut g = game_on("LavenderTown_House2", 4, 5);
        g.party[0].ot_id = g.trainer_id;
        g.party[0].ot_name = g.player_name.clone();
        g.party[0].nickname = "SPARKY".into();
        g.name_rater_interact();
        g.name_rater_answer(true);
        g.rater_picked(0);
        // Backing out of the "nicer name?" ask renames nothing.
        g.name_rater_rename_answer(0, false);
        assert!(g.name_entry.is_none());
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Do come visit again."), "{text}");
        assert_eq!(g.party[0].nickname, "SPARKY");
        // Taking the ask and confirming the same name is its own epilogue.
        g.rater_picked(0);
        g.name_rater_rename_answer(0, true);
        assert_eq!(
            g.name_entry.as_ref().unwrap().name(),
            "",
            "native nickname template starts empty"
        );
        // END with an empty input leaves the destination nickname unchanged.
        {
            let e = g.name_entry.as_mut().unwrap();
            e.x = e.column_count();
            e.y = BUTTON_OK;
        }
        press(&mut g, GbButton::A);
        assert_eq!(g.party[0].nickname, "SPARKY");
        let text = g
            .dialogue
            .as_ref()
            .unwrap()
            .pages
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("shall be known as SPARKY!"), "{text}");
    }

    /// M473/M771: Fuchsia's MOVE DELETER runs his **own corpus script** now
    /// (`FuchsiaCity_House3_EventScript_MoveDeleter`) — the YES/NO greeting,
    /// the party page, `SelectMoveDeleterMove`'s summary in
    /// `PSS_MODE_FORGET_MOVE`, the confirmation — and the chosen move is gone.
    #[test]
    fn the_move_deleter_forgets_a_move() {
        let mut g = game_on("FuchsiaCity_House3", 3, 4);
        // Slot 0 is a two-word move: the deleter's own lines print its name
        // (M858), and the font has no `_` glyph.
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            20,
            &["TAIL_WHIP", "GROWL", "EMBER"],
        );
        mon.hp = mon.max_hp;
        g.party[0] = mon;
        g.party.push(firered_data::Mon::new(
            &g.pokedex,
            "PIDGEY",
            5,
            &["TACKLE"],
        ));
        // Talk to him (he stands at (4,4) facing right): face him and press A.
        step(&mut g, GbButton::Right, 1);
        press(&mut g, GbButton::A);
        // Page the script: the greeting's YES, the "which POKéMON?" line, the
        // party page, then the summary — A on its move row picks slot 0
        // (TAIL WHIP) and the script's own confirmation follows.
        field082_wait_choice(&mut g, "Move Deleter permission");
        let mut boxes = vec![field082_registered_text(&g).unwrap()];
        field082_tap(&mut g, GbButton::A);
        boxes.extend(field029_drive_until(&mut g, "Move Deleter Party entry", |g| g.menu.is_some()));
        pump_menu_entry(&mut g);
        script_party_service_capture(&mut g, "deleter-picker");
        field082_tap(&mut g, GbButton::A);
        boxes.extend(field029_drive_until(&mut g, "Move Deleter summary entry", |g|
            g.script_overlay_kind() == Some("deleter_summary")));
        let saw_summary = g.script_overlay_kind() == Some("deleter_summary");
        field029_wait_until(&mut g, "Move Deleter summary setup", |g|
            g.menu.as_ref().is_some_and(|m| m.move_select.is_some()));
        pump_summary_tasks(&mut g);
        let summary_purpose = g.menu.as_ref().unwrap().move_select.as_ref().map(|s| s.purpose);
        script_party_service_capture(&mut g, "deleter-summary");
        tap_a(&mut g);
        pump_summary_tasks(&mut g);
        field082_wait_choice(&mut g, "Move Deleter forget confirmation");
        boxes.push(field082_registered_text(&g).unwrap());
        field082_tap(&mut g, GbButton::A);
        boxes.extend(field082_finish(&mut g, "Move Deleter fanfare and farewell"));
        let boxes: Vec<_> = boxes.into_iter().map(|t| t.replace('\n', " ")).collect();
        assert!(
            saw_summary,
            "the summary came up ({boxes:?}; VAR_0x8004 = {}, party {:?})",
            g.vars.get("VAR_0x8004"),
            g.party
                .iter()
                .map(|m| (m.species.clone(), m.is_egg, m.moves.len()))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            summary_purpose,
            Some(crate::battle::MovePurpose::Forget),
            "it is the forget-move page"
        );
        assert!(
            boxes.iter().any(|t| t.contains("Which move should be forgotten")),
            "the script's own pick line ({boxes:?})"
        );
        assert!(
            boxes.iter().any(|t| t.contains("should be forgotten?")),
            "the confirmation ({boxes:?})"
        );
        assert!(
            boxes.iter().any(|t| t.contains("Hm! CHARMANDER's TAIL WHIP?")),
            "the confirmation names the move the ROM's way ({boxes:?})"
        );
        assert!(
            boxes.iter().any(|t| t.contains("has forgotten TAIL WHIP completely")),
            "the farewell line ({boxes:?})"
        );
        assert!(!g.party[0].moves.iter().any(|(n, _)| n == "TAIL_WHIP"), "TAIL WHIP forgotten");
        assert_eq!(g.party[0].moves.len(), 2);
        assert_eq!(g.party[0].moves[0].0, "GROWL", "the later moves shifted down");
        assert!(
            g.party[0].known_moves.iter().any(|k| k == "TAIL_WHIP"),
            "the forgotten move is remembered for the MANIAC"
        );
    }

    /// M473/M771: the MOVE DELETER refuses an EGG and a mon down to its only
    /// move (`FuchsiaCity_House3_Text_NoEggShouldKnowMoves` /
    /// `…Text_MonOnlyKnowsOneMove`) — through his **own corpus script** now —
    /// and backing out of the summary (`VAR_0x8005` = `MAX_MON_MOVES`) sends
    /// the script back to the party step.
    #[test]
    fn the_move_deleter_refuses_eggs_and_last_moves() {
        let mut g = game_on("FuchsiaCity_House3", 3, 4);
        let mut egg = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        egg.is_egg = true;
        g.party[0] = egg;
        step(&mut g, GbButton::Right, 1);

        /// Talk (answer YES), walk the party page onto `want` and pick it.
        /// Returns true with the summary up; the caller owns it then.
        fn talk_and_pick(g: &mut FireRedGame, want: usize, boxes: &mut Vec<String>) -> bool {
            press(g, GbButton::A);
            let mut on_page = false;
            let mut picked = false;
            for _ in 0..400 {
                if let Some(text) = field082_text_now(&g).map(|t| t.replace('\n', " ")) {
                    if !boxes.contains(&text) {
                        boxes.push(text);
                    }
                }
                if g.script_overlay_kind() == Some("deleter_summary") {
                    if g.menu.as_ref().is_some_and(|m| m.move_select.is_some()) {
                        pump_summary_tasks(g);
                        return true;
                    }
                    idle_frames(g, 1);
                    continue;
                }
                if g.menu.is_some() {
                    if !on_page {
                        on_page = true;
                        pump_menu_entry(g);
                        continue;
                    }
                    if !picked {
                        if g.menu.as_ref().is_some_and(|m| m.party_cursor != want) {
                            press(g, GbButton::Down);
                            continue;
                        }
                        picked = true;
                        press(g, GbButton::A);
                        continue;
                    }
                }
                if g.script_run.is_none() && g.dialogue.is_none() && g.menu.is_none() {
                    break;
                }
                press(g, GbButton::A);
            }
            false
        }

        // The EGG: refused, no summary (`IsSelectedMonEgg` answers TRUE).
        let mut boxes = Vec::new();
        assert!(!talk_and_pick(&mut g, 0, &mut boxes), "no summary for an egg");
        assert!(
            boxes.iter().any(|t| t.contains("No EGG should know any moves")),
            "the egg refusal ({boxes:?})"
        );
        // A one-move mon: refused too (`GetNumMovesSelectedMonHas` == 1).
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]);
        g.party[0].hp = g.party[0].max_hp;
        let mut boxes = Vec::new();
        assert!(!talk_and_pick(&mut g, 0, &mut boxes), "no summary for one move");
        assert!(
            boxes.iter().any(|t| t.contains("only one move")),
            "the one-move refusal ({boxes:?})"
        );
        // Backing out of the summary returns to the party step
        // (`gSpecialVar_0x8005` = `MAX_MON_MOVES` → ChooseMonForMoveDeleter).
        g.party[0] = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            20,
            &["SCRATCH", "GROWL", "EMBER"],
        );
        g.party[0].hp = g.party[0].max_hp;
        let mut boxes = Vec::new();
        assert!(talk_and_pick(&mut g, 0, &mut boxes), "the summary is up");
        assert_eq!(g.vars.get("VAR_0x8005"), 0, "no answer yet");
        press(&mut g, GbButton::B); // back out of the summary
        assert_eq!(g.vars.get("VAR_0x8005"), 4, "MAX_MON_MOVES");
        let mut back = false;
        for _ in 0..400 {
            if let Some(m) = g.menu.as_ref() {
                // `ChooseMonForMoveDeleter` asked again: the script is back at
                // its own party step.
                if matches!(m.state, crate::battle::MenuState::Party) && g.native_party_choose.is_some() {
                    back = true;
                    break;
                }
            }
            if g.script_run.is_none() && g.dialogue.is_none() && g.menu.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(back, "back to the party step");
        assert!(g.party[0].moves.iter().any(|(n, _)| n == "SCRATCH"), "nothing forgotten");
    }

    /// M472: the picked-move page swaps two slots (`SwapMonMoveSlots`): A
    /// holds a move up (the cursor blinks), and A on another slot trades the
    /// two — their PP-Up bonuses follow the slots.
    #[test]
    fn the_summary_swaps_two_moves() {
        let mut g = game_on("Route1", 10, 6);
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            12,
            &["SCRATCH", "GROWL", "EMBER"],
        );
        mon.pp_ups = [1, 0, 2, 0];
        g.party[0] = mon;
        // START -> POKéMON -> the action window -> SUMMARY.
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g); // the page's own load + fade-in (M650)
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        {
            let m = g.menu.as_ref().unwrap();
            assert!(matches!(m.state, crate::battle::MenuState::Summary));
        }
        // RIGHT twice to the KNOWN MOVES page, waiting each page flip out.
        let idle = |g: &mut FireRedGame, n: usize| {
            let mut input = InputState::new();
            for _ in 0..n {
                input.begin_frame();
                g.update(&input);
            }
        };
        press(&mut g, GbButton::Right);
        idle(&mut g, 30);
        press(&mut g, GbButton::Right);
        idle(&mut g, 30);
        assert_eq!(
            g.menu.as_ref().unwrap().summary_page,
            crate::summary::Page::Moves
        );
        // A opens the picked-move page, A picks the first move up…
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().summary_swap, Some(0), "move held");
        // Four OBJ callbacks increment the retained counter per frame.
        // Picking already advanced it to4; crossing61 toggles visibility.
        let visible = g.menu.as_ref().unwrap().summary_move_cursors.red_visible;
        idle(&mut g, 14);
        assert_eq!(g.menu.as_ref().unwrap().summary_move_cursors.red_counter, 60);
        assert_eq!(g.menu.as_ref().unwrap().summary_move_cursors.red_visible, visible);
        idle(&mut g, 1);
        assert_eq!(g.menu.as_ref().unwrap().summary_move_cursors.red_counter, 3);
        assert_eq!(g.menu.as_ref().unwrap().summary_move_cursors.red_visible, !visible);
        // DOWN onto the next slot, A trades the two.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().summary_swap, None, "pick dropped");
        assert_eq!(g.party[0].moves[0].0, "GROWL", "SCRATCH moved down");
        assert_eq!(g.party[0].moves[1].0, "SCRATCH");
        assert_eq!(g.party[0].pp_ups[0], 0, "the PP-Ups followed the slots");
        assert_eq!(g.party[0].pp_ups[1], 1);
    }

    /// M471: a level-up learn with all four slots full waits for the player
    /// through the summary's `PSS_MODE_SELECT_MOVE`
    /// (`gText_PkmnNeedsToReplaceMove`), and the pick replaces that very slot.
    #[test]
    fn pp_bonus_deleter_shifts_and_script_set_move_preserves() {
        for scripted in [false, true] {
            for slot in 0..4 {
                let mut g = game_on("FuchsiaCity_House3", 3, 4);
                g.party[0] = firered_data::Mon::new(&g.pokedex, "SMEARGLE", 40,
                    &["TACKLE", "RECOVER", "SKETCH", "SPLASH"]);
                g.party[0].pp_ups = [0, 1, 2, 3];
                let old = g.party[0].moves.clone();
                if scripted {
                    g.vars.set("VAR_0x8004", 0); g.vars.set("VAR_0x8005", slot as u16);
                    g.run_stmt_stub("special", vec!["MoveDeleterForgetMove"]);
                } else {
                    g.pending_delete = Some((0, slot));
                    g.move_deleter_confirm_answer(true);
                }
                let mut expected_moves = old;
                expected_moves.remove(slot);
                let mut expected_ups = vec![0, 1, 2, 3];
                expected_ups.remove(slot); expected_ups.push(0);
                assert_eq!(g.party[0].moves, expected_moves);
                assert_eq!(g.party[0].pp_ups.as_slice(), expected_ups.as_slice());
            }
        }
        let mut g = game_on("Route1", 10, 6);
        g.party[0].pp_ups = [3, 1, 2, 0];
        g.run_stmt_stub("setmonmove", vec!["0", "0", "MOVE_EMBER"]);
        assert_eq!(g.party[0].moves[0], ("EMBER".into(), 25));
        assert_eq!(g.party[0].pp_ups, [3, 1, 2, 0]);
    }

    #[test]
    fn level_up_learns_ask_through_the_summary() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        // CHARMANDER learns EMBER at 7; give it four other moves so the
        // lesson has to ask.
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            6,
            &["SCRATCH", "GROWL", "SMOKESCREEN", "METAL_CLAW"],
        );
        mon.exp = gr.exp_for_level("CHARMANDER", 7) - 1;
        mon.pp_ups = [3, 1, 2, 3];
        g.party[0] = mon;
        g.grant_exp_from_foes(&[("RATTATA".into(), 5, vec![0usize])], false);
        let m = g.menu.as_ref().expect("the learn prompt opens the menu");
        assert!(matches!(m.state, crate::battle::MenuState::Summary));
        assert!(!m.summary_in_battle, "field-side EXP fixture has no live battle");
        assert_eq!(m.summary_page, crate::summary::Page::MovesInfo);
        assert_eq!(
            m.move_select.as_ref().map(|s| s.name.as_str()),
            Some("EMBER")
        );
        assert_eq!(g.pending_learns.len(), 1, "one queued learn");
        // The cursor starts on slot 0; A takes it and the screen closes. The
        // screen's first frame is swallowed (the prompt waits for a fresh
        // press, M823's `swallow_input`), so the first tap only lands on the
        // frame after the screen went up.
        press(&mut g, GbButton::A);
        assert!(g.pending_learns.len() == 1, "the opening frame swallowed it");
        press(&mut g, GbButton::A);
        assert_eq!(g.party[0].moves[0].0, "EMBER", "EMBER replaced slot 0");
        assert_eq!(g.party[0].moves.len(), 4, "still four moves");
        assert_eq!(g.party[0].pp_ups, [0, 1, 2, 3]);
        g.heal_party();
        assert_eq!(g.party[0].moves[0].1, 25, "new EMBER keeps base PP");
        assert!(g.pending_learns.is_empty(), "the queue drained");
        assert!(g.menu.is_none(), "the screen closes when the queue is empty");
    }

    #[test]
    fn battle_level_learn_rejects_dive_after_summary_and_retries_without_consuming() {
        let mut g=game_on("Route1",10,6);
        let gr=firered_data::Growth::load();
        let mut mon=firered_data::Mon::new(&g.pokedex,"CHARMANDER",6,
            &["DIVE","SCRATCH","GROWL","SMOKESCREEN"]);
        mon.exp=gr.exp_for_level("CHARMANDER",7)-1;mon.pp_ups=[3,1,2,3];
        g.party[0]=mon;
        g.grant_exp_from_foes(&[("RATTATA".into(),5,vec![0usize])],false);
        let moves=g.party[0].moves.clone();let known=g.party[0].known_moves.clone();
        press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        assert!(g.battle_learn_hm_retry);assert!(g.menu.is_none());assert!(g.notice.is_none());
        assert!(g.dialogue.as_ref().unwrap().box_landed(),"warning is visible during retry");
        assert_eq!(g.dialogue.as_ref().unwrap().text(),"HM moves can't be forgotten now.");
        assert_eq!(g.pending_learns,vec![(0,"EMBER".into())]);
        assert_eq!(g.party[0].moves,moves);assert_eq!(g.party[0].known_moves,known);
        assert_eq!(g.party[0].pp_ups,[3,1,2,3]);
        if let Ok(path)=std::env::var("FRLG_BATTLE_HM_RETRY_SCREENSHOT") {
            for _ in 0..500 {
                if g.dialogue.as_ref().unwrap().finished_page() {break;}
                g.update(&InputState::default());
            }
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
            g.draw(&mut fb);fb.save_png(std::path::Path::new(&path)).unwrap();
        }
        for _ in 0..500 {
            if !g.battle_learn_hm_retry {break;}
            let mut input=InputState::default();input.begin_frame();
            input.press(GbButton::A);input.press(GbButton::B);input.press(GbButton::Down);
            g.update(&input);
            assert_eq!(g.pending_learns,vec![(0,"EMBER".into())]);
            assert_eq!(g.party[0].moves,moves);
        }
        assert!(!g.battle_learn_hm_retry,"warning automatically finishes printing");
        assert!(g.dialogue.is_none());
        assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,0);
        assert!(g.menu.as_ref().unwrap().move_select.is_some());
        pump_summary_tasks(&mut g);
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(g.party[0].moves[0],moves[0]);
        assert_eq!(g.party[0].moves[1].0,"EMBER");assert_eq!(g.party[0].pp_ups,[3,0,2,3]);
        assert!(g.pending_learns.is_empty());assert!(g.menu.is_none());
    }

    #[test]
    fn tutor_lesson_keeps_party_menu_dive_exception() {
        let mut g=game_on("Route1",10,6);
        g.party[0]=firered_data::Mon::new(&g.pokedex,"CHARMANDER",7,
            &["DIVE","SCRATCH","GROWL","SMOKESCREEN"]);
        g.party[0].pp_ups=[3,1,2,3];
        g.pending_learns=vec![(0,"EMBER".into())];g.pending_tutor_learn=true;
        g.announce_learn_ask(0,"EMBER".into());
        assert!(!g.menu.as_ref().unwrap().summary_in_battle,
            "field tutor uses PICK SWITCH controls");
        press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        assert!(!g.battle_learn_hm_retry);assert!(g.dialogue.is_none());
        assert_eq!(g.party[0].moves[0].0,"EMBER");assert_eq!(g.party[0].pp_ups,[0,1,2,3]);
        assert!(g.pending_learns.is_empty());assert!(!g.pending_tutor_learn);
        assert_eq!(g.vars.get("VAR_RESULT"),1);
    }

    /// Friendship growth per level-up (FRLG AdjustFriendship): +5 below
    /// 100, +3 below 200, +2 above. Catch/trade start at the species base.
    #[test]
    fn level_up_grows_friendship() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let dex = &g.pokedex;
        // One level at 95 -> +5.
        g.party[0].friendship = 95;
        let lv = g.party[0].level;
        g.party[0].exp = gr.exp_for_level(&g.party[0].species, lv + 1) - 1;
        FireRedGame::apply_exp(&mut g.party[0], 1, &gr, dex);
        assert_eq!(g.party[0].level, lv + 1);
        assert_eq!(g.party[0].friendship, 100);
        // Two levels in the 100..199 band -> +3 each.
        g.party[0].exp = gr.exp_for_level(&g.party[0].species, lv + 3) - 1;
        FireRedGame::apply_exp(&mut g.party[0], 1, &gr, dex);
        assert_eq!(g.party[0].level, lv + 3);
        assert_eq!(g.party[0].friendship, 106);
        // Above 200 -> +2.
        g.party[0].friendship = 200;
        g.party[0].exp = gr.exp_for_level(&g.party[0].species, lv + 4) - 1;
        FireRedGame::apply_exp(&mut g.party[0], 1, &gr, dex);
        assert_eq!(g.party[0].friendship, 202);
    }

    /// EXP SHARE (Gen3): the battling mon earns the full amount; the second
    /// party slot holding the share gets half as well.
    #[test]
    fn exp_share_gives_half_to_backup() {
        let mut g = game_on("Route1", 10, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        let backup_init = g.party[1].exp;
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(g.party[0].exp > 0);
        assert_eq!(g.party[1].exp, backup_init, "no share: backup gets nothing");
        // Baseline wild gain: expYield*level/7 with a lone participant.
        let yield5 = g.pokedex.species("RATTATA").unwrap().exp_yield as u32 * 5 / 7;
        assert_eq!(g.party[0].exp, backup_init + yield5, "lone participant earns the base");
        // Now with the backup HOLDING an EXP_SHARE the slice halves and the
        // holder earns its additive share while sitting out (Cmd_getexp
        // case 1: participant (base/2)/sentIn, holder (base/2)/holders).
        let lead0 = g.party[0].exp;
        g.party[1].held_item = Some("EXP_SHARE".into());
        g.party[0].hp = g.party[0].max_hp;
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let lead_gain = g.party[0].exp - lead0;
        assert_eq!(lead_gain, yield5 / 2, "participant slice halves under a share");
        let backup_gain = g.party[1].exp - backup_init;
        assert_eq!(backup_gain, yield5 / 2, "share holder earns its additive slice");
        // A LUCKY_EGG on the lead boosts its take ×1.5 (case 2 order: the
        // egg applies before the trainer/traded boosts; a wild battle has
        // neither).
        let lead1 = g.party[0].exp;
        g.party[0].held_item = Some("LUCKY_EGG".into());
        g.party[0].hp = g.party[0].max_hp;
        g.pending_encounter = Some(("RATTATA".to_string(), 5));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        let egg_gain = g.party[0].exp - lead1;
        assert_eq!(egg_gain, yield5 / 2 * 150 / 100, "lucky egg ×1.5 on the halved slice");
    }

    /// Trainer battles pay ×1.5 and the pot splits over every mon that
    /// entered battle; a traded mon's take gets a further ×1.5
    /// (Cmd_getexp case 2, truncating at each boost).
    #[test]
    fn trainer_and_traded_exp_boosts() {        let mut g = game_on("Route1", 10, 6);
        let foe_level = 5u8;
        let yield5 = g.pokedex.species("RATTATA").unwrap().exp_yield as u32 * 5 / 7;
        // Lone participant, trainer battle: base ×1.5.
        let lead0 = g.party[0].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![0usize])],
            true,
        );
        assert_eq!(g.party[0].exp - lead0, yield5 * 150 / 100, "trainer ×1.5");
        // Two participants split the pot before the boost.
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        let lead1 = g.party[0].exp;
        let backup0 = g.party[1].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![0usize, 1usize])],
            true,
        );
        let half = yield5 / 2 * 150 / 100;
        assert_eq!(g.party[0].exp - lead1, half, "split then boost");
        assert_eq!(g.party[1].exp - backup0, half, "both participants earn");
        // A traded mon receives ×1.5 on top (truncating each step).
        g.party[1].traded = true;
        let backup1 = g.party[1].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![1usize])],
            true,
        );
        let solo = yield5 * 150 / 100;
        assert_eq!(
            g.party[1].exp - backup1,
            solo * 150 / 100,
            "traded ×1.5 stacks after the trainer boost"
        );
        // Wild battles carry no trainer boost.
        let backup2 = g.party[1].exp;
        g.grant_exp_from_foes(
            &[("RATTATA".into(), foe_level, vec![1usize])],
            false,
        );
        assert_eq!(
            g.party[1].exp - backup2,
            yield5 * 150 / 100, // traded ×1.5 on the base only
            "wild: no trainer multiplier"
        );
    }

    /// Nincada evolving into Ninjask leaves an empty shell in a free party
    /// slot (evolution_scene.c CreateShedinja: party count < PARTY_SIZE);
    /// a full party gets no shell.
    #[test]
    fn shedinja_shell_joins_on_nincada_evolution() {
        let mut g = game_on("Route1", 10, 6);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");g.vars.set("VAR_NATIONAL_DEX",0x6258);g.national_dex_magic=0xB9;
        let gr = firered_data::Growth::load();
        let mut nincada =
            firered_data::Mon::new(&g.pokedex, "NINCADA", 19, &["SCRATCH"]);
        // One point below the level-20 evolution threshold.
        nincada.exp = gr.exp_for_level("NINCADA", 20) - 1;
        nincada.nickname="CICADA".into();nincada.ot_id=1123;nincada.ot_name="JERRY".into();
        nincada.pp_ups=[2,0,0,0];nincada.champion_ribbon=true;
        nincada.markings=0xa5;nincada.pokerus=0x20;
        nincada.held_item=Some("MIRACLE_SEED".into());
        nincada.status=Some(firered_data::StatusCondition::Poison);
        g.party[0] = nincada;
        g.grant_exp_from_foes(&[("RATTATA".into(), 3, vec![0usize])], false);
        // The evolution itself is only banked by the battle (M822): the
        // species is still NINCADA until the scene after the fight confirms.
        assert_eq!(g.party[0].species, "NINCADA", "the scene has not run yet");
        assert_eq!(
            g.pending_evolutions,
            vec![(0usize, "NINCADA".into(), "NINJASK".into())],
            "the level-up banked the evolution"
        );
        assert_eq!(g.party.len(),1,"no shell before the successful scene ends");
        // Nincada has no level-20 row. Its level-14 FURY_SWIPES must not
        // be replayed just because this deliberately sparse set lacks it.
        assert!(g.pending_learns.is_empty(),"no Nincada move at level 20");
        assert_eq!(g.party[0].moves.iter().map(|(name,_)|name.as_str()).collect::<Vec<_>>(),["SCRATCH"]);
        assert!(!g.notice.as_deref().unwrap_or("").contains("FURY SWIPES"));
        // With no level-up ask pending, the scene takes the field and the species
        // flips when it confirms.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert!(g.evolution_scene.is_some(), "the banked scene starts");
        assert_eq!(g.party[0].species, "NINCADA", "still the old form");
        finish_evolution(&mut g);
        assert_eq!(g.party[0].species, "NINJASK", "nincada evolves at 20");
        assert_eq!(g.party.len(),2,"shell joins at successful scene completion");
        assert_eq!(g.party[1].species,"SHEDINJA");
        assert_eq!(g.party[1].level,20);assert_eq!(g.party[1].held_item,None);
        assert_eq!(g.party[1].ability.as_deref(),Some("WONDER_GUARD"));
        assert_eq!(g.party[1].hp,1);assert!(g.dex_caught.contains(&"SHEDINJA".to_string()));
        let body=&g.party[0];let shed=&g.party[1];
        assert_eq!(body.nickname,"CICADA");assert!(body.champion_ribbon);
        assert_eq!(shed.nickname,"");assert!(!shed.champion_ribbon);assert_eq!(shed.status,None);
        assert_eq!((shed.ot_id,&*shed.ot_name,shed.personality),(1123,"JERRY",body.personality));
        assert_eq!(shed.moves,body.moves);assert_eq!(shed.pp_ups,body.pp_ups);
        assert_eq!(body.markings,0xa5);assert_eq!(shed.markings,0);
        assert_eq!((body.pokerus,shed.pokerus),(0x20,0x20));
        assert_eq!(shed.ivs,body.ivs);assert_eq!(shed.evs,body.evs);
        assert_eq!(shed.met_place,body.met_place);assert_eq!(shed.mail,None);
        assert!(g.pending_evolutions.is_empty(), "nothing left owed");
        // Full party: no shell.
        let mut g2 = game_on("Route1", 10, 6);
        g2.set_flag("FLAG_SYS_NATIONAL_DEX");g2.vars.set("VAR_NATIONAL_DEX",0x6258);g2.national_dex_magic=0xB9;
        let mut n2 = firered_data::Mon::new(&g2.pokedex, "NINCADA", 19, &["SCRATCH"]);
        n2.exp = gr.exp_for_level("NINCADA", 20) - 1;
        g2.party[0] = n2;
        for sp in ["PIDGEY", "RATTATA", "SPEAROW", "ODDISH", "MANKEY"] {
            g2.party.push(firered_data::Mon::new(&g2.pokedex, sp, 5, &["TACKLE"]));
        }
        g2.grant_exp_from_foes(&[("RATTATA".into(), 3, vec![0usize])], false);
        drain_evolutions(&mut g2);
        assert_eq!(g2.party.len(), 6, "party stays full");
        assert!(g2.party.iter().all(|m| m.species != "SHEDINJA"));
    }

    #[test]
    fn evolution_restores_saved_music_for_known_rows_and_before_learned_fanfare() {
        let mut g=game_on("Route1",10,6);
        let song=firered_data::sfx::id_of("MUS_FOLLOW_ME").unwrap();g.saved_bgm=Some(song);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"NINJASK",20,
            &["DOUBLE_TEAM","FURY_CUTTER","SCRATCH"])];
        let mut ev=EvolutionScene::new(0,"NINCADA".into(),"NINJASK".into(),false,None,None);
        ev.phase=EVO_LEARN_MOVES;g.evolution_scene=Some(Box::new(ev));
        g.sfx.bgm(firered_data::sfx::MUS_EVOLUTION);g.sfx.clear();
        for row in 1..=3 {
            idle_frames(&mut g,1);
            assert_eq!(g.sfx.current_bgm(),Some(song),"row {row} restores saved map music");
            assert_eq!(g.sfx.recent().iter().filter(|e|e.id==song
                && e.source==crate::sfx::SfxSource::PlayBgm).count(),row);
            assert!(!g.sfx.recent().iter().any(|e|e.id==firered_data::sfx::MUS_LEVEL_UP),
                "known rows have no learned fanfare; new row waits one callback");
            assert!(g.evolution_scene.is_some());assert!(g.field_fade_in.is_none());
        }
        assert_eq!(g.party[0].moves[3],("SCREECH".into(),40));
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::StartLearned);
        idle_frames(&mut g,1);
        let fan=g.sfx.recent().iter().find(|e|e.id==firered_data::sfx::MUS_LEVEL_UP).unwrap();
        let map=g.sfx.recent().iter().filter(|e|e.id==song).last().unwrap();
        assert_eq!(fan.frame,map.frame+1,"MapMusicMain restores before next learned callback");
        drain_evolutions(&mut g);
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==song
            && e.source==crate::sfx::SfxSource::PlayBgm).count(),3,"END does not repeat learn-path restore");
        assert_eq!(g.party.len(),2);assert_eq!(g.party[1].moves,g.party[0].moves);
    }

    #[test]
    fn evolution_fills_free_slots_one_move_at_a_time_then_asks() {
        let mut g=game_on("Route1",10,6);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");g.vars.set("VAR_NATIONAL_DEX",0x6258);g.national_dex_magic=0xB9;
        g.party=vec![firered_data::Mon::new(&g.pokedex,"NINCADA",20,&["SCRATCH","FURY_SWIPES"])];
        g.evolution_scene=Some(Box::new(EvolutionScene::new(0,"NINCADA".into(),"NINJASK".into(),false,None,None)));
        for _ in 0..8000 {
            if g.evolution_scene.as_ref().is_some_and(|e|e.phase==EVO_LEARN_MOVES && e.learn_stage==EvolutionLearnStage::Learned) {break;}
            if g.evolution_scene.as_ref().is_some_and(|e|e.congrats_waiting()) {press(&mut g,GbButton::A);}
            else {idle_frames(&mut g,1);}
        }
        assert_eq!(g.evolution_scene.as_ref().unwrap().text,"NINJASK learned\nDOUBLE TEAM!");
        assert_eq!(g.party[0].moves.len(),3);assert_eq!(g.party[0].moves[2],("DOUBLE_TEAM".into(),15));
        assert!(g.menu.is_none());assert_eq!(g.party.len(),1);
        for expected in ["DOUBLE_TEAM","FURY_CUTTER"] {
            assert_eq!(g.pending_learns[0].1,expected);
            for _ in 0..4000 {
                if g.evolution_scene.as_ref().unwrap().learn_stage==EvolutionLearnStage::Next {break;}
                drive_evolution_learn_frame(&mut g,false);
            }
            assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Next);
            let count=g.party[0].moves.len();
            for _ in 0..64 {idle_frames(&mut g,1);assert_eq!(g.party[0].moves.len(),count);assert_eq!(g.party.len(),1);}
            assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::TryNext);
            idle_frames(&mut g,1);
            if expected=="DOUBLE_TEAM" {
                assert_eq!(g.party[0].moves.len(),4);
                assert_eq!(g.party[0].moves[3],("FURY_CUTTER".into(),20));
                assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::StartLearned);
                idle_frames(&mut g,1);
                assert_eq!(g.evolution_scene.as_ref().unwrap().text,"NINJASK learned\nFURY CUTTER!");
            }
        }
        assert_eq!(g.pending_learns,vec![(0,"SCREECH".into())]);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Intro1);
        assert!(g.menu.is_none(),"full moveset starts original prompts");
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==firered_data::sfx::MUS_LEVEL_UP
            && e.source==crate::sfx::SfxSource::PlayFanfare).count(),2);
        drain_evolutions(&mut g);
        assert_eq!(g.party.len(),2);assert_eq!(g.party[1].moves,g.party[0].moves);
        assert!(g.party[0].moves.iter().all(|(n,_)|n!="SCREECH"));
    }

    #[test]
    fn shedinja_waits_for_evolution_move_choices_and_copies_final_moves() {
        let mut g=game_on("Route1",10,6);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");g.vars.set("VAR_NATIONAL_DEX",0x6258);g.national_dex_magic=0xB9;
        let gr=firered_data::Growth::load();
        let mut mon=firered_data::Mon::new(&g.pokedex,"NINCADA",19,
            &["SCRATCH","HARDEN","LEECH_LIFE","FURY_SWIPES"]);
        mon.exp=gr.exp_for_level("NINCADA",20)-1;g.party=vec![mon];
        g.start_wild_battle("RATTATA",2);g.battle.as_mut().unwrap().enemy.hp=1;
        g.vars.set("VAR_RESULT",12345);choose_move(&mut g,0);
        run_battle_to_completion(&mut g);
        dismiss_learn_prompt(&mut g);
        drive_evolution_to_move_summary(&mut g);
        assert!(g.battle_evolution_return.is_some());assert!(g.field_fade_in.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"),12345);assert_eq!(g.party.len(),1);
        assert_eq!(g.party[0].species,"NINJASK");
        assert_eq!(g.pending_learns.iter().map(|(_,m)|m.as_str()).collect::<Vec<_>>(),
            vec!["DOUBLE_TEAM","FURY_CUTTER","SCREECH"]);
        // The scene remains alive while its full-screen summary is visible.
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
        let mut actual=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut actual);
        let mut expected=FrameBuffer::new(config,Rgba::BLACK);assert!(g.draw_active_menu(&mut expected));
        assert_eq!(actual.data,expected.data);
        g.sfx.clear();
        press(&mut g,GbButton::A); // replace Scratch with DOUBLE_TEAM
        assert_eq!(g.party[0].moves[0].0,"DOUBLE_TEAM");
        assert_eq!(g.party.len(),1);assert!(g.evolution_scene.is_some());
        assert_eq!(g.pending_learns.len(),3,"replacement success pages retain the current ask");
        assert_eq!(g.evolution_scene.as_ref().unwrap().text,"1, 2, and… … … Poof!");
        for _ in 0..32 {idle_frames(&mut g,1);assert_eq!(g.evolution_scene.as_ref().unwrap().revealed,0);}
        let mut pages=vec!["1, 2, and… … … Poof!".to_string()];
        let mut last=EvolutionLearnStage::Poof;
        for _ in 0..1000 {
            let ev=g.evolution_scene.as_ref().unwrap();
            if ev.learn_stage==EvolutionLearnStage::Next {break;}
            if ev.learn_stage!=last {pages.push(ev.text.clone());last=ev.learn_stage;}
            assert_eq!(g.pending_learns.len(),3);assert_eq!(g.vars.get("VAR_RESULT"),12345);
            drive_evolution_learn_frame(&mut g,false);
        }
        assert_eq!(pages,vec!["1, 2, and… … … Poof!","NINJASK forgot\nSCRATCH.","And…","NINJASK learned\nDOUBLE TEAM!"]);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Next);
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==firered_data::sfx::SE_BALL_BOUNCE_1
            && e.source==crate::sfx::SfxSource::PlaySe).count(),1);
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==firered_data::sfx::MUS_LEVEL_UP
            && e.source==crate::sfx::SfxSource::PlayFanfare).count(),1);
        for callback in 1..=64 {
            idle_frames(&mut g,1);
            assert_eq!(g.pending_learns.len(),if callback<64 {3} else {2},"learned callback {callback}");
            assert_eq!(g.party.len(),1);assert_eq!(g.vars.get("VAR_RESULT"),12345);
        }
        // Decline the remaining asks through their stop-learning confirmation.
        while !g.pending_learns.is_empty() {drive_evolution_learn_frame(&mut g,false);}
        assert_eq!(g.party.len(),1);
        drain_evolutions(&mut g);
        assert_eq!(g.party.len(),2);assert_eq!(g.party[1].species,"SHEDINJA");
        assert_eq!(g.party[1].moves,g.party[0].moves);assert_eq!(g.party[1].moves[0].0,"DOUBLE_TEAM");
        assert_eq!(g.vars.get("VAR_RESULT"),1);assert!(g.battle_evolution_return.is_none());
    }

    #[test]
    fn battle_evolution_national_dex_gate_requires_the_complete_state() {
        for (flag,magic,raw) in [(false,0,0),(true,0,0xB9),(false,0x6258,0xB9),(true,0x6258,0),(true,0x6258,0xB9)] {
            let mut g=game_on("Route1",10,6);
            if flag {g.set_flag("FLAG_SYS_NATIONAL_DEX");}
            g.vars.set("VAR_NATIONAL_DEX",magic);g.national_dex_magic=raw;
            let growth=firered_data::Growth::load();
            let mut mon=firered_data::Mon::new(&g.pokedex,"GOLBAT",23,&["TACKLE"]);
            mon.friendship=255;mon.exp=growth.exp_for_level("GOLBAT",24)-1;
            g.party=vec![mon];g.vars.set("VAR_RESULT",12345);
            g.start_wild_battle("RATTATA",2);g.battle.as_mut().unwrap().enemy.hp=1;
            choose_move(&mut g,0);run_battle_to_completion(&mut g);
            assert!(g.battle_evolution_return.is_some());
            dismiss_learn_prompt(&mut g);
            for _ in 0..5000 {
                if g.evolution_scene.as_ref().is_some_and(|e|e.phase==EVO_WAIT_CYCLE_MON) {break;}
                idle_frames(&mut g,1);
            }
            assert_eq!(g.evolution_scene.as_ref().map(|e|e.phase),Some(EVO_WAIT_CYCLE_MON),"pending={:?} menu={} learns={:?}",g.pending_evolutions,g.menu.is_some(),g.pending_learns);
            g.vars.set("VAR_RESULT",12345);
            idle_frames(&mut g,1);
            if flag && magic==0x6258 && raw==0xB9 {
                assert!(!g.evolution_scene.as_ref().unwrap().cancelled);
                drain_evolutions(&mut g);
                assert_eq!(g.party[0].species,"CROBAT");
                assert!(g.dex_caught.iter().any(|s|s=="CROBAT"));
            } else {
                let e=g.evolution_scene.as_ref().unwrap();
                assert!(e.cancelled && e.dex_locked);assert_eq!(e.phase,EVO_CANCEL);
                for _ in 0..1000 {
                    let e=g.evolution_scene.as_ref().unwrap();
                    assert_eq!(g.vars.get("VAR_RESULT"),12345);
                    assert_eq!(g.party[0].species,"GOLBAT");
                    if e.phase==EVO_CANCEL_TEXT && e.typed>=e.total_frames() {break;}
                    idle_frames(&mut g,1);
                }
                assert_eq!(g.evolution_scene.as_ref().unwrap().text,"……?");
                assert!(!g.dex_caught.iter().any(|s|s=="CROBAT"));
                assert_eq!(g.game_stats.get("GAME_STAT_EVOLVED_POKEMON"),0);
                drain_evolutions(&mut g);assert_eq!(g.party[0].species,"GOLBAT");
            }
            assert_eq!(g.vars.get("VAR_RESULT"),1);assert!(g.battle_evolution_return.is_none());
        }
    }

    #[test]
    fn evolution_dex_gate_checks_target_even_for_forced_scenes() {
        for (from,to,force,blocked) in [("GLOOM","BELLOSSOM",true,true),
            ("PICHU","PIKACHU",false,false),("BULBASAUR","IVYSAUR",false,false)] {
            let mut g=game_on("Route1",10,6);
            g.party=vec![firered_data::Mon::new(&g.pokedex,from,21,&["TACKLE"])];
            let mut e=EvolutionScene::new(0,from.into(),to.into(),force,None,None);
            e.phase=EVO_WAIT_CYCLE_MON;e.anim.start_cycle();e.anim.run_tasks();
            g.evolution_scene=Some(Box::new(e));idle_frames(&mut g,1);
            assert_eq!(g.evolution_scene.as_ref().unwrap().dex_locked,blocked);
            assert_eq!(g.evolution_scene.as_ref().unwrap().cancelled,blocked);
            drain_evolutions(&mut g);
            assert_eq!(g.party[0].species,if blocked {from} else {to});
        }
    }

    #[test]
    fn cancelled_nincada_battle_evolution_never_creates_shedinja() {
        let mut g=game_on("Route1",10,6);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");g.vars.set("VAR_NATIONAL_DEX",0x6258);g.national_dex_magic=0xB9;
        let gr=firered_data::Growth::load();
        let mut mon=firered_data::Mon::new(&g.pokedex,"NINCADA",19,&["SCRATCH"]);
        mon.exp=gr.exp_for_level("NINCADA",20)-1;g.party=vec![mon];
        g.start_wild_battle("RATTATA",2);g.battle.as_mut().unwrap().enemy.hp=1;
        choose_move(&mut g,0);run_battle_to_completion(&mut g);
        assert_eq!(g.party.len(),1);assert!(g.battle_evolution_return.is_some());
        dismiss_learn_prompt(&mut g);
        for _ in 0..5000 {
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_WAIT_CYCLE_MON) {break;}
            idle_frames(&mut g,1);
        }
        assert_eq!(g.evolution_scene.as_ref().unwrap().phase,EVO_WAIT_CYCLE_MON);
        g.vars.set("VAR_RESULT",12345);
        let before=g.sfx.total();
        let mut chord=InputState::new();chord.press(GbButton::B);chord.press(GbButton::A);
        g.update(&chord);
        assert_eq!(g.evolution_scene.as_ref().unwrap().phase,EVO_WAIT_CYCLE_MON,"B+A is not B alone");
        press(&mut g,GbButton::B);
        assert_eq!(g.evolution_scene.as_ref().unwrap().phase,EVO_CANCEL);
        let cancel_frame=g.sfx.frame();
        assert!(g.battle_evolution_return.is_some());assert_eq!(g.vars.get("VAR_RESULT"),12345);
        for _ in 0..1000 {
            let e=g.evolution_scene.as_ref().unwrap();
            assert!(e.cancelled);assert_eq!(g.party[0].species,"NINCADA");assert_eq!(g.party.len(),1);
            assert_eq!(g.vars.get("VAR_RESULT"),12345,"cancel holds the saved battle result");
            if e.phase==EVO_CANCEL_TEXT && e.typed>=e.total_frames() {break;}
            idle_frames(&mut g,1);
        }
        let e=g.evolution_scene.as_ref().unwrap();
        assert_eq!(e.phase,EVO_CANCEL_TEXT);assert_eq!(e.text,"Huh? NINCADA\nstopped evolving!");
        assert!(e.anim.cycle.done && e.anim.cycle.pre_visible && !e.anim.cycle.post_visible);
        assert!(!e.anim.bg.palette_task);assert!(g.sfx.music_paused());
        let after:Vec<_>=g.sfx.recent().iter().filter(|e|e.frame>cancel_frame).collect();
        assert!(g.sfx.total()>before);
        assert!(after.iter().any(|e|e.source==crate::sfx::SfxSource::Cry && e.id==firered_data::cries::cry("NINCADA").unwrap().cry_id && e.cry_mode==Some("normal")));
        idle_frames(&mut g,20);
        assert_eq!(g.evolution_scene.as_ref().unwrap().phase,EVO_CANCEL_TEXT,"wait for fresh confirmation");
        press(&mut g,GbButton::A);
        assert_eq!(g.evolution_scene.as_ref().unwrap().phase,EVO_END);
        assert_eq!(g.vars.get("VAR_RESULT"),12345,"end fade still owns the battle");
        drain_evolutions(&mut g);
        assert_eq!(g.party[0].species,"NINCADA");assert_eq!(g.party[0].level,20);
        assert_eq!(g.party.len(),1);assert!(!g.dex_caught.iter().any(|s|s=="SHEDINJA"));
        assert_eq!(g.vars.get("VAR_RESULT"),1);assert!(g.battle_evolution_return.is_none());
        let map_music=g.special_map_music_id().unwrap();
        assert_eq!(g.sfx.current_bgm(),Some(map_music));
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==map_music
            && e.source==crate::sfx::SfxSource::PlayBgm).count(),1,
            "cancel restores map music once, saved Return does not replay it");
    }

    /// M822: an evolution owed by a level-up plays its own scene *after* the
    /// battle (`gLeveledUpInBattle` → `TryEvolvePokemon`,
    /// src/battle_main.c:3861-3903) instead of a silent species swap — the
    /// field waits on the scene, and the species flips only when it confirms.
    #[test]
    fn battle_level_up_evolution_plays_after_the_fight() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        // CHARMANDER evolves at 16; park it one exp point below 17.
        let mut mon =
            firered_data::Mon::new(&g.pokedex, "CHARMANDER", 16, &["SCRATCH"]);
        mon.exp = gr.exp_for_level("CHARMANDER", 17) - 1;
        g.party[0] = mon;
        g.grant_exp_from_foes(&[("RATTATA".into(), 20, vec![0usize])], false);
        assert_eq!(g.party[0].level, 17, "the level came through");
        assert_eq!(g.party[0].species, "CHARMANDER", "not evolved in place");
        assert_eq!(
            g.pending_evolutions,
            vec![(0usize, "CHARMANDER".into(), "CHARMELEON".into())],
            "the battle banked the evolution"
        );
        // The field hands the frame over on the next update.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert!(g.evolution_scene.is_some(), "the scene took the field");
        assert_eq!(g.party[0].species, "CHARMANDER", "still the old form");
        assert!(
            g.pending_evolutions.is_empty(),
            "the bit is spent when the scene starts"
        );
        let page = finish_evolution(&mut g);
        assert_eq!(g.party[0].species, "CHARMELEON", "the scene did the swap");
        assert!(g.dex_caught.iter().any(|s| s == "CHARMELEON"), "dex logs it");
        // The line lives on the scene's closing page now
        // (`gText_CongratsPkmnEvolved`), not in the field's notice banner:
        // `{STR_VAR_1}` is the nickname and `{STR_VAR_2}` the new species.
        assert_eq!(
            page,
            "Congratulations! Your CHARMANDER\nevolved into CHARMELEON!",
            "the page's own line"
        );
        assert!(
            !g.notice
                .as_deref()
                .unwrap_or("")
                .contains("Congratulations"),
            "the congrats line is the scene's own page, not the banner: {:?}",
            g.notice
        );
    }

    /// The closing page's own shape (M863): the scene does not hand the field
    /// back on the confirm — `EVOSTATE_SET_MON_EVOLVED` prints
    /// `gText_CongratsPkmnEvolved` over the battle screen the scene restores
    /// (the PLAIN terrain, :241; the new form's front picture at the sprite's
    /// own (120, 64), :286; the message box) and holds it on the printer's
    /// waiting cursor (`\p`, battle_message.c:1275) until an A answers it.
    #[test]
    fn evolution_scene_ends_on_the_congrats_page() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 15, &["SCRATCH"]);
        // One point below the level-16 evolution.
        mon.exp = gr.exp_for_level("CHARMANDER", 16) - 1;
        g.party[0] = mon;
        g.bag.add("RARE_CANDY", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "RARE_CANDY").unwrap();
        let _ = g.use_bag_item_on_lead(idx);
        assert!(g.evolution_scene.is_some(), "the candy opens the scene");
        // The scene runs its own chain: the pre-text page, the fade-up, the
        // intro line, the two cries, the dip to black, the spinner's sparkle
        // chain and the silhouette cycle, the flash, the restore — and only
        // then `EVOSTATE_SET_MON_EVOLVED`, which is where the swap happens.
        let idle = InputState::new();
        for _ in 0..8000 {
            g.sfx.frame_tick();
            let phase = g.evolution_scene.as_ref().map(|s| s.phase).unwrap_or(99);
            if phase == EVO_SET_MON_EVOLVED && g.evolution_scene.as_ref().unwrap().t >= 1 {
                break;
            }
            g.tick_evolution(&idle);
        }
        assert_eq!(g.party[0].species, "CHARMELEON", "the page's own tick did the swap");
        {
            let scene = g.evolution_scene.as_ref().expect("the page holds the scene");
            assert_eq!(scene.phase, EVO_SET_MON_EVOLVED, "the closing page");
            assert_eq!(
                scene.congrats,
                "Congratulations! Your CHARMANDER\nevolved into CHARMELEON!"
            );
        }
        // The printer's beat is the **battle box's** (M907): the window fill
        // lands on the message's own frame, the first glyph a frame later, one
        // glyph every four frames after that — and the `\n` after
        // "... Your CHARMANDER" (thirty-two glyphs) charges `per - 1` = 3.
        // Glyph 32 lands on 1 + 31 * 4 = 125, the `\n`'s slot three frames on
        // (128), the second line's first glyph on 132 and the last on 228.
        {
            let scene = g.evolution_scene.as_mut().unwrap();
            // The arming the text-set site does (`type_acc` a frame short of
            // `per`), re-applied after the drive above.
            scene.typed = 0;
            // Past the swap's own `t == 1` (which re-arms the beat itself), so
            // the loop below counts the beat's frames from here.
            scene.t = 5;
            scene.revealed = 0;
            scene.type_acc = CONGRATS_FRAMES_PER_CHAR - 1;
            scene.break_wait = 0;
        }
        let mut seen = Vec::new();
        for frame in 1..=400u32 {
            g.sfx.frame_tick();
            let before = g.evolution_scene.as_ref().map(|s| s.congrats_revealed()).unwrap_or(0);
            g.tick_evolution(&idle);
            let after = g.evolution_scene.as_ref().map(|s| s.congrats_revealed()).unwrap_or(0);
            if after != before {
                seen.push((frame, after));
            }
        }
        let glyphs: Vec<(u32, usize)> = seen.into_iter().filter(|(_, n)| *n > 0).collect();
        assert_eq!(
            &glyphs[..3],
            &[(1, 1), (5, 2), (9, 3)],
            "the first glyph a frame after the fill, then four frames apart"
        );
        assert_eq!(glyphs[31], (125, 32), "the first line's last glyph");
        assert_eq!(
            glyphs[32],
            (132, 33),
            "the `\n` slot waits `per - 1` = 3 frames before the second line"
        );
        assert_eq!(glyphs[56], (228, 57), "the last glyph, and the cap");
        let cap = g.evolution_scene.as_ref().unwrap().total_frames();
        assert_eq!(
            g.evolution_scene.as_ref().unwrap().typed,
            cap,
            "the cap is the line's own length"
        );
        // The waiting cursor comes up eight frames after the line is out.
        g.evolution_scene.as_mut().unwrap().t = 228;
        assert!(
            !g.evolution_scene.as_ref().unwrap().congrats_waiting(),
            "the printer's own delay still runs"
        );
        g.evolution_scene.as_mut().unwrap().t = 236;
        assert!(g.evolution_scene.as_ref().unwrap().congrats_waiting());
        // The line itself is what the cap draws.
        {
            let scene = g.evolution_scene.as_mut().unwrap();
            scene.typed = 228;
            scene.revealed = 57;
        }
        assert_eq!(
            g.evolution_scene.as_ref().unwrap().congrats_shown(),
            "Congratulations! Your CHARMANDER\nevolved into CHARMELEON!"
        );
        // A press *before* the printer parks does not page it away.
        init_keys();
        let mut early = InputState::new();
        early.begin_frame();
        early.press(GbButton::A);
        read_keys(&early);
        g.evolution_scene.as_mut().unwrap().t = 10;
        g.tick_evolution(&early);
        assert!(g.evolution_scene.is_some(), "still printing");
        // The page itself draws the ROM's battle screen: the plain terrain
        // underneath, the box's own art over it.
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        {
            let scene = g.evolution_scene.as_ref().unwrap();
            g.draw_evolution(&mut fb, scene);
        }
        let px = |x: usize, y: usize| {
            let i = (y * SCREEN_W as usize + x) * 4;
            (fb.data[i], fb.data[i + 1], fb.data[i + 2])
        };
        let terrain = firered_data::battle_bg::evolution_terrain();
        let at = |buf: &[u8], x: usize, y: usize| {
            let i = (y * 240 + x) * 4;
            (buf[i], buf[i + 1], buf[i + 2])
        };
        assert_eq!(
            px(0, 0),
            at(terrain, 0, 0),
            "the scene's own BG3 view (scroll 256) is the backdrop"
        );
        // …and it is *not* the battle view of the same terrain: the platform
        // the battle shows sits on the map's first screen block, which the
        // scene's 256-px scroll walks past (M863's finding). (200, 60) is
        // inside the platform.
        let battle_view = firered_data::BattleTerrain::Plain.image().unwrap();
        let battle_px = battle_view.view_pixel(200, 60);
        assert_eq!(px(200, 60), at(terrain, 200, 60), "the page's own pixel");
        assert_ne!(
            px(200, 60),
            (battle_px[0], battle_px[1], battle_px[2]),
            "the scene scrolls past the battle's own view"
        );
        let fill = firered_data::battle_bg::textbox_color(15);
        assert_eq!(
            px(120, 130),
            (fill[0], fill[1], fill[2]),
            "the message box's own fill sits over it"
        );
        // The page's own A pages it away and the field comes back.
        let mut done = InputState::new();
        for _ in 0..400 {
            if g.evolution_scene.is_none() {
                break;
            }
            g.evolution_scene.as_mut().unwrap().t = 300;
            init_keys();
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            read_keys(&input);
            g.tick_evolution(&input);
        }
        assert!(g.evolution_scene.is_none(), "the page hands the field back");
    }

    /// The scene's own audio gates, frame for frame (M878): the intro cry's
    /// gate holds 43 frames, `MUS_EVOLUTION_INTRO`'s SE 73, and the
    /// post-evolution cry 43 again.  The gate itself is what the ROM reads
    /// (`IsCryFinished()` / `IsSEPlaying()`, holding past the samples through
    /// the last note's release); the lengths are the live machine's own spans
    /// (docs/regression-m878: the ROM's state 14→15 is 43 frames, and the
    /// intro's two spans are what the port's `EVO_CRY_RELEASE` /
    /// `EVO_SE_RELEASE` were calibrated against).
    #[test]
    fn evolution_audio_gates_hold_the_roms_lengths() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 15, &["SCRATCH"]);
        mon.exp = gr.exp_for_level("CHARMANDER", 16) - 1;
        g.party[0] = mon;
        g.bag.add("RARE_CANDY", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "RARE_CANDY").unwrap();
        let _ = g.use_bag_item_on_lead(idx);
        assert!(g.evolution_scene.is_some(), "the candy opens the scene");
        let idle = InputState::new();
        let mut started: std::collections::HashMap<u8, u32> = std::collections::HashMap::new();
        for f in 0..4000 {
            let Some(scene) = g.evolution_scene.as_ref() else { break };
            started.entry(scene.phase).or_insert(f);
            if started.contains_key(&EVO_SET_MON_EVOLVED) {
                break;
            }
            g.sfx.frame_tick();
            g.tick_evolution(&idle);
        }
        let span = |a: u8, b: u8| started[&b] - started[&a];
        assert_eq!(span(EVO_INTRO_MON_ANIM, EVO_INTRO_SOUND), 43, "the intro cry");
        assert_eq!(span(EVO_INTRO_SOUND, EVO_START_MUSIC), 73, "the jingle");
        assert_eq!(span(EVO_EVO_MON_ANIM, EVO_SET_MON_EVOLVED), 43, "the new cry");
        // The silhouette cycle's own task (`CycleEvolutionMonSprite`) is 407
        // ticks: sixty half-cycles of `ceil(240 / speed)` for the speeds
        // 10..128, plus the init and the kill frame — the ROM's own length.
        let cycle = span(EVO_CYCLE_MON, EVO_SPARKLE_CIRCLE);
        assert!(
            (407..=410).contains(&cycle),
            "the cycle's own length plus the 3-frame poll: {cycle}"
        );
    }

    /// Dump the evolution cutscene frame by frame for the ROM comparison
    /// (`M864`): `cargo test -p firered-app -- --ignored evolution_anim_frame_dump`
    /// writes `port_%04u.rgba` plus a log of the states — into
    /// `$EVOLUTION_DUMP_DIR` when a driver sets one (`scripts/evolution_compare.py`
    /// gives the comparison its own directory), repo tmp/m864 otherwise.
    #[test]
    #[ignore]
    fn evolution_anim_frame_dump() {
        use dotzuki_engine::render_config::RenderConfig;
        let dir = std::env::var_os("EVOLUTION_DUMP_DIR").map(std::path::PathBuf::from)
            .unwrap_or_else(|| crate::regression_scratch_dir().join("m864"));
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 15, &["SCRATCH"]);
        mon.exp = gr.exp_for_level("CHARMANDER", 16) - 1;
        g.party[0] = mon;
        g.bag.add("RARE_CANDY", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "RARE_CANDY").unwrap();
        let _ = g.use_bag_item_on_lead(idx);
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        let idle = InputState::new();
        let mut log = String::new();
        for f in 0..2600usize {
            let Some(scene) = g.evolution_scene.as_ref() else { break };
            let (phase, t, typed) = (scene.phase, scene.t, scene.typed);
            let (cycle_pre, cycle_post, cycle_done) =
                (scene.anim.cycle.pre_scale, scene.anim.cycle.post_scale, scene.anim.cycle.done);
            let sparkles = scene.anim.sparkles.len();
            let spray_t = scene.anim.spray.t;
            fb.clear(Rgba::rgb(0, 0, 0));
            {
                let scene = g.evolution_scene.as_ref().unwrap();
                g.draw_evolution(&mut fb, scene);
            }
            // The frame dumps are ~150 KB each; a run that only wants the
            // state log (`EVOLUTION_DUMP_RGBA=0`) skips them (M878).
            if std::env::var("EVOLUTION_DUMP_RGBA").as_deref() != Ok("0") {
                std::fs::write(dir.join(format!("port_{f:04}.rgba")), &fb.data).unwrap();
            }
            if f == 708 {
                let count = |fb: &FrameBuffer| {
                    fb.data
                        .chunks(4)
                        .filter(|p| p[0] > 230 && p[1] > 230 && p[2] > 230)
                        .count()
                };
                let sc = g.evolution_scene.as_ref().unwrap();
                let mut t2 = FrameBuffer::new(
                    RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                    Rgba::rgb(0, 0, 0),
                );
                g.draw_evolution_terrain(&mut t2, sc);
                eprintln!("DBG terrain {}", count(&t2));
                sc.anim.bg.draw(&mut t2);
                eprintln!("DBG +bg {}", count(&t2));
                sc.anim.draw_sparkles(&mut t2);
                eprintln!("DBG +sparkles {}", count(&t2));
                if let Some(icon) = firered_data::icons::IconDb::shared().front_for(&sc.from, 0) {
                    crate::evolution::draw_silhouette(&mut t2, &icon, 88, 32, 0x100);
                }
                eprintln!("DBG +silhouette(pre) {}", count(&t2));
                if let Some(icon) = firered_data::icons::IconDb::shared().front_for(&sc.to, 0) {
                    crate::evolution::draw_silhouette(&mut t2, &icon, 88, 32, 4096);
                }
                eprintln!("DBG +silhouette(post) {}", count(&t2));
                g.draw_evolution_box(&mut t2, sc);
                eprintln!("DBG +box {}", count(&t2));
            }
            let white = fb
                .data
                .chunks(4)
                .filter(|p| p[0] > 230 && p[1] > 230 && p[2] > 230)
                .count();
            let (pre_m, post_m) = match g.evolution_scene.as_ref() {
                Some(sc) => (sc.anim.cycle.pre_matrix(), sc.anim.cycle.post_matrix()),
                None => (0, 0),
            };
            // M878: the moving background's own clock (the ROM's per-frame
            // `M863_BG_TRACE` reads the same quantities off the live machine).
            let bg = match g.evolution_scene.as_ref() {
                Some(sc) => {
                    let b = &sc.anim.bg;
                    format!(
                        "bg=(angle={},oa={},st={},ct={},ps={},nc={},cs={},paused={},task={},\
                         ix={},iy={},ox={},oy={},p3={:04X},p6={:04X},p9={:04X})",
                        b.angle,
                        b.outer_angle,
                        b.start_timer,
                        b.cycle_timer,
                        b.pal_stage,
                        b.num_cycles,
                        b.control_stage,
                        b.paused as u8,
                        b.palette_task as u8,
                        b.inner.0,
                        b.inner.1,
                        b.outer.0,
                        b.outer.1,
                        b.palette[3],
                        b.palette[6],
                        b.palette[9]
                    )
                }
                None => "bg=none".to_string(),
            };
            log.push_str(&format!(
                "{f} phase={phase} t={t} typed={typed} cycle=({cycle_pre},{cycle_post},{cycle_done}) sparkles={sparkles} spray={spray_t} white={white} m=({pre_m},{post_m}) {bg}\n"
            ));
            // The scene runs itself; the closing page wants a press.
            g.sfx.frame_tick();
            if g.evolution_scene.as_ref().map(|s| s.congrats_waiting()).unwrap_or(false) {
                init_keys();
                let mut input = InputState::new();
                input.begin_frame();
                input.press(GbButton::A);
                read_keys(&input);
                g.tick_evolution(&input);
            } else {
                g.tick_evolution(&idle);
            }
        }
        std::fs::write(dir.join("port.log"), log).unwrap();
        eprintln!("dumped the scene's frames to {}", dir.display());
    }

    /// Dump the evolution scene's closing page for the ROM comparison
    /// (`M863`): `cargo test -p firered-app -- --ignored evolution_congrats_frame_dump`
    /// writes raw RGBA frames to repo tmp/m863 alongside the page's own beats.
    #[test]
    #[ignore]
    fn evolution_congrats_frame_dump() {
        use dotzuki_engine::render_config::RenderConfig;
        let dir = crate::regression_scratch_dir().join("m863");
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 15, &["SCRATCH"]);
        mon.exp = gr.exp_for_level("CHARMANDER", 16) - 1;
        g.party[0] = mon;
        g.bag.add("RARE_CANDY", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "RARE_CANDY").unwrap();
        let _ = g.use_bag_item_on_lead(idx);
        let idle = InputState::new();
        for _ in 0..300 {
            let phase = g.evolution_scene.as_ref().map(|s| s.phase).unwrap_or(9);
            if phase == 2 {
                break;
            }
            if phase == 1 {
                init_keys();
                let mut input = InputState::new();
                input.begin_frame();
                input.press(GbButton::A);
                read_keys(&input);
                g.tick_evolution(&input);
                continue;
            }
            g.tick_evolution(&idle);
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        let mut log = String::new();
        // The page's own beats: the printer's start, the line's end, the
        // waiting cursor's four phases (nine frames apart).
        for t in [0u32, 40, 160, 228, 236, 245, 254, 263, 272, 300] {
            {
                let scene = g.evolution_scene.as_mut().unwrap();
                scene.t = t;
            }
            let scene = g.evolution_scene.as_ref().unwrap();
            fb.clear(Rgba::rgb(0, 0, 0));
            g.draw_evolution(&mut fb, scene);
            std::fs::write(dir.join(format!("port_congrats_{t:03}.rgba")), &fb.data).unwrap();
            log.push_str(&format!(
                "t={t} waiting={} shown={:?}\n",
                scene.congrats_waiting(),
                scene.congrats_shown()
            ));
        }
        std::fs::write(dir.join("port_congrats.log"), log).unwrap();
        // …and the two pages the port *does not* model, so the notes can carry
        // their own numbers: the pre-text page (the ROM's "What? …is evolving!"
        // over the terrain) and the spin (the ROM's moving background and
        // sparkles).
        for (phase, t) in [(0u8, 100u32), (1, 100), (1, 300)] {
            let scene = g.evolution_scene.as_mut().unwrap();
            scene.phase = phase;
            scene.t = t;
            let scene = g.evolution_scene.as_ref().unwrap();
            fb.clear(Rgba::rgb(0, 0, 0));
            g.draw_evolution(&mut fb, scene);
            std::fs::write(dir.join(format!("port_phase{phase}_t{t:03}.rgba")), &fb.data).unwrap();
        }
        eprintln!("dumped the closing page's frames to {}", dir.display());
    }

    /// …and `0x81` really is the cancelable kind: a B press after the window
    /// opens leaves the old form (`EvolutionScene(..., 0x81, i)` — `canStopEvo`
    /// is nonzero, and the check only fires inside
    /// `EVOSTATE_WAIT_CYCLE_MON_SPRITE`, src/evolution_scene.c:655-667).
    #[test]
    fn battle_level_up_evolution_can_be_stopped() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon =
            firered_data::Mon::new(&g.pokedex, "CHARMANDER", 16, &["SCRATCH"]);
        mon.exp = gr.exp_for_level("CHARMANDER", 17) - 1;
        g.party[0] = mon;
        g.grant_exp_from_foes(&[("RATTATA".into(), 20, vec![0usize])], false);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        let scene = g.evolution_scene.as_ref().expect("the scene started");
        assert!(!scene.force, "a level-up evolution is the stopable kind");
        // The scene runs the intro and the spin out; the cancel window is
        // `EVOSTATE_WAIT_CYCLE_MON_SPRITE`, while the silhouette cycle's task
        // is still alive (src/evolution_scene.c:652-662).
        let idle_input = InputState::new();
        for _ in 0..4000 {
            g.sfx.frame_tick();
            let phase = g.evolution_scene.as_ref().map(|s| s.phase).unwrap_or(9);
            if phase == EVO_WAIT_CYCLE_MON && !g.evolution_scene.as_ref().unwrap().anim.cycle.done {
                break;
            }
            g.tick_evolution(&idle_input);
        }
        assert!(g.evolution_scene.is_some(), "still spinning");
        init_keys();
        input.begin_frame();
        input.press(GbButton::B);
        read_keys(&input);
        g.tick_evolution(&input);
        assert_eq!(g.evolution_scene.as_ref().unwrap().phase,EVO_CANCEL,"cancel stays in the scene");
        drain_evolutions(&mut g);
        assert!(g.evolution_scene.is_none(), "the cancellation scene ended");
        assert_eq!(g.party[0].species, "CHARMANDER", "the form stayed");
        assert!(g.pending_evolutions.is_empty(), "the bit was spent");
        assert!(!g.notice.as_deref().unwrap_or("").contains("stopped evolving"),"no field cancellation notice");
    }

    /// M823: the evolution scene's own learn step
    /// (`MonTryLearningNewMove(mon, TRUE)`, src/evolution_scene.c:781-831) —
    /// with the species already flipped, the *new* species' table is consulted
    /// at the level the mon has, which is where a Caterpie-turned-Metapod
    /// picks up HARDEN (Caterpie's own L7 row is empty).
    #[test]
    fn evolution_scene_teaches_the_new_species_move() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CATERPIE",
            6,
            &["TACKLE", "STRING_SHOT"],
        );
        mon.exp = gr.exp_for_level("CATERPIE", 7) - 1;
        g.party[0] = mon;
        g.grant_exp_from_foes(&[("RATTATA".into(), 20, vec![0usize])], false);
        assert_eq!(g.party[0].level, 7, "the level came through");
        assert!(
            !g.party[0].moves.iter().any(|(n, _)| n == "HARDEN"),
            "Caterpie's own row has nothing at 7"
        );
        assert_eq!(
            g.pending_evolutions,
            vec![(0usize, "CATERPIE".into(), "METAPOD".into())]
        );
        drain_evolutions(&mut g);
        assert_eq!(g.party[0].species, "METAPOD");
        assert!(
            g.party[0].moves.iter().any(|(n, _)| n == "HARDEN"),
            "the scene taught the new species' L7 move: {:?}",
            g.party[0].moves
        );
        assert!(g.notice.is_none(), "evolution owns the learned-move page");
        g.enter_map("PalletTown_PlayersHouse_1F", 4, 8);
        g.update(&InputState::new());
        assert!(g.notice.is_none(), "returning to the field must not publish another learn banner");
        // The scene's own stat ride-along (evolution_scene.c:784).
        assert_eq!(g.game_stats.get("GAME_STAT_EVOLVED_POKEMON"), 1);
        // A full moveset instead: the move waits on the queue and the ask is
        // the summary's own `PSS_MODE_SELECT_MOVE` page.
        let mut g2 = game_on("Route1", 10, 6);
        let mut full = firered_data::Mon::new(
            &g2.pokedex,
            "CATERPIE",
            6,
            &["TACKLE", "STRING_SHOT", "SNORE", "SWIFT"],
        );
        full.exp = gr.exp_for_level("CATERPIE", 7) - 1;
        g2.party[0] = full;
        g2.grant_exp_from_foes(&[("RATTATA".into(), 20, vec![0usize])], false);
        drive_evolution_to_move_summary(&mut g2);
        assert_eq!(g2.party[0].species, "METAPOD");
        assert_eq!(
            g2.pending_learns,
            vec![(0usize, "HARDEN".to_string())],
            "the scene's learn ask queued"
        );
        let m = g2.menu.as_ref().expect("the summary page is up");
        assert_eq!(m.move_select.as_ref().map(|s| s.name.as_str()), Some("HARDEN"));
        assert!(g2.party[0].moves.iter().all(|(n, _)| n != "HARDEN"), "not placed yet");
        // …and it resolves like any other learn ask: A takes slot 0.
        press(&mut g2, GbButton::A);
        assert_eq!(g2.party[0].moves[0].0, "HARDEN", "the pick replaced slot 0");
        assert_eq!(g2.pending_learns.len(),1,"success text still owns the queue");
        assert!(g2.menu.is_none(), "the summary closed");
        assert!(g2.evolution_scene.is_some(),"summary returns to evolution, not field");
        drain_evolutions(&mut g2);
    }

    /// …and the A that confirms the scene must not *also* answer the ask the
    /// scene opens (M823): the ROM's prompt waits for a fresh press, so the
    /// port's screen swallows the frame it goes up on — otherwise a player
    /// mashing A watches the incoming move eat slot 0 unasked.
    #[test]
    fn evolution_learn_prompts_retry_and_confirm_summary_cancellation() {
        fn wait_text(g:&mut FireRedGame) {
            for _ in 0..1000 {
                let e=g.evolution_scene.as_ref().unwrap();
                if e.typed>=e.total_frames() {idle_frames(g,1);return;}
                idle_frames(g,1);
            }
            panic!("learn text never finished");
        }
        let mut g=game_on("Route1",10,6);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"METAPOD",7,
            &["TACKLE","STRING_SHOT","SNORE","SWIFT"])];
        g.pending_learns=vec![(0,"HARDEN".into())];
        let mut ev=EvolutionScene::new(0,"CATERPIE".into(),"METAPOD".into(),false,None,None);
        ev.phase=EVO_LEARN_MOVES;ev.t=2;
        g.begin_evolution_learn_page(&mut ev,EvolutionLearnStage::Intro1);
        g.evolution_scene=Some(Box::new(ev));
        let original=g.party[0].moves.clone();let tile=g.actor.tile();
        press(&mut g,GbButton::A);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Intro1,
            "printing cannot be skipped by an early confirmation");
        wait_text(&mut g);press(&mut g,GbButton::A);
        assert_eq!(g.evolution_scene.as_ref().unwrap().text,"But, METAPOD can't learn\nmore than four moves.");
        wait_text(&mut g);press(&mut g,GbButton::A);wait_text(&mut g);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::DeleteChoice);
        assert!(g.menu.is_none(),"Summary requires the delete YES choice");
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::StopText);
        for _ in 0..32 {idle_frames(&mut g,1);assert_eq!(g.evolution_scene.as_ref().unwrap().revealed,0);}
        wait_text(&mut g);
        let mut both=InputState::new();both.begin_frame();both.press(GbButton::A);both.press(GbButton::B);
        g.update(&both); // native's later B branch overrides YES
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Intro1);
        assert_eq!(g.pending_learns.len(),1,"continue learning preserves the ask");
        drive_evolution_to_move_summary(&mut g);
        press(&mut g,GbButton::B);
        assert!(g.menu.is_none());assert_eq!(g.pending_learns.len(),1,"Summary B asks stop, not drop move");
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::StopText);
        wait_text(&mut g);press(&mut g,GbButton::A);
        assert_eq!(g.evolution_scene.as_ref().unwrap().text,"METAPOD did not learn\nHARDEN.");
        assert_eq!(g.pending_learns.len(),1,"acknowledge cancellation text before the next move");
        wait_text(&mut g);press(&mut g,GbButton::A);
        assert!(g.pending_learns.is_empty());assert_eq!(g.party[0].moves,original);
        assert_eq!(g.actor.tile(),tile);assert!(g.evolution_scene.is_some());
        drain_evolutions(&mut g);
    }

    #[test]
    fn summary_move_refresh_keeps_old_pane_and_ignores_two_callbacks_of_input() {
        let mut g=game_on("Route1",10,6);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"METAPOD",7,&["CUT","TACKLE","SNORE","SWIFT"])];
        g.pending_learns=vec![(0,"HARDEN".into())];
        let mut e=EvolutionScene::new(0,"CATERPIE".into(),"METAPOD".into(),false,None,None);
        e.phase=EVO_LEARN_MOVES;e.t=2;e.learn_stage=EvolutionLearnStage::Summary;
        g.evolution_scene=Some(Box::new(e));g.announce_learn_ask(0,"HARDEN".into());g.menu.as_mut().unwrap().swallow_input=0;
        g.menu.as_mut().unwrap().begin_move_selection(true);
        let original=g.party[0].moves.clone();
        let mut a=InputState::new();a.press(GbButton::A);g.update(&a);idle_frames(&mut g,1);
        assert_eq!(g.menu.as_ref().unwrap().summary_hm_warning,2);
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
        let pane=|fb:&FrameBuffer| {
            let mut out=Vec::new();for y in 56..160 {out.extend_from_slice(&fb.data[(y*240)*4..(y*240+120)*4]);}out
        };
        let mut warning=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut warning);
        let mut down=InputState::new();down.press(GbButton::Down);g.update(&down);
        assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,1);
        assert_eq!(g.menu.as_ref().unwrap().summary_selection_task.unwrap().phase,
            crate::summary_selection::Phase::Buffer);
        let mut moved=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut moved);
        assert_eq!(pane(&moved),pane(&warning),"cursor moves but warning remains on VRAM");
        let mut both=InputState::new();both.press(GbButton::A);both.press(GbButton::B);both.press(GbButton::Down);
        g.update(&both);
        assert_eq!(g.menu.as_ref().unwrap().summary_selection_task.unwrap().phase,
            crate::summary_selection::Phase::Upload);
        assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,1);
        assert_eq!(g.party[0].moves,original);assert_eq!(g.pending_learns.len(),1);
        g.draw(&mut moved);assert_eq!(pane(&moved),pane(&warning),"buffering does not commit the pane");
        g.update(&both);
        assert_eq!(g.menu.as_ref().unwrap().summary_selection_task.unwrap().phase,
            crate::summary_selection::Phase::Input);
        assert_eq!(g.menu.as_ref().unwrap().summary_detail_row,Some(1));
        assert_eq!(g.menu.as_ref().unwrap().summary_hm_warning,0);
        assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,1);
        assert_eq!(g.party[0].moves,original);g.draw(&mut moved);
        assert_ne!(pane(&moved),pane(&warning),"commit replaces HM warning with TACKLE details");
        // Controlled Summary-task NEW_A at this exact callback boundary.
        // This fixture owns task/loader timing; it does not claim a physical
        // tap after A was held throughout ignored callback phases. The same
        // fixed callback budget is retained; runtime integration tests cover
        // the physical history separately.
        let new_a = InputState::from_explicit_channels(
            a.raw_current(), input_keys_snapshot().held, GbButton::A.bit_mask());
        g.update_processed(&new_a);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::SummaryExitStart);
        drain_evolutions(&mut g);assert_eq!(g.party[0].moves[1].0,"HARDEN");
    }

    #[test]
    fn evolution_summary_transitions_hold_input_and_defer_the_move_write() {
        use EvolutionLearnStage::*;
        let mut g=game_on("Route1",10,6);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");g.vars.set("VAR_NATIONAL_DEX",0x6258);g.national_dex_magic=0xB9;
        let growth=firered_data::Growth::load();
        let mut mon=firered_data::Mon::new(&g.pokedex,"NINCADA",19,&["SCRATCH","TACKLE","SNORE","SWIFT"]);
        mon.exp=growth.exp_for_level("NINCADA",20)-1;g.party=vec![mon];
        g.start_wild_battle("RATTATA",2);g.battle.as_mut().unwrap().enemy.hp=1;
        choose_move(&mut g,0);run_battle_to_completion(&mut g);dismiss_learn_prompt(&mut g);
        for _ in 0..8000 {
            if g.evolution_scene.as_ref().is_some_and(|e|e.phase==EVO_LEARN_MOVES && e.learn_stage==DeleteChoice) {break;}
            if g.evolution_scene.as_ref().is_some_and(|e|e.phase==EVO_LEARN_MOVES) {drive_evolution_learn_frame(&mut g,true);}
            else if g.evolution_scene.as_ref().is_some_and(|e|e.phase==EVO_SET_MON_EVOLVED && e.congrats_waiting()) {press(&mut g,GbButton::A);}
            else {idle_frames(&mut g,1);}
        }
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,DeleteChoice);
        let original=g.party[0].moves.clone();g.vars.set("VAR_RESULT",12345);
        g.party[0].hp=1;g.party[0].status=Some(firered_data::StatusCondition::Burn);
        let entry_frame=g.sfx.frame();
        let mut confirm=InputState::new();confirm.press(GbButton::A);g.update(&confirm);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,SummaryFadeOut);
        assert!(g.menu.is_none());let mut loaders=0;let mut entry_stages=Vec::new();
        for _ in 0..300 {
            let e=g.evolution_scene.as_ref().unwrap();let stage=e.learn_stage;
            if stage==Summary {break;}
            if entry_stages.last()!=Some(&stage) {entry_stages.push(stage);}
            if stage==SummaryLoad {
                loaders+=1;
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                g.draw(&mut fb);assert!(fb.data.chunks_exact(4).all(|p|p[..3]==[0,0,0]),"loader holds black");
            }
            assert_eq!(g.party[0].moves,original);assert_eq!(g.vars.get("VAR_RESULT"),12345);
            assert!(g.battle_evolution_return.is_some());assert!(g.field_fade_in.is_none());
            let mut mash=InputState::new();mash.press(GbButton::A);mash.press(GbButton::Down);g.update(&mash);
        }
        assert_eq!(entry_stages,vec![SummaryFadeOut,SummaryLoad,SummaryFadeInStart,SummaryFadeIn]);
        assert_eq!(loaders,36,"17 setup steps plus 7 BG, 9 sprite and 3 buffer continuations");
        assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,0,"entry ignores Down");
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,Summary);
        assert_eq!(g.party[0].moves,original);
        assert!(g.sfx.recent().iter().any(|e|e.source==crate::sfx::SfxSource::Cry
            && e.id==firered_data::cries::cry("NINJASK").unwrap().cry_id && e.frame>entry_frame && e.cry_mode==Some("weak")));
        // Controlled Summary-task NEW_A at this exact callback boundary.
        // This fixture owns task/loader timing; it does not claim a physical
        // tap after A was held throughout ignored callback phases. The same
        // fixed callback budget is retained; runtime integration tests cover
        // the physical history separately.
        let new_a = InputState::from_explicit_channels(
            confirm.raw_current(), input_keys_snapshot().held, GbButton::A.bit_mask());
        g.update_processed(&new_a);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,SummaryExitStart);
        let mut return_stages=Vec::new();
        for _ in 0..300 {
            let stage=g.evolution_scene.as_ref().unwrap().learn_stage;
            if stage==Poof {break;}
            if return_stages.last()!=Some(&stage) {return_stages.push(stage);}
            assert_eq!(g.party[0].moves,original,"do not replace until restored evolution fade finishes");
            assert_eq!(g.pending_learns.len(),3);assert_eq!(g.vars.get("VAR_RESULT"),12345);
            let mut mash=InputState::new();mash.press(GbButton::B);mash.press(GbButton::Down);g.update(&mash);
        }
        assert_eq!(return_stages,vec![SummaryExitStart,SummaryExitFade,SummaryReturnLoad,SummaryReturnFade]);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,Poof);
        assert_eq!(g.party[0].moves[0].0,"DOUBLE_TEAM");assert_eq!(g.pending_learns.len(),3);
        assert_eq!(g.vars.get("VAR_RESULT"),12345);assert!(g.menu.is_none());
        drain_evolutions(&mut g);assert_eq!(g.party.len(),2);assert_eq!(g.vars.get("VAR_RESULT"),1);
    }

    #[test]
    fn evolution_summary_rejects_any_hm_in_place() {
        for hm in ["CUT","FLY","SURF","STRENGTH","FLASH","ROCK_SMASH","WATERFALL"] {
            let mut g=game_on("Route1",10,6);
            g.party=vec![firered_data::Mon::new(&g.pokedex,"METAPOD",7,
                &[hm,"TACKLE","SNORE","SWIFT"])];
            g.party.insert(0,firered_data::Mon::new(&g.pokedex,"PIKACHU",7,&["THUNDER_SHOCK"]));
            let lead=g.party[0].moves.clone();
            g.party[1].pp_ups=[3,2,1,0];g.party[1].moves[0].1=1;
            g.pending_learns=vec![(1,"HARDEN".into())];
            let mut ev=EvolutionScene::new(1,"CATERPIE".into(),"METAPOD".into(),false,None,None);
            ev.phase=EVO_LEARN_MOVES;ev.t=2;
            g.begin_evolution_learn_page(&mut ev,EvolutionLearnStage::Intro1);
            g.evolution_scene=Some(Box::new(ev));
            let original=g.party[1].moves.clone();let known=g.party[1].known_moves.clone();
            drive_evolution_to_move_summary(&mut g);
            assert_eq!(g.menu.as_ref().unwrap().party_cursor,1);
            assert!(!g.menu.as_ref().unwrap().summary_in_battle,
                "evolution owns its scene outside the live battle");
            press(&mut g,GbButton::A);
            assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Summary,"{hm}");
            assert_eq!(g.menu.as_ref().unwrap().summary_hm_warning,1);
            assert_eq!(g.party[1].moves,original);assert_eq!(g.party[1].pp_ups,[3,2,1,0]);
            assert_eq!(g.party[1].known_moves,known);assert_eq!(g.pending_learns.len(),1);
            assert_eq!(g.sfx.recent().back().unwrap().id,firered_data::sfx::SE_FAILURE);
            idle_frames(&mut g,1);
            assert_eq!(g.menu.as_ref().unwrap().summary_hm_warning,2);
            if hm=="CUT" {
                if let Ok(path)=std::env::var("FRLG_HM_WARNING_SCREENSHOT") {
                    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
                    g.draw(&mut fb);fb.save_png(std::path::Path::new(&path)).unwrap();
                }
            }
            press(&mut g,GbButton::Start);
            assert!(g.menu.as_ref().unwrap().move_select.is_some(),"START is not a select-mode exit");
            press(&mut g,GbButton::A);
            assert_eq!(g.menu.as_ref().unwrap().summary_hm_warning,1,"repeat HM remains blocked");
            idle_frames(&mut g,1);
            press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
            assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::Poof);
            assert_eq!(g.party[1].moves[0],original[0]);assert_eq!(g.party[1].moves[1].0,"HARDEN");
            assert_eq!(g.party[1].pp_ups,[3,0,1,0]);assert_eq!(g.pending_learns.len(),1);
            assert_eq!(g.party[0].moves,lead,"the lead is not the learning recipient");
            drain_evolutions(&mut g);
        }
    }

    #[test]
    fn evolution_dive_returns_from_summary_to_the_eight_hm_guard() {
        let mut g=game_on("Route1",10,6);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"METAPOD",7,
            &["DIVE","TACKLE","SNORE","SWIFT"])];
        g.party[0].pp_ups=[3,2,1,0];let original=g.party[0].moves.clone();
        g.pending_learns=vec![(0,"HARDEN".into())];
        let mut ev=EvolutionScene::new(0,"CATERPIE".into(),"METAPOD".into(),false,None,None);
        ev.phase=EVO_LEARN_MOVES;ev.t=2;g.begin_evolution_learn_page(&mut ev,EvolutionLearnStage::Intro1);
        g.evolution_scene=Some(Box::new(ev));drive_evolution_to_move_summary(&mut g);
        press(&mut g,GbButton::A);
        assert!(g.menu.is_none());assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::HmWarning);
        assert_eq!(g.party[0].moves,original);assert_eq!(g.party[0].pp_ups,[3,2,1,0]);
        for _ in 0..1000 {
            let e=g.evolution_scene.as_ref().unwrap();
            if e.typed>=e.total_frames() && g.sfx.se_busy_until().is_none() {break;}
            idle_frames(&mut g,1);
        }
        press(&mut g,GbButton::B);
        assert_eq!(g.evolution_scene.as_ref().unwrap().learn_stage,EvolutionLearnStage::RetrySummary);
        drive_evolution_to_move_summary(&mut g);
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(g.party[0].moves[1].0,"HARDEN");drain_evolutions(&mut g);
    }

    #[test]
    fn summary_hm_guard_allows_deleter_and_wraps_sparse_rows() {
        use crate::battle::{MovePurpose,MenuAction};
        for purpose in [MovePurpose::Learn,MovePurpose::Bag,MovePurpose::Forget] {
            let mut g=game_on("Route1",10,6);
            g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARMANDER",7,&["CUT","SCRATCH"])];
            g.menu=Some(crate::battle::StartMenu::new(g.text_speed,g.battle_anim));
            g.open_select_move_summary(0,"EMBER".into());
            g.menu.as_mut().unwrap().move_select.as_mut().unwrap().purpose=purpose;
            g.menu.as_mut().unwrap().begin_move_selection(false);
            let mut menu=g.menu.take().unwrap();
            let refs:Vec<_>=g.party.iter().collect();
            let mut update=|button| {
                let mut input=InputState::new();if let Some(button)=button {input.press(button);}
                menu.update(&input,&g.bag,&g.items,&g.dex_seen,&g.dex_caught,false,1,
                    &[false],&refs,None,false,&mut g.sfx);
                let mut request=menu.request.take();
                for _ in 0..1000 {
                    use crate::summary_selection::Phase;
                    let busy=menu.summary_selection_setup.is_some()
                        || menu.summary_selection_return.is_some()
                        || menu.summary_selection_task.as_ref().is_some_and(|task|
                            matches!(task.phase,Phase::FadeInStart|Phase::FadeInWait
                                |Phase::Buffer|Phase::Upload|Phase::AnswerLatch|Phase::FadeOutWait));
                    if !busy {break;}
                    menu.update(&InputState::new(),&g.bag,&g.items,&g.dex_seen,&g.dex_caught,false,1,
                        &[false],&refs,None,false,&mut g.sfx);
                    if let Some(answer)=menu.request.take() {
                        assert!(request.is_none(),"one outcome per SUMMARY return");
                        request=Some(answer);
                    }
                }
                request
            };
            assert!(update(None).is_none(),"entry fade/cry precede input");
            let request=update(Some(GbButton::A));
            if purpose==MovePurpose::Forget {
                assert!(matches!(request,Some(MenuAction::DeleteMovePick(Some(0)))));
            } else {
                assert!(request.is_none());assert!(update(None).is_none());
                assert!(update(Some(GbButton::Up)).is_none());
                assert!(update(Some(GbButton::Down)).is_none());
                // Sparse chooser wraps 0 -> fifth -> 0, then reaches slot 1.
                assert!(update(Some(GbButton::Down)).is_none());
                let request=update(Some(GbButton::A));
                assert!(match purpose {MovePurpose::Learn=>matches!(request,Some(MenuAction::LearnMove(0,1))),
                    MovePurpose::Bag=>matches!(request,Some(MenuAction::MoveChosen(0,1))),_=>false});
            }
        }
    }

    #[test]
    fn evolution_scene_learn_ask_ignores_the_confirming_press() {
        let mut g = game_on("Route1", 10, 6);
        let gr = firered_data::Growth::load();
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CATERPIE",
            6,
            &["TACKLE", "STRING_SHOT", "SNORE", "SWIFT"],
        );
        mon.exp = gr.exp_for_level("CATERPIE", 7) - 1;
        g.party[0] = mon;
        g.grant_exp_from_foes(&[("RATTATA".into(), 20, vec![0usize])], false);
        // Mash A from the moment the scene is up, like a player does. The
        // scene runs its own length (the intro, the moving background's
        // sparkle chain, the silhouette cycle, the flash and the two cries),
        // which is a good deal longer than the old two-page stand-in.
        let mut input = InputState::new();
        for _ in 0..4000 {
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_LEARN_MOVES)
                && g.menu.is_some() {break;}
        }
        assert_eq!(g.party[0].species, "METAPOD");
        assert!(
            g.party[0].moves.iter().all(|(n, _)| n != "HARDEN"),
            "the confirming A picked a slot: {:?}",
            g.party[0].moves
        );
        assert_eq!(
            g.pending_learns,
            vec![(0usize, "HARDEN".to_string())],
            "the ask is still waiting"
        );
    }

    /// A mid-battle capture registers the Pokédex (the caught check reads
    /// before finish() hands the mon to the party) and pays no exp.
    #[test]
    fn catching_registers_dex_and_skips_exp() {
        let mut g = game_on("Route1", 10, 6);
        g.player_female=true;
        let lead_exp = g.party[0].exp;
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            // The battle Bag/Reshow reloads the real enemy party record.
            // Prepare both writes that a completed status controller makes.
            b.enemy.status = Some(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
            b.enemy.moves[0].1 = 1; // declared spent physical PP fixture
            b.enemy.pp_ups[0] = 2;
        }
        battle_bag_use(&mut g, "POKE_BALL");
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(
            g.party.iter().any(|m| m.species == "RATTATA"),
            "caught mon joins the party"
        );
        assert!(
            g.dex_caught.iter().any(|s| s == "RATTATA"),
            "capture registers the dex"
        );
        assert_eq!(g.party[0].exp, lead_exp, "no exp from a catch");
        let caught=g.party.iter().find(|m|m.species=="RATTATA").unwrap();
        assert_eq!(caught.moves[0].1,1,"GiveMonToPlayer does not restore party-caught PP");
        assert_eq!(caught.hp,2);
        assert!(matches!(caught.status,Some(firered_data::StatusCondition::Sleep(_))));
        assert_eq!(caught.pp_ups[0],2);
        assert_eq!(caught.ot_female,Some(true),"GiveMonToPlayer writes captured party mon's OT gender");
    }

    /// M816：捕获得手之后的账（`BattleScript_SuccessBallThrow`，
    /// data/battle_scripts_2.s:72-95）：`incrementgamestat
    /// GAME_STAT_POKEMON_CAPTURES` 记一次、新物种印 "…的资料被加入图鉴。"、队伍
    /// 满员时 `givecaughtmon` 把它送进电脑（`SendMonToPC`，src/pokemon.c:3708-3740）
    /// 并印那条"送到电脑"的话——修掉此前"队伍满就把宝可梦悄悄丢掉"的行为。
    #[test]
    fn a_full_party_sends_the_caught_mon_to_the_pc() {
        let mut g = game_on("Route1", 10, 6);
        g.player_female=true;
        while g.party.len() < 6 {
            let filler = firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]);
            g.party.push(filler);
        }
        let before: usize = g.pc_boxes.iter().map(|b| b.mons.len()).sum();
        let captures = g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            // The battle Bag/Reshow reloads the real enemy party record.
            // Prepare both writes that a completed status controller makes.
            b.enemy.status = Some(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
            b.enemy.moves[0].1 = 1; // same spent-PP fixture as party control
            b.enemy.pp_ups[0] = 2;
        }
        battle_bag_use(&mut g, "POKE_BALL");
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert_eq!(g.party.len(), 6, "the party stays at six");
        let after: usize = g.pc_boxes.iter().map(|b| b.mons.len()).sum();
        assert_eq!(after, before + 1, "the caught mon went to a box");
        let caught=g.pc_boxes.iter().flat_map(|b|&b.mons).find(|m|m.species=="RATTATA").unwrap();
        assert_eq!(caught.moves[0].1,49,"SendMonToPC restores TACKLE35 with two PP Ups");
        assert_eq!(caught.pp_ups[0],2);
        assert_eq!(caught.ot_female,Some(true),"PC delivery records the catching player's OT gender too");
        assert_eq!(caught.hp,2,"PP restoration is not a party heal");
        assert!(matches!(caught.status,Some(firered_data::StatusCondition::Sleep(_))));
        assert!(
            g.pc_boxes
                .iter()
                .any(|b| b.mons.iter().any(|m| m.species == "RATTATA")),
            "and it is the RATTATA that was caught"
        );
        // The two lines ride the battle's own script now (`BattleScript_
        // SuccessBallThrow`): the transfer line is the last thing it printed.
        assert!(
            g.battle.is_none(),
            "the battle is over — its script printed the lines"
        );
        assert_eq!(
            g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"),
            captures + 1,
            "`incrementgamestat GAME_STAT_POKEMON_CAPTURES`"
        );
    }

    #[test]
    fn caught_pc_delivery_restores_four_physical_pp_slots_with_bonuses_and_preserves_identity() {
        let mut g=game_on("Route1",10,6);
        let mut caught=Mon::new(&g.pokedex,"RATTATA",30,
            &["TACKLE","TAIL_WHIP","QUICK_ATTACK","HYPER_FANG"]);
        caught.hp=1;caught.status=Some(firered_data::StatusCondition::Poison);
        caught.nickname="CAUGHT".into();caught.ot_id=0x12345678;
        caught.capture_ball="LUXURY_BALL".into();caught.pp_ups=[0,1,2,3];
        for (row,spent) in caught.moves.iter_mut().zip([1,0,7,2]) {row.1=spent;}
        let mut expected=caught.clone();
        // Original CalculatePPWithBonus: base + base*20*ups/100.
        for (row,full) in expected.moves.iter_mut().zip([35,36,42,24]) {row.1=full;}
        g.pc_box_cursor=13;
        let filler=g.party[0].clone();
        pc_box_fixture(&mut g,13,(0..30).map(|slot|(slot,filler.clone())).collect());
        pc_box_fixture(&mut g,0,(0..29).map(|slot|(slot,filler.clone())).collect());
        let party=serde_json::to_value(&g.party).unwrap();
        let mut expected_boxes=g.pc_boxes.clone();
        expected_boxes[0].insert_slot(29,expected).unwrap();
        g.send_caught_mon_to_pc(caught);
        assert!(serde_json::to_value(&g.pc_boxes).unwrap()==serde_json::to_value(&expected_boxes).unwrap(),
            "wrap13->0, last physical hole29; only PP changes on the caught mon");
        assert_eq!(serde_json::to_value(&g.party).unwrap(),party);
        assert_eq!(g.pc_box_cursor,13,"delivery does not change the player's browsed box");
        let saved=g.to_save();g.load_save(&saved);
        assert!(serde_json::to_value(&g.pc_boxes).unwrap()==serde_json::to_value(&expected_boxes).unwrap(),
            "normalized physical PP and identity survive ordinary SAVE/Continue");
    }

    #[test]
    fn caught_pc_empty_physical_move_keeps_stale_pp_and_bonus_without_compacting_other_slots() {
        for empty in ["NONE",""] {
            let mut g=game_on("Route1",10,6);
            let mut caught=Mon::new(&g.pokedex,"RATTATA",30,
                &["TACKLE",empty,"QUICK_ATTACK","HYPER_FANG"]);
            caught.pp_ups=[0,3,2,1];
            for (row,spent) in caught.moves.iter_mut().zip([1,23,7,2]) {row.1=spent;}
            let mut expected=caught.clone();
            for (row,full) in expected.moves.iter_mut().zip([35,23,42,18]) {row.1=full;}
            g.send_caught_mon_to_pc(caught);
            assert_eq!(serde_json::to_value(g.pc_boxes[0].get_slot(0).unwrap()).unwrap(),
                serde_json::to_value(expected).unwrap(),"original BoxMonRestorePP skips MOVE_NONE");
        }
    }

    /// M817：捕获时的起名问句（`printstring STRINGID_GIVENICKNAMECAPTURED` +
    /// `trygivecaughtmonnick`，data/battle_scripts_2.s:84-87；YES/NO 窗口见
    /// src/battle_script_commands.c:9789-9850）：战斗里先印 "…data was added to
    /// the POKéDEX."（新物种）再问 "Give a nickname to the captured …?"——YES 交给
    #[test]
    fn caught_naming_pc_messages_follow_the_four_native_templates() {
        for bills_pc in [false, true] {
            for full in [false, true] {
                let mut g = game_on("Route1", 10, 6);
                while g.party.len() < 6 { g.party.push(g.party[0].clone()); }
                if bills_pc { g.set_flag("FLAG_SYS_NOT_SOMEONES_PC"); }
                g.pc_boxes[0].name = "OLD".into();
                g.pc_boxes[1].name = "NEW".into();
                if full {
                    let filled = (0..firered_data::save::PC_BOX_CAPACITY).map(|slot| (slot, g.party[0].clone())).collect();
                    pc_box_fixture(&mut g, 0, filled);
                }
                g.pc_box_cursor = 0;
                g.start_wild_battle("RATTATA", 2);
                let mut mon = g.battle.as_ref().unwrap().enemy.clone();
                mon.nickname = " NEWNAME ".into();
                g.battle.as_mut().unwrap().caught = Some(mon);
                let pc = if bills_pc { "BILL'S PC" } else { "Someone's PC" };
                let expected = if full {
                    format!("BOX “OLD” on\n{pc} was full.\\p NEWNAME  was transferred to\nBOX “NEW.”")
                } else {
                    format!(" NEWNAME  was transferred to\n{pc}.\\pIt was placed in \nBOX “OLD.”")
                };
                assert_eq!(g.caught_pc_transfer_message().as_deref(), Some(expected.as_str()));
                assert_eq!(g.script_strings[1], " NEWNAME ");
                assert_eq!(g.vars.get("VAR_PC_BOX_TO_SEND_MON"), if full { 1 } else { 0 });
                assert_eq!(g.flags.get("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE"), Some(full));
                if full {
                    // IsDestinationBoxFull suppresses the already-shown full
                    // warning until a different destination is selected.
                    let again = format!(" NEWNAME  was transferred to\n{pc}.\\pIt was placed in \nBOX “NEW.”");
                    assert_eq!(g.caught_pc_transfer_message().as_deref(), Some(again.as_str()));
                }
            }
        }
    }

    #[test]
    fn naming_callbacks_copy_spaces_and_leave_all_space_destinations_unchanged() {
        let ready = |raw: &str| {
            let mut e = NameEntry::new_nickname("OLD");
            e.name = raw.into();
            e.x = e.column_count();
            e.y = BUTTON_OK;
            e
        };
        for (raw, expected) in [
            ("", "OLD"), (" ", "OLD"), ("        ", "OLD"),
            (" A", " A"), ("A ", "A "), (" A ", " A "), (" A B ", " A B "),
        ] {
            for target in [NameTarget::Party(0), NameTarget::Boxed(1, 0)] {
                let mut g = game_on("Route1", 10, 6);
                g.party[0].nickname = "OLD".into();
                g.pc_boxes[1].insert_slot(0, g.party[0].clone()).unwrap();
                begin_field_naming_fixture(&mut g, target);
                field029_keyboard(&mut g, "nickname spacing input");
                field_naming_type_ab_spaces(&mut g, raw);
                field082_tap(&mut g, GbButton::Start);
                let sound_start = g.sfx.frame();
                field082_tap(&mut g, GbButton::A);
                assert_eq!(g.name_target_nickname(target).as_deref(), Some("OLD"));
                assert_eq!(g.sfx.recent().iter().filter(|e|e.frame>sound_start&&e.name=="SE_SELECT").count(),1,
                    "party/boxed OK emits one native sound");
                field029_wait_until(&mut g, "nickname spacing return", |g|g.field_naming.is_none());
                assert_eq!(g.name_target_nickname(target).as_deref(), Some(expected));
                assert_eq!(g.script_strings[2], "OLD");
                assert_eq!(g.script_strings[1], expected);
            }
            // The hand-written rater callback must match the script overlay.
            let mut g = game_on("Route1", 10, 6);
            g.party[0].nickname = "OLD".into();
            g.nickname_target = Some((0, "OLD".into()));
            g.name_entry = Some(ready(raw));
            press(&mut g, GbButton::A);
            assert_eq!(g.party[0].nickname, expected);
            assert_eq!(g.sfx.names_on(g.sfx.frame()).iter().filter(|n|**n=="SE_SELECT").count(),1,
                "rater OK emits one native sound");

            // PC storage's box callback must not trim either end.
            let mut pc = PcMenu::new(PcKind::Field);
            pc.selecting = false;
            pc.page = 1;
            pc.renaming = Some(ready(raw));
            g.pc_boxes[g.pc_box_cursor].name = "OLD".into();
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            let before=g.sfx.names_on(g.sfx.frame()).iter().filter(|n|**n=="SE_SELECT").count();
            pc.update(&input, &mut g);
            assert_eq!(g.sfx.names_on(g.sfx.frame()).iter().filter(|n|**n=="SE_SELECT").count(),before+1,
                "PC-box naming routes the entry sound to the game's bus");
            assert_eq!(g.pc_boxes[g.pc_box_cursor].name, expected);

            // Hatch callback preserves the actual destination buffer too.
            let mut hatch = hatch_ready_game("PIKACHU");
            let slot = hatch.egg_hatch.as_ref().unwrap().idx;
            hatch.party[slot].nickname = "OLD".into();
            hatch.egg_hatch.as_mut().unwrap().phase = 10;
            hatch_frame(&mut hatch, &[GbButton::A]);
            for _ in 0..200 {
                if hatch.egg_hatch.as_ref().unwrap().naming.as_ref().unwrap().input_ready() {break;}
                hatch.update(&InputState::new());
            }
            assert!(hatch.egg_hatch.as_ref().unwrap().naming.as_ref().unwrap().input_ready());
            let mut column = 0;
            for ch in raw.chars() {
                let target = match ch { ' ' => 6, 'A' => 0, 'B' => 1, _ => unreachable!() };
                while column != target {
                    let key = if column < target {column += 1; GbButton::Right}
                        else {column -= 1; GbButton::Left};
                    hatch_frame(&mut hatch, &[key]);
                }
                hatch_frame(&mut hatch, &[GbButton::A]);
            }
            hatch_frame(&mut hatch, &[GbButton::Start]);
            hatch_frame(&mut hatch, &[GbButton::A]);
            assert_eq!(hatch.sfx.names_on(hatch.sfx.frame()).iter().filter(|n|**n=="SE_SELECT").count(),1,
                "hatching routes the entry sound to the game's bus");
            assert_eq!(hatch.party[slot].nickname, "OLD", "wait for the naming return callback");
            for _ in 0..200 {
                if matches!(hatch.egg_hatch.as_ref().unwrap().flow, super::egg_hatch_flow::Flow::ReturnDispatch) {break;}
                hatch.update(&InputState::new());
            }
            assert_eq!(hatch.party[slot].nickname, expected);
            for rival in [false, true] {
                let mut name = NameEntry::new(rival);
                name.name = raw.into();
                name.x = name.column_count();
                name.y = BUTTON_OK;
                let fallback = name.default_name();
                let result = if expected == "OLD" { fallback } else { raw };
                g.name_entry = Some(name);
                press(&mut g, GbButton::A);
                assert_eq!(if rival { &g.rival_name } else { &g.player_name }, result);
            }
        }
    }

    #[test]
    fn mon_naming_uses_native_icon_gender_and_empty_input_for_party_and_pc() {
        use dotzuki_engine::render_config::RenderConfig;
        for (species, pid, glyph, ink, shadow) in [
            ("CHARMANDER", 0u32, "♀", Rgba::rgb(255, 189, 115), Rgba::rgb(231, 8, 8)),
            ("CHARMANDER", 255, "♂", Rgba::rgb(165, 198, 247), Rgba::rgb(49, 82, 206)),
            ("UNOWN", 1, "", Rgba::BLACK, Rgba::BLACK),
            ("UNOWN", 2, "", Rgba::BLACK, Rgba::BLACK),
            ("NIDORAN_F", 255, "♀", Rgba::rgb(255, 189, 115), Rgba::rgb(231, 8, 8)),
            ("NIDORAN_M", 0, "♂", Rgba::rgb(165, 198, 247), Rgba::rgb(49, 82, 206)),
        ] {
            for boxed in [false, true] {
                for shiny in [false, true] {
                    let mut g = game_on("Route1", 10, 6);
                    let mut mon = g.party[0].clone();
                    mon.species = species.into();
                    mon.personality = pid;
                    mon.shiny = shiny;
                    mon.nickname = "OLDNAME".into();
                    let target = if boxed {
                        g.pc_boxes[1].insert_slot(0, mon).unwrap();
                        NameTarget::Boxed(1, 0)
                    } else {
                        g.party[0] = mon;
                        NameTarget::Party(0)
                    };
                    begin_field_naming_fixture(&mut g, target);
                    field029_keyboard(&mut g, "mon identity naming input");
                    let e = g.field_naming.as_ref().unwrap().naming().unwrap().entry_for_test().unwrap();
                    assert_eq!(e.name(), "");
                    assert_eq!(e.title, format!("{}'s nickname?", firered_data::pokedex::species_display_name(species)));
                    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                    e.draw(&mut fb);
                    let icon = firered_data::IconDb::shared().icon_for(species, pid).unwrap();
                    let mut opaque = 0;
                    for y in 0..32usize {
                        for x in 0..32usize {
                            let o = (y * 32 + x) * 4;
                            if icon[o + 3] != 0 {
                                opaque += 1;
                                assert_eq!(fb.get_pixel((40 + x) as u32, (24 + y) as u32),
                                    Some(Rgba::rgb(icon[o], icon[o + 1], icon[o + 2])));
                            }
                        }
                    }
                    assert!(opaque > 20);
                    let mut expected = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                    // Compare with the native empty field, then its gender text.
                    blit_intro_screen(&mut expected, firered_data::naming_gen::BACKGROUND);
                    crate::battle::draw_text_shadow_ls(&mut expected, 168, 49, glyph, ink, shadow, 0);
                    for y in 49..61 {
                        for x in 168..176 {
                            assert_eq!(fb.get_pixel(x, y), expected.get_pixel(x, y), "{species} pid {pid} gender");
                        }
                    }
                    // Empty OK preserves the destination nickname.
                    field082_tap(&mut g, GbButton::Start);
                    field082_tap(&mut g, GbButton::A);
                    field029_wait_until(&mut g, "mon identity naming return", |g|g.field_naming.is_none());
                    assert_eq!(g.name_target_nickname(target).as_deref(), Some("OLDNAME"));
                }
            }
        }
    }

    /// 场地的起名画面（`DoNamingScreen(NAMING_SCREEN_CAUGHT_MON, …)`），NO 收原名。
    // Only these migrated capture courses use these physical one-CB keys.
    // No init_keys reset, printer injection or common press/helper changes.
    fn capture060_key(g: &mut FireRedGame, button: GbButton) {
        if current_raw_keys()!=0 {idle_frames(g,1);}
        let mut input=InputState::new();input.press(button);g.update(&input);
    }

    fn capture060_ack_paragraph(g: &mut FireRedGame) -> bool {
        let Some(p)=g.battle.as_ref().and_then(|b|b.native_text_debug()) else {return false;};
        if !matches!(p["string_id"].as_u64(),Some(267|271)) || p["waiting_new_ab"]!=true {return false;}
        assert_eq!(p["error"],serde_json::Value::Null);
        assert_eq!(p["active"],true);assert_eq!(p["controller_pending"],true);
        assert_eq!(p["state"],2);assert_eq!(p["auto_scroll"],false);
        capture060_key(g,GbButton::B);idle_frames(g,1); // real fresh B, then release
        true
    }
