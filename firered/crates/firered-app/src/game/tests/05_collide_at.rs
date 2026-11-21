
    /// The collision view the player's steps go through (test-side access to
    /// the private fields).
    fn collide_at(g: &FireRedGame, x: i32, y: i32) -> bool {
        Collide {
            registry: &g.registry,
            map: &g.map,
            events: &g.events,
            npcs: &g.npcs,
            from: g.actor.tile(),
            elevation: None, objects: None,
        }
        .is_blocked(x, y)
    }

    /// The elevation layer (audit P0#3): PalletTown's pond sits at elevation 1
    /// against the beach's 3, so without SURF the sea route is gone
    /// (IsElevationMismatchAt, event_object_movement.c:8346) — and a surfer
    /// may cross it (the decomp's FLDEFF_USE_SURF).
    #[test]
    fn water_collision_requires_field_move_instead_of_party_walk_permission() {
        let mut g=game_on("Route19",15,13);g.set_player_facing(Direction::Down);
        g.set_flag("FLAG_BADGE05_GET");g.party[0].moves.push(("SURF".into(),15));
        assert_eq!(g.player_field_collision_at(15,14),FieldCollision::ElevationMismatch);
        step(&mut g,GbButton::Down,32);
        assert_eq!(g.actor.tile(),(15,13));assert!(!g.surfing && g.surf_effect.is_none());
        idle_frames(&mut g,2);press(&mut g,GbButton::A);until_choice(&mut g);press(&mut g,GbButton::A);
        page_out(&mut g,200);
        for _ in 0..400 {idle_frames(&mut g,1);if g.surf_effect.is_none(){break;}}
        assert_eq!(g.actor.tile(),(15,14));assert!(g.surfing && g.player_riding);
        assert_eq!(g.player_field_collision_at(15,15),FieldCollision::None);
        step(&mut g,GbButton::Down,8);assert_eq!(g.actor.tile(),(15,15));
    }

    #[test]
    fn water_collision_uses_native_impassable_elevation_object_order_and_cached_height() {
        let mut g=game_on("Route19",15,13);g.set_player_facing(Direction::Down);
        let raw=g.map.block_at(15,14);
        g.map.set_block(15,14,raw|0x400);
        assert_eq!(g.player_field_collision_at(15,14),FieldCollision::Impassable);
        assert!(!g.facing_surfable_fishable_water());
        g.map.set_block(15,14,raw);assert!(g.facing_surfable_fishable_water());
        let mut objects=[None;16];objects[1]=Some(ObjectCollisionSample {owner:ObjectSlotOwner::Npc(0),
            current:(15,14),previous:(15,14),elevation:Some(0)});
        let view=|height|Collide {registry:&g.registry,map:&g.map,events:&g.events,npcs:&g.npcs,
            from:g.actor.tile(),elevation:Some(height),objects:Some(objects)}.collision_at(15,14);
        assert_eq!(view(3),FieldCollision::ElevationMismatch,"elevation precedes objects");
        assert_eq!(view(1),FieldCollision::Object);assert_eq!(view(0),FieldCollision::Object);
        g.player_elevation.as_mut().unwrap().current=1;
        assert_eq!(g.player_field_collision_at(15,14),FieldCollision::None);
        assert!(!g.facing_surfable_fishable_water(),"cached elevation wins over shore map height3");
        g.player_elevation.as_mut().unwrap().current=3;
        g.map.set_block(15,14,(raw&0x0fff)|0xf000);
        assert_eq!(g.player_field_collision_at(15,14),FieldCollision::None);
        assert!(!g.facing_surfable_fishable_water(),"destination elevation15 is unconstrained");
    }

    #[test]
    fn water_collision_blocks_dismount_on_walls_and_invisible_shore_objects() {
        let mut g=game_on("Route19",15,14);g.surfing=true;g.player_riding=true;
        let raw=g.map.block_at(15,13);assert!(g.can_stop_surfing(Direction::Up));
        g.map.set_block(15,13,raw|0x400);assert!(!g.can_stop_surfing(Direction::Up));
        g.map.set_block(15,13,raw);
        let i=g.npcs.iter().position(|n|n.active).unwrap();
        g.npcs[i].px=(15*MT) as f32;g.npcs[i].py=(13*MT) as f32;g.npcs[i].sprite_invisible=true;
        g.npcs[i].elevation=Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3,(15,13)));
        assert!(!g.can_stop_surfing(Direction::Up),"active invisible object occupies shore");
        g.npcs[i].active=false;assert!(g.can_stop_surfing(Direction::Up));
        let mut cave=game_on("SeafoamIslands_B3F",28,13);cave.surfing=true;
        assert_eq!(cave.player_field_collision_at(28,14),FieldCollision::Impassable,"directional wall wins over elevation mismatch");
        assert!(!cave.can_stop_surfing(Direction::Down));
    }

    #[test]
    fn elevation_mismatch_keeps_land_out_of_water() {
        let mut g = game_on("PalletTown", 6, 17);
        assert_eq!(
            (g.map.elevation_at(6, 17), g.map.elevation_at(7, 17)),
            (3, 1),
            "beach vs pond elevations"
        );
        assert!(!g.map.is_blocked(7, 17), "the water tile's collision is 0");
        assert!(collide_at(&g, 7, 17), "no SURF: elevation seals the pond");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (6, 17), "the step never happens");
        settle_bump(&mut g);
        // The move enables the interaction; it never changes raw collision.
        g.party[0].moves.push(("SURF".to_string(),15));g.set_flag("FLAG_BADGE05_GET");
        assert!(collide_at(&g,7,17),"party move does not erase elevation collision");
        press(&mut g,GbButton::A);until_choice(&mut g);press(&mut g,GbButton::A);page_out(&mut g,200);
        for _ in 0..400 {idle_frames(&mut g,1);if g.surf_effect.is_none(){break;}}
        assert_eq!(g.actor.tile(),(7,17),"field effect enters the pond");
        assert!(collide_at(&g,6,17),"shore remains a raw elevation collision");
        assert!(g.can_stop_surfing(Direction::Left),"avatar dispatch converts it to dismount");
    }

    /// Elevation 0 and 15 mean "no constraint" (IsElevationMismatchAt), so
    /// indoor floors at 0 still connect to raised 4-tile landings — the
    /// Pokémon Center staircase, for one.
    #[test]
    fn elevation_zero_tiles_bridge_any_height() {
        let g = game_on("FuchsiaCity_PokemonCenter_1F", 3, 6);
        assert_eq!(g.map.elevation_at(3, 6), 0, "the landing tile is 0");
        assert_eq!(g.map.elevation_at(2, 6), 4, "the raised tile is 4");
        assert_eq!(g.map.elevation_at(3, 5), 3, "the floor is 3");
        assert!(!collide_at(&g, 2, 6), "0 -> 4 is allowed");
        assert!(!collide_at(&g, 3, 5), "0 -> 3 is allowed");
    }

    /// M1050: SafariZone_West's northwest region (the Secret House, the Gold
    /// Teeth, TM32) is sealed off from the rest of the map by real elevation
    /// cliffs — the only way up is the two elevation-0 stair tiles — and the
    /// region's one mouth is the North area's **western** warp (30,5)/(31,5).
    /// A driver whose grid lacks the elevation layer believes (38,5) — the
    /// North area's *eastern* mouth — can reach (12,8), plans a 61-tile line
    /// through an unsatisfiable 4 -> 3 step and thrashes (M1049's stall).
    /// Pin the map fact, the engine's own verdict on the exact tiles, and the
    /// snapshot's new elevation layer.
    #[test]
    fn safari_west_cliffs_leave_one_mouth() {
        let mut g = game_on("SafariZone_West", 38, 5);
        let snap = g.debug_map_snapshot();
        let elev: Vec<&str> = snap["elev"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap())
            .collect();
        let at = |x: usize, y: usize| -> u8 { u8::from_str_radix(&elev[y][x..x + 1], 16).unwrap() };
        assert_eq!((at(19, 11), at(19, 12)), (3, 4), "the plateau's north cliff");
        assert_eq!((at(30, 20), at(30, 19)), (4, 3), "the south cliff");
        assert_eq!((at(29, 23), at(14, 26)), (0, 0), "the two stair tiles");
        assert_eq!((at(38, 5), at(12, 8)), (3, 3), "both mouths are ground level");
        // The engine refuses the cliff step and opens the stairs.
        g.teleport(19, 11);
        assert!(collide_at(&g, 19, 12), "3 -> 4 is a cliff");
        g.teleport(30, 19);
        assert!(collide_at(&g, 30, 20), "3 -> 4 is a cliff again");
        g.teleport(29, 24);
        assert!(!collide_at(&g, 29, 23), "3 -> 0 is the stair");
        g.teleport(29, 23);
        assert!(!collide_at(&g, 29, 22), "0 -> 4 is the stair's top");
        // Connectivity: only the western mouth reaches the Secret House.
        let flood = |start: (i32, i32)| {
            let mut seen = std::collections::HashSet::new();
            let mut q = std::collections::VecDeque::from([start]);
            seen.insert(start);
            while let Some((x, y)) = q.pop_front() {
                for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                    let to = (x + dx, y + dy);
                    if !(0..g.map.map_width() as i32).contains(&to.0)
                        || !(0..g.map.map_height() as i32).contains(&to.1)
                        || seen.contains(&to)
                        || !elevation_step_ok(&g, (x, y), to)
                    {
                        continue;
                    }
                    seen.insert(to);
                    q.push_back(to);
                }
            }
            seen
        };
        let east = flood((38, 5));
        assert!(east.contains(&(19, 12)), "the eastern mouth reaches the plateau");
        assert!(!east.contains(&(12, 8)), "…but never the Secret House");
        let west = flood((30, 5));
        assert!(west.contains(&(12, 8)), "the western mouth is the way in");
    }

    /// One-way metatiles (0x30..=0x37): the Fan Club counter blocks the
    /// crossing between its tiles whichever way you try, while their other
    /// edges stay open (IsMetatileDirectionallyImpassable reads both the tile
    /// being left and the tile being entered).
    #[test]
    fn one_way_metatiles_block_one_edge() {
        let mut g = game_on("VermilionCity_PokemonFanClub", 3, 5);
        assert_eq!(g.actor.tile(), (3, 5));
        assert!(collide_at(&g, 4, 5), "(3,5) is MB_IMPASSABLE_EAST");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (3, 5), "eastward step refused");
        g.teleport(4, 5);
        assert!(collide_at(&g, 3, 5), "(4,5) is MB_IMPASSABLE_WEST");
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.actor.tile(), (4, 5), "westward step refused");
        // Entering the same tile through its open edge is fine.
        g.teleport(2, 5);
        assert!(!collide_at(&g, 3, 5), "the west edge is open");
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (3, 5), "walked in from the west");
    }

    /// Page a message box shut (long multi-page scenes need more than a
    /// couple of presses). One press both finishes the typing page and turns
    /// it, but a `\l` scroll costs one press to start and then burns its own
    /// frames 2 px at a time with the pad ignored (src/text.c:881-899), so the
    /// bound has to clear the scrolls too.
    fn close_dialogue(g: &mut FireRedGame) {
        for _ in 0..12000 {
            if g.dialogue.is_none()
                && g.native_field_message.debug()["script_owner"].is_null() {
                return;
            }
            scene_text_step(g);
        }
        panic!("the message box never closed");
    }

    /// Page a whole corpus scene out: press A on every box, idle while the
    /// script is between statements, and stop once nothing is running. The
    /// tests that care about the *end* of a scene (its `setflag`/`additem`
    /// land after the boxes) drive it this way.
    fn page_out(g: &mut FireRedGame, frames: usize) -> Vec<String> {
        let mut log = Vec::new();
        for _ in 0..frames {
            if let Some(text) = field082_text_now(g) {
                if !log.contains(&text) {log.push(text);}
            }
            if g.dialogue.is_none() && g.script_run.is_none() && g.menu.is_none() {break;}
            scene_text_step(g);
        }
        log
    }

    /// Page a message box through until its YES/NO row goes live (the
    /// typewriter has to finish first).
    /// Tap A until the box moves on: one tap finishes the typewriter, the next
    /// advances the page or closes the box.
    fn advance_box(g: &mut FireRedGame, was: &str) {
        for _ in 0..24 {
            match g.dialogue.as_ref() {
                None => return,
                Some(d) if d.text() != was => return,
                _ => {}
            }
            press(g, GbButton::A);
        }
        panic!("the box stayed on {was:?}");
    }

    /// Page the vending machine's own line through to its list (the message
    /// window stays up while the multichoice is drawn).
    fn page_vending(g: &mut FireRedGame) {
        assert!(g.vending.is_none(), "the original script must own the machine");
        field029_multichoice(g, "vending message -> original drink list");
        assert_eq!(g.money_box, Some((0, 0)));
        assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(), 0);
        assert_eq!(g.multichoice.as_ref().unwrap().rows(),
            ["FRESH WATER", "SODA POP", "LEMONADE", "EXIT"]);
        assert_eq!(g.multichoice.as_ref().unwrap().row_tails(),
            ["¥200", "¥300", "¥350", ""]);
    }

    /// Page a counter's greeting through to its list: the clerk's own line
    /// replaces the box the moment the greeting closes, so the taps stop as
    /// soon as the list is live.
    fn page_greeting(g: &mut FireRedGame) {
        for _ in 0..8 {
            if g.coin_counter
                .as_ref()
                .is_some_and(|c| c.debug_stage() == "choose")
            {
                return;
            }
            press(g, GbButton::A);
        }
        panic!("the greeting never handed over to the list");
    }

    /// The dialogue box's own pixels, interior only, as `(r, g, b)` rows —
    /// two dialogues that paint the same two lines produce the same block.
    /// The waiting cursor is an animation, so it is off for these comparisons.
    fn box_pixels(g: &FireRedGame, d: &Dialogue) -> Vec<[u8; 3]> {
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        let mut d = d.clone();
        d.cursor_hidden = true;
        g.draw_dialogue(&mut fb, &d);
        let mut out = Vec::new();
        for y in 120..152 {
            for x in 16..224 {
                let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
                out.push([fb.data[i], fb.data[i + 1], fb.data[i + 2]]);
            }
        }
        out
    }

    /// A fully revealed dialogue over `text`, as a box to compare against.
    fn revealed_box(text: &str) -> Dialogue {
        let mut d = Dialogue::new(text);
        d.revealed = d.page_len;
        d
    }

    /// M593: the field message box is the ROM's own dialogue frame —
    /// `menu_message` tiles over `sStandardTextBox_WindowTemplates[0]`'s
    /// geometry (a 26x4-tile window at (2,15), framed two tiles wide and one
    /// tile above and below) — and the printer's waiting cursor is the 10x12
    /// `down_arrows` rect blitted at the pen it stopped on. The oracle scene
    /// `field_dialogue` is the pixel proof against the ROM; this pins the
    /// geometry for a build that has no ROM to compare against.
    #[test]
    fn the_field_box_is_the_roms_dialogue_frame() {
        let g = game_on("PalletTown", 8, 9);
        // Two pages: the cursor is up at the page break (`\p`), and its pen is
        // the end of the first page's only line.
        let mut d = Dialogue::new("AB\\pCD");
        for _ in 0..40 {
            d.tick(1);
        }
        d.wait_frames = 0; // the cursor's first phase (srcX 0)
        assert!(d.printer_waits_with_arrow() && d.finished_page());
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        g.draw_dialogue(&mut fb, &d);
        let at = |x: i32, y: i32| -> [u8; 3] {
            let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        let pal = firered_data::text_codes::WINDOW_PALETTE;
        let (dark, light) = (pal[0xF], pal[0xC]);
        // The top bar (tile 2 at tile row 14): the tile's own `ffff`/`cc`
        // rows land on y 115..117, its white `aa` rows on 118..119 — above
        // them the map still shows.
        assert_eq!(at(120, 114), [0, 0, 0], "the frame's transparent key");
        assert_eq!(at(120, 115), dark);
        assert_eq!(at(120, 116), light);
        assert_eq!(at(120, 117), light);
        assert_eq!(at(120, 118), [255, 255, 255]);
        // The bottom bar is that row V-flipped (tile 2 at tile row 19).
        assert_eq!(at(120, 153), [255, 255, 255]);
        assert_eq!(at(120, 156), dark);
        // The side columns are two tiles wide: the tapered tiles 5/6 on the
        // frame's first row, the straight 10/11 on the middle two, and the
        // taper again V-flipped on the last.
        assert_eq!(at(5, 130), dark, "the left column's own dark edge");
        assert_eq!(at(6, 130), light);
        assert_eq!(at(5, 144), dark, "…and its tapered bottom row");
        assert_eq!(at(6, 147), pal[0xE], "which curves back out");
        assert_eq!(at(232, 130), light, "the right column's, 29 tiles along");
        assert_eq!(at(234, 130), dark);
        assert_eq!(at(226, 130), pal[0xD], "its own `d` band");
        // The window's own buffer: white from x 16 to 223, and the waiting
        // cursor's top row of ink two pixels below the pen (0, 1) — the
        // 12-px-in "AB" pen at window x 12.
        assert_eq!(at(15, 130), [255, 255, 255]);
        assert_eq!(at(28, 123), pal[0x4], "the cursor's triangle");
        assert_eq!(at(37, 123), pal[0x2], "and its own outline");
    }

    /// 木牌的"走进就念"框是走开就关的那一种（`SetUpWalkIntoSignScript` →
    /// `SetWalkingIntoSignVars`，src/field_control_avatar.c:805-812）。
    /// `FieldInput_HandleCancelSignpost`（:301-330）的规则：先等 6 帧（开框那
    /// 一步不能顺手把它关掉），之后按住与朝向不同的方向就关框，那一帧不迈步
    /// （原作会先锁住场子跑关框脚本）。按 A 读的那种框不在其列 —— 它走
    /// `ScriptContext_SetupScript`，那个会把状态清掉。
    #[test]
    fn walking_away_closes_a_board_reading() {
        let mut g = game_on("ViridianCity", 34, 20);
        press(&mut g, GbButton::Up); // 先转向北
        assert!(g.script_run.is_none(), "turning alone reads nothing");
        press(&mut g, GbButton::Up); // 再顶着木牌按住
        assert!(g.script_run.is_some() && g.msg_signpost, "the bump starts the board's original script");
        assert!(g.msgbox_cancelable, "the walk-into-sign box is the cancelable one");
        // 6 帧抑制：开框那一下不能顺手把它关掉。
        press(&mut g, GbButton::Down);
        assert!(g.script_run.is_some(), "inside the inhibit the caller stays");
        for _ in 0..40 {
            press(&mut g, GbButton::Down);
            if g.script_run.is_none() {
                break;
            }
        }
        assert!(g.script_run.is_none() && g.native_field_message.hidden(), "walking south closed the reading");
        // SetupScript/HideFieldMessageBox retain MsgIsSignpost; the next
        // ProcessPlayerFieldInput resets facing NPC/signpost variables.
        g.update(&InputState::new());
        assert!(!g.msg_signpost, "and the plaque came off with it");
        assert!(!g.msgbox_cancelable, "the state is spent");
    }

    /// M594: a message off a *sign* gets `WindowFunc_DrawDialogueFrame`'s other
    /// branch — the grey `signpost` plaque in `SIGNPOST_PALETTE`
    /// (`MsgSetSignpost` when the player presses A facing a sign metatile,
    /// src/field_control_avatar.c:509). Same window, same pen, other furniture:
    /// the plaque's dark edge (106,115,123) starts at x 4 / y 114 where the
    /// dialogue box's blue corner (74,115,164) is at x 8..15 / y 115.
    #[test]
    fn a_sign_gets_the_grey_plaque_frame() {
        let mut g = game_on("PalletTown", 4, 8);
        press(&mut g, GbButton::Up); // bump the house wall: the sign is above
        press(&mut g, GbButton::A);
        let _text=field082_read_text(&mut g,"house sign published plaque");
        assert!(field082_message_open(&g), "the house sign opens a box");
        assert!(g.msg_signpost, "the faced tile is `MB_SIGNPOST`");
        assert_eq!(g.speaker_color, firered_data::SpeakerColor::Neutral,
                   "a plaque prints in the neutral grey");

        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb); // actual Game draw reads published native window/frame
        let at = |x: i32, y: i32| -> [u8; 3] {
            let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        let (edge, fill) = (
            firered_data::text_codes::SIGNPOST_PALETTE[0xF],
            firered_data::text_codes::SIGNPOST_PALETTE[0xB],
        );
        assert_eq!(at(5, 114), edge, "the plaque's dark top edge");
        assert_eq!(at(12, 116), fill, "…and its pale band, x 8..15");
        assert_eq!(at(4, 130), edge, "the left edge's own dark line");
        assert_eq!(at(8, 130), fill, "inside it");
        assert_eq!(at(16, 130), [255, 255, 255], "the window is white as ever");
        // Where the dialogue box is *blue* (its top bar's `cc` rows) the
        // plaque is grey — the two frames really are different art.
        assert_eq!(at(120, 116), fill, "the plaque's top bar, 15 tiles along");

        // Talking to a *person* in the same tile reach takes the blue box: the
        // flag is per interaction (`ResetFacingNpcOrSignpostVars`).
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::A);
        assert!(!g.msg_signpost || !field082_message_open(&g),
                "an NPC interaction clears the plaque");
    }

    /// M595: the map's own furniture answers to A — `GetInteractedMetatileScript`
    /// (src/field_control_avatar.c:515), the dispatcher's *third* source after
    /// object events and bg events. The player's kitchen counter and the
    /// cabinet print their flavor text in the blue dialogue box; the two
    /// boards whose metatiles *are* the sign (the mart's and the center's)
    /// print on the grey plaque.
    #[test]
    fn the_maps_furniture_answers_to_a() {
        // The house 1F: the kitchen counter at (1,1)-(2,1) (`MB_KITCHEN`
        // 0x8a), the cabinet with the dishes at (3,1)-(4,1) (`MB_CABINET`).
        let mut g = game_on("PalletTown_PlayersHouse_1F", 1, 2);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("the kitchen answers");
        assert!(d.text().contains("smells delicious"), "{}", d.text());
        assert!(!g.msg_signpost, "furniture is not a sign: the blue box");
        close_dialogue(&mut g);

        let mut g = game_on("PalletTown_PlayersHouse_1F", 3, 2);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let d = g.dialogue.as_ref().expect("the cabinet answers");
        assert!(d.text().contains("plates"), "{}", d.text());

        // Viridian City's mart board (34,19): the metatile *is* the sign, so
        // the message comes up on the plaque.
        let mut g = game_on("ViridianCity", 34, 20);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let text = field082_read_text(&mut g, "read the Viridian mart sign");
        assert!(text.contains("All your item needs fulfilled"), "{text}");
        assert_eq!(g.native_field_message.debug()["frame_visible"], "Signpost");

        // A tile with no behavior of its own stays silent.
        let mut g = game_on("PalletTown_PlayersHouse_1F", 6, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_none(), "plain floor has nothing to say");

        // …and the boards answer a *bump* too: `TrySetUpWalkIntoSignpostScript`
        // (src/field_control_avatar.c:745) reads the sign when the player holds
        // a direction he already faces into it, no A pressed.
        let mut g = game_on("ViridianCity", 34, 20);
        press(&mut g, GbButton::Up); // turn north
        assert!(field082_registered_text(&g).is_none(), "turning alone reads nothing");
        press(&mut g, GbButton::Up); // hold into the board
        let text = field082_read_text(&mut g, "bump the Viridian mart sign");
        assert!(text.contains("All your item needs fulfilled"), "{text}");
        assert_eq!(g.native_field_message.debug()["frame_visible"], "Signpost");
    }

    /// M604: the Pikachu page's pieces come off their sheets *by tile grid*
    /// — `(t * 8) % w` across, `(t * 8) / w` tiles down, because `gbagfx`'s
    /// raster lays the tiles out row-major — on the frames their `AnimCmd`
    /// tables have reached, with the ears and eyes riding the body's step and
    /// the sprite drawn over the bar. Read every pixel of the page's own art
    /// back against the sheets, so a wrong frame origin or a wrong ride
    /// ordering fails here instead of one frame away from the ROM.
    #[test]
    fn the_pikachu_pieces_land_on_their_tables_frames() {
        use firered_data::intro_gen::{PIKACHU_BODY, PIKACHU_EARS, PIKACHU_EYES};
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start() - 3;
        // Tick to the body's second frame (frames 16/0 alternate every 30
        // ticks: tick 31 is the first on frame 16).
        for _ in 0..31 {
            scene.pika_body.tick(firered_data::sprite_anims::PIKACHU_BODY_ANIM);
            scene.pika_ears.tick(firered_data::sprite_anims::PIKACHU_EARS_ANIM);
            scene.pika_eyes.tick(firered_data::sprite_anims::PIKACHU_EYES_ANIM);
        }
        assert_eq!(scene.pika_frames, 0, "the clock is the caller's");
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        scene.draw(&mut fb, "RED", "BLUE");
        // A sheet pixel at a frame's own top-left; the frame origin walks the
        // sheet by tile grid, so both widths are in play.
        let sheet_px = |sheet: &[u8],
                        sheet_w: i32,
                        fw: i32,
                        fh: i32,
                        tile: i16,
                        x: i32,
                        y: i32|
         -> Option<Rgba> {
            if x < 0 || y < 0 || x >= fw || y >= fh {
                return None;
            }
            let off = tile as i32 * 8;
            let (sx, sy) = (off % sheet_w, off / sheet_w * 8);
            let o = ((sy + y) * sheet_w + (sx + x)) as usize * 4;
            (sheet[o + 3] != 0).then(|| Rgba::new(sheet[o], sheet[o + 1], sheet[o + 2], 255))
        };
        let ride = 1; // body on frame 16 → `y2` = animCmdIndex = 1
        for y in 0..32i32 {
            for x in 0..32i32 {
                // Eyes over ears over body, each at its sprite's own top-left
                // ((16, 9 + ride) and (0, 1 + ride)).
                let want = sheet_px(PIKACHU_EYES, 32, 16, 8, 0, x - 16, y - (9 + ride))
                    .or_else(|| sheet_px(PIKACHU_EARS, 32, 32, 16, 0, x, y - (1 + ride)))
                    .or_else(|| sheet_px(PIKACHU_BODY, 32, 32, 32, 16, x, y - 1));
                if let Some(want) = want {
                    let got = fb.get_pixel(x as u32, y as u32).unwrap();
                    assert_eq!(
                        (got.r, got.g, got.b),
                        (want.r, want.g, want.b),
                        "pixel ({x}, {y}) is not the sheet's frame-16 pixel"
                    );
                }
            }
        }
        // The sprite is drawn *after* the bar: the ear tip at (9, 3) is above
        // the bar's 16 rows and must still be the sprite's own colour.
        let ear = fb.get_pixel(9, 3).unwrap();
        assert_ne!((ear.r, ear.g, ear.b), (0, 123, 198), "the bar is under the sprite");
    }

    /// M604: the Pikachu page's window is *not* filled — its fill is palette
    /// index 0, which a BG layer renders as transparent, so the page's own art
    /// shows inside the box (the frame around it comes from that art too).
    #[test]
    fn the_pikachu_box_shows_the_page_art_through_it() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start() - 3;
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        scene.draw(&mut fb, "RED", "BLUE");
        // Nothing revealed yet → the box area is art alone.
        let art = firered_data::intro_gen::PIKA_BG;
        for (x, y) in [(100u32, 100u32), (30, 60), (200, 140)] {
            let o = ((y as usize * SCREEN_W as usize) + x as usize) * 4;
            let got = fb.get_pixel(x, y).unwrap();
            assert_eq!(
                (got.r, got.g, got.b),
                (art[o], art[o + 1], art[o + 2]),
                "({x}, {y}) is not the page art"
            );
        }
    }

    /// M605: the Pikachu page prints *both* of its paragraphs — the page's
    /// text is the ROM's own (`gPikachuIntro_Text_Page1`), whose paragraphs
    /// are separated by a blank line (`\n\n`), not a `\p`. A blank line takes
    /// no characters from the typewriter but still moves the pen, and the
    /// page's line pitch is FONT_NORMAL's 14 (the field box's is 15).
    #[test]
    fn the_pikachu_page_prints_both_paragraphs() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start() - 3;
        scene.revealed = IntroScene::page_len(&scene.current_text(
            &IntroScene::page_texts(),
            "RED",
            "BLUE",
        )
        .unwrap());
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        scene.draw(&mut fb, "RED", "BLUE");
        let ink = text_window_ink();
        let ink_rows: Vec<i32> = (32..152)
            .filter(|&y| {
                (8..232).any(|x| {
                    fb.get_pixel(x as u32, y as u32)
                        .map(|p| (p.r, p.g, p.b) == (ink.r, ink.g, ink.b))
                        .unwrap_or(false)
                })
            })
            .collect();
        let tops: Vec<i32> = ink_rows
            .iter()
            .enumerate()
            .filter(|(i, y)| *i == 0 || !ink_rows.contains(&(**y - 1)))
            .map(|(_, y)| *y)
            .collect();
        // The ROM's own rows: the first paragraph's three lines, the blank
        // line, then the second paragraph's four — 40, 54, 68, 96, 110, 124,
        // 138 ink tops (measured off the settled page, M605).
        for want in [40, 54, 68, 96, 110, 124, 138] {
            assert!(
                tops.iter().any(|t| (t - want).abs() <= 1),
                "no line top near {want}: {tops:?}"
            );
        }
    }

    /// M904: the cursor's `y2` is a pure function of **its own** clock
    /// (`SpriteCB_TextCursor`'s `sDelay`/`sState`, src/text.c:1282-1310): the
    /// counter is refilled as it steps, so a step is the sprite's 9th callback,
    /// the next its 18th — the first *visible* one — and `y2` runs 1, 2, 1, 0
    /// on a 36-frame cycle from there. Counted as "frames since the creation"
    /// that is 17, and that is what `cursor_frames` counts
    /// ([`NEW_GAME_CURSOR_HEAD_START`]/[`TEXT_CURSOR_PORT_LEAD`] put the port's
    /// own frames on the ROM's).
    ///
    /// 门控读数：`intro_guide_turn` 的 46 帧里真机那颗光标的 `y2` 序列是
    /// 0 | 1×9 | 2×18（中间那 18 帧里主循环停了 9 帧）| 1×9 | 0×9，这条 17 的
    /// 相位逐帧对上 —— 见 `docs/regression-m904/notes.md`。
    #[test]
    fn the_text_cursor_bobs_on_its_own_clock() {
        let y2: Vec<i32> = (0u32..55).map(text_cursor_y2).collect();
        assert!(y2[..17].iter().all(|v| *v == 0), "held at 0 through tick 16");
        assert_eq!(y2[17], 1, "the first lifted frame");
        assert_eq!(y2[25], 1, "a step is 9 frames, not 8");
        assert_eq!(y2[26], 2);
        assert_eq!(y2[34], 2);
        assert_eq!(y2[35], 1);
        assert_eq!(y2[44], 0);
        assert_eq!(y2[53], 1);
        for f in 17u32..55 {
            assert_eq!(text_cursor_y2(f), text_cursor_y2(f + 36), "a 36-frame cycle");
        }
    }

    /// 创建帧 → 第一次看得见的变化：`CreateTextCursorSprite` 那一帧的下一帧
    /// `sDelay` 才开始数（装回去的 8），第 9 个回调才走第一步、**第 18 个**才
    /// 把 `y2` 从 0 抬到 1 —— 也就是源码数出来的那 17（docs/regression-m904
    /// §第二步）。真机逐帧读的锚点：菜单那条路上精灵在 label 1904 出现、`y2`
    /// 在 label 1923 抬到 1（`probes/cursor_clock.py` 的 `d0`/`d1` 读数）。
    #[test]
    fn the_text_cursor_steps_first_on_its_eighteenth_callback() {
        for f in 0..17u32 {
            assert_eq!(text_cursor_y2(f), 0, "no visible step through frame {f}");
        }
        assert_eq!(text_cursor_y2(17), 1, "the 18th callback is the visible one");
        // 那一步之前它已经走过一次（第 9 个回调把 `y2` 写回 0）—— 画面上看不见，
        // 所以这条只能钉 17 这个位置：16 还是 0、17 才是 1。
        assert_ne!(text_cursor_y2(16), text_cursor_y2(17));
    }

    /// M853: the cursor sprite is the ROM's own art — `down_arrow_3.4bpp`'s
    /// 16x16 cell, its arrow on rows 3-8, red (4) over its dark-grey (2) shadow
    /// — blitted at the cell's top-left, which is the centre `CreateSprite` is
    /// handed less the 16x16 half: (225,145) on the guide, (221,141) on the
    /// Pikachu pages. `y2` slides it down a pixel at a time.
    #[test]
    fn the_text_cursor_sprite_lands_on_the_roms_box() {
        fn ink(fb: &FrameBuffer) -> (u32, u32, u32, u32) {
            let mut b = (u32::MAX, u32::MAX, 0, 0);
            for y in 0..SCREEN_H as u32 {
                for x in 0..SCREEN_W as u32 {
                    if fb.get_pixel(x, y).unwrap() != Rgba::BLACK {
                        b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
                    }
                }
            }
            b
        }
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        draw_text_cursor(&mut fb, 225, 145, 0, 0, [0, 0, 0], 0);
        assert_eq!(ink(&fb), (225, 148, 234, 153), "the guide's cell, arrow rows 3-8");
        let red = firered_data::text_codes::WINDOW_PALETTE[4];
        let grey = firered_data::text_codes::WINDOW_PALETTE[2];
        assert_eq!(
            fb.get_pixel(225, 148),
            Some(Rgba::rgb(red[0], red[1], red[2])),
            "the arrow's body is the palette's red"
        );
        assert_eq!(
            fb.get_pixel(234, 148),
            Some(Rgba::rgb(grey[0], grey[1], grey[2])),
            "and its shadow the dark grey"
        );

        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        draw_text_cursor(&mut fb, 225, 145, 2, 0, [0, 0, 0], 0);
        assert_eq!(ink(&fb), (225, 150, 234, 155), "`y2` slides the whole cell");

        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        draw_text_cursor(&mut fb, 221, 141, 0, 0, [0, 0, 0], 0);
        assert_eq!(ink(&fb), (221, 144, 230, 149), "the Pikachu pages' cell");
    }

    /// M611: the Oak speech's printer parks at every `\p` — the message is
    /// read one paragraph at a time, an A moving the printer on, and only the
    /// last paragraph's press releases the printer for the next Oak task.
    #[test]
    fn the_oak_speech_reads_one_paragraph_at_a_time() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start(); // "Hello, there!…"
        let texts = IntroScene::page_texts();
        let pages = Dialogue::new(&texts[scene.page]).pages;
        assert!(pages.len() >= 3, "the welcome message has its own paragraphs");
        let mut pname = String::new();
        let mut rname = String::new();
        // Print out the first paragraph (4 frames a character).
        let first = pages[0].char_len();
        for _ in 0..(first * 4 + 8) {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert_eq!(scene.sub, 0, "still on the first paragraph");
        assert_eq!(scene.revealed, first, "and it is fully printed");
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        scene.update(&input, 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert_eq!(scene.sub, 0, "the press only asks for the turn");
        assert!(scene.turn_pending, "and the parked page stays up");
        // `per + 1` frames later the cleared window and the new paragraph's
        // first glyph reach the screen together (docs/regression-m908 §1: the
        // pressed page's own pixels stay up while nothing is copied — the
        // scene's own grid is what pins the frame count).
        for _ in 0..5 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert_eq!(scene.sub, 1, "the turn lands on the fifth frame");
        assert!(!scene.turn_pending, "and hands the printer back");
        assert_eq!(scene.revealed, 1, "with the paragraph's first glyph");
        assert_eq!(scene.page, IntroScene::oak_speech_start(), "the page did not turn");
        // Walk to the last paragraph: each press's own turn takes `per + 1`
        // frames, and the presses in between land while the turn owns the
        // clock (they are dropped, like the ROM's released printer).
        for _ in 0..4000 {
            if scene.page != IntroScene::oak_speech_start() {
                break;
            }
            let sub_len = pages[scene.sub.min(pages.len() - 1)].char_len();
            if scene.turn_pending || scene.revealed < sub_len {
                scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            } else {
                let mut a = InputState::new();
                a.begin_frame();
                a.press(GbButton::A);
                scene.update(&a, 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            }
        }
        assert_eq!(scene.page, IntroScene::this_world_page(), "the released welcome printer starts the next message");
        assert_eq!(scene.sub, 0, "on the new message's first paragraph");
    }

    #[test]
    fn intro_name_return_keeps_keyboard_until_black_and_prints_confirmation_after_fade() {
        for rival_entry in [false, true] {
            let mut scene = IntroScene::new(); scene.oak_box = true;
            scene.name_entry = Some(NameEntry::new(rival_entry));
            let entry = scene.name_entry.as_mut().unwrap(); entry.name = "RED".into();
            entry.x = entry.column_count(); entry.y = BUTTON_OK;
            let mut player = "LEAF".to_string(); let mut rival = "GREEN".to_string();
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            let mut sfx = crate::sfx::SfxBus::default(); let mut rng = EncounterRng::new(0);
            scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
            assert!(scene.name_entry.is_some()); assert!(scene.naming_transition.is_some());
            assert!(!scene.oak_box); assert!(!scene.name_confirm_open);
            let mut saw_black = false; let mut saw_in = false;
            for _ in 0..100 {
                input.begin_frame(); // Holding A cannot confirm the not-yet-created YES menu.
                scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
                saw_black |= matches!(scene.naming_transition, Some(IntroNamingTransition::ReturnLoad { .. }));
                saw_in |= matches!(scene.naming_transition, Some(IntroNamingTransition::ReturnIn { .. }));
                assert!(!scene.name_confirm_open);
                if scene.naming_transition.is_none() { break; }
                assert!(!scene.oak_box);
            }
            assert!(saw_black && saw_in); assert!(scene.naming_transition.is_none());
            assert!(scene.name_entry.is_none()); assert!(scene.oak_box);
            assert_eq!(scene.revealed, IntroScene::fresh_print_reveal());
            assert_eq!(scene.name_confirm_wait, 25);
            assert_eq!(scene.page, IntroScene::page_texts().len() + if rival_entry { 2 } else { 0 });
            assert_eq!(if rival_entry { &rival } else { &player }, "RED");
        }
    }

    #[test]
    fn intro_rival_remembrance_needs_one_prompt_press_then_automatically_restores_player() {
        for female in [false, true] {
            for speed in 0..=2 {
                let mut scene = IntroScene::new(); let n = IntroScene::page_texts().len();
                scene.page = n+3; scene.player_female = female; scene.rival_shift = 60;
                scene.oak_box = true; scene.revealed = usize::MAX;
                let mut player = "RED".to_string(); let mut rival = "GREEN".to_string();
                let mut rng = EncounterRng::new(0); let mut sfx = crate::sfx::SfxBus::default();
                for _ in 0..20 {
                    scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
                    assert!(scene.rival_player_transition.is_none()); assert_eq!(scene.page, n+3);
                }
                let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
                scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
                assert!(scene.turn_pending);
                let mut started = false;
                for _ in 0..200 {
                    input.begin_frame(); // A remains held; no further fresh input.
                    scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
                    started |= scene.rival_player_transition.is_some();
                    if scene.page == n+4 { break; }
                    assert_eq!(scene.page, n+3); assert!(scene.finale.is_none());
                }
                assert!(started); assert_eq!(scene.page, n+4);
                assert_eq!(scene.sub, 0); assert_eq!(scene.revealed, IntroScene::fresh_print_reveal());
                assert_eq!(scene.rival_shift, 0); assert!(scene.oak_box); assert!(scene.finale.is_none());
            }
        }
    }

    #[test]
    fn intro_player_confirmation_waits_for_both_portrait_fades_before_grandson_text() {
        for female in [false, true] {
            let mut scene = IntroScene::new();
            let n = IntroScene::page_texts().len();
            scene.page = n; scene.player_female = female;
            scene.revealed = usize::MAX; scene.name_confirm_open = true;
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            let mut sfx = crate::sfx::SfxBus::default();
            let mut player = "RED".to_string(); let mut rival = String::new();
            let mut rng = EncounterRng::new(0);
            scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
            assert_eq!(scene.page, n); assert_eq!(scene.player_rival_transition, Some(0));
            for _ in 0..115 {
                input.begin_frame();
                scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
                assert_eq!(scene.page, n); assert!(scene.rival_choices.is_none());
            }
            input.begin_frame();
            scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
            assert!(scene.player_rival_transition.is_none()); assert_eq!(scene.page, n+1);
            assert_eq!(scene.sub, 0); assert_eq!(scene.revealed, IntroScene::fresh_print_reveal());
            assert!(scene.oak_box); assert!(!scene.name_confirm_open);
        }
    }

    #[test]
    fn intro_player_naming_waits_for_the_fade_draws_once_and_locks_the_keyboard() {
        for speed in 0..=2 {
            let mut scene = IntroScene::new(); scene.page = IntroScene::gender_page_index() + 1;
            scene.revealed = usize::MAX; scene.player_female = true; scene.oak_box = true;
            let (mut player, mut rival) = (String::new(), String::new());
            let mut rng = EncounterRng::new(0); let mut sfx = crate::sfx::SfxBus::new();
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
            for _ in 0..text_speed_per_char(speed) + 2 {
                scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
            }
            assert!(matches!(scene.naming_transition, Some(IntroNamingTransition::Out { .. })));
            assert_eq!(rng.calls(), 0, "fade begins before GetDefaultName");
            assert!(scene.name_entry.is_none());
            for _ in 0..120 {
                scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
                if let Some(entry) = &scene.name_entry {
                    assert!(entry.player_female); assert!(entry.name.is_empty(), "locked A cannot type");
                    assert_eq!(rng.calls(), 1);
                }
                if scene.naming_transition.is_none() { break; }
            }
            assert!(scene.naming_transition.is_none()); assert_eq!(rng.calls(), 1);
            scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
            assert_eq!(scene.name_entry.as_ref().unwrap().name, "A", "ready keyboard accepts a new key");
        }
    }

    #[test]
    fn intro_down_arrow_arms_eight_decrements_between_draws() {
        let frame = |clock| {
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
            draw_down_arrow(&mut fb, 16, 120, clock); fb.data
        };
        assert_eq!(frame(0), frame(8));
        assert_ne!(frame(8), frame(9));
        assert_eq!(frame(9), frame(17));
        assert_ne!(frame(17), frame(18));
        assert_eq!(frame(9), frame(27));
        assert_eq!(frame(0), frame(36));
    }

    #[test]
    fn intro_gender_choice_fades_the_selected_player_and_waits_before_the_name_prompt() {
        for female in [false, true] {
            let mut scene = IntroScene::new();
            scene.page = IntroScene::gender_page_index(); scene.gender_menu_open = true;
            scene.player_female = female; scene.revealed = usize::MAX; scene.oak_box = true;
            let (mut player, mut rival) = (String::new(), String::new());
            let mut rng = EncounterRng::new(0); let mut sfx = crate::sfx::SfxBus::new();
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
            assert_eq!(scene.player_intro_transition, Some(0));
            for _ in 0..59 {
                scene.update(&input, 1, &mut sfx, &mut player, &mut rival, &mut rng);
                assert!(scene.gender_page(), "held A cannot skip loading, fade or the parent wait");
                assert_eq!(scene.player_female, female);
                assert!(scene.name_entry.is_none());
            }
            scene.update(&InputState::default(), 1, &mut sfx, &mut player, &mut rival, &mut rng);
            assert_eq!(scene.page, IntroScene::gender_page_index() + 1);
            assert_eq!(scene.revealed, IntroScene::fresh_print_reveal());
            assert!(scene.player_intro_transition.is_none());
            assert_eq!(rng.calls(), 0, "default-name draw waits for the naming screen");
        }
    }

    #[test]
    fn intro_tell_me_fades_oak_without_an_extra_press_and_locks_input() {
        for speed in 0..=2 {
            let mut scene = IntroScene::new();
            scene.page = IntroScene::this_world_page() + 3;
            scene.oak_box = true;
            scene.revealed = usize::MAX;
            let (mut player, mut rival) = (String::new(), String::new());
            let mut rng = EncounterRng::new(0);
            let mut sfx = crate::sfx::SfxBus::new();
            for _ in 0..20 { scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng); }
            assert!(scene.gender_transition.is_none(), "final paragraph still waits for fresh A/B");
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
            for _ in 0..text_speed_per_char(speed) + 2 { scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng); }
            assert_eq!(scene.gender_transition, Some(0));
            assert!(!scene.oak_box);
            for _ in 0..96 {
                scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
                assert!(!scene.gender_page(), "A cannot bypass the portrait fade and parent wait");
            }
            scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
            assert!(scene.gender_page()); assert!(!scene.player_female);
            assert!(scene.oak_box); assert_eq!(scene.revealed, IntroScene::fresh_print_reveal());
            assert!(!scene.gender_menu_open, "options wait for the complete question and EOS");
            for _ in 0..1000 {
                scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
                if scene.gender_menu_open { break; }
            }
            assert!(scene.gender_menu_open);
            let mut down = InputState::new(); down.begin_frame(); down.press(GbButton::Down);
            scene.update(&down, speed, &mut sfx, &mut player, &mut rival, &mut rng);
            assert!(scene.player_female, "the completed menu accepts the gender choice");
        }
    }

    #[test]
    fn intro_welcome_final_turn_automatically_starts_this_world() {
        for speed in 0..=2 {
            let mut scene = IntroScene::new();
            let mut sfx = crate::sfx::SfxBus::new();
            let mut player = String::new();
            let mut rival = String::new();
            let mut rng = EncounterRng::new(0);
            scene.page = IntroScene::oak_speech_start();
            let pages = IntroScene::page_dialogue(scene.page).unwrap();
            assert_eq!(pages.last().unwrap().char_len(), 0, "original welcome has a trailing paragraph end");
            scene.sub = pages.len() - 2;
            scene.revealed = pages[scene.sub].char_len();
            // Waiting at the final visible paragraph does not skip its prompt.
            for _ in 0..20 {
                scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
            }
            assert_eq!(scene.page, IntroScene::oak_speech_start());
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            scene.update(&input, speed, &mut sfx, &mut player, &mut rival, &mut rng);
            assert!(scene.turn_pending);
            let per = text_speed_per_char(speed);
            for _ in 0..per {
                scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
                assert_eq!(scene.page, IntroScene::oak_speech_start(), "pending paragraph turn keeps the old window");
            }
            scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
            assert_eq!(scene.page, IntroScene::oak_speech_start(), "EOS is read after the task callback");
            scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
            assert_eq!(scene.page, IntroScene::this_world_page(), "next task callback needs no second A");
            assert_eq!(scene.sub, 0);
            assert_eq!(scene.revealed, IntroScene::fresh_print_reveal());
            for _ in 0..200 {
                scene.update(&InputState::default(), speed, &mut sfx, &mut player, &mut rival, &mut rng);
                if scene.nidoran.is_some() { break; }
            }
            assert!(scene.nidoran.is_some(), "This world also hands off to the release task without input");
        }
    }

    #[test]
    fn intro_final_message_exits_without_another_button_and_cannot_skip_animation() {
        for female in [false, true] {
            let mut scene = IntroScene::new();
            scene.page = IntroScene::page_texts().len() + 4;
            scene.player_female = female;
            let mut player = String::from("LEAF");
            let mut rival = String::from("GREEN");
            let text = scene.current_text(&IntroScene::page_texts(), &player, &rival).unwrap();
            let pages = Dialogue::new(&text).pages;
            scene.sub = pages.len() - 1;
            scene.revealed = pages.last().unwrap().char_len();
            let mut sfx = crate::sfx::SfxBus::new();
            let mut rng = EncounterRng::new(0);
            // Even a fresh A cannot turn the final EOS into an immediate exit.
            let mut a = InputState::new(); a.begin_frame(); a.press(GbButton::A);
            assert!(scene.update(&a, 1, &mut sfx, &mut player, &mut rival, &mut rng).is_none());
            assert!(scene.finale.is_none());
            for _ in 0..30 {
                assert!(scene.update(&InputState::default(), 1, &mut sfx, &mut player, &mut rival, &mut rng).is_none());
            }
            assert!(scene.finale.is_none(), "EOS and the original 30-frame music timer precede animation");
            for _ in 0..10 {
                scene.update(&InputState::default(), 1, &mut sfx, &mut player, &mut rival, &mut rng);
                if scene.finale.is_some() { break; }
            }
            assert!(scene.finale.is_some(), "no additional button is needed");
            for _ in 0..100 {
                assert!(scene.update(&a, 1, &mut sfx, &mut player, &mut rival, &mut rng).is_none(), "input cannot bypass the shrink");
            }
            assert_eq!(scene.finale.as_ref().unwrap().affine(), (546, 819));
            assert_eq!(scene.finale.as_ref().unwrap().white_shown, 16);
            let mut result = None;
            for _ in 0..200 {
                result = scene.update(&InputState::default(), 1, &mut sfx, &mut player, &mut rival, &mut rng);
                if result.is_some() { break; }
            }
            assert_eq!(result, Some((player.clone(), rival.clone(), female)));
            assert_eq!(scene.finale.as_ref().unwrap().portrait_black.as_ref().unwrap().bg_coeff(), 16);
        }
    }

    #[test]
    fn intro_bedroom_arrival_keeps_controls_locked_through_both_palette_banks() {
        let mut g = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
        g.enter_map("PalletTown_PlayersHouse_2F", 6, 6);
        g.new_game_arrival = Some(NewGameArrival::new());
        g.set_player_facing(Direction::Up); // FirstWarpIn's turn precedes the PLAYER sprite callback
        let mut down = InputState::new(); down.begin_frame(); down.press(GbButton::Down);
        for _ in 0..11 {
            g.update(&down);
            assert_eq!(g.actor.tile(), (6, 6));
            assert_eq!(g.player_animation.image, 1, "locked field callbacks still show the north-facing pose");
            assert_eq!(g.new_game_arrival.as_ref().unwrap().coefficients(), (16, 16));
        }
        g.update(&down);
        assert_eq!(g.new_game_arrival.as_ref().unwrap().coefficients(), (16, 16));
        g.update(&down);
        assert_eq!(g.new_game_arrival.as_ref().unwrap().coefficients(), (14, 16));
        g.update(&down);
        assert_eq!(g.new_game_arrival.as_ref().unwrap().coefficients(), (14, 14));
        for _ in 0..40 {
            if g.new_game_arrival.is_none() { break; }
            g.update(&down);
            assert_eq!(g.actor.tile(), (6, 6));
        }
        assert!(g.new_game_arrival.is_none(), "control resumes after the original finishing tail");
        g.update(&down);
        assert_eq!(g.actor.facing(), Direction::Down, "direction input resumes after arrival");
        for _ in 0..10 { g.update(&down); }
        assert!(g.actor.is_moving(), "walking resumes after its normal turning beat");
    }

    /// M910: `Task_OakSpeech_ReleaseNidoranFFromPokeBall` 那一段自己的节拍
    /// （src/oak_speech.c:1166-1196）—— 球建在 (100, 66)、`delay = 32`，第 32 帧
    /// 球开 + 精灵出场 + 打印「…is inhabited…」+ `PlayCry_Normal`，精灵每帧往
    /// (96, 96) 飞 4/128、`sTrigIdx` 到 128 那一格落位，白闪那两趟淡的拐点，
    /// 以及 `tTimer` 那道 96 帧的门。真机逐帧读数见 docs/regression-m910 §1。
    #[test]
    fn the_nidoran_release_walks_the_roms_chain() {
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        let mut pname = String::new();
        let mut rname = String::new();
        // 页面 7（"This world…$"）那个消息印满的下一帧：`$` 那个读还要 `per` 帧，
        // 链在它下一帧起（`Task_OakSpeech_ThisWorld` → `…ReleaseNidoranF…`）。
        scene.page = IntroScene::this_world_page();
        scene.sub = 0;
        scene.revealed = IntroScene::page_dialogue(scene.page).unwrap()[0].char_len();
        // 四个字一句（新档默认 MID）：最后那个字那一帧之后再数 `per` = 4 帧的
        // `$` 读，链在第 6 帧起。
        for i in 0..4 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            assert_eq!(scene.printer_finish, Some(4 - i), "the `$` read still owes");
            assert!(scene.nidoran.is_none(), "no chain yet");
        }
        scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert_eq!(scene.printer_finish, Some(0), "the `$` read landed");
        assert!(scene.nidoran.is_none(), "and the release waits one more frame");
        scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert_eq!(
            scene.nidoran.as_ref().map(|n| n.frame),
            Some(0),
            "the release is the frame after the `$` read"
        );
        // 一帧一帧走满整段（72 帧 = 现身 → 白闪走完），每一帧都记下来。
        let mut ball = Vec::new();
        let mut mon = Vec::new();
        let mut fade = Vec::new();
        // 球开那一帧的声音也一并记：`AnimateBallOpenParticlesForPokeball` 与
        // `StartSpriteAnim(sprite, 1)` 在同一趟回调里（src/pokeball.c:1052-1075），
        // 它尾巴上的 `PlaySE(SE_BALL_OPEN)` 是同步的
        // （src/battle_anim_special.c:1438）—— 所以声音落在**画面换过去的那一帧**上，
        // 粒子那台任务才是下一帧（M920）。
        let mut open_cues = Vec::new();
        for i in 0..SCENE_CHAIN_FRAMES {
            let n = scene.nidoran.as_ref().expect("the chain is running");
            ball.push(n.ball_frame());
            mon.push(n.mon());
            fade.push(n.fade());
            let before = sfx.total();
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            let new: Vec<&str> = sfx
                .recent()
                .iter()
                .rev()
                .take((sfx.total() - before) as usize)
                .map(|e| e.name.as_ref())
                .collect();
            if new.contains(&"SE_BALL_OPEN") {
                open_cues.push(i + 1);
            }
        }
        assert_eq!(
            open_cues,
            vec![Nidoran::OPEN as usize],
            "一记开球声，就在画面换开的那一帧"
        );
        // 球：闭着 33 帧（0..32）→ 开（1）五帧 → 之后没有了 —— `sBallAnimSeq1` 的
        // 第二格 `FRAME(8, 5)` 读的是 `gBallGfx_Poke` 的**第三帧，整张透明**
        // （开场这条 `CreatePokeballSpriteToReleaseMon` 不调 `LoadBallGfx`，那条
        // 才会把带红盖的 `gOpenPokeballGfx` 盖上去 —— 对战里才有壳）。
        assert_eq!(ball[0], Some(0), "the closed ball lands on the release frame");
        assert_eq!(ball[32], Some(1), "`StartSpriteAnim(sprite, 1)` on the delay's zero");
        assert_eq!(ball[36], Some(1), "the opening frame holds five frames");
        assert_eq!(ball[37], None, "then the ROM's own third frame, which is blank");
        assert_eq!(ball[42], None, "…for five frames (the sprite itself outlives it)");
        assert_eq!(ball[43], None, "and the sprite goes invisible");
        // 精灵：球开之前 `invisible`；第 32 帧在球上（40/256），之后每帧离 4/128
        // 并长大 18/256；`sTrigIdx` 到 128 那一格（第 65 帧）落 (96, 96)。
        assert!(mon[0].is_none() && mon[31].is_none(), "the mon waits for the ball");
        assert_eq!(mon[32], Some((100, 66, 0, 0, 40)), "it comes out of the ball's spot");
        assert_eq!(mon[33], Some((100, 66, 0, 0, 58)), "and grows 18/256 a frame");
        // `trigIdx = 4 * (frame - 33)`：`sine = -(gSineTable[trigIdx] / 8)`。
        let sine12 = -(firered_data::trig::sine_table()[12] as i32) / 8;
        assert_eq!(mon[36].map(|m| (m.0, m.1, m.2, m.3)), Some((100, 68, sine12, sine12)));
        assert_eq!(mon[44].map(|m| m.4), Some(256), "twelve frames of growth: 40 + 18*12");
        assert_eq!(mon[65], Some((96, 96, 0, 0, 256)), "`sTrigIdx` 128: it lands");
        assert_eq!(mon[71], Some((96, 96, 0, 0, 256)), "and stays there");
        // 白闪：第 32 帧起那条 `BeginNormalPaletteFade(…, 0, 0, 16, RGB_WHITE)`
        // （BG 先走、OBJ 慢一帧），第 47 帧 BG 到 16、48 帧 OBJ 到 16，白屏八帧后
        // `Task_FadeMon_ToNormal` 在 `!active` 的下一帧起那条回程。
        assert_eq!(fade[32], (0, 0), "the fade's own first pass writes y = 0");
        assert_eq!(fade[33], (2, 0), "the BG bank steps first");
        assert_eq!(fade[34], (2, 2), "the OBJ bank one frame behind");
        assert_eq!(fade[47], (16, 14), "the BG bank is white first");
        assert_eq!(fade[48], (16, 16), "the OBJ bank one frame behind it");
        assert_eq!(fade[54], (16, 16), "`Task_FadeMon_ToNormal` starts the way back");
        assert_eq!(fade[55], (14, 16), "whose first visible step is the BG bank's");
        assert_eq!(fade[71], (0, 0), "and it lands at the end of the window");
        // 页面与那台打印机：第 32 帧 `tTimer == 32` ⇒ 打印「…is inhabited…」
        // （盒子 + 第一个字同帧）并叫一声 `PlayCry_Normal(INTRO_SPECIES, 0)`。
        assert_eq!(scene.page, IntroScene::this_world_page() + 1, "the message landed");
        assert!(
            sfx.recent().iter().any(|e| e.id == firered_data::cries::cry("NIDORAN_F")
                .map(|c| c.cry_id)
                .unwrap_or(0)),
            "the cry fired"
        );
    }

    /// 上面那条链自己在跑的那一段有多长（现身那一帧起算）：
    /// 0..32 球闭着、32 球开、33..64 精灵飞出去、65 落位、66..71 白闪的回程走完。
    const SCENE_CHAIN_FRAMES: usize = 72;

    /// M922: 链跑过 `SCENE_CHAIN_FRAMES` 之后的那一段（精灵还在场上，直到
    /// 「I study POKéMON」那页才回收）。`Task_FadeMon_ToNormal` 把系数从 16 一路减到
    /// 0 就**停在 0**，所以 `mon_tint` 必须是饱和减：`16 - (frame - 55)` 在第 72 帧
    /// 就是一次 u32 下溢 —— debug/`overflow-checks` 下 panic（用户在 `cargo run` 里
    /// 撞到的 `attempt to subtract with overflow`，game.rs:6208），release 下绕成
    /// 255 的系数、颜色全错。上面那条链只走满 72 帧，`intro_nidoran` 那台场景也只有
    /// 72 帧，所以两边都没照到这一段。
    #[test]
    fn the_nidoran_tint_saturates_past_the_white_flash() {
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        let mut pname = String::new();
        let mut rname = String::new();
        scene.page = IntroScene::this_world_page();
        scene.sub = 0;
        scene.revealed = IntroScene::page_dialogue(scene.page).unwrap()[0].char_len();
        // 走到链自己的第 80 帧（白闪回程早走完、系数该停在 0 上了）。
        let mut guard = 0;
        while scene.nidoran.as_ref().map(|n| n.frame).unwrap_or(0) < 80 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            guard += 1;
            assert!(guard < 200, "the chain reached its own frame 80");
        }
        assert!(
            scene.nidoran.as_ref().is_some_and(|n| n.mon().is_some()),
            "the mon is on the field"
        );
        // …再走 200 帧（那页要等玩家按键才翻，精灵就这么一直挂着）：系数不许跑出
        // 16 之外 —— 这一段正是旧写法下 `16 - (frame - 55)` 会下溢的区间。
        let mut over_fade: Vec<(u32, bool, u8)> = Vec::new();
        for _ in 0..200 {
            let n = scene.nidoran.as_ref().expect("the mon is still on the field");
            let (pink, c) = n.mon_tint();
            over_fade.push((n.frame, pink, c));
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert!(
            over_fade.iter().all(|&(_, _, c)| c <= 16),
            "the coefficient never leaves its own 16: {:?}",
            over_fade.iter().filter(|&&(_, _, c)| c > 16).collect::<Vec<_>>()
        );
        // 走到这一段的每一帧都落在 0 上（粉那一半与白那一半都是"不混"）。
        let late: Vec<(u32, bool, u8)> =
            over_fade.iter().copied().filter(|&(f, _, _)| f >= 88).collect();
        assert!(!late.is_empty(), "the window has late frames: {over_fade:?}");
        assert!(
            late.iter().all(|&(_, _, c)| c == 0),
            "past MON_FADE_START + 16 the tint is flat at 0: {late:?}"
        );
        assert!(
            scene.nidoran.as_ref().is_some_and(|n| n.mon().is_some()),
            "…and the mon is still drawn there"
        );
    }

    /// M909: the opening's own music and selection beeps (src/oak_speech.c):
    /// `PlaySE(SE_SELECT)` on every Controls Guide and Pikachu press, the
    /// Pikachu page load's `PlayBGM(MUS_NEW_GAME_INTRO)` (:948), the exit
    /// case's `PlayBGM(MUS_NEW_GAME_EXIT)` (:1054) and `Task_OakSpeech_Init`'s
    /// `PlayBGM(MUS_ROUTE24)` (:1109). The frames those land on are the chains'
    /// own — the same ones docs/regression-m901/m902 measure frame by frame.
    #[test]
    fn the_intro_plays_the_roms_music_and_selection_beeps() {
        fn step(
            scene: &mut IntroScene,
            sfx: &mut crate::sfx::SfxBus,
            input: &InputState,
            pname: &mut String,
            rname: &mut String,
            fired: &mut Vec<(String, u32)>,
        ) {
            sfx.frame_tick();
            scene.update(input, 1, sfx, pname, rname, &mut EncounterRng::new(0));
            let frame = sfx.frame();
            for n in sfx.names_on(frame) {
                fired.push((n.to_string(), frame));
            }
        }
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        let mut sfx = crate::sfx::SfxBus::new();
        let (mut pname, mut rname) = (String::new(), String::new());
        let mut fired: Vec<(String, u32)> = Vec::new();
        let mut idle = InputState::new();
        let mut press = InputState::new();
        press.begin_frame();
        press.press(GbButton::A);
        // Walk the section: a press whenever no chain owns the clock, until the
        // Oak speech's first message has printed.
        for _ in 0..6000 {
            let chained = scene.exit.is_some()
                || scene.guide_exit.is_some()
                || scene.guide_flip.is_some()
                || scene.turn_pending;
            if !chained && scene.page < IntroScene::oak_speech_start() {
                step(&mut scene, &mut sfx, &press, &mut pname, &mut rname, &mut fired);
            } else if scene.page >= IntroScene::oak_speech_start() && scene.oak_box {
                break;
            } else {
                step(&mut scene, &mut sfx, &mut idle, &mut pname, &mut rname, &mut fired);
            }
        }
        let names: Vec<&str> = fired.iter().map(|(n, _)| n.as_str()).collect();
        let at = |n: &str| fired.iter().find(|(name, _)| *name == n).map(|(_, f)| *f);
        assert_eq!(
            names.iter().filter(|n| **n == "SE_SELECT").count(),
            6,
            "three guide pages and three Pikachu pages, one beep a press: {names:?}"
        );
        assert!(at("MUS_NEW_GAME_INTRO").is_some(), "the Pikachu load's tune");
        assert!(at("MUS_NEW_GAME_EXIT").is_some(), "the exit case's tune");
        assert!(at("MUS_ROUTE24").is_some(), "the Oak speech's tune");
        // The two chain tunes' own order, and the SEs before them.
        let intro_at = at("MUS_NEW_GAME_INTRO").unwrap();
        let exit_at = at("MUS_NEW_GAME_EXIT").unwrap();
        let route_at = at("MUS_ROUTE24").unwrap();
        assert!(
            intro_at < exit_at && exit_at < route_at,
            "the section's three tunes in chain order: {fired:?}"
        );
        assert_eq!(
            fired.iter().filter(|(n, _)| *n == "SE_SELECT").filter(|(_, f)| *f > intro_at).count(),
            3,
            "the three Pikachu presses beep after the section's own tune"
        );
    }

    /// M612: the gender question — the BOY/GIRL window comes up with the
    /// message (`sIntro_WindowTemplates[WIN_INTRO_BOYGIRL]` = (18,9) 9x4) and
    /// the answer picks the portrait the speech goes on with.
    #[test]
    fn the_gender_question_answers_with_the_window() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        let texts = IntroScene::page_texts();
        let gender_page = texts
            .iter()
            .position(|t| t.starts_with("Now tell me. Are you a boy?"))
            .expect("the gender question is one of the pages");
        scene.page = gender_page;
        let mut pname = String::new();
        let mut rname = String::new();
        // Wait the typewriter out, then the window is up: DOWN picks GIRL.
        for _ in 0..(IntroScene::page_len(&texts[gender_page]) * 4 + 8) {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert!(scene.gender_page(), "the question is up");
        assert!(!scene.player_female, "BOY is the default");
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Down);
        scene.update(&input, 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert!(scene.player_female, "DOWN picks GIRL");
        assert_eq!(scene.page, gender_page, "and the page does not turn yet");
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        scene.update(&input, 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert_eq!(scene.page, gender_page, "A starts the portrait transition before the next prompt");
        assert_eq!(scene.player_intro_transition, Some(0));
        for _ in 0..59 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            assert_eq!(scene.page, gender_page, "portrait loading, fade and parent wait keep the gender page");
            assert!(scene.player_female);
        }
        scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert_eq!(scene.page, gender_page + 1, "the prompt follows the complete portrait transition");
    }

    /// M903: a guide page turn walks the ROM's own chain (`Task_ControlsGuide_
    /// HandleInput` → `ChangePage` → `LoadPage`, src/oak_speech.c:839-890) — a
    /// fade to the *text window's backdrop* in six three-unit steps two frames
    /// apart (the negative delay is what makes `deltaY` 3), the new page on
    /// frame 28 with its top bar eight frames earlier, and the walk back with
    /// input only coming round on frame 46. The frames are the ones the ROM's
    /// own drives measure (docs/regression-m903 §1); the coefficients are
    /// `crate::fade::PaletteFade`'s two banks.
    #[test]
    fn a_guide_page_turn_walks_the_roms_chain() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.guide_flip = Some(GuideFlip::new(1));
        let mut seen = Vec::new();
        for _ in 0..GuideFlip::INPUT + 3 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut String::new(), &mut String::new(), &mut EncounterRng::new(0));
            let (bg, obj) = scene.guide_flip_fade().unwrap_or((0, 0));
            let bar = scene.guide_flip.map(|f| f.bar_page(scene.page));
            seen.push((scene.guide_flip.map(|f| f.frame), scene.page, bg, obj, bar));
        }
        let frames: Vec<(Option<u32>, usize, u8, u8, Option<usize>)> = seen;
        // The press frame itself: armed, nothing drawn yet, still page 1.
        assert_eq!(frames[0], (Some(1), 0, 0, 0, Some(0)));
        // The fade out: BG on the even frames, OBJ one frame behind, three a
        // step — 3, 3, 6, 6 … 16.
        assert_eq!(
            frames[1..13].iter().map(|f| (f.2, f.3)).collect::<Vec<_>>(),
            [
                (3, 0),
                (3, 3),
                (6, 3),
                (6, 6),
                (9, 6),
                (9, 9),
                (12, 9),
                (12, 12),
                (15, 12),
                (15, 15),
                (16, 15),
                (16, 16),
            ],
        );
        // The top bar turns on frame 20 — the page itself only on 28 (the
        // `LoadPage` frame), and the page stays the old one until then.
        assert_eq!(frames[19].4, Some(1), "the bar carries the new page on 20");
        assert_eq!(frames[19].1, 0, "but the page has not turned yet");
        assert_eq!(frames[27].1, 1, "the new page lands on frame 28");
        assert_eq!(frames[27].2, 16, "in the dark: its fade starts there");
        // The walk back: 13, 13, 10, 10 … 0 on frame 41.
        assert_eq!(
            frames[29..41].iter().map(|f| (f.2, f.3)).collect::<Vec<_>>(),
            [
                (13, 16),
                (13, 13),
                (10, 13),
                (10, 10),
                (7, 10),
                (7, 7),
                (4, 7),
                (4, 4),
                (1, 4),
                (1, 1),
                (0, 1),
                (0, 0),
            ],
        );
        // The finishing tail: the chain hands input back on frame 47 (the
        // walk's `active` falls on 46), and the page is the new one.
        assert_eq!(frames[45].0, Some(46), "still the chain's on 46");
        assert_eq!(frames[46], (None, 1, 0, 0, None), "input comes back on 47");
    }

    /// M903: the ROM's page turn is `Task_ControlsGuide_LoadPage`'s walk toward
    /// `GetTextWindowPalette(2)[15]` — the guide's own blue, not black — and
    /// `PALETTES_OBJECTS | 0xDFFF` clears exactly one BG palette (13), the one
    /// the top bar and the two divider rules are drawn with. So a frame in the
    /// middle of the turn has the content at the backdrop colour while the top
    /// bar's own rows and the 8-pixel rules at y 16..23 / 152..159 keep theirs.
    #[test]
    fn a_guide_page_turn_leaves_the_palette_13_bands_alone() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.guide_flip = Some(GuideFlip::new(1));
        // Walk to the middle of the fade out: the screen is entirely backdrop
        // by frame 14.
        for _ in 0..14 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut String::new(), &mut String::new(), &mut EncounterRng::new(0));
        }
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        scene.draw(&mut fb, "RED", "BLUE");
        let backdrop = Rgba::rgb(0, 123, 198); // BLEND5 = (0, 15, 24) expanded
        // The bar's rows are its own (palette 13 is not blended): the row the
        // text sits on still carries the white.
        let bar = (0..16)
            .flat_map(|y| (0..SCREEN_W as u32).map(move |x| (x, y)))
            .filter(|(x, y)| fb.get_pixel(*x, *y).unwrap() != backdrop)
            .count();
        assert!(bar > 0, "the top bar is not blended away");
        // …and so are the two rules' rows: the divider tile is palette 13 too.
        for y in [16u32, 17, 18, 157, 158, 159] {
            let row = (0..SCREEN_W as u32)
                .filter(|x| fb.get_pixel(*x, y).unwrap() != backdrop)
                .count();
            assert!(row > 0, "row {y} is a palette-13 band and must not dim");
        }
        // Everything between them (the icon art and the page's own windows) is
        // the backdrop colour by now.
        let content = (24..152u32)
            .flat_map(|y| (0..SCREEN_W as u32).map(move |x| (x, y)))
            .filter(|(x, y)| fb.get_pixel(*x, *y).unwrap() != backdrop)
            .count();
        assert_eq!(content, 0, "the blended band is the backdrop colour");
    }

    /// `Task_NewGameScene`（src/oak_speech.c:708-795）：`StartNewGameScene` 之后
    /// 的 11 格，每帧一格（case 6 等背景图的 LZ 解压，多停 5 帧）。这一屏在
    /// case 10 的 `VBlankCB_NewGameScene`（第一次 `TransferPlttBuffer`）之前
    /// 只有底色 —— 上一屏留下的那份，再叠主菜单还没清掉的 `BLDY = 7`。
    ///
    /// 无存档那条路（PAL RAM 里是 CRY 留下的陈旧白）：灰 3 帧（白被压暗）→
    /// 白 12 帧 → case 10 的搬运 → 黑（交棒给 Controls Guide）→ 从黑 8 步淡入。
    #[test]
    fn the_new_game_scene_runs_its_eleven_states() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.start_intro_with_backdrop(crate::title::RGB_WHITE); // 无存档那条路的陈旧白
        let mut ng = g.new_game.take().unwrap();

        // 一格一格走：记下每帧画出来的那个颜色（整屏一个色）。
        let mut screens = Vec::new();
        let mut states = Vec::new();
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        for _ in 0..16 {
            let before = ng.state;
            ng.tick(&mut g.sfx);
            states.push((before, ng.state));
            fb.clear(Rgba::BLACK);
            ng.draw(&mut fb);
            screens.push(fb.get_pixel(120, 80).unwrap());
            if ng.handed_over {
                break;
            }
        }
        // 格序：0..6 每帧一格，case 6 停 6 帧（`FreeTempTileDataBuffersIfPossible`），
        // 7/8/9/10 再各一帧。
        let want: Vec<(u32, u32)> = vec![
            (0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6),
            (6, 6), (6, 6), (6, 6), (6, 6), (6, 6),
            (6, 7), (7, 8), (8, 9), (9, 10), (10, 0),
        ];
        assert_eq!(states, want, "gMain.state 一格一格走");
        assert!(ng.handed_over, "case 10 办完（gTasks[func] = Task_ControlsGuide_HandleInput）");
        assert_eq!(ng.state, 0, "case 10 把 gMain.state 归零");
        assert_eq!(
            (ng.backdrop_buffered, ng.backdrop_shown),
            (RGB_BLACK, crate::title::RGB_WHITE),
            "case 7 压黑的是缓冲（搬运要等 case 10 的 VBlank，下一帧才落到 PAL RAM）"
        );
        assert!(
            g.sfx.names_on(g.sfx.frame()).iter().any(|n| *n == "MUS_NEW_GAME_INSTRUCT"),
            "case 10 起 MUS_NEW_GAME_INSTRUCT"
        );

        // 屏幕：灰 3 帧（陈旧白 + 主菜单留下的 BLDY 7）→ 白 12 帧（case 2 清了
        // BLDCNT；case 7 只压黑了调色板缓冲，搬运要等 case 10）。
        let grey = Rgba::new(144, 143, 143, 255);
        assert_eq!(&screens[0..3], &[grey, grey, grey], "菜单那层压暗到 case 2 之后");
        assert!(
            screens[3..16].iter().all(|c| *c == Rgba::WHITE),
            "白 13 帧：case 2 清了 BLDCNT 之后，到 case 10 的搬运之前"
        );

        // 交棒：把办完的状态机交回游戏，下一帧它走 `handed` 那一支 —— 建
        // Controls Guide、入场淡入从系数 16（整屏黑）起，每两帧降 2；屏幕上
        // 看到的那份慢一帧（ROM 的调色板写在下一帧的 VBlank 才搬）。
        g.new_game = Some(ng);
        let mut shown = Vec::new();
        let mut screens_after = Vec::new();
        for _ in 0..8 {
            let mut input = InputState::default();
            g.update(&mut input);
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            screens_after.push(fb.get_pixel(120, 80).unwrap());
            shown.push(g.intro.as_ref().map(|i| i.guide_entry_shown));
        }
        assert_eq!(
            shown,
            vec![Some(16), Some(16), Some(14), Some(14), Some(12), Some(12), Some(10), Some(10)],
            "从黑 8 步淡入"
        );
        assert_eq!(screens_after[0], Rgba::BLACK, "第一帧整屏黑");
        assert_eq!(screens_after[1], Rgba::BLACK, "第二帧还是");
        assert!(
            screens_after[4].b > screens_after[3].b,
            "第三拍起往 Controls Guide 的蓝里走"
        );
        assert!(g.new_game.is_none(), "状态机交棒之后就撤了");
        // 那 11 格**也是过场自己的屏幕**：它把这一帧从 `update()` 里拿走、输入
        // 吞掉，所以 `debug_state()` 的 `mode` 必须报 `intro` —— 否则抓状态的
        // 驱动（`playthrough_frlg.py` 的 m01）会在这 11 帧上看到假的"已回到场地"
        // 而提前收工（M852 的回归，M853 后补）。
        let mut g2 = FireRedGame::new("PalletTown").unwrap();
        g2.start_intro();
        for _ in 0..3 {
            let mut input = InputState::default();
            g2.update(&mut input);
            assert_eq!(g2.debug_state()["mode"], "intro", "11 格里的 mode");
        }
        let intro = g.intro.as_ref().unwrap();
        assert_eq!(
            intro.guide_frames,
            NEW_GAME_GUIDE_HEAD_START + 8,
            "光标/闪动的时钟从 case 7 就在走（起步偏移）"
        );
    }

    /// M608: the controls guide's and the Pikachu pages' text is printed with
    /// `speed = 0` (`AddTextPrinterParameterized4(…, 0, …)`,
    /// src/oak_speech.c:803/967/1026): the whole message is rendered in the
    /// frame the printer is created. The Oak speech passes the OPTIONS text
    /// speed instead and types out.
    #[test]
    fn the_guide_and_pikachu_pages_print_instantly() {
        let texts = IntroScene::page_texts();
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = GUIDE_PAGES - 1; // the last guide screen
        scene.update(&InputState::default(), 1, &mut sfx, &mut String::new(), &mut String::new(), &mut EncounterRng::new(0));
        assert_eq!(
            scene.revealed,
            IntroScene::page_len(&texts[GUIDE_PAGES - 1]),
            "a guide page lands fully printed"
        );
        scene.page = IntroScene::oak_speech_start() - 1; // a Pikachu page
        scene.revealed = 0;
        scene.update(&InputState::default(), 1, &mut sfx, &mut String::new(), &mut String::new(), &mut EncounterRng::new(0));
        assert_eq!(
            scene.revealed,
            IntroScene::page_len(&texts[IntroScene::oak_speech_start() - 1]),
            "a Pikachu page lands fully printed too"
        );
        scene.page = IntroScene::oak_speech_start(); // the speech
        scene.revealed = 0;
        scene.type_acc = 0;
        scene.update(&InputState::default(), 1, &mut sfx, &mut String::new(), &mut String::new(), &mut EncounterRng::new(0));
        assert!(scene.revealed <= 1, "the Oak speech types instead");
    }

    /// M900: the intro's own printer runs on the *shared* beat. The Oak
    /// speech's pages print through `OakSpeechPrintMessage` →
    /// `AddTextPrinterParameterized2(…, sOakSpeechResources->textSpeed, …)`,
    /// i.e. the same `RenderText` the field box drives, at the same OPTIONS
    /// text speed (`GetTextSpeedSetting()`, src/oak_speech.c:761) — so a glyph
    /// every `per` frames and `per - 1` extra at a `\n`. What the port had
    /// wrong on both counts is what the `intro_typing` oracle scene gates
    /// (docs/regression-m900):
    ///
    /// * a *fresh* print puts its first glyph on the page's own frame, the one
    ///   the message's box lands on (`fresh_print_reveal`) — the port used to
    ///   wait a whole `per`;
    /// * the `\n` costs `per - 1` frames, the beat the field box measured in
    ///   M899 (`line_break_frames` / `Page::newline_breaks_after`).
    #[test]
    fn the_intro_printer_keeps_the_shared_beat() {
        /// The frame each glyph lands on, relative to the page's own frame
        /// (which is the message's box frame and carries glyph 0).
        fn glyph_frames(speed: u8, text: &str) -> Vec<usize> {
            let pages = Dialogue::new(text).pages;
            let mut scene = IntroScene::new();
            let mut sfx = crate::sfx::SfxBus::new();
            scene.revealed = IntroScene::fresh_print_reveal();
            let per = text_speed_per_char(speed);
            let mut frames = vec![0usize];
            for frame in 1..400 {
                let before = scene.revealed;
                scene.tick_printer(&pages, per);
                if scene.revealed != before {
                    frames.push(frame);
                }
            }
            frames
        }
        let text = "Hello, there!\\nGlad to meet you!";
        let page = &Dialogue::new(text).pages[0];
        assert_eq!(page.char_len(), 30, "thirteen glyphs, the `\\n`, seventeen");
        assert_eq!(page.newline_breaks_after(13), 1, "the break sits after the '!'");
        assert_eq!(page.newline_breaks_after(12), 0, "…and not before it");
        // MID — the new game's default option (`SetDefaultOptions`,
        // src/new_game.c:62) and the speed the oracle scene runs at: the box
        // frame carries the 'H', the '!' is the twelfth glyph on 48, and the
        // second line's 'G' lands seven frames after it (`2 * per - 1`: the
        // break's own three on top of the four-frame beat).
        let mid = glyph_frames(1, text);
        assert_eq!(&mid[..5], &[0, 4, 8, 12, 16], "a glyph every `per` frames");
        assert_eq!(mid[12], 48, "the first line's last glyph");
        assert_eq!(mid[13], 55, "the break costs `per - 1` = 3 frames");
        assert_eq!(mid[14], 59, "then the beat resumes");
        // SLOW: the same shape at eight frames a glyph, the break seven.
        let slow = glyph_frames(0, text);
        assert_eq!(&slow[..3], &[0, 8, 16]);
        assert_eq!(slow[12], 96);
        assert_eq!(slow[13], 96 + 8 + 7);
        // FAST (`per` = 1): `line_break_frames(1)` is 0, and the decomp's
        // `delayCounter && textSpeed` short-circuit lets the break pass in the
        // frame it is read — one glyph a frame, breaks included.
        let fast = glyph_frames(2, text);
        assert_eq!(fast, (0..30).collect::<Vec<usize>>(), "one glyph a frame");
        // …and the whole thing through the exit chain, which is the way the
        // speech's first page is reached since M901: the chain's print frame
        // (288) is the box's own frame and its first glyph is already up on it.
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start() - 1; // a Pikachu page
        scene.exit = Some(PikaExit::new());
        let (mut pname, mut rname) = (String::new(), String::new());
        for _ in 0..PikaExit::PRINT {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert_eq!(scene.revealed, 1, "the box's frame carries the first glyph");
        assert!(scene.exit.is_none(), "the chain handed over to the printer");
        for _ in 0..3 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert_eq!(scene.revealed, 1, "the second glyph waits `per` frames");
        scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert_eq!(scene.revealed, 2, "and lands on the fourth");
    }

    /// M901: the exit chain's own frame grid — the 289 frames the ROM spends
    /// between the press that leaves the third Pikachu page and the Oak
    /// speech's first message (`PIKACHU_INTRO_EXIT` → `Task_PikachuIntro_Clear`
    /// → `Task_OakSpeech_Init` → `Task_OakSpeech_WelcomeToTheWorld`,
    /// src/oak_speech.c:1051-1153). Every beat below was read off the ROM one
    /// frame at a time (the `intro_handoff` scene's frames,
    /// docs/regression-m901 §1) — this pins the port's own grid to those frame
    /// numbers.
    #[test]
    fn the_pika_exit_walks_the_roms_chain() {
        assert_eq!(
            (
                PikaExit::FADE_OUT,
                PikaExit::BLACK_HOLD,
                PikaExit::WELCOME_HOLD,
                PikaExit::PRINT,
                PikaExit::CURSOR_LAST
            ),
            (26, 80, 80, 289, 1)
        );
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start() - 1; // the third Pikachu page
        scene.pika_frames = 60;
        let mut a = InputState::default();
        a.press(GbButton::A);
        let (mut pname, mut rname) = (String::new(), String::new());
        // The press frame itself: the chain exists, the cursor is still up and
        // the picture has not moved (`PIKACHU_INTRO_HANDLE_INPUT` only points
        // `gMain.state` at `PIKACHU_INTRO_EXIT`).
        scene.update(&a, 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert!(scene.exit.is_some(), "the press starts the chain");
        assert!(scene.text_cursor().is_some(), "the press frame still shows it");
        assert_eq!(scene.exit_fade(), (0, 0), "and has not faded anything");
        scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert!(
            scene.text_cursor().is_some(),
            "the exit case's own frame still draws it (the OAM is a frame behind)"
        );
        scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert!(scene.text_cursor().is_none(), "frame 2: the cursor is gone");
        let mut seen = std::collections::HashMap::new();
        let mut boxes = Vec::new();
        let mut pages = Vec::new();
        for frame in 2..=PikaExit::PRINT {
            if frame > 2 {
                scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            }
            seen.insert(frame, scene.exit_fade());
            if scene.oak_box {
                boxes.push(frame);
            }
            if scene.page == IntroScene::oak_speech_start() {
                pages.push(frame);
            }
        }
        let at = |f: u32| *seen.get(&f).unwrap();
        // The count-down costs nothing: 24 frames of `tBlendTarget--` after the
        // exit case, then the fade starts writing `y` = 0 on 26.
        assert!(at(25) == (0, 0) && at(26) == (0, 0), "frame 26 starts it, dark-free");
        // Its BG half steps 2 every four frames (30, 34, … 58), the OBJ half one
        // frame behind each time (31, 35, … 59).
        assert_eq!(at(30), (2, 0), "frame 30: the BG's first step");
        assert_eq!(at(31), (2, 2), "…the OBJ's one frame later");
        assert_eq!(at(34), (4, 2), "the next BG step is four frames on");
        assert_eq!(at(58), (16, 14), "the BG bank lands on black on 58");
        assert_eq!(at(59), (16, 16), "…and the OBJ half on 59");
        // `Task_PikachuIntro_Clear` runs on 65 (`!gPaletteFade.active`): the
        // screen stays black, so every coefficient is 16 until the Oak screen's
        // own fade in starts writing.
        assert!(
            (60..=152).all(|f| at(f) == (16, 16)),
            "black from frame 59 through the 80-frame hold"
        );
        // `Task_OakSpeech_Init` loads on 146 and starts a delay-5 fade: a step
        // every seven frames, the platform's OBJ half one frame behind.
        assert_eq!(at(153), (14, 16), "frame 153: its first step");
        assert_eq!(at(154), (14, 14));
        assert_eq!(at(160), (12, 14), "seven frames a step");
        assert_eq!(at(202), (0, 2));
        assert_eq!(at(203), (0, 0), "the fade has landed");
        // Frames 209..289 are the welcome timer; the box and its first glyph
        // land on 289 (the frame the chain hands the printer over).
        assert_eq!(at(289), (0, 0), "no fade is left when the box lands");
        assert_eq!(pages.first(), Some(&146), "the Oak screen loads on 146");
        assert_eq!(boxes, vec![PikaExit::PRINT], "…and its box only on 289");
        // The chain swallows input: a press anywhere inside it moves nothing.
        let mut pname = String::new();
        let mut rname = String::new();
        let mut scene2 = IntroScene::new();
        let mut sfx2 = crate::sfx::SfxBus::new();
        scene2.page = IntroScene::oak_speech_start() - 1;
        scene2.exit = Some(PikaExit::new());
        let mut a = InputState::default();
        a.press(GbButton::A);
        for _ in 0..100 {
            sfx2.frame_tick();
            scene2.update(&a, 1, &mut sfx2, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        let _ = a;
        let ex = scene2.exit.as_ref().expect("still on the chain");
        assert_eq!(ex.frame, 100, "100 frames of A did not skip anything");
        assert_eq!(scene2.page, IntroScene::oak_speech_start() - 1, "still page 5");
    }

    /// M902: 「操作说明第 3 页按下 A → 皮卡丘第 1 页」那条链的逐帧形状 ——
    /// 淡到黑那些格（每 4 帧走 2）、黑屏那 32 帧、载入那一帧、那条淡入的格、
    /// 以及输入交回来那一帧。真机上量到的窗口帧号（窗口 0 = 按键帧的下一帧）
    /// 见 docs/regression-m902/notes.md §1.2。
    #[test]
    fn the_guide_exit_walks_the_roms_chain() {
        assert_eq!(
            (
                GuideExit::FADE_OUT,
                GuideExit::CLEAR,
                GuideExit::BLACK_HOLD,
                GuideExit::LOAD,
                GuideExit::CURSOR_LAST,
                GuideExit::INPUT
            ),
            (1, 51, 32, 84, 51, 125)
        );
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = GUIDE_PAGES - 1; // the third guide page
        scene.guide_frames = 40;
        let mut a = InputState::default();
        a.press(GbButton::A);
        let (mut pname, mut rname) = (String::new(), String::new());
        // The press frame itself: the chain exists, the page has not moved and
        // nothing is blended — the third page starts no blend at all
        // (`Task_ControlsGuide_HandleInput`'s fade is pages 1-2 only).
        scene.update(&a, 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
        assert!(scene.guide_exit.is_some(), "the press starts the chain");
        assert_eq!(scene.page, GUIDE_PAGES - 1, "the press frame keeps the page");
        assert_eq!(scene.pika_fade, 0, "…and blends nothing");
        assert!(scene.text_cursor().is_some(), "with its cursor still up");
        let mut fade = std::collections::HashMap::new();
        let mut pages = Vec::new();
        let mut cursor_gone = Vec::new();
        for frame in 1..=GuideExit::INPUT {
            scene.update(&InputState::default(), 1, &mut sfx, &mut pname, &mut rname, &mut EncounterRng::new(0));
            // 淡到黑那一段走 `pika_fade`（整屏那一遍），载入之后那条淡入走链
            // 自己那对 `(BG, OBJ)`（三块精灵与光标是 OBJ，慢一帧）—— 两个都记。
            fade.insert(
                frame,
                (
                    scene.pika_fade,
                    scene.guide_exit_fade().map(|(bg, _)| bg),
                ),
            );
            if scene.page != GUIDE_PAGES - 1 {
                pages.push((frame, scene.page));
            }
            if scene.text_cursor().is_none() {
                cursor_gone.push(frame);
            }
        }
        let at = |f: u32| *fade.get(&f).unwrap();
        // `Task_ControlsGuide_ChangePage` starts the fade to black on frame 1
        // (`y` = 0, so nothing moves yet) and its BG half steps 2 every four
        // frames — 5, 9, … 33 — with the OBJ half a frame behind each time.
        assert_eq!(at(1), (0, None), "frame 1: the fade is armed, still dark-free");
        assert_eq!(at(4), (0, None), "…and has not stepped yet");
        assert_eq!(at(5), (2, None), "frame 5: the first dark frame");
        assert_eq!(at(9), (4, None), "four frames a step");
        assert_eq!(at(33), (16, None), "frame 33: the screen is black");
        // `Task_ControlsGuide_Clear`（51）and the 32-frame `tTimer` hold: every
        // coefficient in between is 16 — the black the ROM holds while it
        // clears the guide's windows and loads the Pikachu page (84).
        assert!((34..=83).all(|f| at(f).0 == 16), "black through the hold");
        assert_eq!(pages.first(), Some(&(84, GUIDE_PAGES)), "the page loads on 84");
        assert_eq!(at(84), (0, Some(16)), "…still black (the chain's own fade in)");
        // The page's own fade in: the same delay-2 walk, first step 4 frames in
        // (88) and fully up on 116. Its pair is the chain's own (the BG half is
        // what the test reads, the OBJ half rides a frame behind it).
        assert_eq!(at(87).1, Some(16), "frame 87: the last black one");
        assert_eq!(at(88).1, Some(14), "frame 88: the first dim frame");
        assert_eq!(at(92).1, Some(12), "four frames a step");
        assert_eq!(at(116).1, Some(0), "frame 116: the page is up");
        assert!(scene.guide_exit.is_none(), "and the chain has let go");
        // `Task_ControlsGuide_Clear`'s `DestroyTextCursorSprite` lands on the
        // OAM one frame later: the guide's cursor is gone from 52.
        assert_eq!(cursor_gone.first(), Some(&(52)), "the cursor's last frame is 51");
        // The chain swallows input: 100 frames of A inside it move nothing.
        let mut scene2 = IntroScene::new();
        let mut sfx2 = crate::sfx::SfxBus::new();
        scene2.page = GUIDE_PAGES - 1;
        scene2.guide_exit = Some(GuideExit::new());
        for _ in 0..100 {
            scene2.update(&a, 1, &mut sfx2, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        let ex = scene2.guide_exit.as_ref().expect("still on the chain");
        assert_eq!(ex.frame, 100, "100 frames of A did not skip anything");
        assert_eq!(
            scene2.page,
            GUIDE_PAGES,
            "the page only moved on the chain's own load frame (84)"
        );
        // …and it lets go on `INPUT`: the frame after it is the page's own.
        for _ in 100..GuideExit::INPUT {
            scene2.update(&InputState::default(), 1, &mut sfx2, &mut pname, &mut rname, &mut EncounterRng::new(0));
        }
        assert!(scene2.guide_exit.is_none(), "frame 125 hands the page back");
        assert_eq!(scene2.page, GUIDE_PAGES, "on the Pikachu page 1");
    }

    /// M607: the Pikachu page flip's own clock — the BLDALPHA weight the ROM
    /// measures out one frame at a time (8 frames out, a hold at zero, then 8
    /// back in; the page turns and the printer starts at the print frame).
    #[test]
    fn the_pikachu_flip_walks_its_blend_target() {
        let f = |frame: u32| Flip { frame, to_page: 8 }.eva();
        assert_eq!(
            (0..=Flip::IN_END).map(f).collect::<Vec<u32>>(),
            vec![16, 14, 12, 10, 8, 6, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 4, 6, 8, 10, 12, 14, 16, 32]
                .into_iter()
                .map(|v: u32| v.min(16))
                .collect::<Vec<u32>>(),
        );
        assert_eq!(Flip::PRINT, 18, "the page turns on the print frame");
    }

    /// M607: the Pikachu section's entry fade — `BeginNormalPaletteFade(
    /// PALETTES_ALL, 2, 16, 0, 0)` steps the black coefficient down 2 every 4
    /// frames (measured off the ROM: the bar's 5-bit blue reads 24, 3, 6, 9 …
    /// as the screen comes up).
    #[test]
    fn the_pikachu_section_fades_up_from_black() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut scene = IntroScene::new();
        let mut sfx = crate::sfx::SfxBus::new();
        scene.page = IntroScene::oak_speech_start() - 3;
        let mut levels = Vec::new();
        for _ in 0..20 {
            scene.update(&InputState::default(), 1, &mut sfx, &mut String::new(), &mut String::new(), &mut EncounterRng::new(0));
            levels.push(scene.pika_fade);
        }
        assert_eq!(
            levels,
            vec![16, 16, 16, 16, 14, 14, 14, 14, 12, 12, 12, 12, 10, 10, 10, 10, 8, 8, 8, 8]
        );
    }

    /// M599: the Oak speech's parked page renders the waiting cursor — the
    /// whole path the ROM comparison walked (the intro's own reveal counter →
    /// `intro_parked` → `draw_intro_standard_box` → `draw_down_arrow`).
    #[test]
    fn the_intro_draws_the_cursor_on_a_parked_page() {
        let texts = IntroScene::page_texts();
        let welcome = texts[IntroScene::oak_speech_start()].clone();
        let total = GameText::new(&welcome)
            .pages()
            .iter()
            .map(|p| p.char_len())
            .sum::<usize>();
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.intro = Some(IntroScene {
            page: IntroScene::oak_speech_start(),
            revealed: total,
            ..IntroScene::new()
        });
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        let intro = g.intro.as_ref().unwrap();
        intro.draw(&mut fb, "RED", "BLUE");
        let red = (0..SCREEN_H as usize)
            .flat_map(|y| (0..SCREEN_W as usize).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let i = (y * SCREEN_W as usize + x) * 4;
                fb.data[i] == 231 && fb.data[i + 1] == 8 && fb.data[i + 2] == 8
            })
            .count();
        assert!(red > 0, "the parked page draws the red cursor");
    }

    /// M599: the intro's printer parks at every `\p` — including the one that
    /// ends a message (`"…\p$"`), which is where the ROM's Oak-speech pages
    /// show the waiting cursor. A message that ends without a `\p` (a sign)
    /// leaves the printer inactive instead.
    #[test]
    fn the_intro_parks_on_every_page_break() {
        let welcome = r"Hello, there!\nGlad to meet you!\pWelcome to the world of POKéMON!\pMy name is OAK.\pPeople affectionately refer to me\nas the POKéMON PROFESSOR.\p$";
        let total = GameText::new(welcome).pages().iter().map(|p| p.char_len()).sum::<usize>();
        // The message's last sub-page is the empty tail its trailing `\p`
        // leaves: parked there (the printer has run out of text) with the
        // cursor up, which is what the port's `sub` index tracks (M611).
        let last = Dialogue::new(welcome).pages.len() - 1;
        assert!(IntroScene::intro_parked(welcome, 0, last, 0), "the trailing page break parks");
        assert!(!IntroScene::intro_parked(welcome, 0, last - 1, 10), "mid-line does not");
        // A `\p` with more text behind it parks too — the read-one-paragraph-
        // at-a-time rule the Oak speech runs on.
        assert!(IntroScene::intro_parked(welcome, 10, 0, 10), "a mid-message break parks");
        assert!(!IntroScene::intro_parked("AAAA's house$", 12, 0, 12), "a sign ends flat");
        // …and the same rule in the dialogue's own printer, which the intro's
        // page draws reuse.
        let mut d = Dialogue::new(welcome);
        d.revealed = total;
        assert!(d.printer_waits_with_arrow(), "same rule for the field box");
    }

    /// M594: the field's tileset animations keep ticking while a message box is
    /// open. `UpdateTilesetAnimations` runs from the overworld's own callback,
    /// not from the free-roam branch, so Pallet Town's flowers and the water
    /// keep moving behind a plaque (the port used to freeze them the moment a
    /// dialogue opened — the sign oracle's map band caught it).
    #[test]
    fn tileset_animations_tick_behind_a_message_box() {
        let mut g = game_on("PalletTown", 4, 8);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let _text=field082_read_text(&mut g,"sign visible before flower sample");
        assert!(field082_message_open(&g), "the sign box is open");
        // The General tileset's flower lives at tile 508 (`QueueAnimTiles_
        // General_Flower`, src/tileset_anims.c:208).
        let flower = |g: &FireRedGame| -> [u8; 64] { *g.map.tile(508).expect("tile 508") };
        let before = flower(&g);
        // Plain frames (no buttons: any press would page the box along and
        // close it, which would hand the field back to the free-roam branch).
        for _ in 0..40 {
            g.update(&InputState::new());
        }
        assert!(field082_message_open(&g), "the box is still open");
        let after = flower(&g);
        assert_ne!(before, after, "the flower moved behind the box");
    }

    /// M550: the decomp's `\l` is `CHAR_PROMPT_SCROLL` (0xFA, "waits for
    /// button press and scrolls dialog"): the printer parks on the down arrow,
    /// the next press starts a *window* scroll of one line
    /// (RENDER_STATE_SCROLL_START → RENDER_STATE_SCROLL, src/text.c:872-899),
    /// and only then does the rest of the text print — in the box's second
    /// row, with the line the `\l` ended lifted into the first.
    #[test]
    fn the_l_scroll_waits_for_a_press_then_moves_one_line() {
        let mut d = Dialogue::new(
            "CELADON CITY POKéMON GYM\\nLEADER: ERIKA\\lThe Nature-Loving Princess!",
        );
        // The typewriter runs up to the `\l` and stops there.
        for _ in 0..200 {
            d.tick(1);
        }
        assert_eq!(d.scroll_wait(), Some(1), "parked on the `\\l`");
        assert!(d.waiting_press(), "the down arrow is up while parked");
        assert!(!d.finished_page(), "the last line is still unprinted");
        assert_eq!(d.top_line(), 0, "nothing has scrolled yet");
        assert_eq!(d.revealed, 37, "up to the end of ERIKA's line");
        // Ticks do nothing more: only a press moves the printer on.
        d.tick(1);
        d.tick(1);
        assert_eq!(d.revealed, 37);

        // The press frame installs the distance — 15 px, FONT_NORMAL's row
        // pitch — and clears the arrow into the window's *buffer*
        // (RENDER_STATE_SCROLL_START, src/text.c:872-879): nothing has moved
        // on screen yet, so the press frame still shows the parked box (the
        // arrow included).
        assert!(d.advance(), "the box stays open");
        assert!(!d.scroll_running, "the press frame moves nothing yet");
        assert!(d.printer_waits_with_arrow(), "the arrow is still up on it");
        // The frame after it is where the erase lands and the scroll's own
        // clock starts — the window's first pixels move on the one after that
        // (15 px at 2 px a frame, MID speed: sWindowVerticalScrollSpeeds,
        // src/text.c:36-40).
        assert!(d.tick_scroll(2), "the scroll is in flight");
        assert_eq!(d.scroll_px, 0, "the erase frame moves nothing");
        assert!(!d.printer_waits_with_arrow(), "the arrow is dropped");
        assert!(d.advance(), "a press during the scroll is swallowed");
        for _ in 0..7 {
            d.tick_scroll(2);
        }
        assert!(d.scroll_running, "14 of 15 px is not a whole line");
        // The eighth step is the one the ROM clamps to the pixel that is left:
        // the window settles at the line's own height.
        assert!(!d.tick_scroll(2));
        assert_eq!(d.scroll_px, 0);
        assert!(!d.scroll_running);
        assert_eq!(d.scrolls_done, 1);
        assert_eq!(d.top_line(), 1, "ERIKA's line is in the first row now");

        // The rest prints, and the page is only finished after it.
        for _ in 0..200 {
            d.tick(1);
        }
        assert!(d.finished_page());
        assert_eq!(d.revealed, d.page_len);
        assert!(d.waiting_press(), "a finished page still waits for a press");
        assert!(!d.advance(), "and that press closes the box");
    }

    /// The same scroll seen on a real sign: the Celadon Gym plaque the data
    /// spells `CELADON CITY POKéMON GYM\nLEADER: ERIKA\lThe Nature-Loving
    /// Princess!` — after the scroll the box paints exactly what a box holding
    /// those last two lines would paint, and nothing is drawn over the frame.
    #[test]
    fn the_signs_l_scroll_paints_the_scrolled_box() {
        let mut g = game_on("CeladonCity", 16, 32); // the gym sign at (16,31)
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_some(), "the plaque opens a box");
        // One press prints the first segment up to the `\l`.
        press(&mut g, GbButton::A);
        {
            let d = g.dialogue.as_ref().unwrap();
            assert_eq!(d.scroll_wait(), Some(1), "parked on the `\\l`");
            assert_eq!(d.top_line(), 0);
        }
        let before = box_pixels(&g, g.dialogue.as_ref().unwrap());
        let wanted_before = box_pixels(
            &g,
            &revealed_box("CELADON CITY POKéMON GYM\\nLEADER: ERIKA"),
        );
        assert_eq!(before, wanted_before, "the pre-scroll box is those two lines");

        // The press starts the scroll; the harness's taps are the frames it
        // runs on (they are swallowed while it moves): the press frame itself,
        // the frame the arrow's erase lands on and eight for the 15-px line at
        // 2 px a frame.
        for _ in 0..12 {
            if g.dialogue.as_ref().is_some_and(|d| d.scrolls_done == 1) {
                break;
            }
            press(&mut g, GbButton::A);
        }
        {
            let d = g.dialogue.as_ref().unwrap();
            assert_eq!(d.scrolls_done, 1, "the line scrolled");
            assert!(!d.scroll_running);
            assert_eq!(d.top_line(), 1);
        }
        // Print the rest and compare the box: ERIKA over the princess line.
        for _ in 0..200 {
            if g.dialogue.as_ref().is_some_and(|d| d.finished_page()) {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let after = box_pixels(&g, g.dialogue.as_ref().unwrap());
        let wanted_after = box_pixels(
            &g,
            &revealed_box("LEADER: ERIKA\\nThe Nature-Loving Princess!"),
        );
        assert_eq!(after, wanted_after, "the scrolled box is those two lines");
    }

    /// A running `\l` scroll rides the content up through the box — and the
    /// line leaving it is clipped at the frame: the decomp scrolls the
    /// *window's* own pixels (`ScrollWindow`, src/window.c:400-430) and the
    /// box's border is not part of the window, so nothing is ever painted
    /// over the map.
    #[test]
    fn the_running_scroll_never_paints_over_the_frame() {
        let mut d = Dialogue::new(
            "CELADON CITY POKéMON GYM\\nLEADER: ERIKA\\lThe Nature-Loving Princess!",
        );
        for _ in 0..200 {
            d.tick(1);
        }
        assert!(d.advance(), "the press starts the scroll");
        d.tick_scroll(8); // the erase frame: nothing moves on it yet
        d.tick_scroll(8); // half a line up
        assert_eq!(d.scroll_px, 8);

        let g = game_on("CeladonCity", 16, 32);
        let sentinel = Rgba::rgb(1, 2, 3);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            sentinel,
        );
        g.draw_dialogue(&mut fb, &d);
        // The frame's own top row (tile row 14) is the box's outermost pixels.
        let box_y = 14 * 8;
        let over = (0..box_y as usize)
            .flat_map(|y| (0..SCREEN_W as usize).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let i = (y * SCREEN_W as usize + x) * 4;
                fb.data[i] != 1 || fb.data[i + 1] != 2 || fb.data[i + 2] != 3
            })
            .count();
        assert_eq!(over, 0, "the lifted line stays inside the box");
    }

    /// M551: `{COLOR …}` moves the body, `{SHADOW …}` the drop shadow — the
    /// LIGHT_GRAY default landing from `AddTextPrinterDiffStyle`
    /// (new_menu_helpers.c:422-437), then the text's own codes.
    #[test]
    fn the_color_codes_paint_the_box() {
        let pal = firered_data::text_codes::WINDOW_PALETTE;
        let mut g = game_on("PalletTown", 8, 9);
        g.dialogue = Some(Dialogue::new("plain{COLOR RED}red{SHADOW GREEN}!"));
        press(&mut g, GbButton::A); // reveal the line
        let pixels = box_pixels(&g, g.dialogue.as_ref().unwrap());
        let has = |rgb: [u8; 3]| pixels.iter().any(|p| *p == rgb);
        assert!(has(pal[0x2]), "DARK_GRAY opens the box");
        assert!(has(pal[0x4]), "`{{COLOR RED}}` is the palette's red");
        assert!(has(pal[0x6]), "`{{SHADOW GREEN}}` moves the shadow");
        assert!(has(pal[0x3]), "the opening LIGHT_GRAY shadow is still there");
        // The colour codes are not printed as glyphs.
        assert!(pixels.iter().filter(|p| **p == pal[0x4]).count() > 20);
        // A speaker's own colour is what the box opens with
        // (`AddTextPrinterDiffStyle`): a female sprite speaks RED, a male BLUE.
        g.dialogue = Some(Dialogue::new("hello"));
        g.speaker_color = firered_data::SpeakerColor::Female;
        press(&mut g, GbButton::A);
        let pixels = box_pixels(&g, g.dialogue.as_ref().unwrap());
        assert!(pixels.iter().any(|p| *p == pal[0x4]), "a female NPC speaks red");
        g.dialogue = Some(Dialogue::new("hello"));
        g.speaker_color = firered_data::SpeakerColor::Male;
        press(&mut g, GbButton::A);
        let pixels = box_pixels(&g, g.dialogue.as_ref().unwrap());
        assert!(pixels.iter().any(|p| *p == pal[0x8]), "a male NPC speaks blue");
    }

    /// `{PAUSE n}` holds the typewriter for n frames (src/text.c:708-712,
    /// :906-911) and `{FILL_WINDOW}` wipes what printed before it.
    #[test]
    fn the_pause_and_fill_codes_hold_the_printer() {
        let mut d = Dialogue::new("AB{PAUSE 5}CD");
        for _ in 0..2 {
            d.tick(1);
        }
        assert_eq!(d.revealed, 2, "AB printed");
        for _ in 0..4 {
            d.tick(1);
        }
        assert_eq!(d.revealed, 2, "the pause holds the printer");
        d.tick(1); // the fifth frame only brings the counter to zero
        assert_eq!(d.revealed, 2, "still holding on the fifth frame");
        d.tick(1);
        assert_eq!(d.revealed, 3, "and printing again on the sixth");

        let mut d = Dialogue::new("first{FILL_WINDOW}second");
        for _ in 0..40 {
            d.tick(1);
        }
        assert!(d.finished_page());
        let g = game_on("PalletTown", 8, 9);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(1, 2, 3),
        );
        g.draw_dialogue(&mut fb, &d);
        let ink_of = |x: i32, y: i32| {
            let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        // `second` starts at x = 8 + 5 glyph advances; `first`'s own pixels
        // are gone from the row.
        assert_eq!(
            ink_of(16 + 8, 120 + 10),
            [255, 255, 255],
            "the wiped line is the window's own background (`TEXT_COLOR_WHITE`)"
        );
    }

    /// The field box's typing beat, the way the ROM's own pixels show it
    /// (M895/M896, docs/regression-m895, docs/regression-m896): the box only
    /// reaches the screen four frames after the press whose `msgbox` opened
    /// it — the script spends two frames getting to `ShowFieldMessage` and
    /// `Task_DrawFieldMessageBox` draws the box on the frame after that, its
    /// copy landing on screen one frame later (src/field_message_box.c:38-46)
    /// — and the printer's first run, the frame *after* the box landed,
    /// prints its first glyph, then one every `sTextSpeedFrameDelays`
    /// (SLOW 8 / MID 4 / FAST 1, src/new_menu_helpers.c:27-32; `RenderText`
    /// re-arms its counter at `textSpeed` = delays - 1, src/text.c:645-656).
    #[test]
    fn native_and_legacy_field_interactions_share_original_cb1_printer_timeline() {
        for (speed, expected) in [(0,[4,5,13,21]),(1,[4,5,9,13]),(2,[4,5,6,7])] {
        for (map,x,y,facing,engine) in [
            ("PalletTown_RivalsHouse",9,6,Direction::Right,ScriptEngine::Legacy),
            ("PalletTown",9,12,Direction::Up,ScriptEngine::Native),
        ] {
            init_keys();let mut g=game_on(map,x,y);g.set_player_facing(facing);g.text_speed=speed;
            let mut key=InputState::new();let mut last=field082_window_pixels(&g);let mut changes=Vec::new();
            for frame in 0..28 {
                key.begin_frame();if frame==0{key.press(GbButton::A);}else{key.release(GbButton::A);}
                g.update(&key);
                let pixels=field082_window_pixels(&g);if pixels!=last{changes.push(frame);}last=pixels;
                assert!(g.dialogue.is_none());
            }
            assert_eq!(g.script_run.as_ref().map(|r|r.engine),Some(engine));
            assert_eq!(changes[..4],expected,"{engine:?}, speed {speed}: original visible box P+4, first glyph P+5, then original glyph cadence");
        }
        }
    }

    #[test]
    fn the_box_lands_then_prints_its_first_glyph_the_frame_after() {
        // The printer's own clock, at all three speeds: the first run prints
        // and the rest are `per` frames apart. The frames here are the
        // printer's ticks (1-based; the box's own frame is the one before the
        // first tick — in the game the tick only starts the frame after the
        // box opened, see the loop below).
        for (per, want) in [
            (8usize, [1usize, 9, 17]),
            (4, [1, 5, 9]),
            (1, [1, 2, 3]),
        ] {
            let mut d = Dialogue::new("abcdefghijklmnopqrst");
            let mut arrivals = Vec::new();
            let mut last = 0;
            for frame in 1..=20 {
                d.tick(per);
                if d.revealed > last {
                    last = d.revealed;
                    arrivals.push(frame);
                }
            }
            assert_eq!(arrivals[..3], want, "{per} frames a character");
        }

        // Observe the shared CPU printer and the actual uploaded window
        // separately. Original measured visible arrivals remain P+4 (box),
        // P+5/P+9/P+13 (glyphs); no replacement Dialogue owns these pixels.
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right);
        let mut input = InputState::new();
        let mut arrivals = Vec::new();
        let mut opened = None;
        let mut landed = None;
        let mut previous_pixels = None;
        for frame in 0..20 {
            input.begin_frame();
            if frame == 0 { input.press(GbButton::A); } else { input.release(GbButton::A); }
            g.update(&input);
            let owner = g.native_field_message.debug();
            if owner["script_owner"].is_null() { continue; }
            assert!(g.dialogue.is_none(),"the actual shared printer owns the box");
            if opened.is_none() {
                assert!(owner["printer"]["painted"].as_array().unwrap().is_empty());
                opened = Some(frame);
            }
            if owner["frame_visible"].is_null() { continue; }
            if landed.is_none() { landed = Some(frame); }
            let pixels = field082_window_pixels(&g);
            if previous_pixels.as_ref().is_some_and(|old| *old != pixels) {
                arrivals.push(frame);
            }
            previous_pixels = Some(pixels);
        }
        assert_eq!(opened, Some(2),"lock success restores bytecode before a later callback prints");
        assert_eq!(landed, Some(4),"original visible box arrival relative to interaction press");
        assert_eq!(arrivals[..3],[5,9,13],"actual uploaded glyph pixels at MID speed");
    }

    /// M899：场地框的**换行那一拍** —— `\n` 边界照 M898 那把尺多花 `per - 1`
    /// 帧（`CHAR_NEWLINE` 把计数器重新装到 `textSpeed` 之后返回
    /// `RENDER_REPEAT`，`RenderFont` 原地再转一圈，那一圈吃掉一格；
    /// src/text.c:654-657，对战框与场地框走的是同一台 `RenderText`）。门控是
    /// oracle 的 `field_typing_nl` 场景：自家电视那条 "There's a movie on
    /// TV.\nFour boys are walking on railroad" 的第一条 `\n`，真机与端口同一
    /// 帧号栅格、17 帧逐帧 0 px —— 改前那 9 帧是 24–32 px（第二行前三个字的
    /// 字格，docs/regression-m899）。
    #[test]
    fn a_field_line_break_costs_per_minus_one_frames() {
        for (per, break_frames) in [(8usize, 7usize), (4, 3), (1, 0)] {
            let mut d = Dialogue::new("AB\\nCD");
            assert_eq!(d.page_len, 4, "per {per}: four glyphs, the `\\n` not one of them");
            let mut arrivals = Vec::new();
            let mut last = 0;
            for frame in 1..=40 {
                d.tick(per);
                if d.revealed > last {
                    last = d.revealed;
                    arrivals.push(frame);
                }
            }
            // 第一个字在打印机的第一跑上（计数器预装 `per - 1`），第二个字
            // `per` 帧之后；`\n` 之后那个字把换行那一拍也等掉 —— 与第一行最后
            // 一个字相差 `2 * per - 1`（MID 7 帧，M898 量的那条）。
            assert_eq!(
                arrivals,
                vec![1, 1 + per, 1 + per + per + break_frames,
                     1 + 3 * per + break_frames],
                "per {per}: the break's own frames come before the next glyph"
            );
            assert_eq!(
                arrivals[2] - arrivals[1],
                2 * per - 1,
                "per {per}: `2 * per - 1` from the first line's last glyph to the second's first"
            );
        }
    }

    /// M899：`\l` 断出来的行**不**收那一拍 —— 它停下等按键、走窗口滚动那条路
    /// （`RENDER_STATE_SCROLL_START` → `RENDER_STATE_SCROLL`，src/text.c:872-899，
    /// M897 量过它的翻页链），滚动之后的第一个字仍然只是常规的 `per` 帧节拍。
    /// 同一条页里把两种断行并排量一遍：`\n` 之后 `2 * per - 1`，`\l` 之后
    /// `per` —— 这正是 `Page::newline_breaks_after` 要分清的那件事。
    #[test]
    fn a_l_scroll_boundary_costs_nothing() {
        for per in [8usize, 4, 1] {
            let mut nl = Dialogue::new("AB\\nCD");
            let mut arrivals = Vec::new();
            let mut last = 0;
            for frame in 1..=40 {
                nl.tick(per);
                if nl.revealed > last {
                    last = nl.revealed;
                    arrivals.push(frame);
                }
            }
            let nl_gap = arrivals[2] - arrivals[1];
            assert_eq!(nl_gap, 2 * per - 1, "per {per}: `\\n` charges `per - 1`");

            let mut sc = Dialogue::new("AB\\lCD");
            for _ in 0..per * 2 {
                sc.tick(per);
            }
            assert_eq!(sc.revealed, 2, "per {per}: parked on the `\\l`");
            assert_eq!(sc.scroll_wait(), Some(0), "per {per}: the down arrow is up");
            assert!(sc.advance(), "per {per}: the press starts the scroll");
            // The press frame, the erase frame, then one frame that covers the
            // whole line (FIELD_LINE_PX as the speed) and the scroll's own tail
            // frames (m905). Counting from the frame the window settles on:
            // the `\l` charges the printer nothing beyond those two.
            sc.tick_scroll(FIELD_LINE_PX);
            assert!(sc.scroll_running, "per {per}: the erase frame");
            assert!(!sc.tick_scroll(FIELD_LINE_PX), "per {per}: one frame covers the line");
            assert_eq!(sc.scrolls_done, 1, "per {per}: the line scrolled");
            let mut ticks = 0;
            for _ in 0..per * 4 {
                sc.tick(per);
                ticks += 1;
                if sc.revealed > 2 {
                    break;
                }
            }
            assert_eq!(
                ticks,
                per + 2,
                "per {per}: `\\l` charges nothing but the scroll's own tail"
            );
            if per > 1 {
                assert!(
                    ticks < nl_gap,
                    "per {per}: and it is the `\\n` that costs the extra frames"
                );
            }
        }
    }

    /// M905: the `\\l` scroll's own frames, walked the way `update` runs them
    /// (the scroll's `tick_scroll` first, then the printer's `tick` — the
    /// press frame's A replaces the latter with `advance`), against the ROM's
    /// frame-by-frame reading at MID on the TV box (docs/regression-m905): the
    /// press frame is the parked box, the arrow's erase is on the frame after
    /// it, the window's steps are `ceil(15 / speed)` frames on from there (2,
    /// 4 … 14 and the clamped 15 at MID), the printer then spends two of its
    /// own frames on the scroll's tail (`scrollDistance == 0` and the frame
    /// whose screen carries the last step) and the first glyph after the
    /// scroll lands on the press frame + 14 — `per + 1` after the frame the
    /// window settles on. All three speeds, in the ROM's own numbers.
    #[test]
    fn the_l_scrolls_frames_land_where_the_roms_do() {
        // (frames per glyph, the scroll's speed, the settle frame, the glyph
        // frame) — the last two counted from the press frame, which is 0.
        for (per, speed, settle, glyph) in
            [(8usize, 1i32, 16, 25), (4, 2, 9, 14), (1, 4, 5, 7)]
        {
            let mut d = Dialogue::new("AB\\nCD\\lEF");
            let mut frame = 0;
            while d.scroll_wait().is_none() {
                frame += 1;
                d.tick(per);
                assert!(frame < 60, "per {per}: the `\\l` never parked");
            }
            let parked = d.revealed;
            assert_eq!(parked, 4, "per {per}: parked after two lines");

            // The press frame: the distance is installed, nothing moves and
            // the parked cursor is still up.
            frame += 1;
            let press = frame;
            d.advance();
            assert!(!d.scroll_running && d.scroll_px == 0,
                    "per {per}: the press frame moves nothing");
            assert!(d.printer_waits_with_arrow(), "per {per}: arrow still up");

            let mut settled = None;
            while d.revealed == parked {
                frame += 1;
                d.tick_scroll(speed);
                d.tick(per);
                if settled.is_none() && d.scrolls_done == 1 && !d.scroll_running {
                    settled = Some(frame);
                }
                assert!(frame < press + 40, "per {per}: the scroll never finished");
            }
            assert_eq!(settled, Some(press + settle),
                       "per {per}: the frame the window settles on");
            assert_eq!(frame, press + glyph,
                       "per {per}: the glyph after the scroll");
            assert_eq!(d.top_line(), 1, "per {per}: the `\\l`'s line is on top");
            assert_eq!(d.scroll_settle, 0, "per {per}: the tail frames are spent");
            assert!(!d.printer_waits_with_arrow(),
                    "per {per}: the arrow does not come back");
        }
    }

    /// M896: the box's own arrival through the *pixels* the field draws — the
    /// frame the box's window appears on is the press frame plus
    /// `FIELD_BOX_DRAW_FRAMES`, which is what `visual_oracle.py`'s `field_box`
    /// scene gates frame by frame against the ROM. The band is the window's
    /// own area (the box sits at screen (5, 115)-(235, 157) when it is up:
    /// `draw_field_message_frame`); before it lands the field shows through,
    /// so any change there is the box arriving.
    #[test]
    fn the_boxs_pixels_land_four_frames_after_it_opens() {
        let mut g = game_on("PalletTown_RivalsHouse", 9, 6);
        press(&mut g, GbButton::Right); // face DAISY
        let mut input = InputState::new();
        let band = |fb: &FrameBuffer| -> Vec<u8> {
            let mut out = Vec::new();
            for y in 115..157 {
                for x in 5..235 {
                    let i = (y * SCREEN_W + x) * 4;
                    out.extend_from_slice(&fb.data[i as usize..i as usize + 4]);
                }
            }
            out
        };
        let mut shots: Vec<(usize, Vec<u8>)> = Vec::new();
        for frame in 0..10 {
            input.begin_frame();
            if frame == 0 { input.press(GbButton::A); } else { input.release(GbButton::A); }
            g.update(&input);
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(
                    SCREEN_W as u32,
                    SCREEN_H as u32,
                ),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            shots.push((frame, band(&fb)));
        }
        assert!(shots.len() >= 6, "the box stayed up: {} frames", shots.len());
        assert_eq!(shots[0].0, 0, "the timeline starts at the interaction press");
        let first = shots[0].1.clone();
        for (frame, px) in &shots[1..] {
            if *frame < FIELD_BOX_DRAW_FRAMES as usize {
                assert_eq!(*px, first, "frame {frame}: the box is still off screen");
            } else if *frame == FIELD_BOX_DRAW_FRAMES as usize {
                assert_ne!(*px, first, "frame {frame}: the box landed here");
            }
        }
    }

    /// M552: with the window pixel buffer in place the geometry codes are
    /// observable — `{SHIFT_RIGHT}`/`{SKIP}` move the pen, `{SHIFT_DOWN}`
    /// drops it, `{CLEAR n}` wipes the span the pen is on, and
    /// `{MIN_LETTER_SPACING}` floors the advance (`src/text.c:740-750`,
    /// :757-787, :841-850).
    #[test]
    fn the_window_codes_move_the_pen_and_wipe_spans() {
        let g = game_on("PalletTown", 8, 9);
        /// The box interior as `(x, y) -> colour` around the window's origin:
        /// window (0,0) is screen (16, 120), and the pen starts at (0, 1).
        let rows = |text: &str| -> Vec<(i32, i32, [u8; 3])> {
            let mut d = Dialogue::new(text);
            for _ in 0..200 {
                d.tick(1);
            }
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(
                    SCREEN_W as u32,
                    SCREEN_H as u32,
                ),
                Rgba::rgb(0, 0, 0),
            );
            g.draw_dialogue(&mut fb, &d);
            let mut out = Vec::new();
            for y in 0..32 {
                for x in 0..208 {
                    let i = ((y + 120) as usize * SCREEN_W as usize + (x + 16) as usize) * 4;
                    let px = [fb.data[i], fb.data[i + 1], fb.data[i + 2]];
                    if px != [255, 255, 255] {
                        out.push((x, y, px));
                    }
                }
            }
            out
        };
        let ink = [99, 99, 99]; // TEXT_COLOR_DARK_GRAY: a neutral speaker

        // `{SHIFT_RIGHT 60}`: the second glyph lands at window x = 60.
        let marks = rows("A{SHIFT_RIGHT 60}B");
        assert!(marks.iter().any(|(x, y, c)| *y < 16 && *x < 13 && *c == ink));
        assert!(
            marks.iter().any(|(x, y, c)| *y < 16 && (60..70).contains(x) && *c == ink),
            "`B` sits where SHIFT_RIGHT put it"
        );
        assert!(
            marks.iter().all(|(_, y, _)| *y < 21),
            "and nothing dropped below the pen's own row (its cell is 16px tall)"
        );

        // `{SHIFT_DOWN 20}`: the next glyph prints 20px lower.
        let marks = rows("A{SHIFT_DOWN 20}B");
        assert!(
            marks.iter().any(|(_, y, _)| *y >= 25),
            "`B` moved down with its whole cell"
        );

        // `{CLEAR 30}` wipes the span it lands on and moves the pen past it
        // (`src/text.c:757-766`: `ClearTextSpan(width); currentX += width`), so
        // `ABCDE` disappears and `F` prints on the far side of the wipe.
        let marks = rows("ABCDE{SHIFT_RIGHT 7}{CLEAR 30}F");
        let row0: Vec<i32> = marks.iter().filter(|(_, y, _)| *y < 16).map(|(x, _, _)| *x).collect();
        assert!(
            !row0.iter().any(|x| (7..37).contains(x)),
            "the wiped span is gone ({row0:?})"
        );
        assert!(
            row0.iter().any(|x| (37..48).contains(x)),
            "`F` prints past the wipe ({row0:?})"
        );

        // `{MIN_LETTER_SPACING 20}`: two glyphs 20px apart, not width + 1.
        let marks = rows("AB{CLEAR 0}");
        let first_row: Vec<i32> = {
            let mut xs: Vec<i32> = marks.iter().filter(|(_, y, _)| *y < 16).map(|(x, _, _)| *x).collect();
            xs.sort_unstable();
            xs.dedup();
            xs
        };
        assert!(first_row.iter().any(|x| (0..13).contains(x)), "`A` at 0");
        let spaced = rows("{MIN_LETTER_SPACING 20}AB");
        let mut xs: Vec<i32> = spaced.iter().filter(|(_, y, _)| *y < 16).map(|(x, _, _)| *x).collect();
        xs.sort_unstable();
        xs.dedup();
        assert!(
            xs.iter().any(|x| (20..33).contains(x)),
            "`B` is a whole 20px along, not 7px: {xs:?}"
        );
    }

    /// The glyph cell's own background is the highlight colour
    /// (`sFontHalfRowLookupTable`, src/text_printer.c:156-173: shade 0 and 3
    /// come out as `bgColor`) — so `{HIGHLIGHT}` really recolours the cell.
    #[test]
    fn the_highlight_code_paints_the_glyph_cells() {
        let g = game_on("PalletTown", 8, 9);
        let mut d = Dialogue::new("A{HIGHLIGHT RED}B");
        for _ in 0..40 {
            d.tick(1);
        }
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        g.draw_dialogue(&mut fb, &d);
        let at = |x: i32, y: i32| {
            let i = ((y + 120) as usize * SCREEN_W as usize + (x + 16) as usize) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        // The pen starts at window (0, 1) and `A` advances 6px, so `B`'s cell
        // starts at x 6. Both cells' last rows are pure background
        // (`latin_normal`'s capitals end at cell row 11), so window y 15 shows
        // each cell's own background: `A` keeps the opening WHITE, `B` — drawn
        // second — takes the highlight the code set.
        assert_eq!(at(0, 15), [255, 255, 255], "`A`'s cell background is WHITE");
        assert_eq!(at(6, 15), [231, 8, 8], "`B`'s cell background is the highlight");
    }

    /// `{PAUSE_UNTIL_PRESS}` parks the printer until A/B turns up
    /// (`RENDER_STATE_WAIT` / `TextPrinterWait`, src/text.c:713-717, :859-862) —
    /// the same hold `\p` and `\l` use, but mid-line and without an arrow.
    #[test]
    fn the_pause_until_press_code_holds_and_releases() {
        let mut d = Dialogue::new("AB{PAUSE_UNTIL_PRESS}CD");
        for _ in 0..200 {
            d.tick(1);
        }
        assert_eq!(d.revealed, 2, "the printer stopped at the code");
        assert!(d.wait_press, "and is parked");
        assert!(d.advance(), "the box stays open");
        assert!(!d.wait_press, "the press released it");
        for _ in 0..200 {
            d.tick(1);
        }
        assert!(d.finished_page());
        assert_eq!(d.revealed, d.page_len, "the rest printed");
    }

    /// `{ESCAPE n}` prints glyph `0x100 + n` in place of the character after it
    /// (src/text.c:736-739) — the same extended glyph the charmap's `{LV_2}`
    /// spells — and `{WAIT_SE}` holds the printer for the SE's own length
    /// (`RENDER_STATE_WAIT_SE` until `!IsSEPlaying`, src/text.c:718-720,
    /// :902-905).
    #[test]
    fn the_escape_and_wait_se_codes() {
        // The escaped glyph is the LV ligature, whose advance differs from the
        // `X` it replaces — so the `Q` after it lands elsewhere.
        let x_code = firered_data::LatinFont::code(b'X').unwrap();
        let ligature = firered_data::LV_GLYPH;
        assert_ne!(
            firered_data::LatinFont::width(ligature),
            firered_data::LatinFont::width(x_code),
            "the test needs two different advances"
        );
        let g = game_on("PalletTown", 8, 9);
        let last_ink = |text: &str| -> i32 {
            let mut d = Dialogue::new(text);
            for _ in 0..60 {
                d.tick(1);
            }
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(
                    SCREEN_W as u32,
                    SCREEN_H as u32,
                ),
                Rgba::rgb(0, 0, 0),
            );
            g.draw_dialogue(&mut fb, &d);
            let box_y = SCREEN_H - 2 * 16 - 12;
            let mut right = 0;
            for y in box_y + 1..SCREEN_H - 1 {
                for x in 1..SCREEN_W - 1 {
                    let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
                    if [fb.data[i], fb.data[i + 1], fb.data[i + 2]] == [99, 99, 99] {
                        right = right.max(x);
                    }
                }
            }
            right
        };
        let plain = last_ink("XQ");
        let escaped = last_ink("{ESCAPE 0x05}XQ");
        assert_ne!(
            escaped, plain,
            "the escape swapped in the ligature (its advance moved `Q`)"
        );

        // `{WAIT_SE}` holds the printer while the sound runs, then lets go: the
        // code reaches the game (which knows the SE's length), the game hands
        // it back as frames, and the printer sits on them.
        let mut d = Dialogue::new("AB{WAIT_SE}CD");
        for _ in 0..2 {
            d.tick(1);
        }
        assert_eq!(d.revealed, 2);
        assert!(
            d.take_audio().contains(&Control::WaitSe),
            "the code is the game's to resolve"
        );
        d.se_wait = 5;
        for _ in 0..5 {
            d.tick(1);
        }
        assert_eq!(d.revealed, 2, "the wait holds the printer");
        d.tick(1);
        assert!(d.revealed > 2, "and then it prints on");
    }
