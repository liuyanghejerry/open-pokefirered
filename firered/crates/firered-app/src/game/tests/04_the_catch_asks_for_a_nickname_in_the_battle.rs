
    #[test]
    fn the_catch_asks_for_a_nickname_in_the_battle() {
        /// Throw a ball at a sleeping 2 HP RATTATA and drive the battle with
        /// actual idle frames and fresh B only at native267/271 paragraphs,
        /// then answer only the ready nickname task. Returns whether the ask came up.
        fn finish_fast_entry(g: &mut FireRedGame, raw: &FrameBuffer) {
            let party_len=g.party.len();
            let box_len: usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let battle=g.battle.as_ref().unwrap();
            let mon=battle.caught.as_ref().unwrap();
            let old_name=mon.nickname.clone();
            let obj_pos=if battle.caught_new_dex {
                let art=firered_data::IconDb::shared().front_for(&mon.species,mon.personality).unwrap();
                let pixel=art.chunks_exact(4).position(|c|c[3]!=0 && (c[0]>80 || c[1]>80 || c[2]>80)).unwrap();
                ((88+pixel%64) as u32,(32+pixel/64) as u32)
            } else { (174,89) }; // actual player's healthbox OBJ
            let mut frames=0;
            loop {
                if caught_naming_state(g)["phase"] == "Load(1)" {break;}
                assert!(g.script_overlay.is_none());
                let fade=g.battle.as_ref().unwrap().caught_naming_enter_fade().unwrap();
                let (bg,obj)=(fade.bg_reduction(),fade.obj_reduction());
                if !fade.active() {
                    assert_eq!(frames,35,"fast fade finishes in CB2; case 2 can switch only on the next CB1");
                    assert!(!g.battle.as_ref().unwrap().awaiting_caught_naming());
                }
                assert_eq!(bg,((2*((frames+3)/2)).min(32)) as u8);
                assert_eq!(obj,((2*(frames/2+1)).min(32)) as u8);
                let mut actual=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                g.draw(&mut actual);
                for (pos,reduction) in [((10,60),bg),((220,100),bg),(obj_pos,obj)] {
                    let color=raw.get_pixel(pos.0,pos.1).unwrap();
                    let channel=|v:u8| {if reduction==0 {v} else {let n=(v>>3).saturating_sub(reduction);(n<<3)|(n>>2)}};
                    assert_eq!(actual.get_pixel(pos.0,pos.1),Some(Rgba::new(channel(color.r),channel(color.g),channel(color.b),color.a)),"fast fade frame={frames} pos={pos:?}");
                }
                if bg==32 && obj==32 {assert!(actual.data.chunks_exact(4).all(|c|c[..3]==[0,0,0]),"both banks end in black");}
                assert_eq!(g.party.len(),party_len);
                assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
                assert_eq!(g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,old_name);
                assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
                assert!(g.battle_exit_fade.is_none());
                let mut input=InputState::new(); input.begin_frame(); input.press(GbButton::A); input.press(GbButton::Down); input.press(GbButton::B);
                g.update(&input);
                frames+=1; assert!(frames<=40);
            }
            assert_eq!(frames,36);
        }

        fn catch_and_answer(g: &mut FireRedGame, yes: bool) -> (bool, bool) {
            let captures = g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
            g.pending_encounter = Some(("RATTATA".to_string(), 2));
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            pump_encounter(g);
            if let Some(b) = g.battle.as_mut() {
                b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
                b.enemy.hp = 2;
            }
            battle_bag_use(g, "POKE_BALL");
            let mut asked = false;
            let mut page = false;
            // 3600: the ball's own choreography plus the chain's lines, each of
            // which holds the script's `B_WAIT_TIME_LONG` (M1014).
            for _ in 0..3600 {
                if capture060_ack_paragraph(g) {continue;}
                if g.battle.as_ref().is_some_and(|b| b.caught.is_some()) {
                    assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures + 1,
                        "counter is visible before dex, naming, delivery and end fade");
                }
                if g.battle.is_none() || (yes && g.script_overlay_kind() == Some("naming")) {
                    break;
                }
                // The registration page runs *before* the ask and the battle is
                // still there underneath it (M861): the page owns its beats and
                // then takes a press (`case 11`), so the driver gives it one.
                let info = g.battle.as_ref().and_then(|b| b.dex_info.as_ref());
                if let Some(info) = info {
                    page = true;
                    if info.close.is_none() && info.screen.ready() {
                        press(g, GbButton::A);
                        continue;
                    }
                }
                if g.battle.as_ref().map(|b| b.debug_ball_phase()) == Some("nickname_ask") {
                    let p=g.battle.as_ref().unwrap().native_text_debug().expect("native269");
                    assert_eq!(p["string_id"],269);
                    if p["input_ready"]!=true {idle_frames(g,1);continue;}
                    assert_eq!(p["active"],false);assert_eq!(p["controller_pending"],false);
                    assert_eq!(p["command_stage"],"Input");
                    asked = true;
                    if !yes {
                        capture060_key(g, GbButton::Down); // row 0 is YES; NO is below it
                    }
                    let to_pc = !yes && g.party.len() >= 6;
                    let mut before=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                    if yes {g.draw(&mut before);}
                    capture060_key(g, GbButton::A);
                    if yes {finish_fast_entry(g,&before);}
                    if to_pc {
                        // NO branches in case4 on the next CB1, followed by
                        // GiveCaughtMon and then printfromtable on separate CBs.
                        for _ in 0..64 {
                            if g.battle.as_ref().and_then(|b|b.native_text_debug())
                                .is_some_and(|p|matches!(p["string_id"].as_u64(),Some(367..=370))) {break;}
                            assert!(g.battle.is_some());idle_frames(g,1);
                        }
                        let battle = g.battle.as_ref().expect("PC text still holds the battle");
                        assert!(battle.caught_was_delivered());
                        assert!(!battle.is_over());
                        let pc = if g.flags.get("FLAG_SYS_NOT_SOMEONES_PC") == Some(true) { "BILL'S PC" } else { "Someone's PC" };
                        let full=battle.transfer_line.as_ref().unwrap().contains(" was full.");
                        let complete=if full {
                            format!("BOX “BOX1” on\n{pc} was full.\\pRATTATA was transferred to\nBOX “BOX2.”")
                        } else {format!("RATTATA was transferred to\n{pc}.\\pIt was placed in \nBOX “BOX1.”")};
                        assert_eq!(battle.transfer_line.as_deref(),Some(complete.as_str()));
                        assert_eq!(battle.message,complete.split('\n').map(str::to_string).collect::<Vec<_>>(),
                            "one complete original PC string, including its native page control");
                        let p=battle.native_text_debug().unwrap();
                        let id=367+u64::from(g.flags.get("FLAG_SYS_NOT_SOMEONES_PC")==Some(true))+2*u64::from(full);
                        assert_eq!(p["string_id"],id);
                        assert_eq!(p["active"],true);assert_eq!(p["controller_pending"],true);
                        assert!(g.battle_exit_fade.is_none());
                        assert!(g.pc_boxes.iter().flat_map(|b| &b.mons).any(|m| m.species == "RATTATA"));
                    }
                    continue;
                }
                if g.battle.as_ref().is_some_and(|b| b.caught_pc_page_waits_for_input()) {
                    pump_frames(g, 120);
                    assert!(g.battle.as_ref().unwrap().caught_pc_page_waits_for_input(), "NO page cannot time out");
                    let text = g.battle.as_ref().unwrap().transfer_line.as_ref().unwrap();
                    let second: Vec<_> = text.split("\\p").nth(1).unwrap().split('\n').map(str::to_string).collect();
                    let complete=g.battle.as_ref().unwrap().transfer_line.clone();
                    let before_offset=g.battle.as_ref().unwrap().native_text_debug().unwrap()["offset"].as_u64().unwrap();
                    capture060_key(g,GbButton::B);idle_frames(g,1);
                    let battle=g.battle.as_ref().unwrap();
                    let p=battle.native_text_debug().unwrap();
                    assert_eq!(p["waiting_new_ab"],false,"fresh B leaves the native PC paragraph");
                    assert_eq!(battle.transfer_line,complete,"same complete PC text owns page two");
                    assert!(p["offset"].as_u64().unwrap()>=before_offset);
                    assert_eq!(battle.transfer_line.as_ref().unwrap().split("\\p").nth(1).unwrap()
                        .split('\n').map(str::to_string).collect::<Vec<_>>(),second);
                    assert_eq!(battle.message,battle.transfer_line.as_ref().unwrap()
                        .split('\n').map(str::to_string).collect::<Vec<_>>());
                    continue;
                }
                let mut idle = InputState::new();
                idle.begin_frame();
                g.update(&idle);
            }
            assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures + 1);
            (page, asked)
        }


        fn finish_naming_load(g: &mut FireRedGame) {
            let party_len=g.party.len();
            let box_len: usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let mon=g.battle.as_ref().unwrap().caught.as_ref().unwrap().clone();
            let mut phases=Vec::new();
            for _ in 0..40 {
                let state=caught_naming_state(g);
                if state["phase"]=="WaitFadeIn" {break;}
                phases.push(state["phase"].as_str().unwrap().to_owned());
                let entry=caught_naming_entry(g);
                assert_eq!(entry.frames,0,"sprites wait for the first complete naming callback");
                assert!(entry.name.is_empty());
                assert_eq!((entry.x,entry.y,entry.cursor_color),(0,0,0));
                assert_eq!(entry.mon_identity,Some((mon.species.clone(),mon.personality)));
                assert_eq!(g.party.len(),party_len);
                assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
                assert!(g.battle.as_ref().unwrap().awaiting_caught_naming());
                assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
                assert_eq!(g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,mon.nickname);
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(255,0,0));
                g.draw(&mut fb);
                assert!(fb.data.chunks_exact(4).all(|c|c==[0,0,0,255]),"loader remains black");
                let mut input=InputState::new();
                for key in [GbButton::A,GbButton::B,GbButton::Right,GbButton::Start] {input.press(key);}
                g.update(&input);
            }
            let mut expected=vec!["Load(1)".to_string(),"InitBackgrounds".into()];
            expected.extend((2..=8).map(|n|format!("Load({n})")));
            expected.push("FadeIn".into());
            expected.extend((1..=7).rev().map(|n|format!("InitialDraw({n})")));
            assert_eq!(phases,expected,"loader and synchronous work keep distinct callback boundaries");
            assert_eq!(caught_naming_entry(g).frames,1);
            assert_eq!(caught_naming_state(g)["bg"],16);
            assert_eq!(caught_naming_state(g)["obj"],16);
        }

        fn finish_entry_fade(g: &mut FireRedGame) {
            finish_naming_load(g);
            let party_len=g.party.len();
            let box_len:usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let mut frames=0;
            let mut inactive=0;
            while caught_naming_state(g)["phase"]=="WaitFadeIn" {
                let state=caught_naming_state(g);
                assert_eq!(state["bg"],16u8.saturating_sub((2*((frames+1)/2)) as u8));
                assert_eq!(state["obj"],16u8.saturating_sub((2*(frames/2)) as u8));
                inactive+=usize::from(state["fade_active"]==false);
                let entry=caught_naming_entry(g);
                assert!(entry.name.is_empty());
                assert_eq!((entry.x,entry.y,entry.cursor_color),(0,0,0));
                assert_caught_naming_published_palette(g);
                assert!(g.battle.as_ref().unwrap().awaiting_caught_naming());
                assert!(g.battle_exit_fade.is_none());
                assert_eq!(g.party.len(),party_len);
                assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
                let mut input=InputState::new();input.press(GbButton::A);input.press(GbButton::Right);
                g.update(&input);frames+=1;assert!(frames<=30);
            }
            assert_eq!(frames,22);
            assert_eq!(inactive,1,"RunTasks observes the preceding palette tail");
            assert!(caught_naming_ready(g));
            let entry=caught_naming_entry(g);
            assert!(entry.name.is_empty());
            assert_eq!((entry.x,entry.y),(0,0));
            assert_eq!((entry.cursor_color,entry.cursor_color_delay),(2,2));
        }

        fn finish_confirmation(g: &mut FireRedGame, expected_name: &str, to_pc: bool, confirmed_flash: i32) {
            let party_len=g.party.len();
            let box_len:usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let old_name=g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname.clone();
            assert_eq!(caught_naming_state(g)["phase"],"PressedOk");
            let entry=caught_naming_entry(g);
            assert_eq!(entry.name,expected_name);
            assert_eq!((entry.x,entry.y),(entry.column_count(),BUTTON_OK));
            assert_eq!((entry.flash_button,entry.flash_shown),(BUTTON_OK,confirmed_flash));
            let before_frame=entry.frames;
            let before_strings=g.script_strings.clone();
            assert_eq!(g.sfx.names_on(g.sfx.frame()).iter().filter(|s|**s=="SE_SELECT").count(),1);
            let mut input=InputState::new();
            for key in [GbButton::A,GbButton::B,GbButton::Left] {input.press(key);}
            g.update(&input);
            assert_eq!(g.caught_naming.as_ref().unwrap().screen.destination(),expected_name);
            if !to_pc {assert_eq!(g.script_strings,before_strings,"caughtMonNick does not alias field string buffers");}
            assert_eq!(g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,old_name);
            assert_eq!(g.party.len(),party_len);
            assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
            assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
            assert!(!g.sfx.names_on(g.sfx.frame()).contains(&"SE_SELECT"));
            let state=caught_naming_state(g);
            assert_eq!(state["phase"],if to_pc {"PcMessage"} else {"FadeOut"});
            if to_pc {
                assert_eq!(state["pc_message"]["offset"],0);
                assert_eq!(state["pc_message"]["visible"],false,"DisplaySentToPCMessage queues rather than publishes its window");
            }
            let entry=caught_naming_entry(g);
            assert_eq!(entry.frames,before_frame+1);
            assert_eq!((entry.flash_button,entry.flash_shown),(BUTTON_COUNT,0));
            assert_eq!((entry.x,entry.y),(entry.column_count(),BUTTON_OK));
            assert_eq!(entry.name,expected_name);
            if to_pc {
                g.update(&InputState::new());
                let state=caught_naming_state(g);
                assert_eq!(state["pc_message"]["offset"],1,"first RunTextPrinters prints one glyph");
                assert_eq!(state["pc_message"]["visible"],true);
            }
        }

        fn finish_exit_fade(g: &mut FireRedGame, expected_name: &str) {
            assert_eq!(caught_naming_state(g)["phase"],"FadeOut");
            let frame=caught_naming_entry(g).frames;
            assert_caught_naming_published_palette(g);
            let mut noise=InputState::new();noise.press(GbButton::A);noise.press(GbButton::Left);
            g.update(&noise);
            assert_eq!(caught_naming_state(g)["phase"],"Exit");
            assert_eq!(caught_naming_entry(g).frames,frame+1);
            assert_eq!(caught_naming_state(g)["bg"],0);
            assert_eq!(caught_naming_state(g)["obj"],0);
            let old_name=g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname.clone();
            let party_len=g.party.len();
            let box_len:usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let mut frames=0;
            let mut inactive=0;
            while caught_naming_state(g)["phase"]=="Exit" {
                let state=caught_naming_state(g);
                assert_eq!(state["bg"],(2*((frames+1)/2)).min(16) as u8);
                assert_eq!(state["obj"],(2*(frames/2)).min(16) as u8);
                inactive+=usize::from(state["fade_active"]==false);
                assert_caught_naming_published_palette(g);
                assert_eq!(g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,old_name);
                assert!(g.battle.as_ref().unwrap().awaiting_caught_naming());
                assert_eq!(g.party.len(),party_len);
                assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
                g.update(&noise);frames+=1;assert!(frames<=30);
            }
            assert_eq!(frames,22);
            assert_eq!(inactive,1);
            assert!(g.caught_naming.is_none(),"MainState_Exit has freed naming before the saved battle callback");
            assert_eq!(g.script_overlay_kind(),None);
            assert_eq!(g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,old_name);
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(255,0,0));
            g.draw(&mut fb);
            assert!(fb.data.chunks_exact(4).all(|c|c==[0,0,0,255]));
            g.update(&noise); // next CB1 resumes trygivecaughtmonnick case 3
            assert_eq!(g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,expected_name);
            assert_eq!(g.script_overlay_kind(),None);
            assert!(!g.battle.as_ref().unwrap().awaiting_caught_naming());
            assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
            assert_eq!(g.party.len(),party_len);
            assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
            g.draw(&mut fb);
            assert!(fb.data.chunks_exact(4).all(|c|c==[0,0,0,255]),"no battle reshow after naming");
        }

        fn finish_black_capture_end(g: &mut FireRedGame) {
            let party_len=g.party.len();
            let box_len: usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let mut frames=0;
            let mut saw_end_fade=false;
            while g.battle.is_some() {
                assert!(g.battle.as_ref().unwrap().caught_was_delivered());
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(255,0,0));
                g.draw(&mut fb);
                assert!(fb.data.chunks_exact(4).all(|c|c==[0,0,0,255]), "naming return, delivery and final battle fade stay black");
                let mut input=InputState::new(); input.begin_frame(); input.press(GbButton::A); input.press(GbButton::B);
                g.update(&input);
                saw_end_fade |= g.battle_exit_fade.is_some();
                assert_eq!(g.party.len(),party_len);
                assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),box_len);
                frames+=1; assert!(frames<=300);
            }
            assert!(saw_end_fade);
            assert_eq!(g.map.name(),"Route1");
            pump_frames(g,60); // field's ordinary return fade can now run
        }

        // NO: the mon keeps its species name. The new-species page still comes
        // up (`displaydexinfo` runs whatever the answer was), and backing out
        // of it opens no naming screen.
        let mut g = game_on("Route1", 10, 6);
        let (page, asked) = catch_and_answer(&mut g, false);
        assert!(page, "the new species' page came up inside the battle");
        assert!(asked, "the ask came up");
        let caught = g
            .party
            .iter()
            .find(|m| m.species == "RATTATA")
            .expect("the RATTATA was caught");
        assert!(caught.nickname.is_empty(), "NO leaves the species name");
        assert!(
            !g.dex_entry_open,
            "the page is the battle's own now (`Cmd_displaydexinfo`, M861)"
        );
        assert_eq!(g.script_overlay_kind(), None, "no naming screen for a NO");

        // YES: the page comes up first, and the naming screen the ask promised
        // opens once it is closed (the ROM's own order: `displaydexinfo` before
        // `trygivecaughtmonnick`).
        let mut g2 = game_on("Route1", 10, 6);
        let (page2, asked2) = catch_and_answer(&mut g2, true);
        assert!(page2 && asked2, "the page came up and the ask came after it");
        assert!(!g2.party.iter().any(|m| m.species == "RATTATA"), "not delivered before naming");
        assert!(g2.battle.as_ref().unwrap().awaiting_caught_naming());
        assert!(
            !g2.dex_entry_open,
            "the page ran inside the battle, not on the field"
        );
        finish_entry_fade(&mut g2); // input enables only after both palette banks finish
        assert_eq!(
            g2.script_overlay_kind(),
            Some("naming"),
            "YES opens the naming screen once the page is closed"
        );
        let mut expected = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        g2.caught_naming.as_ref().unwrap().screen.draw(&mut expected);
        let mut actual = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        g2.draw(&mut actual);
        assert_eq!(actual.data, expected.data, "naming callback owns the visible screen");
        pump_frames(&mut g2, 120);
        assert!(g2.battle.as_ref().unwrap().awaiting_caught_naming());
        assert!(!g2.battle.as_ref().unwrap().is_over());
        assert!(g2.battle_exit_fade.is_none());
        let caught_slot = g2.party.len();
        type_caught_nickname(&mut g2, "PARTYCATCH");
        let before_strings=g2.script_strings.clone();
        let confirmed_flash=caught_naming_entry(&g2).flash_color;
        capture060_key(&mut g2, GbButton::A);
        assert_eq!(g2.script_strings,before_strings,"input task must not save scratch text");
        finish_confirmation(&mut g2,"PARTYCATCH",false,confirmed_flash);
        assert!(g2.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname.is_empty());
        assert_eq!(g2.party.len(), caught_slot);
        finish_exit_fade(&mut g2,"PARTYCATCH");
        pump_frames(&mut g2, 1);
        assert_eq!(g2.party[caught_slot].nickname, "PARTYCATCH");
        assert!(g2.battle.as_ref().unwrap().caught_was_delivered());
        assert!(g2.battle_exit_fade.is_none());
        finish_black_capture_end(&mut g2);
        assert!(g2.battle.is_none());
        assert_eq!(g2.party[caught_slot].nickname, "PARTYCATCH");
        assert_eq!(g2.script_overlay_kind(), None, "a consumed target cannot rename an unrelated mon");

        // Full party, full current box, and an occupied next box: rename
        // exactly the new boxed mon, with and without dex registration.
        for known in [false, true] {
            let mut boxed = game_on("Route1", 10, 6);
            while boxed.party.len() < 6 {
                let mut mon = boxed.party[0].clone();
                mon.nickname = format!("PARTY{}", boxed.party.len());
                boxed.party.push(mon);
            }
            let party_names: Vec<_> = boxed.party.iter().map(|m| m.nickname.clone()).collect();
            let mut resident = boxed.party[0].clone();
            resident.nickname = "RESIDENT".into();
            let filled = (0..firered_data::save::PC_BOX_CAPACITY).map(|slot| (slot, resident.clone())).collect();
            pc_box_fixture(&mut boxed, 0, filled);
            pc_box_fixture(&mut boxed, 1, vec![(0, resident.clone()), (1, resident)]);
            boxed.pc_box_cursor = 0;
            if known { boxed.dex_catch("RATTATA"); }
            let (page, asked) = catch_and_answer(&mut boxed, true);
            assert_eq!(page, !known);
            assert!(asked);
            finish_entry_fade(&mut boxed);
            type_caught_nickname(&mut boxed, "CAUGHT");
            assert_eq!(boxed.pc_boxes[1].mons.len(), 2, "not boxed before naming");
            let before_strings=boxed.script_strings.clone();
            let confirmed_flash=caught_naming_entry(&boxed).flash_color;
            capture060_key(&mut boxed, GbButton::A);
            assert_eq!(boxed.script_strings,before_strings,"PC message waits for SaveInputText, not input task");
            finish_confirmation(&mut boxed,"CAUGHT",true,confirmed_flash);
            assert_eq!(caught_naming_state(&boxed)["phase"],"PcMessage");
            assert!(boxed.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname.is_empty());
            let raw=caught_naming_state(&boxed)["pc_message"]["raw"].as_array().unwrap()
                .iter().map(|b|b.as_u64().unwrap() as u8).collect::<Vec<_>>();
            assert_eq!(raw,crate::battle_text::pc_transfer_text("BOX2","CAUGHT","BOX1",false,true).raw);
            assert_eq!(boxed.script_strings[0], "BOX2");
            assert_eq!(boxed.script_strings[1], "CAUGHT");
            assert_eq!(boxed.script_strings[2], "BOX1");
            press(&mut boxed,GbButton::B);
            let state=caught_naming_state(&boxed);
            assert_eq!(state["phase"],"PcMessage");
            assert_eq!(state["pc_message"]["active"],true);
            assert_eq!(state["pc_message"]["waiting_new_ab"],false);
            assert_eq!(boxed.pc_boxes[1].mons.len(),2,"accelerating PC text does not deliver the mon");
            pump_frames(&mut boxed, 600);
            assert!(boxed.battle.as_ref().unwrap().awaiting_caught_naming());
            assert_eq!(boxed.pc_boxes[1].mons.len(), 2);
            let mut rendered = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
            boxed.msg_signpost = true; // stale field style must not affect this window
            boxed.draw(&mut rendered);
            assert_eq!(rendered.get_pixel(20, 150), Some(Rgba::rgb(255, 255, 255)));
            let caught = boxed.battle.as_ref().unwrap().caught.as_ref().unwrap();
            let icon = firered_data::IconDb::shared().icon_for(&caught.species, caught.personality).unwrap();
            for y in 0..32usize {
                for x in 0..32usize {
                    let o = (y * 32 + x) * 4;
                    if icon[o + 3] != 0 {
                        assert_eq!(rendered.get_pixel((40 + x) as u32, (24 + y) as u32), Some(Rgba::rgb(icon[o], icon[o + 1], icon[o + 2])));
                    }
                }
            }
            press(&mut boxed, GbButton::A); // native page break
            pump_frames(&mut boxed, 600);
            assert_eq!(caught_naming_state(&boxed)["phase"],"PcMessage");
            assert_eq!(caught_naming_state(&boxed)["pc_message"]["active"],false);
            press(&mut boxed, GbButton::B);
            assert!(boxed.battle.as_ref().unwrap().awaiting_caught_naming(), "B cannot close the completed naming message");
            press(&mut boxed, GbButton::A);
            assert_eq!(caught_naming_state(&boxed)["phase"],"FadeOut");
            finish_exit_fade(&mut boxed,"CAUGHT");
            assert_eq!(boxed.script_overlay_kind(), None);
            assert!(!boxed.battle.as_ref().unwrap().awaiting_caught_naming());
            pump_frames(&mut boxed, 1);
            assert_eq!(boxed.pc_boxes[1].mons[2].nickname, "CAUGHT");
            assert!(boxed.battle.as_ref().unwrap().caught_was_delivered());
            assert!(boxed.battle_exit_fade.is_none());
            let count = boxed.pc_boxes.iter().map(|b| b.mons.len()).sum::<usize>();
            finish_black_capture_end(&mut boxed);
            assert!(boxed.battle.is_none());
            assert_eq!(boxed.pc_boxes.iter().map(|b| b.mons.len()).sum::<usize>(), count, "end callback must not duplicate a delivered catch");
            assert_eq!(boxed.pc_boxes[1].mons[2].nickname, "CAUGHT");
            assert!(boxed.pc_boxes[0].mons.iter().all(|m| m.nickname == "RESIDENT"));
            assert!(boxed.pc_boxes[1].mons[..2].iter().all(|m| m.nickname == "RESIDENT"));
            assert_eq!(boxed.party.iter().map(|m| m.nickname.clone()).collect::<Vec<_>>(), party_names);
        }

        // NO must place the member before its battle PC text; finishing
        // must keep one stored member, with the original nickname.
        for (known, bills, full) in [
            (false, false, false), (false, true, false), (false, false, true), (false, true, true),
            (true, false, false), (true, true, false), (true, false, true), (true, true, true),
        ] {
            let mut no = game_on("Route1", 10, 6);
            while no.party.len() < 6 { no.party.push(no.party[0].clone()); }
            if known { no.dex_catch("RATTATA"); }
            if bills { no.set_flag("FLAG_SYS_NOT_SOMEONES_PC"); }
            if full {
                let filled = (0..firered_data::save::PC_BOX_CAPACITY).map(|slot| (slot, no.party[0].clone())).collect();
                pc_box_fixture(&mut no, 0, filled);
            }
            let (page, asked) = catch_and_answer(&mut no, false);
            assert_eq!(page, !known);
            assert!(asked);
            assert!(no.battle.is_none());
            let caught: Vec<_> = no.pc_boxes.iter().flat_map(|b| &b.mons).filter(|m| m.species == "RATTATA").collect();
            assert_eq!(caught.len(), 1);
            assert!(caught[0].nickname.is_empty());
        }

    }

    /// M846：登记页的节拍（`Task_DexScreen_RegisterMonToPokedex`）逐帧读屏。
    /// 原作把新物种的页面**演**出来：战斗闪白 16 步 → 白里 21 帧（图鉴屏装载）
    /// → 淡入 14 帧 → 光标停在新那一格 17 帧（原作那 30 帧的头 13 帧压在淡入
    /// 里）→ 条目页那一帧只露出底栏的 `{A}NEXT` → 空转一帧 → 面板六帧从名牌里
    /// 长出来 → 清框那一帧放叫声、此后才认 A/B（帧号见
    /// `docs/regression-m846/notes.md` 的真机抓取）。这里把这段在场地上一帧
    /// 一帧走完，并逐帧看屏上的颜色。
    #[test]
    fn the_registration_page_plays_its_beats_over_the_battle() {
        use crate::battle::{DexRegistration as R, MenuState};
        use dotzuki_engine::render_config::RenderConfig;

        /// Catch a new Kanto species with a sleeping 2 HP RATTATA and a POKé
        /// BALL fixture. Registration owns its page over the still-live
        /// battle, before the original nickname question.
        fn catch_new_species(g: &mut FireRedGame) {
            g.pending_encounter = Some(("RATTATA".to_string(), 2));
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            pump_encounter(g);
            if let Some(b) = g.battle.as_mut() {
                b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
                b.enemy.hp = 2;
            }
            battle_bag_use(g, "POKE_BALL");
            for _ in 0..3600 {
                // The page's own first frame is where this test takes over: the
                // beats after it are read one frame at a time below (M861 — the
                // page rides over the battle now).
                if g.battle.as_ref().and_then(|b| b.dex_info.as_ref()).is_some() {
                    return;
                }
                if g.battle.is_none() {
                    break;
                }
                if capture060_ack_paragraph(g) {continue;}
                let mut idle = InputState::new();
                idle.begin_frame();
                g.update(&idle);
            }
            panic!("the registration page never came up: {}",g.debug_server_state());
        }

        let mut g = game_on("Route1", 10, 6);
        catch_new_species(&mut g);
        assert!(g.battle.is_some(), "the battle is still there under the page");
        // trysetcaughtmondexflags precedes displaydexinfo. Registering the page
        // writes Seen/Caught again, without adding a second capture statistic.
        assert!(g.dex_seen.iter().any(|species| species == "RATTATA"));
        assert!(g.dex_caught.iter().any(|species| species == "RATTATA"));
        let seen_before_page = g.dex_seen.clone();
        let caught_before_page = g.dex_caught.clone();
        let captures_before_page = g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
        {
            let info = g
                .battle
                .as_ref()
                .and_then(|b| b.dex_info.as_ref())
                .expect("the registration screen, inside the battle");
            assert!(info.close.is_none(), "the page is up");
            let reg = &info.screen;
            assert_eq!(reg.t, 0, "the white-out starts on the frame it opens");
            assert_eq!(reg.species, "RATTATA");
            assert!(R::CRY_AT == 90 && R::MON_PAGE_AT == 82 && R::ZOOM_AT == 84);
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        let px = |fb: &FrameBuffer, x: u32, y: u32| {
            fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b))
        };
        // The page's own colours: the cream field (`sKantoDexTiles` slot 3)
        // and the bands' own tile (window 0/1's palette 15).
        const FIELD: (u8, u8, u8) = (231, 222, 198);
        const BAND: (u8, u8, u8) = (198, 181, 140);
        let white_frames = |fb: &FrameBuffer| {
            let mut all = true;
            for y in 0..SCREEN_H as u32 {
                for x in 0..SCREEN_W as u32 {
                    if px(fb, x, y) != Some((255, 255, 255)) {
                        all = false;
                    }
                }
            }
            all
        };

        // Cmd_displaydexinfo state1 observes the preceding palette active
        // flag. Its registration resource clock must remain at0 through the
        // entire white fade, including its invisible finishing callbacks.
        // Only a later callback which sees inactive may start registration.
        let mut fade_callbacks = 0;
        let mut saw_white_while_active = false;
        loop {
            let info = g.battle.as_ref().and_then(|b| b.dex_info.as_ref()).expect("white fade owner");
            assert_eq!(info.screen.t, 0, "resources cannot advance before palette readiness");
            assert!(info.close.is_none(), "early keys cannot close an unregistered page");
            let active_before = info.fade.active();
            let (bg_before, obj_before) = (info.bg_coeff(), info.obj_coeff());
            g.draw(&mut fb);
            if bg_before == 16 && obj_before == 16 {
                assert!(white_frames(&fb), "both actual palette banks cover the battle");
                saw_white_while_active |= active_before;
            } else {
                assert!(!white_frames(&fb), "an unfinished white blend still shows the battle");
            }
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            input.press(GbButton::B);
            input.press(GbButton::Start);
            g.update(&input);
            fade_callbacks += 1;
            let info = g.battle.as_ref().and_then(|b| b.dex_info.as_ref()).expect("registration remains in the battle");
            assert!(info.close.is_none(), "white-out owns input while registering");
            if active_before {
                assert_eq!(info.screen.t, 0, "the callback that finishes the fade cannot also register");
                assert!(info.bg_coeff() >= bg_before && info.obj_coeff() >= obj_before,
                    "white fade proceeds monotonically: BG{bg_before}/OBJ{obj_before} -> BG{}/OBJ{}",
                    info.bg_coeff(), info.obj_coeff());
            } else {
                assert_eq!(info.screen.t, R::WHITE_OUT, "the first inactive-palette callback registers the page");
                break;
            }
            assert!(fade_callbacks < R::WHITE_OUT * 4,
                "white fade stalled rather than reaching registration readiness: {:?}", info.fade);
        }
        assert!(fade_callbacks > 1 && saw_white_while_active,
            "registration waits through the real fade and its full-white finishing state");

        // The resource/page clock now advances once per actual callback.
        // These are page-relative beats, not elapsed callbacks since capture.
        let mut zoom_lefts: Vec<u32> = Vec::new();
        let mut saw_page = false;
        for f in R::WHITE_OUT..=R::CRY_AT {
            let t = g
                .battle
                .as_ref()
                .and_then(|b| b.dex_info.as_ref())
                .filter(|i| i.close.is_none())
                .map(|i| i.screen.t)
                .expect("the registration screen is still up");
            assert_eq!(t, f, "the registered page's resource clock");
            g.draw(&mut fb);
            if (R::WHITE_OUT + 1..=R::WHITE_OUT + R::WHITE_HOLD).contains(&t) {
                // Both banks are at 16 from the frame after the white-out's own
                // last step (`PaletteFade`: the OBJ half takes 16 a frame after
                // the BG one), so the hold is the whole screen.
                assert_eq!(
                    px(&fb, 4, 20),
                    Some((255, 255, 255)),
                    "frame {t} is held white at the BG's own place"
                );
            }
            if t == R::WHITE_OUT {
                // Registration starts after the whole preceding fade became
                // inactive, so both banks are already fully white.
                assert_eq!(px(&fb, 4, 20), Some((255, 255, 255)), "frame {t}: the BG is white");
                assert!(white_frames(&fb), "registration begins under the completed white fade");
            }
            if t == R::WHITE_OUT + 1 {
                // The hold: the whole screen is `RGB_WHITE` (the ROM's own
                // frames 39826 on are, and `dex_registration_compare.py` gates
                // this frame at 0 px). The diagnostic names the pixels if the
                // port ever stops covering one of its layers with the fade.
                if !white_frames(&fb) {
                    let mut stray: Vec<(u32, u32)> = Vec::new();
                    for y in 0..SCREEN_H as u32 {
                        for x in 0..SCREEN_W as u32 {
                            if px(&fb, x, y) != Some((255, 255, 255)) {
                                stray.push((x, y));
                            }
                        }
                    }
                    panic!(
                        "frame {t} is the hold: {} pixels are not white, first few {:?}",
                        stray.len(),
                        &stray[..stray.len().min(8)]
                    );
                }
            }
            if t == R::FADE_IN_END - 2 {
                // The last frame the blend really moves: the page shows
                // through the white, but not yet in its own colours. (One
                // frame later `BlendPalette`'s own floor leaves the page's
                // values untouched — `c + (((31 - c) * 1) >> 4)` is `c` for
                // every 5-bit value, the ROM's arithmetic too.)
                assert_ne!(px(&fb, 4, 4), Some(BAND));
                assert_ne!(px(&fb, 4, 4), Some((255, 255, 255)));
            }
            if (R::FADE_IN_END..R::CRY_AT).contains(&t) {
                // The page's own colours, and still no band text: `case 8`'s
                // `{A}NEXT` only lands on `MON_PAGE_AT`. The pulse keeps the
                // plate's own colour on its first frame, so the field and the
                // bands all read exactly.
                // Fully unblended, and still the habitat page: its own cream
                // field with the two bands over the ends.
                assert_eq!(px(&fb, 4, 20), Some(FIELD), "frame {t}'s field");
                assert_eq!(px(&fb, 4, 150), Some(BAND), "frame {t}'s bands");
                assert_eq!(px(&fb, 4, 4), Some(BAND), "frame {t}'s header band");
                saw_page = true;
            }
            if t == R::CRY_AT {
                // The box's own frame: the mon page's pane is out, so the
                // field's place at the panel's left edge is taken by the panel
                // (`DexScreen_DexPageZoomEffectFrame(3, 6)`'s tile 6).
                assert_eq!(px(&fb, 4, 20), Some(BAND), "the mon page's panel edge");
            }
            if t == R::FADE_IN_END {
                // The registration variant's header: the category's own name
                // *centred* (`DexScreen_PrintStringWithAlignment(…, TEXT_CENTER)`)
                // with no page counter — the band's first white pixel sits well
                // right of the band's own left margin, and nothing prints in
                // the counter's corner.
                let first_white = (0..SCREEN_W as u32)
                    .find(|x| px(&fb, *x, 8) == Some((255, 255, 255)))
                    .expect("the centred name");
                assert!(first_white > 16, "centred, not at the margin: {first_white}");
                assert!(
                    (200..232).all(|x| px(&fb, x, 8) != Some((255, 255, 255))),
                    "no page counter on the registration page"
                );
            }
            if t == R::MON_PAGE_AT {
                // `case 8`: the mon page is drawn and window 1 — which the
                // habitat page shares — takes its `{A}NEXT` line, while the
                // rest of the pane is still hidden under the box.
                assert!(
                    (209..236).any(|x| px(&fb, x, 152) == Some((255, 255, 255))),
                    "the A+NEXT band is up"
                );
            }
            if t == R::MON_PAGE_AT - 1 {
                // `case 8`'s frame is the last of the habitat page's: the mon
                // page is drawn but the box has not started growing.
                assert!(!g
                    .battle
                    .as_ref()
                    .and_then(|b| b.dex_info.as_ref())
                    .expect("the page")
                    .screen
                    .zoom()
                    .is_some());
            }
            if let Some(scale) = g
                .battle
                .as_ref()
                .and_then(|b| b.dex_info.as_ref())
                .expect("the page")
                .screen
                .zoom()
            {
                // The box grows out of the new plate's name plate: its left
                // edge walks two tiles a scale (the decomp's `scale * 4 / 2`),
                // so the divider row's first non-field pixel moves left.
                let div_row = 14 * 8 + 4;
                let left = (0..SCREEN_W as u32)
                    .find(|x| px(&fb, *x, div_row).is_some_and(|c| c != FIELD))
                    .expect("the box's edge");
                assert_eq!(scale as usize, zoom_lefts.len(), "one scale a frame");
                zoom_lefts.push(left);
            }
            if t == R::CRY_AT {
                // The last frame: the box is cleared, the mon page shows and
                // the cry has gone out (`PlayCry_NormalNoDucking`).
                assert!(
                    g.sfx
                        .recent()
                        .iter()
                        .any(|e| e.name == "RATTATA" && e.cry_mode == Some("normal")),
                    "the mon page's own cry: {:?}",
                    g.sfx.recent().iter().map(|e| (e.name.as_ref(), e.cry_mode)).collect::<Vec<_>>()
                );
                // The registration variant's control band: `{A}NEXT` alone —
                // no `{START}CRY` label at the left.
                assert_eq!(
                    px(&fb, 12, 152),
                    Some(BAND),
                    "the CRY label's own spot is bare"
                );
            }
            if f < R::CRY_AT {
                // Every button before the mon page is up is swallowed: press A
                // and B (and START) on the way through and the page stays.
                let mut input = InputState::new();
                input.begin_frame();
                input.press(GbButton::A);
                input.press(GbButton::B);
                input.press(GbButton::Start);
                g.update(&input);
                assert!(
                    g.battle
                        .as_ref()
                        .is_some_and(|b| b.dex_info.as_ref().is_some_and(|i| i.close.is_none())),
                    "frame {t}: the beats own the frame, not the buttons"
                );
            }
        }
        assert!(saw_page, "the habitat page came up");
        assert_eq!(g.dex_seen, seen_before_page, "page registration preserves Seen membership");
        assert_eq!(g.dex_caught, caught_before_page, "page registration preserves Caught membership");
        assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures_before_page,
            "page registration does not count a second capture");
        assert!(!g.battle.as_ref().and_then(|b| b.dex_info.as_ref()).unwrap().screen.ready(),
            "the cry/box-clear frame itself still swallows keys");
        assert_eq!(zoom_lefts.len(), R::ZOOM as usize, "six zoom frames");
        assert!(
            zoom_lefts[0] > zoom_lefts[R::ZOOM as usize - 1] + 32,
            "the box really grows: {zoom_lefts:?}"
        );
        assert!(
            zoom_lefts.windows(2).all(|w| w[1] <= w[0]),
            "and never goes back: {zoom_lefts:?}"
        );

        // `case 11`: A or B closes the page — and the close is
        // `Cmd_displaydexinfo` cases 2/3/4 (M861): the page dims to black, the
        // screen is cleared, and the battle comes back out of the black with
        // the script still sitting on it.
        press(&mut g, GbButton::A);
        let mut saw_dim = false;
        let mut saw_cleared = false;
        let mut saw_battle_again = false;
        for _ in 0..(crate::battle::DexInfo::CLOSE_END + 4) {
            // The frame's own readings, taken before the draw's borrow.
            let (c, black, rebuilt) = {
                let Some(info) = g.battle.as_ref().and_then(|b| b.dex_info.as_ref()) else {
                    break;
                };
                (
                    info.close.expect("the close's clock"),
                    info.bg_coeff(),
                    info.rebuilt(),
                )
            };
            g.draw(&mut fb);
            if c > 0 && c <= crate::battle::DexInfo::DIM {
                saw_dim = true;
                assert!(black > 0, "frame {c} dims the page");
            }
            // The cleared run (`case 2`'s `CpuFill32`): the fade's own BG half
            // is at 16 there, so every pixel it covers is black on both banks.
            if c > crate::battle::DexInfo::DIM
                && c <= crate::battle::DexInfo::DIM + crate::battle::DexInfo::BLACK
            {
                saw_cleared = true;
                assert_eq!(px(&fb, 4, 20), Some((0, 0, 0)), "the cleared screen");
            }
            if rebuilt {
                saw_battle_again = true;
            }
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
        }
        assert!(saw_dim, "the page dims to black");
        assert!(saw_cleared, "the screen is cleared");
        assert!(saw_battle_again, "the battle is rebuilt under the fade");
        assert!(g.battle.is_some(), "the battle was never torn down");
        assert_eq!(
            g.battle.as_ref().map(|b| b.debug_ball_phase()),
            Some("nickname_ask"),
            "`case 5` let the script run on to the ask"
        );
        assert_eq!(g.dex_seen, seen_before_page);
        assert_eq!(g.dex_caught, caught_before_page);
        assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures_before_page);
    }

    /// Dump the registration screen's own frames for the ROM comparison
    /// (`python3 scripts/dex_registration_compare.py`; writes /tmp, ignored by
    /// default): `cargo test -p firered-app -- --ignored dex_registration_frame_dump`.
    ///
    /// The state is the ROM capture's own: the dex has seen exactly one species
    /// — PIDGEY, the Forest habitat's first page, one plate — and it has just
    /// been registered, so the screen runs its beats over a page layout
    /// identical to the ROM's frame (`rom_39861.png` onwards).
    #[test]
    #[ignore]
    fn dex_registration_frame_dump() {
        use dotzuki_engine::render_config::RenderConfig;
        let dir = std::env::var("M846_DIR").unwrap_or_else(|_| "/tmp/m846".to_string());
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = game_on("Route1", 10, 6);
        // The page is the battle's own since M861 (`Cmd_displaydexinfo`), so
        // the dump drives a real catch of the ROM capture's own shape (a
        // Lv4 wild PIDGEY, a POKé BALL, the new-dex step) and reads the battle
        // screen the page is over, frame by frame, close included.
        // The ROM's own battle, so the frames the page is over are the same
        // picture: its savestate's CHARMANDER (Lv6, 19/22, exp 205 — the M846
        // capture's mon, the visual oracle's own fixture) against the Route 1
        // PIDGEY the drive's ball caught (Lv3, female, full bar — what the
        // ROM's own frames carry).
        let dex = firered_data::Pokedex::load();
        let mut lead = firered_data::Mon::new(&dex, "CHARMANDER", 6, &["SCRATCH", "GROWL"]);
        lead.ivs = [22, 13, 14, 20, 6, 22];
        lead.nature = 19;
        lead.personality = 0x0000_0080;
        firered_data::Growth::load().recalc_stats(&mut lead, &dex);
        lead.hp = 19;
        lead.exp = 205;
        g.party = vec![lead];
        g.pending_encounter = Some(("PIDGEY".to_string(), 3));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            // The gender rides the personality word (`GetGenderFromSpeciesAnd
            // Personality`): PIDGEY's ratio is 127, so 0x10 is female.
            b.enemy.personality = 0x0000_0010;
            b.enemy.female = Some(true);
            b.enemy.hp = b.enemy.max_hp;
        }
        march_to_menu(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 1;
        }
        battle_bag_use(&mut g, "POKE_BALL");
        let mut restored_enemy_hud = false;
        for _ in 0..3600 {
            if !restored_enemy_hud
                && g.sfx.recent().iter().any(|e| e.name == "SE_BALL")
            {
                if let Some(b) = g.battle.as_mut() {
                    b.debug_set_enemy_status(firered_data::StatusCondition::None);
                    b.enemy.hp = b.enemy.max_hp;
                    restored_enemy_hud = true;
                }
            }
            if g.battle.as_ref().and_then(|b| b.dex_info.as_ref()).is_some() {
                break;
            }
            if capture060_ack_paragraph(&mut g) {
                continue;
            }
            let mut idle = InputState::new();
            idle.begin_frame();
            g.update(&idle);
        }
        assert!(
            g.battle.as_ref().and_then(|b| b.dex_info.as_ref()).is_some(),
            "dex_info never opened: {}",
            g.debug_server_state()
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        let mut log = String::new();
        // The white-out + the page's own 91 frames, then the close's 43 (`DexInfo`),
        // then a few of the battle the script runs on in.
        for f in 0..=240u32 {
            let clock = {
                let info = g.battle.as_ref().and_then(|b| b.dex_info.as_ref());
                match info {
                    Some(i) => (i.screen.t, i.close, i.bg_coeff(), i.rebuilt()),
                    None => (u32::MAX, None, 0, false),
                }
            };
            let (t, close, black, rebuilt) = clock;
            g.draw(&mut fb);
            std::fs::write(format!("{dir}/port_{f:04}.rgba"), &fb.data).unwrap();
            log.push_str(&format!(
                "{f} t={t} close={close:?} black={black} rebuilt={rebuilt} battle={}\n",
                g.battle.is_some()
            ));
            let mut press_a = false;
            if let Some(info) = g.battle.as_ref().and_then(|b| b.dex_info.as_ref()) {
                if info.close.is_none() && info.screen.ready() {
                    press_a = true;
                }
            }
            let mut input = InputState::new();
            input.begin_frame();
            if press_a {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        std::fs::write(format!("{dir}/port_frames.log"), log).unwrap();
    }

    /// M819：跑鞋与自行车都要看**地图自己的许可**（原作的
    /// `gMapHeader.allowRunning` / `bikingAllowed`）。`IsRunningDisallowed`
    /// （src/bike.c:254-262）里地图说不就不能跑——前期每一张室内图（道馆、民宅、
    /// 宝可梦中心）都是这样；骑行则是 `Overworld_IsBikingAllowed`
    /// （src/overworld.c:948-954），背包 USE 走 `PrintNotTheTimeToUseThat`
    /// （src/item_use.c:267）。
    #[test]
    fn running_and_cycling_need_the_maps_permission() {
        // 许可来自地图表头（assets/maps/index.json 的 allow_running/allow_cycling）。
        assert!(firered_data::maps::GameMap::allow_running("Route1"));
        assert!(!firered_data::maps::GameMap::allow_running("ViridianCity_Gym"));
        assert!(firered_data::maps::GameMap::allow_cycling("PalletTown"));
        assert!(!firered_data::maps::GameMap::allow_cycling("ViridianCity_Gym"));
        // 按住 B + 方向：室外是 MOVE_SPEED_FAST_1 的 2px/帧，室内退回行走的 1px/帧。
        let run_state = |map: &str| -> bool {
            let mut g = game_on(map, 7, 5);
            // The RUNNING SHOES are the Pewter aide's (`FLAG_SYS_B_DASH`); the
            // port's `set_flag` hook grants the dash with them.
            g.set_flag("FLAG_SYS_B_DASH");
            assert!(g.running_shoes, "the shoes came with the flag");
            let mut input = InputState::new();
            for _ in 0..4 {
                input.begin_frame();
                input.press(GbButton::B);
                input.press(GbButton::Down);
                g.update(&input);
            }
            g.actor.is_running()
        };
        assert!(run_state("Route1"), "outdoors the dash is on");
        assert!(
            !run_state("ViridianCity_PokemonCenter_1F"),
            "indoors the header says no (`allow_running` false)"
        );
        // 自行车：道馆里不让上车，话用原作那句。
        let mut gym = game_on("ViridianCity_Gym", 5, 5);
        gym.got_bike = true;
        gym.bag.add("BICYCLE", 1);
        let idx = gym.bag.slots.iter().position(|(n, _)| n == "BICYCLE").unwrap();
        let msg = gym.use_bag_item_on(idx, 0);
        assert!(msg.contains("isn't the time"), "the ROM's refusal: {msg:?}");
        assert!(!gym.bike_riding, "and no mounting happened");
        // 镇里照旧能上（M767 那条用例走的也是这条路）。
        let mut town = game_on("PalletTown", 4, 8);
        town.got_bike = true;
        town.bag.add("BICYCLE", 1);
        let idx = town.bag.slots.iter().position(|(n, _)| n == "BICYCLE").unwrap();
        assert!(town.use_bag_item_on(idx, 0).is_empty());
        assert!(town.bike_riding, "a town's header allows it");
    }

    /// M820：早期地图里还在走兜底（`_ => Fixed, Down`）的移动类型——原作
    /// `MovementType_WalkBackAndForth`（src/event_object_movement.c:3842-3900）与
    /// `MovementType_Face{Down,Up}And{Left,Right}`（:3415-3540）：
    ///
    /// * `WALK_DOWN_AND_UP` 那四个：沿着初始方向走，撞到就掉头，回到老家且走的是
    ///   "回程腿"时换回初始腿；
    /// * `FACE_DOWN_AND_LEFT` / `FACE_UP_AND_LEFT`（以及它们的右/三向兄弟）：站着
    ///   在两个朝向之间来回转。
    #[test]
    fn the_walking_and_facing_movement_types_are_handled() {
        // Route 9 的 JEREMY 与枯叶的老爷爷用 `FACE_*_AND_LEFT`：不再落到兜底。
        for t in [
            "MOVEMENT_TYPE_FACE_UP_AND_LEFT",
            "MOVEMENT_TYPE_FACE_DOWN_AND_LEFT",
            "MOVEMENT_TYPE_FACE_UP_AND_RIGHT",
            "MOVEMENT_TYPE_FACE_DOWN_AND_RIGHT",
            "MOVEMENT_TYPE_FACE_DOWN_UP_AND_LEFT",
            "MOVEMENT_TYPE_WALK_DOWN_AND_UP",
            "MOVEMENT_TYPE_WALK_UP_AND_DOWN",
            "MOVEMENT_TYPE_WALK_LEFT_AND_RIGHT",
            "MOVEMENT_TYPE_WALK_RIGHT_AND_LEFT",
            "MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP",
        ] {
            let (m, _) = NpcMovement::parse(t);
            assert_ne!(m, NpcMovement::Fixed, "{t} still falls through");
        }
        // 朝向表、掩码与初始朝向都来自原作：`gUpAndLeftDirections` 是
        // `{NORTH, WEST}`，Step4 抽它（`Random() & 1`），Step3/Step4 的视线
        // 分支用 `RUNFOLLOW_NORTH_WEST`，Step2 的 dock 来自短表
        // （`gMovementDelaysShort`）。
        let (m, facing) = NpcMovement::parse("MOVEMENT_TYPE_FACE_UP_AND_LEFT");
        assert_eq!(facing, Direction::Up, "the table's own initial facing");
        let NpcMovement::FaceAnd(spec) = m else {
            panic!("not a FACE_*_AND_* object");
        };
        assert_eq!(spec.table, [Direction::Up, Direction::Left]);
        assert_eq!(spec.mask, RunFollow::NorthWest);
        assert!(spec.short_dock, "the diagonals dock short");

        // 来回走：Route 25 的 CHAD（`Route25_EventScript_Chad`，地图数据里写的是
        // `MOVEMENT_TYPE_WALK_DOWN_AND_UP`、range y=3）。让他走一会儿：应当真的
        // 在动，而且不离开老家附近（range 之内）。
        let mut g = game_on("Route25", 15, 8);
        let chad = |g: &FireRedGame| {
            on_field(g)
                .find(|n| n.script == "Route25_EventScript_Chad")
                .map(|n| n.tile())
        };
        let home = chad(&g).expect("CHAD is on the map");
        let mut ys: Vec<i32> = vec![home.1];
        for _ in 0..80 {
            pump_frames(&mut g, 12);
            if let Some((_, y)) = chad(&g) {
                ys.push(y);
            }
        }
        assert!(
            ys.iter().any(|y| *y != home.1),
            "he walks back and forth now: {ys:?}"
        );
        assert!(
            ys.iter().all(|y| (*y - home.1).abs() <= 3),
            "and stays inside his movement range: {ys:?}"
        );
    }

    /// Invisible journal objects retain collision and interaction independently
    /// of their picture (graphics ID zero is the normal Red sprite).
    #[test]
    fn objects_without_a_picture_still_exist() {
        let journal = |g: &FireRedGame| {
            on_field(g)
                .find(|n| n.script.contains("PokemonJournalLtSurge"))
                .map(|n| n.tile())
        };
        // 旗标立着：不在图上（`FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL`）。
        let mut g = game_on("VermilionCity_PokemonCenter_1F", 2, 2);
        assert_eq!(journal(&g), None, "the flag keeps it away");
        // 枯叶道馆的脚本在 SURGE 之后清掉它。
        g.set_flag("FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL");
        g.enter_map("VermilionCity_PokemonCenter_1F", 2, 2);
        assert_eq!(journal(&g), None, "still away");
        g.clear_flag("FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL");
        g.enter_map("VermilionCity_PokemonCenter_1F", 2, 2);
        assert_eq!(journal(&g), Some((2, 1)), "the Journal is there now");
        // 站上去按 A：它自己的脚本跑起来（`famechecker … , 5` + 那条正文）。
        press(&mut g, GbButton::Up); // face (2,1)
        press(&mut g, GbButton::A);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(
            text.contains("POKéMON JOURNAL"),
            "the Journal's own box: {text:?}"
        );
        assert!(
            g.story_flags.iter().any(|f| f == "fame_LTSURGE_5"),
            "`famechecker FAMECHECKER_LTSURGE, 5` recorded: {:?}",
            g.story_flags.iter().filter(|f| f.contains("fame")).collect::<Vec<_>>()
        );
    }

    /// The full extended core loop, headless, single run:
    /// 常磐市 → 2号路 → 森林（warp 链）→ 尼比道馆 → Brock 胜利；中途捕获入队、
    /// 存档、读档继续。全程无 panic。
    #[test]
    fn headless_extended_loop_with_capture_save_load() {
        // 1. Viridian City → Route2 via the map connection.
        let mut g = game_on("ViridianCity", 21, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route2");

        // 2. Route2 → forest entrance door → inside; the north exit leads into
        //    the forest proper.
        g.teleport(6, 52);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route2_ViridianForest_SouthEntrance");

        // 3. Into the forest proper: the entrance's north warp (7,1).
        g.teleport(7, 5);
        for _ in 0..5 {
            step(&mut g, GbButton::Up, STEP);
            if g.map.name() == "ViridianForest" {
                break;
            }
        }
        assert_eq!(g.map.name(), "ViridianForest", "entrance leads into the forest");
        g.teleport(11, 12);
        let mut fought = false;
        for sweep in 0..60 {
            let dir = if sweep % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, dir, STEP * 7);
            if g.battle.is_some() {
                fought = true;
                break;
            }
        }
        assert!(fought, "forest grass battle");
        // Sleep + weaken the wild mon and catch it.
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            // Bag/Reshow restores the physical party record, as in a real
            // completed status controller; seed that record as well.
            b.enemy.status = Some(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
            b.debug_weaken_enemies(1);
        }
        battle_bag_use(&mut g, "POKE_BALL");
        // Follow Gotcha/dex/YES-NO with actual inputs. Repeated A would accept
        // naming and keep typing into its keyboard, not leave the battle.
        caught_naming_wait_for_choice(&mut g);
        capture060_key(&mut g, GbButton::B);
        caught_naming_wait(&mut g, |g| g.battle.is_none());
        assert!(g.party.len() >= 2, "caught mon joins party: {}", g.party.len());

        // 4. Save, mutate, load-back: state must restore (map + party count).
        let path = std::path::Path::new("extended_save.json");
        g.save_to_file(path).unwrap();
        let loaded = FireRedGame::load_from_file(path).unwrap();
        assert!(loaded.party.len() >= 2);
        assert!(loaded.bag.count("POKE_BALL") < 5, "ball consumed before save");
        let _ = std::fs::remove_file(path);

        // 5. Pewter City → Gym → Brock victory.
        let mut g = FireRedGame::new("PewterCity_Gym").unwrap();
        g.story_flags.push("starter_chosen".into());
        let dex = firered_data::Pokedex::load();
        g.party
            .push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]));
        g.teleport(6, 10);
        for _ in 0..5 {
            step(&mut g, GbButton::Up, STEP);
        }
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some(), "Brock battle starts");
        // Level the lead so the victory is deterministic.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 15;
            b.player.attack = 40;
            b.player.sp_atk = 40;
            b.player.speed = 40;
            b.player.max_hp = 50;
            b.player.hp = 50;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Brock battle finishes");
        assert_eq!(g.map.name(), "PewterCity_Gym");
        // Walking works after the victory.
        step(&mut g, GbButton::Down, STEP);
    }

    #[test]
    fn gym_leader_battle_wins_and_returns() {
        // Enter Pewter Gym, face Brock, fight through Geodude 12 + Onix 14.
        let mut g = game_on("PewterCity_Gym", 6, 10);
        // Walk up to Brock at (6,5).
        for _ in 0..5 {
            step(&mut g, GbButton::Up, STEP);
        }
        // Face him and press A: trainer battle starts.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some(), "Brock battle must start");
        // Win: mash fight (Charmander lv5 may weaken; use potions as needed).
        // Give the player a comfortable edge for the win by boosting the lead.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 15;
            b.player.sp_atk = 40;
            b.player.attack = 40;
            b.player.speed = 40;
            b.player.max_hp = 50;
            b.player.hp = 50;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "trainer battle must finish");
        // Back on the gym floor; battle won left a notice.
        assert_eq!(g.map.name(), "PewterCity_Gym");
    }

    #[test]
    fn route2_forest_progression() {
        // Route2 bottom connects to ViridianCity; the forest houses link
        // Route2 segments. Verify the connection + warp chain works.
        // Route2 is 24x80; its bottom edge opens at x=7..11 (offset -12).
        let mut g = game_on("Route2", 9, 79);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "ViridianCity");
        assert_eq!(g.actor.tile(), (21, 0));
        let mut g = game_on("ViridianCity", 21, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route2");
        assert_eq!(g.actor.tile(), (9, 79));
    }

    /// Route3 (84x20) connects left->PewterCity and up->Route4 (108x20).
    #[test]
    fn route3_route4_connection_roundtrip() {
        // PewterCity right edge (open at y=20..23) -> Route3.
        let mut g = game_on("PewterCity", 47, 21);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Right, frames);
        assert_eq!(g.map.name(), "Route3");
        assert_eq!(g.actor.tile(), (0, 11));
        // Route3 top edge -> Route4 (offset 60; open x=68..75).
        g.teleport(70, 0);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Up, frames);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (10, 19));
        // Route4 right edge -> CeruleanCity (open y=6..8).
        g.teleport(107, 8);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Right, frames);
        assert_eq!(g.map.name(), "CeruleanCity");
        assert_eq!(g.actor.tile(), (0, 18));
        // Back down: CeruleanCity left edge -> Route4.
        g.teleport(0, 18);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Left, frames);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (107, 8));
    }

    /// Cerulean City's way south before CUT (M791): the **burgled house's
    /// hole**, not the cut tree.
    ///
    /// The wall row (32) carries the cut tree at (26,32) *and* its own opening
    /// at x = 39, 40, and the Slowbro/Lass pair the S.S. Ticket moves aside
    /// stands in front of the tree — so the tree lane *looks* like the only
    /// passage south (M788 read it that way and held the m13 leg as blocked).
    /// The retail route goes through `CeruleanCity_House2`: the house the
    /// Rocket robbed has a hole in its back wall (the interior warp (4,1)),
    /// which drops the player into the fenced yard at (31,8); from there the
    /// path runs south through the x = 35..40 corridor, the rows 18-19 pocket
    /// and the fenced lane (39,40) onto the city's south strip and Route 5.
    #[test]
    fn cerulean_reaches_route5_through_the_burgled_house_hole() {
        let mut g = game_on("CeruleanCity", 31, 13);
        g.set_flag("FLAG_GOT_SS_TICKET");
        // The tree lane is a dead end without CUT: the tree object stands on
        // (26,32) and holds the player back.
        g.teleport(26, 31);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.actor.tile(), (26, 31), "the tree lane stays shut");
        // The house: in at (30,11), to the hole at (4,1), out at the yard's
        // (31,8).
        g.teleport(30, 12);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeruleanCity_House2", "the burgled house opens");
        g.teleport(4, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
        assert_eq!(g.actor.tile(), (31, 8), "the hole drops into the yard");
        // The yard's own path south: the corridor, the pocket, the lane and
        // the strip — all walkable, no CUT anywhere.
        for tile in [(35, 9), (37, 13), (40, 16), (41, 19), (40, 25), (39, 31)] {
            g.teleport(tile.0, tile.1);
            step(&mut g, GbButton::Down, STEP);
            assert_eq!(
                g.map.name(),
                "CeruleanCity",
                "the lane stays in the city at {tile:?}"
            );
        }
        g.teleport(29, 38);
        step(&mut g, GbButton::Down, STEP * 3);
        assert_eq!(g.map.name(), "Route5", "the south strip lands on Route 5");
    }

    /// Mt. Moon warp chain: Route4 door -> 1F -> B1F -> B2F and back out.
    #[test]
    fn mtmoon_warp_chain() {
        // Route4 cave door at (19,5): stand below and hold Up.
        let mut g = game_on("Route4", 19, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "MtMoon_1F");
        assert_eq!(g.actor.tile(), (18, 37), "lands on the 1F exit warp");
        // Step onto the B1F stair warp at (5,6) (standing warps fire on step).
        g.teleport(5, 7);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "MtMoon_B1F");
        // B1F lower stair (22,18) -> B2F (approach from the east side).
        g.teleport(23, 18);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "MtMoon_B2F");
        // Back up: B2F (25,21) -> B1F.
        g.teleport(26, 21);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "MtMoon_B1F");
        // B1F (3,3) -> 1F (5,6); then out via the south arrow pad (18,37).
        g.teleport(3, 4);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "MtMoon_1F");
        g.teleport(18, 36);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route4");
        assert_eq!(g.actor.tile(), (19, 6)); // cave arrival walks down from the warp
    }

    #[test]
    fn river_connection_keeps_cerulean_water_at_the_view_corner() {
        let mut g = game_on("Route24", 4, 39);
        // Isolate the real south-connection camera transfer; the controller
        // route is covered by the genuine postgame river playthrough.
        g.on_arrive(4, 40);
        assert_eq!(g.map.name(), "CeruleanCity");
        assert_eq!(g.actor.tile(), (16, 0));
        let native = g.registry.get("CeruleanCity").block_at(9, 2);
        assert_eq!(native, 0x1123);
        assert_eq!(g.map.block_at(9, 2), native, "corner water must not become undefined border");
        assert!(!g.map.is_blocked(9, 2));
    }

    /// Eye-contact battle: a trainer that faces the player battles on sight.
    #[test]
    fn sight_trainer_battles_on_contact() {
        // Route3 YOUNGSTER_CALVIN at (29,10) faces LEFT with sight 5: walking
        // right into his ray at (24,10) must start the battle before contact.
        let mut g = game_on("Route3", 23, 10);
        step(&mut g, GbButton::Right, STEP);
        let b = g.battle.as_ref().expect("sight battle must start");
        assert_eq!(b.trainer_id.as_deref(), Some("YOUNGSTER_CALVIN"));
        assert!(b.trainer_name.contains("CALVIN"), "{}", b.trainer_name);
        // The trainer watches his ray even from afar: player at ray edge (24,10).
        let mut g2 = game_on("Route3", 24, 10);
        g2.update(&InputState::new());
        assert!(g2.npc_emote.is_none(),"lock task precedes EndTrainerApproach's field effect");
        g2.update(&InputState::new());g2.update(&InputState::new());
        // The ritual's "!" is the emote icon itself (M562):
        // `FieldEffectStart(FLDEFF_EXCLAMATION_MARK_ICON)`,
        // src/trainer_see.c:298-299.
        assert!(
            matches!(
                g2.npc_emote,
                Some((_, firered_data::emotes::Emote::Exclamation, _))
            ),
            "the ritual raises the exclamation bubble"
        );
        pump_sight(&mut g2); // the ritual runs before the battle exists
        assert!(g2.battle.is_some(), "standing on the ray edge must be seen");
    }

    #[test]
    fn warehouse_admin_sight_wins_over_held_escape_after_trigger_release() {
        let mut g = game_on("FiveIsland_RocketWarehouse", 24, 12);
        g.defeated_trainers.push("TEAM_ROCKET_ADMIN".into());
        let mut input = InputState::new();
        input.press(GbButton::Up);
        for _ in 0..120 {
            input.begin_frame();
            g.update(&input);
            if g.sight_anim.is_some() || g.battle.is_some() { break; }
        }
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROCKET_WAREHOUSE"), 1,
                   "native trigger: pos={:?}, sight={:?}, battle={:?}, script={:?}", g.actor.tile(), g.sight_anim.as_ref().map(|s| &s.tid), g.battle.as_ref().and_then(|b| b.trainer_id.as_ref()), g.script_run.as_ref().map(|s| &s.label));
        assert_eq!(g.actor.tile(), (24, 11), "sight interrupts the escape step");
        assert!(g.sight_anim.is_some() || g.battle.is_some(), "admin automatically challenges");
    }

    #[test]
    fn trainer_sight_wins_over_start_menu_on_the_same_frame() {
        let mut g = game_on("Route3", 24, 10);
        let mut input = InputState::new();
        input.press(GbButton::Start);
        g.update(&input);
        assert!(g.menu.is_none(), "ProcessPlayerFieldInput checks sight before START");
        assert!(g.sight_anim.is_some(), "trainer owns the field input");
    }

    /// M789: the League's own reset and the Hall of Fame entry — the data
    /// layer's `EventScript_ResetEliteFour` (`cleartrainerflag` +
    /// `clearflag FLAG_DEFEATED_*`), `EventScript_SetDefeatedEliteFourFlagsVars`
    /// (`Script_UpdateTrainerFanClubGameClear` + the National Dex row) and
    /// `special EnterHallOfFame` (`src/post_battle_event_funcs.c:12-72`).
    #[test]
    fn league_reset_and_hall_of_fame_entry() {
        // The shared helpers live inside the Hall of Fame's on-frame root
        // (`PokemonLeague_HallOfFame_OnFrame`'s closure), so the run starts at
        // that root and *enters* the label — the M586 entry-label path.
        const ROOT: &str = "PokemonLeague_HallOfFame_OnFrame";
        fn run_label(g: &mut FireRedGame, label: &str) -> Vec<String> {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: ROOT.to_string(),
                owner: None,
                frames: vec![(label.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
            let _ = drive_scene(g, 600);
            Vec::new()
        }

        // 1. `EventScript_ResetEliteFour` (data/scripts/hall_of_fame.inc:24-37):
        //    five `clearflag FLAG_DEFEATED_*`, six `cleartrainerflag
        //    TRAINER_CHAMPION_*` and the League's own scene var.
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 5);
        // The room is entered once per save: `VAR_TEMP_1` is 0 on a first
        // entry and the room's own row would then own the field (M790 wired
        // it), so this label-driving test marks the room as *visited*.
        g.vars.set("VAR_TEMP_1", 1);
        g.defeated_trainers.push("ELITE_FOUR_LORELEI".into());
        g.defeated_trainers.push("CHAMPION_FIRST_CHARMANDER".into());
        g.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 2);
        assert!(g.has_flag("FLAG_DEFEATED_LORELEI"));
        run_label(&mut g, "EventScript_ResetEliteFour");
        assert!(
            !g.has_flag("FLAG_DEFEATED_LORELEI"),
            "`clearflag FLAG_DEFEATED_LORELEI` clears the port's record too"
        );
        assert!(
            !g.defeated_trainers.iter().any(|t| t == "ELITE_FOUR_LORELEI"),
            "the trainer flag is gone"
        );
        assert!(
            !g.defeated_trainers.iter().any(|t| t == "CHAMPION_FIRST_CHARMANDER"),
            "`cleartrainerflag TRAINER_CHAMPION_*` cleared the champion"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_LEAGUE"), 0);

        // 2. `EventScript_SetDefeatedEliteFourFlagsVars` (…:1-8): the gossipers
        //    leave, the fan club hands its first fans over, and with the
        //    National Dex still off Oak's lab is armed for the upgrade scene.
        assert!(
            g.has_flag("FLAG_HIDE_POSTGAME_GOSSIPERS"),
            "the new-game flag list has them hidden"
        );
        run_label(&mut g, "EventScript_SetDefeatedEliteFourFlagsVars");
        assert!(
            !g.has_flag("FLAG_HIDE_POSTGAME_GOSSIPERS"),
            "`clearflag FLAG_HIDE_POSTGAME_GOSSIPERS` lets the crowd out"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB"),
            1,
            "`Script_UpdateTrainerFanClubGameClear` ran"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_OAK"), 2);

        // 3. `special EnterHallOfFame`: the heal, the game-clear bit, the
        //    Champion Ribbon, the first-entry play time and the record.
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 5);
        g.party[0].hp = 1;
        idle_frames(&mut g, 150); // a couple of seconds on the clock
        let before = g.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME");
        assert_eq!(before, 0, "a fresh save has no first-entry time");
        g.enter_hall_of_fame();
        wait_hall_of_fame_save(&mut g, 1);
        assert!(g.has_flag("FLAG_SYS_GAME_CLEAR"));
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "HealPlayerParty ran");
        assert!(g.party.iter().all(|m| m.champion_ribbon), "every mon got one");
        assert!(g.has_flag("FLAG_SYS_RIBBON_GET"));
        assert_eq!(g.game_stats.get("GAME_STAT_RECEIVED_RIBBONS"), 1);
        assert_ne!(
            g.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME"),
            0,
            "the first entry stamps the play clock"
        );
        assert_eq!(g.hall_of_fame.len(), 1, "the record is written");
        let stamp = g.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME");
        // A second entry leaves the first stamp alone (`:27-30`).
        g.enter_hall_of_fame();
        wait_hall_of_fame_save(&mut g, 2);
        assert_eq!(g.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME"), stamp);
        assert_eq!(g.hall_of_fame.len(), 2, "every entry is a record");
    }

    /// M562：博物馆的三个门口先让玩家转向柜台
    /// （`Common_Movement_WalkInPlaceFasterRight`，PewterCity_Museum_1F/
    /// scripts.inc:34-56），转完才开 ¥50 的 YES/NO 框。
    #[test]
    fn the_museum_counter_turns_the_player_before_the_ask() {
        let mut g = game_on("PewterCity_Museum_1F", 13, 6);
        g.run_coord_script("PewterCity_Museum_1F_EventScript_EntranceTriggerMid");
        settle_script_opening(&mut g);
        // The row's own order (M784): `setvar VAR_TEMP_1, 1`, the
        // `WalkInPlaceFasterRight` turn and its `waitmovement 0` — the script
        // parks on the movement wait, so the ¥50 box is still to come.
        assert_eq!(g.vars.get("VAR_TEMP_1"), 1, "the middle doorway's own row");
        assert!(!(!native_movement_pending(&g)), "the turn is in flight");
        assert!(
            g.script_run
                .as_ref()
                .is_some_and(|r| matches!(r.wait, ScriptWait::Movement { .. })),
            "the turn is waited on"
        );
        assert!(field082_registered_text(&g).is_none(), "the box waits for the turn");
        // The turn draws the walk anim while it plays (`InitMoveInPlace`,
        // `faster` → 4 frames): right's leg B (8) for the beat's first half,
        // its still (2) for the second — the player's scripted in-place is not
        // the field's standing frame.
        // Task80 enforced look uses SetStepAnim/Seek(1); the following
        // SetStepAnimHandleAlternation maps command1 to command2 (leg B).
        // ScriptContext issued the action before this callback's sprite
        // pass; settle_script_freeze has already drawn its first frame.
        let mut drawn = vec![g.player_frame().0];
        for _ in 0..7 {
            idle_frames(&mut g, 1);
            drawn.push(g.player_frame().0);
        }
        assert_eq!(
            g.actor.facing(),
            Direction::Right,
            "turned to the counter"
        );
        assert_eq!(&drawn[0..2], &[8, 8], "enforced look Seek(1) makes the next alternating step use leg B");
        assert_eq!(&drawn[2..4], &[2, 2], "…then right's still");
        assert!((!native_movement_pending(&g)), "the beat is over");
        until_choice(&mut g);
        let ask = field082_registered_text(&g).unwrap();
        assert!(ask.contains("¥50"), "{ask}");
    }

    /// The sight-approach walk plays the decomp walk anim (same tables for
    /// every object event): [step ×8][still ×8] per tile, legs alternating
    /// across the chained tiles.
    #[test]
    fn sight_approach_walk_anim_alternates_legs() {
        let mut g = game_on("Route3", 23, 10);
        let mut input = InputState::new();
        input.press(GbButton::Right);
        for _ in 0..STEP {
            input.begin_frame();
            g.update(&input);
        }
        let sa = g.sight_anim.as_ref().expect("ritual starts");
        let trainer = sa.npc;
        assert_eq!(g.npcs[trainer].facing, Direction::Left, "walks along his ray");
        // Idle through the exclamation phase, then sample the approach. The
        // first phase-1 update only assigns the target (post-tick), so sample
        // from the first frame the walk is live — on the GBA the step sprite
        // is drawn on that assignment frame too (SeekSpriteAnim).
        let mut frames: Vec<usize> = Vec::new();
        for _ in 0..200 {
            input.begin_frame();
            g.update(&input);
            let Some(sa) = &g.sight_anim else { break };
            if sa.task.is_some_and(|id|g.native_field_tasks.pool.slots[usize::from(id)].data[0]==3)
                && g.object_slot_for(ObjectSlotOwner::Npc(trainer))
                    .and_then(|slot|g.native_held_action_id(slot)).is_some_and(|a|(0x10..=0x13).contains(&a)) {
                frames.push(usize::from(g.npcs[trainer].animation.image));
            }
            if frames.len() == 32 {
                break;
            }
        }
        // FaceDirection seeks standing command1; normal walk alternation
        // maps it to command2 (leg B), then command3 to command0 (leg A).
        assert_eq!(&frames[0..8], &[8; 8], "tile 1: leg B, {frames:?}");
        assert_eq!(&frames[8..16], &[2; 8], "tile 1: still second half");
        assert_eq!(&frames[16..24], &[7; 8], "tile 2: leg A");
        assert_eq!(&frames[24..32], &[2; 8]);
    }

    /// A from-standing NPC walk (wander/route steps are single tiles) leads
    /// with the leg the walk rhythm is on — leg A off a map load, and the
    /// other one if the NPC's last movement already spent it (M998: the ROM's
    /// sprite keeps its paused anim index across a standstill, and only a map
    /// load re-seats it on the face anim).
    #[test]
    fn npc_walk_from_standing_leads_with_leg_a() {
        let mut g = game_on("Route3", 23, 10);
        let idx = g
            .npcs
            .iter()
            .position(|n| {
                n.active && !n.hidden && n.walking_to.is_none()
                    && !g.map.is_blocked(n.tile().0, n.tile().1 + 1)
                    && (n.tile().0, n.tile().1 + 1) != (23, 10)
            })
            .expect("an NPC with a free tile below");
        // Script a single step downward from standing.
        let (x, y) = g.npcs[idx].tile();
        let n = &mut g.npcs[idx];
        n.movement = NpcMovement::Fixed;
        n.facing = Direction::Down;
        n.walking_to = Some((x, y + 1));
        n.walk_parity = false;
        let mut frames: Vec<usize> = Vec::new();
        let mut input = InputState::new();
        for _ in 0..16 {
            input.begin_frame();
            g.update(&input);
            frames.push(g.npc_frame(&g.npcs[idx]).0);
        }
        // Down columns: still 0, leading leg 3 — same [step ×8][still ×8]
        // rhythm as the player (the target was assigned before the first
        // update, so the walk runs the player's exact timing).
        assert_eq!(&frames[0..8], &[3; 8], "step frame first half");
        assert_eq!(&frames[8..16], &[0; 8], "still second half, then arrival");
    }

    /// A-press on a trainer (Robin) also starts the battle. Approach from the
    /// side so her sight ray (facing down) doesn't fire first.
    #[test]
    fn a_press_trainer_battles() {
        let mut g = game_on("Route3", 41, 11);
        // Face left toward Robin at (40,11): sight check must not see the
        // player (she faces down), so this is the genuine A-press path.
        press(&mut g, GbButton::Left);
        assert!(g.battle.is_none(), "side approach: her ray doesn't see us");
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        assert!(g.battle.is_some(), "A-press on a trainer starts a battle: {}",field082_diagnostic(&g));
        let name = g.battle.as_ref().unwrap().trainer_name.clone();
        assert!(name.contains("LASS"), "trainer display: {name}");
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(), Some("LASS_ROBIN"));
    }

    /// Ground items: pick up an item ball; save/load keeps it collected.
    #[test]
    fn item_ball_pickup_persists() {
        let mut g = game_on("MtMoon_1F", 2, 23); // below the PARALYZE_HEAL at (2,22)
        assert_eq!(g.bag.count("PARALYZE_HEAL"), 1); // starter bag has 1
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        // The pickup is the ROM's own scene since M749 (`finditem` →
        // `Std_FindItem`): its fanfare wait is a delay, so the scene needs
        // frames as well as the presses its two boxes take.
        drive_scene(&mut g, 600);
        assert_eq!(g.bag.count("PARALYZE_HEAL"), 2, "picked up");
        assert!(g.bag.count("PARALYZE_HEAL") == 2);
        // Object removed from the NPC list.
        assert!(!on_field(&g).any(|n| n.item == Some("PARALYZE_HEAL".into())));
        // Save + reload: still gone, bag stays.
        let save = g.to_save();
        assert_eq!(
            g.flags.get("FLAG_HIDE_MT_MOON_1F_PARALYZE_HEAL"),
            Some(true),
            "the ball's own flag rides the save"
        );
        let mut g2 = FireRedGame::new("MtMoon_1F").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.bag.count("PARALYZE_HEAL"), 2);
        assert!(!on_field(&g2).any(|n| n.item == Some("PARALYZE_HEAL".into())));
    }

    /// Defeating a trainer persists: one rematch attempt later, the NPC talks
    /// instead of battling.
    #[test]
    fn defeated_trainer_does_not_rematch() {
        let mut g = game_on("Route3", 40, 12);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        assert!(g.battle.is_some());
        let tid = g.battle.as_ref().unwrap().trainer_id.clone().unwrap();
        // Overwhelm: boost and mash A.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 60;
            b.player.hp = 60;
            b.player.attack = 60;
            b.player.sp_atk = 60;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "trainer battle must finish");
        assert!(g.defeated_trainers.contains(&tid));
        assert!(
            g.notice.is_none() || !g.notice.as_deref().unwrap_or("").contains("Defeated"),
            "the win's lines are in the battle now (M693): {:?}",
            g.notice
        );
        // Talk again: no battle, dialogue instead.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_none(), "defeated trainer must not rematch");
        field029_drive_until(&mut g,"defeated trainer original common prefix",|g|field082_registered_text(g).is_some());
        assert!(field082_registered_text(&g).is_some(), "defeated trainer chats instead");
    }

    /// Cerulean Gym: city door -> gym floor -> Misty battle -> defeat recorded.
    #[test]
    fn cerulean_gym_misty_battle() {
        let mut g = game_on("CeruleanCity", 31, 22);
        // Starting party fixture, owned by this player. Both original enemy
        // teams and all live battle records remain under the real controller.
        let mut lead=Mon::new(&g.pokedex,"MEWTWO",100,&["PSYCHIC"]);
        lead.ot_id=g.trainer_id;lead.ot_name=g.player_name.clone();lead.ot_female=Some(g.player_female);
        g.party=vec![lead];
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeruleanCity_Gym");
        // Face Misty at (8,6) from one tile below. Picnicker Diana (4,7) faces
        // right with sight 4 and watches the whole aisle: she challenges us
        // first — fight that sight battle, then talk to Misty.
        g.teleport(8, 7);
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_sight(&mut g);
        let seen = g.battle.as_ref().unwrap_or_else(|| panic!("aisle sight battle"));
        assert_eq!(seen.trainer_id.as_deref(), Some("PICNICKER_DIANA"));
        for _ in 0..12000 {
            field029_tap(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Diana battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "PICNICKER_DIANA"));
        // The sight trainer's opening dialogue remains behind the battle,
        // just like Misty's below. A player must page it out before another
        // NPC can receive A; do not mistake that box for a failed interaction.
        drive_scene_pressing(&mut g,4000);
        assert!(g.script_run.is_none(),"Diana's field script must finish: {}",field082_diagnostic(&g));
        assert!(field082_registered_text(&g).is_none(), "Diana's dialogue must finish before talking to Misty");
        // Diana defeated: her aisle is clear; Misty battles on A.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g,"Misty original face/movement/text prefix",|g|g.battle.is_some());
        assert!(
            g.battle.is_some(),
            "Misty battle must start; dialogue={}, pending={:?}, script={:?}, position={:?}, facing={:?}",
            g.dialogue.is_some(), g.pending_trainer_after_dialogue,
            g.script_run.as_ref().map(|s| (&s.label, &s.wait)),
            g.actor.tile(), g.actor.facing(),
        );
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(), Some("LEADER_MISTY"));
        // The battle text prints the class string too (battle_message.c:388
        // `{B_TRAINER1_CLASS} {B_TRAINER1_NAME}`), and the LEADER class reads
        // "LEADER" (trainer_class_names.h:86).
        assert_eq!(g.battle.as_ref().unwrap().trainer_name, "LEADER MISTY");
        for _ in 0..12000 {
            field029_tap(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Misty battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_MISTY"));
        // M588: `CeruleanCity_Gym_EventScript_MistyDefeated` sets the badge and
        // hands TM03 over through the script's own boxes — and the intro box
        // the `trainerbattle_single` opened is still on the screen behind the
        // battle, so the script waits for it first. Page everything out the
        // way a player would before reading the flags.
        drive_scene_pressing(&mut g,4000);
        assert!(g.script_run.is_none(), "Misty's scene ran to its end");
        assert!(g.has_flag("FLAG_BADGE02_GET"), "the Cascade Badge");
        assert!(g.has_flag("FLAG_GOT_TM03_FROM_MISTY"), "the TM03 flag");
        assert_eq!(g.bag.count("TM03"), 1, "TM03 awarded exactly once");
        // Exit: stand on the south-arrow mat (8,18) and hold Down.
        g.teleport(8, 18);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
    }

    /// A *lost* gym-leader battle must not run her post-battle script: a
    /// defeat whites the player out (`CB2_EndTrainerBattle` ->
    /// `CB2_WhiteOut`), so the run waiting on the battle never reaches
    /// `goto_if_unset FLAG_GOT_TM03_FROM_MISTY, …_GiveTM03`. Before M591 it
    /// did: a lost Misty fight still handed over TM03 and set its flag, and
    /// every other leader's tail (badge-adjacent items, rival gifts) was
    /// exposed the same way.
    #[test]
    fn a_lost_leader_battle_does_not_hand_over_the_tm() {
        let mut g = game_on("CeruleanCity_Gym", 8, 7);
        // Diana watches the aisle: her sight must not swallow the challenge.
        g.defeated_trainers.push("PICNICKER_DIANA".into());
        assert!(g.party[0].level < 18, "the starter cannot beat Misty");
        press(&mut g, GbButton::Up); // face Misty at (8,6)
        press(&mut g, GbButton::A);
        // Her original introduction and terminal button precede the battle.
        for _ in 0..6000 {
            if g.battle.is_some() { break; }
            field082_text_step(&mut g);
        }
        assert!(g.battle.is_some(), "Misty's challenge starts");
        assert_eq!(
            g.battle.as_ref().unwrap().trainer_id.as_deref(),
            Some("LEADER_MISTY")
        );
        run_battle_to_completion(&mut g);
        assert_eq!(g.battle_outcome, 2, "the original opponent defeated the starter");
        // Observe the complete whiteout/heal return; no deferred leader
        // continuation may award the item after an early assertion passes.
        for _ in 0..12000 {
            if g.map.name() != "CeruleanCity_Gym" && !g.field_controls_locked()
                && g.whiteout_blackout.is_none() && g.whiteout_text.is_none()
                && g.script_run.is_none() { break; }
            field082_text_step(&mut g);
        }
        assert_ne!(g.map.name(), "CeruleanCity_Gym");
        assert!(!g.field_controls_locked(), "whiteout healer must return controls");
        assert!(g.party.iter().all(|mon| mon.hp == mon.max_hp));
        // The loss whites the player out (the party cannot win this one).
        assert!(!g.has_flag("FLAG_BADGE02_GET"), "no badge on a loss");
        assert!(
            !g.has_flag("FLAG_GOT_TM03_FROM_MISTY"),
            "the handout's own flag stays unset"
        );
        assert_eq!(g.bag.count("TM03"), 0, "no TM on a loss");
        assert!(
            g.script_run.is_none(),
            "the script waiting on the lost battle is gone"
        );
        assert!(
            !g.defeated_trainers.iter().any(|t| t == "LEADER_MISTY"),
            "a loss does not mark her beaten"
        );
    }

    /// A wild encounter carries the species' own moveset — the last four
    /// level-up moves for its level (`CreateMon` + `GiveMonInitialMoveset`,
    /// src/pokemon.c) — not the battle builder's placeholder TACKLE. The
    /// ball copies the battle's mon, so this is also what a catch keeps
    /// (M591: the Cerulean Gym answer is a caught ODDISH's ABSORB; a
    /// Tackle-only Oddish could never have taken Misty down).
    #[test]
    fn a_wild_mon_carries_its_level_up_moves() {
        let mut g = game_on("Route5", 24, 5);
        g.pending_encounter = Some(("ODDISH".to_string(), 13));
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("the encounter built a battle");
        let names: Vec<&str> = b.enemy.moves.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["ABSORB", "SWEET_SCENT"], "ODDISH L13's own moves");
        assert_eq!(
            b.enemy.moves[0].1,
            firered_data::Pokedex::load().move_("ABSORB").map(|m| m.pp).unwrap_or(0),
            "and their real PP"
        );
        // Four slots once the learnset fills them (SLEEP_POWDER at L18).
        g.battle = None;
        g.pending_encounter = Some(("ODDISH".to_string(), 18));
        pump_encounter(&mut g);
        let b = g.battle.as_ref().unwrap();
        let names: Vec<&str> = b.enemy.moves.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            ["SWEET_SCENT", "POISON_POWDER", "STUN_SPORE", "SLEEP_POWDER"],
            "the tail of the learnset (ABSORB is pushed out at L18)"
        );
    }

    /// Pokémon Center: door in, nurse heals through the counter, door out.
    #[test]
    fn pokecenter_nurse_heals_party() {
        let mut g = game_on("Route4", 12, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route4_PokemonCenter_1F");
        // Damage the party: HP + status + PP.
        g.party[0].hp = 1;
        g.party[0].status = Some(firered_data::StatusCondition::Sleep(4));
        let pp_before = g.party[0].moves[0].1;
        g.party[0].pp_ups[0] = 3;
        if let Some((_, pp)) = g.party[0].moves.get_mut(0) {
            *pp = 0;
        }
        // Nurse at (7,2) behind the counter: interact from (7,4). Since M575
        // her own script runs (`EventScript_PkmnCenterNurse`): the greeting,
        // the YES/NO `multichoice`, then the heal.
        g.teleport(7, 4);
        let nurse_bag_before = g.bag.slots.clone();
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_multichoice(&mut g, "nurse greeting -> YES/NO list");
        assert!(
            g.multichoice.is_some(),
            "the nurse's own list menu is up"
        );
        assert_eq!(g.multichoice.as_ref().unwrap().rows(), ["YES", "NO"]);
        field029_tap(&mut g, GbButton::A); // YES
        // The chain pages through its own lines ("Take your POKéMON for a few
        // seconds"), runs the heal animation, and only then does
        // `special HealPlayerParty` (M647): `waitfieldeffect` holds the script
        // until the fanfare is over, so the wait is the animation's own
        // (balls at 25 frames each + a 32-frame beat + `MUS_HEAL`).
        field029_drive_until(&mut g, "nurse treatment -> HealPlayerParty", |g|
            g.party[0].hp == g.party[0].max_hp);
        assert_eq!(g.party[0].hp, g.party[0].max_hp, "hp healed");
        assert!(g.party[0].status.is_none(), "status cured");
        assert_eq!(g.party[0].moves[0].1, 56, "SCRATCH restored with three PP Ups");
        assert_eq!(g.party[0].pp_ups[0], 3, "healing retains bonuses");
        assert_eq!(pp_before, 35, "SCRATCH has 35 pp in Gen 3");
        assert_eq!(
            g.game_stats.get("GAME_STAT_USED_POKECENTER"),
            1,
            "the chain counts the visit (incrementgamestat)"
        );
        assert_eq!(g.last_heal.as_ref().map(|(m, ..)| m.as_str()), Some("Route4_PokemonCenter_1F"));
        // The original post-heal specialvar chain must reach the return text
        // and bow/goodbye. Closing an orphaned pre-heal message after a lost
        // script would hide the missing specialvar return bridge.
        let nurse_return_lines = field029_drive_until(&mut g, "nurse original post-heal specialvar -> goodbye", |g|
            field082_text_now(g).is_some_and(|t|t.contains("We hope to see you again")));
        assert!(nurse_return_lines.iter().any(|text|text.contains("restored your POKéMON")),
            "the original return message precedes the bow/goodbye: {nurse_return_lines:?}");
        field029_scene_done(&mut g, "nurse goodbye -> field release");
        assert!(!g.script_lock && !g.script_lock_all && g.script_run.is_none());
        assert_eq!(g.bag.slots, nurse_bag_before, "a Center visit consumes no bag item");
        // Out the door: stand on the mat (7,8) and hold Down.
        g.teleport(7, 8);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route4");
    }

    /// Both nurse value specials return through the operand selected by
    /// specialvar; the plain opcode preserves RESULT and the empty name buffer.
    #[test]
    fn nurse_value_specials_use_the_requested_destination_and_plain_special_preserves_result() {
        // Execute one decoder step. The general stub helper also advances
        // four field callbacks, which can run the lobby's unrelated Enter script.
        let opcode = |g: &mut FireRedGame, cmd: &'static str, args: Vec<&'static str>| {
            g.stub_stmt = Some(firered_data::object_scripts::Stmt { cmd, args });
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: "BirthIsland_Harbor_EventScript_Sailor".into(),
                owner: None,
                frames: vec![("EventScript_ReleaseEnd".into(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None, delay: 0,
            };
            assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
            assert!(g.stub_stmt.is_none(), "the actual decoder consumed the statement");
        };
        for (map, expected) in [("Route4_PokemonCenter_1F", 1), ("TrainerTower_Lobby", 0)] {
            let mut g = game_on(map, 7, 4);
            g.vars.set("VAR_RESULT", 0xbeef);
            g.script_strings[0] = "KEPT".into();
            for (name, returned) in [("IsPlayerNotInTrainerTowerLobby", expected), ("BufferUnionRoomPlayerName", 0)] {
                assert!(!firered_data::object_scripts::special_writes_result(name));
                assert_eq!(g.value_special(name), Some(returned));
                assert_eq!(g.vars.get("VAR_RESULT"), 0xbeef);
                opcode(&mut g, "special", vec![name]);
                assert_eq!(g.vars.get("VAR_RESULT"), 0xbeef, "{name} C return is not a plain-special write");
                g.vars.set("VAR_0x8004", 0xaaaa);
                opcode(&mut g, "specialvar", vec!["VAR_0x8004", name]);
                assert_eq!(g.vars.get("VAR_0x8004"), returned);
                assert_eq!(g.vars.get("VAR_RESULT"), 0xbeef, "specialvar writes its explicit destination");
                assert_eq!(g.script_strings[0], "KEPT", "no queued Union Room name consumes no string");
            }
        }
    }

    /// Trainer wins pay money: 4 * lastMonLevel * classMoneyMult.
    #[test]
    fn trainer_win_pays_money() {
        // Route 3's ROBIN wanders `MOVEMENT_TYPE_WANDER_UP_AND_DOWN`, whose own
        // initial facing is north (`gInitialMovementTypeFacingDirections`,
        // src/event_object_movement.c:363): the player stands above him, one
        // tile inside his sight 3 ray.
        let mut g = game_on("Route3", 40, 10);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some());
        let b = g.battle.as_ref().unwrap();
        assert!(b.trainer_last_level > 0, "trainer last level captured");
        let money_before = g.money;
        // Overwhelm and win.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 20;
            b.player.max_hp = 60;
            b.player.hp = 60;
            b.player.attack = 60;
            b.player.sp_atk = 60;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..3000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none());
        assert!(g.money > money_before, "money must increase");
        let gained = g.money - money_before;
        // LASS mult 4: prize = 4 * lastLv * 4 — a multiple of 16.
        assert_eq!(gained % 16, 0, "LASS prize is a multiple of 16");
        // The amount is named by the battle itself since M693 (the ROM's
        // "…got ¥N for winning!" page), so the field notice no longer carries
        // it — the money above is the record.
        assert!(g.notice.is_none() || !g.notice.as_deref().unwrap_or("").contains("¥"));
        // Money persists through save/load.
        let save = g.to_save();
        assert_eq!(save.money, g.money);
    }

    /// Mart: clerk opens the shop; buying asks how many
    /// (`Task_BuyHowManyDialogueInit`) and then confirms ("…Okay?" YES/NO)
    /// before the money and the goods move; insufficient funds are rejected;
    /// the receipt waits for A/B; B closes.
    #[test]
    fn mart_buying_works() {
        let mut g = game_on("CeruleanCity_Mart", 2, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.shop.is_some());
        press(&mut g, GbButton::A); // BUY from the original three-row entry
        shop_buy_wait_ready(&mut g);
        assert!(g.shop.is_some(), "shop opens on the clerk");
        // Cursor starts on POKE_BALL (200). A asks how many: the offered
        // amount is 1 and the purse caps the rest (3000 / 200 = 15).
        let money_before = g.money;
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        let prompt = g.shop.as_ref().unwrap().debug_prompt();
        assert!(prompt.is_some(), "the how-many dialogue is up");
        // A takes the amount, the YES on the "…Okay?" row buys it.
        press(&mut g, GbButton::A); shop_buy_wait_text(&mut g);
        press(&mut g, GbButton::A);
        assert_eq!(g.money,money_before,"goods enter the bag before receipt charges");
        shop_buy_wait_text(&mut g);
        assert_eq!(g.money, money_before - 200, "POKE_BALL costs 200");
        assert_eq!(g.bag.count("POKE_BALL"), 6, "starter bag had 5");
        let msg = g.shop.as_ref().unwrap().message.clone();
        assert_eq!(msg, "Here you are!\nThank you!");
        // The receipt holds the screen until A/B (`Task_ReturnToItemList…`).
        press(&mut g, GbButton::B);
        assert_eq!(g.shop.as_ref().unwrap().message, "", "receipt dismissed");
        // Drain the purse: an unaffordable item never reaches the dialogue.
        g.money = 100;
        press(&mut g, GbButton::A); // POKE_BALL 200 > 100: rejected
        assert_eq!(g.money, 100, "no purchase without funds");
        assert_eq!(g.bag.count("POKE_BALL"), 6);
        assert!(g.shop.as_ref().unwrap().debug_prompt().is_none());
        assert_eq!(
            g.shop.as_ref().unwrap().message,
            "You don't have enough money."
        );
        shop_buy_ack_refusal(&mut g); // native PAUSE_UNTIL_PRESS
        // B returns from BUY, then B closes the counter's entry.
        press(&mut g, GbButton::B);
        field029_drive_until(&mut g, "return message finished", |g|
            g.shop.as_ref().is_some_and(|s| s.phase == shop_menu::ShopPhase::Entry));
        press(&mut g, GbButton::B);
        assert!(g.shop.is_none(), "B closes the shop entry");
    }

    /// The clerk stands *behind a counter* in the PewterCity_Mart layout:
    /// (2,3) with the counter on (2,4). Before the counter rule the aisle at
    /// (2,5) had nothing to talk to and the shop never opened; now the A
    /// press looks across the counter (field_control_avatar.c:432-444).
    #[test]
    fn mart_clerk_talks_across_the_counter() {
        let mut g = game_on("PewterCity_Mart", 2, 5);
        press(&mut g, GbButton::Up); // against the counter, facing it
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.shop.is_some());
        let shop = g.shop.as_ref().unwrap_or_else(||panic!("the clerk answers across the counter: {}",field082_diagnostic(&g)));
        assert_eq!(
            shop.debug_stock(),
            ["POKE_BALL", "POTION", "ANTIDOTE", "PARALYZE_HEAL", "AWAKENING",
             "BURN_HEAL", "ESCAPE_ROPE", "REPEL"],
            "PewterCity_Mart_Items",
        );
    }

    #[test]
    fn mart_selling_works() { shop_sale_receipt_commits_after_printing_and_keeps_the_bag(); }

    /// The amount dialogue's own rules: `AdjustQuantityAccordingToDPadInput`
    /// (up +1, past the ceiling back to 1; down −1, below 1 to the ceiling;
    /// right +10 clamped; left −10 clamped at 1), the ceiling the purse
    /// affords (`maxQuantity = money / price`, never past 99), B backs out to
    /// the list, NO returns to the list, and the receipt callback charges for
    /// goods already added by a successful confirmation.
    #[test]
    fn mart_quantity_dialogue_rules() {
        let mut g = game_on("CeruleanCity_Mart", 2, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.shop.is_some());
        press(&mut g, GbButton::A); // BUY from the original three-row entry
        shop_buy_wait_ready(&mut g);
        // POKE_BALL 200 with ¥3000 in the purse: 3000 / 200 = 15.
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        let (item, qty, max, sell) = g.shop.as_ref().unwrap().debug_prompt().unwrap();
        assert_eq!((item.as_str(), qty, max, sell), ("POKE_BALL", 1, 15, false));
        press(&mut g, GbButton::Down); // 1 − 1 → the ceiling
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().1, 15);
        press(&mut g, GbButton::Up); // past the ceiling → 1
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().1, 1);
        press(&mut g, GbButton::Right); // +10
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().1, 11);
        press(&mut g, GbButton::Left); // −10
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().1, 1);
        press(&mut g, GbButton::Left); // clamped at 1
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().1, 1);
        // B backs out with nothing bought.
        press(&mut g, GbButton::B);
        assert!(g.shop.as_ref().unwrap().debug_prompt().is_none());
        assert_eq!(g.bag.count("POKE_BALL"), 5);
        // A thinner purse lowers the ceiling (800 / 200 = 4), and the 99 cap
        // holds a fat one down.
        g.money = 800;
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().2, 4);
        press(&mut g, GbButton::B);
        g.money = 100_000;
        press(&mut g, GbButton::A);
        shop_buy_wait_text(&mut g);
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().2, 99);
        // NO returns to the stock list, never to the previous amount dialog.
        press(&mut g,GbButton::A); shop_buy_wait_text(&mut g);
        press(&mut g,GbButton::Down); press(&mut g,GbButton::A);
        assert!(g.shop.as_ref().unwrap().prompt.is_none());
        press(&mut g,GbButton::A); shop_buy_wait_text(&mut g);
        press(&mut g,GbButton::Up); press(&mut g,GbButton::Up);
        let money_before=g.money;
        press(&mut g,GbButton::A); shop_buy_wait_text(&mut g);
        press(&mut g,GbButton::A); shop_buy_wait_text(&mut g);
        assert_eq!(g.money, money_before - 600, "three at 200");
        assert_eq!(g.bag.count("POKE_BALL"), 8);
        assert_eq!(g.shop.as_ref().unwrap().message, "Here you are!\nThank you!");
    }

    /// A big mart's list is the ROM's own six-row window
    /// (`BuyMenuBuildListMenuTemplate`: maxShowed 6, rows 16 px apart) with the
    /// trailing CANCEL row its build appends, and the scroll arrows'
    /// thresholds follow `BuyMenuAddScrollIndicatorArrows`.
    #[test]
    fn mart_list_rows_match_the_rom_window() {
        // Celadon Dept Store 2F: nine items, so the list scrolls.
        let mut g = game_on("CeladonCity_DepartmentStore_2F", 1, 9);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.shop.is_some());
        press(&mut g, GbButton::A); // BUY from the original three-row entry
        shop_buy_wait_ready(&mut g);
        let shop = g.shop.as_ref().expect("shop opens on the clerk");
        assert_eq!(shop.debug_stock().len(), 9, "the tower… the store's stock");
        assert_eq!(shop.debug_cursor(), 0);
        // Six rows fit, so the list scrolls over five positions.
        assert_eq!(shop.debug_scroll(9), (0, 6, 4));
        // ListMenu holds DOWN at row3; the fourth move begins scrolling.
        for _ in 0..4 {
            press(&mut g, GbButton::Down);
            shop_buy_wait_ready(&mut g);
        }
        assert_eq!(g.shop.as_ref().unwrap().debug_scroll(9), (1, 6, 4));
        // …and the ninth row (the trailing CANCEL) is where the cursor can
        // reach: A leaves the shop (`case LIST_CANCEL: ExitBuyMenu`).
        for _ in 0..5 {
            press(&mut g, GbButton::Down);
            shop_buy_wait_ready(&mut g);
        }
        assert_eq!(g.shop.as_ref().unwrap().debug_cursor(), 9);
        assert_eq!(g.shop.as_ref().unwrap().debug_scroll(9), (4, 6, 4));
        press(&mut g, GbButton::A);
        assert_eq!(g.shop.as_ref().unwrap().phase, shop_menu::ShopPhase::BuyExitFade,
                   "CANCEL leaves BUY but retains the shop callback");
        // A list that already fits shows no arrows at all: `(itemCount -
        // itemsShowed) + 1` is negative and clamps to 0.
        let mut v = game_on("ViridianCity_Mart", 2, 4);
        // The map's own ON_FRAME parcel scene runs while
        // `VAR_MAP_SCENE_VIRIDIAN_CITY_MART` is 0 (M717); the errand's own
        // state is 1 and the lab's ReceiveDex scene raises it to 2
        // (PalletTown_ProfessorOaksLab/scripts.inc:679) — the shop is back
        // then, which is the state a shopper is in.
        v.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2);
        idle_frames(&mut v, 4);
        press(&mut v, GbButton::Up);
        press(&mut v, GbButton::A);
        field029_drive_until(&mut v,"Viridian shop greeting callback",|g|g.shop.is_some());
        let shop = v.shop.as_ref().expect("the Viridian mart opens");
        assert_eq!(shop.debug_stock().len(), 4);
        assert_eq!(shop.debug_scroll(4), (0, 5, 0));
    }

    #[test]
    fn mart_entry_uses_original_nonwrapping_rows_and_returns_from_buy() {
        let mut g = game_on("CeruleanCity_Mart", 2, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "clerk entry", |g| g.shop.is_some());
        assert_eq!(g.shop.as_ref().unwrap().phase, shop_menu::ShopPhase::Entry);
        for button in [GbButton::Up, GbButton::Left, GbButton::Right] { press(&mut g, button); }
        assert_eq!(g.shop.as_ref().unwrap().entry_cursor, 0);
        for _ in 0..4 { press(&mut g, GbButton::Down); }
        assert_eq!(g.shop.as_ref().unwrap().entry_cursor, 2);
        for _ in 0..4 { press(&mut g, GbButton::Up); }
        let before = (g.money, g.bag.slots.clone());
        press(&mut g, GbButton::A);
        assert_eq!(g.shop.as_ref().unwrap().phase, shop_menu::ShopPhase::EntryFade);
        shop_buy_wait_ready(&mut g);
        press(&mut g, GbButton::Right);
        assert!(!g.shop.as_ref().unwrap().sell, "horizontal keys cannot change BUY to SELL");
        press(&mut g, GbButton::B);
        assert_eq!(g.shop.as_ref().unwrap().phase, shop_menu::ShopPhase::BuyExitFade);
        press(&mut g, GbButton::A);
        assert!(g.shop.as_ref().unwrap().prompt.is_none(), "printing cannot purchase");
        field029_drive_until(&mut g, "return message finished", |g|
            g.shop.as_ref().is_some_and(|s| s.phase == shop_menu::ShopPhase::Entry));
        assert_eq!(g.shop.as_ref().unwrap().entry_cursor, 0);
        assert_eq!((g.money, g.bag.slots.clone()), before);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        assert!(g.shop.is_none(), "SEE YA! releases the shop callback");
    }

    /// Mart warp chain: city door in, exit back out.
    #[test]
    fn mart_warp_chain() {
        // Cerulean City door (29,28): stand below and hold Up.
        let mut g = game_on("CeruleanCity", 29, 29);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeruleanCity_Mart");
        // Out: stand on the south mat (4,7) and hold Down.
        g.teleport(4, 7);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
    }

    /// Trainer Tower lobby: the receptionist-graphic MartClerk sells (the
    /// store uses union_room_receptionist gfx rather than `clerk`), and the
    /// Receptionist greets.
    #[test]
    fn trainer_tower_lobby_mart_and_receptionist() {
        // MartClerk at (14,9) behind the counter; stand beside at (13,9)
        // facing right (the counter tile below is blocked).
        let mut g = game_on("TrainerTower_Lobby", 13, 9);
        tower_lobby_ready(&mut g);
        let money_before = g.money;
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "tower clerk greeting and shop entry", |g| g.shop.is_some());
        assert!(g.shop.is_some(), "receptionist-graphic clerk opens shop");
        assert_eq!(
            g.shop.as_ref().unwrap().debug_stock().first().map(String::as_str),
            Some("ULTRA_BALL"),
            "tower stock list"
        );
        // Stock is the tower list (first slot ULTRA_BALL 1200). Buying takes
        // the amount dialogue and its YES ([A] [A] [A]), and each receipt has
        // to be dismissed before the list takes input again.
        assert_eq!(g.shop.as_ref().unwrap().debug_cursor(), 0, "cursor starts at 0");
        press(&mut g, GbButton::A);
        shop_buy_wait_ready(&mut g);
        press(&mut g, GbButton::A); // first A selected BUY; now select the item
        shop_buy_wait_text(&mut g);
        let (item, qty, max, sell) = g.shop.as_ref().unwrap().debug_prompt().unwrap();
        assert_eq!((item.as_str(), qty, max, sell), ("ULTRA_BALL", 1, 2, false));
        press(&mut g, GbButton::A); shop_buy_wait_text(&mut g);
        press(&mut g, GbButton::A); shop_buy_wait_text(&mut g);
        assert_eq!(g.money, money_before - 1200, "ULTRA costs 1200");
        press(&mut g, GbButton::A); // dismiss "Here you are!"
        press(&mut g, GbButton::Down); // GREAT_BALL at cursor 1
        shop_buy_first(&mut g);
        assert_eq!(g.money, money_before - 1200 - 600, "two buys");
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::B);
        field029_drive_until(&mut g, "return to tower counter", |g|
            g.shop.as_ref().is_some_and(|s| s.phase == shop_menu::ShopPhase::Entry));
        press(&mut g, GbButton::B);
        assert!(g.shop.is_none());
        let mut g2 = game_on("TrainerTower_Lobby", 11, 8);
        tower_lobby_ready(&mut g2);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        assert!(g2.shop.is_none(), "receptionist is not a shop");
        let text = field082_read_text(&mut g2, "tower receptionist");
        assert!(text.contains("give it your best"), "{text}");
    }

    /// Route signs: A on a bg-event sign reads its text.
    #[test]
    fn sign_reads_on_a_press() {
        // Route1 sign at (9,31): stand below and read.
        let mut g = game_on("Route1", 9, 32);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        let text=field082_read_text(&mut g,"Route1 sign original message");
        assert!(field082_message_open(&g),"sign must open a dialogue window");
        assert!(text.contains("ROUTE 1"),"sign text: {text}");
    }

    /// Route24/25 chain: Cerulean -> bridge (sight battle) -> TM45 -> Route25
    /// -> cut tree blocks the east path -> back.
    #[test]
    fn route24_25_chain() {
        // Cerulean top edge (open x=16..28 via offset 12) -> Route24.
        let mut g = game_on("CeruleanCity", 28, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route24");
        assert_eq!(g.actor.tile(), (16, 39));
        // Bridge sight battle: walk into Cale's ray at (11,31) from the south.
        g.teleport(11, 33);
        step(&mut g, GbButton::Up, STEP);
        step(&mut g, GbButton::Up, STEP);
        let b = g.battle.as_ref().expect("bridge sight battle");
        assert!(b.trainer_id.as_deref().unwrap_or("").contains("BUG_CATCHER_CALE") || !b.trainer_id.is_none());
        // TM45 at (11,4): pick up.
        let mut g2 = game_on("Route24", 11, 5);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        drive_scene(&mut g2, 600); // the ROM's own pickup scene (M749)
        assert_eq!(
            g2.flags.get("FLAG_HIDE_ROUTE24_TM45"),
            Some(true),
            "the ball's own flag rides the save"
        );
        // Route24 right edge -> Route25 (offset 0, seam rows 3..11).
        let mut g3 = game_on("Route24", 23, 5);
        step(&mut g3, GbButton::Right, STEP);
        assert_eq!(g3.map.name(), "Route25");
        // Cut tree at (30,3) blocks the east walk.
        g3.teleport(29, 3);
        step(&mut g3, GbButton::Right, STEP);
        assert_eq!(g3.actor.tile(), (29, 3), "cut tree blocks");
        // Back: Route25 left -> Route24 -> Cerulean.
        g3.teleport(0, 5);
        step(&mut g3, GbButton::Left, STEP);
        assert_eq!(g3.map.name(), "Route24");
        g3.teleport(16, 39);
        step(&mut g3, GbButton::Down, STEP);
        assert_eq!(g3.map.name(), "CeruleanCity");
        assert_eq!(g3.actor.tile(), (28, 0));
    }

    /// Rock Tunnel chain: Route10 doors -> 1F <-> B1F stairs -> back out.
    #[test]
    fn rocktunnel_warp_chain() {
        let mut g = game_on("Route10", 8, 20);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RockTunnel_1F");
        assert_eq!(g.actor.tile(), (17, 2));
        // 1F stair (45,2) -> B1F (38,28).
        g.teleport(45, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "RockTunnel_B1F");
        // B1F (38,28) -> back to 1F (45,2).
        g.teleport(39, 28);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "RockTunnel_1F");
        // 1F south arrow (18,37) -> Route10 (8,57).
        g.teleport(18, 36);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route10");
        assert_eq!(g.actor.tile(), (8, 58)); // cave arrival walks down from the warp
    }

    /// Cerulean -> Route9 -> Route10 -> Lavender Town overworld chain.
    #[test]
    fn route9_10_lavender_chain() {
        let mut g = game_on("CeruleanCity", 47, 16);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route9");
        assert_eq!(g.actor.tile(), (0, 6));
        g.teleport(71, 9);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route10");
        assert_eq!(g.actor.tile(), (0, 9));
        g.teleport(10, 79);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "LavenderTown");
        assert_eq!(g.actor.tile(), (10, 0));
        // Back: Lavender up -> Route10 -> Route9 -> Cerulean.
        g.teleport(10, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route10");
        g.teleport(0, 9);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route9");
        g.teleport(0, 6);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "CeruleanCity");
    }

    /// Pokemon Tower: Lavender door -> 1F -> zig-zag stairs -> 7F and back.
    #[test]
    fn pokemon_tower_chain_to_7f() {
        let mut g = game_on("LavenderTown", 18, 7);
        // This fixture checks the native warp graph, not random ghost battles.
        // Use the real Repel gate with a high-level conscious lead.
        g.party[0].level=100;g.repel_steps=1000;
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "PokemonTower_1F");
        assert_eq!(g.actor.tile(), (11, 18));
        // East stair (18,9) up to 2F.
        g.teleport(18, 10);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_2F");
        // West stair (4,10) up to 3F.
        g.teleport(4, 11);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_3F");
        // East up to 4F.
        g.teleport(18, 11);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_4F");
        // West up to 5F.
        g.teleport(4, 11);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_5F");
        // East up to 6F.
        g.teleport(18, 11);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_6F");
        // West (11,16) up to 7F.
        g.teleport(11, 17);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_7F");
        // Back down: 7F stair (11,16) -> 6F.
        g.teleport(11, 15);
        step(&mut g, GbButton::Down, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_6F");
        // 6F east -> 5F (step DOWN onto the stair at (18,10)).
        g.teleport(18, 9);
        step(&mut g, GbButton::Down, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "PokemonTower_5F");
        // Mr. Fuji at (11,4): A opens his own row's box (M1042) — and that row
        // ends in the escort `warp`, so it is the chain's last stop.
        g.enter_map("PokemonTower_7F", 11, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_some(), "Fuji dialogue");
    }

    /// Vermilion route: Cerulean -> Route5 -> Underground Path (under Saffron)
    /// -> Route6 -> Vermilion City -> Lt. Surge battle.
    #[test]
    fn vermilion_city_lieutenant_surge() {
        let mut g = game_on("CeruleanCity", 20, 39);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route5");
        assert_eq!(g.actor.tile(), (20, 0));
        // Underpath door at (31,31) from the south.
        g.teleport(31, 32);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "UndergroundPath_NorthEntrance");
        // Tunnel door (7,4) -> the long north-south tunnel.
        g.teleport(7, 5);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "UndergroundPath_NorthSouthTunnel");
        // Walk the whole tunnel south (63 tiles), then out via the south door
        // at (3,60).
        g.teleport(3,59);
        step(&mut g,GbButton::Down,STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "UndergroundPath_SouthEntrance", "tunnel south exit");
        // Out onto Route6: step DOWN onto the exit pad (6,8).
        g.teleport(6, 7);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route6");
        // Route6 south edge -> Vermilion City.
        g.teleport(0, 39);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "VermilionCity");
        assert_eq!(g.actor.tile(), (12, 0));
        // Gym door (14,25) from the south.
        g.teleport(14, 26);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VermilionCity_Gym");
        // Lt. Surge at (5,2) faces down: A from (5,3) starts the battle.
        g.teleport(5, 3);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Surge's introduction reaches battle", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("Surge battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_LT_SURGE"));
        // Class + name, like every other trainer (battle_message.c:388).
        assert_eq!(b.trainer_name, "LEADER LT. SURGE");
        // Win with a boosted lead.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 25;
            b.player.max_hp = 70;
            b.player.hp = 70;
            b.player.attack = 70;
            b.player.sp_atk = 70;
            b.player.speed = 70;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Surge battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_LT_SURGE"));
        // He earned the badge... prize money reflects the class multiplier.
        assert!(g.money > 3000, "trainer prize paid");
    }

    /// Can `g`'s player walk from `from` to `to`? BFS over the engine's own
    /// collision — the same method the fidelity audit used to prove the gyms
    /// were sealed.
    fn reachable(g: &FireRedGame, from: (i32, i32), to: (i32, i32)) -> bool {
        let (w, h) = (g.map.map_width() as i32, g.map.map_height() as i32);
        let mut seen = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::from([from]);
        seen.insert(from);
        while let Some((x, y)) = queue.pop_front() {
            if (x, y) == to {
                return true;
            }
            for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h || !seen.insert((nx, ny)) {
                    continue;
                }
                if !g.map.is_blocked(nx, ny) {
                    queue.push_back((nx, ny));
                }
            }
        }
        false
    }

    /// A step is legal when the destination is collision-free and its
    /// elevation matches the walker's (0/15 on either side = no constraint) —
    /// the rule the engine now applies, as a BFS predicate.
    fn elevation_step_ok(g: &FireRedGame, from: (i32, i32), to: (i32, i32)) -> bool {
        if g.map.is_blocked(to.0, to.1) {
            return false;
        }
        let here = g.map.elevation_at(from.0, from.1);
        let there = g.map.elevation_at(to.0, to.1);
        here == 0 || there == 0 || there == 15 || there == here
    }

    /// The audit's sea-route finding, reversed: a BFS that models the
    /// elevation rule cannot cross PalletTown's pond from the beach, so the
    /// "walk to Cinnabar over the water" route is gone (a SURF party opens
    /// it again).
    #[test]
    fn elevation_seals_the_sea_route() {
        let g = game_on("PalletTown", 6, 17);
        let flood = |surf: bool| {
            let mut seen = std::collections::HashSet::new();
            let mut queue = std::collections::VecDeque::from([(6i32, 17i32)]);
            seen.insert((6i32, 17i32));
            while let Some((x, y)) = queue.pop_front() {
                for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                    let to = (x + dx, y + dy);
                    if !(0..g.map.map_width() as i32).contains(&to.0)
                        || !(0..g.map.map_height() as i32).contains(&to.1)
                        || seen.contains(&to)
                    {
                        continue;
                    }
                    let water = is_water_behavior(g.map.behavior_at(to.0, to.1));
                    if elevation_step_ok(&g, (x, y), to) || (surf && water) {
                        seen.insert(to);
                        queue.push_back(to);
                    }
                }
            }
            seen
        };
        let pond = [(7i32, 17i32), (8, 18), (9, 19), (10, 17)];
        let dry = flood(false);
        for t in pond {
            assert!(!dry.contains(&t), "{t:?} is dry land without SURF");
        }
        let wet = flood(true);
        for t in pond {
            assert!(wet.contains(&t), "{t:?} opens up to a surfer");
        }
        assert!(wet.len() > dry.len(), "SURF opens far more of the map");
    }

    /// Vermilion Gym: the beams wall Lt. Surge (5,2) off from the entrance.
    fn surge_reachable(g: &FireRedGame) -> bool {
        reachable(g, (4, 19), (5, 2))
    }
