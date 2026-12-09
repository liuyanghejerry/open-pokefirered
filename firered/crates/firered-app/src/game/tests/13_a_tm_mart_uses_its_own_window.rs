
    /// A TM/HM mart is its own layout (`GetMartTypeFromItemList` →
    /// `MART_TYPE_TMHM`, `sShopBuyMenuWindowTemplatesTM`): five rows instead of
    /// six and the numbered move-name box where a mart shows the item icon.
    #[test]
    fn a_tm_mart_uses_its_own_window() {
        // Celadon Dept Store 2F's TM clerk.
        let mut g = game_on("CeladonCity_DepartmentStore_2F", 1, 7);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.shop.is_some());
        press(&mut g, GbButton::A); // BUY
        shop_buy_wait_ready(&mut g);
        let shop = g.shop.as_ref().expect("the TM clerk's shop opens");
        assert!(shop.tm_mart, "TM05 … is the TM/HM mart");
        assert_eq!(shop.debug_stock().len(), 6);
        // Five rows fit, so the list scrolls over two positions.
        assert_eq!(shop.debug_scroll(6), (0, 5, 2));
        for _ in 0..5 {
            press(&mut g, GbButton::Down);
            shop_buy_wait_ready(&mut g);
        }
        // Original ListMenu starts scrolling after row3, reaching the last
        // offset before the cursor reaches CANCEL.
        assert_eq!(g.shop.as_ref().unwrap().debug_scroll(6), (2, 5, 2));
        // A plain mart keeps the six-row list.
        let mut v = game_on("ViridianCity_Mart", 2, 4);
        v.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2); // past the errand
        idle_frames(&mut v, 4);
        press(&mut v, GbButton::Up);
        press(&mut v, GbButton::A);
        field029_drive_until(&mut v, "original Viridian shop callback", |g|g.shop.is_some());
        let shop = v.shop.as_ref().expect("the Viridian mart opens");
        assert!(!shop.tm_mart);
        assert_eq!(shop.debug_scroll(4), (0, 5, 0));
    }

    /// Walk the bag into the BERRY POUCH's own screen (START → BAG → the KEY
    /// ITEMS tab → use the pouch).
    fn open_pouch(g: &mut FireRedGame) {
        field_bag_root(g);
        field_bag_select(g, "BERRY_POUCH");
        field_bag_choice(g, "OPEN");
        berry_use_ready(g);
    }

    /// The BERRY POUCH key item's field use opens its own screen
    /// (`FieldUseFunc_BerryPouch` → `InitBerryPouch`): the pouch pocket's
    /// berries in its own list, a trailing CLOSE row that puts it away, and A
    /// on a berry routing through the party page (`Task_BerryPouch_Use`).
    #[test]
    fn berry_pouch_screen_lists_uses_and_closes() {
        let mut g = game_on("Route1", 12, 6);
        g.bag.add("BERRY_POUCH", 1);
        g.bag.add("ORAN_BERRY", 2);
        g.bag.add("CHERI_BERRY", 1);
        g.party[0].hp = 1;
        g.party[0].status = Some(firered_data::StatusCondition::Paralysis);
        open_pouch(&mut g);
        assert!(g.pouch.is_some(), "the pouch screen opens");
        assert_eq!(g.pouch.as_ref().unwrap().cursor, 0);
        assert_eq!(
            g.bag.slots
                .iter()
                .filter(|(n, _)| n.ends_with("_BERRY"))
                .map(|(n, _)| n.as_str())
                .collect::<Vec<_>>(),
            vec!["CHERI_BERRY", "ORAN_BERRY"],
            "`SortAndCountBerries` sorted the pocket by item id"
        );
        assert!(
            g.menu.is_some(),
            "the bag it came from stays behind it (the close hands back to it)"
        );
        // …and the pouch is what the frame shows: its own background reaches
        // the screen's corners and its sprite sits at the ROM's own (40, 76).
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let bg: &[u8] = include_bytes!("../../../../../../assets/recreation-storage-items/effects/baggraphics/background-reference-002/berry-male.rgba");
        let art = firered_data::berry_pouch::pouch();
        assert_eq!(&fb.data[0..4], &bg[0..4], "the pouch's background is up");
        // A point clear of every window (between the list and the description).
        let gap = (124 * SCREEN_W as usize + 120) * 4;
        assert_eq!(fb.data[gap..gap + 4], bg[gap..gap + 4]);
        let centre = (76 * SCREEN_W as usize + 40) * 4;
        assert_eq!(fb.data[centre..centre + 4], art[((32 * 64) + 32) * 4..][..4]);
        // A on the first (sorted) berry opens the A menu
        // (`CreateNormalContextMenu`); USE is its first row.
        press(&mut g, GbButton::A);
        assert_eq!(
            g.pouch.as_ref().map(|p| p.stage_name()),
            Some("menu"),
            "A opens the context menu, not the use"
        );
        press(&mut g, GbButton::A); // USE
        medicine_picker(&mut g);
        assert!(g.pouch.is_none(), "the pouch steps aside for the party page");
        let m = g.menu.as_ref().expect("the party page");
        assert!(m.party_pick.is_none(), "native medicine owns the chooser");
        assert_eq!(medicine_state(&g)["name"], "CHERI_BERRY");
        assert_eq!(m.message, "Use on which POKéMON?");
        press(&mut g, GbButton::A); // the lead eats it
        medicine_skip(&mut g);
        assert_eq!(g.bag.count("CHERI_BERRY"), 0, "one berry eaten");
        assert_eq!(g.party[0].status, None, "CHERI BERRY lifted the paralysis");
        berry_use_ack(&mut g);
        // The result belongs to Party. Its acknowledgement then reloads the
        // pouch through CB2_ReturnToBerryPouchMenu at the original position.
        assert!(g.pouch.is_some(), "…and the pouch is back");
        assert_eq!(g.pouch.as_ref().unwrap().cursor, 0);
        let m = g.menu.as_ref().expect("the bag page waits behind it");
        assert_eq!(m.state, crate::battle::MenuState::Bag);
        assert_eq!(m.party_pick, None);
        // Cancel the chooser (B) and the pouch comes back the same way.
        press(&mut g, GbButton::A); // the A menu on ORAN BERRY
        press(&mut g, GbButton::A); // USE
        medicine_picker(&mut g);
        assert!(g.pouch.is_none(), "…into the chooser again");
        press(&mut g, GbButton::B);
        berry_use_ready(&mut g);
        assert!(g.pouch.is_some(), "B in the chooser returns to the pouch");
        assert_eq!(g.pouch.as_ref().unwrap().cursor, 0);
        // …and the pouch's trailing CLOSE row puts it away.
        press(&mut g, GbButton::Down); // CLOSE (one berry left)
        press(&mut g, GbButton::A); // CLOSE
        assert!(g.pouch.is_none(), "CLOSE puts the pouch away");
        assert!(
            g.menu.is_some(),
            "…and the bag it was opened from is back (CB2_BagMenuFromStartMenu)"
        );
    }

    /// The A menu's own rows (`sContextMenuActions` through
    /// `sOptions_UseGiveTossExit`: USE / GIVE / TOSS / EXIT): TOSS on a stack
    /// opens the quantity picker (`Task_Toss_SelectMultiple`, its D-pad steps),
    /// A asks "Throw away N of this item?", YES prints the "Threw away" line and
    /// the next press takes the berries (`Task_WaitButtonThenTossBerries`); NO
    /// leaves the stack alone.
    #[test]
    fn berry_pouch_toss_walks_the_quantity_flow() {
        let mut g = game_on("Route1", 12, 6);
        g.bag.add("BERRY_POUCH", 1);
        g.bag.add("ORAN_BERRY", 5);
        g.bag.add("CHERI_BERRY", 3);
        open_pouch(&mut g);
        // The list comes out sorted by berry number: CHERI first.
        press(&mut g, GbButton::Down); // ORAN BERRY
        press(&mut g, GbButton::A); // the A menu
        assert_eq!(g.pouch.as_ref().map(|p| p.stage_name()), Some("menu"));
        press(&mut g, GbButton::Down); // GIVE
        press(&mut g, GbButton::Down); // TOSS
        press(&mut g, GbButton::A);
        assert_eq!(g.pouch.as_ref().map(|p| p.stage_name()), Some("toss-how-many"));
        // Up steps +1, right +10 clamped to the stack, down wraps past 1 to the
        // stack's own size again (`AdjustQuantityAccordingToDPadInput`).
        press(&mut g, GbButton::Right); // 1 -> 5 (clamped)
        press(&mut g, GbButton::Up); // 5 -> 1 (wrapped)
        press(&mut g, GbButton::Down); // 1 -> 5 (wrapped the other way)
        press(&mut g, GbButton::A);
        assert_eq!(g.pouch.as_ref().map(|p| p.stage_name()), Some("toss-confirm"));
        assert_eq!(g.bag.count("ORAN_BERRY"), 5, "nothing goes before the answer");
        press(&mut g, GbButton::A); // YES
        assert_eq!(g.pouch.as_ref().map(|p| p.stage_name()), Some("toss-done"));
        assert_eq!(g.bag.count("ORAN_BERRY"), 5, "the line comes first");
        press(&mut g, GbButton::A);
        assert_eq!(g.pouch.as_ref().map(|p| p.stage_name()), Some("list"));
        assert_eq!(g.bag.count("ORAN_BERRY"), 0, "the whole stack went");
        assert_eq!(g.bag.count("CHERI_BERRY"), 3, "the other berry stayed");
        assert!(g.pouch.is_some(), "the pouch stays on the list");
        // …and NO leaves the stack alone: CHERI is one row up (the cursor sits
        // on the CLOSE row the toss left it on).
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A); // the A menu
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Down); // TOSS
        press(&mut g, GbButton::A); // the quantity picker (CHERI has three)
        press(&mut g, GbButton::A); // "Throw away 1 of this item?"
        press(&mut g, GbButton::Down); // NO
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("CHERI_BERRY"), 3, "NO keeps the berry");
        assert_eq!(g.pouch.as_ref().map(|p| p.stage_name()), Some("list"));
    }

    /// GIVE (`Task_BerryPouch_Give` → `CB2_ChooseMonToGiveItem`): the chosen
    /// member is handed the berry and the pouch comes back; an empty party gets
    /// the item's own message instead.
    #[test]
    fn berry_pouch_give_hands_the_berry_over() {
        let mut g = game_on("Route1", 12, 6);
        g.bag.add("BERRY_POUCH", 1);
        g.bag.add("ORAN_BERRY", 2);
        open_pouch(&mut g);
        press(&mut g, GbButton::A); // the A menu
        press(&mut g, GbButton::Down); // GIVE
        press(&mut g, GbButton::A);
        parent029_wait(&mut g, "Pouch GIVE native Party picker", |g|
            g.native_party_bag_parent.as_ref().is_some_and(|host| {
                let state = host.debug();
                state["callback"] == "RunParty" && state["task"] == "ChooseMon"
                    && state["ready"] == true
            }) && g.menu.as_ref().is_some_and(|m| m.party_pick.is_some()));
        assert!(g.pouch.is_none(), "the party page takes over");
        assert_eq!(
            g.menu.as_ref().unwrap().party_pick,
            Some(crate::battle::PartyPick::BerryGive("ORAN_BERRY".to_string(), 0))
        );
        tap_frame(&mut g, GbButton::A); // the lead gets it
        // Native GiveItemToSelectedMon prints its receipt, publishes the held
        // sprite, then closes/reloads through the saved Pouch callback.
        // gText_PkmnWasGivenItem ends in PAUSE_UNTIL_PRESS (strings.c270),
        // so Task_UpdateHeldItemSpriteAndClosePartyMenu cannot close on idle.
        parent029_wait(&mut g, "Pouch GIVE receipt awaits a fresh key", |g|
            g.native_party_item_give.as_ref().is_some_and(|host| {
                let state = host.debug();
                state["task"] == "UpdateHeld" && state["message"]["active"] == true
                    && state["message"]["state"] == "Wait"
            }));
        tap_frame(&mut g, GbButton::A);
        parent029_wait(&mut g, "Pouch GIVE receipt and saved return", |g|
            g.native_field_bag_yields() && g.native_party_item_give.is_none()
                && g.pouch.is_some()
                && field_bag_state(g)["field_bag"]["stage"] == "Compatibility");
        assert_eq!(g.party[0].held_item.as_deref(), Some("ORAN_BERRY"));
        assert_eq!(g.bag.count("ORAN_BERRY"), 1, "one left the bag");
        assert!(g.pouch.is_some(), "…and the pouch is back");
        // An empty party never reaches the chooser.
        let mut g = game_on("Route1", 12, 6);
        g.party.clear();
        g.bag.add("BERRY_POUCH", 1);
        g.bag.add("ORAN_BERRY", 1);
        open_pouch(&mut g);
        press(&mut g, GbButton::A); // the A menu
        press(&mut g, GbButton::Down); // GIVE
        press(&mut g, GbButton::A);
        parent029_wait(&mut g, "empty Party Pouch native notice", |g|
            g.native_party_bag_parent.as_ref().is_some_and(|host| {
                let state = host.debug();
                state["callback"] == "RunPouch" && state["task"] == "PouchWaitMessage"
                    && state["resources"]["printer"]["active"] == false
            }));
        assert!(g.pouch.is_some(), "the pouch keeps the screen");
        // The same original message now belongs to the native field printer,
        // rather than PouchMenu's retired instant notice string.
        let expected: Vec<u8> = "There is no\nPOKéMON.".chars().map(|c|
            if c == '\n' { 0xfe } else {
                firered_data::font::LatinFont::code_char(c).unwrap() as u8
            }).chain(std::iter::once(0xff)).collect();
        assert_eq!(
            g.native_party_bag_parent.as_ref().unwrap().debug()["resources"]["printer"]["raw"],
            serde_json::json!(expected), "the original no-POKéMON message"
        );
        assert!(g.party.is_empty(), "no picker or member was fabricated");
        assert_eq!(g.bag.count("ORAN_BERRY"), 1, "a refusal keeps the berry");
    }

    /// The bag page's own A menu (`OpenContextMenu`, src/item_menu.c): A opens
    /// it over the bar, TOSS walks the amount flow and the stack goes, the KEY
    /// ITEMS pocket registers and deselects, CANCEL drops the menu.
    #[test]
    fn bag_context_menu_tosses_and_registers() {
        let mut g = game_on("Route1", 12, 6);
        g.bag.add("POTION", 5);
        g.bag.add("BERRY_POUCH", 1);
        field_bag_root(&mut g);
        assert_eq!(field_bag_state(&g)["bag_row"][0], 0);
        field_bag_select(&mut g, "POTION");
        assert_eq!(field_bag_state(&g)["field_bag"]["panel"], "Context");
        assert_eq!(g.bag.count("POTION"), 8, "five more on top of the starter three");
        field_bag_choice(&mut g, "TOSS");
        assert_eq!(field_bag_state(&g)["field_bag"]["panel"], "Quantity");
        press(&mut g, GbButton::Right);
        assert_eq!(field_bag_state(&g)["field_bag"]["quantity"], 8, "+10 clamps to the stack");
        press(&mut g, GbButton::A);
        assert_eq!(field_bag_state(&g)["field_bag"]["panel"], "Confirm");
        assert_eq!(g.bag.count("POTION"), 8, "nothing goes before the answer");
        press(&mut g, GbButton::A);
        assert_eq!(field_bag_state(&g)["field_bag"]["panel"], "Receipt");
        assert_eq!(g.bag.count("POTION"), 8, "receipt acknowledgement commits the toss");
        press(&mut g, GbButton::A);
        field_bag_ready(&mut g);
        assert_eq!(g.bag.count("POTION"), 0, "the whole stack went");
        field_bag_select(&mut g, "BERRY_POUCH");
        assert_eq!(field_bag_state(&g)["bag_pocket"], 1, "native KEY ITEMS pocket");
        field_bag_choice(&mut g, "REGISTER");
        field_bag_ready(&mut g);
        assert_eq!(g.registered_item.as_deref(), Some("BERRY_POUCH"));
        field_bag_select(&mut g, "BERRY_POUCH");
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"], serde_json::json!(["OPEN", "DESELECT", "CANCEL"]));
        field_bag_choice(&mut g, "DESELECT");
        field_bag_ready(&mut g);
        assert_eq!(g.registered_item, None);
        field_bag_select(&mut g, "BERRY_POUCH");
        field_bag_choice(&mut g, "CANCEL");
        field_bag_ready(&mut g);
        assert_eq!(g.bag.count("BERRY_POUCH"), 1, "the pouch stayed put");
    }

    /// `OpenContextMenu`'s per-item rows: mail gets CHECK, the TM case / BERRY
    /// POUCH OPEN, a rideable BICYCLE WALK — all of them routed through the
    /// same use task as USE.
    #[test]
    fn bag_menu_rows_follow_the_items_own_table() {
        let mut g = game_on("Route1", 12, 6);
        g.bag.add("ORANGE_MAIL", 1);
        g.bag.add("BICYCLE", 1);
        g.bag.add("BERRY_POUCH", 1);
        field_bag_root(&mut g);
        field_bag_select(&mut g, "ORANGE_MAIL");
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"], serde_json::json!(["CHECK", "GIVE", "TOSS", "CANCEL"]));
        press(&mut g, GbButton::B);
        field_bag_ready(&mut g);
        field_bag_select(&mut g, "BICYCLE");
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"][0], "USE");
        field_bag_choice(&mut g, "USE");
        tm_field_wait(&mut g, "bicycle field return", |g| g.native_party_bag_parent.is_none());
        assert!(g.bike_riding);
        field_bag_root(&mut g);
        field_bag_select(&mut g, "BICYCLE");
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"][0], "WALK");
        field_bag_choice(&mut g, "WALK");
        tm_field_wait(&mut g, "dismount field return", |g| g.native_party_bag_parent.is_none());
        assert!(!g.bike_riding);
        field_bag_root(&mut g);
        field_bag_select(&mut g, "BERRY_POUCH");
        assert_eq!(field_bag_state(&g)["field_bag"]["choices"][0], "OPEN");
        field_bag_choice(&mut g, "OPEN");
        tm_field_wait(&mut g, "BERRY POUCH through OPEN", |g| g.pouch.is_some() && g.native_field_bag_yields());
        press(&mut g, GbButton::B);
        field_bag_ready(&mut g);
    }

    /// Native box naming starts empty, caps input at eight, and DEL pops.
    #[test]
    fn box_name_entry_keyboard() {
        let mut e = NameEntry::new_box("BOX3");
        assert_eq!(e.name(), "", "native box template starts empty");
        let mut type_key = |e: &mut NameEntry, row: i32, col: i32| {
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            e.x = col;
            e.y = row;
            assert_eq!(e.update(&input), None);
        };
        type_key(&mut e, 1, 1);
        type_key(&mut e, 0, 4);
        type_key(&mut e, 1, 5);
        type_key(&mut e, 1, 5);
        // Eight input characters fill the native box-name cap.
        for _ in 0..4 { type_key(&mut e, 1, 5); }
        assert_eq!(e.name(), "HELLLLLL");
        assert_eq!(e.name().chars().count(), 8);
        // The press that filled the name squishes the cursor and parks it on
        // OK once the 16-frame animation is through (`STATE_MOVE_TO_OK_BUTTON`)
        // — the input is dead until then.
        for _ in 0..20 {
            let mut idle = InputState::new();
            idle.begin_frame();
            assert_eq!(e.update(&idle), None);
        }
        assert_eq!((e.x, e.y), (e.column_count(), BUTTON_OK));
        // DEL pops; END confirms what is left.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        e.x = e.column_count();
        e.y = BUTTON_BACK;
        assert_eq!(e.update(&input), None);
        assert_eq!(e.name(), "HELLLLL");
        e.y = BUTTON_OK; // END
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        assert_eq!(e.update(&input), Some(()));
    }

    #[test]
    fn teachy_party_legacy_printer_delay_acceleration_and_page_release() {
        fn input(key:Option<GbButton>,held:bool)->InputState {
            let mut i=InputState::new();
            if held {if let Some(k)=key {i.press(k);}}
            i.begin_frame();
            if let Some(k)=key {i.press(k);}
            i
        }
        for per in [8usize,4,1] {
            let mut d=Dialogue::new("AB\\nCD\\pEF");
            let mut p=NamingPcPrinter::new();
            let idle=input(None,false);
            // Native stream is A B NEWLINE C D PROMPT, then E F EOS.
            for frame in 0..=5*per-1 {
                assert!(!p.tick(&mut d,per,&idle));
                let expected=if frame<per {1} else if frame<3*per-1 {2}
                    else if frame<4*per-1 {3} else {4};
                assert_eq!(d.revealed,expected,"per={per},frame={frame}");
                assert_eq!(p.waiting_page,frame==5*per-1);
                assert!(d.cursor_hidden,"prompt token does not draw an arrow yet");
            }
            assert!(p.tick(&mut d,per,&input(Some(GbButton::B),false)));
            assert_eq!((d.page,d.revealed),(0,4),"press clears buffer without a VRAM copy");
            assert!(!d.cursor_hidden,"WAIT draws the arrow even on its release callback");
            let arrow_phase=d.wait_frames;
            for frame in 1..per {
                p.tick(&mut d,per,&idle);
                assert_eq!((d.page,d.revealed),(0,4),"old pixels persist, callback {frame}");
                assert!(!d.cursor_hidden);
                assert_eq!(d.wait_frames,arrow_phase,"old arrow pixels freeze until the next copy");
            }
            p.tick(&mut d,per,&idle);
            assert_eq!((d.page,d.revealed),(1,1));
            assert!(d.cursor_hidden);
            for _ in 0..per {p.tick(&mut d,per,&idle);}
            assert_eq!(d.revealed,2);
            assert!(p.active,"last glyph is not EOS");
            for _ in 0..per {p.tick(&mut d,per,&idle);}
            assert!(!p.active);
            assert!(d.cursor_hidden,"EOS does not display a prompt arrow");
        }
        for key in [GbButton::A,GbButton::B] {
            for per in [8usize,4] {
                let mut d=Dialogue::new("AB\\nCD\\pEF");
                let mut p=NamingPcPrinter::new();
                p.tick(&mut d,per,&input(None,false));
                p.tick(&mut d,per,&input(Some(key),false));
                assert!(p.sped_up);
                assert_eq!(d.revealed,1,"new press clears delay but prints no glyph that callback");
                let held=input(Some(key),true);
                for n in 2..=4 {
                    p.tick(&mut d,per,&held);
                    assert_eq!(d.revealed,n,"held acceleration is one glyph per callback, including newline");
                }
                p.tick(&mut d,per,&held); // consume prompt
                assert!(p.waiting_page);
                assert!(!p.tick(&mut d,per,&held),"held A/B cannot release prompt");
                assert!(p.waiting_page);
                p.tick(&mut d,per,&input(None,false));
                assert!(p.tick(&mut d,per,&input(Some(key),false)));
                assert_eq!(d.page,0);
                p.tick(&mut d,per,&held);
                assert_eq!((d.page,d.revealed),(1,1),"sped-up flag survives page break");
                p.tick(&mut d,per,&held);
                assert_eq!(d.revealed,2);
                assert!(p.active);
                p.tick(&mut d,per,&held);
                assert!(!p.active);
            }
        }
        // A pressed on a glyph callback does not latch acceleration: the
        // native flag is set only in the branch with a nonzero delay.
        let mut p=NamingPcPrinter::new(); let mut d=Dialogue::new("ABCD");
        p.tick(&mut d,4,&input(Some(GbButton::A),false));
        assert!(!p.sped_up);
        for _ in 0..3 {p.tick(&mut d,4,&input(Some(GbButton::A),true));}
        assert_eq!(d.revealed,1);

    }

    #[test]
    fn naming_audio_and_page_swap_callback_stages_follow_native() {
        fn frame(e:&mut NameEntry,sfx:&mut crate::sfx::SfxBus,keys:&[GbButton])->Option<()> {
            init_keys();let mut i=InputState::new();i.begin_frame();
            for key in keys {i.press(*key);}
            read_keys(&i);sfx.frame_tick();
            let result=e.update_with_sound(&i,sfx);
            assert!(e.pending_sound.is_none(),"owning screen consumes the request once");
            result
        }
        fn sounds(sfx:&crate::sfx::SfxBus)->Vec<&str> {sfx.names_on(sfx.frame())}
        let mut e=NameEntry::new_nickname("");let mut sfx=crate::sfx::SfxBus::new();
        frame(&mut e,&mut sfx,&[GbButton::A]);
        assert_eq!(sounds(&sfx),vec!["SE_SELECT"]);
        frame(&mut e,&mut sfx,&[GbButton::B]);
        assert_eq!(sounds(&sfx),vec!["SE_BALL"]);
        assert!(e.name.is_empty());
        frame(&mut e,&mut sfx,&[GbButton::B]);
        assert_eq!(sounds(&sfx),vec!["SE_BALL"],"native delete sounds even on an empty entry");
        frame(&mut e,&mut sfx,&[GbButton::Right]);
        assert!(sounds(&sfx).is_empty(),"cursor movement does not call PlaySE");
        frame(&mut e,&mut sfx,&[GbButton::Start]);
        assert!(sounds(&sfx).is_empty(),"START only relocates cursor");
        assert_eq!(frame(&mut e,&mut sfx,&[GbButton::A]),Some(()));
        assert_eq!(sounds(&sfx),vec!["SE_SELECT"]);

        for (page,x,expected_x) in [(1,0,0),(1,5,5),(1,6,5),(1,7,5),(1,8,6),
            (2,0,0),(2,5,5),(2,6,8)] {
            let mut e=NameEntry::new_nickname("");e.page=page;e.x=x;
            let mut sfx=crate::sfx::SfxBus::new();
            frame(&mut e,&mut sfx,&[GbButton::Select]);
            assert!(sounds(&sfx).is_empty(),"swap request is silent");
            let swap=e.page_swap.as_ref().unwrap();
            assert!(!swap.initialized);assert_eq!(swap.t,0);
            if x<KB_PAGE_COLS[page] as i32 {
                let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
                let mut with_cursor=FrameBuffer::new(config,Rgba::BLACK);
                let mut no_cursor=FrameBuffer::new(config,Rgba::BLACK);
                e.draw(&mut with_cursor);e.draw_base(&mut no_cursor,false);
                assert_ne!(with_cursor.data,no_cursor.data,"SELECT request callback still draws the key cursor");
            }
            let next_page=(page+1)%3;
            frame(&mut e,&mut sfx,&[GbButton::A,GbButton::B,GbButton::Select]);
            assert_eq!(sounds(&sfx),vec!["SE_WIN_OPEN"]);
            assert_eq!(e.page,page);
            assert_eq!(e.page_swap.as_ref().unwrap().t,0,"Init is separate from scroll state 1");
            assert!(e.name.is_empty(),"start callback ignores keyboard noise");
            // Native SetCursorInvisibility(TRUE) applies only once the
            // start callback runs; the cursor is absent throughout scroll.
            let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
            let mut visible=FrameBuffer::new(config,Rgba::BLACK);
            let mut no_cursor=FrameBuffer::new(config,Rgba::BLACK);
            e.draw(&mut visible);e.draw_base(&mut no_cursor,false);
            assert_eq!(visible.data,no_cursor.data,"no key cursor during the swap");
            for tick in 1..=32 {
                frame(&mut e,&mut sfx,&[GbButton::A,GbButton::B,GbButton::Start]);
                let swap=e.page_swap.as_ref().unwrap();
                assert_eq!(swap.t,tick*4);
                assert_eq!(swap.priorities_swapped,tick>=16);
                assert_eq!(e.page,page,"128 is not task destruction yet");
                assert!(e.name.is_empty());
                assert!(sounds(&sfx).is_empty(),"start sound is not replayed during scroll");
                assert_eq!(e.cursor_color,0,"hidden cursor resets its palette clock");
            }
            frame(&mut e,&mut sfx,&[GbButton::A,GbButton::B,GbButton::Start]);
            assert!(e.page_swap.is_none());
            assert_eq!((e.page,e.x),(next_page,expected_x));
            assert!(e.name.is_empty(),"completion callback still sees input disabled");
            assert!(sounds(&sfx).is_empty());
            if x<KB_PAGE_COLS[page] as i32 {
                frame(&mut e,&mut sfx,&[GbButton::A]);
                assert_eq!(sounds(&sfx),vec!["SE_SELECT"]);
                assert_eq!(e.name.chars().count(),1,"first following callback accepts a key");
                if page==1 && x>=5 {assert_eq!(e.name," ","symbol column 5 is a native zero-filled space");}
            }
        }
        // All short rows have 0x00 space padding in the actual ROM table,
        // including the letters' final columns and the symbols' blank cells.
        for (page,row,x) in [(0,2,7),(0,3,7),(1,2,7),(1,3,7),(2,0,5),(2,1,5),(2,3,5)] {
            let mut e=NameEntry::new_nickname("");e.page=page;e.y=row;e.x=x;
            let mut sfx=crate::sfx::SfxBus::new();
            frame(&mut e,&mut sfx,&[GbButton::A]);
            assert_eq!(e.name," ");assert_eq!(sounds(&sfx),vec!["SE_SELECT"]);
        }
    }

    /// Native input priority, shortcut buttons and space/EOS character keys.
    #[test]
    fn naming_shortcuts_spaces_and_button_priority_follow_native_input() {
        fn key(entry:&mut NameEntry,keys:&[GbButton])->Option<()> {
            init_keys();
            let mut input=InputState::new(); input.begin_frame();
            for key in keys {input.press(*key);}
            read_keys(&input);
            entry.update(&input)
        }
        let mut e=NameEntry::new_nickname("");
        assert_eq!(key(&mut e,&[GbButton::A,GbButton::B,GbButton::Select,GbButton::Start,GbButton::Right]),None);
        assert_eq!(e.name,"A");
        assert_eq!((e.x,e.y,e.page),(0,0,0),"A outranks other buttons and D-pad");
        assert_eq!(key(&mut e,&[GbButton::B,GbButton::Select,GbButton::Start,GbButton::Right]),None);
        assert!(e.name.is_empty());
        assert_eq!((e.x,e.y,e.page),(0,0,0),"B outranks SELECT/START and D-pad");
        assert_eq!((e.flash_button,e.flash_shown,e.flash_keep),(BUTTON_BACK,4,false));
        e.x=6; e.y=0;
        key(&mut e,&[GbButton::A]);
        assert_eq!(e.name," ","the uppercase space key inserts CHAR_SPACE");
        assert_eq!(e.confirmed_name("OLD"),"OLD");
        e.x=0;
        key(&mut e,&[GbButton::A]);
        assert_eq!(e.name," A","typed leading space survives");
        key(&mut e,&[GbButton::B]);
        assert_eq!(e.name," ");
        key(&mut e,&[GbButton::Start,GbButton::Right]);
        assert_eq!((e.x,e.y),(e.column_count(),BUTTON_OK));
        assert_eq!(e.name," ","START moves to OK without confirming");
        assert_eq!(key(&mut e,&[GbButton::A]),Some(()));
        assert_eq!(e.flash_button,BUTTON_OK);
        let mut e=NameEntry::new_nickname("");
        key(&mut e,&[GbButton::Select,GbButton::Start,GbButton::Right]);
        assert!(e.page_swap.is_some());
        assert_eq!((e.x,e.y),(0,0),"SELECT outranks START/D-pad");
        assert_eq!(e.page,0);
        for _ in 0..34 {key(&mut e,&[]);}
        assert_eq!(e.page,1);
        key(&mut e,&[GbButton::Select]);
        for _ in 0..34 {key(&mut e,&[]);}
        assert_eq!(e.page,2);
        e.x=5; e.y=0;
        key(&mut e,&[GbButton::A]);
        assert_eq!(e.name," ","symbols' zero-filled cell is CHAR_SPACE");
        key(&mut e,&[GbButton::B]);
        e.x=3; e.y=2;
        key(&mut e,&[GbButton::A]);
        assert_eq!(e.name,"♀");
        e.x=e.column_count(); e.y=BUTTON_BACK;
        key(&mut e,&[GbButton::A]);
        assert!(e.name.is_empty());
        // SpriteCB_Underscore sees BACK's new text position in this same
        // callback; the retained ROM framebuffer sequence covers its ramp.
        assert_eq!(e.entry_pos_frame+1,e.frames,"BACK starts the underline in its current sprite callback");
    }

    #[test]
    fn naming_space_keys_have_visible_markers() {
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
        let col=Rgba::rgb(250,250,250);
        let shadow=Rgba::rgb(80,80,80);
        let mut actual=FrameBuffer::new(config,Rgba::BLACK);
        draw_keyboard_row_glyphs(&mut actual,0,0,0,col,shadow);
        let mut expected=FrameBuffer::new(config,Rgba::BLACK);
        crate::battle::draw_text_shadow_ls(&mut expected,127,81,"_",col,shadow,0);
        for y in 81..97 {
            for x in 127..139 {
                let i=(y*240+x)*4;
                assert_eq!(&actual.data[i..i+4],&expected.data[i..i+4],"space marker differs at ({x},{y})");
            }
        }
    }

    /// The cursor's button column and the flash the selected button runs —
    /// `HandleDpadMovement`'s key-row mapping and `Task_UpdateButtonFlash`'s
    /// ramp (src/naming_screen.c:1610-1003). The pixel side of the same
    /// mechanism was measured against the ROM's own frames
    /// (docs/regression-m674).
    #[test]
    fn the_naming_cursor_uses_the_button_column() {
        crate::game::init_keys();
        let mut e = NameEntry::new(false);
        let frame = |e: &mut NameEntry, key: Option<GbButton>| {
            let mut input = InputState::new();
            input.begin_frame();
            if let Some(k) = key {
                input.press(k);
            }
            crate::game::read_keys(&input);
            e.update(&input);
        };
        // `ReadKeys` fires a key on the frame it goes down, so a repeat press
        // needs the release frame in between.
        let step = |e: &mut NameEntry, key: GbButton| {
            frame(e, Some(key));
            frame(e, None);
        };
        // LEFT from the first key wraps onto the button column, at the button
        // its key row maps to (`sKeyRowToButtonRow[0]` = 0, PAGE).
        step(&mut e, GbButton::Left);
        assert_eq!((e.x, e.y), (8, BUTTON_PAGE));
        assert_eq!(e.flash_button, BUTTON_PAGE, "the PAGE button flashes");
        assert_eq!(e.flash_shown, 6, "`StartButtonFlash` opens at 4, then +2");
        frame(&mut e, None);
        assert_eq!(e.flash_shown, 6);
        frame(&mut e, None);
        assert_eq!(e.flash_shown, 8, "two a step, three frames apart");
        // Off the column: the top button maps back to key row 0
        // (`sButtonRowToKeyRow[0]`), and the flash stops being written.
        step(&mut e, GbButton::Left);
        assert_eq!((e.x, e.y), (7, 0));
        assert_eq!(e.flash_shown, 0, "off the button, off the flash");
        // Down to key row 1 and onto the column (past the last key): that
        // row's button is BACK (`sKeyRowToButtonRow[1]` = 1) …
        step(&mut e, GbButton::Down);
        step(&mut e, GbButton::Right);
        assert_eq!((e.x, e.y), (8, BUTTON_BACK));
        assert_eq!(e.flash_button, BUTTON_BACK);
        // … and the middle button returns to the row it came from (tButtonId).
        step(&mut e, GbButton::Left);
        assert_eq!((e.x, e.y), (7, 1));
        // Key row 3 maps to the OK button, the column's last row.
        step(&mut e, GbButton::Down);
        assert_eq!((e.x, e.y), (7, 2), "down one");
        step(&mut e, GbButton::Down);
        assert_eq!((e.x, e.y), (7, 3), "down two");
        step(&mut e, GbButton::Right);
        assert_eq!((e.x, e.y), (8, BUTTON_OK));
        // A on it finalises the name.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        crate::game::read_keys(&input);
        assert_eq!(e.update(&input), Some(()));
    }

    /// The page swap (`StartPageSwapAnim` + `PageSwapSprite_SlideOff/SlideOn`):
    /// the input dies, the keyboard layers slide past each other for 32 frames,
    /// the label switches to the incoming page's own art and only then does the
    /// page index move.
    #[test]
    fn the_naming_page_swap_slides_the_layers() {
        crate::game::init_keys();
        let mut e = NameEntry::new(false);
        let frame = |e: &mut NameEntry, key: Option<GbButton>| {
            let mut input = InputState::new();
            input.begin_frame();
            if let Some(k) = key {
                input.press(k);
            }
            crate::game::read_keys(&input);
            e.update(&input);
        };
        // Onto the button column's PAGE button, then A.
        frame(&mut e, Some(GbButton::Left));
        frame(&mut e, None);
        assert_eq!((e.x, e.y), (8, BUTTON_PAGE));
        frame(&mut e, Some(GbButton::A));
        frame(&mut e, None);
        let swap = e.page_swap.as_ref().expect("the swap is running");
        assert_eq!(swap.t, 0, "StartPageSwap explicitly calls Init; scrolling starts next callback");
        assert_eq!(e.page, KB_PAGE_UPPER, "the page itself has not moved yet");
        // The label slides past the box (`y2` 0 → 8), jumps back to -4 for one
        // hidden frame and climbs home — while wearing the *next* page's art
        // (`SetPageSwapButtonGfx(sPage + 1)`; `PageSwapSprite_SlideOff/On`).
        let mut ys = Vec::new();
        let mut switched_at = None;
        for i in 0..20 {
            frame(&mut e, None);
            let swap = e.page_swap.as_ref().unwrap();
            ys.push(swap.label_y2);
            if swap.label_switched && switched_at.is_none() {
                switched_at = Some(i);
                assert!(swap.label_hidden, "the switch hides it for one frame");
            }
        }
        assert_eq!(
            &ys[..12],
            // The eight is never *drawn*: the frame that would show it jumps
            // to -4 in the same step.
            &[2, 3, 4, 5, 6, 7, -4, -3, -2, -1, 0, 0],
            "the slide down, the jump and the climb back"
        );
        assert!(switched_at.is_some(), "the label switched");
        // The scroll runs 32 frames; the priorities swap at the halfway mark
        // and the page advances at the end, with the input back.
        for _ in 0..14 {
            frame(&mut e, None);
        }
        assert!(e.page_swap.is_none(), "the scroll is over");
        assert_eq!(e.page, KB_PAGE_LOWER, "the page advanced after the task destruction callback");
        assert_eq!((e.x, e.y), (8, BUTTON_PAGE), "and the cursor is clamped");
        assert_eq!(
            e.flash_button, BUTTON_PAGE,
            "the input is back (the flash re-arms)"
        );
    }

    /// The layers trade priorities halfway through the scroll
    /// (`SWAP(bg1Priority, bg2Priority)`, src/naming_screen.c:871).
    #[test]
    fn the_naming_page_swap_trades_the_layer_priorities() {
        crate::game::init_keys();
        let mut e = NameEntry::new(false);
        let frame = |e: &mut NameEntry, key: Option<GbButton>| {
            let mut input = InputState::new();
            input.begin_frame();
            if let Some(k) = key {
                input.press(k);
            }
            crate::game::read_keys(&input);
            e.update(&input);
        };
        frame(&mut e, Some(GbButton::Left));
        frame(&mut e, None);
        frame(&mut e, Some(GbButton::A));
        for _ in 0..12 {
            frame(&mut e, None);
        }
        let swap = e.page_swap.as_ref().unwrap();
        assert!(swap.t < 64 && !swap.priorities_swapped, "before the halfway mark (t={})", swap.t);
        for _ in 0..5 {
            frame(&mut e, None);
        }
        let swap = e.page_swap.as_ref().unwrap();
        assert!(swap.t >= 64 && swap.priorities_swapped, "after it (t={})", swap.t);
    }

    #[test]
    fn naming_full_buffer_waits_for_end_then_task_callback_at_all_caps() {
        fn frame(e:&mut NameEntry,keys:&[GbButton])->Option<()> {
            init_keys();let mut i=InputState::new();i.begin_frame();
            for key in keys {i.press(*key);}
            read_keys(&i);e.update(&i)
        }
        for mut e in [NameEntry::new(false),NameEntry::new(true),NameEntry::new_box(""),NameEntry::new_nickname("")] {
            e.name="A".repeat(e.max-1);
            assert_eq!(frame(&mut e,&[GbButton::A]),None);
            assert_eq!(e.name.chars().count(),e.max);
            assert_eq!(e.cursor_anim,Some(0),"press executes BeginAnim, delay=7");
            assert!(e.move_to_ok);
            for age in 1..=16 {
                assert_eq!(frame(&mut e,&[GbButton::A,GbButton::B,GbButton::Select,GbButton::Start,GbButton::Right]),None);
                assert_eq!(e.cursor_anim,Some(age));
                assert_eq!((e.x,e.y),(0,0),"at age {age} task still sees animEnded false");
                assert!(e.move_to_ok);
                assert_eq!(e.name,"A".repeat(e.max),"disabled input cannot mutate the full name");
                assert_eq!(e.pending_sound,None,"blocked keys emit no SE");
            }
            assert_eq!(frame(&mut e,&[GbButton::A,GbButton::B,GbButton::Start]),None);
            assert_eq!(e.cursor_anim,None);
            assert!(!e.move_to_ok);
            assert_eq!((e.x,e.y),(e.column_count(),BUTTON_OK));
            assert_eq!(e.pending_sound,None,"enabling task callback still consumes no input event");
            assert_eq!(frame(&mut e,&[GbButton::A]),Some(()));
            assert_eq!(e.pending_sound,Some(firered_data::sfx::SE_SELECT));
        }
        let mut e=NameEntry::new(false);
        frame(&mut e,&[GbButton::A]);
        for _ in 0..16 {frame(&mut e,&[]);}
        assert_eq!(e.cursor_anim,Some(16));
        assert_eq!((e.x,e.y),(0,0));
        frame(&mut e,&[]);
        assert_eq!(e.cursor_anim,None,"non-full name also restarts the outline only after END");
        assert_eq!((e.x,e.y),(0,0));
        assert!(!e.move_to_ok);
    }

    #[test]
    fn naming_delete_flash_retains_native_palette_until_restore() {
        fn frame(e:&mut NameEntry,key:Option<GbButton>) {
            init_keys();let mut i=InputState::new();i.begin_frame();
            if let Some(key)=key {i.press(key);}
            read_keys(&i);e.update(&i);
        }
        let ring=firered_data::naming_gen::BACK_BUTTON_RING;
        let pixel=ring.chunks_exact(4).position(|p|p[3]!=0 && p[..3].iter().any(|c|*c<248)).unwrap();
        let base=&ring[pixel*4..pixel*4+4];
        let (x,y)=(184+(pixel%40) as u32,104+(pixel/40) as u32);
        let mut e=NameEntry::new(false);
        let mut expected=vec![4,6,6,8,8,10,10,12,12,14,14];
        expected.extend([16;16]);expected.extend([12,12,8,8,4,4]);
        for (i,k) in expected.into_iter().enumerate() {
            frame(&mut e,(i==0).then_some(GbButton::B));
            assert_eq!((e.flash_button,e.flash_shown),(BUTTON_BACK,k),"native palette write {i}");
            assert_eq!(e.flash_allow,i<32);
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            e.draw(&mut fb);
            let blend=|c:u8| {let n=(c>>3) as u32;let n=n+(((31-n)*k as u32)>>4);((n<<3)|(n>>2)) as u8};
            assert_eq!(fb.get_pixel(x,y),Some(Rgba::rgb(blend(base[0]),blend(base[1]),blend(base[2]))));
        }
        assert_eq!((e.flash_color,e.flash_shown),(0,4),"the zero ramp state was never written to the palette");
        for _ in 0..10 {frame(&mut e,None);assert_eq!(e.flash_shown,4);}
        frame(&mut e,Some(GbButton::A));
        assert_eq!(e.flash_shown,4,"CHAR's non-interrupting COUNT request preserves the old button palette");
        e.x=e.column_count();e.y=BUTTON_OK;
        frame(&mut e,None);
        assert_eq!((e.flash_button,e.flash_shown),(BUTTON_OK,4));
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        e.draw(&mut fb);
        assert_eq!(fb.get_pixel(x,y),Some(Rgba::rgb(base[0],base[1],base[2])),"changing button restores the old BACK entry");
        e.try_start_button_flash(BUTTON_COUNT,false,true);
        e.tick_button_flash();
        assert_eq!((e.flash_button,e.flash_shown),(BUTTON_COUNT,0),"interrupting COUNT restores then stops palette writes");
    }

    /// A key press squishes the cursor (`sAnim_CursorSquish`) and a press that
    /// fills the name parks it on OK with the input disabled until the
    /// animation is done (`STATE_MOVE_TO_OK_BUTTON`, src/naming_screen.c:1497).
    #[test]
    fn a_full_name_squishes_the_cursor_onto_ok() {
        crate::game::init_keys();
        let mut e = NameEntry::new(false);
        let frame = |e: &mut NameEntry, key: Option<GbButton>| {
            let mut input = InputState::new();
            input.begin_frame();
            if let Some(k) = key {
                input.press(k);
            }
            crate::game::read_keys(&input);
            e.update(&input);
        };
        // Seven A's: the cursor stays on the key while there is room, and each
        // press plays the squish.
        for i in 0..7 {
            frame(&mut e, Some(GbButton::A));
            frame(&mut e, None);
            assert!(e.cursor_anim.is_some(), "press {i} squishes the cursor");
        }
        assert_eq!(e.name(), "AAAAAAA");
        assert!(e.move_to_ok, "a full name walks the cursor to OK");
        assert_eq!((e.x, e.y), (0, 0), "not there until the squish ends");
        // The squish runs sixteen frames — `ANIMCMD_FRAME(4, 8)` then
        // `ANIMCMD_FRAME(8, 8)` — and only when it ends does the cursor land
        // on the OK button.
        let mut squash = 0;
        let mut fill = 0;
        for _ in 0..14 {
            frame(&mut e, None);
            match e.cursor_anim {
                Some(t) if t < 8 => squash += 1,
                Some(_) => fill += 1,
                None => panic!("the squish ended early"),
            }
            assert_eq!((e.x, e.y), (0, 0), "still on the key");
        }
        assert_eq!((squash, fill), (6, 8), "eight frames each, minus the press's own");
        frame(&mut e, None);
        assert_eq!(e.cursor_anim,Some(16),"END keeps the final tile on the key");
        assert!(e.move_to_ok,"task has not observed this callback's END yet");
        assert_eq!((e.x,e.y),(0,0));
        frame(&mut e,None);
        assert_eq!(e.cursor_anim,None,"SpriteCB restarts the outline after END");
        assert_eq!((e.x,e.y),(e.column_count(),BUTTON_OK),"next task callback observes animEnded");
    }

    /// M351: the mGBA save-layout table (save_layout.lua) carries the
    /// decomp-verified offsets the ROM-side trace keys depend on — values
    /// here are a second transcription from the decomp headers, plus
    /// layout self-consistency equations.
    #[test]
    fn save_layout_table_matches_decomp() {
        let src = include_str!("../../../../../tools/mgba/save_layout.lua");
        let get = |src: &str, name: &str| -> i64 {
            let mut from = 0;
            while let Some(i) = src[from..].find(name) {
                let abs = from + i;
                let rest = src[abs + name.len()..].trim_start();
                if rest.starts_with('=') {
                    let digits = rest[1..].trim_start();
                    let digits = digits.strip_prefix("0x").unwrap_or(digits);
                    let hex: String =
                        digits.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                    return i64::from_str_radix(&hex, 16).unwrap();
                }
                from = abs + name.len();
            }
            panic!("key {name} not found");
        };
        // Second-source values (decomp headers).
        assert_eq!(get(src, "SB2_SIZE"), 0xF24, "SaveBlock2 size (global.h:359)");
        assert_eq!(get(src, "SB1_SIZE"), 0x3D68, "SaveBlock1 size (global.h:822)");
        assert_eq!(get(src, "TID"), 0x0A, "playerTrainerId (global.h:332)");
        assert_eq!(get(src, "LAST_HEAL"), 0x1C, "lastHealLocation (global.h:765)");
        assert_eq!(get(src, "DAYCARE"), 0x2F80, "daycare (global.h:802)");
        assert_eq!(get(src, "BOX_NAMES"), 0x8344, "boxNames (storage.h:48)");
        assert_eq!(get(src, "DAYCARE_MON_SIZE"), 0x8C, "DaycareMon stride");
        // Self-consistency equations.
        assert_eq!(get(src, "STORAGE_DELTA"), 0xF24 + 0x3D68);
        assert_eq!(
            get(src, "BOX_NAMES"),
            get(src, "BOXES") + 14 * 30 * get(src, "BOX_MON_SIZE"),
            "BoxPokemon stride × slots lands on boxNames"
        );
        // steps sits after mon(80) + mail(54) + pad(2).
        assert_eq!(get(src, "DAYCARE_MON_STEPS"), 80 + 54 + 2);
    }

    /// Route 24 mystery trainer: NUGGET first then the fight, and the
    /// POKé FLUTE wakes sleeping party mons (never consumed).
    #[test]
    fn route24_rocket_nugget_and_flute() {
        let mut g = game_on("Route24", 12, 16);
        press(&mut g, GbButton::Up); // face the mystery trainer (12,15)
        press(&mut g, GbButton::A);
        // His own script runs the exchange now (M754): the prize line, the
        // `checkitemspace`/`giveitem_msg` pair that hands the NUGGET over, the
        // TEAM ROCKET pitch under `playbgm MUS_ENCOUNTER_ROCKET`, and then
        // `trainerbattle_no_intro` — all in one go.
        let said = field029_drive_until(&mut g, "Nugget Bridge prize, Rocket pitch and battle", |g|g.battle.is_some());
        let b = g.battle.as_ref().expect("rocket fight after the nugget");
        assert_eq!(b.trainer_id.as_deref(), Some("TEAM_ROCKET_GRUNT_6"));
        assert!(g.bag.count("NUGGET") == 1, "nugget given before the fight");
        let all = said.join(" ").replace('\n', " ");
        assert!(all.contains("fabulous prize"), "{all}");
        assert!(all.contains("NUGGET"), "the hand-over box: {all}");
        assert!(all.contains("TEAM ROCKET"), "the pitch: {all}");
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 70;
            b.player.hp = 70;
            b.player.attack = 70;
            b.player.defense = 70;
            b.player.speed = 70;
            b.player.sp_atk = 70;
            b.player.sp_def = 70;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "rocket battle must finish");
        // The run picks itself back up after the battle: the post-battle line,
        // then `…_BattleRocket`'s own `setvar VAR_MAP_SCENE_ROUTE24, 1` — and
        // from then on the rocket's first `goto_if_eq VAR_MAP_SCENE_ROUTE24, 1`
        // sends him down the `…_RocketPostBattle` arm instead of a rematch.
        let said = drive_scene(&mut g, 600);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_ROUTE24"),
            1,
            "…_BattleRocket's own `setvar` ran"
        );
        assert!(g.story_flags.iter().any(|f| f == "route24_nugget"));
        assert!(g.battle.is_none(), "no rematch");
        assert!(
            said.iter().any(|t| t.contains("top leader")),
            "post-battle line: {said:?}"
        );
        assert!(g.bag.count("NUGGET") == 1, "no second nugget");
        // POKé FLUTE: wakes the sleeping lead without consuming.
        let mut g2 = game_on("Route1", 12, 6);
        g2.bag.add("POKE_FLUTE", 1);
        g2.party[0].status = Some(firered_data::StatusCondition::Sleep(3));
        flute_bag_use(&mut g2);
        tm_field_wait(&mut g2, "Poke Flute fanfare and result", |g|flute_bag_phase(g) == "Final");
        assert_eq!(flute_bag_printer(&g2)["raw"], serde_json::json!(poke_flute::Message::Awakened.raw()));
        flute_bag_finish(&mut g2);
        assert!(g2.party[0].status.is_none(), "awake");
        assert!(g2.bag.count("POKE_FLUTE") == 1, "flute not consumed");
    }

    #[test]
    fn last_talked_script_write_retargets_object_and_next_interaction_resets_it() {
        let mut g=game_on("PalletTown",8,8);
        let owner=g.npcs.iter().position(|n|n.script=="PalletTown_EventScript_FatMan").unwrap();
        let other=g.npcs.iter().enumerate().find(|(i,n)|*i!=owner&&n.local_id_num!=0).map(|(i,_)|i).unwrap();
        let id=g.npcs[other].local_id_num;
        assert!(g.start_object_script("PalletTown_EventScript_FatMan",Some(owner)));
        assert_eq!(g.vars.get("VAR_LAST_TALKED"),g.npcs[owner].local_id_num);
        g.set_var("VAR_LAST_TALKED",id);
        assert_eq!(g.script_handle("VAR_LAST_TALKED",Some(owner)),id.to_string());
        assert!(matches!(g.script_object_arg("VAR_LAST_TALKED",Some(owner)),ScriptObject::Npc(i) if i==other));
        assert_eq!(g.template_target("VAR_LAST_TALKED",Some(owner)),g.npcs[other].local_id);
        g.set_var("VAR_LAST_TALKED",0);
        assert!(matches!(g.script_object_arg("VAR_LAST_TALKED",Some(owner)),ScriptObject::None));
        g.script_run=None;g.dialogue=None;
        assert!(g.start_object_script("PalletTown_EventScript_FatMan",Some(owner)));
        assert!(matches!(g.script_object_arg("VAR_LAST_TALKED",Some(owner)),ScriptObject::Npc(i) if i==owner));
    }

    /// Navel Rock: Lugia runs its original object script and knockout tail.
    #[test]
    fn navel_rock_lugia_original_script() {
        let mut g = game_on("NavelRock_Base", 10, 16);
        press(&mut g, GbButton::Up); // face Lugia (10,15)
        press(&mut g, GbButton::A);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        for _ in 0..1500 { if g.battle.is_some() { break; } idle_frames(&mut g, 1); }
        let b = g.battle.as_ref().expect("Lugia battle after the original shakes and cry");
        assert_eq!(b.enemy.species, "LUGIA");
        assert_eq!(b.enemy.level, 70);
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 75;
            b.player.max_hp = 260;
            b.player.hp = 260;
            b.player.attack = 300;
            b.player.defense = 200;
            b.player.speed = 200;
            b.player.sp_atk = 300;
            b.player.sp_def = 200;
            // 2 PP worth of headroom for PRESSURE (each enemy move costs 2).
            b.player.moves = vec![("HYDRO_PUMP".to_string(), 15)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Lugia battle must finish");
        settle_field(&mut g);
        assert!(g.has_flag("FLAG_LUGIA_FLEW_AWAY"));
        assert!(!g.has_flag("FLAG_FOUGHT_LUGIA"), "knockout takes the flew-away branch");
        assert!(!on_field(&g).any(|n| n.sprite_name == "lugia"), "Lugia gone");
    }

    /// Ice sliding (`ForcedMovement_Slip`, src/field_player_avatar.c:330-333 →
    /// `PlayerWalkFast` = `MOVE_SPEED_FAST_1`, src/event_object_movement.c:
    /// 8885-8895): landing on MB_ICE slides the player on in the step's own
    /// direction at 2 px a frame, chaining while the tiles stay ice; the slide
    /// ends where a tile stops it (`DoForcedMovement` asks the map first) and
    /// the pad gets the field back there.
    #[test]
    fn ice_slides_until_off_ice() {
        // Icefall Cave B1F's ice row at y=2: (16,2)..(18,2) are walkable ice
        // and (19,2) is a wall, so an eastward entry slides two tiles and
        // stops on the wall.
        let mut g = game_on("FourIsland_IcefallCave_B1F", 15, 2);
        for x in 16..=18 {
            assert_eq!(g.map.behavior_at(x, 2), MB_ICE, "({x},2) is ice");
        }
        // The step onto the ice is the field's own walking 16.
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (16, 2), "the ice is entered");
        assert_eq!(g.actor.px(), 256.0);
        assert_eq!(
            g.current_push,
            Some((Direction::Right, firered_data::movement::Speed::Fast)),
            "the slip is armed at the running speed"
        );
        // The slide starts the frame after the landing (the hand-over itself
        // moves no pixel) and runs 2 px a frame — half a tile in 4 frames.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.px(), 256.0, "the hand-over frame moves no pixel");
        for _ in 0..4 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.px(), 264.0, "4 frames in: half the tile");
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (16, 2), "still in flight at 7 frames");
        assert_eq!(g.actor.px(), 270.0);
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.tile(), (17, 2), "8 frames carry the tile");
        assert_eq!(g.actor.px(), 272.0, "…and no further");
        // The next ice tile takes the same 8 with no gap: the landing frame
        // arms the slip again, and the pad (never read while one plays) cannot
        // steer it.
        for _ in 0..8 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (18, 2), "the next ice tile in 8 more");
        // (19,2) is a wall: `DoForcedMovement` cancels the slide there, so the
        // push drops and the pad is live again.
        assert_eq!(g.current_push, None, "the blocked slide drops its push");
        // A pad step back west is a normal 16-frame walk, and landing on the
        // ice arms the slip in the *new* direction (the step's own).
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.actor.tile(), (17, 2), "the pad walks again");
        assert_eq!(
            g.current_push,
            Some((Direction::Left, firered_data::movement::Speed::Fast)),
            "the new entry direction"
        );
        // The shelf's west edge (15,2) is a wall, so the westward slide
        // carries one tile and stops there — the pad comes back.
        pump_frames(&mut g, 40);
        assert_eq!(g.actor.tile(), (16, 2), "one tile west, then the edge");
        assert_eq!(g.current_push, None, "the blocked slide stops");
    }

    /// Strength pushes move a boulder exactly one tile (FRLG
    /// StartStrengthAnim applies a single walk step; the old multi-tile
    /// slide was the Gen 1 rule), and pushing it onto an MB_FALL_WARP hole
    /// drops it through: gone from this floor, its flagged twin revealed on
    /// the floor below (HandleBoulderFallThroughHole reveal flag). Silent
    /// refusal without a STRENGTH user.
    #[test]
    fn strength_pushes_one_tile_and_drops_through_holes() {
        let mut g = game_on("SeafoamIslands_B3F", 6, 16);
        // Establish the running-current state (the Route20 reset state):
        // both B4F drains hidden, no stop yet.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT");
        g.enter_map("SeafoamIslands_B3F", 6, 16);
        // Without STRENGTH: nothing moves (silent, FRLG-like).
        step(&mut g, GbButton::Down, 3);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (6, 17)),
            "boulder unmoved without STRENGTH"
        );
        settle_bump(&mut g);
        // M809: the ROM's own gate — `FLAG_SYS_USE_STRENGTH`, the flag using
        // STRENGTH sets (`TryPushBoulder`, src/field_player_avatar.c:623-626).
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Down, 3); // the push starts (M810)
        wait_for_the_push(&mut g);
        // The one-tile push landed on the hole at (6,18): the boulder fell
        // through and left this floor; the player steps in behind.
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (6, 18)),
            "boulder fell through the hole"
        );
        step(&mut g, GbButton::Down, STEP); // into the tile it left
        assert_eq!(g.actor.tile(), (6, 17));
        assert_eq!(
            g.flags.get("FLAG_HIDE_SEAFOAM_B3F_BOULDER_3"),
            Some(true),
            "source boulder hidden on this floor"
        );
        assert!(
            !g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            "B4F drain boulder revealed"
        );
        // B4F now shows the fallen boulder at its drain tile (8,18).
        g.enter_map("SeafoamIslands_B4F", 8, 19);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (8, 18)),
            "B4F boulder revealed at the drain"
        );
        // One drain plugged is not enough: the current still runs.
        assert!(!g
            .story_flags
            .iter()
            .any(|f| f == "seafoam_b4f_current_stopped"));
    }

    /// Mt. Ember Exterior boulder (22,45): one push moves it exactly one
    /// tile right and the move persists across save/load — a second map
    /// where FRLG places PUSHABLE_BOULDER objects.
    #[test]
    fn mtember_boulder_pushes_one_tile() {
        // Without STRENGTH the boulder refuses to budge (silent, FRLG-like).
        let mut g = game_on("MtEmber_Exterior", 21, 45);
        step(&mut g, GbButton::Right, 3);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (22, 45)),
            "boulder unmoved without STRENGTH"
        );
        settle_bump(&mut g);
        // M809: the ROM's own gate — `FLAG_SYS_USE_STRENGTH`, the flag using
        // STRENGTH sets (`TryPushBoulder`, src/field_player_avatar.c:623-626).
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Right, 3); // the push starts (M810)
        wait_for_the_push(&mut g);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (23, 45)),
            "boulder moved exactly one tile"
        );
        // Persisted: the save records the move and reload restores it.
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(
            restored.boulder_moves.iter().any(|b| {
                b.map == "MtEmber_Exterior" && b.x == 22 && b.y == 45 && b.nx == 23 && b.ny == 45
            }),
            "boulder move recorded"
        );
        // Continue retains the saved visit, including this boulder's position.
        let mut g3 = FireRedGame::new("MtEmber_Exterior").unwrap();
        g3.load_save(&restored);
        assert!(
            on_field(&g3).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (23, 45)),
            "Continue retains the saved boulder position"
        );
    }

    /// Victory Road 3F boulder (33,18): one push moves it one tile left,
    /// persisted — the main-story Strength map.
    #[test]
    fn victory_road_boulder_pushes_one_tile() {
        let mut g = game_on("VictoryRoad_3F", 34, 18);
        step(&mut g, GbButton::Left, 3);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (33, 18)),
            "boulder unmoved without STRENGTH"
        );
        settle_bump(&mut g);
        // M809: the ROM's own gate — `FLAG_SYS_USE_STRENGTH`, the flag using
        // STRENGTH sets (`TryPushBoulder`, src/field_player_avatar.c:623-626).
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Left, 3); // the push starts (M810)
        wait_for_the_push(&mut g);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (32, 18)),
            "boulder moved exactly one tile"
        );
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(
            restored.boulder_moves.iter().any(|b| {
                b.map == "VictoryRoad_3F" && b.x == 33 && b.y == 18 && b.nx == 32 && b.ny == 18
            }),
            "boulder move recorded"
        );
    }

    /// M1064：推过的石头**只在这一次拜访里**留在被推到的格上——每次载图
    /// `LoadObjEventTemplatesFromHeader`（`src/overworld.c:405-436`，由
    /// `LoadMapFromWarp` :793 / `LoadMapFromCameraTransition` :760/:820 调）
    /// 都把地图自己的对象模板重新抄进存档块，所以再进来时石头回到模板位
    /// （`VictoryRoad_1F_OnLoad` 的岩墙也按 var 重建）。同一拜访里挪动的石头
    /// 走的是运行对象，链（`boulder_moves`）是端口自己给这段时间记的账。
    #[test]
    fn a_pushed_boulder_lives_only_for_its_visit() {
        let mut g = game_on("VictoryRoad_1F", 11, 19);
        for (x, y, nx, ny) in [(7, 18, 7, 19), (7, 19, 8, 19), (8, 19, 9, 19)] {
            g.boulder_moves.push(firered_data::BoulderMove {
                map: "VictoryRoad_1F".into(),
                x,
                y,
                nx,
                ny,
            });
        }
        place_boulders_by_chain(&mut g);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (9, 19)),
            "mid-visit the boulder rests where the last push left it {:?}", boulder_tiles(&g)
        );
        // …and the next load of the same map puts it back on its template
        // (the floor's own (7,18), `events.json`), with the chain's rows gone.
        g.enter_map("VictoryRoad_1F", 11, 19);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 18)),
            "a reload respawns the boulder on its template"
        );
        assert!(
            !g.boulder_moves.iter().any(|b| b.map == "VictoryRoad_1F"),
            "the visit's chain goes with it"
        );
        // Saving after that ordinary entry snapshots the reset position;
        // Continue now retains this snapshot rather than starting a visit.
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("VictoryRoad_1F").unwrap();
        g2.load_save(&restored);
        assert!(
            on_field(&g2).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 18)),
            "and so is loading the save"
        );
    }

    /// M1064：1F 的死锁复现（纯按键版在 `/tmp/m1064/vr_deadlock_repro.py`）。
    /// 1F 的按钮石推进 (20,16) 的 nook 之后，只要离开洞穴再回来，
    /// `Route23_OnTransition` 把 `VAR_MAP_SCENE_VICTORY_ROAD_1F` 归零、
    /// `VictoryRoad_1F_OnLoad` 把 (12,14)/(12,15) 的岩墙重建；按钮只在"石头
    /// **落到**它上面"那一拍开墙（`finish_boulder_push` 的 `p.switch` 分支），
    /// 而 (20,16) 南/东都是墙、石头推不出来也推不进第二块 —— 石头若不回模板位，
    /// 1F 北上的两条路（岩墙那条、x=4/5 那条被 (4,12) 的石头堵着）就都没有了。
    /// 收藏这一相：出洞再进来，石头回模板位、墙按 var 重建、**路照样走得通**
    /// （把按钮再推一次就开）。
    #[test]
    fn a_solved_victory_road_1f_still_has_a_way_north_after_a_revisit() {
        let mut g = game_on("VictoryRoad_1F", 18, 16);
        assert!(g.map.is_blocked(12, 14) && g.map.is_blocked(12, 15));
        // Mid-visit: the room's own (7,18) boulder is parked on the button,
        // the var reads 100 and the wall is open.
        g.boulder_moves.push(firered_data::BoulderMove {
            map: "VictoryRoad_1F".into(),
            x: 7,
            y: 18,
            nx: 20,
            ny: 16,
        });
        place_boulders_by_chain(&mut g);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (20, 16)),
            "the button boulder is parked {:?}", boulder_tiles(&g)
        );
        // (The wall itself is the var's + the switch's own `set_block`; the
        // fixture only needs the *boulder* parked, which is what the revisit
        // below is about.)
        // Leave to Route 23 and come back: the route's OnTransition zeroes the
        // var, the floor's OnLoad rebuilds the wall — and the boulder goes
        // back to its template, so the switch can be pressed again.
        g.enter_map("Route23", 5, 29);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VICTORY_ROAD_1F"), 0);
        g.enter_map("VictoryRoad_1F", 11, 20);
        assert!(g.map.is_blocked(12, 14) && g.map.is_blocked(12, 15));
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 18)),
            "the button boulder is back on its template, not stuck in the nook"
        );
        // The lane's first push still works, so the floor is solvable again.
        g.actor.place(7, 17, Direction::Down);
        g.actor.set_facing(Direction::Down);
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Down, 3);
        wait_for_the_push(&mut g);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 19)),
            "the boulder is pushable again {:?}", boulder_tiles(&g)
        );
    }

    /// Victory Road floor switch: a boulder pressed onto the MB_STRENGTH_
    /// BUTTON tile opens the rock barrier (RockBarrier -> Floor_Ledge swap).
    /// The barrier itself is the **var's** business and survives a reload
    /// (`OnLoad` rebuilds it only while the var isn't 100) — the boulder that
    /// pressed it goes back to its template with the visit (M1064,
    /// `drop_boulder_pushes_for`).
    #[test]
    fn victory_road_floor_switch_opens_barrier() {
        let mut g = game_on("VictoryRoad_1F", 18, 16);
        // Barrier closed on load: the passage tiles block.
        assert!(g.map.is_blocked(12, 14) && g.map.is_blocked(12, 15));
        // Mid-visit: a boulder parked beside the switch at (20,16).
        g.boulder_moves.push(firered_data::BoulderMove {
            map: "VictoryRoad_1F".into(),
            x: 16,
            y: 3,
            nx: 19,
            ny: 16,
        });
        place_boulders_by_chain(&mut g);
        // M809: the ROM's own gate — `FLAG_SYS_USE_STRENGTH`, the flag using
        // STRENGTH sets (`TryPushBoulder`, src/field_player_avatar.c:623-626).
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Right, 3); // the push starts (M810)
        wait_for_the_push(&mut g);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VICTORY_ROAD_1F"),0,"RunTasks schedules the floor script for the next callback");
        let label=g.events.coord_events.iter().find(|e|(e.x,e.y)==(20,16)).unwrap().script.as_deref().unwrap();
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some(label));
        field082_finish(&mut g,"original Victory Road floor switch, sound wait and template copy");
        assert_eq!(g.sfx.recent().iter().filter(|e|e.name=="SE_ICE_BREAK").count(),1);

        assert!(
            g.vars.get("VAR_MAP_SCENE_VICTORY_ROAD_1F") == 100,
            "switch pressed"
        );
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (20, 16)),
            "boulder rests on the button"
        );
        assert!(!g.map.is_blocked(12, 14) && !g.map.is_blocked(12, 15));
        // The opened passage persists across a save/load.
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("VictoryRoad_1F").unwrap();
        g2.load_save(&restored);
        assert!(!g2.map.is_blocked(12, 14) && !g2.map.is_blocked(12, 15));
    }

    #[test]
    fn locked_field_defers_new_current_steps_but_keeps_the_issued_walk_running() {
        let mut g = game_on("SeafoamIslands_B4F", 26, 20);
        for flag in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{flag}"));
        }
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT");
        g.enter_map("SeafoamIslands_B4F", 26, 20);
        assert_eq!(g.map.behavior_at(26, 20), MB_NORTHWARD_CURRENT);
        g.current_push = Some((Direction::Up, firered_data::movement::Speed::Fast2));
        g.script_lock = true;
        let mut input = InputState::new();
        for _ in 0..4 {
            input.begin_frame();
            g.update(&input);
            assert_eq!(g.actor.tile(), (26, 20));
            assert_eq!(g.actor.py(), 320.0);
            assert!(g.player_script_walk().is_none(), "lock does not issue player_step");
        }
        assert!(g.current_push.is_some(), "locking does not discard the pending current");
        g.script_lock = false;
        input.begin_frame();
        g.update(&input);
        assert!(g.player_script_walk().is_some(), "unlock dispatches the held current walk");
        // The lock gates CB1's new movement decisions, not the held action
        // already running in AnimateSprites (overworld.c:1406-1420, :1460).
        g.script_lock = true;
        for _ in 0..6 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (26, 19));
        assert_eq!(g.actor.py(), 304.0);
        for _ in 0..8 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (26, 19), "lock prevents a second forced walk");
    }

    /// Seafoam B4F northward current (ForcedMovement_Current): while it
    /// runs, every current tile sweeps the surfer one tile north until the
    /// ride ends on calm water; once both drain boulders are in, the channel
    /// swaps to the calm layout and the sweep is gone.
    #[test]
    fn seafoam_b4f_current_sweeps_then_calm() {
        let mut g = game_on("SeafoamIslands_B4F", 26, 21);
        g.party[0].moves.push(("SURF".to_string(), 15));
        // Hide both drain boulders (the Route20 reset state) so the current
        // runs; reload to apply.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT");
        g.enter_map("SeafoamIslands_B4F", 26, 21);
        assert_eq!(g.map.behavior_at(26, 21), MB_NORTHWARD_CURRENT);
        // One step onto the current: the ride takes over. Its forced step is
        // `MOVE_SPEED_FAST_2` (`MovementAction_RideWaterCurrentUp_Step0`,
        // src/event_object_movement.c:6273-6277): 16 px in 6 frames, not the
        // walking 16 — 3 frames in it is exactly half a tile north.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (26, 20), "the walk lands on the current");
        assert_eq!(g.actor.py(), 320.0);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.py(), 320.0, "the hand-over frame moves no pixel");
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.py(), 312.0, "3 frames in: 8 px, half the tile");
        for _ in 0..2 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (26, 20), "still in flight at 5 frames");
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.tile(), (26, 19), "6 frames carry the tile");
        assert_eq!(g.actor.py(), 304.0, "…and no further");
        // The ride keeps sweeping, one current tile at a time, until the
        // channel water stops being current.
        let mut input = InputState::new();
        for _ in 0..STEP * 4 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (26, 18), "swept north off the current");
        // Both drains plugged: the current stops for good and the west-pool
        // channel swaps to the calm-water layout (no sweep after reload).
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.retain(|s| s != &format!("hidden:{f}"));
        }
        g.enter_map("SeafoamIslands_B4F", 3, 16);
        assert!(
            g.story_flags
                .iter()
                .any(|f| f == "seafoam_b4f_current_stopped"),
            "current stopped with both drains plugged"
        );
        assert_ne!(
            g.map.behavior_at(3, 16),
            MB_NORTHWARD_CURRENT,
            "channel swapped to calm water"
        );
        let mut input = InputState::new();
        for _ in 0..STEP * 2 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (3, 16), "no sweep once calm");
    }

    /// The currents M990's northward channel left out
    /// (`ForcedMovement_Pushed{South,East}ByCurrent`, src/field_player_avatar.c:
    /// 384-401 → `PlayerRideWaterCurrent` = MOVE_SPEED_FAST_2): Seafoam B4F's
    /// eastward channel sweeps east at 6 frames a tile and the chain turns
    /// where the tiles do; B3F's southward channel stops where the map does
    /// (`DoForcedMovement`'s collision check).
    #[test]
    fn the_currents_use_their_own_direction() {
        // Both B4F drains hidden (the running layout): walk east onto the
        // eastward channel's first tile at (9,5).
        let mut g = game_on("SeafoamIslands_B4F", 8, 5);
        g.party[0].moves.push(("SURF".to_string(), 15));
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT");
        g.enter_map("SeafoamIslands_B4F", 8, 5);
        let field_before = (g.total_steps, rng_clock_checkpoint(&g));
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (9, 5), "the walk lands on the channel");
        assert_eq!(g.actor.px(), 144.0);
        assert_eq!(
            g.current_push,
            Some((Direction::Right, firered_data::movement::Speed::Fast2)),
            "the eastward tile arms its own direction"
        );
        // The hand-over frame moves no pixel; 3 frames in it is half a tile
        // (16 px in 6 frames).
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.px(), 144.0, "the hand-over frame moves no pixel");
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(
            (g.actor.px() - 152.0).abs() < 0.05,
            "3 frames in: half the tile (px {})",
            g.actor.px()
        );
        for _ in 0..2 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (9, 5), "still in flight at 5 frames");
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.tile(), (10, 5), "6 frames carry the tile");
        assert_eq!(g.actor.px(), 160.0, "…and no further");
        assert_eq!((g.total_steps,rng_action_draws(&g,field_before.1)),(field_before.0,0),
            "forced tiles do not spend field steps or global encounter draws");
        assert_eq!((g.wild_encounter.steps,g.wild_encounter.rate_draws),(0,0),
            "forced tiles do not run cooldown or independent rate dice");
        // The chain keeps the cadence to the channel's end and turns north
        // where the tiles do: (16,5) is MB_NORTHWARD_CURRENT.
        let mut idle = InputState::new();
        let mut path = Vec::new();
        let mut marks = Vec::new();
        let mut last = g.actor.tile();
        for f in 1..=70 {
            idle.begin_frame();
            g.update(&idle);
            if g.actor.tile() != last {
                last = g.actor.tile();
                path.push(last);
                marks.push(f);
            }
        }
        assert_eq!(
            path,
            vec![
                (11, 5),
                (12, 5),
                (13, 5),
                (14, 5),
                (15, 5),
                (16, 5),
                (16, 4),
                (16, 3),
                (16, 2),
                (16, 1)
            ],
            "east to the channel's end, then north up its column"
        );
        assert!(
            marks.windows(2).all(|w| w[1] - w[0] == 6),
            "6 frames a tile all the way: {marks:?}"
        );
        assert_eq!(g.current_push, None, "the column's end stops the ride");
        // B3F's southward channel (its drains hidden too): the tile carries
        // the surfer one tile south, and the tile below it is a different
        // elevation — the map's own wall stops the ride there.
        let mut s = game_on("SeafoamIslands_B3F", 16, 5);
        s.party[0].moves.push(("SURF".to_string(), 15));
        for f in [
            "FLAG_HIDE_SEAFOAM_B3F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2",
        ] {
            s.story_flags.push(format!("hidden:{f}"));
        }
        s.story_flags
            .retain(|x| x != "seafoam_b3f_current_stopped");
        s.enter_map("SeafoamIslands_B3F", 16, 5);
        step(&mut s, GbButton::Left, STEP);
        assert_eq!(s.actor.tile(), (15, 5), "the walk lands south of the row");
        assert_eq!(
            s.current_push,
            Some((Direction::Down, firered_data::movement::Speed::Fast2)),
            "the southward tile arms its own direction"
        );
        pump_frames(&mut s, 20);
        assert_eq!(s.actor.tile(), (15, 6), "one tile south, then the map");
        assert_eq!(s.current_push, None, "the blocked sweep drops its push");
        // The stopped layout retains currents in the small stair pool.
        // Its wash-in scene is now runnable: enter at the original (27,21),
        // let its three scripted steps cross the pool, then clear the arm.
        let mut c = game_on("SeafoamIslands_B4F", 27, 21);
        c.party[0].moves.push(("SURF".to_string(), 15));
        c.vars.set("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F", 1);
        c.enter_map("SeafoamIslands_B4F", 27, 21);
        assert!(c.story_flags.iter().any(|f| f == "seafoam_b4f_current_stopped"));
        assert_eq!(c.map.behavior_at(27, 19), MB_NORTHWARD_CURRENT);
        pump_frames(&mut c, 120);
        assert_eq!(c.actor.tile(), (27, 18), "three original wash-in steps leave the pool");
        assert_eq!(c.vars.get("VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F"), 0);
        assert_eq!(c.current_push, None, "the calm tile ends the ride");
    }

    /// The waterfall's own row of the forced-movement table
    /// (`{MetatileBehavior_IsWaterfall, ForcedMovement_PushedSouthByCurrent}`,
    /// src/field_player_avatar.c:246 → `PlayerRideWaterCurrent` = FAST_2): a
    /// surfer standing on a fall is swept down it one tile per 6 frames until
    /// the tiles stop being water — the HM climb (M850) is the other half of
    /// the waterfall's field behaviour and stays separate.
    #[test]
    fn the_waterfall_sweeps_the_surfer_down() {
        // Icefall Cave Entrance: the fall's column x=17 spans y=14..20 with a
        // walkable base at y=21.
        let mut g = game_on("FourIsland_IcefallCave_Entrance", 17, 13);
        g.party[0].moves.push(("SURF".to_string(), 15));
        g.enter_map("FourIsland_IcefallCave_Entrance", 17, 13);
        step(&mut g, GbButton::Down, firered_data::movement::Speed::Fast.frames());
        assert_eq!(g.actor.tile(), (17, 14), "the walk lands on the fall");
        assert_eq!(g.actor.py(), 224.0);
        assert_eq!(
            g.current_push,
            Some((Direction::Down, firered_data::movement::Speed::Fast2)),
            "the fall sweeps south"
        );
        // The hand-over frame moves no pixel; 3 frames in it is half a tile.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.py(), 224.0, "the hand-over frame moves no pixel");
        for _ in 0..3 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(
            (g.actor.py() - 232.0).abs() < 0.05,
            "3 frames in: half the tile (py {})",
            g.actor.py()
        );
        for _ in 0..2 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.actor.tile(), (17, 14), "still in flight at 5 frames");
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.tile(), (17, 15), "6 frames carry the tile");
        assert_eq!(g.actor.py(), 240.0, "…and no further");
        // The chain carries the surfer down the whole column (7 tiles) and
        // stops on the base, which is not a fall.
        let mut idle = InputState::new();
        let mut path = Vec::new();
        let mut marks = Vec::new();
        let mut last = g.actor.tile();
        for f in 1..=60 {
            idle.begin_frame();
            g.update(&idle);
            if g.actor.tile() != last {
                last = g.actor.tile();
                path.push(last);
                marks.push(f);
            }
        }
        assert_eq!(
            path,
            (16..=21).map(|y| (17, y)).collect::<Vec<_>>(),
            "one tile a sweep down the column"
        );
        assert!(
            marks.windows(2).all(|w| w[1] - w[0] == 6),
            "6 frames a tile all the way: {marks:?}"
        );
        assert_eq!(g.actor.tile(), (17, 21), "the base stops the ride");
        assert_eq!(g.current_push, None);
    }

    /// Unrelated map loads must never solve Seafoam's drain puzzle.
    #[test]
    fn seafoam_current_stop_belongs_to_the_floor_transition() {
        let mut g = game_on("PalletTown", 10, 10);
        for flag in ["FLAG_STOPPED_SEAFOAM_B3F_CURRENT", "FLAG_STOPPED_SEAFOAM_B4F_CURRENT"] {
            assert!(!g.has_flag(flag), "new game has not solved {flag}");
        }
        g.enter_map("Route1", 10, 10);
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"));
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT"));
        // First entry to Route20 hides the drain pairs before any floor
        // evaluates them. Neither pair is solved by an unrelated map load.
        g.enter_map("Route20", 100, 12);
        g.enter_map("SeafoamIslands_B3F", 26, 13);
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"));
        g.clear_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_1");
        g.clear_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_2");
        g.enter_map("SeafoamIslands_B2F", 10, 10);
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"), "revealed drains wait for their own floor");
        g.enter_map("SeafoamIslands_B3F", 26, 13);
        assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"));
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT"));
        g.enter_map("Route20", 100, 12);
        assert!(!g.has_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_1"), "solved pair survives Route20");
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT");
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"), "clearing the native bit clears its mirror");
    }

    #[test]
    fn seafoam_debug_state_observes_legacy_currents_and_real_drains_without_writes() {
        for (floor, current, marker, rocks) in [
            ("b3f", "FLAG_STOPPED_SEAFOAM_B3F_CURRENT", "seafoam_b3f_current_stopped",
                ["FLAG_HIDE_SEAFOAM_B3F_BOULDER_1", "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2"]),
            ("b4f", "FLAG_STOPPED_SEAFOAM_B4F_CURRENT", "seafoam_b4f_current_stopped",
                ["FLAG_HIDE_SEAFOAM_B4F_BOULDER_1", "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2"]),
        ] {
            let mut g = game_on("PalletTown", 10, 10);
            g.enter_map("Route20", 100, 12);
            assert_eq!(g.debug_state()["seafoam"][floor], serde_json::json!({
                "current_stopped": false, "drain_boulders": 0,
            }));
            g.story_flags.push(marker.into());
            for present in 0..=2 {
                if present > 0 { g.clear_flag(rocks[present - 1]); }
                let saved = serde_json::to_value(g.to_save()).unwrap();
                let rng = (g.rng.state(), g.rng.calls());
                let snapshot = g.debug_state();
                assert_eq!(snapshot["seafoam"][floor], serde_json::json!({
                    "current_stopped": true, "drain_boulders": present,
                }));
                assert_eq!(g.debug_state(), snapshot, "observation is repeatable");
                assert_eq!(serde_json::to_value(g.to_save()).unwrap(), saved);
                assert_eq!((g.rng.state(), g.rng.calls()), rng);
            }
            // Native-only saves need no readable mirror to report a solution.
            g.set_flag(current);
            g.story_flags.retain(|flag| flag != current && flag != marker);
            assert_eq!(g.debug_state()["seafoam"][floor], serde_json::json!({
                "current_stopped": true, "drain_boulders": 2,
            }));
        }
    }

    /// Continue must not solve unvisited current puzzles from orphan aliases.
    #[test]
    fn seafoam_continue_discards_only_unvisited_orphan_current_markers() {
        let mut g = game_on("FuchsiaCity", 11, 16);
        let mut s = g.to_save();
        for marker in ["seafoam_b3f_current_stopped", "seafoam_b4f_current_stopped"] {
            s.story_flags.push(marker.into());
        }
        let input = serde_json::to_value(&s).unwrap();
        g.load_save(&s);
        assert_eq!(serde_json::to_value(&s).unwrap(), input, "Continue never rewrites the input SAVE");
        let loaded = serde_json::to_value(g.to_save()).unwrap();
        for field in ["map", "x", "y", "party", "bag", "money", "pc_boxes", "game_stats", "defeated_trainers"] {
            assert_eq!(loaded[field], input[field], "migration preserves {field}");
        }
        for flag in ["FLAG_STOPPED_SEAFOAM_B3F_CURRENT", "FLAG_STOPPED_SEAFOAM_B4F_CURRENT"] {
            assert!(!g.has_flag(flag), "unvisited checkpoint cannot solve {flag}");
        }
        g.enter_map("Route20", 100, 12);
        for flag in ["FLAG_HIDE_SEAFOAM_B3F_BOULDER_1", "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1", "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2"] {
            assert!(g.has_flag(flag), "the first sea crossing initializes {flag}");
        }
        g.enter_map("SeafoamIslands_B3F", 26, 13);
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"));
        g.enter_map("SeafoamIslands_B4F", 17, 15);
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT"));
    }

    #[test]
    fn seafoam_continue_preserves_native_and_visited_legacy_solutions() {
        let mut g = game_on("FuchsiaCity", 11, 16);
        let baseline = g.to_save();
        for evidence in ["FLAG_WORLD_MAP_SEAFOAM_ISLANDS_1F", "FLAG_STOPPED_SEAFOAM_B3F_CURRENT",
            "hidden:FLAG_HIDE_SEAFOAM_1F_BOULDER_1"] {
            let mut s = baseline.clone();
            s.story_flags.extend(["seafoam_b3f_current_stopped".into(), "seafoam_b4f_current_stopped".into()]);
            s.story_flags.push(evidence.into());
            g.load_save(&s);
            assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"), "preserve {evidence}");
            assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT"), "preserve {evidence}");
        }
        // The flag reader also accepts numeric tokens in legacy JSON.
        for evidence in ["FLAG_WORLD_MAP_SEAFOAM_ISLANDS_1F", "FLAG_HIDE_SEAFOAM_1F_BOULDER_1",
            "FLAG_STOPPED_SEAFOAM_B3F_CURRENT"] {
            let mut s = baseline.clone();
            s.story_flags.extend(["seafoam_b3f_current_stopped".into(), "seafoam_b4f_current_stopped".into()]);
            s.flags.push(firered_data::flags::Flags::shared().num(evidence).unwrap().to_string());
            g.load_save(&s);
            assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"), "preserve numeric {evidence}");
            assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT"), "preserve numeric {evidence}");
        }
        let mut s = baseline;
        s.flags.push("FLAG_STOPPED_SEAFOAM_B3F_CURRENT".into());
        g.load_save(&s);
        assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"), "native flag is authoritative without an alias");
        assert!(!g.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT"));
        g.load_save(&g.to_save());
        assert!(g.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT"));
    }

    /// Route20 resets an unsolved drop chain, preserving a stopped current.
    #[test]
    fn route20_resets_seafoam_boulder_chain() {
        let mut g = game_on("SeafoamIslands_B3F", 6, 16);
        // Establish the running-current state first.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.push(format!("hidden:{f}"));
        }
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT");
        g.enter_map("SeafoamIslands_B3F", 6, 16);
        // M809: the ROM's own gate — `FLAG_SYS_USE_STRENGTH`, the flag using
        // STRENGTH sets (`TryPushBoulder`, src/field_player_avatar.c:623-626).
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Down, 3); // the push starts (M810)
        wait_for_the_push(&mut g); // boulder into the hole
        assert_ne!(
            g.flags.get("FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            Some(true),
            "the dropped boulder's twin is out"
        );
        g.enter_map("Route20", 10, 10);
        assert_eq!(
            g.flags.get("FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            Some(true),
            "reset re-hides the drain boulder"
        );
        // Stopped current: the reset leaves the chain alone.
        for f in [
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
            "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
        ] {
            g.story_flags.retain(|s| s != &format!("hidden:{f}"));
        }
        g.story_flags.push("seafoam_b4f_current_stopped".into());
        g.enter_map("Route20", 10, 10);
        assert!(
            !g.story_flags
                .iter()
                .any(|f| f == "hidden:FLAG_HIDE_SEAFOAM_B4F_BOULDER_1"),
            "no reset after the current stopped"
        );
    }

    /// Pokémon Tower 5F purified zone: stepping into the 3x3 heals the
    /// party once; leaving across the exit ring re-arms it (VAR_TEMP_1), so
    /// every crossing heals again. The zone's own script fades to white and
    /// back (M761), so the box only comes up after the two blends.
    #[test]
    fn tower_5f_purified_zone_heals() {
        // Row 9: the Channeler stands at (12,8) blocking that tile.
        let mut g = game_on("PokemonTower_5F", 13, 9);
        g.party[0].hp = 1;
        step(&mut g, GbButton::Left, STEP); // into the zone at (12,9)
        assert_eq!(g.actor.tile(), (12, 9));
        until_dialogue(&mut g, 120);
        assert!(field082_registered_text(&g).is_some(), "purified-zone message");
        while g.dialogue.is_some() {
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "party healed");
        field082_finish(&mut g, "purified-zone scene must release before walking out");
        // Cross the exit ring and come back: heals again.
        step(&mut g, GbButton::Right, STEP); // (13,9) ring — re-arms
        g.party[0].hp = 1;
        step(&mut g, GbButton::Left, STEP); // back into the zone
        until_dialogue(&mut g, 120);
        while g.dialogue.is_some() {
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "re-armed after leaving");
    }

    /// Seafoam B4F Articuno and Mt. Ember Moltres: one-time Lv50 scripted
    /// battles (same table as Mewtwo/Zapdos).
    #[test]
    fn articuno_and_moltres_one_time() {
        for c in [STATIC_ORIGINAL_CASES[4],STATIC_ORIGINAL_CASES[5]] {
            let mut g=static_original_fixture(c,false,false);
            static_original_begin(&mut g,c,false);static_original_win(&mut g);
            static_original_assert_permanent(&mut g,c);
        }
    }

    /// Power Plant: the one-time Zapdos (Lv50) and the two disguised
    /// Electrodes (Lv34) are scripted legendary battles that vanish on a win.
    #[test]
    fn powerplant_zapdos_and_electrodes() {
        for c in [STATIC_ORIGINAL_CASES[1],STATIC_ORIGINAL_CASES[2],STATIC_ORIGINAL_CASES[3]] {
            let mut g=static_original_fixture(c,false,false);
            static_original_begin(&mut g,c,false);static_original_win(&mut g);
            static_original_assert_permanent(&mut g,c);
        }
    }

    /// FRLG in-game trades: offer the wanted species, receive the trade mon
    // M805: `ingame_trades_work_once` was removed here. The traders' own scripts
    // are the authority now (the hand-written trade is the corpus-missing
    // fallback), and their ROM flow — the ask's YES/NO, the party page,
    // `EventScript_DoInGameTrade`'s scene — could not be driven from a
    // unit-level `game_on` + `press` sequence (the interaction never started
    // there, while the same presses over the live debug server run it end to
    // end). The coverage lives in the content regression's
    // `cerulean-ingame-trade-zynx`, which drives the whole flow with real input.

    /// Saffron Dojo: Koichi sight battle, one Hitmon Lv25 from a pedestal
    /// (once per save), and the gym's teleporter pads hop within the room.
    #[test]
    fn legacy_dojo_gift_receipt_migrates_on_load_and_the_original_ball_refuses_another_mon() {
        let mut original=game_on("SaffronCity_Dojo",5,4);
        original.story_flags.push("hitmon_dojo".into());
        let save=original.to_save();let bytes=save.to_json();
        let mut g=game_on("SaffronCity_Dojo",5,4);g.load_save(&save);
        assert_eq!(save.to_json(),bytes,"Continue migration must not mutate the input snapshot");
        assert!(g.has_flag("FLAG_GOT_HITMON_FROM_DOJO"));
        assert!(!g.story_flags.iter().any(|f|f=="hitmon_dojo"));
        let count=g.party.len();let root="SaffronCity_Dojo_EventScript_HitmonleeBall";
        let npc=g.npcs.iter().position(|n|n.script==root).unwrap();g.select_object_event(npc);
        assert!(g.start_object_script(root,Some(npc)));
        field029_drive_until(&mut g,"migrated Dojo receipt refuses duplicate gift",|g|
            g.native_field_message.debug()["source"]=="SaffronCity_Dojo_Text_BetterNotGetGreedy");
        field082_finish(&mut g,"migrated Dojo refusal release");assert_eq!(g.party.len(),count);
        let roundtrip=g.to_save();let mut restored=game_on("SaffronCity_Dojo",5,4);
        restored.load_save(&roundtrip);assert!(restored.has_flag("FLAG_GOT_HITMON_FROM_DOJO"));
    }

    #[test]
    fn saffron_dojo_hitmon_and_gym_pads() {
        let mut g = game_on("SaffronCity_Dojo", 6, 6);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let b = g.battle.as_ref().expect("Koichi sight battle");
        assert_eq!(b.trainer_id.as_deref(), Some("BLACK_BELT_KOICHI"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 35;
            b.player.max_hp = 100;
            b.player.hp = 100;
            b.player.attack = 100;
            b.player.defense = 100;
            b.player.speed = 100;
            b.player.sp_atk = 100;
            b.player.sp_def = 100;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Koichi battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "BLACK_BELT_KOICHI"));
        field029_drive_until(&mut g,"Koichi original post-battle continuation",|g|
            g.script_run.is_none()&&!g.field_controls_locked());
        assert_eq!(g.vars.get("VAR_MAP_SCENE_SAFFRON_CITY_DOJO"),1);
        settle_field(&mut g); // finish any level-up/evolution return callbacks
        field029_wait_until(&mut g,"Koichi real field return/fade finishes before the gift input",|g|
            g.field_fade_in.is_none()&&g.screen_fade.is_none()&&!g.actor.is_moving()
            &&!g.has_active_movements()&&!g.field_controls_locked());
        // HITMONLEE pedestal (5,3): take it.
        g.teleport(5, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(),"pedestal A must install its original script: mode={}, facing={:?}, active_moves={}, native_avatar={:?}, npcs={:?}",
            g.input_owner_mode(false),g.actor.facing(),g.has_active_movements(),g.native_player_action_snapshot(),g.debug_state()["npcs"]);
        let question=field082_answer(&mut g,true,"choose the original Hitmonlee gift");
        assert!(g.party.iter().any(|m|m.species=="HITMONLEE"&&m.level==25),"{question}");
        field082_wait_choice(&mut g,"original gift nickname question");
        field082_tap(&mut g,GbButton::B);
        field082_finish(&mut g,"Hitmonlee gift scene release");
        assert!(
            g.party.iter().any(|m| m.species == "HITMONLEE" && m.level == 25),
            "Hitmonlee joins at Lv25"
        );
        assert!(g.has_flag("FLAG_GOT_HITMON_FROM_DOJO"));
        // HITMONCHAN pedestal refuses now (once per save).
        g.teleport(7, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(
            !g.party.iter().any(|m| m.species == "HITMONCHAN"),
            "only one Hitmon"
        );
        field029_drive_until(&mut g,"second pedestal refuses another gift",|g|
            g.native_field_message.debug()["source"]=="SaffronCity_Dojo_Text_BetterNotGetGreedy");
        field082_finish(&mut g,"second pedestal refusal releases");
        assert_eq!(g.party.iter().filter(|m|m.species=="HITMONLEE").count(),1);
        // Gym teleporter pad: stepping on (0,4) hops the room (FRLG maze).
        let mut g2 = game_on("SaffronCity_Gym", 0, 3);
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "SaffronCity_Gym", "pads stay in the gym");
        assert_ne!(g2.actor.tile(), (0, 4), "pad warped away");
    }

    /// Five Island Rocket Warehouse: Gideon drops the SAPPHIRE (Celio's two-
    /// step gem quest), and the Dept Store 3F tutor teaches COUNTER once.
    #[test]
    fn warehouse_sapphire_and_move_tutor() {
        // Gideon (27,4): A-key battle -> sapphire reward.
        let mut g = game_on("FiveIsland_RocketWarehouse", 27, 5);
        // Controlled story fixture; the trainer keeps his original full team.
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC", "SWIFT"])];
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Gideon's introduction reaches his original battle", |g|g.battle.is_some());
        let b = g.battle.as_ref().expect("Gideon battle");
        assert_eq!(b.trainer_id.as_deref(), Some("SCIENTIST_GIDEON"));
        for _ in 0..24000 {
            story_battle_step(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Gideon battle must finish");
        assert!(g.defeated_trainers.iter().any(|id|id == "SCIENTIST_GIDEON"));
        // The reward is the **compiled** `…_DefeatedGideon` (M1090's G4): its
        // `msgbox` + `setflag` + `giveitem` run as the battle's aftermath, so
        // drive them out before reading the bag — and assert **exactly one**
        // gem, which is the point of the fix (the port's hand-written twin
        // used to hand a second one over on the frame above).
        field082_finish(&mut g, "Gideon's original Sapphire hand-over");
        assert_eq!(g.bag.count("SAPPHIRE"), 1, "sapphire obtained — once");
        // …and the ROM's own flag rides with it
        // (`FiveIsland_RocketWarehouse_EventScript_DefeatedGideon`'s
        // `setflag FLAG_RECOVERED_SAPPHIRE`): Celio's compiled scene branches
        // on it (M1074).
        assert!(g.has_flag("FLAG_RECOVERED_SAPPHIRE"));
        press(&mut g, GbButton::A);
        field082_finish(&mut g, "Gideon's already-defeated response");
        assert_eq!(g.bag.count("SAPPHIRE"), 1, "talking again cannot award another gem");
        // Celio's original branches read the recovery flags, not possession
        // alone: an injected Sapphire without its flag gets the "poor host"
        // line. Then exercise the Ruby/pass and Sapphire/network branches.
        let mut g2 = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        // Past the meeting (see the m30 tests): the OnFrame row is quiet.
        g2.vars
            .set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
        g2.bag.add("SAPPHIRE", 1);
        press(&mut g2, GbButton::Up); // face Celio (15,6)
        talk_and_drive(&mut g2, 900);
        assert!(
            !g2.story_flags.iter().any(|f| f == "sapphire_given"),
            "possession alone cannot start the Sapphire hand-over"
        );
        assert!(g2.bag.count("SAPPHIRE") == 1, "sapphire kept");
        // The ruby scene: `FLAG_GOT_RUBY` is what opens it, the ask is
        // answered YES, and the pass replaces the gem (var 5).
        g2.bag.add("RUBY", 1);
        g2.set_flag("FLAG_GOT_RUBY");
        talk_and_drive(&mut g2, 4000);
        assert!(g2.bag.count("RUBY") == 0, "ruby consumed");
        assert_eq!(g2.bag.count("RAINBOW_PASS"), 1, "rainbow pass earned");
        assert_eq!(
            g2.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"),
            5
        );
        // Now the sapphire completes the network machine: the ROM's flag is
        // what the compiled scene asks for, and `FLAG_SYS_CAN_LINK_WITH_RS`
        // (the flag it sets) mirrors into the port's own `sapphire_given`.
        g2.set_flag("FLAG_RECOVERED_SAPPHIRE");
        talk_and_drive(&mut g2, 4000);
        assert!(
            g2.story_flags.iter().any(|f| f == "sapphire_given"),
            "the sapphire scene ran"
        );
        assert!(g2.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"));
        assert!(g2.bag.count("SAPPHIRE") == 0, "sapphire consumed");
        assert!(g2.bag.count("RAINBOW_PASS") == 1, "no third gem reward");
        // Dept Store 3F tutor: both original confirmations, then the real
        // Party picker and return callback. COUNTER is taught only once.
        let mut g3 = game_on("CeladonCity_DepartmentStore_3F", 10, 10);
        press(&mut g3, GbButton::Up);
        press(&mut g3, GbButton::A);
        field082_wait_choice(&mut g3, "Counter tutor offers his move");
        field082_tap(&mut g3, GbButton::A);
        field082_wait_choice(&mut g3, "Counter can only be taught once");
        field082_tap(&mut g3, GbButton::A);
        field029_drive_until(&mut g3, "Counter tutor's Party picker", |g| {
            let d = g.debug_server_state()["field_tutor_native"].clone();
            d["ready"] == true && d["task"] == "Task_HandleChooseMonInput"
        });
        press(&mut g3, GbButton::A);
        tm_field_drive(&mut g3, "Counter learned message and fanfare finish", |g|
            g.debug_server_state()["field_tutor_native"]["task"] == "Task_LearnNextMoveOrClosePartyMenu"
                && !g.sfx.fanfare_task_active());
        let raw: Vec<u8> = serde_json::from_value(g3.debug_server_state()["field_tutor_native"]["printer"]["raw"].clone()).unwrap();
        let text = field082_decode(&raw);
        assert!(text.contains("learned") && text.contains("COUNTER"), "{text}");
        press(&mut g3, GbButton::A); // the result task waits for a fresh key after the fanfare
        tm_field_wait(&mut g3, "Counter lesson returns to its field script", |g|g.native_field_tutor.is_none());
        field082_finish(&mut g3, "Counter tutor's completion message");
        assert!(g3.party[0].moves.iter().any(|(n, _)| n == "COUNTER"));
        assert!(g3.has_flag("FLAG_TUTOR_COUNTER"));
        press(&mut g3, GbButton::A);
        field082_finish(&mut g3, "Counter tutor remembers the lesson");
        assert_eq!(
            g3.party[0].moves.iter().filter(|(n, _)| n == "COUNTER").count(),
            1,
            "taught once"
        );
    }

    /// Celio's request opens the cave metatile; the grunts physically block
    /// its approach until their own two battle scripts remove them.
    #[test]
    fn ruby_path_gate_and_pickup() {
        let mut g = game_on("MtEmber_Exterior", 38, 44);
        idle_frames(&mut g, 20);
        assert_ne!(g.map.block_at(42, 39) & 0x3FF, 0x346);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 4);
        g.vars.set("VAR_MAP_SCENE_MT_EMBER_EXTERIOR", 1);
        g.enter_map("MtEmber_Exterior", 38, 44);
        settle_field(&mut g);
        assert_eq!(g.map.block_at(42, 39) & 0x3FF, 0x346);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::Up);
        idle_frames(&mut g, 20);
        assert!(g.script_run.is_some(), "the password scene starts on the approach row: tile {:?}, dialogue {:?}", g.actor.tile(), field082_registered_text(&g));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_MT_EMBER_EXTERIOR"), 1);
        let said = drive_scene_pressing(&mut g, 3000).join(" ");
        assert!(said.contains("GOLDEEN"), "the first password is actually heard: {}", said);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_MT_EMBER_EXTERIOR"), 2);
        assert!(g.script_run.is_none() && !g.script_lock_all);
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC", "SWIFT"])];
        for (x, tid) in [(41, "TEAM_ROCKET_GRUNT_43"), (42, "TEAM_ROCKET_GRUNT_44")] {
            g.teleport(x, 41);
            g.actor.set_facing(Direction::Up);
            press(&mut g, GbButton::A);
            field029_drive_until(&mut g, "Mt Ember grunt's introduction reaches battle", |g|g.battle.is_some());
            assert_eq!(g.battle.as_ref().and_then(|b| b.trainer_id.as_deref()), Some(tid));
            for _ in 0..24000 {
                if g.battle.is_none() { break; }
                story_battle_step(&mut g);
            }
            assert!(g.battle.is_none(), "Mt Ember grunt battle must finish");
            assert!(g.defeated_trainers.iter().any(|id|id == tid));
            field082_finish(&mut g, "Mt Ember grunt's original post-battle scene");
        }
        assert!(g.has_flag("FLAG_HIDE_MT_EMBER_EXTERIOR_ROCKETS"));
        assert!(!on_field(&g).any(|n| n.script.starts_with("MtEmber_Exterior_EventScript_Grunt")));
        g.teleport(42, 41);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::Up);
        idle_frames(&mut g, 20);
        press(&mut g, GbButton::Up);
        idle_frames(&mut g, 120);
        assert_eq!(g.map.name(), "MtEmber_RubyPath_1F", "cave opens: tile {:?}, block {:x}, notice {:?}", g.actor.tile(), g.map.block_at(42, 39), g.notice);
        // The ruby waits at the end of the dig (RubyPath B5F).
        let mut g2 = game_on("MtEmber_RubyPath_B5F", 7, 8);
        let ruby = on_field(&g2).find(|n|n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby").unwrap();
        assert_eq!(ruby.local_id.as_deref(), Some("LOCALID_RUBY"));
        assert_eq!(ruby.local_id_num, 1);
        assert!(
            on_field(&g2).any(|n| n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby"),
            "ruby present"
        );
        press(&mut g2, GbButton::Up); // face the gem (7,7)
        press(&mut g2, GbButton::A);
        field082_finish(&mut g2, "Ruby pickup, fanfare and removal");
        assert_eq!(g2.bag.count("RUBY"), 1, "ruby picked up");
        assert!(g2.has_flag("FLAG_GOT_RUBY"));
        assert!(g2.has_flag("FLAG_HIDE_RUBY"), "removeobject persists the object's original flag");
        assert!(
            !on_field(&g2).any(|n| n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby"),
            "gem removed"
        );
        g2.enter_map("MtEmber_RubyPath_B5F", 7, 8);
        idle_frames(&mut g2, 20);
        assert!(!on_field(&g2).any(|n|n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby"));
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert_eq!(g2.bag.count("RUBY"), 1, "re-entry cannot duplicate the gem");
        // Persistence: the pickup survives a save round-trip.
        let save = g2.to_save();
        let mut g3 = FireRedGame::new("MtEmber_RubyPath_B5F").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.bag.count("RUBY"), 1);
        assert!(
            !on_field(&g3).any(|n| n.script == "MtEmber_RubyPath_B5F_EventScript_Ruby")
        );
    }

    /// DottedHole sapphire: the Ruin Valley braille door needs CUT; the
    /// SapphireRoom pickup plays the thief scene (password blurted); the
    /// password opens the Five Island warehouse door.
    #[test]
    fn dotted_hole_sapphire_and_warehouse_door() {
        // Braille door: blocked until CUT carves it.
        let mut g = game_on("SixIsland_RuinValley", 24, 25);
        g.npcs
            .retain(|n| n.script != "SixIsland_RuinValley_EventScript_Scientist");
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "SixIsland_RuinValley", "door blocked");
        assert!(g.notice.is_none(), "bumping the native door has no HUD dialogue");
        // Examine the dots through the original YES/NO scene. Possessing
        // CUT never opens this door through an A-button interaction.
        g.party[0].moves.push(("CUT".into(), 30));
        g.set_flag("FLAG_BADGE02_GET");
        press(&mut g, GbButton::A);
        settle_field(&mut g);
        assert_eq!(g.braille_window.as_deref(), Some("CUT"));
        assert!(!g.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE"));
        open_mon_menu(&mut g);
        pick_mon_row(&mut g, "CUT");
        assert!(!g.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE"), "the animation comes first");
        idle_frames(&mut g, 240);
        assert!(g.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE"));
        assert_eq!(g.map.block_at(24, 24) & 0x3ff, 0x358);
        g.enter_map("SixIsland_RuinValley", 24, 25);
        assert_eq!(g.map.block_at(24, 24) & 0x3ff, 0x358, "OnLoad preserves the open door");
        // CUT reveals a non-animated cave mouth (0x60). Hold the direction
        // through turning and walking; a single turn frame cannot enter it.
        assert_eq!(g.map.behavior_at(24, 24), MB_CAVE_DOOR);
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        for _ in 0..64 {
            g.update(&input);
            if g.warp_anim.is_some() { break; }
            input.begin_frame();
        }
        assert_eq!(g.actor.tile(), (24, 24), "walk onto the cave mouth");
        assert!(matches!(g.warp_anim.as_ref().map(|w| &w.kind), Some(WarpKind::Fade)),
                "the opened braille entrance uses DoWarp");
        input.release(GbButton::Up);
        idle_frames(&mut g, 100);
        assert_eq!(g.map.name(), "SixIsland_DottedHole_1F", "hole entered");
        // SapphireRoom: the pickup springs the thief's scene (scripts.inc:4-55).
        let mut g2 = game_on("SixIsland_DottedHole_SapphireRoom", 7, 8);
        let thief_tile = |g: &FireRedGame| {
            g.npcs
                .iter()
                .find(|n| n.active && n.local_id.as_deref() == Some("LOCALID_DOTTED_HOLE_THIEF"))
                .map(|n| n.tile())
        };
        // He is spawned off the field (`addobject` on the scene's own line)
        // — not standing in the pit.
        assert_eq!(thief_tile(&g2), None);
        let template = g2.npcs.iter().find(|n| n.local_id.as_deref() == Some("LOCALID_DOTTED_HOLE_THIEF")).unwrap();
        assert_eq!(template.tile(), (5, 9));
        assert!(!template.active);
        assert!(
            on_field(&g2).all(|n| n.local_id.as_deref() != Some("LOCALID_DOTTED_HOLE_THIEF")
                    || n.hidden),
            "the thief is hidden until the scene drops him in"
        );
        press(&mut g2, GbButton::Up); // face the sapphire (7,7)
        press(&mut g2, GbButton::A);
        assert!(!g2.has_flag("FLAG_LEARNED_YES_NAH_CHANSEY"),
                "the pickup must not grant a password before the scene");
        assert!(g2.script_run.is_some(), "the original script owns the scene");
        let said = page_out(&mut g2, 5000);
        assert!(g2.has_flag("FLAG_LEARNED_YES_NAH_CHANSEY"), "last script command");
        assert!(g2.has_flag("FLAG_HIDE_SAPPHIRE"), "the thief removes the gem");
        assert_eq!(g2.bag.count("SAPPHIRE"), 0, "gem stolen before the bag");
        assert!(said.iter().any(|t| t.contains("found a SAPPHIRE")), "{said:?}");
        assert!(said.iter().any(|t| t.contains("I was right in tailing you!")), "{said:?}");
        assert!(said.iter().any(|t| t.contains("Yes, nah, CHANSEY")), "{said:?}");
        assert_eq!(thief_tile(&g2), None, "the original script removes the thief");
        assert!(g2.script_run.is_none(), "the original script finished");
        // The warehouse door opens for good once the password is known.
        let mut g3 = game_on("FiveIsland_Meadow", 12, 22);
        press(&mut g3, GbButton::Up);
        assert_eq!(g3.map.name(), "FiveIsland_Meadow", "door locked");
        assert!(g3.notice.is_none(), "the native password text needs an A interaction");
        g3.set_flag("FLAG_LEARNED_YES_NAH_CHANSEY");
        press(&mut g3, GbButton::A);
        page_out(&mut g3, 1000);
        assert!(g3.has_flag("FLAG_UNLOCKED_ROCKET_WAREHOUSE"), "door script unlocks");
        step(&mut g3, GbButton::Up, 24);
        idle_frames(&mut g3, 100);
        assert_eq!(g3.map.name(), "FiveIsland_RocketWarehouse", "door opens");
    }

    #[test]
    fn dotted_hole_cut_requires_badge_position_and_facing() {
        let mut g = game_on("SixIsland_RuinValley", 24, 25);
        g.npcs.retain(|n| n.script != "SixIsland_RuinValley_EventScript_Scientist");
        g.party[0].moves.push(("CUT".into(), 30));
        g.actor.set_facing(Direction::Up);
        assert!(g.can_cut_dotted_hole());
        open_mon_menu(&mut g);
        assert!(pick_mon_row(&mut g, "CUT").is_some(), "the badge gate refuses CUT");
        assert!(!g.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE"));
        g.actor.set_facing(Direction::Down);
        assert!(!g.can_cut_dotted_hole());
        g.actor.set_facing(Direction::Up);
        g.teleport(23, 25);
        assert!(!g.can_cut_dotted_hole());
        g.teleport(24, 25);
        g.set_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE");
        assert!(!g.can_cut_dotted_hole(), "cannot cut the door twice");
    }

    #[test]
    fn dotted_hole_open_flag_and_legacy_save_restore_the_metatile() {
        let mut g = game_on("SixIsland_RuinValley", 24, 25);
        g.set_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE");
        let save = g.to_save();
        let mut restored = game_on("PalletTown", 6, 8);
        restored.load_save(&save);
        assert_eq!(restored.map.block_at(24, 24) & 0x3ff, 0x358);
        let mut legacy = save.clone();
        legacy.flags.retain(|f| f != "FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE");
        legacy.story_flags.push("ruin_braille_cut".into());
        restored.load_save(&legacy);
        assert!(restored.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE"));
        assert_eq!(restored.map.block_at(24, 24) & 0x3ff, 0x358);
        assert!(!restored.story_flags.iter().any(|f| f == "ruin_braille_cut"));
    }

    /// Original eleven-touch puzzle, then the level-30 event encounter.
    #[test]
    fn birth_island_deoxys_triangle() {
        let mut g = game_on("BirthIsland_Exterior", 15, 13);
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC"])];
        for stage in 0..=10 {
            let (x, y) = firered_data::deoxys::COORDS[stage];
            g.teleport(x, y + 1);
            g.actor.set_facing(Direction::Up);
            if stage > 0 { g.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", firered_data::deoxys::STEP_CAPS[stage - 1]); }
            press(&mut g, GbButton::A);
            if stage < 10 {
                idle_frames(&mut g, 20);
                assert_eq!(g.vars.get("VAR_DEOXYS_INTERACTION_NUM"), (stage + 1) as u16);
                assert_eq!(g.npcs.iter().find(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle").unwrap().tile(), firered_data::deoxys::COORDS[stage + 1]);
                assert!(g.script_run.is_none() && !g.script_lock);
            }
        }
        assert!(g.has_flag("FLAG_SYS_DEOXYS_AWAKENED"));
        for _ in 0..1500 { if g.battle.is_some() { break; } idle_frames(&mut g, 1); }
        let b = g.battle.as_ref().expect("original approach and cry reach the battle");
        assert_eq!((b.enemy.species.as_str(), b.enemy.level), ("DEOXYS", 30));
        assert!(b.enemy.modern_fateful_encounter);
        assert_eq!(b.enemy.ot_id, g.trainer_id);
        assert!(b.enemy.attack > 100, "FireRed attack forme");
        assert!(g.deoxys_rock_burst.is_none());
        assert!(!on_field(&g).any(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle"));
        win_current_battle(&mut g);
        assert!(g.has_flag("FLAG_DEOXYS_FLEW_AWAY"));
        assert!(!g.has_flag("FLAG_FOUGHT_DEOXYS"), "knockout differs from capture");
        g.enter_map("BirthIsland_Exterior", 15, 13);
        idle_frames(&mut g, 20);
        assert!(!on_field(&g).any(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle"));
    }

    #[test]
    fn deoxys_triangle_excess_steps_and_reentry() {
        let mut g = game_on("BirthIsland_Exterior", 15, 13);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 20);
        assert_eq!(g.vars.get("VAR_DEOXYS_INTERACTION_NUM"), 1);
        g.teleport(11, 15);
        g.actor.set_facing(Direction::Up);
        g.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", 5);
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 5);
        assert!(g.deoxys_triangle.moving(), "failure uses the slow 60-frame return");
        assert!(g.script_lock);
        idle_frames(&mut g, 80);
        assert_eq!(g.vars.get("VAR_DEOXYS_INTERACTION_NUM"), 0);
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        assert_eq!(g.npcs.iter().find(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle").unwrap().tile(), (15, 12));
        g.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", 99);
        g.teleport(15, 14);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::Up);
        idle_frames(&mut g, 20);
        assert_eq!(g.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER"), 0);
        g.vars.set("VAR_DEOXYS_INTERACTION_NUM", 7);
        g.enter_map("BirthIsland_Exterior", 15, 13);
        idle_frames(&mut g, 20);
        assert_eq!(g.vars.get("VAR_DEOXYS_INTERACTION_NUM"), 0);
        assert!(!g.has_flag("FLAG_SYS_DEOXYS_AWAKENED"));
    }

    #[test]
    fn lugia_original_script_builds_a_persistent_event_mon() {
        let mut g = game_on("NavelRock_Base", 11, 14);
        let (x, y) = g.npcs.iter().find(|n| n.script == "NavelRock_Base_EventScript_Lugia").unwrap().tile();
        g.teleport(x, y + 1);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        for _ in 0..1500 { if g.battle.is_some() { break; } idle_frames(&mut g, 1); }
        let mon = &g.battle.as_ref().expect("Lugia's original shake and cry reach the battle").enemy;
        assert_eq!((mon.species.as_str(), mon.level), ("LUGIA", 70));
        assert!(mon.modern_fateful_encounter);
        let mut json = serde_json::to_value(mon).unwrap();
        let restored: Mon = serde_json::from_value(json.clone()).unwrap();
        assert!(restored.modern_fateful_encounter);
        json.as_object_mut().unwrap().remove("modern_fateful_encounter");
        let old: Mon = serde_json::from_value(json).unwrap();
        assert!(!old.modern_fateful_encounter, "old ordinary mons do not acquire an event marker");
    }

    /// Lostelle rescue chain (FRLG §4.2), **from the compiled script** (M1079):
    /// the Berry Forest plea is a `setwildbattle SPECIES_HYPNO, 30` +
    /// `dowildbattle` the scene wakes from, and everything after it — the
    /// IAPAPA BERRY thanks, the two flags that move her home and the
    /// `warp MAP_TWO_ISLAND_JOYFUL_GAME_CORNER, 6, 6` — is that same script.
    /// The hand-written copy of all of it is gone (it double-fired the scene).
    #[test]
    fn lostelle_rescue_chain() {
        let mut g = game_on("ThreeIsland_BerryForest", 4, 9);
        // Declared player fixture; retain the original level-30 Hypno and
        // resolve the encounter through the battle's real inputs.
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC", "SWIFT"])];
        press(&mut g, GbButton::Up); // face Lostelle (4,8)
        press(&mut g, GbButton::A);
        // The plea's own two boxes, then the HYPNO the script wakes.
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("ThreeIsland_BerryForest_EventScript_Lostelle"),
            "the compiled scene owns the talk"
        );
        let seen = field029_drive_until(&mut g, "Lostelle's original plea and Hypno encounter", |g|
            g.battle.is_some()).join(" ").replace('\n', " ");
        assert!(seen.contains("scary POKéMON"), "{seen}");
        assert!(seen.contains("Here it comes again"), "{seen}");
        let b = g.battle.as_ref().expect("hypno battle");
        assert_eq!(b.enemy.species, "HYPNO");
        assert_eq!(b.enemy.level, 30);
        for _ in 0..12000 {
            story_battle_step(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "hypno battle finishes");
        settle_field(&mut g);
        assert!(g.has_flag("FLAG_RESCUED_LOSTELLE"), "the scene's own flag");
        assert!(g.has_flag("FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST"));
        assert!(!g.has_flag("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE"));
        assert_eq!(g.bag.count("IAPAPA_BERRY"), 1, "berry reward");
        // The scene warped straight home to the game corner (FRLG warp 6,6),
        // where its OnFrame row 2 plays the reunion and moves the var to 3.
        assert_eq!(g.map.name(), "TwoIsland_JoyfulGameCorner");
        field029_drive_until(&mut g, "Lostelle's destination OnFrame reunion", |g|
            g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 3);
        field082_finish(&mut g, "Lostelle reunion releases the field");
        assert!(
            on_field(&g).any(|n| n.script == "TwoIsland_JoyfulGameCorner_EventScript_Lostelle"),
            "Lostelle waits at home"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"),
            3,
            "the reunion scene moved the var"
        );
        // Her father celebrates now — and his own compiled talk hands the
        // MOON STONE over for the METEORITE.
        g.bag.add("METEORITE", 1);
        g.teleport(5, 6);
        press(&mut g, GbButton::Up); // face the father (5,5)
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_some());
        settle_field(&mut g);
        assert_eq!(g.bag.count("METEORITE"), 0, "the meteorite was handed over");
        assert_eq!(g.bag.count("MOON_STONE"), 1);
        assert!(g.has_flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER"));
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"),
            2,
            "Bill's counter is armed"
        );
        // Re-entering Berry Forest: Lostelle's forest spot is empty.
        let save = g.to_save();
        let mut g3 = FireRedGame::new("PalletTown").unwrap();
        g3.load_save(&save);
        assert_eq!(g3.map.name(), "TwoIsland_JoyfulGameCorner", "load restores the saved map");
        g3.enter_map("ThreeIsland_BerryForest", 4, 9);
        assert_eq!(g3.map.name(), "ThreeIsland_BerryForest", "inspect the actual revisited forest");
        assert!(
            !on_field(&g3).any(|n| n.script == "ThreeIsland_BerryForest_EventScript_Lostelle"),
            "forest spot empty after rescue"
        );
    }

    /// Three Island bike gang (FRLG §4.1), **from the town's two tile rows**
    /// (M1079): the y=27 row (armed at `VAR_MAP_SCENE_THREE_ISLAND == 2`) runs
    /// PAXTON's walk-in and the five-box argument, which moves the var to 3;
    /// the y=26 row at 3 runs the whole fight scene — the three goons, then
    /// PAXTON, each `trainerbattle_no_intro` — and sweeps the seven of them
    /// off the street (`removeobject`, so their own flags go up) with the var
    /// at 4. The four rows that used to stand in for this are gone from
    /// STORY_TRAINERS.
    #[test]
    fn three_island_bikers_gang() {
        let mut g = game_on("ThreeIsland", 8, 25);
        // The four original opposing teams remain intact; only the declared
        // player fixture is overleveled so this test focuses on story handoff.
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC", "SWIFT"])];
        // Fresh town: 7 biker objects around (six in town + Biker6 south).
        let bikers = |g: &FireRedGame| {
            on_field(g)
                .filter(|n| n.script.starts_with("ThreeIsland_EventScript_Biker"))
                .count()
        };
        assert_eq!(bikers(&g), 7, "gang present");
        // The var the rows are armed on is the Joyful Game Corner scene's own
        // write (`setvar VAR_MAP_SCENE_THREE_ISLAND, 2`,
        // TwoIsland_JoyfulGameCorner/scripts.inc:88) — the leg that brings the
        // player here sets it, so the unit test stands it up directly.
        g.vars.set("VAR_MAP_SCENE_THREE_ISLAND", 2);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_THREE_ISLAND"), 2, "the row is armed");
        // y=26 first: its own row is armed at 3, so nothing fires yet.
        step(&mut g, GbButton::Down, STEP);
        settle_field(&mut g);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_THREE_ISLAND"), 2, "y=26 is silent here");
        // …and y=27 runs the boss intro.
        step(&mut g, GbButton::Down, STEP);
        settle_field(&mut g);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_THREE_ISLAND"),
            3,
            "the argument scene moved the var"
        );
        // Back onto y=26: the four fights, in the scene's own order.
        step(&mut g, GbButton::Up, STEP);
        let mut fought: Vec<String> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for _ in 0..40000 {
            if let Some(b) = g.battle.as_ref() {
                let tid = b.trainer_id.clone().unwrap_or_default();
                if !fought.contains(&tid) {
                    fought.push(tid);
                }
                // PaxtonDefeat is a battle page, while PaxtonPostBattle is
                // field dialogue. Observe both surfaces of the real script.
                let text = b.message.join(" ");
                if !text.is_empty() && !seen.contains(&text) { seen.push(text); }
                story_battle_step(&mut g);
                continue;
            }
            if let Some(t) = field082_text_now(&g).map(|text|text.replace('\n', " ")) {
                if !seen.contains(&t) {
                    seen.push(t);
                }
            }
            if g.script_run.is_none() && !g.field_controls_locked()
                && g.native_field_message.debug()["frame_visible"].is_null() {
                break;
            }
            scene_text_step(&mut g);
        }
        assert_eq!(
            fought,
            ["BIKER_GOON", "BIKER_GOON_2", "BIKER_GOON_3", "CUE_BALL_PAXTON"],
            "the four fights in the scene's own order"
        );
        assert!(
            seen.iter().any(|t| t.contains("You wanna make something of it or what?")),
            "the YES/NO that opens the scene: {seen:?}"
        );
        assert!(
            seen.iter().any(|t| t.contains("We'll leave like you wanted")),
            "and the gang's exit line: {seen:?}"
        );
        settle_field(&mut g);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_THREE_ISLAND"),
            4,
            "the gang is gone"
        );
        // Reload: every biker object is gone from the town, and each one's own
        // `FLAG_HIDE_THREE_ISLAND_BIKERS`-family flag is up.
        let save = g.to_save();
        let mut g2 = FireRedGame::new("ThreeIsland").unwrap();
        g2.load_save(&save);
        assert_eq!(bikers(&g2), 0, "gang left town");
        // The AntiBiker resident rewards a FULL_RESTORE, once — his own
        // compiled row at var 4.
        g2.teleport(7, 25);
        press(&mut g2, GbButton::Up); // face AntiBiker1 (7,24)
        press(&mut g2, GbButton::A);
        settle_field(&mut g2);
        assert_eq!(g2.bag.count("FULL_RESTORE"), 1);
        assert!(g2.has_flag("FLAG_GOT_FULL_RESTORE_FROM_THREE_ISLAND_DEFENDER"));
        press(&mut g2, GbButton::A);
        settle_field(&mut g2);
        assert_eq!(g2.bag.count("FULL_RESTORE"), 1, "rewarded once");
    }

    /// The Joyful Game Corner's own opening act (M1079): the map's OnFrame row
    /// 0 runs `…_HelpFindLostelleScene` the frame the player walks in — the
    /// father's pacing, his four boxes, the punk who walks in and out again
    /// (`addobject` + `removeobject` on `LOCALID_JOYFUL_GAME_CORNER_BIKER`),
    /// and the two writes that send the player to Three Island.
    #[test]
    fn the_game_corner_opens_with_the_fathers_plea() {
        let mut g = game_on("TwoIsland_JoyfulGameCorner", 5, 8);
        // The row is armed on `VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER` 0.
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"), 0);
        let mut seen: Vec<String> = Vec::new();
        let mut biker_seen = false;
        let mut started = false;
        for _ in 0..4000 {
            if let Some(n) = g
                .npcs
                .iter()
                .find(|n| n.local_id.as_deref() == Some("LOCALID_JOYFUL_GAME_CORNER_BIKER"))
            {
                if !n.hidden {
                    biker_seen = true;
                }
            }
            if let Some(t) = field082_text_now(&g).map(|text|text.replace('\n', " ")) {
                if !seen.contains(&t) {
                    seen.push(t);
                }
            }
            if g.script_run.is_some() || !g.movements.is_empty() {
                started = true;
            }
            if started && g.script_run.is_none() && !g.field_controls_locked()
                && g.native_field_message.debug()["frame_visible"].is_null() {
                break;
            }
            scene_text_step(&mut g);
        }
        assert!(started, "the OnFrame row started the scene");
        assert!(
            seen.iter().any(|t| t.contains("where's LOSTELLE gotten to")),
            "the father's own plea: {seen:?}"
        );
        assert!(
            seen.iter().any(|t| t.contains("Is this the only THREE ISLAND")),
            "the punk's own line: {seen:?}"
        );
        assert!(biker_seen, "`addobject` brought him in");
        assert!(
            !on_field(&g)
                .any(|n| n.local_id.as_deref() == Some("LOCALID_JOYFUL_GAME_CORNER_BIKER")),
            "`removeobject` took him off the field"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"),
            1,
            "the scene is done"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_THREE_ISLAND"), 2, "Three Island is armed");
        assert!(
            !g.has_flag("FLAG_HIDE_THREE_ISLAND_LONE_BIKER"),
            "the gang's own `clearflag`"
        );
    }

    /// The wireless minigame's whole tail, answered without a link (M1079):
    /// past the moon stone the father is the minigame attendant
    /// (`VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER == 4`), and his first
    /// question — `specialvar VAR_RESULT, IsWirelessAdapterConnected` — comes
    /// back FALSE, which is the ROM's own "You need a Wireless Adapter" arm.
    #[test]
    fn the_minigame_attendant_answers_without_a_wireless_adapter() {
        let mut g = game_on("TwoIsland_JoyfulGameCorner", 5, 8);
        g.set_flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER");
        g.enter_map("TwoIsland_JoyfulGameCorner", 5, 8);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"),
            4,
            "the OnTransition row put him behind the counter"
        );
        // `…_SetLostelleReturnedPos` moved him behind the counter at (6,2).
        assert!(g
            .npcs
            .iter()
            .any(|n| n.local_id.as_deref() == Some("LOCALID_JOYFUL_GAME_CORNER_DADDY")
                && n.tile() == (6, 2)));
        g.teleport(6, 3);
        press(&mut g, GbButton::Up); // face him (6,2)
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "his own talk started");
        let seen = field082_finish(&mut g, "Joyful Game Corner's no-adapter branch");
        assert!(
            seen.iter().any(|t| t.to_lowercase().contains("wireless adapter")),
            "the ROM's own no-adapter line: {seen:?}"
        );
        assert!(
            seen.last()
                .is_some_and(|t| t.to_lowercase().contains("wireless adapter")),
            "the no-adapter box is the scene's own last stop — nothing after it \
             half-runs: {seen:?}"
        );
    }

    /// The One Island Pokémon Center's four exit rows are the compiled scene's
    /// now (M1079): they are armed at
    /// `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2` — which is exactly
    /// what handing the METEORITE over leaves behind — and BILL's own "we got
    /// it done" scene is what runs.
    #[test]
    fn one_island_centers_exit_rows_are_the_scenes_own() {
        let mut g = game_on("OneIsland_PokemonCenter_1F", 12, 7);
        assert!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 0);
        // The row is disarmed for every other value.
        step(&mut g, GbButton::Down, STEP);
        settle_field(&mut g);
        assert!(g.script_run.is_none(), "nothing ran at var 0");
        // At 2 (where the meteorite hand-over leaves it) the row fires.
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 2);
        g.teleport(12, 6);
        step(&mut g, GbButton::Down, STEP);
        let mut seen: Vec<String> = Vec::new();
        let mut started = false;
        for _ in 0..600 {
            if let Some(t) = field082_registered_text(&g) {
                if !seen.contains(&t) {
                    seen.push(t);
                }
            }
            if let Some(r) = g.script_run.as_ref() {
                started = true;
                assert!(
                    r.frames.iter().any(|(l, _)| l.contains("LeaveOneIsland")),
                    "the row's own scene owns the talk: {} -> {:?}",
                    r.label,
                    r.frames.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>(),
                );
            }
            if seen.iter().any(|t| t.contains("Oh, hey")) {
                break;
            }
            press(&mut g, GbButton::A);
            idle_frames(&mut g, 2);
        }
        assert!(started, "the row fired at var 2");
        assert!(
            seen.iter().any(|t| t.contains("Oh, hey")),
            "BILL's own opening box: {seen:?}"
        );
    }

    /// The room's punk is the **scene's** business (M1080): m31's own act ends
    /// with `removeobject LOCALID_JOYFUL_GAME_CORNER_BIKER`, and that raises his
    /// hide flag — the half that survives a map reload
    /// (`RemoveObjectEventByLocalIdAndMap`, src/event_object_movement.c:1520
    /// —1528).  The port's `revealed_on_entry` used to clear the flag on
    /// **every** entry to the room, which put him back on his template tile
    /// (5,8) — the room's only warp — so the player who walked in after the
    /// moon stone could not walk out again.  m32's leg is the walk out of that
    /// door.
    #[test]
    fn the_game_corners_punk_stays_off_the_door_between_visits() {
        let mut g = game_on("TwoIsland_JoyfulGameCorner", 5, 7);
        // The post-scene state: the father's own OnTransition row (the moon
        // stone flag) and the punk's flag up, which is how the new game's
        // `EventScript_ResetAllMapFlags` leaves it (data/event_scripts.s:1038).
        g.set_flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER");
        g.enter_map("TwoIsland_JoyfulGameCorner", 5, 7);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER"), 4);
        assert!(
            g.has_flag("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_BIKER"),
            "the scene's own `removeobject` is what keeps him off the field"
        );
        assert!(
            !on_field(&g).any(|n| n.local_id.as_deref()
                == Some("LOCALID_JOYFUL_GAME_CORNER_BIKER")),
            "…so a later visit does not respawn him: {:?}",
            on_field(&g).map(|n| (n.local_id.clone(), n.tile())).collect::<Vec<_>>()
        );
        // The door the leg takes: (5,8) is the room's only warp.
        step(&mut g, GbButton::Down, STEP);
        pump_warp(&mut g);
        settle_field(&mut g);
        assert_eq!(g.map.name(), "TwoIsland", "the doorway is walkable again");
    }
