
    /// `{FONT …}` switches the glyph set mid-text (`subStruct->glyphId`,
    /// src/text.c:702-705): the dialogue opens on FONT_NORMAL and the small
    /// set is the one that really differs (8px cells, no letter spacing), so
    /// `{FONT_SMALL}` shrinks what follows and `{RESET_FONT}` brings the big
    /// set back (`src/text.c:706-707`).
    #[test]
    fn the_font_code_switches_the_glyph_set() {
        let g = game_on("PalletTown", 8, 9);
        // The ink the box ends at, in window x: the last inked column.
        let rightmost = |text: &str| -> i32 {
            let mut d = Dialogue::new(text);
            for _ in 0..80 {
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
        let big = rightmost("WELCOME");
        let small = rightmost("{FONT_SMALL}WELCOME");
        // FONT_SMALL's cells are one pixel narrower per glyph than the latin
        // set's (8-px cells, no letter spacing — and the field box adds none
        // either: `RenderText` only adds letterSpacing for Japanese text).
        assert!(
            small < big - 4,
            "the small set is narrower: {small} vs {big}"
        );
        // `{RESET_FONT}` puts the printer's own font back.
        let back = rightmost("{FONT_SMALL}WE{RESET_FONT}LCOME");
        assert!(back > small, "the reset widens it again: {back} vs {small}");
    }

    /// The badge text's fanfare, end to end: a box whose text carries
    /// `{PAUSE_MUSIC}{PLAY_BGM}{MUS_OBTAIN_BADGE}` fires the song on the game's
    /// own sound bus while it prints (src/text.c:721-728; the Pewter Gym line
    /// spells exactly this after "from BROCK!", data/maps/PewterCity_Gym/text.inc:26-27).
    #[test]
    fn the_badge_text_fires_its_fanfare() {
        let mut g = game_on("PewterCity_Gym", 20, 20);
        // The gym's music is what `{PAUSE_MUSIC}` stops (`m4aMPlayStop`).
        g.sfx.bgm(firered_data::sfx::MUS_PALLET);
        g.dialogue = Some(Dialogue::new(
            "{PLAYER} received the BOULDERBADGE\\nfrom BROCK!{PAUSE_MUSIC}{PLAY_BGM}\
{MUS_OBTAIN_BADGE}{PAUSE 0xFE}{PAUSE 0x56}{RESUME_MUSIC}",
        ));
        press(&mut g, GbButton::A); // print the page: the codes run with it
        let fired: Vec<&str> = g.sfx.recent().iter().map(|e| e.name.as_ref()).collect();
        assert!(
            fired.contains(&"MUS_OBTAIN_BADGE"),
            "the badge fanfare comes off the text: {fired:?}"
        );
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.pause > 0),
            "and `{{PAUSE 0xFE}}` holds the printer afterwards"
        );
        // `{PAUSE_MUSIC}` rides the same page and stops the BGM player where
        // it is (src/text.c:751-753). The `{RESUME_MUSIC}` that follows the
        // fanfare is a no-op here — and in the ROM too: `PlayBGM` already put
        // the fanfare on that same player, so `m4aMPlayContinue` has nothing
        // stopped to carry on.
        let sources: Vec<&str> = g.sfx.recent().iter().map(|e| e.source.name()).collect();
        assert!(sources.contains(&"bgm-pause"), "the music stops: {sources:?}");
        assert!(!g.sfx.music_paused(), "and the fanfare took the player over");
    }

    /// M551: an NPC's line takes its sprite's colour — the English release's
    /// stand-in for the Japanese gender fonts (`GetDialogBoxFontId` ->
    /// `AddTextPrinterDiffStyle`, menu_helpers.c:237-243, new_menu_helpers.c:422-437).
    /// Pallet Town's sign lady is `OBJ_EVENT_GFX_WOMAN_1` (female -> RED); the
    /// sign she stands by is neutral (DARK_GRAY).
    #[test]
    fn an_npc_speaks_in_its_sprites_colour() {
        let mut g = game_on("PalletTown", 3, 11);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_some(), "the sign lady talks");
        assert_eq!(
            g.speaker_color,
            firered_data::SpeakerColor::Female,
            "WOMAN_1 is a female sprite"
        );
        field029_wait_until(&mut g,"female native ink reaches the actual window",|g|
            field082_window_pixels(g).contains(&[231,8,8]));
        let pixels=field082_window_pixels(&g);
        field082_capture_color(&mut g,"female");
        assert!(
            pixels.iter().any(|p| *p == [231, 8, 8]),
            "her line prints in TEXT_COLOR_RED"
        );
        assert!(
            !pixels.iter().any(|p| *p == [99, 99, 99]),
            "and not in the neutral grey"
        );
        // Finish her actual text, movement and second message through inputs.
        let _=drive_scene(&mut g,600);
        assert!(g.script_run.is_none()&&!g.field_controls_locked(),"the original sign-lady scene releases");
        // The next interaction re-decides it (`ResetContextNpcTextColor`):
        // facing nothing at all leaves the context neutral.
        press(&mut g, GbButton::Down);
        field029_wait_until(&mut g,"finish actual turn/step before the next interaction",|g|
            !g.actor.is_moving()&&g.turn_beat==0&&!g.has_active_movements()&&!g.field_controls_locked());
        assert_eq!(g.speaker_color,firered_data::SpeakerColor::Female,"no new interaction yet");
        press(&mut g, GbButton::A);
        assert_eq!(
            g.speaker_color,
            firered_data::SpeakerColor::Neutral,
            "an interaction with no speaker is neutral"
        );
    }

    /// M859: `textcolor` — the colour a script asks for wins over the
    /// speaker's own sprite (`ContextNpcGetTextColor`'s first branch,
    /// src/field_specials.c:1551-1554). Pallet Town's Oak intercept names MALE
    /// right before its box (`…_EventScript_OakTrigger`, scripts.inc:201); the
    /// port used to drop the command and drew the line in the neutral grey.
    #[test]
    fn a_script_names_the_colour_its_boxes_print_in() {
        let mut g = game_on("PalletTown", 12, 3);
        assert!(g.start_script("PalletTown_EventScript_OakTriggerLeft", None));
        settle_script_opening(&mut g);
        // The script's own `delay 30` runs between the command and the box.
        for _ in 0..120 {
            if g.dialogue.is_some() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(field082_registered_text(&g).is_some(), "the intercept's box is up");
        assert_eq!(
            g.speaker_color,
            firered_data::SpeakerColor::Male,
            "`textcolor NPC_TEXT_COLOR_MALE` is the box's colour"
        );
        field029_wait_until(&mut g,"male native ink reaches the actual window",|g|
            field082_window_pixels(g).contains(&[49,82,206]));
        let pixels=field082_window_pixels(&g);
        field082_capture_color(&mut g,"male");
        assert!(
            pixels.iter().any(|p| *p == [49, 82, 206]),
            "MALE prints in TEXT_COLOR_BLUE"
        );
        assert!(
            !pixels.iter().any(|p| *p == [99, 99, 99]),
            "and not in the neutral grey"
        );
        // The next interaction drops it again (`ResetContextNpcTextColor`,
        // field_specials.c:1542-1546).
        field082_finish(&mut g, "Oak intercept must release before the next physical interaction");
        // The next actual CB1 starts the lab's OnFrame, rather than accepting
        // a second interaction between the two original scene owners.
        idle_frames(&mut g, 1);
        field082_finish(&mut g, "the lab's original ChooseStarterScene must also release");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"), 2);
        // Face the empty aisle, away from Oak and the rival. A turn or an
        // already-moving step completes through ordinary callbacks only.
        press(&mut g, GbButton::Down);
        field029_wait_until(&mut g, "face empty aisle before the fresh interaction", |g|
            !g.actor.is_moving() && g.turn_beat == 0 && !g.has_active_movements()
                && !g.field_controls_locked() && g.script_run.is_none());
        assert_eq!(g.speaker_color, firered_data::SpeakerColor::Male,
            "the scene's explicit colour survives until the actual next A interaction");
        press(&mut g, GbButton::A);
        assert_eq!(
            g.speaker_color,
            firered_data::SpeakerColor::Neutral,
            "a fresh interaction decides the colour anew: map={} tile={:?} facing={:?} active={} turn={} state={}",
            g.map.name(), g.actor.tile(), g.actor.facing(), g.has_active_movements(), g.turn_beat, field082_diagnostic(&g)
        );
    }

    // These story courses use the ordinary Game callback, including real
    // release frames. They never tick a script/task/printer directly.
    // Test-only observation migration. Runtime progress below is exclusively
    // Game.update with real fresh/release channels; no printer/task/VM tick,
    // fake Dialogue, manual VBlank, state setter or synthetic completion.
    // Render the same uploaded native field window used by Game.draw.
    // No Dialogue reconstruction, printer tick or manual VBlank publication.
    fn field082_window_pixels(g:&FireRedGame)->Vec<[u8;3]> {
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw_native_field_message(&mut fb);
        let mut out=Vec::new();
        for y in 120..152 {for x in 16..224 {
            let i=(y*240+x)*4;out.push([fb.data[i],fb.data[i+1],fb.data[i+2]]);
        }}out
    }
    fn field082_capture_color(g:&mut FireRedGame,name:&str) {
        if let Ok(folder)=std::env::var("FRLG_FIELD_COLOR_CAPTURE_DIR") {
            let folder=std::path::PathBuf::from(folder);std::fs::create_dir_all(&folder).unwrap();
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            g.draw(&mut fb);let path=folder.join(format!("{name}.png"));fb.save_png(&path).unwrap();
            println!("actual field color capture: {}",path.display());
        }
    }
    fn field082_tap(g:&mut FireRedGame,button:GbButton) {
        g.update(&InputState::new());
        let mut input=InputState::new();input.press(button);g.update(&input);
        g.update(&InputState::new());
    }
    fn field082_diagnostic(g:&FireRedGame)->serde_json::Value {
        serde_json::json!({"map":g.map.name(),"tile":g.actor.tile(),"field":g.native_field_message.debug(),
            "engine":g.script_run.as_ref().map(|r|format!("{:?}",r.engine)),
            "frames":g.script_run.as_ref().map(|r|&r.frames),"legacy_wait":g.script_run.as_ref().map(|r|format!("{:?}",r.wait)),
            "native_mode":format!("{:?}",g.native_script.primary.mode),"native_predicate":format!("{:?}",g.native_script.primary.native),
            "native_status":format!("{:?}",g.native_script.status),"error":g.native_script.error,"locked":g.script_lock,
            "legacy_dialogue":g.dialogue.as_ref().map(Dialogue::text),"result":g.vars.get("VAR_RESULT"),
            "tasks":g.native_field_tasks.pool.slots.iter().enumerate().filter(|(_,t)|t.active).map(|(id,t)|
                serde_json::json!({"id":id,"function":format!("{:?}",t.function),"data":t.data})).collect::<Vec<_>>()})
    }
    fn field082_message_open(g:&FireRedGame)->bool {
        let p=g.native_field_message.debug();
        (!p["frame_visible"].is_null()&&p["printer"]["visible"]==true)
            ||g.dialogue.is_some()
    }
    /// Decode the actual expanded raw printer input using the delivered native
    /// charmap. This replaces old Dialogue::text's full-message observation;
    /// it is NOT a claim that every glyph has already reached visible VRAM.
    pub(super) fn field082_decode(raw:&[u8])->String {
        static MAP:std::sync::OnceLock<std::collections::BTreeMap<u16,String>>=std::sync::OnceLock::new();
        let map=MAP.get_or_init(|| {
            let value:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/field_message_native/templates.json")).unwrap();
            let mut out=std::collections::BTreeMap::new();
            for (key,value) in value["charmap"].as_object().unwrap() {
                if key.chars().count()!=1{continue;}
                let bytes=value.as_array().unwrap();
                let code=if bytes.len()==1 {bytes[0].as_u64().unwrap() as u16}
                    else if bytes.len()==2&&bytes[0]==249 {0x100|bytes[1].as_u64().unwrap() as u16}else{continue;};
                // ASCII apostrophe is the old text assertion's spelling;
                // charmap's typographic alias has the identical native byte.
                out.entry(code).or_insert_with(||key.to_string());
            }out
        });
        let mut out=String::new();let mut at=0;
        while at<raw.len() {
            let byte=raw[at];at+=1;
            match byte {
                255=>break,
                254|250=>out.push('\n'),251=>out.push(' '),
                253=>panic!("unexpanded native placeholder at {}",at-1),
                252=>{
                    let code=*raw.get(at).expect("complete raw text control");at+=1;
                    let size=match code {1|2|3|5|6|8|13|14|17|18|19|20=>1,4=>3,11|16=>2,
                        7|9|10|15|21|22|23|24=>0,_=>panic!("unhandled raw field control {code:02x}")};
                    at+=size;assert!(at<=raw.len(),"complete native control parameters");
                }
                _=>{
                    let code=if byte==249 {let next=*raw.get(at).expect("complete extra glyph");at+=1;0x100|u16::from(next)}else{u16::from(byte)};
                    if let Some(s)=map.get(&code){out.push_str(s);}else{out.push_str(&format!("<glyph:{code:03x}>"));}
                }
            }
        }out
    }
    /// Complete registered CPU source, matching the old Dialogue::text
    /// observation. This never claims that glyphs or the frame have reached
    /// VBlank yet. Closed/retired script windows have no script owner.
    pub(super) fn field082_registered_text(g:&FireRedGame)->Option<String> {
        if let Some(d)=&g.dialogue{return Some(d.text());}
        let p=g.native_field_message.debug();
        if p["script_owner"].is_null(){return None;}
        let raw=p["printer"]["raw"].as_array()?.iter()
            .map(|b|b.as_u64().unwrap() as u8).collect::<Vec<_>>();
        // Dialogue::text joined the printed lines/pages with spaces.
        Some(field082_decode(&raw).replace('\n'," "))
    }
    pub(super) fn field082_text_now(g:&FireRedGame)->Option<String> {
        if let Some(d)=&g.dialogue{return Some(d.text());}
        let p=g.native_field_message.debug();
        if p["frame_visible"].is_null()||p["printer"]["visible"]!=true
            ||p["printer_runs"].as_u64().unwrap_or(0)==0{return None;}
        let bytes=p["printer"]["raw"].as_array()?.iter().map(|x|x.as_u64().unwrap() as u8).collect::<Vec<_>>();
        Some(field082_decode(&bytes))
    }
    fn field082_read_text(g:&mut FireRedGame,label:&str)->String {
        let mut recent=std::collections::VecDeque::new();
        for _ in 0..2400 {
            assert_eq!(g.native_script.error,None,"{label}: {}",field082_diagnostic(g));
            if let Some(text)=field082_text_now(g){return text;}
            if recent.len()==8{recent.pop_front();}recent.push_back(field082_diagnostic(g));
            g.update(&InputState::new());
        }panic!("{label}: no actual message publication; last={recent:?}")
    }
    /// Only acknowledge an actual raw printer paragraph/scroll/WAIT, or the
    /// native script's separate waitbuttonpress. Never auto-answer YES/NO.
    fn field082_text_step(g:&mut FireRedGame) {
        let p=g.native_field_message.debug();
        let choosing=g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo)
            ||g.dialogue.as_ref().is_some_and(|d|d.awaiting_choice());
        if choosing {g.update(&InputState::new());return;}
        let paragraph=p["printer"]["active"]==true&&matches!(p["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart"));
        let button=g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::Button)
            ||(g.script_run.as_ref().is_some_and(|r|r.engine==ScriptEngine::Native)
                &&g.native_script.primary.mode==native_script_game::Mode::Native
                &&g.native_script.primary.native==Some(native_script_game::Predicate::Button));
        let recovery=g.whiteout_text.as_ref().is_some_and(|text|text.debug()["printer"]["waiting_new_ab"]==true);
        if paragraph||button||recovery||g.dialogue.is_some(){field082_tap(g,GbButton::B);}else{g.update(&InputState::new());}
    }
    fn field082_finish(g:&mut FireRedGame,label:&str)->Vec<String> {
        let mut texts=Vec::new();let mut recent=std::collections::VecDeque::new();
        for _ in 0..12000 {
            assert_eq!(g.native_script.error,None,"{label}: {}",field082_diagnostic(g));
            if let Some(text)=field082_text_now(g){if !texts.contains(&text){texts.push(text);}}
            if g.script_run.is_none()&&g.dialogue.is_none()&&!g.script_lock
                &&g.native_field_message.debug()["frame_visible"].is_null(){return texts;}
            assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo)
                &&!g.dialogue.as_ref().is_some_and(|d|d.awaiting_choice()),"{label}: explicit answer required: {}",field082_diagnostic(g));
            if recent.len()==8{recent.pop_front();}recent.push_back(field082_diagnostic(g));field082_text_step(g);
        }panic!("{label}: field release did not occur; last={recent:?}")
    }
    pub(super) fn field082_choice_ready(g:&FireRedGame)->bool {
        let p=g.native_field_message.debug();
        (g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo&&t.data[2]>=5)
            &&p["yes_no"]["visible_shown"]==true&&p["yes_no"]["pending"]==false)
            ||g.dialogue.as_ref().is_some_and(|d|d.awaiting_choice())
    }
    fn field082_wait_choice(g:&mut FireRedGame,label:&str) {
        for _ in 0..12000 {
            assert_eq!(g.native_script.error,None,"{label}: {}",field082_diagnostic(g));
            if field082_choice_ready(g){return;}
            field082_text_step(g);
        }panic!("{label}: no actual YES/NO input-ready leaf: {}",field082_diagnostic(g))
    }
    fn field082_answer(g:&mut FireRedGame,yes:bool,label:&str)->String {
        field082_wait_choice(g,label);
        let before=field082_text_now(g);let serial=g.native_field_message.debug()["registrations"].as_u64().unwrap_or(0);
        if !yes{field082_tap(g,GbButton::Down);}
        field082_tap(g,GbButton::A);
        for _ in 0..2400 {
            assert_eq!(g.native_script.error,None,"{label}: {}",field082_diagnostic(g));
            if let Some(text)=field082_text_now(g) {
                let next_serial=g.native_field_message.debug()["registrations"].as_u64().unwrap_or(0);
                if (next_serial>serial||Some(&text)!=before.as_ref())
                    &&!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo){return text;}
            }g.update(&InputState::new());
        }panic!("{label}: selected branch did not publish: {}",field082_diagnostic(g))
    }
    fn field082_talk(g:&mut FireRedGame,_old_driver_budget:usize)->Vec<String> {
        field082_finish(g,"previous interaction must actually release before talking");
        field082_tap(g,GbButton::A);
        for _ in 0..2400 {
            assert_eq!(g.native_script.error,None,"Selphy talk: {}",field082_diagnostic(g));
            if g.script_run.is_some()||field082_message_open(g) {
                return field082_finish(g,"Selphy/Butler actual talk release");
            }
            g.update(&InputState::new());
        }panic!("physical talk produced no owner: {}",field082_diagnostic(g))
    }

    fn field029_tap(g: &mut FireRedGame, button: GbButton) {
        idle_frames(g, 1);
        let mut input = InputState::new();
        input.press(button);
        g.update(&input);
        idle_frames(g, 1);
    }

    fn field029_state(g: &FireRedGame) -> serde_json::Value {
        serde_json::json!({
            "map":g.map.name(), "tile":g.actor.tile(),
            "field":g.native_field_message.debug(), "field_fault":g.legacy_field_text.fault,
            "script":g.script_run.as_ref().map(|r| serde_json::json!({
                "label":r.label, "frames":r.frames, "wait":format!("{:?}",r.wait), "delay":r.delay
            })),
            "dialogue":g.dialogue.as_ref().map(|d| serde_json::json!({
                "text":d.text(), "page":d.page, "pages":d.pages.len(),
                "revealed":d.revealed, "page_len":d.page_len,
                "printer_done":d.printer_done(), "box_age":d.box_age,
                "turn":d.turn_pending, "scroll":d.scroll_running,
                "pause":d.pause, "wait_press":d.wait_press,
                "yes_no":d.script_yes_no.as_ref().map(|t|t.debug_state())
            })),
            "multichoice":g.multichoice.as_ref().map(|m|serde_json::json!({
                "rows":m.rows(), "cursor":m.row_cursor()
            })),
            "overlay":g.script_overlay_kind(), "result":g.vars.get("VAR_RESULT"),
            "battle":g.battle.as_ref().map(|b|(&b.enemy.species,b.enemy.level)),
            "locked":g.script_lock, "locked_all":g.script_lock_all,
            "money_box":g.money_box,
            "snorlax_hidden":g.has_flag("FLAG_HIDE_ROUTE_12_SNORLAX"),
            "snorlax_awake":g.has_flag("FLAG_WOKE_UP_ROUTE_12_SNORLAX")
        })
    }

    // A running printer gets idle frames. Only a real paragraph/scroll wait,
    // or a completed msgbox/waitbuttonpress, receives A. In particular, the
    // final glyph of `message; waitmessage; multichoice` must not receive A:
    // ScriptContext creates the priority-80 task before that CB's RunTasks,
    // so that same fresh A would immediately select its default row.
    pub(super) fn field029_text_ack_due(g: &FireRedGame) -> bool {
        if g.native_field_tasks.pool.slots.iter().any(|t|
            t.active&&t.function==crate::field_tasks::Function::FieldYesNo) {
            return false;
        }
        let p=g.native_field_message.debug();
        let native_page=p["printer"]["active"]==true
            &&matches!(p["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart"));
        let button=g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::Button)
            ||(g.script_run.as_ref().is_some_and(|r|r.engine==ScriptEngine::Native)
                &&g.native_script.primary.mode==native_script_game::Mode::Native
                &&g.native_script.primary.native==Some(native_script_game::Predicate::Button));
        let page_press = g.dialogue.as_ref().is_some_and(|d| {
            d.box_landed() && !d.turn_pending && !d.scroll_running
                && !d.scroll_start && d.scroll_settle == 0 && d.pause == 0 && d.se_wait == 0
                && (d.wait_press || d.scroll_wait().is_some()
                    || (d.finished_page() && d.page + 1 < d.pages.len())
                    || (!d.script_question && d.printer_done()
                        && g.script_run.as_ref().is_some_and(|r|
                            matches!(r.wait, ScriptWait::Box | ScriptWait::Button))))
        });
        native_page||button||page_press
    }
    pub(super) fn field029_text_step(g: &mut FireRedGame) {
        if field029_text_ack_due(g) { field029_tap(g, GbButton::A); }
        else { idle_frames(g, 1); }
    }

    fn field029_drive_until<F>(g: &mut FireRedGame, label: &str, ready: F) -> Vec<String>
    where F: Fn(&FireRedGame) -> bool {
        let mut said = Vec::new();
        let mut recent = std::collections::VecDeque::new();
        for _ in 0..12000 {
            let state = field029_state(g);
            if recent.back() != Some(&state) {
                recent.push_back(state);
                if recent.len() > 12 { recent.pop_front(); }
            }
            if let Some(text) = field082_text_now(g) {
                if said.last() != Some(&text) { said.push(text); }
            }
            if ready(g) { return said; }
            assert!(g.battle.is_none(), "{label}: unexpected battle; recent states: {recent:#?}");
            assert!(g.legacy_field_text.fault.is_none()&&g.native_script.error.is_none(),
                "{label}: actual script/printer fault; recent states: {recent:#?}");
            field029_text_step(g);
        }
        panic!("{label}: native callback did not become ready; recent states: {recent:#?}");
    }

    pub(super) fn field029_wait_until<F>(g: &mut FireRedGame, label: &str, ready: F)
    where F: Fn(&FireRedGame) -> bool {
        let mut recent = std::collections::VecDeque::new();
        for _ in 0..12000 {
            let state = field029_state(g);
            if recent.back() != Some(&state) {
                recent.push_back(state);
                if recent.len() > 12 { recent.pop_front(); }
            }
            if ready(g) { return; }
            assert!(g.battle.is_none(), "{label}: unexpected battle; recent states: {recent:#?}");
            idle_frames(g, 1);
        }
        panic!("{label}: native callback did not become ready; recent states: {recent:#?}");
    }

    fn field029_choice(g: &mut FireRedGame, label: &str) {
        field029_drive_until(g, label, field082_choice_ready);
    }

    fn field029_multichoice(g: &mut FireRedGame, label: &str) {
        field029_drive_until(g, label, |g|g.multichoice.is_some());
    }

    fn field029_text(g: &mut FireRedGame, label: &str, text: &str) {
        field029_wait_until(g, label, |g|
            field082_text_now(g).is_some_and(|t|t.contains(text)));
    }

    fn field029_scene_done(g: &mut FireRedGame, label: &str) -> Vec<String> {
        field029_drive_until(g, label, |g|g.script_run.is_none() && g.dialogue.is_none()
            && g.multichoice.is_none() && g.script_overlay.is_none()
            && !g.script_lock && !g.script_lock_all && !g.has_active_movements())
    }

    fn field029_close_box(g: &mut FireRedGame, label: &str) {
        field029_drive_until(g, label, |g|g.dialogue.is_none());
    }

    fn field029_keyboard(g: &mut FireRedGame, label: &str) {
        field029_wait_until(g, label, |g|
            g.field_naming.as_ref().and_then(|h|h.naming()).is_some_and(|n|n.input_ready()));
    }

    fn field029_open_floor_list(g: &mut FireRedGame) {
        g.actor.set_facing(Direction::Up);
        field029_tap(g, GbButton::A);
        field029_multichoice(g, "elevator pad -> original floor list on idle callback");
    }

    /// Run idle frames until a message box is up (a cutscene's own playback,
    /// M560): the movements and the steps between them take real frames.
    fn until_dialogue(g: &mut FireRedGame, budget: u32) {
        for _ in 0..budget {
            if field082_text_now(g).is_some() {
                return;
            }
            idle_frames(g, 1);
        }
        panic!("no message box appeared within {budget} frames");
    }

    /// Drive a running script scene out: presses for its boxes, idle frames
    /// for its delays (a fanfare's wait is a `delay`, not a press) — the shape
    /// the item scenes and the gift scenes take. Returns every box it saw, in
    /// order, so a test can read the scene's own lines.
    /// High-level scene input: answer a ready question, acknowledge a real
    /// paragraph/Button wait, or physically hold A to accelerate active text.
    /// A fresh acceleration edge is sent only during a real glyph delay.
    /// An inactive printer never receives A on a later menu-creation callback.
    /// Exact callback tests continue to use their own raw input courses.
    pub(super) fn scene_text_step(g: &mut FireRedGame) {
        if g.dialogue.is_some() || field082_choice_ready(g) {
            press(g, GbButton::A);
        } else if field029_text_ack_due(g) {
            field029_tap(g, GbButton::A);
        } else {
            let p=g.native_field_message.debug();
            let accelerate=p["printer"]["active"]==true && p["printer"]["state"]=="Glyph"
                && (p["printer"]["sped_up"]==true || p["printer"]["delay"].as_u64().unwrap_or(0)>0);
            if accelerate {
                let mut held=InputState::new();held.press(GbButton::A);
                // ReadKeys retains the previous physical state. This is held A,
                // not init_keys or a fresh edge manufactured on every glyph.
                g.update(&held);
            } else {idle_frames(g,1);}
        }
    }
    fn drive_scene(g: &mut FireRedGame, budget: usize) -> Vec<String> {
        let mut said: Vec<String> = Vec::new();
        for _ in 0..budget {
            if let Some(t) = field082_text_now(g) {
                if said.last() != Some(&t) {said.push(t);}
            }
            if g.script_run.is_none() && g.dialogue.is_none() {break;}
            assert!(g.legacy_field_text.fault.is_none() && g.native_script.error.is_none(),
                "scene source/runtime fault: {}",field082_diagnostic(g));
            scene_text_step(g);
        }
        said
    }

    /// The same driver also acknowledges a genuine waitbuttonpress without a
    /// visible message; it no longer invents A on unrelated idle callbacks.
    pub(super) fn drive_scene_pressing(g: &mut FireRedGame, budget: usize) -> Vec<String> {
        drive_scene(g,budget)
    }

    /// Talk to the NPC ahead and page the whole scene out (M1074): the
    /// interact press starts the script a frame or two later — `drive_scene`
    /// alone would see nothing running and return at once — and an ask
    /// (`MSGBOX_YESNO`) is answered by the same A taps, whose cursor starts on
    /// the first row (YES). Returns the boxes it read.
    fn talk_and_drive(g: &mut FireRedGame, budget: usize) -> Vec<String> {
        press(g, GbButton::A);
        for _ in 0..12 {
            if g.script_run.is_some() || g.dialogue.is_some() {
                break;
            }
            idle_frames(g, 1);
        }
        let said = drive_scene(g, budget);
        // The scene's own tail: a `waitbuttonpress` after the last box holds
        // the field with nothing on screen (`drive_scene` stops there).
        for _ in 0..600 {
            if g.script_run.is_none() && g.dialogue.is_none() {
                break;
            }
            scene_text_step(g);
        }
        said
    }

    /// Tap A until the box is gone (the port's Dialogue needs one tap to
    /// finish the reveal and one to close).
    fn close_box(g: &mut FireRedGame) {
        // Both legacy Dialogue and the original field printer can own the
        // visible message. Returning while the latter still waits for A
        // makes the next interaction acknowledge the previous message.
        close_dialogue(g);
    }

    fn until_choice(g: &mut FireRedGame) {
        // Raw original text uses actual glyph, scroll and paragraph callbacks;
        // the old accelerated Dialogue page budget cannot bound that course.
        // This reader returns only at the real visible, input-ready choice,
        // without answering it or advancing its owning script out of band.
        field082_wait_choice(g, "until_choice");
    }

    /// Press on until a `multichoice` window is up (the script's own menu, as
    /// opposed to a box's YES/NO row). Each press is followed by an idle frame:
    /// a menu the script opens in a press frame is polled the *next* frame
    /// (`RunTasks` before the script context, the ROM's own order), so pressing
    /// again immediately would answer it before a test could see it.
    fn until_multichoice(g: &mut FireRedGame) {
        field029_multichoice(g, "until_multichoice");
    }

    /// Walk the woman's opening talk to the profile picker: face her, press A,
    /// page through `Text_IdLoveToHearYourProfile`, take YES on the
    /// `multichoice` ask, and page through `Text_WhatsYourProfile` until the
    /// Easy Chat screen owns the field.
    fn talk_to_profile_woman(mut g: FireRedGame) -> FireRedGame {
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "her script took the talk");
        until_multichoice(&mut g);
        press(&mut g, GbButton::A); // YES is the first row
        idle_frames(&mut g, 1);
        for _ in 0..200 {
            if g.profile_chat.is_some() {
                break;
            }
            // `Common_ShowEasyChatScreen` fades to black first
            // (`fadescreen FADE_TO_BLACK`, M761): the picker only opens once
            // that blend lands, and the fade holds the script meanwhile.
            if g.screen_fade.is_some() {
                idle_frames(&mut g, 2);
                continue;
            }
            press(&mut g, GbButton::A);
            idle_frames(&mut g, 1);
        }
        assert!(g.profile_chat.is_some(), "the profile picker opened");
        // The press that opened the screen can already have reached it, so a
        // cursor inside a list is walked back out to the fields: B leaves a
        // list without changing anything (`SelectWordCursorAction`).
        for _ in 0..4 {
            if g.profile_chat.as_ref().unwrap().stage == crate::easy_chat::Stage::Field {
                break;
            }
            chat_press(&mut g, GbButton::B);
        }
        assert_eq!(
            g.profile_chat.as_ref().unwrap().stage,
            crate::easy_chat::Stage::Field
        );
        g
    }

    /// A, A, A on the field the cursor rests on: the group list, its word
    /// list, and the word dropped into the field.
    fn fill_profile_field(g: &mut FireRedGame) {
        for _ in 0..3 {
            chat_press(g, GbButton::A);
        }
        assert_eq!(
            g.profile_chat.as_ref().unwrap().stage,
            crate::easy_chat::Stage::Field,
            "placing a word hands the screen back"
        );
    }

    /// Can `n` (1..=15) sits at (1 + 2*((n-1) % 5), 10 + 2*((n-1)/5)): stand
    /// under it and press A, the way a player reads a trash can. Any message
    /// box still open from a previous can is dismissed first.
    fn read_trash_can(g: &mut FireRedGame, n: u8) -> Vec<String> {
        // The previous can's scene runs to its own `releaseall` (the beam
        // writes and the SE come after the box) — M760 handed the whole puzzle
        // to those scripts, so the helper drives them out.
        drive_scene_pressing(g, 400);
        let x = 1 + 2 * ((n as i32 - 1) % 5);
        let y = 10 + 2 * ((n as i32 - 1) / 5);
        g.teleport(x, y + 1);
        press(g, GbButton::Up);
        press(g, GbButton::A);
        drive_scene_pressing(g, 600)
    }

    /// Vermilion Gym trash-can puzzle (decomp SetVermilionTrashCans +
    /// EventScript_TrashCan1-15): two random neighbouring cans hide the electric
    /// locks, and the **cans' own scripts** run the whole puzzle since M760 —
    /// the pair comes from this visit's OnTransition (`VAR_TEMP_0/1`, the same
    /// roll `vermilion_switches` records), the first lock is `FLAG_TEMP_1`, and
    /// the beams move with the scripts' own `setmetatile`s.
    #[test]
    fn vermilion_trash_puzzle_unlocks_surge() {
        let mut g = FireRedGame::new("VermilionCity").unwrap();
        g.enter_map("VermilionCity_Gym", 4, 19);
        assert!(!surge_reachable(&g), "the beams seal Surge's room");
        assert_eq!(
            g.vars.get("VAR_TEMP_0") as u8,
            g.vermilion_switches.0,
            "OnTransition rolled the pair into VAR_TEMP_0"
        );
        assert_eq!(
            g.vars.get("VAR_TEMP_1") as u8,
            g.vermilion_switches.1,
            "…and VAR_TEMP_1"
        );

        // SWITCH2 before SWITCH1 does nothing.
        let (first, second) = g.vermilion_switches;
        assert_ne!(first, second);
        let said = read_trash_can(&mut g, second);
        assert!(said.iter().any(|t| t.contains("only trash")), "{said:?}");
        assert!(!g.has_flag("FLAG_TEMP_1"), "no first lock yet");
        assert!(!surge_reachable(&g));

        // SWITCH1 lights the beams half-on — still impassable.
        let said = read_trash_can(&mut g, first);
        assert!(g.has_flag("FLAG_TEMP_1"), "first lock found");
        assert!(
            said.iter().any(|t| t.contains("first electric lock")),
            "{said:?}"
        );
        assert!(!surge_reachable(&g), "half-on beams still block");

        // SWITCH2 opens the wall for good.
        let said = read_trash_can(&mut g, second);
        assert!(g.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG));
        assert!(
            said.iter().any(|t| t.contains("second electric lock")),
            "{said:?}"
        );
        assert!(surge_reachable(&g), "the open beams let the player through");
    }

    /// A wrong can after the first lock resets the puzzle: the beams come
    /// back on and SetVermilionTrashCans re-rolls the pair.
    #[test]
    fn vermilion_wrong_can_resets_the_locks() {
        let mut g = FireRedGame::new("VermilionCity").unwrap();
        g.enter_map("VermilionCity_Gym", 4, 19);
        let (first, second) = g.vermilion_switches;
        read_trash_can(&mut g, first);
        assert!(g.has_flag("FLAG_TEMP_1"));

        let other = (1..=15u8).find(|n| *n != second).unwrap();
        let said = read_trash_can(&mut g, other);
        assert!(!g.has_flag("FLAG_TEMP_1"), "FOUND_FIRST_SWITCH cleared");
        assert!(!g.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG));
        assert!(said.iter().any(|t| t.contains("were reset")), "{said:?}");
        assert!(!surge_reachable(&g), "beams back on");
        let (a, b) = g.vermilion_switches;
        assert!((1..=15).contains(&a) && (1..=15).contains(&b) && a != b);
    }

    /// The rolled pair always lands on grid neighbours (±1 sideways, ±5
    /// up/down in the 5x3 can grid), and every can can hide SWITCH1.
    #[test]
    fn vermilion_switch_pair_is_a_grid_neighbour() {
        let mut rng = EncounterRng::new(0x1234_5678);
        let mut firsts = std::collections::HashSet::new();
        for _ in 0..500 {
            let (a, b) = roll_vermilion_switches(&mut rng);
            assert!((1..=15).contains(&a) && (1..=15).contains(&b), "{a} {b}");
            let tile = |n: u8| {
                (1 + 2 * ((n as i32 - 1) % 5), 10 + 2 * ((n as i32 - 1) / 5))
            };
            let (ax, ay) = tile(a);
            let (bx, by) = tile(b);
            assert_eq!(
                (bx - ax).abs() + (by - ay).abs(),
                2,
                "cans {a} and {b} must be grid neighbours"
            );
            firsts.insert(a);
        }
        assert_eq!(firsts.len(), 15, "every can can hide SWITCH1");
    }

    /// An unsolved gym re-rolls the pair on entry (OnTransition InitTrashCans);
    /// a solved one keeps it and leaves the beams open.
    #[test]
    fn vermilion_solved_puzzle_survives_reentry() {
        let mut g = FireRedGame::new("VermilionCity").unwrap();
        g.enter_map("VermilionCity_Gym", 4, 19);
        let before = g.rng.state();
        g.enter_map("VermilionCity_Gym", 4, 19);
        assert_ne!(g.rng.state(), before, "unsolved entry re-rolls the pair");

        let (first, second) = g.vermilion_switches;
        read_trash_can(&mut g, first);
        read_trash_can(&mut g, second);
        assert!(surge_reachable(&g));
        g.enter_map("VermilionCity", 14, 26);
        let pair = g.vermilion_switches;
        g.enter_map("VermilionCity_Gym", 4, 19);
        assert_eq!(g.vermilion_switches, pair, "solved gym keeps its pair");
        assert!(surge_reachable(&g), "beams stay open");
    }

    /// Stand under the Cinnabar quiz sign at (x, y), read it, page the rules
    /// through, walk the cursor to `row` (0 = YES, 1 = NO) and confirm — the
    /// real input path a player takes at a quiz door.
    fn answer_cinnabar_quiz(g: &mut FireRedGame, x: i32, y: i32, row: usize) {
        g.teleport(x, y + 1);
        press(g, GbButton::Up);
        press(g, GbButton::A);
        field082_wait_choice(g, "the original door question");
        for _ in 0..row {
            press(g, GbButton::Down);
        }
        press(g, GbButton::A);
        field029_wait_until(g, "the original answer result", |g| {
            let source = &g.native_field_message.debug()["source"];
            source == "CinnabarIsland_Gym_Text_CorrectGoOnThrough"
                || source == "CinnabarIsland_Gym_Text_SorryBadCall"
        });
    }

    #[test]
    fn strength_collision_uses_active_object_events_only() {
        let mut g = game_on("FuchsiaCity_WardensHouse", 10, 6);
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        let boulder = g.npcs.iter().position(|n| n.active
            && n.sprite_name == "pushable_boulder" && n.tile() == (11, 6))
            .expect("the actual boulder is spawned");
        let mut blocker = g.npcs[boulder].clone();
        blocker.px = 12.0 * MT as f32;
        blocker.py = 6.0 * MT as f32;
        // Visibility is distinct from active: an invisible active event
        // still collides, whereas a removed/camera-culled template does not.
        blocker.hidden = true;
        g.npcs.push(blocker);
        let blocker = g.npcs.len() - 1;
        assert!(!g.try_push_boulder(Direction::Right), "active blocker");
        g.npcs[blocker].active = false;
        let inactive_blocker = g.npcs.pop().unwrap();
        // Check the front event independently, with an empty destination;
        // the destination collision must not mask a wrong front lookup.
        g.npcs[boulder].active = false;
        assert!(!g.try_push_boulder(Direction::Right), "inactive front template");
        g.npcs[boulder].active = true;
        g.npcs.push(inactive_blocker);
        assert!(g.try_push_boulder(Direction::Right), "inactive destination template is clear");
    }

    /// The WARDEN trades HM04 for the GOLD TEETH (EventScript_Warden): the
    /// gibberish YES/NO question until the teeth are in the bag, then HM04
    /// plus the STRENGTH explanation — and the HM04 teaches STRENGTH, which
    /// moves the boulder guarding his Rare Candy.
    #[test]
    fn warden_legacy_completion_restores_original_flag_without_another_reward() {
        let mut old = game_on("FuchsiaCity_WardensHouse", 3, 6);
        old.bag.add("HM04", 1);
        old.set_flag("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH");
        let mut save = old.to_save();
        save.flags.retain(|f| f != "FLAG_GOT_HM04");
        save.story_flags.push("got_hm04".into());
        let original_party = save.party.clone();
        let original_bag = save.bag.clone();
        let mut g = game_on("PalletTown", 6, 8);
        g.load_save(&save);
        assert!(g.has_flag("FLAG_GOT_HM04"));
        assert!(!g.story_flags.iter().any(|f| f == "got_hm04"));
        assert_eq!(g.to_save().party, original_party);
        assert_eq!(g.to_save().bag, original_bag);
        g.teleport(3, 6);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some());
        let said = drive_scene_pressing(&mut g, 1200);
        assert!(said.iter().any(|line| line.contains("STRENGTH")));
        assert_eq!(g.bag.count("HM04"), 1);
        assert_eq!(g.bag.count("GOLD_TEETH"), 0);
    }

    #[test]
    fn received_item_key_fanfare_uses_its_branch_without_adding_an_item() {
        let label = "FuchsiaCity_WardensHouse_EventScript_Warden";
        let mut g = game_on("FuchsiaCity_WardensHouse", 3, 6);
        g.set_var("VAR_TEXT_COLOR", 255);
        g.bag.add("HM04", 1);
        let bag = g.to_save().bag;
        // Isolate msgreceiveditem at the caller's final statement; the caller
        // already owns the item, as in the original macro's contract.
        let pc = firered_data::object_scripts::get(label).unwrap().stmts[label].len() - 1;
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "msgreceiveditem",
            args: vec!["FuchsiaCity_WardensHouse_Text_ReceivedHM04FromWarden",
                       "ITEM_HM04", "1", "MUS_OBTAIN_KEY_ITEM"],
        });
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: label.into(), owner: None,
            frames: vec![(label.into(), pc)], last_trainer: None,
            text_pointer: None, wait: ScriptWait::None, delay: 0 });
        let lines = drive_scene_pressing(&mut g, 1200);
        assert!(lines.iter().any(|text| text.contains("received HM04")));
        assert!(lines.iter().any(|text| text.contains("HM04") && text.contains("put")));
        assert!(g.sfx.recent().iter().any(|event| event.id == firered_data::sfx::MUS_OBTAIN_KEY_ITEM));
        assert!(!g.sfx.recent().iter().any(|event| event.id == firered_data::sfx::MUS_LEVEL_UP));
        assert_eq!(g.to_save().bag, bag, "msgreceiveditem only prints the receipt");
        assert_eq!(g.vars.get("VAR_TEXT_COLOR"), 255);
        assert!(g.script_run.is_none());
    }

    #[test]
    fn received_item_keeps_receipt_for_original_fanfare_delay_then_puts_it_away() {
        let mut g = game_on("FuchsiaCity_WardensHouse", 3, 6);
        g.actor.set_facing(Direction::Up);
        g.bag.add("GOLD_TEETH", 1);
        g.set_flag("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH");
        press(&mut g, GbButton::A);
        let mut receipt = false;
        let mut delay_frames = 0;
        let mut put_away = false;
        for _ in 0..2400 {
            let text = field082_text_now(&g).unwrap_or_default();
            if text.contains("received HM04") {
                receipt = true;
                assert_eq!(g.bag.count("HM04"), 1);
                assert!(!g.has_flag("FLAG_GOT_HM04"), "completion follows the whole standard message");
                if g.script_run.as_ref().is_some_and(|run| run.delay > 0) {
                    delay_frames += 1;
                }
                idle_frames(&mut g, 1);
                continue;
            }
            if receipt && text.contains("HM04") && text.contains("put") {
                put_away = true;
                break;
            }
            scene_text_step(&mut g);
        }
        assert!(receipt && put_away, "received and put-away boxes both run: {}", field082_diagnostic(&g));
        assert!(field082_registered_text(&g).unwrap().contains("TM CASE"), "the actual HM pocket is named");
        assert_eq!(g.vars.get("VAR_RESULT"), 4, "Std_PutItemAway checkitemtype result");
        assert_eq!(delay_frames, 50, "Std_ReceivedItem's MUS_LEVEL_UP delay");
        assert!(g.sfx.recent().iter().any(|event| event.id == firered_data::sfx::MUS_LEVEL_UP));
        drive_scene_pressing(&mut g, 1200);
        assert!(g.has_flag("FLAG_GOT_HM04"));
        assert_eq!(g.vars.get("VAR_TEXT_COLOR"), 255);
        assert_eq!(g.speaker_color, firered_data::SpeakerColor::Male);
        assert_eq!(g.bag.count("HM04"), 1);
        assert_eq!(g.bag.count("GOLD_TEETH"), 0);
    }

    #[test]
    fn warden_trades_hm04_for_the_gold_teeth() {
        let mut g = game_on("FuchsiaCity_WardensHouse", 3, 6);
        // He only looks around, so his tile is the fixture's (3,5).
        g.teleport(3, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()),
            "the WARDEN mumbles a question"
        );
        press(&mut g, GbButton::A); // YES
        // The source YES/NO task answers in RunTasks. The script resumes on
        // its next callback, then calls WardenYes and prints the reply; the
        // old question remains visible until that message replaces it.
        for _ in 0..120 {
            if field082_registered_text(&g).is_some_and(|text|text.contains("howhee")) { break; }
            idle_frames(&mut g, 1);
        }
        assert!(field082_registered_text(&g).is_some_and(|text|text.contains("howhee")),
            "original WardenYes reply did not arrive: {:?}",
            field082_registered_text(&g));
        drive_scene_pressing(&mut g, 1200);
        assert_eq!(g.bag.count("HM04"), 0, "nothing given before the teeth");

        // Exercise the pickup-complete branch from a separate field scene;
        // the preceding question has its own pending choice continuation.
        let mut g = game_on("FuchsiaCity_WardensHouse", 3, 6);
        g.actor.set_facing(Direction::Up);
        // The original script checks the pickup flag, not merely bag contents.
        g.bag.add("GOLD_TEETH", 1);
        g.set_flag("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH");
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "the original Warden script owns the exchange");
        assert_eq!(g.bag.count("HM04"), 0, "the reward waits for the original dialogue");
        let received = drive_scene_pressing(&mut g, 1200);
        assert_eq!(g.bag.count("HM04"), 1, "HM04 received: lines {:?}, script {:?}, dialogue {:?}, teeth flag {:?}, completion {:?}, bag {:?}", received, g.script_run.as_ref().map(|r| &r.frames), field082_registered_text(&g), g.flags.get("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH"), g.flags.get("FLAG_GOT_HM04"), g.bag.slots);
        assert_eq!(g.bag.count("GOLD_TEETH"), 0, "the teeth handed over");
        assert!(g.has_flag("FLAG_GOT_HM04"));
        assert!(g.script_run.is_none());
        // Talking again explains STRENGTH and cannot repeat the reward.
        press(&mut g, GbButton::A);
        drive_scene_pressing(&mut g, 1200);
        assert_eq!(g.bag.count("HM04"), 1, "the original completion flag prevents duplicates");

        // Teach HM04 from the bag (TMs tab) and push the boulder aside —
        // the Rare Candy behind it becomes reachable.
        open_bag(&mut g);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A); // the bag's A menu
        press(&mut g, GbButton::A); // USE
        press(&mut g, GbButton::A); // the party chooser's lead
        assert!(
            g.party[0].moves.iter().any(|(m, _)| m == "STRENGTH"),
            "HM04 taught STRENGTH: {:?}",
            g.party[0].moves
        );
        // Leave the bag/START menu: it swallows overworld input otherwise.
        for _ in 0..12 {
            if g.menu.is_none() && g.dialogue.is_none() {
                break;
            }
            press(&mut g, GbButton::B);
        }
        assert!(g.menu.is_none(), "the START menu is closed");
        assert!(
            on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (11, 6)),
            "the boulder starts at (11,6)"
        );
        // M809: pushing is gated on the ROM's `FLAG_SYS_USE_STRENGTH`, which
        // using STRENGTH sets — here through the boulder's own script
        // (`EventScript_StrengthBoulder` → `EventScript_UseStrength`).
        g.set_flag("FLAG_BADGE04_GET");
        g.teleport(10, 6);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        page_out(&mut g, 200);
        assert_eq!(g.flags.get("FLAG_SYS_USE_STRENGTH"), Some(true));
        step(&mut g, GbButton::Right, 3); // the push starts (M810)
        wait_for_the_push(&mut g);
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "pushable_boulder" && n.tile() == (11, 6)),
            "the boulder moved east out of the doorway"
        );
        // The alcove is open: the candy ball is now reachable (the ball
        // occupies its tile, so it is taken with A, not walked onto).
        g.teleport(11, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        drive_scene(&mut g, 600); // the ROM's own pickup scene (M749)
        assert_eq!(
            g.bag.count("RARE_CANDY"),
            1,
            "the Rare Candy behind the boulder is reachable"
        );
    }

    /// 华蓝市 5 号民居那块记录牌（`CeruleanCity_House5_EventScript_BerryCrushRankings`）：
    /// `special ShowBerryCrushRankings`（src/berry_crush.c:3189-3199）摆出 24x13 的
    /// 窗口，四行"N PLAYERS … X.YY Times/sec."由存档里那四条压速记录算
    /// （`Task_ShowBerryCrushRankings`，:3095-3190）——记录只有 Berry Crush 会写
    /// （无线，M726），所以单机存档永远是零表；A 或 B 关掉、脚本从 `waitstate` 往下走。
    #[test]
    fn the_berry_crush_rankings_screen_reads_the_saved_records() {
        // 排版先单独钉住：高字节是按下次数（右对齐三位），低字节的位表按
        // `sPressingSpeedConversionTable`（:635-643）加起来、除到百分之一秒后
        // 两位零填充（"3.64" 是 0xA5 的那四位）。
        assert_eq!(FireRedGame::berry_speed_row(0x0000), "  0.00 Times/sec.");
        assert_eq!(FireRedGame::berry_speed_row(0x0500), "  5.00 Times/sec.");
        assert_eq!(FireRedGame::berry_speed_row(0x03A5), "  3.64 Times/sec.");
        // 场景：记录牌在 (3,1)，玩家站在 (3,2) 朝上。
        let mut g = game_on("CeruleanCity_House5", 3, 2);
        g.berry_speeds = [0x0500, 0x03A5, 0, 0];
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        for _ in 0..60 {
            if g.berry_rankings {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(g.berry_rankings, "the rankings screen is up");
        assert!(
            matches!(g.script_run.as_ref().map(|r| r.wait.clone()), Some(ScriptWait::Overlay)),
            "the script waits on the screen"
        );
        // 画一帧：窗口那一块真的被画出来（面板色的像素成片）。
        let mut fb = fb240();
        g.draw(&mut fb);
        let mut panel_px = 0;
        for y in 32..136 {
            for x in 24..216 {
                if px(&fb, x, y) == [0xF8, 0xF8, 0xF8] {
                    panel_px += 1;
                }
            }
        }
        assert!(panel_px > 1000, "the window's panel is drawn ({panel_px} px)");
        // A 关掉 → 脚本收场。
        press(&mut g, GbButton::A);
        assert!(!g.berry_rankings, "A takes the screen down");
        for _ in 0..40 {
            if g.script_run.is_none() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(g.script_run.is_none(), "the script ends");
    }

    /// 玩家房间那台 PC（`PalletTown_PlayersHouse_2F_EventScript_PC`）：
    /// `special AnimatePcTurnOn`（`Task_AnimatePcTurnOn`，src/field_specials.c:
    /// 212-240）每 6 帧把屏幕翻一次、五个状态后停在**亮**，`playse SE_PC_ON` +
    /// 一句"开机了"，然后 `special BedroomPC`（src/player_pc.c:151-161）开物品存储
    /// 屏，`waitstate` 等它关掉（M763）。
    #[test]
    fn the_bedroom_pc_flickers_on_and_opens_the_storage() {
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        // 地图自己那块是"灭"的玩家 PC（`PlayersPCOff` 0x28F + 碰撞位），动画在它
        // 与 `PlayersPCOn`（0x28A）之间闪。
        assert_eq!(g.map.block_at(1, 1) & 0x3FF, 0x28F, "the PC starts off");
        press(&mut g, GbButton::Up); // the PC at (1,1)
        press(&mut g, GbButton::A);
        assert!(g.pc_anim.is_some(), "the flicker task started");
        assert_eq!(g.vars.get("VAR_0x8004"), 1, "the player's own machine");
        // 第一次闪（第 7 帧左右）先把屏幕点亮。
        idle_frames(&mut g, 8);
        assert_eq!(g.map.block_at(1, 1) & 0x3FF, 0x28A, "lit on the first state");
        assert_ne!(g.map.block_at(1, 1) & 0xC00, 0, "and solid");
        // 五次之后任务自毁，屏幕停在亮的那块。
        idle_frames(&mut g, 40);
        assert!(g.pc_anim.is_none(), "five states is the whole flicker");
        assert_eq!(g.map.block_at(1, 1) & 0x3FF, 0x28A, "and it ends lit");
        // 开机那句之后 `BedroomPC` 开存储屏，脚本被 `waitstate` 按住。
        until_dialogue(&mut g, 120);
        let mut said = Vec::new();
        for _ in 0..400 {
            if g.pc_menu.is_some() { break; }
            if let Some(d) = &g.dialogue { said.push(d.text().to_string()); }
            if g.dialogue.is_some() { press(&mut g, GbButton::A); }
            else { idle_frames(&mut g, 1); }
        }
        assert!(
            said.iter().any(|t| t.contains("booted up")),
            "the boot line: {said:?}"
        );
        assert!(g.pc_menu.is_some(), "the item storage screen is up");
        assert!(
            matches!(g.script_run.as_ref().map(|r| r.wait.clone()), Some(ScriptWait::Overlay)),
            "the script waits on it"
        );
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 0, "stop at BedroomPC top menu");
        for _ in 0..512 {
            if g.native_mailbox_debug()["controller"]["task"]
                == crate::mailbox::controller::Task::TopInput.name() { break; }
            idle_frames(&mut g, 1);
        }
        assert_eq!(g.native_mailbox_debug()["controller"]["task"],
            crate::mailbox::controller::Task::TopInput.name());
        // BedroomPC B closes its task; the map script turns the PC off.
        press(&mut g, GbButton::B);
        // The input task schedules TurnOff; it runs on the next callback.
        idle_frames(&mut g, 1);
        assert!(g.pc_menu.is_none(), "BedroomPC B turns the PC off directly: page/cursor/messages/entry/exit/nested={:?}", g.pc_menu.as_ref().map(|p| (p.page,p.cursor,&p.msgs,p.enter,p.exit,p.nested)));
        for _ in 0..400 {
            if g.pc_menu.is_none() {
                break;
            }
            // 关机链自己走帧，B 在这段里被吞掉（参考 M654 的用例）。
            press(&mut g, GbButton::B);
        }
        assert!(g.pc_menu.is_none(), "the storage screen closed");
        for _ in 0..60 {
            if g.script_run.is_none() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(g.script_run.is_none(), "the PC's own script ends");
    }

    /// 常磐市学校的黑板（`ViridianCity_School_EventScript_Blackboard`）：
    /// `multichoicegrid 7, 1, MULTICHOICE_TRAINER_SCHOOL_WHITEBOARD, 3, FALSE`
    /// 把六条状态说明排成 3 列 2 行（`ScriptMenu_MultichoiceGrid`，
    /// src/script_menu.c:915-942）——窗口宽 = （最宽项瓦片数 + 1）× 列数、高 2 瓦片
    /// 一行；光标在格子里上下左右都**夹住**不绕圈（`MultichoiceGrid_MoveCursorIfValid`，
    /// src/menu.c:688-704）；A 交出格子号、B 交出 127（`SCR_MENU_CANCEL`），
    /// 脚本按 `switch VAR_RESULT` 讲那一条再回到选题（M762）。
    #[test]
    fn the_school_blackboard_is_a_grid_menu() {
        let mut g = game_on("ViridianCity_School", 5, 2);
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_text(&mut g, "blackboard initial message", "blackboard lists");
        assert!(
            field082_registered_text(&g).is_some_and(|text|text.contains("blackboard lists")),
            "{:?}",
            g.dialogue.as_ref().map(|d| d.text().to_string())
        );
        // 第二句 `message` 之后菜单起来，脚本停在 `Multichoice` 上。
        field029_multichoice(&mut g, "blackboard topic grid initialized on idle callback");
        let menu = g.multichoice.as_ref().expect("the topic grid is up");
        assert_eq!(menu.rows(), ["SLP", "PSN", "PAR", "BRN", "FRZ", "EXIT"]);
        assert_eq!(menu.cursor(), 0, "it opens on SLP");
        // 一格 = 最宽项（3 瓦片）+ 1 = 4 瓦片 = 32px；窗口 4×3 瓦片宽、2 行 × 2 瓦片高。
        assert_eq!(menu.window(), (7 * 8, 1 * 8, 96, 32));
        // 光标：右到 PSN、下到 FRZ（同一列的下一行）、右到 EXIT，再往右夹住。
        field029_tap(&mut g, GbButton::Right);
        assert_eq!(g.multichoice.as_ref().unwrap().cursor(), 1);
        field029_tap(&mut g, GbButton::Down);
        assert_eq!(g.multichoice.as_ref().unwrap().cursor(), 4, "FRZ sits under PSN");
        field029_tap(&mut g, GbButton::Right);
        assert_eq!(g.multichoice.as_ref().unwrap().cursor(), 5, "EXIT");
        field029_tap(&mut g, GbButton::Right);
        assert_eq!(
            g.multichoice.as_ref().unwrap().cursor(),
            5,
            "the grid clamps at its edge"
        );
        field029_tap(&mut g, GbButton::Up);
        assert_eq!(g.multichoice.as_ref().unwrap().cursor(), 2, "PAR is above EXIT");
        // 选 SLP 讲一遍，脚本回到选题（`goto ChooseBlackboardTopic`）。
        // PAR（2）往左两步：PSN（1）再到 SLP（0）。
        field029_tap(&mut g, GbButton::Left);
        field029_tap(&mut g, GbButton::Left);
        assert_eq!(g.multichoice.as_ref().unwrap().cursor(), 0, "back on SLP");
        field029_tap(&mut g, GbButton::A);
        let said = field029_drive_until(&mut g, "SLP topic -> original grid returns", |g|
            g.multichoice.is_some());
        assert!(
            said.iter().any(|t| t.contains("asleep")),
            "the SLEEP topic reads out: {said:?}"
        );
        assert!(g.multichoice.is_some(), "and the topic list comes back");
        // B 取消 → 127 → `ExitBlackboard`。
        field029_tap(&mut g, GbButton::B);
        for _ in 0..120 {
            if g.multichoice.is_none() && g.script_run.is_none() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert!(g.multichoice.is_none(), "B closed the grid");
        assert_eq!(g.vars.get("VAR_RESULT"), 127, "`SCR_MENU_CANCEL`");
    }

    /// `fadescreen`（`ScrCmd_fadescreen` → `FadeScreen`，src/field_weather.c:
    /// 691-757）：整屏 16 步混向黑或白，每两步走一格（`UpdatePaletteFade` 交替
    /// BG/OBJ 调色板，src/palette.c:396-430），脚本被
    /// `SetupNativeScript(ctx, IsPaletteNotActive)` 按到混完（M761）。
    #[test]
    fn fadescreen_blends_the_whole_screen_and_holds_the_script() {
        let mut g = game_on("PalletTown", 8, 9);
        // 机制：FADE_TO_BLACK 从 0 数到 16，32 帧走完，颜色是黑。
        g.start_screen_fade("FADE_TO_BLACK", 0);
        assert_eq!(g.screen_fade.map(|f| (f.mode, f.y)), Some((1, 0)));
        // 每两步走一格：`gPaletteFade_delay` 数一帧，第二步落下。
        idle_frames(&mut g, 2);
        assert_eq!(
            g.screen_fade.map(|f| f.y),
            Some(1),
            "one step every two frames"
        );
        assert_eq!(g.fade_level, 1.0 / 16.0, "the field blend follows");
        assert_eq!(g.fade_color, (0.0, 0.0, 0.0));
        idle_frames(&mut g, 32);
        assert!(g.screen_fade.is_none(), "the blend landed");
        assert_eq!(g.fade_level, 1.0, "a fully black screen");
        // 白场与反方向：FADE_FROM_WHITE 从 16 数回 0，颜色是白。
        g.start_screen_fade("FADE_FROM_WHITE", 0);
        assert_eq!(g.screen_fade.map(|f| (f.mode, f.y)), Some((2, 16)));
        assert_eq!(g.fade_color, (1.0, 1.0, 1.0));
        idle_frames(&mut g, 32);
        assert!(g.screen_fade.is_none(), "the fade-in landed");
        assert_eq!(g.fade_level, 0.0, "and the picture is back");

        // 场景：5F 净化区的脚本（`PokemonTower_5F_EventScript_PurifiedZone`）
        // 是 fadescreen FADE_TO_WHITE → 疗伤 → FADE_FROM_WHITE → 台词，脚本在
        // 两次混色里各被按住一次。
        let mut g2 = game_on("PokemonTower_5F", 10, 4);
        g2.party[0].hp = 1;
        assert!(g2.start_script("PokemonTower_5F_EventScript_PurifiedZone", None));
        settle_script_opening(&mut g2);
        assert!(
            matches!(g2.script_run.as_ref().map(|r| r.wait.clone()), Some(ScriptWait::Fade)),
            "held on the fade"
        );
        assert_eq!(g2.fade_color, (1.0, 1.0, 1.0), "FADE_TO_WHITE");
        // 16 步 × 2 帧混白，脚本全程被按着（`IsPaletteNotActive`）。
        for _ in 0..48 {
            if g2.fade_level >= 1.0 {
                break;
            }
            idle_frames(&mut g2, 1);
        }
        assert_eq!(g2.fade_level, 1.0, "white-out");
        assert!(
            matches!(g2.script_run.as_ref().map(|r| r.wait.clone()), Some(ScriptWait::Fade)),
            "still held while the palette blends"
        );
        // 混回画面；`special HealPlayerParty` 就在这一段的开头跑。
        for _ in 0..120 {
            if g2.fade_level == 0.0 && g2.screen_fade.is_none() && g2.party[0].hp == g2.party[0].max_hp
            {
                break;
            }
            idle_frames(&mut g2, 1);
        }
        assert_eq!(g2.fade_level, 0.0, "the field is back");
        assert_eq!(g2.party[0].hp, g2.party[0].max_hp, "HealPlayerParty ran");
        for _ in 0..80 {
            if g2.dialogue.is_some() {
                break;
            }
            idle_frames(&mut g2, 1);
        }
        assert!(field082_registered_text(&g2).is_some(), "the zone's own line is up");
        // `setvar VAR_TEMP_1, 1` 在台词之后（它是重新武装那一格的标记）。
        for _ in 0..80 {
            if g2.script_run.is_none() && g2.dialogue.is_none() {
                break;
            }
            if g2.dialogue.is_some() {
                press(&mut g2, GbButton::A);
            } else {
                idle_frames(&mut g2, 1);
            }
        }
        assert_eq!(g2.vars.get("VAR_TEMP_1"), 1, "and its own re-arm var");
    }

    /// `special SpawnCameraObject` / `RemoveCameraObject`
    /// (src/field_specials.c:318-332) + `applymovement LOCALID_CAMERA`: the
    /// camera follows the scene's invisible object, so a pan moves the view
    /// while the player stands still — and `RemoveCameraObject` hands the view
    /// back to the player (M757).
    #[test]
    fn the_camera_object_pans_the_view() {
        let mut g = game_on("Route25_SeaCottage", 4, 6);
        g.spawn_camera_object();
        assert!(g.camera_locked, "SpawnCameraObject parks the camera");
        assert_eq!(
            g.camera_object.map(|(px, py)| (px as i32 / MT, py as i32 / MT)),
            Some((4, 6)),
            "the object spawns on the player's tile"
        );
        let before = (g.camera.position.x, g.camera.position.y);
        let seq = firered_data::movement::MovementSet::shared()
            .sequence("Route25_SeaCottage", "Route25_SeaCottage_Movement_CameraPanToTeleporters")
            .expect("the pan's own movement label")
            .to_vec();
        assert!(g.queue_script_movement(MovementTask::camera(seq)));
        idle_frames(&mut g, 16 * 8);
        let after = (g.camera.position.x, g.camera.position.y);
        assert_ne!(after, before, "the view panned");
        assert_eq!(
            g.camera_object.map(|(px, py)| (px as i32 / MT, py as i32 / MT)),
            Some((6, 4)),
            "two tiles up and two right of the player"
        );
        assert_eq!(g.actor.tile(), (4, 6), "the player never moved");
        // Handing the view back: the camera follows the player again.
        g.remove_camera_object();
        assert!(g.camera_object.is_none() && !g.camera_locked);
        g.teleport(8, 8);
        idle_frames(&mut g, 8);
        assert_ne!(
            (g.camera.position.x, g.camera.position.y),
            after,
            "the player has the camera again"
        );
    }

    /// `special AnimateTeleporterHousing` / `AnimateTeleporterCable`
    /// (src/special_field_anim.c:223-345): the machine's light and door are
    /// redrawn every 16 frames — 13 states for the housing, ending on the
    /// settled green light and plain door (the metatiles the map itself
    /// carries) — and the cable walks its ball four tiles left (M757).
    #[test]
    fn the_teleporter_task_redraws_its_tiles() {
        let mut g = game_on("Route25_SeaCottage", 4, 6);
        // The right machine is `+6, -5` from the player (`VAR_0x8004 == 0`).
        g.vars.set("VAR_0x8004", 0);
        g.start_teleporter_anim(false);
        let anim = g.teleporter_anim.expect("the task is armed");
        assert_eq!((anim.x, anim.y), (10, 1), "the right machine's light tile");
        idle_frames(&mut g, 1);
        assert_eq!(g.map.block_at(10, 1) & 0x3FF, 0x2B5, "the yellow light");
        assert_eq!(g.map.block_at(10, 3) & 0x3FF, 0x2B7, "the half-glowing door");
        idle_frames(&mut g, 16);
        assert_eq!(g.map.block_at(10, 1) & 0x3FF, 0x2B6, "the red light, next state");
        assert_eq!(g.map.block_at(10, 3) & 0x3FF, 0x2B8, "the full-glowing door");
        // Thirteen states later the machine settles and the task destroys
        // itself (green light, plain door — the tiles the map carries).
        idle_frames(&mut g, 16 * 12 + 4);
        assert!(g.teleporter_anim.is_none(), "the task destroyed itself");
        assert_eq!(g.map.block_at(10, 1) & 0x3FF, 0x28A, "the green light");
        assert_eq!(g.map.block_at(10, 3) & 0x3FF, 0x296, "and the plain door");
        // The cable (`+4, -5`) leaves plain cable behind as the ball walks
        // its four tiles left.
        g.vars.set("VAR_0x8004", 0);
        g.start_teleporter_anim(true);
        let anim = g.teleporter_anim.expect("the cable task is armed");
        assert_eq!((anim.x, anim.y), (8, 1), "the ball starts at the machine");
        idle_frames(&mut g, 1);
        assert_eq!(g.map.block_at(8, 1) & 0x3FF, 0x2B9, "the cable ball's top half");
        assert_eq!(g.map.block_at(8, 2) & 0x3FF, 0x2BA, "…and its bottom half");
        idle_frames(&mut g, 16 * 6);
        assert!(g.teleporter_anim.is_none(), "four tiles is the cable's run");
        assert_eq!(g.map.block_at(8, 1) & 0x3FF, 0x285, "plain cable behind it");
    }

    /// BILL's Sea Cottage scene (Route25_SeaCottage_EventScript_Bill and
    /// …_Computer): the POKéMON-shaped BILL asks for help and walks into the
    /// teleporter, the Cell Separation System at his PC frees him, and the
    /// S.S. TICKET comes from his own `BillGiveSSTicket` branch on the next
    /// talk (M754) — after which the human sprite replaces the CLEFAIRY one.
    #[test]
    fn bill_hands_over_the_ss_ticket() {
        let mut g = game_on("Route25_SeaCottage", 10, 7);
        assert!(
            on_field(&g).any(|n| n.tile() == (10, 6)),
            "the POKéMON-shaped BILL is here first"
        );
        assert!(
            !on_field(&g).any(|n| n.tile() == (7, 5)),
            "the human BILL is hidden until the separator runs"
        );
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            field082_choice_ready(&g),
            "BILL asks for help"
        );
        field029_tap(&mut g, GbButton::A); // YES
        // The agreement's own scene (scripts.inc:43-62): his walk into the
        // teleporter, the door animation and the SE, then `setflag
        // BILL_IN_TELEPORTER` — which is `FLAG_TEMP_2` (scripts.inc:1).
        field029_scene_done(&mut g,"Bill agreement completes through native message and movement owners");
        assert!(
            g.has_flag("FLAG_TEMP_2"),
            "agreement sends him into the teleporter"
        );
        // Run the Cell Separation System at his PC (4,5). The PC's own script
        // runs the scene since M757 — the separator box, the camera pan
        // (`SpawnCameraObject` + `applymovement LOCALID_CAMERA`), the
        // teleporter task, BILL's walk-out and `RemoveCameraObject` — so drive
        // the whole run out (a few hundred frames of delays, beeps and
        // animations).
        g.teleport(4, 6);
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        let said = field029_scene_done(&mut g,"Bill actual PC separator sequence");
        assert!(
            g.has_flag("FLAG_HELPED_BILL_IN_SEA_COTTAGE"),
            "he is out"
        );
        assert!(!g.has_flag("FLAG_TEMP_2"), "the teleporter flag clears");
        assert_eq!(
            g.bag.count("SS_TICKET"),
            0,
            "the PC's own scene stops at the separator (RunCellSeparator, :152-200)"
        );
        assert!(
            said.iter().any(|t| t.contains("Cell Separator")),
            "the separator's own line: {said:?}"
        );
        assert!(
            g.camera_object.is_none() && !g.camera_locked,
            "RemoveCameraObject gives the view back"
        );
        assert!(
            g.teleporter_anim.is_none(),
            "the teleporter task finished (13 states / the cable's four tiles)"
        );
        // Re-entering the map swaps the sprites …
        g.enter_map("Route25_SeaCottage", 7, 6);
        assert!(
            on_field(&g).any(|n| n.tile() == (7, 5)),
            "human BILL stands in the cottage"
        );
        assert!(
            !on_field(&g).any(|n| n.tile() == (10, 6)),
            "the POKéMON-shaped BILL is gone"
        );
        // …and the ticket comes from BILL's own `BillGiveSSTicket` row.
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        let said = field029_scene_done(&mut g,"Bill original ticket receipt and field release");
        assert!(g.has_flag("FLAG_GOT_SS_TICKET"), "the script's own flag");
        assert_eq!(g.bag.count("SS_TICKET"), 1, "the S.S. TICKET is in the bag");
        assert!(
            said.iter().any(|t| t.contains("S.S. TICKET")),
            "his thanks carry it: {said:?}"
        );
        field029_tap(&mut g,GbButton::A); // same visit: original BillGoToSSAnne branch
        field082_finish(&mut g,"Bill repeat talk cannot grant another ticket");
        assert_eq!(g.bag.count("SS_TICKET"), 1, "no second copy");
        // The Nugget Bridge rocket clears out with the ticket, not with the
        // separator: `FLAG_HIDE_NUGGET_BRIDGE_ROCKET` is set in
        // `BillGiveSSTicket`'s own block (scripts.inc:102-105).
        assert!(
            g.has_flag("FLAG_HIDE_NUGGET_BRIDGE_ROCKET"),
            "the Nugget Bridge rocket clears out with the ticket"
        );
    }

    /// The nine quiz doors seal Blaine off: BFS from the gym entrance (24,23)
    /// cannot reach him at (5,4).
    #[test]
    fn cinnabar_quiz_doors_seal_blaine() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        assert!(
            !reachable(&g, (24, 23), (5, 4)),
            "the quiz doors wall Blaine's room off"
        );
        // Each door's two wall-edge tiles carry the collision; the rest of
        // the doorway is decorative floor that only becomes reachable once
        // those are rewritten.
        assert!(g.map.is_blocked(26, 9), "door 1 starts closed");
        assert!(!reachable(&g, (24, 23), (26, 8)), "door 1's far side is sealed");
    }

    /// Quiz 1 ("CATERPIE evolves into METAPOD?") wants YES: the question page
    /// carries the YES/NO row, and confirming opens the door for good.
    #[test]
    fn cinnabar_quiz_correct_answer_opens_door() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        answer_cinnabar_quiz(&mut g, 22, 10, 0);
        let said = field082_finish(&mut g, "quiz 1 correct result").join(" ");
        assert!(said.contains("absolutely correct"), "{said}");
        assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_1"), Some(true));
        assert!(!g.map.is_blocked(26, 9), "door 1's wall edge opened");
        assert!(reachable(&g, (24, 23), (26, 8)), "the doorway is walkable through");
        // The other doors stay shut, and the open one survives re-entry
        // (OnLoad call_if_set FLAG_CINNABAR_GYM_QUIZ_1).
        assert!(g.map.is_blocked(17, 9), "door 2 still closed");
        g.enter_map("CinnabarIsland_Gym", 24, 23);
        assert!(!g.map.is_blocked(26, 9), "door 1 stays open");
        assert!(g.map.is_blocked(17, 9), "door 2 stays closed");
    }

    /// Quiz 3 ("POLIWAG evolves three times?") wants NO: the cursor moves
    /// down to NO and that answer opens the door.
    #[test]
    fn cinnabar_quiz_no_answer_opens_door() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        answer_cinnabar_quiz(&mut g, 13, 10, 1);
        let said = field082_finish(&mut g, "quiz 3 correct result").join(" ");
        assert!(said.contains("absolutely correct"), "{said}");
        assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_3"), Some(true));
        assert!(!g.map.is_blocked(17, 16), "door 3's wall edge opened");
        assert!(reachable(&g, (19, 17), (17, 15)), "the doorway joins its rooms");
        assert!(g.map.is_blocked(26, 9), "door 1 untouched");
    }

    /// Answering all six doors correctly opens the chain: the audit's BFS
    /// from the entrance now reaches Blaine at (5,4) — the finding this pair
    /// of milestones exists to reverse.
    #[test]
    fn cinnabar_all_doors_reach_blaine() {
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        assert!(!reachable(&g, (24, 23), (5, 4)), "sealed before the quizzes");
        for (x, y, row) in [
            (22, 10, 0), // quiz 1 wants YES
            (15, 2, 1),  // quizzes 2-4, 6 want NO
            (13, 10, 1),
            (13, 17, 1),
            (1, 18, 0), // quiz 5 wants YES
            (1, 10, 1),
        ] {
            answer_cinnabar_quiz(&mut g, x, y, row);
            field082_finish(&mut g, "correct quiz result opens original door");
        }
        for quiz in 1..=6 {
            assert_eq!(g.flags.get(&format!("FLAG_CINNABAR_GYM_QUIZ_{quiz}")), Some(true), "quiz {quiz} answered");
        }
        assert!(
            reachable(&g, (24, 23), (5, 4)),
            "the six answered doors open the way to Blaine"
        );
    }

    /// A wrong answer hands the room's trainer the battle (decomp
    /// QuizNIncorrect → Battle…), and beating them opens the same door
    /// (Defeated… → QuizNComplete) — here quiz 2, which wants NO.
    #[test]
    fn cinnabar_wrong_answer_battles_and_beating_opens_door() {
        // A starter party is needed for the wrong-answer battle flow.
        let mut g = game_on("CinnabarIsland_Gym", 24, 23);
        // Declare the strong party before any interaction; fight the real
        // trainer without editing either battler after the challenge begins.
        g.party = vec![Mon::new(&g.pokedex, "CHARIZARD", 80, &["STRENGTH"])];
        answer_cinnabar_quiz(&mut g, 15, 2, 0); // YES — wrong for quiz 2
        assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_2"), Some(false), "a wrong answer must not open the door");
        assert!(field082_registered_text(&g).unwrap().contains("Bad call"));
        assert!(g.map.is_blocked(17, 9), "door still closed after the answer");
        // Read the refusal, wait for Avery's original approach, then read
        // his introduction before trainerbattle_no_intro takes the screen.
        field029_drive_until(&mut g, "Avery approaches and challenges", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("the trainer takes the battle");
        assert_eq!(b.trainer_id.as_deref(), Some("SUPER_NERD_AVERY"));
        for _ in 0..16000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "the quiz battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "SUPER_NERD_AVERY"));
        assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_2"), Some(false), "original unlock still waits for its SE");
        field082_finish(&mut g, "post-battle original quiz completion");
        assert!(!g.map.is_blocked(17, 9), "beating him opens door 2");
        assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_2"), Some(true));
    }

    /// S.S. Anne: dock -> exterior -> corridors -> rival Blue fight -> captain
    /// teaches CUT.
    #[test]
    fn ssanne_captain_teaches_cut() {
        // The dock tile (22,34) is an `MB_SOUTH_ARROW_WARP`: board by
        // walking south onto it.
        let mut g = game_on("VermilionCity", 22, 33);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "SSAnne_Exterior");
        // Aboard: exterior (32,14) -> 1F corridor.
        g.teleport(32, 13);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "SSAnne_1F_Corridor");
        // 1F (3,8) up-stair -> 2F corridor.
        g.teleport(3, 9);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(),"SSAnne_2F_Corridor");
        // Rival Blue waits behind the captain's door at (30,2); his own row at
        // (30,6) walks him in (M782), so step onto it and drive the scene.
        g.teleport(30, 7);
        step(&mut g, GbButton::Up, STEP); // onto (30,6)
        for _ in 0..3600 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        g.battle.as_ref().expect("the ship rival's row starts his battle");
        assert_eq!(
            g.battle.as_ref().unwrap().trainer_id.as_deref(),
            Some("RIVAL_SS_ANNE_CHARMANDER")
        );
        // Overwhelm and win.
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
        assert!(g.battle.is_none(), "rival battle must finish");
        // The row's tail still holds the field (`lockall` from the trigger
        // waits for its own `releaseall`, M782): his post-battle box, the
        // `MUS_RIVAL_EXIT` walk and the `removeobject`.
        let _ = drive_scene(&mut g, 900);
        // Blue left: the door at (30,2) is walkable now.
        g.teleport(30, 3);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "SSAnne_CaptainsOffice");
        // The original captain scene gives HM01 only after the rub-back
        // recovery and all thank-you paragraphs; it does not teach CUT.
        g.teleport(5, 5);
        field082_tap(&mut g, GbButton::Up);
        field082_tap(&mut g, GbButton::A);
        field082_finish(&mut g, "captain original HM01 scene");
        assert_eq!(g.bag.count("HM01"), 1, "captain gives HM01");
        assert!(g.has_flag("FLAG_GOT_HM01"));
        assert!(!g.party[0].moves.iter().any(|(n, _)| n == "CUT"));
        // Use HM01 from the BAG menu: the lead learns CUT; the HM stays.
        open_bag(&mut g);
        // HM01 lives in the TMs tab (ITEMS -> BALLS -> TMs): switch twice.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A); // the bag's A menu
        press(&mut g, GbButton::A); // USE
        press(&mut g, GbButton::A); // target the lead in the party chooser
        // Four slots are full: the summary opens on its move page in
        // PSS_MODE_SELECT_MOVE (`ShowSelectMovePokemonSummaryScreen`), with
        // CUT in the fifth slot. A takes the highlighted slot.
        {
            let m = g.menu.as_ref().unwrap();
            assert!(matches!(m.state, crate::battle::MenuState::Summary),
                    "a full moveset opens the summary's select-move mode");
            assert_eq!(m.summary_page, crate::summary::Page::MovesInfo);
            assert_eq!(m.move_select.as_ref().map(|s| s.name.as_str()), Some("CUT"));
        }
        press(&mut g, GbButton::A);
        assert!(g.party[0].moves.iter().any(|(m, _)| m == "CUT"), "HM01 taught CUT");
        assert_eq!(g.bag.count("HM01"), 1, "HM is never consumed");
        if let Some(m) = &g.menu {
            // gText_PkmnLearnedMove (the forget flow's combined message).
            assert!(m.message.contains("learned CUT"), "{}", m.message);
        }
    }

    /// Cut tree: blocked without CUT, falls with it — and grows back on the
    /// next map load, because the tree's own `FLAG_TEMP_1x` is what the cut
    /// sets (`EventScript_CutTree` → `removeobject`) and every map loader wipes
    /// the temp block (`ClearTempFieldEventData`, M567).
    ///
    /// Since M808 the tree is driven by the corpus script itself (the boulder's
    /// shape from M773): the badge gate, the party check, the YES/NO, the
    /// "used CUT" line, the fall and the `removeobject` are all
    /// `EventScript_CutTree`'s (data/scripts/field_moves.inc:1-41).
    #[test]
    fn cut_tree_falls_with_cut() {
        let mut g = game_on("CeruleanCity", 26, 33);
        // Without CUT: blocked and refused.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (26, 33), "tree blocks");
        // The script's own badge gate: no BOULDERBADGE, no question — the hint
        // box (`EventScript_CantCutTree`), not a cut.
        press(&mut g, GbButton::A);
        let hint = field082_registered_text(&g).unwrap_or_default();
        assert!(
            hint.contains("looks like it can be CUT"),
            "the badge gate answers: {hint:?}"
        );
        assert!(g.script_run.is_some(), "the corpus script is the one running");
        close_dialogue(&mut g);
        field082_finish(&mut g, "CUT refusal must release before the next interaction");
        assert_ne!(g.flags.get("FLAG_TEMP_13"), Some(true), "no badge, no fall");
        // Give the lead CUT (the S.S. Anne captain scenario) and the badge the
        // gate wants.
        g.party[0].moves.push(("CUT".to_string(), 10));
        g.set_flag("FLAG_BADGE02_GET");
        press(&mut g, GbButton::A);
        let ask = field082_registered_text(&g).unwrap_or_default();
        assert!(ask.contains("Would you like to CUT it?"), "the YES/NO asks: {ask:?}");
        // The whole scene: YES → "… used CUT!" → the fall → `removeobject`.
        let lines = page_out(&mut g, 400);
        assert!(
            lines.iter().any(|l| l.contains("used CUT!")),
            "the buffer commands wrote the mon and the move: {lines:?}"
        );
        assert_eq!(
            g.flags.get("FLAG_TEMP_13"),
            Some(true),
            "the tree's own flag is up"
        );
        assert!(
            !on_field(&g).any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "`removeobject` took the tree off the map"
        );
        // Tree gone: walk through.
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (26, 32), "path open after cutting");
        // Out and back in: the temp block is wiped, so the tree is back — the
        // ROM's own behaviour for HM obstacles.
        g.enter_map("CeruleanCity", 26, 33);
        assert_eq!(g.flags.get("FLAG_TEMP_13"), Some(false));
        assert!(
            on_field(&g).any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "the tree grew back with the map"
        );
    }

    /// M808：树/石倒下的那段动画是原作指令自己的（`cut_tree` =
    /// `MOVEMENT_ACTION_CUT_TREE`，src/event_object_movement.c:7163-7189）：
    /// `ANIM_REMOVE_OBSTACLE` 的四张消失图各 6 帧（`sAnim_TreeCut`，
    /// src/data/object_events/object_event_anims.h:869-875），随后 32 帧闪烁
    /// （`SetMovementDelay(sprite, 32)`，每帧翻转 `invisible`），闪完保持不可见。
    /// 对照：ROCK SMASH 的石头同一套动作，只有每张图的帧数不同（8，`:861-867`）。
    #[test]
    fn the_obstacle_plays_the_roms_removal_animation() {
        let mut g = game_on("CeruleanCity",26,33);
        let tree = g.npcs.iter().position(|n|n.active && n.is_cut_tree && n.tile()==(26,32)).unwrap();
        g.script_lock_all = true;
        g.start_movement(Some("EventScript_CutTree"), "Movement_CutTreeDown");
        for frame in 1..=59 {
            idle_frames(&mut g,1);
            let n=&g.npcs[tree];
            assert_eq!(n.animation.image,((frame-1)/6).min(3),"tree picture at frame {frame}");
            assert_eq!(n.sprite_invisible,frame>=27 && (frame%2==1 || frame>=58));
            assert_eq!(n.animation_error,None);
            if frame==58 {assert_eq!(g.held_state(ObjectSlotOwner::Npc(tree)),Some(HeldMovement::Running));}
            if frame==59 {assert_eq!(g.held_state(ObjectSlotOwner::Npc(tree)),Some(HeldMovement::Finished));}
        }
        idle_frames(&mut g,1);
        assert!(g.npcs[tree].sprite_invisible);
        assert!(!g.object_movement_pending(g.map.name(),g.npcs[tree].local_id_num));
    }

    #[test]
    fn native_obstacle_clock_matches_original_callback_and_animation_cpu() {
        use firered_data::movement::Instruction as I;
        let rows=include_str!("../../../../../docs/regression-obstacle-animation-rom/trace.csv");
        for (case,token,pic) in [("tree","OBJ_EVENT_GFX_CUT_TREE",6),("rock","OBJ_EVENT_GFX_ROCK_SMASH_ROCK",8)] {
            let mut g=game_on("CeruleanCity",26,33);g.script_lock_all=true;
            let i=g.npcs.iter().position(|n|n.active && n.is_cut_tree).unwrap();
            g.npcs[i].graphics_id=firered_data::object_graphics::ObjectGraphics::shared().num(token);
            assert!(g.npcs[i].graphics_id.is_some(),"{token}");
            g.npcs[i].inanimate=true;g.npcs[i].reset_animation();
            let slot=g.object_slot_for(ObjectSlotOwner::Npc(i)).unwrap();
            let mut task=MovementTask::new(Some(i),vec![I::ObstacleBreak { pic_frames:pic }]);
            task.object_slot=Some((slot,g.object_slot_generation[slot],g.object_pool_epoch));
            g.object_held[slot]=Some(HeldMovement::Running);g.movements.push(task);
            for row in rows.lines().skip(1).filter(|r|r.starts_with(case)) {
                let v:Vec<u32>=row.split(',').skip(1).map(|x|x.parse().unwrap()).collect();
                // Same scope as the CPU probe: object callback + animation,
                // before the field controller clears a completed engine hold.
                g.npcs[i].animation_advanced=false;
                let running=std::mem::take(&mut g.movements);
                g.movements=g.tick_movement_sprite_pass(running);
                if !g.npcs[i].animation_advanced {g.npcs[i].advance_animation(&g.vars);}
                let n=&g.npcs[i];let a=n.animation;let state=n.obstacle.unwrap();
                assert_eq!(g.object_invisible[slot] as u32,v[11],"native object flag at {case} callback {}",v[0]);
                let finished=g.held_state(ObjectSlotOwner::Npc(i))==Some(HeldMovement::Finished);
                assert_eq!([u32::from(a.number),u32::from(a.command),u32::from(a.delay),u32::from(a.loop_counter),
                    a.beginning as u32,a.ended as u32,a.paused as u32,u32::from(a.image),a.h_flip as u32,a.v_flip as u32,
                    n.sprite_invisible as u32,finished as u32,u32::from(state.phase),u32::from(state.delay)],
                    v[1..],"{case} callback frame {}",v[0]);
                assert_eq!(n.animation_error,None);
            }
        }
    }

    /// M809：队伍菜单里的秘传技（原作 `CursorCB_FieldMove`，
    /// src/party_menu.c:3905-3990）。两道门按原作的顺序：先是**徽章**
    /// （`FLAG_BADGE01_GET + 招式下标`，只有 ≤ WATERFALL 的七个是秘传技），
    /// 再是该招式的 `SetUpFieldMove_*` 看眼前有没有对象。端口把三种障碍接到原作
    /// 自己的 `EventScript_FldEff*` 上（脚本以眼前那个对象为 owner，就是原作的
    /// `gSpecialVar_LastTalked = localId`）。
    #[test]
    fn the_party_page_uses_the_roms_field_moves() {
        let mut g = game_on("CeruleanCity", 26, 33);
        g.party[0].moves.push(("CUT".to_string(), 10));
        press(&mut g, GbButton::Up); // face the tree at (26,32)
        // 没有 BOULDERBADGE：队伍页自己那行（`gText_CantUseUntilNewBadge`），
        // 树不动（`FLAG_BADGE01_GET + 1`，即 CUT 要的是第二枚徽章）。
        open_mon_menu(&mut g);
        assert_eq!(
            pick_mon_row(&mut g, "CUT").as_deref(),
            Some("This can't be used until a new\nBADGE is obtained.")
        );
        assert!(
            on_field(&g).any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "no badge, no cut"
        );
        // 拒绝之后页面留在原地，但**动作窗已经收掉**（M847：原作在那里
        // `PartyMenuRemoveWindow` 两扇窗、句子印在页面自己的条上，等 A 或 B
        // ——`Task_CancelAfterAorBPress`）；A 收走那句话，再进一次动作窗。
        assert!(matches!(
            g.menu.as_ref().map(|m| m.state.clone()),
            Some(crate::battle::MenuState::Party)
        ));
        press(&mut g, GbButton::A);
        assert!(g.menu.as_ref().map(|m| m.message.is_empty()).unwrap_or(false));
        // 有徽章但眼前没有树：CUT 自己的那行（`gText_NothingToCut`）。
        g.set_flag("FLAG_BADGE02_GET");
        let mut away = game_on("CeruleanCity", 20, 20);
        away.party[0].moves.push(("CUT".to_string(), 10));
        away.set_flag("FLAG_BADGE02_GET");
        open_mon_menu(&mut away);
        assert_eq!(pick_mon_row(&mut away, "CUT").as_deref(), Some("There's nothing to CUT."));
        // 有徽章、眼前有树：整段走原作脚本 (`EventScript_FldEffCut` →
        // `dofieldeffect` + `waitstate` + `EventScript_CutTreeDown`)。
        open_mon_menu(&mut g); // the refusal's page folded its window away (M847)
        assert_eq!(pick_mon_row(&mut g, "CUT"), None, "the page closes and the scene runs");
        assert!(g.menu.is_none(), "`Task_ClosePartyMenu`");
        let lines = page_out(&mut g, 400);
        assert!(
            !lines.iter().any(|l| l.contains("BADGE")),
            "the gate let it through: {lines:?}"
        );
        assert!(
            !on_field(&g).any(|n| n.is_cut_tree && n.tile() == (26, 32)),
            "`EventScript_CutTreeDown`'s `removeobject`"
        );
        assert_eq!(g.flags.get("FLAG_TEMP_13"), Some(true), "the tree's own flag");
    }

    /// M809：一张图上有**多棵**同标签的树时，`removeobject VAR_LAST_TALKED` 落到
    /// 哪一棵由 localId 决定 —— 原作里那是对象在本图对象表里的序号 + 1
    /// （`mapjson` 的编号，`objectEvent->localId = template->localId`，
    /// src/event_object_movement.c:1362；`gSpecialVar_LastTalked` 也存这个数）。
    /// Route 2 有四棵 `EventScript_CutTree`（对象表里的第 1/2/3/4 个），
    /// 砍第二棵时只有第二棵该倒。
    #[test]
    fn the_cut_tree_in_front_is_the_one_that_falls() {
        let mut g = game_on("Route2", 15, 68); // 两棵同标签树都在视野中，面向南边 (15,69)
        g.enter_map("Route2", 15, 68);
        g.party[0].moves.push(("CUT".to_string(), 10));
        g.set_flag("FLAG_BADGE02_GET");
        let trees = |g: &FireRedGame| {
            on_field(g)
                .filter(|n| n.is_cut_tree)
                .map(|n| n.tile())
                .collect::<Vec<_>>()
        };
        assert_eq!(g.npcs.iter().filter(|n| n.is_cut_tree).count(), 5, "all five templates remain");
        assert_eq!(trees(&g).len(), 2, "only the two nearby events are spawned");
        // 机制本身：脚本标签在这张图上是**多义**的（按它找会落到第 1 棵），
        // localId 数字才唯一（对象表里的第 2 个 = 数字 2）。
        assert_eq!(
            g.scene_object("EventScript_CutTree"),
            Some(0),
            "the label alone is ambiguous here"
        );
        assert_eq!(g.scene_object("2"), Some(1), "the localId number is not");
        press(&mut g, GbButton::Down); // face the tree at (15,69)
        press(&mut g, GbButton::A);
        page_out(&mut g, 400);
        let left = trees(&g);
        assert!(!left.contains(&(15, 69)), "the tree in front fell: {left:?}");
        for t in [(16, 62), (11, 13), (18, 26)] {
            g.teleport(t.0, t.1 + 1);
            g.respawn_objects_for_camera(true);
            assert!(trees(&g).contains(&t), "a tree with the same script label fell too: {t:?}");
        }
        // Route2 (6,85) is a clone of Viridian localId 8, not an
        // ordinary tree. Native TemplateIsObstacleAndWithinView prevents
        // that clone spawning beside the player; its flag was not cut.
        g.teleport(6, 86);
        g.respawn_objects_for_camera(true);
        let clone = g.npcs.iter().find(|n| n.object_map == "ViridianCity" && n.local_id_num == 8).unwrap();
        assert_eq!(clone.home, (6, 85));
        assert!(!clone.active);
        assert_ne!(g.flags.get(clone.object_flag.as_deref().unwrap()), Some(true));
        // 旗标也说同一件事：第二棵的是 `FLAG_TEMP_13`（map.json 的字段）。
        assert_eq!(g.flags.get("FLAG_TEMP_13"), Some(true), "the felled tree's flag");
        assert_ne!(g.flags.get("FLAG_TEMP_14"), Some(true), "the first tree's flag");
    }

    /// M810：推石头那一幕是原作的小场景（`Task_BumpBoulder`，
    /// src/field_player_avatar.c:1400-1456），不是瞬移——玩家原地踏步 16 帧
    /// （`GetWalkInPlaceNormalMovementAction`），**石头自己**按 `MOVE_SPEED_SLOWER`
    /// 走一格（24 帧），它离开的那格冒一团 `FLDEFF_DUST` 尘土（三张 16x8、每张
    /// 8 帧）并响 `SE_M_STRENGTH`；落点结算（持久化、落洞、开关）在动作结束后
    /// （`DoBoulderFinish`）。
    #[test]
    fn the_push_is_the_roms_own_little_scene() {
        let mut g = game_on("MtEmber_Exterior", 21, 45);
        g.party[0].moves.push(("STRENGTH".to_string(), 10));
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        step(&mut g, GbButton::Right, 3); // the push starts
        let push = g.boulder_push.clone().expect("the push is in flight");
        let i = push.npc;
        assert_eq!((push.fx, push.fy, push.nx, push.ny), (22, 45, 23, 45));
        // The boulder is *mid-step*: past the tile it left, short of the one it
        // is heading for (the ROM's own 24-frame walk), and the landing's
        // bookkeeping has not happened yet.
        let px = g.npcs[i].px;
        assert!(
            px > 22.0 * MT as f32 && px < 23.0 * MT as f32,
            "the boulder slides one tile at MOVE_SPEED_SLOWER: {px}"
        );
        assert!(g.boulder_moves.is_empty(), "the landing waits for the step");
        // The dust puff is up on the tile the boulder is leaving, at the ROM's
        // own offset (8px right, 12px down) and on its first picture.
        let dust = g.dust.last().expect("`FldEff_Dust` goes off with the push");
        assert_eq!((dust.tx, dust.ty), (22, 45));
        assert!(dust.frame < 8, "the first of the three pictures: {}", dust.frame);
        // …the player walks in place for sixteen frames, and the cue is the
        // strength one.
        assert!(native_player_in_place(&g).is_some(), "the player walks in place");
        assert_eq!(
            native_player_in_place(&g).map(|(d, _)| d),
            Some(Direction::Right),
            "facing the boulder"
        );
        assert!(
            g.sfx.se_busy_until().is_some(),
            "`PlaySE(SE_M_STRENGTH)` is on the bus"
        );
        // Eight frames a picture, three of them, then the sprite goes; the
        // player's own sixteen-frame step ends before the boulder's 24.
        pump_frames(&mut g, 8);
        assert_eq!(
            g.dust.last().map(|d| u32::from(d.animation.command())),
            Some(1),
            "the second picture at eight frames"
        );
        pump_frames(&mut g, 8);
        assert!(native_player_in_place(&g).is_none(), "`DoBoulderDust` is sixteen frames");
        assert!(!g.dust.is_empty(), "the puff outlives the player's step");
        pump_frames(&mut g, 10);
        assert!(g.dust.is_empty(), "the end command and following callback release the puff");
        // The landing comes with the last frame of the boulder's own step.
        wait_for_the_push(&mut g);
        assert_eq!(g.npcs[i].tile(), (23, 45), "the boulder sits on the new tile");
        assert_eq!(g.npcs[i].home, (22, 45), "Strength retains native initialCoords");
        assert!(g.boulder_moves.iter().any(|b| {
            b.map == "MtEmber_Exterior" && (b.x, b.y, b.nx, b.ny) == (22, 45, 23, 45)
        }));
    }

    /// M995：高草晃动（`FLDEFF_TALL_GRASS`）。原作在对象事件**开始迈步**的那一帧、
    /// 在它**走进的那一格**（`currentCoords` —— `InitNpcForMovement` 先把坐标挪到
    /// 目标格，`DoGroundEffects_OnBeginStep` 才读它；`GroundEffect_StepOnTallGrass`，
    /// src/event_object_movement.c:8456-8470）生成：16x16 的图、偏移 (8,8)、
    /// 每张 10 帧共 5 张（`sAnim_TallGrass` = `FRAME(1,10)…FRAME(0,10) END`）。
    ///
    /// 真机实测（`/tmp/m995/`，docs/regression-m995 §1）：生成帧的精灵
    /// `data[1..2]` 正是**目标格**（玩家 `cur` = (19,14)、`prev` = (19,13) 的那一帧，
    /// 精灵落在 (19,14)），图号 0→1→2→3→4 各 10 帧（f162-f211 的 `animCmdIndex`/
    /// `delay` 逐帧表），第 50 帧 `animEnded`，之后只要人不走开就**一直停在原地**
    /// （原作的 `data[7]` 没置起来）。
    #[test]
    fn a_step_into_tall_grass_rustles_the_tile_it_enters() {
        // (10,10) 是 Route 1 的草丛（行 6-10、列 10-21），从南边 (10,11) 迈上去。
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let from = g.actor.tile();
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.actor.tile(), (10, 10), "the step began: the actor is on the tile it entered");
        assert_eq!(g.grass_rustles.len(), 1, "one rustle, the frame the step begins");
        let r = &g.grass_rustles[0];
        assert_eq!(
            (r.tx, r.ty),
            (10, 10),
            "the rustle is on the tile being entered, not the one being left ({from:?})"
        );
        assert_eq!(r.frame, 1, "BeginAnim ran in the birth frame");
        assert!(!r.flag && !r.spawn, "the step variant (`data[7] = 0`)");
        assert_eq!(FireRedGame::grass_rustle_picture(r), 1, "`FRAME(1, 10)`");
        assert_eq!(r.owner, RustleOwner::Player);
    }

    /// 每个图 10 帧、顺序 1→2→3→4→0（`sAnim_TallGrass`），整段 50 帧；播完
    /// **不消失**——只要对象事件还站在这一格（或刚从它上面走开），原作的精灵就一直
    /// 挂着（`data[7]` 没置起来，`UpdateTallGrassFieldEffect` 的第三个停止条件不成立）。
    #[test]
    fn the_rustle_runs_its_pictures_ten_frames_apart_and_stays_until_the_walker_leaves() {
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input); // the step into (10,10) begins; the rustle appears
        let picture = |g: &FireRedGame| g.grass_rustles.first().map(FireRedGame::grass_rustle_picture);
        assert_eq!(picture(&g), Some(1), "the first command's picture");
        // 玩家走完这一步就停在草叶上（不再按键）——晃动的钟自己走。
        pump_frames(&mut g, 9);
        assert_eq!(picture(&g), Some(1), "still the first picture on frame 9");
        pump_frames(&mut g, 1);
        assert_eq!(picture(&g), Some(2), "the second picture on frame 10");
        pump_frames(&mut g, 20);
        assert_eq!(picture(&g), Some(4), "the fourth on frame 30");
        pump_frames(&mut g, 10);
        assert_eq!(picture(&g), Some(0), "and the sheet's first on frame 40");
        pump_frames(&mut g, 10);
        assert_eq!(
            g.grass_rustles.len(),
            1,
            "fifty frames in the anim has ended (`animEnded`), but the walker is still \
             standing on the tile: the sprite holds its last picture"
        );
        assert!(!g.grass_rustles[0].flag, "`data[7]` is still FALSE");
    }

    /// 「离开后再播完就停」：对象事件既不在这一格、也不是刚从它上面走开
    /// （`currentCoords`/`previousCoords` 都不等于它）时 `data[7] = TRUE`；精灵
    /// 撑到动画自己播完（`data[7] && sprite->animEnded`）才停
    /// （`UpdateTallGrassFieldEffect`，src/field_effect_helpers.c:292-332）。
    #[test]
    fn the_rustle_stops_once_the_walker_has_left_and_the_shake_is_over() {
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input); // into (10,10): the rustle
        assert_eq!(g.grass_rustles.len(), 1);
        // 走完这一步（上面已经花掉一帧），再往南走两格 —— 行 11、12 是普通地面，
        // 一路只留下这一个晃动。
        step(&mut g, GbButton::Down, STEP - 1);
        assert_eq!(g.actor.tile(), (10, 10), "standing on the rustled tile");
        assert_eq!(g.grass_rustles.len(), 1, "still standing on it");
        assert!(!g.grass_rustles[0].flag, "…and no flag: the walker is on the tile");
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.actor.tile(), (10, 11), "left it: prev is (10,10)");
        assert_eq!(g.grass_rustles.len(), 1, "plain ground takes no rustle");
        assert!(
            g.grass_rustles[0].flag,
            "the step's own frame *is* the landing (`ShiftStillObjectEventCoords` runs \
             inside `UpdateMovementNormal`), so the flag is already up — M1002 moved the \
             owner half of this pass after the walkers' own movement, the way the ROM's \
             sprite callback (which runs after the object events') sees it"
        );
        // 落地那一帧（`ShiftStillObjectEventCoords`，src/event_object_movement.c:
        // 2294-2297，`UpdateMovementNormal` :5339 在落地那一帧调它）prev 就收成
        // cur，这一格不再是"刚走开的那格" ⇒ `data[7]` 当帧置起（M1001 修正：M995
        // 原来记成"下一格走开才置起"；M1002 又把这一半挪到走路人的移动之后，
        // 落地那一帧本身就对上了）。晃动随后撑到动画自己播完。
        pump_frames(&mut g, STEP);
        assert_eq!(g.actor.tile(), (10, 11), "standing on the tile he entered");
        assert!(g.grass_rustles[0].flag, "the step landed: `data[7] = TRUE`");
        // 动画还剩多少帧就撑多少帧（它是从第 0 帧开始数的）。
        let left = 52 - g.grass_rustles[0].frame;
        assert!(left > 0, "the anim is not over yet: {left} frames left");
        pump_frames(&mut g, left - 1);
        assert_eq!(
            g.grass_rustles.len(),
            1,
            "still up one frame before the anim's own end"
        );
        pump_frames(&mut g, 1);
        assert!(g.grass_rustles.is_empty(), "`data[7] && animEnded` stops it");
    }

    /// M1002：晃动的"主人那一半"（`previousCoords` 的收拢与 `data[7]`）跑在走路人
    /// 移动**之后**——`UpdateTallGrassFieldEffect` 是精灵回调，`AnimateSprites`
    /// 先跑对象事件（精灵号小的）再跑场地效果（建在数组末尾的），所以它读到的是
    /// 这一帧的步刚写好的坐标。旧口径把整趟 tick 放在步之前，走路人**落地那一帧**
    /// 收不掉上一格的晃动，要晚一帧 —— 真机 `field_grass` f15 的 30 px 就是这么来的
    /// （docs/regression-m1002 §1）。
    ///
    /// 这一条把相位钉死：站着不动的那格出生版晃动的动画早就播完（`animEnded`），
    /// 于是 `data[7]` 一在**落地那一帧**置起，精灵就在**下一帧**从场上消失。
    #[test]
    fn a_rustle_on_the_tile_a_step_left_goes_the_frame_after_the_landing() {
        let mut g = game_on("Route1", 12, 7);
        g.actor.set_facing(Direction::Down);
        // 换图落在草上的那支（出生版）：动画只有第五条命令的十帧。
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        pump_frames(&mut g, GRASS_RUSTLE_FRAMES + 1);
        assert_eq!(g.grass_rustles.len(), 1, "the sprite holds while he stands on it");
        assert!(!g.grass_rustles[0].flag, "…and no flag while he is on the tile");
        let mut flag_frame = None;
        let mut gone_frame = None;
        for f in 1..=(STEP + 2) {
            let mut input = InputState::new();
            input.press(GbButton::Down); // step south, off the rustled tile
            input.begin_frame();
            g.update(&input);
            // The step south enters (12,8) — tall grass too — so the *list* never
            // empties: track this one tile's sprite.
            let left_tile = g.grass_rustles.iter().find(|r| (r.tx, r.ty) == (12, 7));
            match (left_tile.map(|r| r.flag), left_tile.is_none()) {
                (Some(true), false) if flag_frame.is_none() => flag_frame = Some(f),
                (_, true) if gone_frame.is_none() => gone_frame = Some(f),
                _ => {}
            }
        }
        // The walk's own 16 frames: the landing is the 16th, so both numbers are
        // absolute — an owner pass run *before* the step slips them both by one.
        assert_eq!(
            flag_frame,
            Some(STEP),
            "`data[7]` goes up on the landing frame itself (the step's own 16th)"
        );
        assert_eq!(
            gone_frame,
            Some(STEP + 1),
            "…and the sprite is gone on the frame after it (`data[7] && animEnded` \
             reads the flag the previous frame set)"
        );
    }

    /// 停止条件之二：那一格不再是高草（`!MetatileBehavior_IsTallGrass`）就立刻停。
    #[test]
    fn a_rustle_stops_when_its_tile_is_no_longer_tall_grass() {
        let mut g = game_on("Route1", 10, 11);
        g.actor.set_facing(Direction::Up);
        let mut input = InputState::new();
        input.press(GbButton::Up);
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.grass_rustles.len(), 1);
        let sprite_id = g.grass_rustles[0].sprite_id;
        // 把这一格改成普通地面（原作里 `setmetatile` 会做的事）。
        let block = g.map.block_at(10, 10) & 0x03FF;
        assert_ne!(block, 0, "a grass metatile");
        g.map.set_block(10, 10, 0);
        pump_frames(&mut g, 1);
        assert!(
            g.grass_rustles.is_empty(),
            "the tile is plain ground now: `FieldEffectStop` on the next pass"
        );
        assert_eq!(g.field_sprite_slots[usize::from(sprite_id)], None);
    }

    /// NPC 也一样：原作对**任何**对象事件都跑同一套地面效果。Route 1 的男孩
    /// （`MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT`，范围 1）就站在 (19,16) 的草叶上，
    /// 他左右晃的时候每迈一步都要晃那格草。
    #[test]
    fn an_npc_stepping_into_tall_grass_rustles_it_too() {
        let mut g = game_on("Route1", 10, 6);
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden && n.tile() == (19, 16))
            .expect("Route 1's wandering boy is in the grass");
        let mut rustled = None;
        for _ in 0..900 {
            let before = g.npcs[i].tile();
            idle_frames(&mut g, 1);
            let after = g.npcs[i].tile();
            if after != before {
                rustled = Some(after);
                break;
            }
        }
        let after = rustled.expect("the boy's own wander takes a step within a few hundred frames");
        assert!(
            g.grass_rustles
                .iter()
                .any(|r| r.owner == RustleOwner::Npc(i) && (r.tx, r.ty) == after),
            "his step into {after:?} rustled that tile: {:?}",
            g.grass_rustles
                .iter()
                .map(|r| (r.tx, r.ty))
                .collect::<Vec<_>>()
        );
    }

    /// 名次问题（M1004）：`a` 是否画在 `b` **前面**。原作的顺序由
    /// [`FireRedGame::field_sprite_order`] 给出（列表头 = OAM 0 号 = 最前），端口
    /// 反着画这趟表。
    fn drawn_in_front(g: &FireRedGame, a: FieldSprite, b: FieldSprite) -> bool {
        let cam_y = g.camera.position.y.round() as i32;
        let order = g.field_sprite_order(cam_y);
        let ia = order
            .iter()
            .position(|s| *s == a)
            .expect("the first sprite is in the field's pass");
        let ib = order
            .iter()
            .position(|s| *s == b)
            .expect("the second sprite is in the field's pass");
        ia < ib
    }

    /// 一名 NPC 的精灵框与一只晃动的框相比，画面上谁的颜色在
    /// （M1001 的逐像素证据：`covered` = NPC 赢的像素数，`visible` = 草叶赢的）
    /// ——只在**两边都不透明**的地方数，框不相交时两个都是 0。
    fn rustle_vs_npc_pixels(
        g: &FireRedGame,
        npc_index: usize,
        r: &GrassRustle,
        fb: &FrameBuffer,
    ) -> (usize, usize) {
        let cam_x = g.camera.position.x.round() as i32;
        let cam_y = g.camera.position.y.round() as i32;
        let npc = &g.npcs[npc_index];
        let native = npc.graphics_id.map(|id| firered_data::object_pictures::ObjectPictures::shared()
            .get(id, &g.vars, npc.animation.image).expect("current native NPC picture"));
        let sheet = native.unwrap_or_else(|| &g.sprites.iter()
            .find(|(name, _)| *name == npc.sprite_name).expect("legacy NPC sheet").1);
        let (frame, hflip) = if native.is_some() { (0, npc.animation.h_flip) }
            else { g.npc_sheet_frame(npc, sheet) };
        let (fw, fh) = sheet.frame_size();
        let (sx, sy) = (
            (npc.px + if native.is_some() { (16.0 - fw as f32) / 2.0 } else { 0.0 }).round() as i32 - cam_x,
            npc.py.round() as i32 - cam_y - sheet.lift(),
        );
        let (rx, ry) = (r.tx * MT - cam_x, r.ty * MT - cam_y);
        let picture = FireRedGame::grass_rustle_picture(r);
        let gfx = firered_data::field_effects_gen::TALL_GRASS_GFX;
        let pal = firered_data::field_effects_gen::TALL_GRASS_PALETTE;
        let (mut covered, mut visible) = (0, 0);
        for gy in 0..16i32 {
            for gx in 0..16i32 {
                let o = picture * GRASS_RUSTLE_FRAME_BYTES + (gy as usize * 16 + gx as usize) / 2;
                let b = gfx[o];
                let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
                if v == 0 {
                    continue; // the picture is transparent here
                }
                let (fx, fy) = (rx + gx - sx, ry + gy - sy);
                if fx < 0 || fy < 0 || fx >= fw as i32 || fy >= fh as i32 {
                    continue;
                }
                let src_fx = if hflip { fw - 1 - fx as usize } else { fx as usize };
                let c = sheet.pixel(frame, src_fx, if native.is_some() && npc.animation.v_flip { fh - 1 - fy as usize } else { fy as usize });
                if c.a == 0 {
                    continue; // the walker is transparent here: the blades show
                }
                let got = fb
                    .get_pixel((rx + gx) as u32, (ry + gy) as u32)
                    .map(|p| (p.r, p.g, p.b));
                if got == Some((c.r, c.g, c.b)) {
                    covered += 1;
                } else if got == Some((pal[v as usize][0], pal[v as usize][1], pal[v as usize][2])) {
                    visible += 1;
                }
            }
        }
        (covered, visible)
    }

    #[test]
    fn grass_rustle_follows_local_identity_across_runtime_recreation() {
        let mut g = game_on("Route1", 17, 16);
        let boy = g.npcs.iter().position(|n| n.active && n.tile() == (19, 16)).unwrap();
        let tile = g.npcs[boy].tile();
        g.clear_grass_rustles();
        g.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(boy), true);
        assert_eq!(g.grass_rustles.len(), 1);
        let identity = g.grass_rustles[0].identity;
        let sprite_id = g.grass_rustles[0].sprite_id;
        let mut replacement = g.npcs[boy].clone();
        replacement.hidden = true;
        g.deactivate_object(boy);
        let new_handle = g.npcs.len();
        g.npcs.push(replacement);
        g.tick_grass_rustles();
        g.tick_grass_rustle_owners();
        assert_eq!(g.grass_rustles[0].owner, RustleOwner::Npc(new_handle));
        assert_eq!(g.grass_rustles[0].identity, identity);
        assert!(!g.grass_rustles[0].flag);
        // Spawn-on-grass deduplication also uses identity, not the old handle.
        g.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(new_handle), true);
        assert_eq!(g.grass_rustles.len(), 1);
        // Same local ID on another map cannot keep the original effect alive.
        g.npcs[new_handle].object_map = "Route2".into();
        g.tick_grass_rustles();
        assert!(g.grass_rustles.is_empty());
        assert_eq!(g.field_sprite_slots[usize::from(sprite_id)], None);
        g.npcs[new_handle].object_map = "Route1".into();
        g.tick_grass_rustles();
        assert!(g.grass_rustles.is_empty(), "missing-object callback permanently stopped it");
    }

    #[test]
    fn grass_rustle_does_not_follow_a_reused_object_slot() {
        let mut g = game_on("Route1", 17, 16);
        let boy = g.npcs.iter().position(|n| n.active && n.tile() == (19, 16)).unwrap();
        let tile = g.npcs[boy].tile();
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(boy)).unwrap();
        let mut replacement = g.npcs[boy].clone();
        replacement.local_id_num = 99;
        g.clear_grass_rustles();
        g.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(boy), false);
        g.deactivate_object(boy);
        let new_handle = g.spawn_runtime_npc(replacement).unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(new_handle)), Some(slot));
        g.tick_grass_rustles();
        assert!(g.grass_rustles.is_empty(), "other identity in the same physical slot is not the owner");
    }

    #[test]
    fn hiding_the_player_does_not_destroy_its_tall_grass_effect() {
        let mut g = game_on("Route1", 12, 7);
        g.clear_grass_rustles();
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        g.player_script_hidden = true;
        for _ in 0..60 {
            g.tick_grass_rustles();
            g.tick_grass_rustle_owners();
        }
        assert_eq!(g.grass_rustles.len(), 1);
        assert!(!g.grass_rustles[0].flag, "active invisible player still occupies the grass tile");
        g.actor.place(12, 8, Direction::Down);
        g.tick_grass_rustle_owners();
        assert!(g.grass_rustles[0].flag);
        g.tick_grass_rustles();
        assert!(g.grass_rustles.is_empty(), "animation ended and both coordinates left the tile");
    }

    /// NPC 那一半的遍历（M1001）：原作 `UpdateGrassFieldEffectSubpriority` 的循环
    /// 覆盖**所有活动对象事件**，玩家是 0 号、NPC 紧随其后、命中即 `break`，
    /// 所以一只自己迈步踩进草里的 NPC 也能"接住"那一格的晃动。
    ///
    /// 真机逐帧（`/tmp/m1001/probe/npc_ranks2.log` f0027-f0037）：1 号道路的男孩
    /// 从 (19,16) 迈到 (18,16)，新晃动 `sub=131` 对男孩的 `sub=128` —— 晃动人
    /// 身后；第一条命令的 `+4` 一过（f0038），晃动落到 `127`，就变成**草在人前**。
    /// 两段都逐像素验：前者男孩盖住草叶，后者草叶盖住他的腿。
    #[test]
    fn an_npcs_own_step_rustle_goes_behind_it_then_moves_in_front() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 17, 16);
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden && n.tile() == (19, 16))
            .expect("Route 1's wandering boy is in the grass");
        isolate_npc_ai(&mut g, i);
        // Pin raw zero for a reproducible shared-RNG depth scene. Detect
        // movement issuance rather than direction-dependent tile rounding.
        g.rng = EncounterRng::from_native_state(0);
        let mut stepped = None;
        for _ in 0..900 {
            idle_frames(&mut g, 1);
            if let Some(target) = g.npcs[i].walking_to {
                stepped = Some(target); // action issuance, not direction-dependent tile rounding
                break;
            }
        }
        let tile = stepped.expect("the boy's own wander takes a step within a few hundred frames");
        let idx = g
            .grass_rustles
            .iter()
            .position(|r| r.owner == RustleOwner::Npc(i) && (r.tx, r.ty) == tile)
            .expect("his step rustled the tile he walked into");
        assert!(
            g.grass_rustles[idx].frame < GRASS_RUSTLE_FRAMES,
            "the step's own frame: the anim's first command"
        );
        // 第一条命令：`+4` 让晃动落在男孩身后（真机 131 > 128）。
        assert!(
            !drawn_in_front(&g, FieldSprite::Rustle(idx), FieldSprite::Npc(i)),
            "the first command's +4 hands the rustle to the walker (ROM: 131 vs 128)"
        );
        // 玩家那一半单独说什么都不管用：这里它给的是"草在人后"，而 M1004 起玩家
        // 也进了同一趟名次（他站在上一格 ⇒ 名次更大 ⇒ 更靠后）。
        assert!(
            !g.rustle_in_front_of_the_player(&g.grass_rustles[idx]),
            "the player half alone would put the blades behind him"
        );
        // 迈步的那一瞬他的精灵还大半在旧格上（`px` 只挪了 1px），所以再走几帧等
        // 人影压到那一格上——`+4` 的十帧还没过，名次不变。
        pump_frames(&mut g, 6);
        let idx = g
            .grass_rustles
            .iter()
            .position(|r| r.owner == RustleOwner::Npc(i) && (r.tx, r.ty) == tile)
            .expect("the step's rustle is still up");
        assert!(g.grass_rustles[idx].frame < GRASS_RUSTLE_FRAMES, "still the first command");
        assert!(!drawn_in_front(&g, FieldSprite::Rustle(idx), FieldSprite::Npc(i)));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let (covered, visible) = rustle_vs_npc_pixels(&g, i, &g.grass_rustles[idx], &fb);
        assert!(
            covered > 0,
            "the boy's own pixels are the ones on screen (his sprite covers the tile)"
        );
        assert_eq!(visible, 0, "…and not one blade shows through him");
        // 十帧过去（他这一步也走完了）：`+4` 没了，基准名次把草顶回人前
        // （真机 f0038 起 127 < 128）。
        pump_frames(&mut g, 2 * GRASS_RUSTLE_FRAMES);
        let idx = g
            .grass_rustles
            .iter()
            .position(|r| r.owner == RustleOwner::Npc(i) && (r.tx, r.ty) == tile)
            .expect("he is standing on the tile: `data[7]` keeps the sprite up");
        assert!(
            drawn_in_front(&g, FieldSprite::Rustle(idx), FieldSprite::Npc(i)),
            "past the first command the base rank puts the rustle in front of him"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let (covered, visible) = rustle_vs_npc_pixels(&g, i, &g.grass_rustles[idx], &fb);
        assert!(visible > 0, "the blades are drawn over his legs now");
        assert_eq!(covered, 0, "…and no walker pixel shows where the blades are");
    }

    /// 玩家与 NPC 同时在场时的名次（M1001 的台子，M1004 改用同一趟顺序判定）：
    /// 原作的**名次**永远先问玩家（0 号、命中即 `break`），一只站在晃动下面一格的
    /// NPC 会被原作那趟遍历"顶"到 `linkedSprite->subpriority + 2`，于是那只 NPC 盖住
    /// 草叶。
    ///
    /// 这一支：晃动的框与玩家不重叠（玩家在上一格），NPC 站在它**下面一格** ⇒ 那只
    /// NPC 盖住草叶。把 NPC 挪走，同一只晃动就回到"草叶全露"的样子。
    #[test]
    fn an_npc_below_the_rustle_covers_it_even_with_the_player_on_the_scene() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1", 10, 9);
        // 手工搭台子（M997 的 rank 测试同样这么起手）：一格"刚走上来"的晃动落在
        // (10,10)，玩家留在上面一格 (10,9) —— 两块框不重叠。
        g.spawn_grass_rustle(10, 10, (10, 10), RustleOwner::Player, false);
        let idx = g
            .grass_rustles
            .iter()
            .position(|r| (r.tx, r.ty) == (10, 10))
            .expect("the rustle on the tile below the player");
        assert!(
            !FireRedGame::walker_overlaps_rustle(&g.grass_rustles[idx], 10 * MT, 9 * MT),
            "the player's own box and the rustle's do not share a pixel"
        );
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden)
            .expect("a visible NPC to stand below the rustle");
        // 把男孩挪到 (10,11)（晃动下面一格）——原作那一顶的条件
        // （`walker_hands_rustle_to`：同一列、`py > yhi`）。
        g.npcs[i].walking_to = None;
        g.npcs[i].script_step = false;
        g.npcs[i].px = 10.0 * MT as f32;
        g.npcs[i].py = 11.0 * MT as f32;
        g.npcs[i].home = (10, 11);
        g.npcs[i].facing = Direction::Up;
        assert!(
            FireRedGame::walker_hands_rustle_to(&g.grass_rustles[idx], 10 * MT, 11 * MT),
            "standing a row below: the walker takes the rustle (src/field_effect_helpers.c:1398-1420)"
        );
        assert!(
            !drawn_in_front(&g, FieldSprite::Rustle(idx), FieldSprite::Npc(i)),
            "…so the lift puts the rustle behind him, and that NPC covers it"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let (covered, visible) = rustle_vs_npc_pixels(&g, i, &g.grass_rustles[idx], &fb);
        assert!(covered > 0, "the NPC's sprite covers the blades");
        assert_eq!(visible, 0, "…and not one blade shows through him");
        // 他消失（`removeobject` 那一半）：那趟名次里就没有他了，草叶全露。
        g.npcs[i].hidden = true;
        let cam_y = g.camera.position.y.round() as i32;
        assert!(
            !g.field_sprite_order(cam_y).contains(&FieldSprite::Npc(i)),
            "a hidden NPC is not in the field's pass any more"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let (covered, visible) = rustle_vs_npc_pixels(&g, i, &g.grass_rustles[idx], &fb);
        assert_eq!(covered, 0, "no NPC pixel is in the way any more");
        assert!(visible > 0, "the blades are back on screen");
    }

    /// 玩家与一名 NPC 的精灵框相比，画面上谁的颜色在（M1004 的逐像素证据，口径同
    /// [`rustle_vs_npc_pixels`]）：只在**两边都不透明**的地方数，返回
    /// `(玩家赢的像素数, NPC 赢的像素数, 两边同色的像素数)`。
    fn player_vs_npc_pixels(
        g: &FireRedGame,
        npc_index: usize,
        fb: &FrameBuffer,
    ) -> (usize, usize, usize) {
        let cam_x = g.camera.position.x.round() as i32;
        let cam_y = g.camera.position.y.round() as i32;
        let npc = &g.npcs[npc_index];
        let native = npc.graphics_id.map(|id| firered_data::object_pictures::ObjectPictures::shared()
            .get(id, &g.vars, npc.animation.image).expect("current native NPC picture"));
        let sheet = native.unwrap_or_else(|| &g.sprites.iter()
            .find(|(name, _)| *name == npc.sprite_name).expect("legacy NPC sheet").1);
        let (nframe, nhflip) = if native.is_some() { (0, npc.animation.h_flip) }
            else { g.npc_sheet_frame(npc, sheet) };
        let (fw, fh) = sheet.frame_size();
        let (nsx, nsy) = (
            (npc.px + if native.is_some() { (16.0 - fw as f32) / 2.0 } else { 0.0 }).round() as i32 - cam_x,
            npc.py.round() as i32 - cam_y - sheet.lift(),
        );
        let (pframe, phflip) = g.player_frame();
        let (psx, psy) = (
            g.actor.px().round() as i32 - cam_x,
            g.actor.py().round() as i32 - cam_y - MT + g.player_jump_z,
        );
        let (x0, y0) = (psx.max(nsx), psy.max(nsy));
        let (x1, y1) = (
            (psx + PLAYER_FRAME_W as i32).min(nsx + fw as i32),
            (psy + PLAYER_FRAME_H as i32).min(nsy + fh as i32),
        );
        let (mut player, mut other, mut same) = (0, 0, 0);
        for y in y0..y1 {
            for x in x0..x1 {
                let pfx = x - psx;
                let pfy = y - psy;
                let psrc = if phflip { PLAYER_FRAME_W as i32 - 1 - pfx } else { pfx };
                let pc = g.player.pixel(pframe, psrc as usize, pfy as usize);
                let nfx = x - nsx;
                let nfy = y - nsy;
                let nsrc = if nhflip { fw as i32 - 1 - nfx } else { nfx };
                let nc = sheet.pixel(nframe, nsrc as usize, if native.is_some() && npc.animation.v_flip { fh - 1 - nfy as usize } else { nfy as usize });
                if pc.a == 0 || nc.a == 0 {
                    continue;
                }
                if (pc.r, pc.g, pc.b) == (nc.r, nc.g, nc.b) {
                    same += 1;
                    continue;
                }
                let got = fb.get_pixel(x as u32, y as u32).map(|p| (p.r, p.g, p.b));
                if got == Some((pc.r, pc.g, pc.b)) {
                    player += 1;
                } else if got == Some((nc.r, nc.g, nc.b)) {
                    other += 1;
                }
            }
        }
        (player, other, same)
    }

    /// 玩家站在一名 NPC 的**正上方**时谁压谁（M1004）。
    ///
    /// 原作按 `SortSprites` 的 `(oam.priority, subpriority)` 排：两块都是
    /// 16x32 的对象精灵、`oam.priority` 都是 2，而名次随屏幕行递减 —— 玩家在上一格
    /// ⇒ 名次更大 ⇒ 画在**后面**，NPC 压住他的下半身。真机逐帧（玩家在女主人
    /// (8,4) 正上方 (8,3)、`/tmp/m1004/rom/mom_ranks2.log` f0122）：
    /// 玩家 `sub=136 / OAM 1 号`、女主人 `sub=134 / OAM 0 号`，重叠的 256 px 里
    /// **女主人赢 13..15 个、玩家赢 0..1 个**。
    ///
    /// 端口在 M1004 之前把玩家画在 NPC 块**之后**（= 永远在最前），这一支会画反。
    #[test]
    fn the_player_above_an_npc_is_drawn_behind_it() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown_PlayersHouse_1F", 8, 3);
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden && n.tile() == (8, 4))
            .expect("the player's mom stands at (8,4)");
        assert!(
            !drawn_in_front(&g, FieldSprite::Player, FieldSprite::Npc(i)),
            "standing a row above her: the higher walker ranks behind (ROM: 136 vs 134)"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let (player, other, same) = player_vs_npc_pixels(&g, i, &fb);
        assert!(other > 0, "her pixels are the ones on screen where the two overlap");
        assert_eq!(player, 0, "…and not one of his shows through her");
        assert!(same + other > 0, "the two boxes really do share opaque pixels");
    }

    /// 反过来的一支：玩家站在 NPC 的**正下方**——名次更小 ⇒ 他压住 NPC 的头顶。
    /// 真机（玩家在女主人正下方 (8,5)、`mom_ranks2.log` f0242）：玩家 `sub=136 /
    /// OAM 0 号`、女主人 `sub=138 / OAM 1 号`，重叠的 256 px 里**玩家赢 9 个、
    /// 女主人 0 个**（Pallet 的招牌小姐那一组是 16 比 0，同一条规则）。
    #[test]
    fn the_player_below_an_npc_is_drawn_in_front_of_it() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown_PlayersHouse_1F", 8, 5);
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden && n.tile() == (8, 4))
            .expect("the player's mom stands at (8,4)");
        assert!(
            drawn_in_front(&g, FieldSprite::Player, FieldSprite::Npc(i)),
            "standing a row below her: the lower walker ranks in front (ROM: 136 vs 138)"
        );
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let (player, other, same) = player_vs_npc_pixels(&g, i, &fb);
        assert!(player > 0, "his pixels are the ones on screen where the two overlap");
        assert_eq!(other, 0, "…and not one of hers shows through him");
        assert!(same + player > 0, "the two boxes really do share opaque pixels");
    }

    /// 左右两格：两块 16x32 的框**横着挨着、一个像素都不共享**（真机逐帧
    /// `mom_ranks2.log` f0188 玩家在女主人右侧一格、`lady.log` f0230 招牌小姐那一
    /// 组都是 0 px 重叠），所以名次在这里**看不出来**——两端都只能读序号。原作的
    /// 序号在这种"同一行"的并列上听上一帧的 `gSpriteOrder`（它只被
    /// `ResetAllSprites` 清过一次，src/sprite.c:855-864）：真机上左侧那一组是
    /// 小姐 1 号 / 玩家 2 号，右侧那一组反过来（玩家 1 号 / 小姐 2 号）——两次都
    /// 没有像素可看。端口用创建序兜底（玩家 0 号先建 ⇒ 并列时在前），并在这一支
    /// 里钉住"两块框不共享像素"这条硬事实。
    #[test]
    fn the_player_beside_an_npc_shares_no_pixel_and_ranks_by_creation_order() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 6, 8);
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden && n.script == "PalletTown_EventScript_SignLady")
            .expect("Pallet Town's sign lady is on the map");
        // 她站在哪一格由地图脚本决定（`starter_chosen` 把她挪到路口，M758），
        // 这里只按"玩家紧挨着她左右"搭台子。
        let (lx, ly) = g.npcs[i].tile();
        for (dx, side) in [(-1, "left of her"), (1, "right of her")] {
            g.teleport(lx + dx, ly);
            let cam_y = g.camera.position.y.round() as i32;
            let walker = FireRedGame::walker_subpriority(ly * MT, cam_y);
            assert_eq!(
                FireRedGame::walker_subpriority(g.actor.py().round() as i32, cam_y),
                walker,
                "the same screen row ⇒ the same rank ({side})"
            );
            assert_eq!(
                FireRedGame::walker_subpriority(g.npcs[i].py.round() as i32, cam_y),
                walker,
                "the NPC's own rank is the same number ({side})"
            );
            assert!(
                drawn_in_front(&g, FieldSprite::Player, FieldSprite::Npc(i)),
                "the tie falls to the port's creation order: the player's sprite first ({side})"
            );
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            let (player, other, same) = player_vs_npc_pixels(&g, i, &fb);
            assert_eq!(
                (player, other, same),
                (0, 0, 0),
                "the two 16-wide boxes touch but never share a pixel ({side})"
            );
        }
    }

    /// NPC 换图落在草上的出生版（M1001 收掉 M995 §4 的那一半）：地图加载时
    /// 每一个"在场上"的对象事件都从 `DoGroundEffects_OnSpawn`
    /// （src/event_object_movement.c:8721-8735，`triggerGroundEffectsOnMove`
    /// 在 :1359/:1938 置起）走一次，站在草上的就短晃一格。
    ///
    /// 真机：从城里走进 1 号道路的那一帧（`/tmp/m1001/probe/npc_spawn.log`），
    /// 男孩的对象事件在 f0162 出现、他的晃动隔一帧（f0163）就落在 (19,16)，
    /// `data[3] = 0x0213`（他的 localId 2 / mapNum 0x13）、`animCmdIndex = 4`
    /// （`SeekSpriteAnim(sprite, 4)`）、`data[7] = 0` —— 他站着，精灵就一直挂着
    /// （日志到 f0230 还在）。
    #[test]
    fn the_maps_npcs_get_their_own_spawn_rustle() {
        let mut g = game_on("Route1", 12, 7);
        // `game_on` 走的是 `FireRedGame::new`（不是一次换图）：按一次地图加载，
        // 让 `enter_map` 的钩子跑起来。
        g.enter_map("Route1", 12, 7);
        let i = g
            .npcs
            .iter()
            .position(|n| !n.hidden && n.tile() == (19, 16))
            .expect("Route 1's wandering boy is in the grass");
        let r = g
            .grass_rustles
            .iter()
            .find(|r| r.owner == RustleOwner::Npc(i))
            .expect("the map load rustled his tile");
        assert_eq!((r.tx, r.ty), (19, 16), "on the tile he stands on");
        assert!(
            r.spawn && !r.flag,
            "the shortened variant (`SeekSpriteAnim(sprite, 4)`) with `data[7] = 0`"
        );
        assert_eq!(
            FireRedGame::grass_rustle_picture(r),
            0,
            "…which is picture 0"
        );
        // 玩家自己那一格照旧（`DoGroundEffects_OnSpawn` 的两半都在）。
        assert!(
            g.grass_rustles
                .iter()
                .any(|r| r.owner == RustleOwner::Player && (r.tx, r.ty) == (12, 7) && r.spawn),
            "the player's own spawn rustle is still there"
        );
        // 男孩站着不动：动画十帧就播完，精灵照样留在场上。
        let tile = g.npcs[i].tile();
        pump_frames(&mut g, 2 * GRASS_RUSTLE_FRAMES);
        assert!(
            g.grass_rustles
                .iter()
                .any(|r| r.owner == RustleOwner::Npc(i) && (r.tx, r.ty) == tile),
            "still up while he stands there: {:?}",
            g.grass_rustles
                .iter()
                .map(|r| (r.tx, r.ty))
                .collect::<Vec<_>>()
        );
    }

    /// 出生版晃动的寿命（M1001 修正 M995 的口径）：`data[7]` 在生成时是 0 ——
    /// `gFieldEffectArguments[7]` 只用来挑 `SeekSpriteAnim(sprite, 4)`，
    /// `FldEff_TallGrass`（src/field_effect_helpers.c:262-289）从不写 `data[7]`。
    /// 所以人站在这一格上，精灵就一直挂着（真机：M995 的台阶落地精灵
    /// `/tmp/m995/agent/probe8.log` f0161-f0177 一直 `flag=0`；男孩那只
    /// 68 帧以上）；人走开两格、`data[7]` 置起，动画早已结束 ⇒ 当帧就停。
    #[test]
    fn a_spawn_rustle_holds_while_its_walker_stands_on_the_tile() {
        let mut g = game_on("Route1", 12, 7);
        g.enter_map("Route1", 12, 7);
        let find = |g: &FireRedGame| -> (bool, usize) {
            let i = g
                .grass_rustles
                .iter()
                .position(|r| {
                    r.owner == RustleOwner::Player && (r.tx, r.ty) == (12, 7) && r.spawn
                })
                .expect("the map load rustled the tile the player landed on");
            (g.grass_rustles[i].flag, FireRedGame::grass_rustle_picture(&g.grass_rustles[i]))
        };
        assert_eq!(find(&g), (false, 0), "`data[7] = 0` at creation, picture 0");
        // 动画只跑十帧，精灵得一直在（M995 的旧实现按十帧就把它收了）。
        pump_frames(&mut g, 3 * GRASS_RUSTLE_FRAMES);
        assert_eq!(find(&g), (false, 0), "sixty frames later it is still up");
        // 走开一步：**落地**那一帧 `previousCoords` 收成 `currentCoords`
        // （`ShiftStillObjectEventCoords`，M1001 §1.3）⇒ `data[7]` 置起；它的
        // 动画早就播完（十帧），所以当帧就停。
        step(&mut g, GbButton::Down, STEP);
        pump_frames(&mut g, STEP);
        assert!(
            !g.grass_rustles
                .iter()
                .any(|r| r.owner == RustleOwner::Player && (r.tx, r.ty) == (12, 7)),
            "the step landed: `data[7] && animEnded` stops it at once"
        );
    }

    /// 跳下台阶落在草里走的是**短的出生版**（`GroundEffect_JumpOnTallGrass`
    /// → `GroundEffect_SpawnOnTallGrass`，`gFieldEffectArguments[7] = 1`）：
    /// `SeekSpriteAnim(sprite, 4)` 从第五条命令起播，也就是直接上第 0 张图，
    /// 十帧就 `animEnded`。那个 `1` 是**参数数组**，不是精灵的 `data[7]`——
    /// `FldEff_TallGrass`（src/field_effect_helpers.c:262-289）只拿它决定
    /// `SeekSpriteAnim`，从不写 `data[7]`（M1001 修正：M995 在这里把两者混了）。
    /// 所以出生版和步进版一样，人站在格上它就挂着；人一走开
    /// （`data[7]` 置起）才停，因为它的动画早就播完了。同一格已有的晃动不会被
    /// 第二次生成盖掉（`FindTallGrassFieldEffectSpriteId`）。
    ///
    /// 真机证据（M995 自己的探针）：台阶落地那一只 `f0161` 起 `cmd=4 flag=0`，
    /// 玩家 `f0177` 走开、它同一帧 `flag=1` 就没了（`/tmp/m995/agent/probe8.log`）；
    /// 1 号道路那个男孩的出生版在马路口生成后挂了 **68 帧以上**、`flag` 一直是 0
    /// （`/tmp/m1001/probe/npc_spawn.log`）。
    #[test]
    fn a_ledge_landing_in_tall_grass_plays_the_short_spawn_variant() {
        // Route 1 的 (10,5) 是 `MB_JUMP_SOUTH` 台阶，往南跳就落在 (10,6) 的草里。
        let mut g = game_on("Route1", 10, 4);
        g.actor.set_facing(Direction::Down);
        let mut input = InputState::new();
        input.press(GbButton::Down);
        let mut landed = None;
        for _ in 0..80 {
            input.begin_frame();
            g.update(&input);
            if g.actor.tile() == (10, 6) && g.ledge_hop.is_none() {
                landed = Some(());
                break;
            }
        }
        landed.expect("the hop lands on the grass two tiles south");
        let r = g
            .grass_rustles
            .iter()
            .find(|r| (r.tx, r.ty) == (10, 6))
            .expect("the landing rustled (10,6)");
        assert!(
            r.spawn && !r.flag,
            "the shortened variant, and `data[7]` comes up FALSE like the step \
             variant's (`FldEff_TallGrass` never writes it)"
        );
        assert_eq!(
            FireRedGame::grass_rustle_picture(r),
            0,
            "`SeekSpriteAnim(sprite, 4)` = the anim's fifth command = picture 0"
        );
        // 十帧过去动画就 `animEnded` 了，可玩家还站在 (10,6) 上：精灵留着。
        pump_frames(&mut g, 2 * GRASS_RUSTLE_FRAMES);
        let r = g
            .grass_rustles
            .iter()
            .find(|r| (r.tx, r.ty) == (10, 6))
            .expect("the sprite holds while its walker stands on the tile");
        assert!(!r.flag, "`data[7]` is still FALSE");
        assert_eq!(
            FireRedGame::grass_rustle_picture(r),
            0,
            "…on the last command's picture"
        );
        // 往南走一步：**落地**那一帧 `previousCoords` 收成 `currentCoords`
        // （`ShiftStillObjectEventCoords`），这一格不再是"刚走开的那格" ⇒
        // `data[7]` 置起；它的动画早就结束，所以当帧就停。
        step(&mut g, GbButton::Down, STEP);
        pump_frames(&mut g, STEP);
        assert!(
            !g.grass_rustles.iter().any(|r| (r.tx, r.ty) == (10, 6)),
            "the step landed: `data[7] && animEnded` stops the shortened variant at once"
        );
    }
